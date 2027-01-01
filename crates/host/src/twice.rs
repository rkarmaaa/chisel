//! Double clicks on the title of the window in front, heard of before the window hears of them.
//!
//! When a window says it changed, its first frame is already on its way to the screen. So the second click is held back for
//! the few frames a picture needs to take the place of the window (`zoom.rs`), and only then is it handed on.
//!
//! Windows asks a mouse hook at every move, and waits for the answer. So there is one only while the pointer is over a
//! title, on a thread that does nothing else, and not at all while something fills the screen, such as a game.

use crate::bindings::*;
use crate::zoom;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst};
use windows_core::PCWSTR;

/// Milliseconds between two looks at where the pointer is, and how much later is fine too.
const LOOK: u32 = 100;
const SLACK: u32 = 32;
/// How tall a title is at a scale of 100%, at most.
const TITLE: f32 = 48.0;

/// The thread that listens, and the one of the effects.
static THREAD: AtomicU32 = AtomicU32::new(0);
static OWNER: AtomicU32 = AtomicU32::new(0);
/// The window whose title it is about, or none.
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// What gets the second click: the window, or the part of it that has the title. None while it can't be held back.
static TITLED: AtomicIsize = AtomicIsize::new(0);
/// A first click came, and a second one that was held back. Where it was is in `AT`.
static ONCE: AtomicBool = AtomicBool::new(false);
static TWICE: AtomicBool = AtomicBool::new(false);
static AT: AtomicIsize = AtomicIsize::new(0);
/// Who the one that was held back is for, whatever happens meanwhile.
static FOR: AtomicIsize = AtomicIsize::new(0);

thread_local! {
    static HOOK: Cell<HHOOK> = const { Cell::new(std::ptr::null_mut()) };
    /// The last time the button went down, and where.
    static DOWN: Cell<Option<(u32, POINT)>> = const { Cell::new(None) };
    /// The button went down for us, so it goes up for us too.
    static HELD: Cell<bool> = const { Cell::new(false) };
}

/// Called by the thread of the effects, which hears of the clicks with `turn`.
pub fn start() {
    OWNER.store(unsafe { GetCurrentThreadId() }, SeqCst);
    std::thread::spawn(|| unsafe {
        let mut m = MSG::default();
        // Makes the queue before anybody writes to it.
        _ = PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, PM_NOREMOVE as u32);
        THREAD.store(GetCurrentThreadId(), SeqCst);
        _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        let mut timer = 0;
        loop {
            let window = WINDOW.load(SeqCst);
            if window == 0 && timer != 0 {
                _ = KillTimer(std::ptr::null_mut(), timer);
                timer = 0;
            } else if window != 0 && timer == 0 {
                timer = SetCoalescableTimer(std::ptr::null_mut(), 0, LOOK, None, SLACK);
            }
            listen(is_over_title(window as HWND) || HELD.get());
            if !GetMessageW(&mut m, std::ptr::null_mut(), 0, 0).as_bool() {
                break;
            }
        }
        listen(false);
        // Another one may have begun.
        _ = THREAD.compare_exchange(GetCurrentThreadId(), 0, SeqCst, SeqCst);
    });
}

pub fn stop() {
    follow(std::ptr::null_mut());
    unsafe { _ = PostThreadMessageW(THREAD.load(SeqCst), WM_QUIT as u32, 0, 0) };
}

/// From now on it's about this window, or about none.
pub fn follow(window: HWND) {
    if WINDOW.swap(window as isize, SeqCst) != window as isize {
        TITLED.store(0, SeqCst);
        wake(&THREAD);
    }
}

fn wake(thread: &AtomicU32) {
    unsafe { _ = PostThreadMessageW(thread.load(SeqCst), 0, 0, 0) };
}

fn listen(on: bool) {
    if on == HOOK.get().is_null() {
        unsafe {
            if on {
                HOOK.set(SetWindowsHookExW(WH_MOUSE_LL, Some(moused), GetModuleHandleW(PCWSTR::null()), 0));
            } else {
                _ = UnhookWindowsHookEx(HOOK.replace(std::ptr::null_mut()));
                DOWN.set(None);
            }
        }
    }
}

fn is_over_title(window: HWND) -> bool {
    let (mut r, mut mouse) = (RECT::default(), POINT::default());
    !window.is_null()
        && unsafe { GetCursorPos(&mut mouse).as_bool() && GetWindowRect(window, &mut r).as_bool() }
        && (r.left..r.right).contains(&mouse.x)
        && (r.top..r.top + (TITLE * unsafe { GetDpiForWindow(window) } as f32 / 96.0) as i32).contains(&mouse.y)
}

/// Whether two clicks are close enough to be a double one.
fn is_near(a: POINT, b: POINT) -> bool {
    let [w, h] = [SM_CXDOUBLECLK, SM_CYDOUBLECLK].map(|n| unsafe { GetSystemMetrics(n) });
    (a.x - b.x).abs() <= w / 2 && (a.y - b.y).abs() <= h / 2
}

/// Windows waits for this, so it only takes note.
unsafe extern "system" fn moused(code: i32, message: WPARAM, about: LPARAM) -> LRESULT {
    if code >= 0 && message as i32 != WM_MOUSEMOVE {
        let about = unsafe { &*(about as *const MSLLHOOKSTRUCT) };
        if pressed(message as i32, about.pt, about.time) {
            return 1;
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, message, about) }
}

/// Whether a click is held back.
fn pressed(message: i32, mouse: POINT, time: u32) -> bool {
    let close = |(when, at): (u32, POINT)| time.wrapping_sub(when) < unsafe { GetDoubleClickTime() } && is_near(at, mouse);
    match message {
        WM_LBUTTONDOWN => {
            let second = DOWN.replace(Some((time, mouse))).is_some_and(close);
            let titled = TITLED.swap(0, SeqCst);
            if second && titled != 0 && unsafe { GetForegroundWindow() } as isize == WINDOW.load(SeqCst) {
                DOWN.set(None);
                HELD.set(true);
                AT.store(pack(mouse), SeqCst);
                FOR.store(titled, SeqCst);
                TWICE.store(true, SeqCst);
                wake(&OWNER);
                return true;
            }
            false
        }
        WM_LBUTTONUP if HELD.replace(false) => true,
        WM_LBUTTONUP => {
            if DOWN.get().is_some_and(close) {
                AT.store(pack(mouse), SeqCst);
                ONCE.store(true, SeqCst);
                wake(&OWNER);
            }
            false
        }
        _ => {
            DOWN.set(None);
            false
        }
    }
}

/// A point the way the messages of the mouse have it.
pub fn pack(at: POINT) -> isize {
    ((at.y as u32) << 16 | at.x as u32 & 0xFFFF) as i32 as isize
}

fn unpack(at: isize) -> POINT {
    POINT { x: at as i16 as i32, y: (at >> 16) as i16 as i32 }
}

pub fn is_waiting() -> bool {
    ONCE.load(SeqCst) || TWICE.load(SeqCst)
}

/// Does what the clicks ask for, on the thread of the effects.
pub fn turn() {
    if ONCE.swap(false, SeqCst)
        && let Some(title) = zoom::title_at(WINDOW.load(SeqCst) as HWND, unpack(AT.load(SeqCst)))
        // One that runs as administrator wouldn't take a click from here.
        && unsafe { PostMessageW(title, 0, 0, 0) }.as_bool()
    {
        TITLED.store(title as isize, SeqCst);
    }
    if TWICE.swap(false, SeqCst) {
        zoom::cover();
        // A window that was told to hide still shows for as many frames.
        for _ in 0..3 {
            unsafe { _ = DwmFlush() };
        }
        let title = FOR.load(SeqCst) as HWND;
        unsafe { _ = PostMessageW(title, WM_NCLBUTTONDBLCLK as u32, HTCAPTION as usize, AT.load(SeqCst)) };
        zoom::let_go();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_survives_the_way_there_and_back() {
        // A monitor on the left or above has negative ones.
        for (x, y) in [(0, 0), (3839, 20), (-1200, 15), (100, -700)] {
            let back = unpack(pack(POINT { x, y }));
            assert_eq!((back.x, back.y), (x, y));
        }
    }
}
