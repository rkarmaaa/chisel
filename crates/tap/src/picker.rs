//! Picking an element with the mouse, and the outline that shows which one is meant.
//!
//! While picking, a nearly invisible window covers each taskbar, so that clicks reach
//! Chisel instead of opening things. Holding Ctrl or Shift lets them through, to open the menu
//! that has the element in it, and Alt shows the space in and around it (`gaps.rs`). No window of ours can lie over the Start menu, so there the cover
//! is an element of its own.

use crate::bindings::*;
use crate::engine::{self, State};
use crate::gaps::{self, Gap};
use crate::{guard, server, ui};
use serde_json::json;
use std::sync::Once;
use windows_core::{EventRevoker, HRESULT, IUnknown, Interface, PCWSTR, interface, w};

#[derive(Default)]
pub struct Picker {
    covers: Vec<Cover>,
    /// Reused; only as many as needed are visible.
    outlines: Vec<isize>,
    hover: Option<u64>,
    /// Ctrl or Shift is down: the mouse belongs to Windows.
    open: bool,
    /// Alt is down: the space around the element shows.
    measuring: bool,
    /// The windows that show it over the taskbar.
    gaps: Vec<isize>,
    veil: Option<Veil>,
}

/// The cover of the Start menu, with an outline in it.
struct Veil {
    panel: Panel,
    cover: UIElement,
    outline: FrameworkElement,
    gaps: Vec<UIElement>,
    _events: [EventRevoker; 2],
}

/// The name of that cover among the elements.
pub const COVER: &str = "ChiselCover";

/// A window of ours, the one it lies over, and where.
struct Cover {
    hwnd: isize,
    over: isize,
    at: [i32; 4],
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
const VK_SHIFT: i32 = 0x10;
const VK_CONTROL: i32 = 0x11;
const VK_ALT: i32 = 0x12;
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
        for (name, color) in [(w!("ChiselCover"), 0), (w!("ChiselOutline"), 0x00ff_8a2e), (w!("ChiselInside"), 0x004a_8a1a), (w!("ChiselAround"), 0x006e_1ed9)] {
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
    pub fn place(&self, root: u64) -> Option<(HWND, POINT, f32)> {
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
        if !self.roots().iter().any(|r| self.element::<IDesktopWindowXamlSourceNative>(*r).is_some()) {
            _ = self.add_veil();
        } else {
            register();
            self.cover_windows();
            if self.picker.covers.is_empty() {
                return server::emit(json!({ "t": "pickend" }));
            }
        }
        ui::watch_picking(true);
    }

    /// Covers the windows that are visible now and have no cover yet, such as a menu that just opened.
    fn cover_windows(&mut self) {
        let mut seen = vec![];
        for root in self.roots() {
            let Some((hwnd, ..)) = self.place(root) else { continue };
            let mut r = RECT::default();
            unsafe { _ = GetWindowRect(hwnd, &mut r) };
            if r.right - r.left < 2 || r.bottom - r.top < 2 {
                continue;
            }
            let at = (hwnd as isize, [r.left, r.top, r.right - r.left, r.bottom - r.top]);
            seen.push(at.0);
            let old = self.picker.covers.iter().position(|c| c.over == at.0);
            if old.is_some_and(|i| self.picker.covers[i].at == at.1) {
                continue;
            }
            let i = old.unwrap_or_else(|| {
                self.picker.covers.push(Cover { hwnd: window(self.passing(), 1, w!("ChiselCover")), over: at.0, at: at.1 });
                self.picker.covers.len() - 1
            });
            let c = &mut self.picker.covers[i];
            c.at = at.1;
            let [x, y, w, h] = at.1;
            unsafe { _ = SetWindowPos(c.hwnd as HWND, HWND_TOPMOST as HWND, x, y, w, h, SWP_NOACTIVATE_SHOW) };
        }
        self.picker.covers.retain(|c| {
            let keep = seen.contains(&c.over);
            if !keep {
                unsafe { _ = DestroyWindow(c.hwnd as HWND) };
            }
            keep
        });
    }

    /// The window style that lets the mouse through, while a key asks for it.
    fn passing(&self) -> u32 {
        if self.picker.open { WS_EX_TRANSPARENT } else { 0 }
    }

    pub fn keep_picking(&mut self) {
        let down = |key| unsafe { GetAsyncKeyState(key) } < 0;
        let open = down(VK_CONTROL) || down(VK_SHIFT);
        if open != self.picker.open {
            self.picker.open = open;
            let style = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE | self.passing();
            for c in &self.picker.covers {
                unsafe { _ = SetWindowLongPtrW(c.hwnd as HWND, GWL_EXSTYLE, style as isize) };
            }
            if let Some(v) = &self.picker.veil {
                _ = v.cover.SetIsHitTestVisible(!open);
            }
            if open {
                self.point_at(None);
            }
        }
        let measuring = down(VK_ALT) && !open;
        if measuring != self.picker.measuring {
            self.picker.measuring = measuring;
            self.show_gaps();
        }
        if self.picker.veil.is_none() {
            self.cover_windows();
        }
    }

    /// Covers the Start menu from within.
    fn add_veil(&mut self) -> windows_core::Result<()> {
        let mut level = self.roots();
        let host = loop {
            if level.is_empty() {
                return Ok(());
            }
            if let Some(h) = level.iter().find(|h| self.type_of(**h) == "Grid") {
                break *h;
            }
            level = level.iter().flat_map(|h| self.children(*h).to_vec()).collect();
        };
        let Some(panel) = self.element::<Panel>(host) else { return Ok(()) };
        let grid: Panel = Grid::new()?.cast()?;
        grid.SetBackground(&SolidColorBrush::CreateInstanceWithColor(Color::default())?)?;
        // Over every row and column, whatever their number.
        let element: FrameworkElement = grid.cast()?;
        element.SetName(COVER)?;
        Grid::SetRowSpan(&element, 99)?;
        Grid::SetColumnSpan(&element, 99)?;
        let border = Border::new()?;
        border.SetBackground(&SolidColorBrush::CreateInstanceWithColor(Color { a: 120, r: 0x2e, g: 0x8a, b: 0xff })?)?;
        let (cover, outline): (UIElement, FrameworkElement) = (grid.cast()?, border.cast()?);
        outline.SetHorizontalAlignment(HorizontalAlignment::Left)?;
        outline.SetVerticalAlignment(VerticalAlignment::Top)?;
        let shape: UIElement = outline.cast()?;
        shape.SetIsHitTestVisible(false)?;
        shape.SetVisibility(Visibility::Collapsed)?;
        grid.Children()?.Append(&shape)?;
        let on = |clicked: bool| {
            move |_: windows_core::Ref<windows_core::IInspectable>, e: windows_core::Ref<PointerRoutedEventArgs>| {
                guard((), || {
                    let Some(e) = e.as_ref() else { return };
                    _ = e.SetHandled(true);
                    let Ok(p) = e.GetCurrentPoint(None).and_then(|p| p.Position()) else { return };
                    // The elements can't be changed from within their own event.
                    ui::post(move |s| {
                        let at = s.roots().into_iter().find_map(|r| s.hit(r, p.x, p.y));
                        s.point_at(at);
                        if clicked {
                            s.choose();
                        }
                    });
                })
            }
        };
        let events = [cover.PointerMoved(on(false))?, cover.PointerReleased(on(true))?];
        panel.Children()?.Append(&cover)?;
        self.picker.veil = Some(Veil { panel, cover, outline, gaps: vec![], _events: events });
        Ok(())
    }

    /// Shows the outline in the Start menu around an element.
    fn outline_within(&self, target: Option<u64>) -> Option<()> {
        let v = self.picker.veil.as_ref()?;
        let shape: UIElement = v.outline.cast().ok()?;
        let Some(r) = target.and_then(|h| self.bounds(h)) else {
            return shape.SetVisibility(Visibility::Collapsed).ok();
        };
        let from = v.cover.TransformToVisual(None).ok()?.TransformBounds(Rect::default()).ok()?;
        v.outline.SetMargin(Thickness { left: (r.x - from.x) as f64, top: (r.y - from.y) as f64, right: 0.0, bottom: 0.0 }).ok()?;
        v.outline.SetWidth(r.width as f64).ok()?;
        v.outline.SetHeight(r.height as f64).ok()?;
        shape.SetVisibility(Visibility::Visible).ok()
    }

    pub fn stop_picking(&mut self) {
        ui::watch_picking(false);
        for c in std::mem::take(&mut self.picker.covers) {
            unsafe { _ = DestroyWindow(c.hwnd as HWND) };
        }
        if let Some(v) = self.picker.veil.take() {
            let mut at = 0;
            if let Ok(children) = v.panel.Children()
                && children.IndexOf(&v.cover, &mut at).unwrap_or(false)
            {
                _ = children.RemoveAt(at);
            }
        }
        self.picker.open = false;
        self.picker.measuring = false;
        self.picker.hover = None;
        self.show_gaps();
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

    /// Shows the space in and around the element under the pointer while Alt is down, and takes it away otherwise.
    fn show_gaps(&mut self) {
        for hwnd in std::mem::take(&mut self.picker.gaps) {
            unsafe { _ = DestroyWindow(hwnd as HWND) };
        }
        let children = self.picker.veil.as_ref().and_then(|v| v.cover.cast::<Panel>().ok()?.Children().ok());
        if let (Some(v), Some(children)) = (&mut self.picker.veil, &children) {
            for shape in v.gaps.drain(..) {
                let mut at = 0;
                if children.IndexOf(&shape, &mut at).unwrap_or(false) {
                    _ = children.RemoveAt(at);
                }
            }
        }
        let Some(h) = self.picker.hover.filter(|_| self.picker.measuring) else { return };
        let found = self.gaps(h);
        if let (Some(v), Some(children)) = (&mut self.picker.veil, children) {
            let from = v.cover.TransformToVisual(None).and_then(|t| t.TransformBounds(Rect::default())).unwrap_or_default();
            // The numbers last, over all of the rest.
            for number in [false, true] {
                v.gaps.extend(found.iter().filter_map(|g| shape(g, number, from).ok()).filter(|s| children.Append(s).is_ok()));
            }
            return;
        }
        let Some((_, origin, scale)) = self.place(self.root_of(h)) else { return };
        register();
        for number in [false, true] {
            for g in &found {
                let r = if number { g.label } else { g.at };
                let px = |n: f32| (n * scale).round() as i32;
                let [x, y] = [origin.x + px(r.x), origin.y + px(r.y)];
                let size = [px(r.width).max(1), px(r.height).max(1)];
                let class = if g.inside { w!("ChiselInside") } else { w!("ChiselAround") };
                let hwnd = window(WS_EX_TRANSPARENT, if number { 255 } else { 130 }, class);
                unsafe {
                    if number {
                        _ = SetWindowLongPtrW(hwnd as HWND, GWLP_USERDATA, (g.size * 10.0).round() as isize);
                    }
                    _ = SetWindowPos(hwnd as HWND, HWND_TOPMOST as HWND, x, y, size[0], size[1], SWP_NOACTIVATE_SHOW);
                }
                self.picker.gaps.push(hwnd);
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
        self.point_at(at);
    }

    fn point_at(&mut self, at: Option<u64>) {
        if at != self.picker.hover {
            self.picker.hover = at;
            if self.picker.veil.is_some() {
                _ = self.outline_within(at);
            } else {
                self.highlight(&at.into_iter().collect::<Vec<_>>());
            }
            self.show_gaps();
            server::emit(json!({ "t": "hover", "h": at.map(|h| h.to_string()) }));
        }
    }

    fn clicked(&mut self, p: POINT) {
        self.moved(p);
        self.choose();
    }

    fn choose(&mut self) {
        let picked = self.picker.hover;
        self.stop_picking();
        match picked {
            Some(h) => server::emit(json!({ "t": "picked", "h": h.to_string() })),
            None => server::emit(json!({ "t": "pickend" })),
        }
    }
}

/// A gap in the Start menu, or its number.
fn shape(g: &Gap, number: bool, from: Rect) -> windows_core::Result<UIElement> {
    let r = if number { g.label } else { g.at };
    let border = Border::new()?;
    let fill = Color { a: if number { 255 } else { 130 }, ..g.color() };
    border.SetBackground(&SolidColorBrush::CreateInstanceWithColor(fill)?)?;
    if number {
        let text = TextBlock::new()?;
        text.SetText(&g.text())?;
        text.SetFontSize(11.0)?;
        text.SetForeground(&SolidColorBrush::CreateInstanceWithColor(Color { a: 255, r: 255, g: 255, b: 255 })?)?;
        let middle: FrameworkElement = text.cast()?;
        middle.SetHorizontalAlignment(HorizontalAlignment::Center)?;
        middle.SetVerticalAlignment(VerticalAlignment::Center)?;
        border.SetChild(&text.cast::<UIElement>()?)?;
    }
    let e: FrameworkElement = border.cast()?;
    e.SetHorizontalAlignment(HorizontalAlignment::Left)?;
    e.SetVerticalAlignment(VerticalAlignment::Top)?;
    e.SetMargin(Thickness { left: (r.x - from.x) as f64, top: (r.y - from.y) as f64, right: 0.0, bottom: 0.0 })?;
    e.SetWidth(r.width as f64)?;
    e.SetHeight(r.height as f64)?;
    let shape: UIElement = e.cast()?;
    shape.SetIsHitTestVisible(false)?;
    Ok(shape)
}

unsafe extern "system" fn cover_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    const WM_PAINT: u32 = 0xf;
    const WM_MOUSEMOVE: u32 = 0x200;
    const WM_LBUTTONUP: u32 = 0x202;
    const WM_RBUTTONUP: u32 = 0x205;
    let mut p = POINT { x: l as i16 as i32, y: (l >> 16) as i16 as i32 };
    match message {
        WM_PAINT => gaps::paint(hwnd),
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
