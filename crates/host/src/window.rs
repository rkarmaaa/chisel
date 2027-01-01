//! The editor's own window. Windows 11 comes with the engine of Edge for other programs to use (WebView2), so the page is
//! shown in a window of ours: one bar at the top, which is the page's own header with the buttons of the window in it.
#![allow(non_snake_case)] // The names are those of Windows.

use crate::bindings::*;
use crate::{programs, startup, update};
use serde_json::json;
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows_core::{BOOL, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, implement, interface, s, w};

// ---- The parts of WebView2 that are used, in the order Microsoft has them -------------------------

#[interface("b96d755e-0319-4e92-a296-23436f46a1fc")]
unsafe trait IEnvironment: IUnknown {
    unsafe fn CreateController(&self, parent: HWND, done: *mut c_void) -> HRESULT;
}

#[interface("4d00c0d1-9434-4eb6-8078-8697a560334f")]
unsafe trait IController: IUnknown {
    unsafe fn IsVisible(&self, out: *mut BOOL) -> HRESULT;
    unsafe fn SetIsVisible(&self, on: BOOL) -> HRESULT;
    unsafe fn Bounds(&self, out: *mut RECT) -> HRESULT;
    unsafe fn SetBounds(&self, to: RECT) -> HRESULT;
    unsafe fn ZoomFactor(&self, out: *mut f64) -> HRESULT;
    unsafe fn SetZoomFactor(&self, to: f64) -> HRESULT;
    unsafe fn add_ZoomFactorChanged(&self, handler: *mut c_void, token: *mut i64) -> HRESULT;
    unsafe fn remove_ZoomFactorChanged(&self, token: i64) -> HRESULT;
    unsafe fn SetBoundsAndZoomFactor(&self, to: RECT, zoom: f64) -> HRESULT;
    unsafe fn MoveFocus(&self, reason: i32) -> HRESULT;
    unsafe fn add_MoveFocusRequested(&self, handler: *mut c_void, token: *mut i64) -> HRESULT;
    unsafe fn remove_MoveFocusRequested(&self, token: i64) -> HRESULT;
    unsafe fn add_GotFocus(&self, handler: *mut c_void, token: *mut i64) -> HRESULT;
    unsafe fn remove_GotFocus(&self, token: i64) -> HRESULT;
    unsafe fn add_LostFocus(&self, handler: *mut c_void, token: *mut i64) -> HRESULT;
    unsafe fn remove_LostFocus(&self, token: i64) -> HRESULT;
    unsafe fn add_AcceleratorKeyPressed(&self, handler: *mut c_void, token: *mut i64) -> HRESULT;
    unsafe fn remove_AcceleratorKeyPressed(&self, token: i64) -> HRESULT;
    unsafe fn ParentWindow(&self, out: *mut HWND) -> HRESULT;
    unsafe fn SetParentWindow(&self, to: HWND) -> HRESULT;
    unsafe fn NotifyParentWindowPositionChanged(&self) -> HRESULT;
    unsafe fn Close(&self) -> HRESULT;
    unsafe fn CoreWebView2(&self, out: *mut *mut c_void) -> HRESULT;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Argb(u8, u8, u8, u8);

#[interface("c979903e-d4ca-4228-92eb-47ee3fa96eab")]
unsafe trait IController2: IController {
    unsafe fn DefaultBackgroundColor(&self, out: *mut Argb) -> HRESULT;
    unsafe fn SetDefaultBackgroundColor(&self, to: Argb) -> HRESULT;
}

#[interface("76eceacb-0462-4d94-ac83-423a6793775e")]
unsafe trait IView: IUnknown {
    unsafe fn Settings(&self, out: *mut *mut c_void) -> HRESULT;
    unsafe fn Source(&self, out: *mut *mut u16) -> HRESULT;
    unsafe fn Navigate(&self, to: PCWSTR) -> HRESULT;
}

/// The ninth version of the settings, with all that the eight before it have.
#[interface("0528a73b-e92d-49f4-927a-e547dddaa37d")]
unsafe trait ISettings: IUnknown {
    unsafe fn before(&self) -> HRESULT;
}

#[interface("4e8a3389-c9d8-4bd2-b6b5-124fee6cc14d")]
unsafe trait IEnvironmentDone: IUnknown {
    unsafe fn Invoke(&self, result: HRESULT, environment: *mut c_void) -> HRESULT;
}

#[interface("6c4819f3-c9b7-4260-8127-c9f5bde7f68c")]
unsafe trait IControllerDone: IUnknown {
    unsafe fn Invoke(&self, result: HRESULT, controller: *mut c_void) -> HRESULT;
}

#[implement(IEnvironmentDone)]
struct EnvironmentDone;

impl IEnvironmentDone_Impl for EnvironmentDone_Impl {
    unsafe fn Invoke(&self, _: HRESULT, environment: *mut c_void) -> HRESULT {
        let Some(environment) = (unsafe { IEnvironment::from_raw_borrowed(&environment) }) else { return failed() };
        let done: IControllerDone = ControllerDone.into();
        unsafe { environment.CreateController(WINDOW.load(Ordering::Acquire) as HWND, done.as_raw()) }
    }
}

#[implement(IControllerDone)]
struct ControllerDone;

impl IControllerDone_Impl for ControllerDone_Impl {
    unsafe fn Invoke(&self, _: HRESULT, controller: *mut c_void) -> HRESULT {
        let Some(controller) = (unsafe { IController::from_raw_borrowed(&controller) }) else { return failed() };
        let hwnd = WINDOW.load(Ordering::Acquire) as HWND;
        unsafe {
            if let Ok(c) = controller.cast::<IController2>() {
                let [r, g, b] = ground();
                _ = c.SetDefaultBackgroundColor(Argb(255, r, g, b));
            }
            let mut view = std::ptr::null_mut();
            _ = controller.CoreWebView2(&mut view);
            if !view.is_null() {
                let view = IView::from_raw(view);
                let mut settings = std::ptr::null_mut();
                _ = view.Settings(&mut settings);
                if !settings.is_null() {
                    set_up(&IUnknown::from_raw(settings));
                }
                let url = HSTRING::from(URL.get().map_or("", String::as_str));
                _ = view.Navigate(PCWSTR(url.as_ptr()));
            }
            CONTROLLER.set(Some(controller.clone()));
            fit(hwnd);
            _ = controller.MoveFocus(0);
        }
        HRESULT(0)
    }
}

/// Lets the page say which part of it moves the window, and turns off what only makes sense in a browser. Each setting has
/// a place to read it and one to write it, in the order of the versions.
unsafe fn set_up(settings: &IUnknown) {
    const STATUS_BAR: usize = 3 + 7;
    const PASSWORDS: usize = 3 + 18 + 2 + 2 + 1;
    const FORMS: usize = PASSWORDS + 2;
    const SWIPES: usize = 3 + 18 + 2 + 2 + 4 + 2 + 1;
    const REGIONS: usize = 3 + 18 + 2 + 2 + 4 + 2 + 2 + 2 + 2 + 1;
    let Ok(settings) = settings.cast::<ISettings>() else { return };
    type Put = unsafe extern "system" fn(*mut c_void, BOOL) -> HRESULT;
    unsafe {
        let places = *settings.as_raw().cast::<*const *const c_void>();
        for (place, on) in [(STATUS_BAR, false), (PASSWORDS, false), (FORMS, false), (SWIPES, false), (REGIONS, true)] {
            let put: Put = std::mem::transmute(*places.add(place));
            _ = put(settings.as_raw(), on.into());
        }
    }
}

// ---- The window ---------------------------------------------------------------------------------

static WINDOW: AtomicIsize = AtomicIsize::new(0);
static URL: OnceLock<String> = OnceLock::new();
/// Hears whether the window fills the screen, for the button that says so.
static TELL: OnceLock<Box<dyn Fn(bool) + Send + Sync>> = OnceLock::new();

thread_local! {
    static CONTROLLER: RefCell<Option<IController>> = const { RefCell::new(None) };
    static MAXIMIZED: Cell<Option<bool>> = const { Cell::new(None) };
}

const WM_ACT: u32 = 0x8000 + 1;
const WM_DESTROY: u32 = 2;
const WM_MOVE: u32 = 3;
const WM_SIZE: u32 = 5;
const WM_SETFOCUS: u32 = 7;
const WM_CLOSE: u32 = 0x10;
const WM_GETMINMAXINFO: u32 = 0x24;
const WM_NCCALCSIZE: u32 = 0x83;
const WM_NCHITTEST: u32 = 0x84;
const WM_DPICHANGED: u32 = 0x2E0;
/// Above the page, where the window can be made taller. It has the color of the header.
const EDGE: i32 = 4;
/// As big as it is the first time, and the smallest it can be.
const USUAL: [i32; 2] = [1320, 880];
const LEAST: [i32; 2] = [420, 360];

fn failed() -> HRESULT {
    HRESULT(0x8000_4005_u32 as i32)
}

pub fn start(tell: impl Fn(bool) + Send + Sync + 'static) {
    _ = TELL.set(Box::new(tell));
}

/// Shows the page in the window, which is made if there is none. False where the engine is missing.
pub fn open(url: &str) -> bool {
    let there = WINDOW.load(Ordering::Acquire) as HWND;
    if !there.is_null() {
        unsafe {
            if IsIconic(there).as_bool() {
                _ = ShowWindow(there, SW_RESTORE);
            }
            _ = SetForegroundWindow(there);
        }
        return true;
    }
    let Some(make) = engine() else { return false };
    // The page shows the buttons of the window only when it is told to.
    _ = URL.set(format!("{url}?window"));
    std::thread::spawn(move || unsafe { run(make) });
    true
}

/// What the buttons in the page ask for.
pub fn act(what: &str) -> bool {
    let hwnd = WINDOW.load(Ordering::Acquire) as HWND;
    let Some(n) = ["minimize", "maximize", "close"].iter().position(|w| *w == what) else { return false };
    !hwnd.is_null() && unsafe { PostMessageW(hwnd, WM_ACT, n, 0) }.as_bool()
}

pub fn is_maximized() -> bool {
    unsafe { IsZoomed(WINDOW.load(Ordering::Acquire) as HWND) }.as_bool()
}

type Make = unsafe extern "system" fn(bool, i32, PCWSTR, *mut c_void, *mut c_void) -> HRESULT;

/// What Microsoft's own loader does: it looks for where the engine is, and asks it.
fn engine() -> Option<Make> {
    const WITH_ITS_OWN_FOLDER: u32 = 0x1000 | 0x100;
    let folder = programs::engine_folder()?;
    let file = HSTRING::from(format!(r"{folder}\EBWebView\{}\EmbeddedBrowserWebView.dll", if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" }));
    unsafe {
        let module = LoadLibraryExW(PCWSTR(file.as_ptr()), std::ptr::null_mut(), WITH_ITS_OWN_FOLDER);
        let make = GetProcAddress(module, s!("CreateWebViewEnvironmentWithOptionsInternal"))?;
        Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, Make>(make))
    }
}

/// The background of the page, or its edge would show while it loads.
fn ground() -> [u8; 3] {
    if programs::is_light() { [0xff; 3] } else { [0x11; 3] }
}

unsafe fn run(make: Make) {
    unsafe {
        _ = CoInitializeEx(std::ptr::null_mut(), 2);
        // A lighter browser: the page needs none of this.
        std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--disable-extensions --disable-background-networking --disable-component-update --renderer-process-limit=1 --disable-features=Translate,MediaRouter,OptimizationHints,SpareRendererForSitePerProcess,msSmartScreenProtection");
        let instance = GetModuleHandleW(PCWSTR::null());
        let [r, g, b] = ground().map(u32::from);
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.cast(),
            lpszClassName: w!("ChiselEditor"),
            hIcon: LoadIconW(instance.cast(), PCWSTR(1 as _)),
            hCursor: LoadCursorW(std::ptr::null_mut(), PCWSTR(32512 as _)),
            hbrBackground: CreateSolidBrush(r | g << 8 | b << 16),
            ..Default::default()
        };
        RegisterClassW(&class);
        let none = std::ptr::null_mut();
        let (at, maximized) = remembered();
        let hwnd = CreateWindowExW(0, w!("ChiselEditor"), PCWSTR(HSTRING::from(crate::NAME).as_ptr()), WS_OVERLAPPEDWINDOW as u32, at.left, at.top, at.right - at.left, at.bottom - at.top, none, none.cast(), instance.cast(), none.cast());
        if hwnd.is_null() {
            return;
        }
        WINDOW.store(hwnd as isize, Ordering::Release);
        let dark = BOOL::from(!programs::is_light());
        _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE as u32, (&raw const dark).cast(), 4);
        // Without the title bar Windows has to lay the window out once more.
        _ = SetWindowPos(hwnd, none, 0, 0, 0, 0, (SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER) as u32);
        let show = if maximized { SW_MAXIMIZE } else { SW_SHOWNORMAL };
        _ = ShowWindow(hwnd, show);
        // Of a program that was started hidden, as the light mode starts this one, Windows hides the first window whatever
        // is asked. The second time it listens.
        if !IsWindowVisible(hwnd).as_bool() {
            _ = ShowWindow(hwnd, show);
        }
        _ = SetForegroundWindow(hwnd);
        let folder = HSTRING::from(startup::home().unwrap_or_default().join("window").display().to_string());
        let done: IEnvironmentDone = EnvironmentDone.into();
        if make(true, 0, PCWSTR(folder.as_ptr()), std::ptr::null_mut(), done.as_raw()).is_err() {
            _ = DestroyWindow(hwnd);
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, none, 0, 0).as_bool() {
            _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        WINDOW.store(0, Ordering::Release);
    }
}

/// Where it was when it was closed, if there still is a monitor there.
fn remembered() -> (RECT, bool) {
    let old = update::recall("windowAt");
    let n = |i: usize| old[i].as_i64().map(|n| n as i32);
    unsafe {
        let scale = f64::from(GetDpiForSystem()) / 96.0;
        let mut screen = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if let (Some(left), Some(top), Some(right), Some(bottom)) = (n(0), n(1), n(2), n(3)) {
            let at = RECT { left, top, right, bottom };
            let monitor = MonitorFromRect(&at, 0);
            if !monitor.is_null() && right - left > 200 && bottom - top > 200 {
                return (at, old[4] == true);
            }
        }
        _ = GetMonitorInfoW(MonitorFromRect(&RECT::default(), 1), &mut screen);
        let room = screen.rcWork;
        let [width, height] = [(USUAL[0], room.right - room.left), (USUAL[1], room.bottom - room.top)].map(|(n, most)| ((f64::from(n) * scale) as i32).min(most - 40));
        let (left, top) = ((room.left + room.right - width) / 2, (room.top + room.bottom - height) / 2);
        (RECT { left, top, right: left + width, bottom: top + height }, false)
    }
}

fn remember(hwnd: HWND) {
    let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
    unsafe {
        if GetWindowPlacement(hwnd, &mut p).as_bool() {
            let mut r = p.rcNormalPosition;
            // That is counted from the corner of the room the bar leaves, and windows are not.
            let mut screen = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            _ = GetMonitorInfoW(MonitorFromWindow(hwnd, 2), &mut screen);
            let (x, y) = (screen.rcWork.left - screen.rcMonitor.left, screen.rcWork.top - screen.rcMonitor.top);
            (r.left, r.right, r.top, r.bottom) = (r.left + x, r.right + x, r.top + y, r.bottom + y);
            _ = update::remember("windowAt", json!([r.left, r.top, r.right, r.bottom, IsZoomed(hwnd).as_bool()]));
        }
    }
}

/// Gives the page all of the window but the edge at the top.
fn fit(hwnd: HWND) {
    let mut r = RECT::default();
    unsafe { _ = GetClientRect(hwnd, &mut r) };
    if !unsafe { IsZoomed(hwnd) }.as_bool() {
        r.top += EDGE;
    }
    // A copy, as the engine can come back here before it is done.
    if let Some(c) = CONTROLLER.with_borrow(Clone::clone) {
        unsafe { _ = c.SetBounds(r) };
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    const HTTOP: isize = 12;
    const HTCAPTION: isize = 2;
    let usual = || unsafe { DefWindowProcW(hwnd, message, w, l) };
    let borders = || unsafe {
        let dpi = GetDpiForWindow(hwnd);
        GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    };
    match message {
        // The sides stay as Windows has them, with what makes them bigger and the shadow. The title bar goes.
        WM_NCCALCSIZE if w != 0 => {
            let at = unsafe { &mut *(l as *mut RECT) };
            let top = at.top;
            usual();
            at.top = top + if unsafe { IsZoomed(hwnd) }.as_bool() { borders() } else { 0 };
            return 0;
        }
        WM_NCHITTEST => {
            let hit = usual();
            let mut at = RECT::default();
            unsafe { _ = GetWindowRect(hwnd, &mut at) };
            let y = i32::from((l >> 16) as i16);
            return if hit == 1 { if y < at.top + EDGE { HTTOP } else { HTCAPTION } } else { hit };
        }
        WM_GETMINMAXINFO => {
            let scale = f64::from(unsafe { GetDpiForWindow(hwnd) }) / 96.0;
            let least = LEAST.map(|n| (f64::from(n) * scale) as i32);
            unsafe { (*(l as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: least[0], y: least[1] } };
        }
        WM_SIZE => {
            fit(hwnd);
            // 1 is for minimized, which changes nothing of this.
            let now = w == 2;
            if w != 1 && MAXIMIZED.replace(Some(now)) != Some(now)
                && let Some(tell) = TELL.get()
            {
                tell(now);
            }
        }
        WM_MOVE => {
            if let Some(c) = CONTROLLER.with_borrow(Clone::clone) {
                unsafe { _ = c.NotifyParentWindowPositionChanged() };
            }
        }
        WM_SETFOCUS => {
            // A copy, as giving the focus away comes back here.
            if let Some(c) = CONTROLLER.with_borrow(Clone::clone) {
                unsafe { _ = c.MoveFocus(0) };
            }
        }
        WM_DPICHANGED => {
            let r = unsafe { *(l as *const RECT) };
            unsafe { _ = SetWindowPos(hwnd, std::ptr::null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, (SWP_NOZORDER | SWP_NOACTIVATE) as u32) };
        }
        WM_ACT => unsafe {
            match w {
                0 => _ = ShowWindow(hwnd, SW_MINIMIZE),
                1 => _ = ShowWindow(hwnd, if IsZoomed(hwnd).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }),
                _ => _ = PostMessageW(hwnd, WM_CLOSE, 0, 0),
            }
        },
        WM_CLOSE => {
            remember(hwnd);
            if let Some(c) = CONTROLLER.take() {
                unsafe { _ = c.Close() };
            }
            unsafe { _ = DestroyWindow(hwnd) };
        }
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return usual(),
    }
    0
}
