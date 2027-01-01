//! Hiding a window of another program for a moment, while its picture stays alive. Windows does the same with the windows
//! of other desktops.
#![allow(non_snake_case)] // The names are those of Windows.

use crate::bindings::*;
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows_core::{GUID, HRESULT, IUnknown, Interface, PCWSTR, PWSTR, interface};

#[interface("6d5140c1-7436-11ce-8034-00aa006009fa")]
unsafe trait IServices: IUnknown {
    unsafe fn QueryService(&self, service: *const GUID, iid: *const GUID, out: *mut *mut c_void) -> HRESULT;
}

/// What Windows uses for the windows of other desktops. It has no name outside of Windows.
#[interface("1841c6d7-4f9d-42c0-af41-8747538f10e5")]
unsafe trait IViews: IUnknown {
    unsafe fn GetViews(&self, out: *mut *mut c_void) -> HRESULT;
    unsafe fn GetViewsByOrder(&self, out: *mut *mut c_void) -> HRESULT;
    unsafe fn GetViewsOfApp(&self, id: PCWSTR, out: *mut *mut c_void) -> HRESULT;
    unsafe fn GetViewOfWindow(&self, window: HWND, out: *mut *mut c_void) -> HRESULT;
}

/// Its own number changes from one Windows to the other, so nobody is asked for it.
#[interface("00000000-0000-0000-0000-000000000001")]
unsafe trait IView: IUnknown {
    unsafe fn GetIids(&self, count: *mut u32, out: *mut *mut GUID) -> HRESULT;
    unsafe fn GetRuntimeClassName(&self, out: *mut *mut c_void) -> HRESULT;
    unsafe fn GetTrustLevel(&self, out: *mut i32) -> HRESULT;
    unsafe fn SetFocus(&self) -> HRESULT;
    unsafe fn SwitchTo(&self) -> HRESULT;
    unsafe fn TryInvokeBack(&self, callback: *mut c_void) -> HRESULT;
    unsafe fn GetThumbnailWindow(&self, out: *mut HWND) -> HRESULT;
    unsafe fn GetMonitor(&self, out: *mut *mut c_void) -> HRESULT;
    unsafe fn GetVisibility(&self, out: *mut i32) -> HRESULT;
    unsafe fn SetCloak(&self, kind: u32, flags: i32) -> HRESULT;
    unsafe fn GetPosition(&self, iid: *const GUID, out: *mut *mut c_void) -> HRESULT;
    unsafe fn SetPosition(&self, position: *mut c_void) -> HRESULT;
    unsafe fn InsertAfterWindow(&self, window: HWND) -> HRESULT;
    unsafe fn GetExtendedFramePosition(&self, out: *mut RECT) -> HRESULT;
    unsafe fn GetAppUserModelId(&self, out: *mut PWSTR) -> HRESULT;
}

/// Once hidden, nobody sees the window, whose picture stays alive, until this is dropped.
pub struct Away(IView, Cell<bool>);

/// Whether one is away now.
static AWAY: AtomicBool = AtomicBool::new(false);

/// Until none is, or Chisel would leave a window that nobody can see.
pub fn wait() {
    let start = Instant::now();
    while AWAY.load(Ordering::Acquire) && start.elapsed() < Duration::from_millis(500) {
        std::thread::sleep(Duration::from_millis(5));
    }
}

impl Away {
    pub fn new(window: HWND) -> Option<Self> {
        let one = Self::ready(window)?;
        one.hide().then_some(one)
    }

    /// To hide it later: finding out how takes longer than doing it.
    pub fn ready(window: HWND) -> Option<Self> {
        Some(Self(view_of(window)?, Cell::new(false)))
    }

    /// Windows shows a window that has just been made once more, so it takes more than one time.
    pub fn hide(&self) -> bool {
        AWAY.store(true, Ordering::Release);
        self.1.set(true);
        unsafe { self.0.SetCloak(1, 2) }.is_ok()
    }

    pub fn show(&self) {
        if self.1.replace(false) {
            unsafe { _ = self.0.SetCloak(1, 0) };
            AWAY.store(false, Ordering::Release);
        }
    }
}

impl Drop for Away {
    fn drop(&mut self) {
        self.show();
    }
}

/// What Windows calls the app of a window. The button on the bar goes by the same name.
pub fn app_of(window: HWND) -> Option<String> {
    let mut id = PWSTR::null();
    unsafe {
        view_of(window)?.GetAppUserModelId(&mut id).ok().ok()?;
        let text = (!id.is_null()).then(|| id.to_string().ok()).flatten();
        CoTaskMemFree(id.0.cast());
        text.filter(|t| !t.is_empty())
    }
}

fn view_of(window: HWND) -> Option<IView> {
    const SHELL: GUID = GUID::from_u128(0xc2f03a33_21f5_47fa_b4bb_156362a2f239);
    const LOCAL_SERVER: u32 = 4;
    thread_local! {
        static VIEWS: RefCell<Option<IViews>> = const { RefCell::new(None) };
    }
    let connect = || unsafe {
        let mut out = std::ptr::null_mut();
        CoCreateInstance(&SHELL, std::ptr::null_mut(), LOCAL_SERVER, &IServices::IID, &mut out).ok().ok()?;
        let services = IServices::from_raw(out);
        let mut out = std::ptr::null_mut();
        services.QueryService(&IViews::IID, &IViews::IID, &mut out).ok().ok()?;
        Some(IViews::from_raw(out))
    };
    let ask = |views: &IViews| unsafe {
        let mut out = std::ptr::null_mut();
        views.GetViewOfWindow(window, &mut out).ok().ok()?;
        (!out.is_null()).then(|| IView::from_raw(out))
    };
    // A copy, as other things can happen on this thread while Explorer answers.
    let views = VIEWS.with_borrow(Clone::clone);
    // Explorer may have restarted since, and with it the one that answers.
    views.as_ref().and_then(ask).or_else(|| {
        let views = connect();
        VIEWS.set(views.clone());
        views.as_ref().and_then(ask)
    })
}
