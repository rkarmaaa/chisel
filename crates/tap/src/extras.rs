//! What the bar gets besides a style: icons that grow under the pointer, the bin, and what differs from one monitor to
//! the other. Each is there only when asked for, and goes with the connection.

use chisel_core::{lang, say};
use crate::bindings::*;
use crate::engine::{State, remove_from};
use crate::{E_FAIL, guard, paint, server, ui};
use chisel_core::monitors;
use serde_json::{Value as Json, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use windows_core::{EventRevoker, Interface, PCWSTR, w};
use windows_numerics::Vector3;
use windows_time::TimeSpan;

type Handle = InstanceHandle;

/// Elements of ours, each with a number after it. The bin counts as one of the apps.
pub const BIN: &str = "ChiselBin";
const ARROW: &str = "ChiselArrow";
/// What holds the bin and the line before it.
const BIN_ROOM: &str = "ChiselRoom";
/// How far from the pointer icons still grow, in the bar's own pixels.
const REACH: f32 = 120.0;
/// How much they move apart, for each time their size they gain.
const APART: f32 = 11.0;
/// As wide as the button of an app.
const WIDTH: f64 = 44.0;

#[derive(Default)]
pub struct Extras {
    /// How many times bigger the icon under the pointer is.
    dock: Option<f32>,
    /// Whether the bin is there, and with a line before it.
    bin: Option<bool>,
    /// The picture of the bin: a PNG or the like, or an SVG.
    picture: Vec<u8>,
    /// By the name of the monitor.
    bars: HashMap<String, Bar>,
    /// By the frame of each bar.
    lenses: HashMap<Handle, Lens>,
    bins: HashMap<Handle, Bin>,
    arrows: HashMap<Handle, Own>,
    /// The theme they were drawn for.
    light: Option<bool>,
    hidden: Vec<Hidden>,
    named: usize,
    italian: bool,
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Bar {
    hide: bool,
    arrow: bool,
}

/// An element of ours and what holds it.
struct Own {
    panel: Panel,
    e: UIElement,
    _events: Vec<EventRevoker>,
}

impl Drop for Own {
    fn drop(&mut self) {
        remove_from(&self.panel, &self.e);
    }
}

struct Bin {
    own: Own,
    image: Image,
    /// The button itself.
    handle: Option<Handle>,
    /// Where it was put last.
    at: f64,
}

/// What makes the icons of one bar grow. The compositor works it out by itself from where the pointer is, without this
/// program or Explorer doing anything.
struct Lens {
    pointer: CompositionPropertySet,
    /// `on` goes from 0 to 1 as the pointer comes in.
    own: CompositionPropertySet,
    _events: Vec<EventRevoker>,
    done: HashMap<Handle, Vec<(Visual, &'static str)>>,
}

impl Drop for Lens {
    fn drop(&mut self) {
        self.done.drain().for_each(|(_, all)| release(all));
    }
}

/// The icons grow while the pointer is over this.
fn wake(own: &CompositionPropertySet, over: &UIElement) -> windows_core::Result<Vec<EventRevoker>> {
    let go = |to: f32| {
        let own = own.clone();
        move || {
            guard((), || {
                _ = (|| {
                    let object: CompositionObject = own.cast()?;
                    let a = object.Compositor()?.CreateScalarKeyFrameAnimation()?;
                    a.InsertKeyFrame(1.0, to)?;
                    a.cast::<KeyFrameAnimation>()?.SetDuration(TimeSpan { duration: 1_400_000 })?;
                    object.StartAnimation("on", &a.cast::<CompositionAnimation>()?)
                })();
            })
        }
    };
    let (enter, leave, lost) = (go(1.0), go(0.0), go(0.0));
    Ok(vec![over.PointerEntered(move |_, _| enter())?, over.PointerExited(move |_, _| leave())?, over.PointerCanceled(move |_, _| lost())?])
}

/// Gives icons and buttons their own size and place back.
fn release(all: Vec<(Visual, &'static str)>) {
    for (visual, what) in all {
        let Ok(object) = visual.cast::<CompositionObject>() else { continue };
        _ = object.StopAnimation(what);
        _ = match what {
            "Scale" => visual.SetScale(Vector3 { x: 1.0, y: 1.0, z: 1.0 }),
            "CenterPoint" => visual.SetCenterPoint(Vector3::default()),
            _ => object.Properties().and_then(|p| p.InsertVector3("Translation", Vector3::default())),
        };
    }
}

impl Extras {
    /// What the style is to take for the button of an app.
    pub fn is_bin(name: &str) -> bool {
        name.starts_with(BIN)
    }

    pub fn grows_icons(&self) -> bool {
        self.dock.is_some()
    }
}

impl State {
    /// `m` is what was asked for, or null for none of it.
    pub fn load_extras(&mut self, m: &Json) {
        let x = &mut self.extras;
        // What they are called is said only once, when they are made.
        if std::mem::replace(&mut x.italian, lang::is_italian()) != lang::is_italian() {
            x.bins.clear();
            x.arrows.clear();
        }
        let dock = m["dock"].as_f64().map(|n| (n as f32 / 100.0).clamp(1.0, 1.9));
        if x.dock != dock {
            let began_or_ended = x.dock.is_some() != dock.is_some();
            x.dock = dock;
            x.lenses.clear();
            if began_or_ended {
                self.restyle();
            }
        }
        let x = &mut self.extras;
        let bin = m["bin"].is_object().then(|| m["bin"]["line"] == true);
        if x.bin != bin {
            x.bin = bin;
            x.bins.clear();
        }
        let bar = |b: &Json| Bar { hide: b["hide"] == true, arrow: b["arrow"] == true };
        x.bars = m["bars"].as_object().into_iter().flatten().map(|(id, b)| (id.clone(), bar(b))).collect();
        self.fit_extras();
    }

    /// The picture of the bin, which changes when it is filled or emptied.
    pub fn load_bin_picture(&mut self, hex: &str) {
        let digit = |c: u8| (c as char).to_digit(16).unwrap_or(0) as u8;
        self.extras.picture = hex.as_bytes().as_chunks::<2>().0.iter().map(|[a, b]| digit(*a) << 4 | digit(*b)).collect();
        for bin in self.extras.bins.values() {
            _ = show(&bin.image, &self.extras.picture);
        }
    }

    pub fn drop_extras(&mut self) {
        self.load_extras(&Json::Null);
        self.extras.picture.clear();
    }

    /// Puts everything in place. Called after the tree has changed, never from within XAML's own layout.
    pub fn fit_extras(&mut self) {
        let frames: Vec<Handle> = self.nodes.keys().copied().filter(|h| self.type_of(*h) == "TaskbarFrame").collect();
        self.extras.lenses.retain(|h, _| frames.contains(h));
        self.extras.bins.retain(|h, _| frames.contains(h));
        self.extras.arrows.retain(|h, _| frames.contains(h));
        let light = frames.first().map(|f| self.is_light(*f));
        if std::mem::replace(&mut self.extras.light, light) != light {
            self.extras.bins.clear();
            self.extras.arrows.clear();
        }
        self.fit_bars();
        for frame in frames {
            if self.extras.bin.is_some() && !self.extras.bins.contains_key(&frame)
                && let Err(e) = self.add_bin(frame)
            {
                server::emit(json!({ "t": "error", "message": say!("I can't put the bin on the taskbar: {}", "Non riesco a mettere il cestino sulla barra: {}"; e.message()) }));
            }
            self.place_bin(frame);
            if self.extras.dock.is_some()
                && let Err(e) = self.add_lens(frame)
            {
                server::emit(json!({ "t": "error", "message": say!("I can't magnify the icons: {}", "Non riesco a ingrandire le icone: {}"; e.message()) }));
            }
            self.fit_arrow(frame);
        }
    }

    /// An element inside another, by its name.
    fn inside(&self, of: Handle, name: &str) -> Option<Handle> {
        self.children(of).iter().copied().find_map(|c| if self.name_of(c) == name { Some(c) } else { self.inside(c, name) })
    }

    fn is_light(&self, frame: Handle) -> bool {
        self.element::<IFrameworkElement6>(frame).is_some_and(|f| f.ActualTheme().is_ok_and(|t| t == ElementTheme::Light))
    }

    fn next_name(&mut self, name: &str) -> String {
        self.extras.named += 1;
        format!("{name}{}", self.extras.named)
    }

    // ---- The button of a window ---------------------------------------------------------

    /// Where on the screen the button of a window is: left, top, right, bottom, and whether it is there already. Otherwise it
    /// is where the next one goes. Each bar has its own buttons, and the one on the monitor of the window comes first.
    pub fn button_of(&self, window: isize, app: &str, title: &str) -> Option<([i32; 4], bool)> {
        let near = monitor_of(window)?.id;
        let mut bars: Vec<_> = self.nodes.keys().copied().filter(|h| self.type_of(*h) == "TaskbarFrame").filter_map(|frame| {
            let (bar, origin, scale) = self.place(self.root_of(frame))?;
            let monitor = monitor_of(bar as isize)?;
            Some(((monitor.id != near, !monitor.primary), self.inside(frame, "TaskbarFrameRepeater")?, origin, scale))
        }).collect();
        bars.sort_by_key(|(order, ..)| *order);
        let on_screen = |list: Handle, origin: &POINT, scale: f32, x: f32, width: f32| {
            let all = self.bounds(list)?;
            let at = |n: f32, from: i32| from + (n * scale).round() as i32;
            Some([at(all.x + x, origin.x), at(all.y, origin.y), at(all.x + x + width, origin.x), at(all.y + all.height, origin.y)])
        };
        // Where XAML is going to have them: on their way there, or moved aside by the pointer, they are elsewhere.
        let buttons = |list: Handle| {
            let slot = |h: Handle| LayoutInformation::GetLayoutSlot(&self.element::<FrameworkElement>(h)?).ok().filter(|r| r.width > 0.0 && r.x >= 0.0);
            self.children(list).iter().copied().filter(|h| self.type_of(*h) == "TaskListButton").filter_map(move |h| Some((h, slot(h)?))).collect::<Vec<_>>()
        };
        for (_, list, origin, scale) in &bars {
            let mut own: Vec<_> = buttons(*list).into_iter().filter(|(h, _)| !app.is_empty() && self.app_of_button(*h).is_some_and(|a| a.eq_ignore_ascii_case(app))).collect();
            // With a button for each window, the one that bears its name.
            own.sort_by_key(|(h, _)| !self.title(*h).is_some_and(|t| !title.is_empty() && t.starts_with(title)));
            if let Some((h, slot)) = own.first() {
                // The icon is at the left end of a button with a text.
                let icon = self.inside(*h, "Icon").and_then(|i| self.place_in(i, *h));
                let (middle, width) = icon.map_or((slot.width / 2.0, slot.height), |r| (r.x + r.width / 2.0, slot.width.min(slot.height)));
                return Some((on_screen(*list, origin, *scale, slot.x + middle - width / 2.0, width)?, true));
            }
        }
        let (_, list, origin, scale) = bars.first()?;
        let last = buttons(*list).into_iter().map(|(_, r)| r).max_by(|a, b| a.x.total_cmp(&b.x))?;
        Some((on_screen(*list, origin, *scale, last.x + last.width, last.width)?, false))
    }

    /// The name Windows gives the app of a button.
    fn app_of_button(&self, h: Handle) -> Option<String> {
        let own = AutomationProperties::GetAutomationId(&self.element::<DependencyObject>(h)?).unwrap_or_default();
        let id = if own.is_empty() { FrameworkElementAutomationPeer::CreatePeerForElement(&self.element::<UIElement>(h)?).ok()?.GetAutomationId().ok()? } else { own };
        Some(id.strip_prefix("Appid: ").unwrap_or(&id).to_string())
    }

    // ---- Icons that grow ----------------------------------------------------------------

    fn add_lens(&mut self, frame: Handle) -> windows_core::Result<()> {
        let most = self.extras.dock.unwrap_or(1.0) - 1.0;
        let Some(list) = self.inside(frame, "TaskbarFrameRepeater") else { return Ok(()) };
        if !self.extras.lenses.contains_key(&frame) {
            let area: UIElement = self.element(frame).ok_or(E_FAIL)?;
            let pointer = ElementCompositionPreview::GetPointerPositionPropertySet(&area)?;
            let compositor = pointer.cast::<CompositionObject>()?.Compositor()?;
            let own = compositor.CreatePropertySet()?;
            own.InsertScalar("on", 0.0)?;
            // Over the list and the bin only: the clock and its neighbors stay as they are.
            let events = wake(&own, &self.element(list).ok_or(E_FAIL)?)?;
            self.extras.lenses.insert(frame, Lens { pointer, own, _events: events, done: HashMap::new() });
        }
        let mut buttons = self.children(list).to_vec();
        buttons.extend(self.extras.bins.get(&frame).and_then(|b| b.handle));
        let wanted: Vec<_> = buttons.into_iter().filter_map(|b| Some((b, self.inside(b, "Icon")?))).collect();
        let Some(lens) = self.extras.lenses.get(&frame) else { return Ok(()) };
        let mut new = vec![];
        for (button, icon) in wanted.iter().filter(|(_, icon)| !lens.done.contains_key(icon)) {
            new.push((*icon, self.follow_pointer(lens, *button, *icon, most)?));
        }
        let bin = self.extras.bins.get(&frame).and_then(|b| b.handle);
        let bins: Vec<UIElement> = new.iter().filter(|(icon, _)| bin.is_some_and(|b| self.within_frame(*icon, b))).filter_map(|_| self.element(bin?)).collect();
        let Some(lens) = self.extras.lenses.get_mut(&frame) else { return Ok(()) };
        for bin in bins {
            lens._events.extend(wake(&lens.own, &bin)?);
        }
        lens.done.extend(new);
        // Of a button that is gone nothing is left to give back.
        lens.done.retain(|icon, _| wanted.iter().any(|(_, i)| i == icon));
        Ok(())
    }

    /// One button: its icon and what lies over it grow, and all of it moves aside.
    fn follow_pointer(&self, lens: &Lens, button: Handle, icon: Handle, most: f32) -> windows_core::Result<Vec<(Visual, &'static str)>> {
        let compositor = lens.own.cast::<CompositionObject>()?.Compositor()?;
        let visual = |h: Handle| ElementCompositionPreview::GetElementVisual(&self.element::<UIElement>(h).ok_or(E_FAIL)?);
        let (b, i) = (visual(button)?, visual(icon)?);
        // The list of the apps, or what holds the bin.
        let around = visual(self.nodes.get(&button).map_or(0, |n| n.parent))?;
        let mut done = vec![];
        let mut start = |on: &Visual, what: &'static str, path: &str, expression: &str| -> windows_core::Result<()> {
            let e = compositor.CreateExpressionAnimation()?;
            // How far the middle of the button is from the pointer: 0 under it, -1 or 1 where it no longer matters.
            e.SetExpression(&expression.replace("FAR", "Clamp((w.Offset.X + b.Offset.X + b.Size.X / 2 - p.Position.X) / reach, -1, 1)"))?;
            let a: CompositionAnimation = e.cast()?;
            a.SetReferenceParameter("p", &lens.pointer.cast::<CompositionObject>()?)?;
            a.SetReferenceParameter("own", &lens.own.cast::<CompositionObject>()?)?;
            a.SetReferenceParameter("b", &b.cast::<CompositionObject>()?)?;
            a.SetReferenceParameter("w", &around.cast::<CompositionObject>()?)?;
            a.SetReferenceParameter("i", &i.cast::<CompositionObject>()?)?;
            a.SetReferenceParameter("t", &on.cast::<CompositionObject>()?)?;
            a.SetScalarParameter("reach", REACH)?;
            a.SetScalarParameter("most", most)?;
            a.SetScalarParameter("apart", most * APART)?;
            on.cast::<CompositionObject>()?.StartAnimation(path, &a)?;
            done.push((on.clone(), what));
            Ok(())
        };
        let parent = self.nodes.get(&icon).map_or(0, |n| n.parent);
        // The badge of an app is beside its icon.
        for part in self.children(parent).iter().copied().filter(|h| matches!(self.name_of(*h), "Icon" | "DefaultIcon" | "OverlayIcon")) {
            let t = visual(part)?;
            // From the middle of its lower edge, as far as the room above lets it: what leaves the bar isn't drawn.
            start(&t, "CenterPoint", "CenterPoint", "Vector3(i.Offset.X + i.Size.X * 0.5 - t.Offset.X, i.Offset.Y + i.Size.Y * Clamp(i.Offset.Y / (most * i.Size.Y), 0.5, 1) - t.Offset.Y, 0)")?;
            let size = "1 + own.on * most * (1 + Cos(3.14159 * FAR)) / 2";
            start(&t, "Scale", "Scale", &format!("Vector3({size}, {size}, 1)"))?;
        }
        let whole: UIElement = self.element(button).ok_or(E_FAIL)?;
        ElementCompositionPreview::SetIsTranslationEnabled(&whole, true)?;
        b.cast::<CompositionObject>()?.Properties()?.InsertVector3("Translation", Vector3::default())?;
        start(&b, "Translation", "Translation.X", "own.on * apart * Sin(3.14159 * FAR)")?;
        Ok(done)
    }

    // ---- The bin ------------------------------------------------------------------------

    /// Built like the button of an app, with the same names, so that what a style says of those holds for it too: in every
    /// state, for its background, its icon, its size and the room around it.
    fn add_bin(&mut self, frame: Handle) -> windows_core::Result<()> {
        let Some(list) = self.inside(frame, "TaskbarFrameRepeater") else { return Ok(()) };
        let panel: Panel = self.element(self.nodes.get(&list).map_or(0, |n| n.parent)).ok_or(E_FAIL)?;
        let light = self.is_light(frame);
        let name = self.next_name(BIN);

        let holder: FrameworkElement = StackPanel::new()?.cast()?;
        holder.cast::<StackPanel>()?.SetOrientation(Orientation::Horizontal)?;
        holder.SetName(&self.next_name(BIN_ROOM))?;
        holder.SetHorizontalAlignment(HorizontalAlignment::Left)?;
        let parts = holder.cast::<Panel>()?.Children()?;
        if self.extras.bin == Some(true) {
            let e = Border::new()?;
            e.SetBackground(&fill(if light { [40, 0, 0, 0] } else { [46, 255, 255, 255] })?)?;
            let e: FrameworkElement = e.cast()?;
            e.SetWidth(1.0)?;
            e.SetHeight(20.0)?;
            e.SetVerticalAlignment(VerticalAlignment::Center)?;
            e.SetMargin(Thickness { left: 4.0, right: 4.0, ..Default::default() })?;
            parts.Append(&e.cast::<UIElement>()?)?;
        }

        let whole = Grid::new()?;
        let element: FrameworkElement = whole.cast()?;
        element.SetName(&name)?;
        element.SetWidth(WIDTH)?;
        let title = say!("Recycle Bin", "Cestino");
        AutomationProperties::SetName(&element, &title)?;
        ToolTipService::SetToolTip(&element, &PropertyValue::CreateString(&title)?)?;
        // What is transparent can be clicked, what has no background can't.
        whole.cast::<Panel>()?.SetBackground(&fill([0, 0, 0, 0])?)?;
        let inner = Grid::new()?;
        inner.cast::<FrameworkElement>()?.SetName("IconPanel")?;
        let inside = inner.cast::<Panel>()?.Children()?;
        let box_ = Border::new()?;
        box_.SetCornerRadius(CornerRadius { top_left: 4.0, top_right: 4.0, bottom_right: 4.0, bottom_left: 4.0 })?;
        let box_: FrameworkElement = box_.cast()?;
        box_.SetName("BackgroundElement")?;
        box_.SetMargin(Thickness { left: 2.0, top: 4.0, right: 2.0, bottom: 4.0 })?;
        inside.Append(&box_.cast::<UIElement>()?)?;
        let image = Image::new()?;
        show(&image, &self.extras.picture)?;
        let picture: FrameworkElement = image.cast()?;
        picture.SetName("Icon")?;
        picture.SetWidth(24.0)?;
        picture.SetHeight(24.0)?;
        picture.SetHorizontalAlignment(HorizontalAlignment::Center)?;
        picture.SetVerticalAlignment(VerticalAlignment::Center)?;
        inside.Append(&picture.cast::<UIElement>()?)?;
        whole.cast::<Panel>()?.Children()?.Append(&inner.cast::<UIElement>()?)?;
        let e: UIElement = element.cast()?;
        parts.Append(&e)?;

        // Windows lights its buttons up through the brush of this box, and so does this: how opaque it is belongs to the style.
        let box_: Border = box_.cast()?;
        let lit = |opacity: u8, state: &'static str| {
            let box_ = box_.clone();
            move || {
                guard((), || {
                    let [dark, bright] = [[opacity / 10, 255, 255, 255], [opacity, 255, 255, 255]];
                    _ = fill(if light { bright } else { dark }).and_then(|b| box_.SetBackground(&b));
                });
                ui::post(move |s| {
                    if let Some(bin) = s.extras.bins.get(&frame).and_then(|b| b.handle) {
                        s.say_state(bin, state);
                    }
                });
            }
        };
        let (enter, leave, lost, press, release) = (lit(150, "InactivePointerOver"), lit(0, "InactiveNormal"), lit(0, "InactiveNormal"), lit(100, "InactivePressed"), lit(150, "InactivePointerOver"));
        let events = vec![
            e.PointerEntered(move |_, _| enter())?,
            e.PointerExited(move |_, _| leave())?,
            e.PointerCanceled(move |_, _| lost())?,
            e.PointerPressed(move |_, _| press())?,
            e.PointerReleased(move |_, _| release())?,
            e.Tapped(|_, e| {
                _ = e.as_ref().map(|e| e.SetHandled(true));
                tell("open");
            })?,
            // Without this the menu of the bar would open too.
            e.RightTapped(|_, e| {
                _ = e.as_ref().map(|e| e.SetHandled(true));
                tell("menu");
            })?,
            // Said of every layout of the bar, so this only looks whether the last app is where it was.
            self.element::<FrameworkElement>(list).ok_or(E_FAIL)?.LayoutUpdated(move |_, _| {
                if !LAID_OUT.swap(true, Ordering::AcqRel) {
                    ui::post(move |s| {
                        LAID_OUT.store(false, Ordering::Release);
                        for frame in s.extras.bins.keys().copied().collect::<Vec<_>>() {
                            s.place_bin(frame);
                        }
                    });
                }
            })?,
        ];
        let holder: UIElement = holder.cast()?;
        panel.Children()?.Append(&holder)?;
        self.extras.bins.insert(frame, Bin { own: Own { panel, e: holder, _events: events }, image, handle: None, at: -1.0 });
        self.drain();
        let found = self.nodes.iter().find(|(h, n)| self.is_a_bin(**h) && self.within_frame(n.parent, frame)).map(|(h, _)| *h);
        if let (Some(bin), Some(handle)) = (self.extras.bins.get_mut(&frame), found) {
            bin.handle = found;
            self.say_state(handle, "InactiveNormal");
        }
        Ok(())
    }

    fn is_a_bin(&self, h: Handle) -> bool {
        Extras::is_bin(self.name_of(h))
    }

    fn within_frame(&self, h: Handle, frame: Handle) -> bool {
        h == frame || self.ancestors(h).any(|a| a == frame)
    }

    /// Right after the last app, or away where there is no room.
    fn place_bin(&mut self, frame: Handle) -> Option<()> {
        self.extras.bins.get(&frame)?;
        let list = self.inside(frame, "TaskbarFrameRepeater")?;
        let (mut end, mut room) = (0.0f32, self.bounds(list)?.width);
        for h in self.children(list) {
            // Where XAML has put it, whatever the compositor does to it meanwhile. Buttons that wait to be used again lie far
            // outside.
            let Some(r) = self.element::<FrameworkElement>(*h).and_then(|e| LayoutInformation::GetLayoutSlot(&e).ok()).filter(|r| r.width > 0.0 && r.x >= 0.0) else { continue };
            match self.type_of(*h) {
                "TaskbarExtensionElement" => room = room.min(r.x),
                _ => end = end.max(r.x + r.width),
            }
        }
        let bin = self.extras.bins.get_mut(&frame)?;
        let e: FrameworkElement = bin.own.e.cast().ok()?;
        let wide = e.ActualWidth().ok().filter(|w| *w > 0.0).unwrap_or(WIDTH);
        let fits = f64::from(end) + wide <= f64::from(room);
        let at = if fits { f64::from(end) } else { -2.0 };
        if (bin.at - at).abs() > 0.1 {
            bin.at = at;
            // Collapsed it would have no size, and nobody could tell when there is room again.
            bin.own.e.SetOpacity(if fits { 1.0 } else { 0.0 }).ok()?;
            bin.own.e.SetIsHitTestVisible(fits).ok()?;
            e.SetMargin(Thickness { left: at.max(0.0), ..Default::default() }).ok()?;
        }
        Some(())
    }

    /// Where an element lies in another, without what the compositor does to it.
    fn place_in(&self, h: Handle, of: Handle) -> Option<Rect> {
        let e: FrameworkElement = self.element(h)?;
        let size = Rect { x: 0.0, y: 0.0, width: e.ActualWidth().ok()? as f32, height: e.ActualHeight().ok()? as f32 };
        e.cast::<UIElement>().ok()?.TransformToVisual(&self.element::<UIElement>(of)?).ok()?.TransformBounds(size).ok()
    }

    // ---- One monitor and the other ------------------------------------------------------

    /// The bars that are to be away, and those that are to come back.
    fn fit_bars(&mut self) {
        let wanted = |m: &monitors::Monitor| self.extras.bars.get(&m.id).is_some_and(|b| b.hide);
        let bars: Vec<_> = bars().into_iter().filter_map(|bar| Some((bar, monitor_of(bar)?))).collect();
        // Without any there would be no way to ask for them again.
        let all = bars.iter().all(|(_, m)| wanted(m));
        let hide: Vec<isize> = bars.iter().filter(|(_, m)| !all && wanted(m)).map(|(bar, _)| *bar).collect();
        self.extras.hidden.retain(|h| hide.contains(&h.bar) && h.holds());
        for (bar, monitor) in bars {
            if hide.contains(&bar) && !self.extras.hidden.iter().any(|h| h.bar == bar) {
                self.extras.hidden.extend(Hidden::new(bar, monitor));
            }
        }
        self.keep_room();
    }

    pub fn keep_room(&self) {
        for h in &self.extras.hidden {
            if monitor_of(h.bar).is_some_and(|m| m.at == h.screen && m.work != h.screen) {
                room(h.screen);
            }
        }
    }

    /// The arrow of the hidden icons, which Windows has on the main monitor only.
    fn fit_arrow(&mut self, frame: Handle) -> Option<()> {
        let bar = self.place(self.root_of(frame)).map(|(window, ..)| unsafe { GetAncestor(window, 2) } as isize)?;
        let wanted = class_of(bar) != MAIN && self.extras.bars.get(&monitor_of(bar)?.id).is_some_and(|b| b.arrow);
        if !wanted {
            self.extras.arrows.remove(&frame);
        } else if !self.extras.arrows.contains_key(&frame)
            && let Some(Err(e)) = self.inside(frame, "SystemTrayFrameGrid").map(|tray| self.add_arrow(frame, tray))
        {
            server::emit(json!({ "t": "error", "message": say!("I can't add the arrow: {}", "Non riesco ad aggiungere la freccia: {}"; e.message()) }));
        }
        Some(())
    }

    fn add_arrow(&mut self, frame: Handle, tray: Handle) -> windows_core::Result<()> {
        let panel: Panel = self.element(tray).ok_or(E_FAIL)?;
        let light = self.is_light(frame);
        let name = self.next_name(ARROW);
        let whole = Grid::new()?;
        whole.cast::<Panel>()?.SetBackground(&fill([0, 0, 0, 0])?)?;
        let element: FrameworkElement = whole.cast()?;
        element.SetName(&name)?;
        element.SetWidth(32.0)?;
        let title = say!("Show hidden icons", "Mostra icone nascoste");
        AutomationProperties::SetName(&element, &title)?;
        ToolTipService::SetToolTip(&element, &PropertyValue::CreateString(&title)?)?;
        let plate = Border::new()?;
        plate.SetBackground(&fill(if light { [178, 255, 255, 255] } else { [21, 255, 255, 255] })?)?;
        plate.SetCornerRadius(CornerRadius { top_left: 4.0, top_right: 4.0, bottom_right: 4.0, bottom_left: 4.0 })?;
        plate.cast::<FrameworkElement>()?.SetMargin(Thickness { left: 0.0, top: 4.0, right: 0.0, bottom: 4.0 })?;
        let plate: UIElement = plate.cast()?;
        plate.SetOpacity(0.0)?;
        let sign = FontIcon::new()?;
        sign.SetGlyph("\u{e70e}")?;
        sign.SetFontSize(12.0)?;
        sign.cast::<IconElement>()?.SetForeground(&fill(if light { [228, 0, 0, 0] } else { [255, 255, 255, 255] })?)?;
        let inside = whole.cast::<Panel>()?.Children()?;
        inside.Append(&plate)?;
        inside.Append(&sign.cast::<UIElement>()?)?;
        let e: UIElement = element.cast()?;
        let lit = |to: f64| {
            let plate = plate.clone();
            move || guard((), || _ = plate.SetOpacity(to))
        };
        let (enter, leave, lost) = (lit(1.0), lit(0.0), lit(0.0));
        let events = vec![
            e.PointerEntered(move |_, _| enter())?,
            e.PointerExited(move |_, _| leave())?,
            e.PointerCanceled(move |_, _| lost())?,
            e.Tapped(move |_, e| {
                _ = e.as_ref().map(|e| e.SetHandled(true));
                ui::post(move |s| _ = s.open_hidden_icons(frame));
            })?,
        ];
        panel.Children()?.InsertAt(0, &e)?;
        self.extras.arrows.insert(frame, Own { panel, e, _events: events });
        self.drain();
        Ok(())
    }

    /// Presses the arrow of the main monitor, then brings what it opens to this one.
    fn open_hidden_icons(&self, frame: Handle) -> Option<()> {
        let arrow = self.nodes.keys().copied().find(|h| self.type_of(*h) == "ChevronIconView")?;
        let peer = FrameworkElementAutomationPeer::CreatePeerForElement(&self.element::<UIElement>(arrow)?).ok()?;
        let (window, origin, scale) = self.place(self.root_of(frame))?;
        let own = self.place_in(self.extras.arrows.get(&frame).and_then(|_| self.inside(frame, "SystemTrayFrameGrid"))?, frame)?;
        let middle = origin.x + ((own.x + 16.0) * scale) as i32;
        let monitor = monitor_of(window as isize)?;
        // `GetPattern` gives back something that can't be pressed, the peer itself can.
        peer.cast::<IInvokeProvider>().ok()?.Invoke().ok()?;
        ui::bring_hidden_icons(middle, monitor.work, (scale * 96.0).round() as u32);
        Some(())
    }
}

fn fill([a, r, g, b]: [u8; 4]) -> windows_core::Result<SolidColorBrush> {
    SolidColorBrush::CreateInstanceWithColor(Color { a, r, g, b })
}

fn show(image: &Image, png: &[u8]) -> windows_core::Result<()> {
    if png.is_empty() {
        return Ok(());
    }
    if png.starts_with(b"<") {
        let source = SvgImageSource::new()?;
        source.SetRasterizePixelWidth(96.0)?;
        source.SetRasterizePixelHeight(96.0)?;
        _ = source.SetSourceAsync(&paint::stream(png)?)?;
        return image.SetSource(&source.cast::<ImageSource>()?);
    }
    let source = BitmapImage::new()?;
    // It isn't read at once, but this doesn't have to be waited for.
    _ = source.cast::<BitmapSource>()?.SetSourceAsync(&paint::stream(png)?)?;
    image.SetSource(&source.cast::<ImageSource>()?)
}

/// Asks Chisel to do something with the bin. Its windows may come to the front, as the click was here.
fn tell(what: &str) {
    const ANYBODY: u32 = u32::MAX;
    guard((), || {
        unsafe { _ = AllowSetForegroundWindow(ANYBODY) };
        server::emit(json!({ "t": "bin", "do": what }));
    });
}

/// The bar was laid out, and the bins are about to be looked at.
static LAID_OUT: AtomicBool = AtomicBool::new(false);

// ---- Bars that are away ---------------------------------------------------------------------

const MAIN: &str = "Shell_TrayWnd";

/// A bar that is hidden, until this is dropped.
struct Hidden {
    bar: isize,
    /// The room for windows, as it was with the bar there.
    work: [i32; 4],
    screen: [i32; 4],
}

/// What the window of each bar did before. At most this many bars can be away at once.
static BEFORE: [(AtomicIsize, AtomicIsize); 8] = [const { (AtomicIsize::new(0), AtomicIsize::new(0)) }; 8];
/// While a bar comes back, nothing stops it.
static LET: AtomicBool = AtomicBool::new(false);

impl Hidden {
    fn new(bar: isize, monitor: monitors::Monitor) -> Option<Self> {
        let (at, before) = BEFORE.iter().find(|(at, _)| [0, bar].contains(&at.load(Ordering::Acquire)))?;
        unsafe {
            // Windows shows its bars again at many occasions.
            if at.load(Ordering::Acquire) == 0 {
                before.store(GetWindowLongPtrW(bar as HWND, GWLP_WNDPROC), Ordering::Release);
                at.store(bar, Ordering::Release);
                SetWindowLongPtrW(bar as HWND, GWLP_WNDPROC, stay_away as *const () as isize);
            }
            _ = ShowWindow(bar as HWND, 0);
        }
        room(monitor.at);
        // Windows works it out anew just after, as if the bar were there.
        ui::room_later();
        Some(Self { bar, work: monitor.work, screen: monitor.at })
    }

    /// Whether it is still on the same monitor, which is as big as before.
    fn holds(&self) -> bool {
        monitor_of(self.bar).is_some_and(|m| m.at == self.screen) && !unsafe { IsWindowVisible(self.bar as HWND) }.as_bool()
    }
}

impl Drop for Hidden {
    fn drop(&mut self) {
        LET.store(true, Ordering::Release);
        unsafe { _ = ShowWindow(self.bar as HWND, 8) };
        LET.store(false, Ordering::Release);
        if monitor_of(self.bar).is_some_and(|m| m.at == self.screen) {
            room(self.work);
        }
        for (at, before) in BEFORE.iter().filter(|(at, _)| at.load(Ordering::Acquire) == self.bar) {
            unsafe {
                // Left alone if somebody else has put itself in between: it does nothing any more.
                if GetWindowLongPtrW(self.bar as HWND, GWLP_WNDPROC) == stay_away as *const () as isize {
                    SetWindowLongPtrW(self.bar as HWND, GWLP_WNDPROC, before.load(Ordering::Acquire));
                    at.store(0, Ordering::Release);
                }
            }
        }
    }
}

/// How much of a monitor windows fill when they are maximized.
fn room(r: [i32; 4]) {
    const SPI_SETWORKAREA: u32 = 0x2f;
    let mut r = RECT { left: r[0], top: r[1], right: r[2], bottom: r[3] };
    // Said aloud, the bar would hear it and put its own back.
    unsafe { _ = SystemParametersInfoW(SPI_SETWORKAREA, 0, (&raw mut r).cast(), 0) };
}

unsafe extern "system" fn stay_away(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    const WM_WINDOWPOSCHANGING: u32 = 0x46;
    const SWP_SHOWWINDOW: u32 = 0x40;
    if message == WM_WINDOWPOSCHANGING && !LET.load(Ordering::Acquire) {
        unsafe { (*(l as *mut WINDOWPOS)).flags &= !SWP_SHOWWINDOW };
    }
    let before = BEFORE.iter().find(|(at, _)| at.load(Ordering::Acquire) == window as isize).map_or(0, |(_, b)| b.load(Ordering::Acquire));
    unsafe {
        if before == 0 {
            return DefWindowProcW(window, message, w, l);
        }
        CallWindowProcW(std::mem::transmute::<isize, WNDPROC>(before), window, message, w, l)
    }
}

fn class_of(window: isize) -> String {
    let mut name = [0u16; 64];
    let n = unsafe { GetClassNameW(window as HWND, windows_core::PWSTR(name.as_mut_ptr()), 64) };
    String::from_utf16_lossy(&name[..n.max(0) as usize])
}

/// The windows of the taskbars, one for each monitor that has one.
fn bars() -> Vec<isize> {
    let mut found = vec![];
    for class in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut window = std::ptr::null_mut();
        loop {
            window = unsafe { FindWindowExW(std::ptr::null_mut(), window, class, PCWSTR::null()) };
            if window.is_null() {
                break;
            }
            let mut process = 0;
            unsafe { GetWindowThreadProcessId(window, &mut process) };
            if process == unsafe { GetCurrentProcessId() } {
                found.push(window as isize);
            }
        }
    }
    found
}

fn monitor_of(window: isize) -> Option<monitors::Monitor> {
    const NEAREST: u32 = 2;
    monitors::of(unsafe { MonitorFromWindow(window as HWND, NEAREST) } as isize)
}
