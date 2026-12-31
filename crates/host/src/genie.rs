//! The genie effect: a window that is minimized pours into its button on the taskbar.
//!
//! Nothing is copied and nothing is drawn here. Windows can show a live picture of a window in another: many of them, each
//! of one slice, make a picture that bends, and the graphics card does the rest. Off, none of this runs; on, a thread
//! sleeps until Windows says that a window was minimized.
//!
//! Windows' own animation has to be off beforehand for each window, as nothing stops it once it has begun. It is back
//! while the window is minimized, for when it returns, and when Chisel leaves.

use crate::bindings::*;
use crate::update;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows_core::{BOOL, HRESULT, Interface, PCSTR, PCWSTR, w};

const SLICES: usize = 40;
/// Milliseconds the effect takes, unless the person chose otherwise, and what can be chosen.
const LONG: u64 = 420;
const LENGTHS: std::ops::RangeInclusive<u64> = 100..=1500;
/// How long Windows takes to open a window or to bring one back.
const OPENING: u32 = 400;
/// An event older than this comes from many windows minimized at once.
const LATE: u32 = 120;

const WM_QUIT: u32 = 0x12;
const WM_TIMER: u32 = 0x113;
const EVENT_FOREGROUND: u32 = 3;
const EVENT_MOVED: u32 = 0xB;
const EVENT_MINIMIZED: u32 = 0x16;
const EVENT_RESTORED: u32 = 0x17;

thread_local! {
    /// Windows that have just appeared, until they have settled.
    static NEW: RefCell<Vec<HWND>> = const { RefCell::new(vec![]) };
    static GLASS: RefCell<Option<Glass>> = const { RefCell::new(None) };
}

type Ask = Box<dyn Fn(String) -> bool + Send + Sync>;
static ASK: OnceLock<Ask> = OnceLock::new();
static ANSWER: Mutex<Option<Sender<Option<RECT>>>> = Mutex::new(None);
static THREAD: AtomicU32 = AtomicU32::new(0);
/// The windows whose own animation is off, and where each was seen last.
static QUIET: Mutex<Option<HashMap<isize, RECT>>> = Mutex::new(None);

pub fn is_on() -> bool {
    update::recall("genie") == true
}

/// How many milliseconds it takes.
pub fn long() -> u64 {
    update::recall("genieLong").as_u64().map_or(LONG, |n| n.clamp(*LENGTHS.start(), *LENGTHS.end()))
}

pub fn set_long(ms: &str) -> Result<(), String> {
    let ms = ms.parse().ok().filter(|n| LENGTHS.contains(n)).ok_or("La durata va da 100 a 1500 ms")?;
    update::remember("genieLong", json!(ms))
}

/// `ask` sends a message to the taskbar, which knows where the buttons are.
pub fn start(ask: impl Fn(String) -> bool + Send + Sync + 'static) {
    _ = ASK.set(Box::new(ask));
    if is_on() {
        run();
    }
}

pub fn set(on: bool) -> Result<(), String> {
    update::remember("genie", json!(on))?;
    if on { run() } else { stop() }
    Ok(())
}

/// Gives every window its animation back. Also called when Chisel leaves.
pub fn stop() {
    let thread = THREAD.swap(0, Ordering::AcqRel);
    if thread != 0 {
        unsafe { _ = PostThreadMessageW(thread, WM_QUIT, 0, 0) };
    }
    for window in QUIET.lock().unwrap().take().unwrap_or_default().into_keys() {
        animate(window, true);
    }
}

/// Listens to what the taskbar says. Returns whether it was for here.
pub fn hear(line: &str) -> bool {
    if !line.ends_with(r#""t":"where"}"#) {
        return false;
    }
    let r = serde_json::from_str::<Value>(line).ok().and_then(|m| {
        let n = |i: usize| m["r"][i].as_i64().map(|n| n as i32);
        Some(RECT { left: n(0)?, top: n(1)?, right: n(2)?, bottom: n(3)? })
    });
    if let Some(answer) = ANSWER.lock().unwrap().take() {
        _ = answer.send(r);
    }
    true
}

fn run() {
    if THREAD.load(Ordering::Acquire) != 0 {
        return;
    }
    *QUIET.lock().unwrap() = Some(HashMap::new());
    std::thread::spawn(|| unsafe {
        THREAD.store(GetCurrentThreadId(), Ordering::Release);
        let glass = functions().and_then(|_| Glass::new());
        if glass.is_none() {
            // Windows without what this needs keeps its own animation.
            THREAD.store(0, Ordering::Release);
            return;
        }
        GLASS.set(glass);
        let hooks = [EVENT_FOREGROUND, EVENT_MOVED, EVENT_MINIMIZED, EVENT_RESTORED].map(|e| SetWinEventHook(e, e, std::ptr::null_mut(), Some(heard), 0, 0, 0));
        _ = EnumWindows(Some(each), 0);
        let mut m = MSG::default();
        while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0).as_bool() {
            if m.message == WM_TIMER {
                _ = KillTimer(std::ptr::null_mut(), m.wParam);
                NEW.take().into_iter().for_each(see);
            }
        }
        for hook in hooks {
            _ = UnhookWinEvent(hook);
        }
        GLASS.set(None);
    });
}

unsafe extern "system" fn each(window: HWND, _: LPARAM) -> BOOL {
    see(window);
    true.into()
}

unsafe extern "system" fn heard(_: HWINEVENTHOOK, event: u32, window: HWND, object: i32, _: i32, _: u32, time: u32) {
    if object != 0 {
        return;
    }
    match event {
        EVENT_MINIMIZED => GLASS.with_borrow_mut(|glass| {
            if let Some(glass) = glass {
                if unsafe { GetTickCount() }.wrapping_sub(time) < LATE {
                    _ = pour(glass, window);
                }
                settle(glass, window);
            }
        }),
        EVENT_MOVED => see(window),
        // Its own animation first, whether it is new or coming back.
        _ => {
            NEW.with_borrow_mut(|new| new.push(window));
            unsafe { SetTimer(std::ptr::null_mut(), 0, OPENING, None) };
        }
    }
}

/// Windows' own animation of one window. False for those of programs that run as administrator, which stay as they are.
fn animate(window: isize, on: bool) -> bool {
    let off = BOOL::from(!on);
    unsafe { DwmSetWindowAttribute(window as HWND, DWMWA_TRANSITIONS_FORCEDISABLED as u32, (&raw const off).cast(), 4) }.is_ok()
}

/// Notes where a window is, if it is one that can be minimized.
fn see(window: HWND) {
    const WS_MINIMIZEBOX: isize = 0x20000;
    let mut at = RECT::default();
    unsafe {
        let one = IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool() && GetWindowLongPtrW(window, GWL_STYLE) & WS_MINIMIZEBOX != 0;
        if !one || DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&raw mut at).cast(), size_of::<RECT>() as u32).is_err() {
            return;
        }
    }
    let mut quiet = QUIET.lock().unwrap();
    let Some(quiet) = quiet.as_mut() else { return };
    quiet.retain(|w, _| unsafe { IsWindow(*w as HWND) }.as_bool());
    if quiet.contains_key(&(window as isize)) || animate(window as isize, false) {
        quiet.insert(window as isize, at);
    }
}

/// Where a window was, given the size of its picture: it can have been moved by the keyboard since it was seen.
fn place(window: HWND, seen: RECT, (width, height): (i32, i32)) -> RECT {
    const WPF_RESTORETOMAXIMIZED: u32 = 2;
    let same = |r: &RECT| (r.right - r.left - width).abs() < 3 && (r.bottom - r.top - height).abs() < 3;
    unsafe {
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        _ = GetWindowPlacement(window, &mut p);
        let mut screen = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        _ = GetMonitorInfoW(MonitorFromRect(&seen, 2), &mut screen);
        let around = if p.flags & WPF_RESTORETOMAXIMIZED != 0 {
            screen.rcWork
        } else if same(&seen) {
            return seen;
        } else {
            p.rcNormalPosition
        };
        // The borders nobody sees are on both sides and below.
        let left = (around.left + around.right - width) / 2;
        RECT { left, top: around.top, right: left + width, bottom: around.top + height }
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The left and right end of a slice, at its upper and its lower edge.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Edge {
    left: f32,
    right: f32,
    y: f32,
}

/// Where the upper edge of a slice is at a moment from 0 to 1; the lower one is that of the next. First the window grows a
/// neck that reaches the button, then runs down it.
fn bend(from: &RECT, to: &RECT, time: f32, slice: usize) -> Edge {
    let between = |a: i32, b: i32, t: f32| a as f32 + (b - a) as f32 * t;
    let (neck, run) = (ease(time / 0.45), ease((time - 0.25) / 0.75));
    let (top, bottom) = (between(from.top, to.top, run), between(from.bottom, to.top, neck));
    let y = top + (bottom - top) * slice as f32 / SLICES as f32;
    let near = neck * ease((y - from.top as f32) / (to.top - from.top).max(1) as f32);
    // As wide as an icon at the end.
    let inside = (to.right - to.left) / 4;
    Edge { left: between(from.left, to.left + inside, near), right: between(from.right, to.right - inside, near), y }
}

/// The matrix that takes a picture of `width` by `height` between two edges, as if seen in perspective. By rows.
fn between_edges(width: f32, height: f32, up: Edge, down: Edge) -> [[f32; 4]; 4] {
    let (above, below) = ((up.right - up.left).max(0.1), (down.right - down.left).max(0.1));
    // How much farther away the lower edge is.
    let far = above / below;
    [
        [above / width, 0.0, 0.0, 0.0],
        [(down.left * far - up.left) / height, (down.y * far - up.y) / height, 0.0, (far - 1.0) / height],
        [0.0, 0.0, 1.0, 0.0],
        [up.left, up.y, 0.0, 1.0],
    ]
}

type SharedVisual = unsafe extern "system" fn(HWND, HWND, u32, *const DWM_THUMBNAIL_PROPERTIES, *mut c_void, *mut *mut c_void, *mut HTHUMBNAIL) -> HRESULT;
type SourceSize = unsafe extern "system" fn(HWND, BOOL, *mut SIZE) -> HRESULT;

type Function = unsafe extern "system" fn() -> isize;

/// Two functions that Windows uses for its own previews, and has only by number.
fn functions() -> Option<(SharedVisual, SourceSize)> {
    const SHARED_VISUAL: usize = 147;
    const SOURCE_SIZE: usize = 162;
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
    unsafe {
        let dwm = LoadLibraryExW(w!("dwmapi.dll"), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        let find = |number: usize| GetProcAddress(dwm, PCSTR(number as _));
        let make = std::mem::transmute::<Function, SharedVisual>(find(SHARED_VISUAL)?);
        Some((make, std::mem::transmute::<Function, SourceSize>(find(SOURCE_SIZE)?)))
    }
}

/// The glass over the screen, hidden until a window is minimized, with what is on it.
struct Glass {
    window: HWND,
    device: IDCompositionDesktopDevice,
    root: IDCompositionVisual2,
    /// Its picture stays until this goes.
    _target: IDCompositionTarget,
    slices: Vec<Slice>,
}

struct Slice {
    picture: HTHUMBNAIL,
    visual: IDCompositionVisual2,
    matrix: IDCompositionMatrixTransform3D,
}

impl Drop for Slice {
    fn drop(&mut self) {
        unsafe { _ = DwmUnregisterThumbnail(self.picture) };
    }
}

impl Drop for Glass {
    fn drop(&mut self) {
        self.slices.clear();
        unsafe { _ = DestroyWindow(self.window) };
    }
}

impl Glass {
    fn new() -> Option<Self> {
        unsafe {
            let none: HWND = std::ptr::null_mut();
            // No surface of its own, nothing to click, never in front of the person.
            let style = WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
            let mut device = none.cast();
            DCompositionCreateDevice2(none.cast(), &IDCompositionDesktopDevice::IID, &mut device).ok().ok()?;
            let device = IDCompositionDesktopDevice::from_raw(device);
            let root = device.CreateVisual().ok()?;
            // Soft edges would let what is behind show between one slice and the next.
            root.SetBorderMode(DCOMPOSITION_BORDER_MODE_HARD).ok().ok()?;
            let window = CreateWindowExW(style as u32, w!("Static"), PCWSTR::null(), WS_POPUP, 0, 0, 0, 0, none, none.cast(), none.cast(), none.cast());
            let target = device.CreateTargetForHwnd(window, true).ok()?;
            target.SetRoot(&root).ok().ok()?;
            _ = device.Commit();
            Some(Self { window, device, root, _target: target, slices: vec![] })
        }
    }

    /// Adds the slice of a window that goes from one row to another.
    fn add(&mut self, of: HWND, make: SharedVisual, width: i32, from: i32, to: i32) -> Option<()> {
        const ENABLE_3D: u32 = 0x400_0000;
        let p = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: (DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_VISIBLE) as u32 | ENABLE_3D,
            rcDestination: RECT { left: 0, top: 0, right: width, bottom: to - from },
            rcSource: RECT { left: 0, top: from, right: width, bottom: to },
            fVisible: true.into(),
            ..Default::default()
        };
        unsafe {
            let (mut visual, mut picture) = (std::ptr::null_mut(), std::ptr::null_mut());
            make(self.window, of, 2, &p, self.device.as_raw(), &mut visual, &mut picture).ok().ok()?;
            let visual = IDCompositionVisual2::from_raw(visual);
            let matrix = self.device.CreateMatrixTransform3D().ok()?;
            visual.SetEffect(&matrix).ok().ok()?;
            self.root.AddVisual(&visual, false, None).ok().ok()?;
            self.slices.push(Slice { picture, visual, matrix });
        }
        Some(())
    }

    /// Puts all of them in place, in a single frame.
    fn bend(&self, from: &RECT, to: &RECT, time: f32, size: SIZE) {
        for (i, slice) in self.slices.iter().enumerate() {
            let (up, mut down) = (bend(from, to, time, i), bend(from, to, time, i + 1));
            // A little over the next one, or what is behind would show between the two.
            down.y += 1.5;
            put(&slice.matrix, between_edges(size.cx as f32, (row(size, i + 1) - row(size, i)) as f32, up, down));
        }
        unsafe { _ = self.device.Commit() };
    }
}

/// The first row of a slice.
fn row(size: SIZE, slice: usize) -> i32 {
    size.cy * slice as i32 / SLICES as i32
}

fn put(matrix: &IDCompositionMatrixTransform3D, m: [[f32; 4]; 4]) {
    // The same sixteen numbers, one after the other.
    unsafe { _ = matrix.SetMatrix((&raw const m).cast()) };
}

/// Asks the taskbar where the button of a window is.
fn ask_button(window: HWND) -> Option<Receiver<Option<RECT>>> {
    let (tx, rx) = channel();
    *ANSWER.lock().unwrap() = Some(tx);
    ASK.get()?(json!({ "t": "where", "window": window as isize }).to_string()).then_some(rx)
}

fn pour(glass: &mut Glass, window: HWND) -> Option<()> {
    // Whoever has turned off the animations of Windows wants none of this either.
    const SPI_GETANIMATION: u32 = 0x48;
    let mut wanted = [8u32, 1];
    unsafe { _ = SystemParametersInfoW(SPI_GETANIMATION, 8, wanted.as_mut_ptr().cast(), 0) };
    if wanted[1] == 0 {
        return None;
    }
    let seen = *QUIET.lock().unwrap().as_ref()?.get(&(window as isize))?;
    let (make, size_of) = functions()?;
    unsafe {
        let desk = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|n| GetSystemMetrics(n));
        let shift = |r: RECT| RECT { left: r.left - desk[0], right: r.right - desk[0], top: r.top - desk[1], bottom: r.bottom - desk[1] };
        let mut size = SIZE::default();
        size_of(window, false.into(), &mut size).ok().ok()?;
        let from = shift(place(window, seen, (size.cx, size.cy)));
        // All of it where it was, at once: it must not leave the screen while the rest is made ready.
        glass.add(window, make, size.cx, 0, size.cy)?;
        let whole = glass.slices.pop()?;
        let edge = |y: i32| Edge { left: from.left as f32, right: from.right as f32, y: y as f32 };
        put(&whole.matrix, between_edges(size.cx as f32, size.cy as f32, edge(from.top), edge(from.bottom)));
        _ = glass.device.Commit();
        _ = SetWindowPos(glass.window, HWND_TOPMOST, desk[0], desk[1], desk[2], desk[3], (SWP_NOACTIVATE | SWP_SHOWWINDOW) as u32);
        // The button is looked for meanwhile. Without one, below the middle of the window.
        let button = ask_button(window);
        for i in 0..SLICES {
            glass.add(window, make, size.cx, row(size, i), row(size, i + 1))?;
        }
        let middle = (from.left + from.right) / 2;
        let below = RECT { left: middle - 24, top: desk[3] - 48, right: middle + 24, bottom: desk[3] };
        let to = button.and_then(|b| b.recv_timeout(Duration::from_millis(80)).ok()?).map_or(below, shift);
        _ = glass.root.RemoveVisual(&whole.visual);
        glass.bend(&from, &to, 0.0, size);
        drop(whole);
        let long = long() as f32 / 1000.0;
        let start = Instant::now();
        // Not while the window is already back.
        while THREAD.load(Ordering::Acquire) != 0 && IsIconic(window).as_bool() {
            let time = start.elapsed().as_secs_f32() / long;
            if time >= 1.0 {
                break;
            }
            glass.bend(&from, &to, time, size);
            _ = DwmFlush();
        }
    }
    Some(())
}

/// Clears the glass, however far the effect got, and lets the window come back the way Windows has it.
fn settle(glass: &mut Glass, window: HWND) {
    unsafe {
        _ = ShowWindow(glass.window, SW_HIDE);
        _ = glass.root.RemoveAllVisuals();
        glass.slices.clear();
        _ = glass.device.Commit();
    }
    if let Some(quiet) = QUIET.lock().unwrap().as_mut()
        && quiet.remove(&(window as isize)).is_some()
    {
        animate(window as isize, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slices_lie_between_their_edges() {
        let from = RECT { left: 100, top: 50, right: 1100, bottom: 850 };
        let to = RECT { left: 600, top: 1000, right: 644, bottom: 1048 };
        assert_eq!(bend(&from, &to, 0.0, 0), Edge { left: 100.0, right: 1100.0, y: 50.0 });
        assert_eq!(bend(&from, &to, 1.0, SLICES), Edge { left: 611.0, right: 633.0, y: 1000.0 });
        let (up, down) = (bend(&from, &to, 0.4, 10), bend(&from, &to, 0.4, 11));
        assert!(up.left < down.left && up.right > down.right && up.y < down.y);
        let m = between_edges(1000.0, 20.0, up, down);
        let at = |x: f32, y: f32| {
            let n = |c: usize| x * m[0][c] + y * m[1][c] + m[3][c];
            (n(0) / n(3), n(1) / n(3))
        };
        for ((x, y), (wx, wy)) in [(at(0.0, 0.0), (up.left, up.y)), (at(1000.0, 0.0), (up.right, up.y)), (at(0.0, 20.0), (down.left, down.y)), (at(1000.0, 20.0), (down.right, down.y))] {
            assert!((x - wx).abs() < 0.1 && (y - wy).abs() < 0.1, "{x} {y} {wx} {wy}");
        }
    }
}
