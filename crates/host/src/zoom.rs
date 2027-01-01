//! The change between a window and the whole screen: the window grows or shrinks into its new place instead of jumping.
//!
//! By the time anybody hears of it the window has its new size, and the screen shows it. So everything is made ready before:
//! a live picture of the window in front, and a photo as soon as the mouse goes down on the title bar of one that is big.
//! A window that grows uncovers its picture, as if it were being pulled. One that shrinks goes from the photo to the
//! picture. Only the window in front is listened to: where all the others are doesn't matter, and hearing of every window
//! that moves would keep the processor busy.

use chisel_core::say;
use crate::away::Away;
use crate::bindings::*;
use crate::genie::{GLASS, can_minimize, fills_screen, frame_of, goes_on, is_cloaked, is_excluded};
use crate::glass::{Glass, SharedVisual, Slice, SourceSize, desk, functions, is_wanted, put, shift};
use crate::{genie, update};
use serde_json::json;
use std::cell::RefCell;
use std::time::Instant;
use windows_core::{BOOL, PCWSTR, w};

/// Milliseconds it takes, unless the person chose otherwise, and what can be chosen.
const LONG: u64 = 280;
const LENGTHS: std::ops::RangeInclusive<u64> = 80..=800;
pub const EVENT_PLACED: u32 = 0x800B;
/// The mouse went down in a window, which wants to hear of it until it goes up.
pub const EVENT_HELD: u32 = 8;
/// Milliseconds a photo is kept: it's as big as the screen.
const KEPT: u32 = 1500;
/// The corners Windows 11 gives a window, at a scale of 100%.
const CORNERS: f32 = 8.0;
/// An event older than this tells of something the person has already seen.
const LATE: u32 = 80;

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
    hooks: [HWINEVENTHOOK; 2],
    size: Option<Size>,
    at: RECT,
    /// What hides it.
    away: Option<Away>,
    /// Its picture, which takes a frame or two to show when it's made on the spot.
    ready: Option<Shot>,
    photo: Option<(Shot, Photo, Instant)>,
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
        let hooks = [EVENT_PLACED, EVENT_HELD].map(|e| SetWinEventHook(e, e, std::ptr::null_mut(), Some(genie::heard), process, thread, 0));
        Front { window, hooks, size: size_of_window(window), at: frame_of(window).unwrap_or_default(), away: Away::ready(window), ready: Shot::ready(window), photo: None }
    });
    FRONT.set(front);
}

/// The mouse went down in the window in front. On the title bar of a big one, it may be about to shrink.
pub fn held() {
    const TITLE: i32 = 48;
    FRONT.with_borrow_mut(|front| {
        let Some(front) = front.as_mut() else { return };
        if front.ready.is_none() {
            front.ready = Shot::ready(front.window);
        }
        let mut mouse = POINT::default();
        unsafe { _ = GetCursorPos(&mut mouse) };
        let title = front.at.top + TITLE * unsafe { GetDpiForWindow(front.window) } as i32 / 96;
        let big = matches!(front.size, Some(Size::Maximized | Size::Full));
        if !big || front.photo.is_some() || !(front.at.left..front.at.right).contains(&mouse.x) || !(front.at.top..title).contains(&mouse.y) || !is_wanted() {
            return;
        }
        front.photo = (|| {
            let photo = Photo::take(&front.at)?;
            let (make, _) = functions()?;
            let shot = GLASS.with_borrow_mut(|g| Shot::aside(g.as_mut()?, photo.window, make, photo.size))?;
            Some((shot, photo, Instant::now()))
        })();
        unsafe { _ = SetTimer(std::ptr::null_mut(), 0, KEPT, Some(forget)) };
    });
}

/// The photo wasn't needed. While the window is on its way, it's asked again later.
unsafe extern "system" fn forget(_: HWND, _: u32, timer: usize, _: u32) {
    let done = FRONT.with(|f| f.try_borrow_mut().is_ok_and(|mut f| {
        let Some(front) = f.as_mut() else { return true };
        let old = front.photo.as_ref().is_none_or(|(.., taken)| taken.elapsed().as_millis() as u32 + 100 >= KEPT);
        if old {
            front.photo = None;
        }
        old
    }));
    if done {
        unsafe { _ = KillTimer(std::ptr::null_mut(), timer) };
    }
}

pub fn leave() {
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
            && !is_cloaked(window)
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

/// How much of the photo there is left. By the time it goes, the picture beneath is almost as big as the window will be.
fn fade(t: f32) -> f32 {
    let t = ((t - 0.3) / 0.45).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

fn between(a: &[f32; 4], b: &[f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// What the screen shows of a window, as a window of ours that nobody sees and the glass has a picture of.
struct Photo {
    window: HWND,
    size: SIZE,
}

impl Drop for Photo {
    fn drop(&mut self) {
        unsafe { _ = DestroyWindow(self.window) };
    }
}

impl Photo {
    fn take(at: &RECT) -> Option<Self> {
        let size = SIZE { cx: at.right - at.left, cy: at.bottom - at.top };
        if size.cx <= 0 || size.cy <= 0 {
            return None;
        }
        unsafe {
            let none: HWND = std::ptr::null_mut();
            let screen = GetDC(none);
            let page = CreateCompatibleDC(screen);
            let paper = CreateCompatibleBitmap(screen, size.cx, size.cy);
            let before = SelectObject(page, paper.cast());
            let taken = BitBlt(page, 0, 0, size.cx, size.cy, screen, at.left, at.top, SRCCOPY).as_bool();
            let style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
            let window = CreateWindowExW(style as u32, w!("Static"), PCWSTR::null(), WS_POPUP, at.left, at.top, size.cx, size.cy, none, none.cast(), none.cast(), none.cast());
            let photo = Self { window, size };
            let (to, from) = (POINT { x: at.left, y: at.top }, POINT::default());
            let shown = taken && UpdateLayeredWindow(window, screen, &to, &size, page, &from, 0, std::ptr::null(), ULW_OPAQUE as u32).as_bool();
            SelectObject(page, before);
            _ = DeleteObject(paper.cast());
            _ = DeleteDC(page);
            _ = ReleaseDC(none, screen);
            if !shown {
                return None;
            }
            let on = BOOL::from(true);
            DwmSetWindowAttribute(window, DWMWA_CLOAK as u32, (&raw const on).cast(), 4).ok().ok()?;
            _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            Some(photo)
        }
    }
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
    fn aside(glass: &mut Glass, window: HWND, make: SharedVisual, size: SIZE) -> Option<Self> {
        let shot = Self::of(glass, window, make, size)?;
        unsafe {
            _ = glass.root.RemoveVisual(&shot.slice.visual);
            _ = glass.device.Commit();
        }
        Some(shot)
    }

    fn ready(window: HWND) -> Option<Self> {
        let (make, source) = functions()?;
        GLASS.with(|g| Self::aside(g.try_borrow_mut().ok()?.as_mut()?, window, make, size_by(source, window)?))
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
    /// The frames a new picture takes to show.
    const WAIT: u32 = 2;
    let away = front.away.as_ref()?;
    let window = front.window;
    let (make, source) = functions()?;
    let desk = desk();
    let place = |r: RECT| {
        let r = shift(&desk, r);
        [r.left, r.top, r.right, r.bottom].map(|n| n as f32)
    };
    let corners = |s: Size| if s == Size::Normal { CORNERS * unsafe { GetDpiForWindow(window) } as f32 / 96.0 } else { 0.0 };
    let (mut from, mut round) = (place(front.at), corners(front.size?));
    let (first, mut to) = (from, place(frame_of(window)?));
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

    let mut live = vec![];
    let is_ready = front.ready.is_some();
    if let Some(shot) = front.ready.take() {
        unsafe { _ = glass.root.AddVisual(&shot.slice.visual, false, None) };
        live.push(shot);
    } else {
        live.push(Shot::of(glass, window, make, size_by(source, window)?)?);
    }
    let photo = front.photo.take().filter(|_| wide(&to) < wide(&from));
    let group = unsafe { glass.device.CreateEffectGroup() }.ok()?;
    if let Some((shot, ..)) = &photo {
        unsafe {
            _ = group.SetTransform3D(&shot.slice.matrix);
            _ = group.SetOpacity2(1.0);
            _ = shot.slice.visual.SetEffect(&group);
            _ = glass.root.AddVisual(&shot.slice.visual, false, None);
        }
    }
    // While it grows each picture keeps its scale, and the edge of the window uncovers it. Smaller than its place it
    // would leave a part of it empty, so it's stretched.
    let draw = |live: &[Shot], at: &[f32; 4], to: &[f32; 4], now: SIZE| {
        for shot in live {
            let whole = if (shot.size.cx, shot.size.cy) == (now.cx, now.cy) { to } else { &first };
            let scale = if wide(to) >= wide(&first) { by(whole, shot.size) } else { by(at, now) };
            shot.put(at, scale);
        }
        if let Some((shot, photo, _)) = &photo {
            shot.put(at, by(&first, photo.size));
        }
    };
    draw(&live, &from, &to, size_by(source, window)?);
    cut(&from, round);
    unsafe { _ = glass.device.Commit() };
    glass.show(&desk);
    if !is_ready {
        for _ in 0..WAIT {
            unsafe { _ = DwmFlush() };
        }
    }
    away.hide();
    unsafe { _ = DwmFlush() };

    let long = long() as f32 / 1000.0;
    let began = Instant::now();
    let mut start = began;
    let mut fresh = 0;
    while goes_on() && unsafe { IsWindow(window) }.as_bool() {
        // Some programs take their new size in more than one step. The picture before stays until the new one shows.
        let now = size_by(source, window)?;
        if live.last().is_some_and(|l| (now.cx, now.cy) != (l.size.cx, l.size.cy)) {
            live.push(Shot::of(glass, window, make, now)?);
            fresh = 0;
            if let Some((shot, ..)) = &photo {
                unsafe {
                    _ = glass.root.RemoveVisual(&shot.slice.visual);
                    _ = glass.root.AddVisual(&shot.slice.visual, false, None);
                }
            }
        } else if live.len() > 1 && fresh > WAIT {
            for gone in live.drain(..live.len() - 1) {
                unsafe { _ = glass.root.RemoveVisual(&gone.slice.visual) };
            }
        }
        fresh += 1;
        let time = start.elapsed().as_secs_f32() / long;
        to = place(frame_of(window)?);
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
            _ = group.SetOpacity2(fade(began.elapsed().as_secs_f32() / long));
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
        assert!(fade(0.1) == 1.0 && fade(0.8) == 0.0);
    }
}
