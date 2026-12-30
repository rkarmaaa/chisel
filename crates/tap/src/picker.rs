//! Picking an element with the mouse, and the outline that shows which one is meant.
//!
//! While picking, a nearly invisible window covers each taskbar, so that clicks reach
//! Chisel instead of opening things.

use crate::bindings::*;
use crate::engine::{self, State};
use crate::{guard, server, ui};
use serde_json::json;
use std::sync::Once;
use windows_core::{HRESULT, IUnknown, PCWSTR, interface, w};

#[derive(Default)]
pub struct Picker {
    covers: Vec<isize>,
    /// Reused; only as many as needed are visible.
    outlines: Vec<isize>,
    hover: Option<u64>,
}

#[interface("3cbcf1bf-2f76-4e9c-96ab-e84b37972554")]
unsafe trait IDesktopWindowXamlSourceNative: IUnknown {
    unsafe fn AttachToWindow(&self, parent: HWND) -> HRESULT;
    unsafe fn WindowHandle(&self, hwnd: *mut HWND) -> HRESULT;
}

const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_TOPMOST: u32 = 0x8;
const WS_EX_TRANSPARENT: u32 = 0x20;
const WS_EX_TOOLWINDOW: u32 = 0x80;
const WS_EX_LAYERED: u32 = 0x8_0000;
const WS_EX_NOACTIVATE: u32 = 0x800_0000;
const LWA_ALPHA: u32 = 2;
const HWND_TOPMOST: isize = -1;
const SWP_NOACTIVATE_SHOW: u32 = 0x10 | 0x40;
const SW_HIDE: i32 = 0;
const IDC_CROSS: usize = 32515;

fn window(ex: u32, alpha: u8, class: PCWSTR) -> isize {
    unsafe {
        let ex = ex | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE;
        let none = std::ptr::null_mut;
        let module = ui::module();
        let hwnd = CreateWindowExW(ex, class, PCWSTR::null(), WS_POPUP, 0, 0, 0, 0, none(), std::ptr::null_mut(), module.cast(), std::ptr::null_mut());
        _ = SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
        hwnd as isize
    }
}

fn register() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| unsafe {
        for (name, color) in [(w!("ChiselCover"), 0), (w!("ChiselOutline"), 0x00ff_8a2e)] {
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(cover_proc),
                hInstance: ui::module().cast(),
                hCursor: LoadCursorW(std::ptr::null_mut(), PCWSTR(IDC_CROSS as *const u16)),
                hbrBackground: CreateSolidBrush(color),
                lpszClassName: name,
                ..Default::default()
            };
            RegisterClassExW(&class);
        }
    });
}

impl State {
    /// The window an element tree is drawn in, with its top left corner and scale.
    fn place(&self, root: u64) -> Option<(HWND, POINT, f32)> {
        let source: IDesktopWindowXamlSourceNative = self.element(root)?;
        let mut hwnd = std::ptr::null_mut();
        let mut origin = POINT::default();
        unsafe {
            source.WindowHandle(&mut hwnd).ok().ok()?;
            if hwnd.is_null() || !IsWindowVisible(hwnd).as_bool() {
                return None;
            }
            _ = ClientToScreen(hwnd, &mut origin);
            Some((hwnd, origin, GetDpiForWindow(hwnd) as f32 / 96.0))
        }
    }

    pub fn pick(&mut self, on: bool) {
        self.stop_picking();
        if !on {
            return;
        }
        register();
        for root in self.roots() {
            let Some((hwnd, ..)) = self.place(root) else { continue };
            let mut r = RECT::default();
            unsafe {
                _ = GetWindowRect(hwnd, &mut r);
                if r.right - r.left < 2 || r.bottom - r.top < 2 {
                    continue;
                }
                let cover = window(0, 1, w!("ChiselCover"));
                _ = SetWindowPos(cover as HWND, HWND_TOPMOST as HWND, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE_SHOW);
                self.picker.covers.push(cover);
            }
        }
        if self.picker.covers.is_empty() {
            server::emit(json!({ "t": "pickend" }));
        }
    }

    pub fn stop_picking(&mut self) {
        for c in std::mem::take(&mut self.picker.covers) {
            unsafe { _ = DestroyWindow(c as HWND) };
        }
        self.picker.hover = None;
        self.highlight(&[]);
    }

    pub fn highlight(&mut self, targets: &[u64]) {
        let areas: Vec<_> = targets
            .iter()
            .filter_map(|h| {
                let (_, origin, scale) = self.place(self.root_of(*h))?;
                let r = self.bounds(*h)?;
                let px = |n: f32| (n * scale).round() as i32;
                (r.width > 0.0 && r.height > 0.0)
                    .then(|| (origin.x + px(r.x), origin.y + px(r.y), px(r.width).max(1), px(r.height).max(1)))
            })
            .take(64)
            .collect();
        if !areas.is_empty() {
            register();
        }
        while self.picker.outlines.len() < areas.len() {
            self.picker.outlines.push(window(WS_EX_TRANSPARENT, 120, w!("ChiselOutline")));
        }
        for (i, hwnd) in self.picker.outlines.iter().enumerate() {
            let hwnd = *hwnd as HWND;
            unsafe {
                _ = match areas.get(i) {
                    Some((x, y, w, h)) => SetWindowPos(hwnd, HWND_TOPMOST as HWND, *x, *y, *w, *h, SWP_NOACTIVATE_SHOW),
                    None => ShowWindow(hwnd, SW_HIDE),
                };
            }
        }
    }

    /// The topmost element under a point on the screen.
    fn element_at(&self, p: POINT) -> Option<u64> {
        self.roots().into_iter().find_map(|root| {
            let (hwnd, origin, scale) = self.place(root)?;
            let mut r = RECT::default();
            unsafe { _ = GetWindowRect(hwnd, &mut r) };
            if p.x < r.left || p.x >= r.right || p.y < r.top || p.y >= r.bottom {
                return None;
            }
            self.hit(root, (p.x - origin.x) as f32 / scale, (p.y - origin.y) as f32 / scale)
        })
    }

    fn moved(&mut self, p: POINT) {
        let at = self.element_at(p);
        if at != self.picker.hover {
            self.picker.hover = at;
            self.highlight(&at.into_iter().collect::<Vec<_>>());
            server::emit(json!({ "t": "hover", "h": at.map(|h| h.to_string()) }));
        }
    }

    fn clicked(&mut self, p: POINT) {
        self.moved(p);
        let picked = self.picker.hover;
        self.stop_picking();
        match picked {
            Some(h) => server::emit(json!({ "t": "picked", "h": h.to_string() })),
            None => server::emit(json!({ "t": "pickend" })),
        }
    }
}

unsafe extern "system" fn cover_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    const WM_MOUSEMOVE: u32 = 0x200;
    const WM_LBUTTONUP: u32 = 0x202;
    const WM_RBUTTONUP: u32 = 0x205;
    let mut p = POINT { x: l as i16 as i32, y: (l >> 16) as i16 as i32 };
    match message {
        WM_MOUSEMOVE | WM_LBUTTONUP => guard((), || {
            unsafe { _ = ClientToScreen(hwnd, &mut p) };
            engine::with_state(|s| if message == WM_MOUSEMOVE { s.moved(p) } else { s.clicked(p) });
        }),
        WM_RBUTTONUP => guard((), || {
            engine::with_state(|s| {
                s.stop_picking();
                server::emit(json!({ "t": "pickend" }));
            })
        }),
        _ => return unsafe { DefWindowProcW(hwnd, message, w, l) },
    }
    0
}
