//! The genie effect: a window that is minimized pours into its button on the taskbar, and comes out of it when it is
//! opened or brought back.
//!
//! Nothing is copied and nothing is drawn here. Windows can show a live picture of a window in another: many of them, each
//! of one slice, make a picture that bends, and the graphics card does the rest. Off, none of this runs; on, a thread
//! sleeps until Windows says that a window was minimized or has come to the front.
//!
//! Windows' own animation has to be off beforehand for each window, as nothing stops it once it has begun. It is back
//! while the window is minimized, and when Chisel leaves. A window that opens is hidden for as long as its picture grows:
//! the animation of Windows, which begins with next to nothing, goes on behind and nobody sees it.

use chisel_core::say;
use crate::bindings::*;
use crate::away::{self, Away};
use crate::glass::{Edge, Glass, between_edges, desk, functions, is_wanted, put, shift};
use crate::{programs, update, twice, zoom};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows_core::BOOL;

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
    /// Every window that has been seen: one that isn't here has just been opened.
    static KNOWN: RefCell<HashSet<isize>> = RefCell::default();
    /// What was heard and not looked at yet: the event, its window and when.
    static WAITING: RefCell<VecDeque<(u32, HWND, u32)>> = RefCell::default();
    static BUSY: Cell<bool> = const { Cell::new(false) };
    pub static GLASS: RefCell<Option<Glass>> = const { RefCell::new(None) };
}

type Ask = Box<dyn Fn(String) -> bool + Send + Sync>;
static ASK: OnceLock<Ask> = OnceLock::new();
/// Who waits for the place of the button of which window.
static ANSWER: Mutex<Option<(isize, Sender<Place>)>> = Mutex::new(None);
static THREAD: AtomicU32 = AtomicU32::new(0);
/// Whether the thread is there for this too, and not only for windows that fill the screen.
static ON: AtomicBool = AtomicBool::new(false);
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
    let ms = ms.parse().ok().filter(|n| LENGTHS.contains(n)).ok_or_else(|| say!("The duration goes from 100 to 1500 ms", "La durata va da 100 a 1500 ms"))?;
    update::remember("genieLong", json!(ms))
}

/// Games stay as they are, unless the person wants otherwise.
pub fn skips_games() -> bool {
    update::recall("genieGames") != false
}

/// The programs left alone, each with its file name and its title.
pub fn skipped() -> Value {
    Some(update::recall("genieSkipped")).filter(Value::is_array).unwrap_or_else(|| json!([]))
}

pub fn set_games(skip: bool) -> Result<(), String> {
    update::remember("genieGames", json!(skip))?;
    again();
    Ok(())
}

pub fn set_skipped(list: &Value) -> Result<(), String> {
    let list = list.as_array().filter(|l| l.len() <= 200).ok_or_else(|| say!("The list of apps isn't valid", "L'elenco delle app non è valido"))?;
    let list: Vec<_> = list.iter().filter_map(|a| Some(json!({ "exe": a["exe"].as_str()?.to_lowercase(), "name": a["name"].as_str()? }))).collect();
    update::remember("genieSkipped", json!(list))?;
    again();
    Ok(())
}

/// Looks at every window anew.
pub fn again() {
    stop();
    run();
}

/// Whether an effect can go on: nobody has asked for it to end.
pub fn goes_on() -> bool {
    THREAD.load(Ordering::Acquire) != 0
}

/// Whether a window keeps the animation of Windows.
fn skips(window: HWND) -> bool {
    is_excluded(window) || skips_games() && fills_screen(window)
}

/// Whether it is of a program that was left out, or of a game.
pub fn is_excluded(window: HWND) -> bool {
    let Some(path) = programs::of(window) else { return false };
    let name = programs::name(&path);
    skipped().as_array().into_iter().flatten().any(|a| a["exe"].as_str().is_some_and(|e| e.eq_ignore_ascii_case(name))) || skips_games() && programs::is_game(&path)
}

/// Without a title and as big as the monitor: a game, or something that is watched.
pub fn fills_screen(window: HWND) -> bool {
    const WS_CAPTION: isize = 0xc0_0000;
    let mut at = RECT::default();
    let mut screen = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        _ = GetWindowRect(window, &mut at);
        _ = GetMonitorInfoW(MonitorFromRect(&at, 2), &mut screen);
        at == screen.rcMonitor && GetWindowLongPtrW(window, GWL_STYLE) & WS_CAPTION != WS_CAPTION
    }
}

/// `ask` sends a message to the taskbar, which knows where the buttons are.
pub fn start(ask: impl Fn(String) -> bool + Send + Sync + 'static) {
    _ = ASK.set(Box::new(ask));
    run();
}

pub fn set(on: bool) -> Result<(), String> {
    update::remember("genie", json!(on))?;
    again();
    Ok(())
}

/// Gives every window its animation back. Also called when Chisel leaves.
pub fn stop() {
    let thread = THREAD.swap(0, Ordering::AcqRel);
    if thread != 0 {
        unsafe { _ = PostThreadMessageW(thread, WM_QUIT, 0, 0) };
    }
    // Chisel can't leave while a window is hidden: the effect ends at once and shows it.
    away::wait();
    for window in QUIET.lock().unwrap().take().unwrap_or_default().into_keys() {
        animate(window, true);
    }
}

/// Listens to what the taskbar says. Returns whether it was for here.
pub fn hear(line: &str) -> bool {
    if !line.contains(r#""t":"where""#) {
        return false;
    }
    let Ok(m) = serde_json::from_str::<Value>(line) else { return false };
    let n = |i: usize| m["r"][i].as_i64().map(|n| n as i32);
    let at = (|| Some(RECT { left: n(0)?, top: n(1)?, right: n(2)?, bottom: n(3)? }))();
    // An answer that comes late is for a window that no longer matters.
    if let Some((_, answer)) = ANSWER.lock().unwrap().take_if(|(window, _)| m["window"] == *window) {
        _ = answer.send(Place { at, sure: m["sure"] == true });
    }
    true
}

/// One thread for both effects, and none when neither is wanted.
fn run() {
    if goes_on() || !is_on() && !zoom::is_on() {
        return;
    }
    ON.store(is_on(), Ordering::Release);
    *QUIET.lock().unwrap() = Some(HashMap::new());
    std::thread::spawn(|| unsafe {
        THREAD.store(GetCurrentThreadId(), Ordering::Release);
        // It sleeps nearly always, and what it's woken for can't wait for a frame.
        _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        let glass = functions().and_then(|_| Glass::new());
        if glass.is_none() {
            // Windows without what this needs keeps its own animation.
            THREAD.store(0, Ordering::Release);
            return;
        }
        // For the part of Windows that hides windows.
        _ = CoInitializeEx(std::ptr::null_mut(), 2);
        GLASS.set(glass);
        let wanted: &[u32] = if is_on() { &[EVENT_FOREGROUND, EVENT_MOVED, EVENT_MINIMIZED, EVENT_RESTORED] } else { &[EVENT_FOREGROUND] };
        let hooks: Vec<_> = wanted.iter().copied().map(|e| SetWinEventHook(e, e, std::ptr::null_mut(), Some(heard), 0, 0, 0)).collect();
        if is_on() {
            _ = EnumWindows(Some(each), 0);
        }
        if zoom::is_on() {
            twice::start();
        }
        alone(|| zoom::look_at(GetForegroundWindow()));
        let mut m = MSG::default();
        while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0).as_bool() {
            if m.message == WM_TIMER {
                alone(|| {
                    if !zoom::woke(m.wParam) {
                        _ = KillTimer(std::ptr::null_mut(), m.wParam);
                        NEW.take().into_iter().for_each(see);
                    }
                });
            }
            while twice::is_waiting() {
                alone(twice::turn);
            }
        }
        // Nothing that is heard from here on counts.
        BUSY.set(true);
        for hook in hooks {
            _ = UnhookWinEvent(hook);
        }
        twice::stop();
        zoom::leave();
        GLASS.set(None);
    });
}

unsafe extern "system" fn each(window: HWND, _: LPARAM) -> BOOL {
    see(window);
    KNOWN.with_borrow_mut(|k| _ = k.insert(window as isize));
    true.into()
}

/// No event of Windows has this number.
const STIRRED: u32 = 0;

/// What Windows says of its windows, for this effect and for the other.
pub unsafe extern "system" fn heard(_: HWINEVENTHOOK, event: u32, window: HWND, object: i32, _: i32, _: u32, time: u32) {
    // Programs move many a window that nobody asked about, and those mustn't take the place of the one that counts. They
    // are only a sign that something happens.
    let event = match event {
        zoom::EVENT_ORDERED => STIRRED,
        zoom::EVENT_PLACED if object == 0 && !zoom::is_in_front(window) => STIRRED,
        zoom::EVENT_HELD | zoom::EVENT_LET_GO => event,
        _ if object != 0 => return,
        _ => event,
    };
    WAITING.with_borrow_mut(|w| {
        // Of the steps of a window on the move the last one is enough.
        w.retain(|(e, ..)| event != *e || !matches!(event, zoom::EVENT_PLACED | STIRRED));
        w.push_back((event, window, time));
    });
    alone(|| {});
}

/// Does something on the thread of the effects, and then what was heard meanwhile. All that thread does goes through here:
/// whatever asks Explorer for something lets Windows go on telling while it waits, and what it tells must not come in
/// between, where the same things are in use.
fn alone(first: impl FnOnce()) {
    if BUSY.replace(true) {
        return;
    }
    first();
    while let Some((event, window, time)) = WAITING.with_borrow_mut(VecDeque::pop_front) {
        if event == zoom::EVENT_PLACED {
            zoom::placed(window, time);
            continue;
        }
        if event == STIRRED {
            zoom::stirred(time);
            continue;
        }
        if event == zoom::EVENT_HELD {
            zoom::held();
            continue;
        }
        if event == zoom::EVENT_LET_GO {
            zoom::let_go();
            continue;
        }
        if ON.load(Ordering::Acquire) {
            happened(event, window, time);
        }
        // Afterwards, as it takes a moment that an opening window doesn't have.
        if event == EVENT_FOREGROUND {
            zoom::look_at(window);
        }
    }
    BUSY.set(false);
    // The message that tells of a click can have got lost while Windows was asked for something.
    if twice::is_waiting() {
        unsafe { _ = PostThreadMessageW(GetCurrentThreadId(), 0, 0, 0) };
    }
}

fn happened(event: u32, window: HWND, time: u32) {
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
        _ if is_opening(event, window) && unsafe { GetTickCount() }.wrapping_sub(time) < LATE && !skips(window) => {
            GLASS.with_borrow_mut(|glass| {
                if let Some(glass) = glass {
                    _ = rise(glass, window);
                    settle(glass, window);
                }
            });
            see(window);
        }
        // Its own animation first, whether it is new or coming back.
        _ => {
            NEW.with_borrow_mut(|new| new.push(window));
            unsafe { SetTimer(std::ptr::null_mut(), 0, OPENING, None) };
        }
    }
}

/// Whether this is a window that comes back, or one that was not there before.
fn is_opening(event: u32, window: HWND) -> bool {
    let known = KNOWN.with_borrow_mut(|known| {
        // A program that hides its window instead of closing it opens it anew.
        known.retain(|w| *w == window as isize || unsafe { IsWindow(*w as HWND).as_bool() && IsWindowVisible(*w as HWND).as_bool() });
        !known.insert(window as isize)
    });
    (event == EVENT_RESTORED || !known) && can_minimize(window) && !is_cloaked(window)
}

/// Apps from the Store begin hidden, and so do windows on another desktop.
pub fn is_cloaked(window: HWND) -> bool {
    let mut cloaked = 0u32;
    unsafe { _ = DwmGetWindowAttribute(window, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), 4) };
    cloaked != 0
}

/// Whether it is there and is one of those that have a button on the bar.
pub fn can_minimize(window: HWND) -> bool {
    const WS_MINIMIZEBOX: isize = 0x20000;
    unsafe { IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool() && GetWindowLongPtrW(window, GWL_STYLE) & WS_MINIMIZEBOX != 0 }
}

/// Windows' own animation of one window. False for those of programs that run as administrator, which stay as they are.
fn animate(window: isize, on: bool) -> bool {
    let off = BOOL::from(!on);
    unsafe { DwmSetWindowAttribute(window as HWND, DWMWA_TRANSITIONS_FORCEDISABLED as u32, (&raw const off).cast(), 4) }.is_ok()
}

/// Notes where a window is, if it is one that can be minimized.
fn see(window: HWND) {
    let Some(at) = can_minimize(window).then(|| frame_of(window)).flatten() else { return };
    let mut quiet = QUIET.lock().unwrap();
    let Some(quiet) = quiet.as_mut() else { return };
    quiet.retain(|w, _| unsafe { IsWindow(*w as HWND) }.as_bool());
    if quiet.contains_key(&(window as isize)) || !skips(window) && animate(window as isize, false) {
        quiet.insert(window as isize, at);
    }
}

/// Without the borders nobody sees.
pub fn frame_of(window: HWND) -> Option<RECT> {
    let mut at = RECT::default();
    unsafe { DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&raw mut at).cast(), size_of::<RECT>() as u32) }.is_ok().then_some(at)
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

/// The first row of a slice.
fn row(size: SIZE, slice: usize) -> i32 {
    size.cy * slice as i32 / SLICES as i32
}

/// Puts all of them in place, in a single frame.
fn bend_all(glass: &Glass, from: &RECT, to: &RECT, time: f32, size: SIZE) {
    for (i, slice) in glass.slices.iter().enumerate() {
        let (up, mut down) = (bend(from, to, time, i), bend(from, to, time, i + 1));
        // A little over the next one, or what is behind would show between the two.
        down.y += 1.5;
        put(&slice.matrix, between_edges(size.cx as f32, (row(size, i + 1) - row(size, i)) as f32, up, down));
    }
    unsafe { _ = glass.device.Commit() };
}

/// What the taskbar answers: where a button is, or where it is going to be if it isn't there yet.
struct Place {
    at: Option<RECT>,
    sure: bool,
}

/// The button a window goes to or comes from. The bar makes the one of a program just started a little after its window,
/// and moves the others aside, so it is asked again while the window is on its way, which bends towards the answer.
struct Aim {
    window: HWND,
    desk: [i32; 4],
    /// Where the window heads now, and where it has to arrive.
    to: RECT,
    goal: RECT,
    sure: bool,
    answer: Option<Receiver<Place>>,
    asked: Instant,
}

impl Aim {
    fn new(window: HWND, from: &RECT, desk: [i32; 4]) -> Self {
        let to = below(from, &desk);
        let mut aim = Self { window, desk, to, goal: to, sure: false, answer: None, asked: Instant::now() };
        aim.ask();
        aim
    }

    fn ask(&mut self) {
        let (tx, rx) = channel();
        *ANSWER.lock().unwrap() = Some((self.window as isize, tx));
        let m = json!({ "t": "where", "window": self.window as isize, "app": away::app_of(self.window), "title": programs::title_of(self.window) });
        self.asked = Instant::now();
        self.answer = ASK.get().is_some_and(|ask| ask(m.to_string())).then_some(rx);
    }

    fn take(&mut self, place: Place) {
        self.answer = None;
        // Once it is known, a guess doesn't change it.
        if let Some(mut at) = place.at.filter(|_| place.sure || !self.sure) {
            if !place.sure && programs::is_bar_centered() {
                // One more app moves them all by half.
                let half = (at.right - at.left) / 2;
                (at.left, at.right) = (at.left - half, at.right - half);
            }
            self.goal = shift(&self.desk, at);
            self.sure = place.sure;
        }
    }

    /// Before the first frame: waits for an answer, for a moment.
    fn settle(&mut self, long: Duration) {
        if let Some(place) = self.answer.as_ref().and_then(|a| a.recv_timeout(long.saturating_sub(self.asked.elapsed())).ok()) {
            self.take(place);
        }
        self.to = self.goal;
    }

    /// At every frame.
    fn follow(&mut self) {
        const AGAIN: Duration = Duration::from_millis(60);
        if let Some(place) = self.answer.as_ref().and_then(|a| a.try_recv().ok()) {
            self.take(place);
        } else if self.asked.elapsed() > AGAIN {
            self.ask();
        }
        let near = |a: i32, b: i32| if (b - a).abs() < 4 { b } else { a + (b - a) / 4 };
        let (to, goal) = (self.to, self.goal);
        self.to = RECT { left: near(to.left, goal.left), top: near(to.top, goal.top), right: near(to.right, goal.right), bottom: near(to.bottom, goal.bottom) };
    }
}

// ---- The effect -------------------------------------------------------------------------------

/// Where the button goes when there is none: below the middle of the window.
fn below(from: &RECT, desk: &[i32; 4]) -> RECT {
    let middle = (from.left + from.right) / 2;
    RECT { left: middle - 24, top: desk[3] - 48, right: middle + 24, bottom: desk[3] }
}

/// The way back: a window comes out of its button.
fn rise(glass: &mut Glass, window: HWND) -> Option<()> {
    if !is_wanted() {
        return None;
    }
    let (make, size_of) = functions()?;
    let away = Away::new(window)?;
    let desk = desk();
    let mut size = SIZE::default();
    unsafe { size_of(window, false.into(), &mut size) }.ok().ok()?;
    let from = shift(&desk, place(window, frame_of(window)?, (size.cx, size.cy)));
    let mut aim = Aim::new(window, &from, desk);
    for i in 0..SLICES {
        glass.add(window, make, size.cx, row(size, i), row(size, i + 1))?;
    }
    aim.settle(Duration::from_millis(100));
    if !is_cloaked(window) {
        away.hide();
    }
    bend_all(glass, &from, &aim.to, 1.0, size);
    let long = long() as f32 / 1000.0;
    unsafe {
        glass.show(&desk);
        let start = Instant::now();
        while goes_on() && IsWindow(window).as_bool() && !IsIconic(window).as_bool() {
            let time = start.elapsed().as_secs_f32() / long;
            if time >= 1.0 {
                break;
            }
            if !is_cloaked(window) {
                away.hide();
            }
            aim.follow();
            bend_all(glass, &from, &aim.to, 1.0 - time, size);
            _ = DwmFlush();
        }
        bend_all(glass, &from, &aim.to, 0.0, size);
        // The window is there again before its picture goes.
        drop(away);
        _ = DwmFlush();
        _ = DwmFlush();
    }
    Some(())
}

fn pour(glass: &mut Glass, window: HWND) -> Option<()> {
    if !is_wanted() {
        return None;
    }
    let seen = *QUIET.lock().unwrap().as_ref()?.get(&(window as isize))?;
    let (make, size_of) = functions()?;
    unsafe {
        let desk = desk();
        let mut size = SIZE::default();
        size_of(window, false.into(), &mut size).ok().ok()?;
        let from = shift(&desk, place(window, seen, (size.cx, size.cy)));
        // All of it where it was, at once: it must not leave the screen while the rest is made ready.
        glass.add(window, make, size.cx, 0, size.cy)?;
        let whole = glass.slices.pop()?;
        let edge = |y: i32| Edge { left: from.left as f32, right: from.right as f32, y: y as f32 };
        put(&whole.matrix, between_edges(size.cx as f32, size.cy as f32, edge(from.top), edge(from.bottom)));
        _ = glass.device.Commit();
        glass.show(&desk);
        // The button is looked for meanwhile. Without one, below the middle of the window.
        let mut aim = Aim::new(window, &from, desk);
        for i in 0..SLICES {
            glass.add(window, make, size.cx, row(size, i), row(size, i + 1))?;
        }
        aim.settle(Duration::from_millis(100));
        bend_all(glass, &from, &aim.to, 0.0, size);
        // The slices take a frame or two to show, and lie exactly over the whole until then.
        _ = DwmFlush();
        _ = DwmFlush();
        _ = glass.root.RemoveVisual(&whole.visual);
        drop(whole);
        let long = long() as f32 / 1000.0;
        let start = Instant::now();
        // Not while the window is already back.
        while goes_on() && IsIconic(window).as_bool() {
            let time = start.elapsed().as_secs_f32() / long;
            if time >= 1.0 {
                break;
            }
            aim.follow();
            bend_all(glass, &from, &aim.to, time, size);
            _ = DwmFlush();
        }
    }
    Some(())
}

/// Clears the glass and lets the window come back the way Windows has it.
fn settle(glass: &mut Glass, window: HWND) {
    glass.clear();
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
