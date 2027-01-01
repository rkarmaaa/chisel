//! Getting work onto the taskbar's UI thread.

use crate::bindings::*;
use crate::engine::{self, State};
use crate::guard;
use std::sync::Mutex;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows_core::{PCWSTR, w};

const WM_TASK: u32 = 0x8000 + 1; // WM_APP + 1
const WM_SETTLE: u32 = 0x8000 + 2;
const WM_TIMER: u32 = 0x113;
const WAKE_TIMER: usize = 1;
const PICK_TIMER: usize = 2;
const BRING_TIMER: usize = 3;
const ROOM_TIMER: usize = 4;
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

/// Looks at the room around a hidden bar once Windows is done with it.
pub fn room_later() {
    unsafe { _ = SetTimer(WINDOW.load(Ordering::Acquire) as HWND, ROOM_TIMER, 400, None) };
}

/// Where the window of the hidden icons is to go.
struct Bring {
    middle: i32,
    room: [i32; 4],
    dpi: u32,
    /// How many times to look for it still.
    left: u32,
}
static BRING: Mutex<Option<Bring>> = Mutex::new(None);

/// Moves the window of the hidden icons, which Windows opens on the main monitor, once it is there.
pub fn bring_hidden_icons(middle: i32, room: [i32; 4], dpi: u32) {
    *BRING.lock().unwrap() = Some(Bring { middle, room, dpi, left: 40 });
    unsafe { _ = SetTimer(WINDOW.load(Ordering::Acquire) as HWND, BRING_TIMER, 15, None) };
}

fn keep_bringing() {
    const GAP: i32 = 12;
    const NO_ORDER_NO_FOCUS: u32 = 4 | 0x10;
    let mut bring = BRING.lock().unwrap();
    let left = bring.as_mut().map_or(0, |b| {
        b.left -= 1;
        b.left
    });
    unsafe {
        let window = FindWindowW(w!("TopLevelWindowForOverflowXamlIsland"), PCWSTR::null());
        if let Some(Bring { middle, room, dpi, .. }) = *bring
            && !window.is_null()
            && IsWindowVisible(window).as_bool()
        {
            let mut r = RECT::default();
            _ = GetWindowRect(window, &mut r);
            // What is in it is drawn at the scale of its new monitor, and the window itself stays as it was.
            let now = GetDpiForWindow(window).max(1);
            let [width, height] = [r.right - r.left, r.bottom - r.top].map(|n| n * dpi as i32 / now as i32);
            let x = (middle - width / 2).clamp(room[0], (room[2] - width).max(room[0]));
            let y = room[3] - height - GAP;
            if (r.left, r.top) != (x, y) {
                _ = SetWindowPos(window, std::ptr::null_mut(), x, y, width, height, NO_ORDER_NO_FOCUS);
            }
        }
        if left == 0 {
            *bring = None;
            _ = KillTimer(WINDOW.load(Ordering::Acquire) as HWND, BRING_TIMER);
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
        WM_TIMER if w == BRING_TIMER => {
            guard((), keep_bringing);
            0
        }
        WM_TIMER if w == ROOM_TIMER => {
            unsafe { _ = KillTimer(hwnd, w) };
            guard((), || engine::with_state(|s| s.keep_room()));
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
