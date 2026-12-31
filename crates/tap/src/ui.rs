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
const PICK_TIMER: usize = 2;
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

/// The thread whose elements are ours to style: the taskbar's in Explorer, the one of the main
/// window in the Start menu. 0 while there is none.
pub fn home_thread() -> u32 {
    unsafe {
        let ours = GetCurrentProcessId();
        let mut window = std::ptr::null_mut();
        for class in [w!("Shell_TrayWnd"), w!("Windows.UI.Core.CoreWindow")] {
            loop {
                window = FindWindowExW(std::ptr::null_mut(), window, class, PCWSTR::null());
                if window.is_null() {
                    break;
                }
                let mut process = 0;
                let thread = GetWindowThreadProcessId(window, &mut process);
                if process == ours {
                    return thread;
                }
            }
        }
        0
    }
}

/// Creates the message window. Must run on the home thread.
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

/// While an element is being picked, looks many times a second at the keys and for new menus.
pub fn watch_picking(on: bool) {
    let hwnd = WINDOW.load(Ordering::Acquire) as HWND;
    unsafe {
        if on {
            _ = SetTimer(hwnd, PICK_TIMER, 40, None);
        } else {
            _ = KillTimer(hwnd, PICK_TIMER);
        }
    }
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
        WM_TIMER if w == PICK_TIMER => {
            guard((), || engine::with_state(State::keep_picking));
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

/// Where on the screen a window goes when it is minimized: left, top, right, bottom. Windows itself asks the taskbar this
/// way.
pub fn button_of(window: isize) -> Option<[i32; 4]> {
    #[repr(C)]
    struct Info {
        window: isize,
        at: [i16; 8],
    }
    const HSHELL_GETMINRECT: usize = 5;
    unsafe {
        let inside = |of, class| FindWindowExW(of, std::ptr::null_mut(), class, PCWSTR::null());
        let list = inside(inside(FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()), w!("ReBarWindow32")), w!("MSTaskSwWClass"));
        let mut info = Info { window, at: [0; 8] };
        let mut answer = 0;
        SendMessageTimeoutW(list, RegisterWindowMessageW(w!("SHELLHOOK")), HSHELL_GETMINRECT, &raw mut info as isize, 2, 100, &mut answer);
        let [left, top, right, bottom, ..] = info.at.map(i32::from);
        (answer != 0 && right > left).then_some([left, top, right, bottom])
    }
}
