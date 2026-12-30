//! Getting work onto the taskbar's UI thread.

use crate::bindings::*;
use crate::engine::{self, State};
use crate::guard;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows_core::{PCWSTR, w};

const WM_TASK: u32 = 0x8000 + 1; // WM_APP + 1
const WM_SETTLE: u32 = 0x8000 + 2;
const WM_TIMER: u32 = 0x113;
const WAKE_TIMER: usize = 1;
const HWND_MESSAGE: isize = -3;

type Task = Box<dyn FnOnce(&mut State) + Send>;

static WINDOW: AtomicIsize = AtomicIsize::new(0);

pub fn pin_module() {
    const PIN_FROM_ADDRESS: u32 = 1 | 4;
    let mut module = std::ptr::null_mut();
    unsafe { _ = GetModuleHandleExW(PIN_FROM_ADDRESS, PCWSTR(pin_module as *const u16), &mut module) };
}

pub fn module() -> HMODULE {
    const UNCHANGED_FROM_ADDRESS: u32 = 2 | 4;
    let mut module = std::ptr::null_mut();
    unsafe { _ = GetModuleHandleExW(UNCHANGED_FROM_ADDRESS, PCWSTR(module_anchor as *const u16), &mut module) };
    module
}
fn module_anchor() {}

/// The thread that owns the taskbar's windows, or 0 while there is no taskbar.
pub fn taskbar_thread() -> u32 {
    unsafe {
        let tray = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null());
        if tray.is_null() { 0 } else { GetWindowThreadProcessId(tray, std::ptr::null_mut()) }
    }
}

/// Creates the message window. Must run on the taskbar's thread.
pub fn create_window() {
    unsafe {
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: module().cast(),
            lpszClassName: w!("ChiselTap"),
            ..Default::default()
        };
        RegisterClassExW(&class);
        let hwnd = CreateWindowExW(
            0,
            w!("ChiselTap"),
            PCWSTR::null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE as HWND,
            std::ptr::null_mut(),
            module().cast(),
            std::ptr::null_mut(),
        );
        WINDOW.store(hwnd as isize, Ordering::Release);
    }
}

fn post_message(message: u32, data: isize) -> bool {
    let hwnd = WINDOW.load(Ordering::Acquire) as HWND;
    !hwnd.is_null() && unsafe { PostMessageW(hwnd, message, 0, data) }.as_bool()
}

/// Runs `task` on the taskbar's thread. Returns false if that isn't possible yet.
pub fn post(task: impl FnOnce(&mut State) + Send + 'static) -> bool {
    let raw = Box::into_raw(Box::new(Box::new(task) as Task));
    let sent = post_message(WM_TASK, raw as isize);
    if !sent {
        drop(unsafe { Box::from_raw(raw) });
    }
    sent
}

/// Asks for one pass over the elements that changed, after XAML is done with the current one.
pub fn post_settle() {
    post_message(WM_SETTLE, 0);
}

/// Checks the running indicators once Windows is done animating them.
pub fn wake_later() {
    let hwnd = WINDOW.load(Ordering::Acquire) as HWND;
    unsafe { _ = SetTimer(hwnd, WAKE_TIMER, 500, None) };
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_TASK => {
            let task = unsafe { Box::from_raw(l as *mut Task) };
            guard((), || engine::with_state(|s| task(s)));
            0
        }
        WM_SETTLE => {
            guard((), || engine::with_state(State::settle));
            0
        }
        WM_TIMER => {
            unsafe { _ = KillTimer(hwnd, w) };
            guard((), || {
                engine::with_state(|s| {
                    if s.wake_indicators() {
                        unsafe { _ = SetTimer(hwnd, WAKE_TIMER, 80, None) };
                    }
                })
            });
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, message, w, l) },
    }
}
