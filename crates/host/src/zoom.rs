//! The change between a window and the whole screen: the window grows or shrinks into its new place instead of jumping.
//!
//! By the time anybody hears of it the window has its new size, and the screen shows it. So everything is made ready before:
//! a live picture of the window in front, which takes its place as soon as the mouse goes down on the button that makes it
//! bigger or smaller. Nobody can tell them apart, and what the window does then happens out of sight. A copy of the screen
//! would take longer than a click. One that grows uncovers its picture, as if it were being pulled; one that shrinks takes
//! its picture along. Only the window in front is listened to: where all the others are doesn't matter, and hearing of
//! every window that moves would keep the processor busy.

use chisel_core::say;
use crate::away::Away;
use crate::bindings::*;
use crate::genie::{GLASS, can_minimize, fills_screen, frame_of, goes_on, is_cloaked, is_excluded};
use crate::glass::{Glass, SharedVisual, Slice, SourceSize, desk, functions, is_wanted, put, shift};
use crate::{genie, update};
use serde_json::json;
use std::cell::RefCell;
use std::time::Instant;

/// Milliseconds it takes, unless the person chose otherwise, and what can be chosen.
const LONG: u64 = 280;
const LENGTHS: std::ops::RangeInclusive<u64> = 80..=800;
pub const EVENT_PLACED: u32 = 0x800B;
/// The mouse went down in a window, which wants to hear of it until it goes up.
pub const EVENT_HELD: u32 = 8;
pub const EVENT_LET_GO: u32 = 9;
/// Milliseconds the picture stands in for a window while the mouse is held down.
const KEPT: u32 = 1500;
/// And how long the window has to change once it's let go.
const PATIENCE: u32 = 200;
/// The corners Windows 11 gives a window, at a scale of 100%.
const CORNERS: f32 = 8.0;
/// An event older than this tells of something the person has already seen.
const LATE: u32 = 150;

pub fn is_on() -> bool {
    update::recall("zoom") == true
}

pub fn set(on: bool) -> Result<(), String> {
    update::remember("zoom", json!(on))?;
    genie::again();
    Ok(())
}

pub fn long() -> u64 {
    update::recall("zoomLong").as_u64().map_or(LONG, |n| n.clamp(*LENGTHS.start(), *LENGTHS.end()))
}

pub fn set_long(ms: &str) -> Result<(), String> {
    let ms = ms.parse().ok().filter(|n| LENGTHS.contains(n)).ok_or_else(|| say!("The duration goes from 80 to 800 ms", "La durata va da 80 a 800 ms"))?;
    update::remember("zoomLong", json!(ms))
}

#[derive(Clone, Copy, PartialEq)]
enum Size {
    Normal,
    Maximized,
    /// Without a title bar, over the taskbar too.
    Full,
}

/// The window in front, as it was seen last.
struct Front {
    window: HWND,
    hooks: [HWINEVENTHOOK; 3],
    size: Option<Size>,
    at: RECT,
    /// What hides it.
    away: Option<Away>,
    /// Its picture, which takes a frame or two to show when it's made on the spot.
    ready: Option<Shot>,
    /// Since when the picture is in its place.
    covered: Option<Instant>,
}

impl Drop for Front {
    fn drop(&mut self) {
        for hook in self.hooks {
            unsafe { _ = UnhookWinEvent(hook) };
        }
    }
}

thread_local! {
    static FRONT: RefCell<Option<Front>> = const { RefCell::new(None) };
}

/// Another window came to the front.
pub fn look_at(window: HWND) {
    if !is_on() || FRONT.with_borrow(|f| f.as_ref().is_some_and(|f| f.window == window)) {
        return;
    }
    const WS_MAXIMIZEBOX: isize = 0x10000;
    let can_grow = can_minimize(window) && unsafe { GetWindowLongPtrW(window, GWL_STYLE) } & WS_MAXIMIZEBOX != 0 || size_of_window(window) == Some(Size::Full);
    let front = (can_grow && !is_excluded(window)).then(|| unsafe {
        let mut process = 0;
        let thread = GetWindowThreadProcessId(window, &mut process);
        let hooks = [EVENT_PLACED, EVENT_HELD, EVENT_LET_GO].map(|e| SetWinEventHook(e, e, std::ptr::null_mut(), Some(genie::heard), process, thread, 0));
        Front { window, hooks, size: size_of_window(window), at: frame_of(window).unwrap_or_default(), away: Away::ready(window), ready: Shot::ready(window), covered: None }
    });
    give_back(0);
    FRONT.set(front);
}

/// The mouse went down in the window in front.
pub fn held() {
    FRONT.with_borrow_mut(|front| {
        let Some(front) = front.as_mut() else { return };
        if front.ready.is_none() {
            front.ready = Shot::ready(front.window);
        }
        let mut mouse = POINT::default();
        unsafe { _ = GetCursorPos(&mut mouse) };
        if front.covered.is_some() || !is_wanted() || !is_on_button(front.window, mouse) {
            return;
        }
        let (Some(away), Some(ready)) = (&front.away, &front.ready) else { return };
        GLASS.with_borrow_mut(|glass| {
            let Some(glass) = glass else { return };
            let desk = desk();
            let at = place(&desk, front.at);
            ready.put(&at, by(&at, ready.size));
            unsafe {
                _ = glass.root.AddVisual(&ready.slice.visual, false, None);
                _ = glass.device.Commit();
            }
            glass.show(&desk);
            for _ in 0..WAIT {
                unsafe { _ = DwmFlush() };
            }
            away.hide();
            front.covered = Some(Instant::now());
        });
        unsafe { _ = SetTimer(std::ptr::null_mut(), 0, KEPT, Some(tired)) };
    });
}

/// The mouse went up again. If nothing comes of it, the window takes its place back.
pub fn let_go() {
    if FRONT.with_borrow(|f| f.as_ref().is_some_and(|f| f.covered.is_some())) {
        unsafe { _ = SetTimer(std::ptr::null_mut(), 0, PATIENCE, Some(uncover)) };
    }
}

/// Whether the mouse is on the button that makes a window bigger or smaller.
fn is_on_button(window: HWND, mouse: POINT) -> bool {
    let at = (mouse.y as u32) << 16 | mouse.x as u32 & 0xFFFF;
    let mut part = 0;
    let answered = unsafe { SendMessageTimeoutW(window, WM_NCHITTEST as u32, 0, at as i32 as isize, SMTO_ABORTIFHUNG as u32, 50, &mut part) };
    answered != 0 && part == HTMAXBUTTON as usize
}

/// Puts the window back in place of its picture, if it's been away for `long` enough. False while it's on its way, when it
/// has to be asked again.
fn give_back(long: u32) -> bool {
    FRONT.with(|f| {
        let Ok(mut front) = f.try_borrow_mut() else { return false };
        let Some(front) = front.as_mut() else { return true };
        if front.covered.is_none_or(|since| (since.elapsed().as_millis() as u32) < long) {
            return true;
        }
        front.covered = None;
        if let Some(away) = &front.away {
            away.show();
        }
        GLASS.with(|g| {
            if let Ok(mut glass) = g.try_borrow_mut()
                && let Some(glass) = glass.as_mut()
            {
                unsafe {
                    _ = DwmFlush();
                    _ = DwmFlush();
                }
                glass.clear();
            }
        });
        true
    })
}

unsafe extern "system" fn tired(_: HWND, _: u32, timer: usize, _: u32) {
    if give_back(KEPT - 200) {
        unsafe { _ = KillTimer(std::ptr::null_mut(), timer) };
    }
}

unsafe extern "system" fn uncover(_: HWND, _: u32, timer: usize, _: u32) {
    if give_back(0) {
        unsafe { _ = KillTimer(std::ptr::null_mut(), timer) };
    }
}

pub fn leave() {
    give_back(0);
    FRONT.set(None);
}

fn size_of_window(window: HWND) -> Option<Size> {
    unsafe {
        if !IsWindowVisible(window).as_bool() || IsIconic(window).as_bool() {
            None
        } else if fills_screen(window) {
            Some(Size::Full)
        } else {
            Some(if IsZoomed(window).as_bool() { Size::Maximized } else { Size::Normal })
        }
    }
}

/// A maximized window that is pulled down by its title follows the pointer, not us.
fn is_dragged(window: HWND) -> bool {
    const GUI_INMOVESIZE: u32 = 2;
    let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    unsafe { GetGUIThreadInfo(GetWindowThreadProcessId(window, std::ptr::null_mut()), &mut info).as_bool() && info.flags & GUI_INMOVESIZE != 0 }
}

/// It was moved, made bigger or smaller.
pub fn placed(window: HWND, time: u32) {
    FRONT.with_borrow_mut(|front| {
        let Some(front) = front.as_mut().filter(|f| f.window == window) else { return };
        let size = size_of_window(window);
        if let (Some(before), Some(now)) = (front.size, size)
            && before != now
            && unsafe { GetTickCount() }.wrapping_sub(time) < LATE
            && !is_dragged(window)
            && (front.covered.is_some() || !is_cloaked(window))
            && is_wanted()
        {
            GLASS.with_borrow_mut(|glass| {
                if let Some(glass) = glass {
                    _ = play(glass, front, now);
                    if let Some(away) = &front.away {
                        away.show();
                        unsafe {
                            // The window is there again before its picture goes.
                            _ = DwmFlush();
                            _ = DwmFlush();
                        }
                    }
                    unsafe { _ = glass.root.SetClip(None) };
                    glass.clear();
                }
            });
        }
        // It changed, but not in a way that is shown: it mustn't stay out of sight.
        if front.covered.is_some() && front.size != size {
            front.covered = None;
            if let Some(away) = &front.away {
                away.show();
            }
            GLASS.with_borrow_mut(|glass| glass.as_mut().map(Glass::clear));
        }
        let old = (front.size, front.at);
        front.size = size_of_window(window);
        if let Some(at) = front.size.and_then(|_| frame_of(window)) {
            front.at = at;
        }
        let wide = |r: &RECT| (r.right - r.left, r.bottom - r.top);
        if old.0 != front.size {
            front.ready = Shot::ready(window);
        } else if wide(&old.1) != wide(&front.at) {
            // Made again when the mouse goes down, and not at each step of a window that is being resized.
            front.ready = None;
        }
    });
}

/// Sets off and arrives gently, and is fastest after a third of the way. Any faster at the start, and on a big screen the
/// first frames would be so far apart that it looks like a jump.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3) * (1.0 + 3.0 * t)
}

fn between(a: &[f32; 4], b: &[f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// The frames a new picture takes to show.
const WAIT: u32 = 2;

/// A place counted from the corner of the glass.
fn place(desk: &[i32; 4], r: RECT) -> [f32; 4] {
    let r = shift(desk, r);
    [r.left, r.top, r.right, r.bottom].map(|n| n as f32)
}

/// A picture for the glass, with its own size.
struct Shot {
    slice: Slice,
    size: SIZE,
}

impl Shot {
    fn of(glass: &mut Glass, window: HWND, make: SharedVisual, size: SIZE) -> Option<Self> {
        glass.add(window, make, size.cx, 0, size.cy)?;
        Some(Self { slice: glass.slices.pop()?, size })
    }

    /// Made, but not on the glass yet.
    fn ready(window: HWND) -> Option<Self> {
        let (make, source) = functions()?;
        let size = size_by(source, window)?;
        // Of one that will shrink, the whole window whatever its size: it fills the same place from the first moment.
        let part = (size_of_window(window) == Some(Size::Normal)).then_some(RECT { left: 0, top: 0, right: size.cx, bottom: size.cy });
        GLASS.with(|g| {
            let mut glass = g.try_borrow_mut().ok()?;
            let glass = glass.as_mut()?;
            glass.add_part(window, make, size, part)?;
            let slice = glass.slices.pop()?;
            unsafe {
                _ = glass.root.RemoveVisual(&slice.visual);
                _ = glass.device.Commit();
            }
            Some(Self { slice, size })
        })
    }

    fn put(&self, at: &[f32; 4], (x, y): (f32, f32)) {
        put(&self.slice.matrix, [[x, 0.0, 0.0, 0.0], [0.0, y, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [at[0], at[1], 0.0, 1.0]]);
    }
}

fn size_by(source: SourceSize, window: HWND) -> Option<SIZE> {
    let mut size = SIZE::default();
    unsafe { source(window, false.into(), &mut size) }.ok().ok().map(|_| size)
}

/// How much a picture is stretched to be as big as a place.
fn by(place: &[f32; 4], size: SIZE) -> (f32, f32) {
    ((place[2] - place[0]) / size.cx.max(1) as f32, (place[3] - place[1]) / size.cy.max(1) as f32)
}

fn play(glass: &mut Glass, front: &mut Front, mut size: Size) -> Option<()> {
    let away = front.away.as_ref()?;
    let window = front.window;
    let (make, source) = functions()?;
    let desk = desk();
    let corners = |s: Size| if s == Size::Normal { CORNERS * unsafe { GetDpiForWindow(window) } as f32 / 96.0 } else { 0.0 };
    let (mut from, mut round) = (place(&desk, front.at), corners(front.size?));
    let (first, mut to) = (from, place(&desk, frame_of(window)?));
    let wide = |r: &[f32; 4]| r[2] - r[0];
    let clip = unsafe { glass.device.CreateRectangleClip() }.ok()?;
    unsafe { glass.root.SetClip(&clip) }.ok().ok()?;
    let cut = |at: &[f32; 4], edge: f32| unsafe {
        _ = clip.SetLeft2(at[0]);
        _ = clip.SetTop2(at[1]);
        _ = clip.SetRight2(at[2]);
        _ = clip.SetBottom2(at[3]);
        _ = clip.SetTopLeftRadiusX2(edge);
        _ = clip.SetTopLeftRadiusY2(edge);
        _ = clip.SetTopRightRadiusX2(edge);
        _ = clip.SetTopRightRadiusY2(edge);
        _ = clip.SetBottomLeftRadiusX2(edge);
        _ = clip.SetBottomLeftRadiusY2(edge);
        _ = clip.SetBottomRightRadiusX2(edge);
        _ = clip.SetBottomRightRadiusY2(edge);
    };

    let covered = front.covered.take().is_some();
    let mut live = vec![];
    let is_ready = front.ready.is_some();
    if let Some(shot) = front.ready.take() {
        if !covered {
            unsafe { _ = glass.root.AddVisual(&shot.slice.visual, false, None) };
        }
        live.push(shot);
    } else {
        live.push(Shot::of(glass, window, make, size_by(source, window)?)?);
    }
    // While it grows each picture keeps its scale, and the edge of the window uncovers it. Smaller than its place it
    // would leave a part of it empty, so it's stretched.
    let draw = |live: &[Shot], at: &[f32; 4], to: &[f32; 4], now: SIZE| {
        for shot in live {
            let whole = if (shot.size.cx, shot.size.cy) == (now.cx, now.cy) { to } else { &first };
            let scale = if wide(to) >= wide(&first) { by(whole, shot.size) } else { by(at, shot.size) };
            shot.put(at, scale);
        }
    };
    draw(&live, &from, &to, size_by(source, window)?);
    cut(&from, round);
    unsafe { _ = glass.device.Commit() };
    glass.show(&desk);
    if !is_ready && !covered {
        for _ in 0..WAIT {
            unsafe { _ = DwmFlush() };
        }
    }
    away.hide();
    unsafe { _ = DwmFlush() };

    let long = long() as f32 / 1000.0;
    let mut start = Instant::now();
    let mut fresh = 0;
    while goes_on() && unsafe { IsWindow(window) }.as_bool() {
        // Some programs take their new size in more than one step. The picture before stays until the new one shows.
        let now = size_by(source, window)?;
        if live.last().is_some_and(|l| (now.cx, now.cy) != (l.size.cx, l.size.cy)) {
            live.push(Shot::of(glass, window, make, now)?);
            fresh = 0;
        } else if live.len() > 1 && fresh > WAIT {
            for gone in live.drain(..live.len() - 1) {
                unsafe { _ = glass.root.RemoveVisual(&gone.slice.visual) };
            }
        }
        fresh += 1;
        let time = start.elapsed().as_secs_f32() / long;
        to = place(&desk, frame_of(window)?);
        let at = between(&from, &to, ease(time));
        let edge = round + (corners(size) - round) * ease(time);
        // Changed again meanwhile: from where it is now.
        match size_of_window(window) {
            None => break,
            Some(other) if other != size => {
                (from, round, size, start) = (at, edge, other, Instant::now());
                continue;
            }
            _ => {}
        }
        draw(&live, &at, &to, now);
        cut(&at, edge);
        unsafe {
            _ = glass.device.Commit();
            _ = DwmFlush();
        }
        // Only once it's been seen where it ends.
        if time >= 1.0 {
            break;
        }
    }
    // The window is there again before its picture goes.
    away.show();
    unsafe {
        _ = DwmFlush();
        _ = DwmFlush();
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_from_one_place_to_the_other() {
        let (a, b) = ([10.0, 20.0, 110.0, 220.0], [0.0, 0.0, 1920.0, 1080.0]);
        assert_eq!(between(&a, &b, ease(0.0)), a);
        assert_eq!(between(&a, &b, ease(1.0)), b);
        // At 60 frames a second no step is longer than an eighth of the way.
        let frames = (LONG as f32 / 1000.0 * 60.0) as usize;
        assert!((0..frames).all(|i| ease((i + 1) as f32 / frames as f32) - ease(i as f32 / frames as f32) < 0.125));
    }
}
