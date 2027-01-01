//! The element tree and the style engine. Everything here runs on the taskbar's thread.

use chisel_core::{lang, say};
use crate::bindings::*;
use crate::{E_FAIL, S_OK, Shared, guard, paint, scene, server, ui};
use crate::picker::{self, Picker};
use crate::extras::Extras;
use crate::search::{Field, OWN_FIELD, field_like};
use chisel_core::css::{self, Decl, Sheet, short_type};
use chisel_core::map::{self, Prop, Value};
use chisel_core::symbols;
use chisel_core::units::{self, Sizes};
use serde_json::{Value as Json, json};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::mem::ManuallyDrop;
use std::rc::Rc;
use windows_time::TimeSpan;
use windows_core::{BSTR, EventRevoker, HRESULT, IInspectable, Interface, implement};

type Handle = InstanceHandle;

const IS_HANDLE: i64 = 1;
const IS_READ_ONLY: i64 = 2;
const IS_NULL: i64 = 0x20;
const SOURCE_DEFAULT: i32 = 1;
const SOURCE_BUILT_IN_STYLE: i32 = 2;
const SOURCE_STYLE: i32 = 3;
const SOURCE_ANIMATION: i32 = 12;

fn text(s: &BSTR) -> String {
    String::from_utf16_lossy(s)
}

fn is_button(ty: &str) -> bool {
    let name = short_type(ty);
    // The apps in the Start menu are list items.
    let item = matches!(name, "GridViewItem" | "ListViewItem");
    item || !ty.starts_with("Windows.") && (name.ends_with("Button") || name.ends_with("IconView"))
}

/// The strip behind the search box of the Start menu. Windows leaves it empty, so there is a box of ours to style.
pub const SEARCH_AREA: &str = "SearchArea";
/// The box of the search field, and of ours in its place.
const FIELD: &str = "BorderElement";
/// What has the shadow of the menu. The background lies elsewhere.
const MENU_SHADOW: &str = "StartDropShadow";
/// The pinned apps, with the room Windows leaves them: two rows, or all.
const PINNED: &str = "StartMenuPinnedList";
/// The same for the bar at the bottom of the menu.
pub const FOOTER_AREA: &str = "FooterArea";
/// Around that bar, and how tall it is.
const FOOTER: [f32; 4] = [12.0, 52.0, 12.0, 52.0];
const FOOTER_BAR: f32 = 40.0;
/// Around the menu itself, where its shadow is, and above that.
const MENU_AROUND: f32 = 24.0;
const MENU_ABOVE: f32 = 36.0;
/// The holder of the marks under an app, one for each of its windows.
const MARKS: &str = "RunningIndicators";
const MARK: &str = "RunningIndicator";
/// What ours are really called, with a number after it.
const OWN_MARK: &str = "ChiselMark";
const OWN_ROW: &str = "ChiselRow";
/// The picture in place of an icon that is an animation, such as the one of Start, which can't show any other.
const OWN_ICON: &str = "ChiselStill";
const ICON: &str = "Icon";
/// The background of the second window, behind the one of the button.
const SECOND: &str = "MultiWindowElement";
/// It takes the place of the mark while an app shows how far it is.
const LOADING: &str = "ProgressIndicator";
/// The room Windows leaves around the search field: top, right, bottom, left.
const STRIP: [f32; 4] = [16.0, 32.0, 16.0, 32.0];
/// A pinned app takes this much of the Start menu, and a folder this much with the gaps after it.
const TILE: (f32, f32) = (96.0, 84.0);
/// A recommended file, the gap after it, and what Windows leaves beside them.
const RECOMMENDED: f32 = 268.0;
const RECOMMENDED_GAP: f32 = 20.0;
const RECOMMENDED_SIDE: f32 = 52.0;
const FOLDER: f32 = 156.0;
/// Between the box of a folder and its icons.
const FOLDER_PADDING: f32 = 10.0;
const FOLDER_GAP: (f32, f32) = (12.0, 27.0);
const FOLDER_COLUMNS: usize = 4;
/// The height of what is as tall as what it holds.
const FIT: &str = "fit-content";
/// What is left free beside the folders, so that they end where the button above them does.
const FOLDERS_BESIDE: f32 = 117.0;

/// The folders of the Start menu, as a grid that fills the menu.
#[derive(Clone, Copy)]
struct Folders {
    rows: f32,
    gap: f32,
    columns: usize,
    width: f32,
    line: usize,
}

/// Icon fonts keep their symbols in Unicode's private use area.
fn is_symbol(text: &str) -> bool {
    text.chars().any(|c| ('\u{e000}'..='\u{f8ff}').contains(&c))
}

enum Change {
    Add { handle: Handle, parent: Handle, index: usize, ty: String, name: String },
    Remove(Handle),
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    /// Changes wait here because XAML may report them while a style is being applied.
    static QUEUE: RefCell<VecDeque<Change>> = const { RefCell::new(VecDeque::new()) };
}

/// Runs `f` with the state, unless it is already in use further up the stack.
pub fn with_state(f: impl FnOnce(&mut State)) {
    STATE.with(|s| {
        if let Ok(mut s) = s.try_borrow_mut()
            && let Some(s) = s.as_mut()
        {
            s.within = false;
            s.drain();
            f(s);
            s.drain();
        }
    });
}

#[implement(IVisualTreeServiceCallback2)]
pub struct Watcher(Shared<(IXamlDiagnostics, IVisualTreeService3)>);

impl Watcher {
    pub fn new(diag: IXamlDiagnostics, service: IVisualTreeService3) -> Self {
        Self(Shared((diag, service)))
    }
}

impl IVisualTreeServiceCallback_Impl for Watcher_Impl {
    fn OnVisualTreeChange(&self, relation: &ParentChildRelation, element: &VisualElement, kind: VisualMutationType) -> HRESULT {
        guard((), || {
            let known = STATE.with(|s| s.try_borrow().map_or(true, |s| s.is_some()));
            if !known {
                // Explorer has other XAML threads; only the taskbar's is of interest.
                if ui::home_thread() != unsafe { GetCurrentThreadId() } {
                    return;
                }
                ui::create_window();
                STATE.with(|s| *s.borrow_mut() = Some(State::new(self.0.0.0.clone(), &self.0.0.1)));
            }
            let change = if kind == 0 {
                Change::Add {
                    handle: element.Handle,
                    parent: relation.Parent,
                    index: relation.ChildIndex as usize,
                    ty: text(&element.Type),
                    name: text(&element.Name),
                }
            } else {
                Change::Remove(element.Handle)
            };
            QUEUE.with(|q| q.borrow_mut().push_back(change));
            STATE.with(|s| {
                if let Ok(mut s) = s.try_borrow_mut()
                    && let Some(s) = s.as_mut()
                {
                    // XAML can be in the middle of a layout, where adding elements makes it fail and Explorer with it.
                    s.within = true;
                    s.drain();
                    s.within = false;
                }
            });
        });
        S_OK
    }
}

impl IVisualTreeServiceCallback2_Impl for Watcher_Impl {
    fn OnElementStateChanged(&self, _: Handle, _: VisualElementState, _: &windows_core::PCWSTR) -> HRESULT {
        S_OK
    }
}

pub struct Node {
    pub parent: Handle,
    children: Vec<Handle>,
    ty: Rc<str>,
    name: Rc<str>,
    applied: HashMap<String, Applied>,
}

/// The visual states of a button or tray icon, followed while the style sheet asks for them.
struct Watch {
    /// Of a loading bar, and not of a button.
    bar: bool,
    current: Vec<String>,
    _events: Vec<EventRevoker>,
}

/// A box of our own beneath the one Windows animates.
struct Plate {
    panel: Panel,
    border: UIElement,
    /// Tell when Windows makes the one above smaller, or hides it.
    _sized: Option<EventRevoker>,
    _watch: Option<Listener>,
    /// The corners of the box it stands in for.
    radius: Option<String>,
}

/// The marks of the windows of an app, in place of the one Windows draws.
struct Marks {
    panel: Panel,
    holder: UIElement,
    count: usize,
    gap: f64,
    _watch: Vec<Listener>,
    /// Hears of the background of the button getting narrower, to make room for a second one.
    _sized: Option<EventRevoker>,
}

/// Hears of the changes of one property, until it is dropped.
pub struct Listener(IDependencyObject2, DependencyProperty, i64);

impl Listener {
    pub fn new(e: &impl Interface, property: windows_core::Result<DependencyProperty>, then: impl Fn() + Send + Sync + 'static) -> Option<Self> {
        let e: IDependencyObject2 = e.cast().ok()?;
        let property = property.ok()?;
        let token = e.RegisterPropertyChangedCallback(&property, &DependencyPropertyChangedCallback::new(move |_, _| then())).ok()?;
        Some(Self(e, property, token))
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        _ = self.0.UnregisterPropertyChangedCallback(&self.1, self.2);
    }
}

/// A size that Windows sets anew and we take back.
struct Held {
    e: FrameworkElement,
    /// How many times since when. Two that never agree must not keep the taskbar busy.
    tries: (std::time::Instant, u32),
    _watch: Listener,
}

/// Takes an element of ours away from where it was put.
pub fn remove_from(panel: &Panel, e: &UIElement) {
    let mut at = 0;
    if let Ok(children) = panel.Children()
        && children.IndexOf(e, &mut at).unwrap_or(false)
    {
        _ = children.RemoveAt(at);
    }
}

struct Applied {
    value: Value,
    original: Original,
}

fn span(ms: f32) -> TimeSpan {
    // In tenths of a microsecond.
    TimeSpan { duration: (ms * 10_000.0) as i64 }
}

/// Plays the way to values that are already set, so whatever happens to the animation the
/// element ends up right.
fn play(target: &DependencyObject, changes: &[(&str, f64, f64)], motion: map::Motion) -> windows_core::Result<()> {
    let time = span(motion.ms);
    let story = Storyboard::new()?;
    for &(name, from, to) in changes.iter().filter(|(_, from, to)| from != to) {
        if matches!(motion.ease, map::Ease::Bezier(_)) {
            let line = bent(from, to, motion)?;
            Storyboard::SetTarget(&line, target)?;
            Storyboard::SetTargetProperty(&line, name)?;
            story.Children()?.Append(&line)?;
            continue;
        }
        let a = DoubleAnimation::new()?;
        a.SetFrom(Some(from))?;
        a.SetTo(Some(to))?;
        let line: Timeline = a.cast()?;
        line.SetDuration(Duration { time_span: time, r#type: DurationType::TimeSpan })?;
        line.SetFillBehavior(FillBehavior::Stop)?;
        if motion.ease != map::Ease::Linear {
            let curve = CubicEase::new()?;
            curve.cast::<EasingFunctionBase>()?.SetEasingMode(match motion.ease {
                map::Ease::In => EasingMode::EaseIn,
                map::Ease::InOut => EasingMode::EaseInOut,
                _ => EasingMode::EaseOut,
            })?;
            a.SetEasingFunction(&curve.cast::<EasingFunctionBase>()?)?;
        }
        Storyboard::SetTarget(&line, target)?;
        Storyboard::SetTargetProperty(&line, name)?;
        story.Children()?.Append(&line)?;
    }
    story.Begin()
}

/// XAML's own splines can't go past the end and come back, so the curve is made of short straight steps.
fn bent(from: f64, to: f64, motion: map::Motion) -> windows_core::Result<Timeline> {
    let a = DoubleAnimationUsingKeyFrames::new()?;
    let frames = a.KeyFrames()?;
    let steps = (motion.ms / 12.0).ceil().clamp(8.0, 90.0) as usize;
    for i in 0..=steps {
        let time = i as f32 / steps as f32;
        let along = match i {
            0 => 0.0,
            i if i == steps => 1.0,
            _ => motion.ease.at(time),
        };
        let frame: DoubleKeyFrame = LinearDoubleKeyFrame::new()?.cast()?;
        frame.SetKeyTime(KeyTime { time_span: span(motion.ms * time) })?;
        frame.SetValue(from + (to - from) * f64::from(along))?;
        frames.Append(&frame)?;
    }
    let line: Timeline = a.cast()?;
    line.SetFillBehavior(FillBehavior::Stop)?;
    Ok(line)
}

/// What a property held before Chisel touched it.
enum Original {
    /// Nothing was set on the element itself, so clearing brings the old value back.
    Unset,
    Object(IInspectable),
    /// A plain value, as its type and text.
    Text(String, String),
    Null,
    Fade(Option<BrushTransition>),
    Transform(Option<Transform>, Point),
    Depth(Shadow, windows_numerics::Vector3),
}

/// How a property is addressed: its number and declared type.
struct Kind {
    index: u32,
    ty: String,
}

/// Each property's value without the animations running on top of it.
type Sources = HashMap<u32, Base>;

struct Base {
    source: i32,
    bits: i64,
    text: String,
    animated: bool,
}

pub struct State {
    pub diag: IXamlDiagnostics,
    base: IVisualTreeService,
    props: IVisualTreeService2,
    pub nodes: HashMap<Handle, Node>,
    kinds: HashMap<Rc<str>, HashMap<String, Rc<Kind>>>,
    pub sheet: Sheet,
    /// One brush serves every element with the same background.
    brushes: Vec<(map::Paint, Handle, IInspectable)>,
    pub picker: Picker,
    waking: Vec<(Handle, f64)>,
    /// By control.
    watches: HashMap<Handle, Watch>,
    /// Sizes that are ours and that Windows sets anew, such as the width of a running dot.
    held: HashMap<(Handle, &'static str), Held>,
    /// By the box they lie beneath.
    plates: HashMap<Handle, Plate>,
    /// By the mark of Windows'.
    marks: HashMap<Handle, Marks>,
    /// The pictures in place of an animation, by the animation, each with what holds it.
    stills: HashMap<Handle, (Panel, UIElement)>,
    /// Buttons whose name says how many windows there are, by their mark.
    counted: HashMap<Handle, Listener>,
    /// Elements of ours that have lost the one they belong to. They go once XAML is done with it.
    leaving: Vec<(Panel, UIElement)>,
    /// Boxes of Windows' that serve as a plate and are kept as big as the one above, with the margin they had.
    followers: HashMap<Handle, (Option<EventRevoker>, FrameworkElement, Thickness)>,
    /// Elements that were reported before the one they are in, by that one.
    orphans: HashMap<Handle, Vec<(usize, Handle)>>,
    /// Elements of ours by name, and what holds them.
    added: HashMap<&'static str, (Panel, UIElement)>,
    start_menu: bool,
    /// The window with the results of a search.
    search: bool,
    /// What keeps the search box from being moved.
    pub still: Option<[Option<Listener>; 3]>,
    /// The rows of the two strips of the Start menu, by number, with the height Windows gives them.
    rows: HashMap<u32, (RowDefinition, GridLength)>,
    /// The same for every part of every folder, so worked out once for each pass.
    folders: Option<Option<Folders>>,
    /// How big Windows makes each element, known while the sheet has lengths relative to it.
    natural: HashMap<Handle, (f32, f32)>,
    /// Elements to hear from when their size changes: windows, and what has no size yet.
    sized: HashMap<Handle, EventRevoker>,
    dirty: HashSet<Handle>,
    settling: bool,
    /// XAML is reporting a change: properties can be set, but nothing can be added or taken away.
    within: bool,
    /// For the names of our marks, which have to be all different.
    named: usize,
    pub extras: Extras,
    /// Problems found while applying, by line.
    problems: BTreeSet<(usize, String)>,
}

/// An element as the selectors see it.
struct View<'a>(&'a State, Handle, States);

#[derive(Clone, Copy, PartialEq)]
enum States {
    Current,
    /// As if no element were in any state.
    None,
    /// As if every element were in all of them.
    All,
}

impl css::Element for View<'_> {
    fn ty(&self) -> &str {
        self.0.nodes.get(&self.1).map_or("", |n| &n.ty)
    }
    fn name(&self) -> &str {
        self.0.nodes.get(&self.1).map_or("", |n| &n.name)
    }
    fn parent(&self) -> Option<Self> {
        let p = self.0.nodes.get(&self.1)?.parent;
        self.0.nodes.contains_key(&p).then_some(View(self.0, p, self.2))
    }
    fn index(&self) -> usize {
        let parent = self.0.nodes.get(&self.1).and_then(|n| self.0.nodes.get(&n.parent));
        parent.and_then(|p| p.children.iter().position(|c| *c == self.1)).map_or(1, |i| i + 1)
    }
    fn attr(&self, name: &str) -> Option<String> {
        match name {
            "title" => self.0.title(self.1),
            _ => self.0.property_text(self.1, name),
        }
    }
    /// Parts of a button are in the state their button is in.
    fn state(&self, state: css::State) -> bool {
        match self.2 {
            States::None => false,
            States::All => true,
            States::Current => {
                let is = |state: css::State| {
                    let near = std::iter::once(self.1).chain(self.0.ancestors(self.1)).find(|h| self.0.watches.get(h).is_some_and(|w| !w.bar));
                    near.and_then(|h| self.0.watches.get(&h)).is_some_and(|w| w.current.iter().any(|v| state.is_in(v)))
                };
                match state {
                    // Without its mark, Windows says that it isn't.
                    css::State::Running | css::State::Closed if is(css::State::Closed) && self.0.is_loading(self.1) => state == css::State::Running,
                    // Said by the loading bar, for its button too.
                    css::State::Error | css::State::Paused if self.0.loading_bar(self.1).and_then(|b| self.0.watches.get(&b)).is_some_and(|w| w.current.iter().any(|v| state.is_in(v))) => true,
                    _ => is(state),
                }
            }
        }
    }
}

impl State {
    fn new(diag: IXamlDiagnostics, service: &IVisualTreeService3) -> Self {
        Self {
            diag,
            base: service.cast().unwrap(),
            props: service.cast().unwrap(),
            nodes: HashMap::new(),
            kinds: HashMap::new(),
            sheet: Sheet::default(),
            brushes: vec![],
            picker: Picker::default(),
            waking: vec![],
            watches: HashMap::new(),
            plates: HashMap::new(),
            held: HashMap::new(),
            marks: HashMap::new(),
            stills: HashMap::new(),
            counted: HashMap::new(),
            leaving: vec![],
            followers: HashMap::new(),
            orphans: HashMap::new(),
            added: HashMap::new(),
            start_menu: false,
            search: false,
            still: None,
            rows: HashMap::new(),
            folders: None,
            natural: HashMap::new(),
            sized: HashMap::new(),
            dirty: HashSet::new(),
            settling: false,
            within: false,
            named: 0,
            extras: Extras::default(),
            problems: BTreeSet::new(),
        }
    }

    // ---- Tree -------------------------------------------------------------------------

    pub fn drain(&mut self) {
        self.folders = None;
        while let Some(c) = QUEUE.with(|q| q.borrow_mut().pop_front()) {
            match c {
                Change::Add { handle, parent, index, mut ty, mut name } => {
                    // Two elements of XAML can't share a name, but for the style each mark is the mark of an app.
                    if name.starts_with(OWN_MARK) {
                        name = MARK.into();
                    } else if name.starts_with(OWN_ROW) {
                        name = MARKS.into();
                    } else if name.starts_with(OWN_ICON) {
                        name = ICON.into();
                    } else if name == OWN_FIELD && self.start_menu {
                        name = FIELD.into();
                    } else if Extras::is_bin(&name) {
                        // What is said of all the apps goes for the bin too.
                        ty = "Taskbar.TaskListButton".into();
                    }
                    if let Some(p) = self.nodes.get_mut(&parent) {
                        p.children.retain(|c| *c != handle);
                        let at = index.min(p.children.len());
                        p.children.insert(at, handle);
                    } else if parent != 0 {
                        self.orphans.entry(parent).or_default().push((index, handle));
                    }
                    match self.nodes.get_mut(&handle) {
                        Some(n) => n.parent = parent,
                        None => {
                            let mut own = self.orphans.remove(&handle).unwrap_or_default();
                            own.retain(|(_, c)| self.nodes.get(c).is_some_and(|c| c.parent == handle));
                            own.sort_by_key(|(at, _)| *at);
                            let node = Node { parent, children: own.into_iter().map(|(_, c)| c).collect(), ty: ty.into(), name: name.into(), applied: HashMap::new() };
                            self.nodes.insert(handle, node);
                        }
                    }
                    // Styling right away avoids a flash; the pass that follows sees the final tree.
                    if !self.sheet.rules.is_empty() {
                        self.style(handle);
                    }
                    self.dirty.insert(handle);
                }
                Change::Remove(handle) => {
                    if let Some(p) = self.nodes.get(&handle).map(|n| n.parent)
                        && let Some(p) = self.nodes.get_mut(&p)
                    {
                        p.children.retain(|c| *c != handle);
                    }
                    self.forget(handle);
                }
            }
            if !self.settling {
                self.settling = true;
                ui::post_settle();
            }
        }
    }

    fn forget(&mut self, handle: Handle) {
        // An element can come back later, so it must not leave with our values on it.
        let names: Vec<_> = self.nodes.get(&handle).map(|n| n.applied.keys().cloned().collect()).unwrap_or_default();
        for name in names {
            self.restore(handle, &name);
        }
        self.dirty.remove(&handle);
        self.watches.remove(&handle);
        self.natural.remove(&handle);
        self.sized.remove(&handle);
        self.leaving.extend(self.plates.remove(&handle).map(|p| (p.panel, p.border)));
        self.followers.remove(&handle);
        self.orphans.remove(&handle);
        self.held.retain(|(h, _), _| *h != handle);
        self.counted.remove(&handle);
        self.leaving.extend(self.marks.remove(&handle).map(|m| (m.panel, m.holder)));
        self.leaving.extend(self.stills.remove(&handle));
        if let Some(n) = self.nodes.get(&handle) {
            let name = n.name.clone();
            self.added.remove(if &*name == FIELD { OWN_FIELD } else { &*name });
        }
        if let Some(n) = self.nodes.remove(&handle) {
            for c in n.children {
                if self.nodes.get(&c).is_some_and(|c| c.parent == handle) {
                    self.forget(c);
                }
            }
        }
    }

    pub fn settle(&mut self) {
        self.folders = None;
        self.settling = false;
        for (panel, e) in std::mem::take(&mut self.leaving) {
            remove_from(&panel, &e);
        }
        if self.start_menu {
            self.add_areas();
        }
        if self.search {
            self.fit_search();
        }
        let mut dirty = std::mem::take(&mut self.dirty);
        // A loading bar says that its app is open, which matters to the whole button.
        let loading: Vec<_> = dirty.iter().filter(|h| self.name_of(**h) == LOADING).filter_map(|h| self.ancestors(*h).nth(1)).collect();
        dirty.extend(loading);
        if !self.sheet.rules.is_empty() {
            // How many apps are pinned decides how tall their list is.
            if self.start_menu {
                // The list of the folders comes before them, and is only known by them.
                for list in [self.named(PINNED), self.named("AllListHeading"), self.folder_list()].into_iter().flatten() {
                    self.style(list);
                }
            }
            let mut done = HashSet::new();
            self.watch(dirty.iter().copied().collect());
            for h in dirty {
                self.style_subtree(h, &mut done);
            }
            self.fit_menu();
        }
        self.fit_extras();
        server::emit(json!({ "t": "changed" }));
    }

    pub fn element<T: Interface>(&self, h: Handle) -> Option<T> {
        unsafe { self.diag.GetIInspectableFromHandle(h) }.ok()?.cast().ok()
    }

    pub fn title(&self, h: Handle) -> Option<String> {
        let e: DependencyObject = self.element(h)?;
        AutomationProperties::GetName(&e).ok().map(|s| s.to_string()).filter(|s| !s.is_empty())
    }

    pub fn roots(&self) -> Vec<Handle> {
        let mut r: Vec<_> = self.nodes.iter().filter(|(_, n)| !self.nodes.contains_key(&n.parent)).map(|(h, _)| *h).collect();
        r.sort();
        r
    }

    pub fn children(&self, h: Handle) -> &[Handle] {
        self.nodes.get(&h).map_or(&[], |n| &n.children)
    }

    pub fn type_of(&self, h: Handle) -> &str {
        self.nodes.get(&h).map_or("", |n| short_type(&n.ty))
    }

    pub fn name_of(&self, h: Handle) -> &str {
        self.nodes.get(&h).map_or("", |n| &n.name)
    }

    /// The value Chisel gave to a property.
    pub fn applied(&self, h: Handle, name: &str) -> Option<&Value> {
        Some(&self.nodes.get(&h)?.applied.get(name)?.value)
    }

    /// Position and size relative to the root of the element's window, in XAML units.
    pub fn bounds(&self, h: Handle) -> Option<Rect> {
        let e: FrameworkElement = self.element(h)?;
        let size = Rect { x: 0.0, y: 0.0, width: e.ActualWidth().ok()? as f32, height: e.ActualHeight().ok()? as f32 };
        let ui: UIElement = e.cast().ok()?;
        ui.TransformToVisual(None).ok()?.TransformBounds(Rect { x: self.indent(h, size.width).unwrap_or(0.0), ..size }).ok()
    }

    /// How far into its room a text begins: XAML says how wide its letters are, but not that they lie at the other end.
    fn indent(&self, h: Handle, width: f32) -> Option<f32> {
        let text: TextBlock = self.element(h)?;
        let free = text.cast::<UIElement>().ok()?.RenderSize().ok()?.width - width;
        match text.TextAlignment().ok()? {
            TextAlignment::Right => Some(free.max(0.0)),
            TextAlignment::Center => Some(free.max(0.0) / 2.0),
            _ => None,
        }
    }

    pub fn root_of(&self, mut h: Handle) -> Handle {
        while let Some(n) = self.nodes.get(&h)
            && self.nodes.contains_key(&n.parent)
        {
            h = n.parent;
        }
        h
    }

    /// The topmost visible element at a point, searching from the last child drawn.
    pub fn hit(&self, h: Handle, x: f32, y: f32) -> Option<Handle> {
        // Some containers are larger than what they hold and lie over other things, so what
        // draws nothing counts only where there is nothing else.
        self.hit_if(h, x, y, true).or_else(|| self.hit_if(h, x, y, false))
    }

    /// Whether an element has something to see or, like XAML itself has it, at least a transparent background.
    pub fn draws(&self, h: Handle) -> bool {
        match self.type_of(h) {
            "TextBlock" | "Image" | "FontIcon" => return true,
            _ if self.element::<IShape>(h).is_some() => return true,
            _ => {}
        }
        if let Some(b) = self.element::<IBorder>(h) {
            return b.Background().is_ok();
        }
        if let Some(p) = self.element::<IPanel>(h) {
            return p.Background().is_ok();
        }
        self.element::<IContentPresenter4>(h).is_some_and(|c| c.Background().is_ok())
    }

    fn hit_if(&self, h: Handle, x: f32, y: f32, drawn: bool) -> Option<Handle> {
        let shown = self.element::<UIElement>(h).is_none_or(|e| e.Visibility().is_ok_and(|v| v == Visibility::Visible));
        if !shown {
            return None;
        }
        let node = self.nodes.get(&h)?;
        // These lie over the Start menu and draw nothing.
        if matches!(&*node.name, picker::COVER | "MainMenuHighContrastBorder" | "DropShadowDismissTarget") {
            return None;
        }
        let holds = |r: Rect| x >= r.x && y >= r.y && x < r.x + r.width && y < r.y + r.height;
        // What has been scrolled out of sight can't be pointed at.
        if short_type(&node.ty) == "ScrollContentPresenter" && !self.bounds(h).is_some_and(holds) {
            return None;
        }
        if let Some(found) = node.children.iter().rev().find_map(|c| self.hit_if(*c, x, y, drawn)) {
            return Some(found);
        }
        (self.bounds(h).is_some_and(holds) && (!drawn || self.draws(h))).then_some(h)
    }

    fn describe(&self, h: Handle, visible: bool) -> Json {
        let n = &self.nodes[&h];
        let shown = visible && self.element::<UIElement>(h).is_none_or(|e| e.Visibility().is_ok_and(|v| v == Visibility::Visible));
        let mut j = json!({ "h": h.to_string(), "ty": &*n.ty });
        if !n.name.is_empty() {
            j["id"] = json!(&*n.name);
        }
        if let Some(t) = self.title(h) {
            j["title"] = json!(t);
        }
        if let Some(r) = self.bounds(h).filter(|_| shown) {
            j["r"] = json!([r.x, r.y, r.width, r.height]);
        }
        if let Some((w, height)) = self.natural.get(&h) {
            j["n"] = json!([w, height]);
        }
        if let Some(w) = self.watches.get(&h) {
            j["states"] = json!(w.current);
        }
        if !n.applied.is_empty() {
            j["styled"] = json!(n.applied.len());
        }
        if !n.children.is_empty() {
            j["c"] = n.children.iter().filter(|c| self.nodes.contains_key(c)).map(|c| self.describe(*c, shown)).collect();
        }
        j
    }

    // ---- Commands ---------------------------------------------------------------------

    pub fn command(&mut self, m: &Json) {
        let handle = || m["h"].as_str().and_then(|h| h.parse::<Handle>().ok());
        match m["t"].as_str().unwrap_or("") {
            "css" => {
                lang::set(m["lang"].as_str().unwrap_or(""));
                self.search = m["search"].as_bool().unwrap_or(false);
                self.load(m["text"].as_str().unwrap_or(""), m["start"].as_bool().unwrap_or(false));
                self.load_extras(&m["extras"]);
            }
            "bin" => self.load_bin_picture(m["hex"].as_str().unwrap_or("")),
            "tree" => {
                let roots: Vec<_> = self.roots().into_iter().map(|h| self.describe(h, true)).collect();
                server::emit(json!({ "t": "tree", "roots": roots }));
            }
            "props" => {
                if let Some(h) = handle() {
                    let props = self.properties(h);
                    server::emit(json!({ "t": "props", "h": h.to_string(), "props": props, "radius": self.usual_radius(h) }));
                }
            }
            "scene" => {
                let mut all = vec![];
                for h in self.roots() {
                    // Without a frame to draw, XAML puts off placing what has changed.
                    if let Some(e) = self.element::<UIElement>(h) {
                        _ = e.UpdateLayout();
                    }
                    scene::describe(self, h, &mut all);
                }
                server::emit(json!({ "t": "scene", "roots": all }));
            }
            "where" => {
                let window = m["window"].as_i64().unwrap_or(0) as isize;
                let (at, sure) = self.button_of(window, m["app"].as_str().unwrap_or(""), m["title"].as_str().unwrap_or("")).unzip();
                server::emit(json!({ "t": "where", "window": window, "r": at, "sure": sure }));
            }
            "pick" => self.pick(m["on"].as_bool().unwrap_or(false)),
            "highlight" => {
                let all = m["hs"].as_array().into_iter().flatten().filter_map(|h| h.as_str()?.parse().ok());
                self.highlight(&all.collect::<Vec<_>>());
            }
            _ => {}
        }
    }

    fn load(&mut self, text: &str, start_menu: bool) {
        let start = std::time::Instant::now();
        self.sheet = css::parse(text);
        self.folders = None;
        self.sheet.keep(start_menu || self.search);
        self.start_menu = start_menu;
        if start_menu {
            self.add_areas();
        }
        if self.search {
            self.fit_search();
        }
        self.brushes.clear();
        self.problems = self.sheet.errors.iter().map(|e| (e.line, e.message.clone())).collect();
        // Windows draws nothing for a picture that isn't there, and doesn't say so.
        for d in self.sheet.rules.iter().flat_map(|r| &r.decls) {
            if let Some(path) = map::local_file(&d.value).filter(|p| !std::path::Path::new(p).is_file()) {
                self.problems.insert((d.line, say!("I can't find the picture {path}", "Non trovo l'immagine {path}")));
            }
        }
        if !units::sheet_needs_sizes(&self.sheet) {
            self.natural.clear();
            self.sized.clear();
        } else if self.natural.is_empty() {
            self.measure_all();
        }
        if !self.sheet.uses_states() {
            self.watches.clear();
        }
        let all: Vec<_> = self.nodes.keys().copied().collect();
        self.watch(all.clone());
        for h in all {
            self.style(h);
        }
        self.drop_plates();
        self.fit_menu();
        let hits: Vec<_> = self
            .sheet
            .rules
            .iter()
            .map(|r| {
                let n = self.nodes.keys().filter(|h| r.selectors.iter().any(|s| s.matches(&View(self, **h, States::All)))).count();
                json!({ "line": r.line, "n": n })
            })
            .collect();
        let problems: Vec<_> = self.problems.iter().map(|(l, m)| json!({ "line": l, "message": m })).collect();
        server::emit(json!({ "t": "applied", "us": start.elapsed().as_micros() as u64, "rules": hits, "errors": problems }));
    }

    // ---- Sizes ------------------------------------------------------------------------

    /// Notes how big everything is without our styles. Counting from what a style made of an
    /// element would shrink it a little more every time.
    fn measure_all(&mut self) {
        let sheet = std::mem::take(&mut self.sheet);
        let all: Vec<_> = self.nodes.keys().copied().collect();
        for h in &all {
            self.style(*h);
        }
        // A root can be the window itself, which has no layout of its own.
        let roots = self.roots().into_iter().flat_map(|r| std::iter::once(r).chain(self.nodes[&r].children.first().copied()));
        for e in roots.filter_map(|h| self.element::<UIElement>(h)) {
            _ = e.UpdateLayout();
        }
        self.sheet = sheet;
        self.natural.clear();
        self.sized.clear();
        for h in all {
            self.natural_size(h);
        }
    }

    fn natural_size(&mut self, h: Handle) -> Option<(f32, f32)> {
        if let Some(size) = self.natural.get(&h) {
            return Some(*size);
        }
        let size = self.size_now(h)?;
        Some(*self.natural.entry(h).or_insert(size))
    }

    fn size_now(&self, h: Handle) -> Option<(f32, f32)> {
        let e: FrameworkElement = self.element(h)?;
        let size = (e.ActualWidth().ok()? as f32, e.ActualHeight().ok()? as f32);
        (size.0 > 0.0 && size.1 > 0.0).then_some(size)
    }

    fn tell_when_sized(&mut self, h: Handle) {
        if !self.sized.contains_key(&h)
            && let Some(e) = self.element::<FrameworkElement>(h)
            && let Ok(event) = e.SizeChanged(move |_, _| _ = ui::post(move |s| s.size_changed(h)))
        {
            self.sized.insert(h, event);
        }
    }

    fn size_changed(&mut self, h: Handle) {
        if self.start_menu && self.menu_content().is_some_and(|c| c == h || self.children(c).contains(&h)) {
            return self.fit_menu();
        }
        if self.start_menu && self.name_of(h) == "MainMenu" {
            // The apps and the folders share out its width.
            self.folders = None;
            for h in self.nodes.keys().copied().collect::<Vec<_>>() {
                self.style(h);
            }
            return;
        }
        let Some(now) = self.size_now(h) else { return };
        match self.natural.get(&h).copied() {
            // Another screen, or another scale: everything counts from new sizes.
            Some(old) if self.window_of(h) == Some(h) => {
                if (old.0 - now.0).abs().max((old.1 - now.1).abs()) > 0.5 {
                    self.measure_all();
                    let all: Vec<_> = self.nodes.keys().copied().collect();
                    for h in all {
                        self.style(h);
                    }
                }
            }
            _ => self.style(h),
        }
    }

    /// The outermost element with a size.
    fn window_of(&mut self, h: Handle) -> Option<Handle> {
        let around: Vec<_> = std::iter::once(h).chain(self.ancestors(h)).collect();
        around.into_iter().rev().find(|a| self.natural_size(*a).is_some())
    }

    /// Turns relative lengths into pixels, leaving out those that can't be known yet.
    pub fn resolve_lengths(&mut self, h: Handle, decls: &mut Vec<Decl>) {
        if decls.iter().any(|d| units::needs_sizes(&d.name, &d.value)) {
            let window = self.window_of(h);
            let parent = self.ancestors(h).next();
            // Corners and shifts don't change a size, so these can follow the real one.
            let own = self.size_now(h);
            let around = parent.and_then(|p| self.natural_size(p));
            let view = window.and_then(|w| self.natural_size(w));
            if let Some(w) = window {
                self.tell_when_sized(w);
            }
            let known = |d: &Decl| {
                view.is_some() && if units::of_itself(&d.name) { own.is_some() } else { around.is_some() }
            };
            let follows = decls.iter().any(|d| {
                units::needs_sizes(&d.name, &d.value) && (units::of_itself(&d.name) || !known(d))
            });
            decls.retain(|d| !units::needs_sizes(&d.name, &d.value) || known(d));
            if follows {
                self.tell_when_sized(h);
            }
            let sizes = Sizes { own: own.unwrap_or_default(), parent: around.unwrap_or_default(), view: view.unwrap_or_default() };
            for d in decls {
                d.value = units::to_pixels(&d.name, &d.value, &sizes);
            }
        } else {
            for d in decls {
                d.value = units::to_pixels(&d.name, &d.value, &Sizes::default());
            }
        }
    }

    /// Puts a box behind the search field and one behind the bar at the bottom, over the whole width of the menu. Empty,
    /// they change nothing.
    fn add_areas(&mut self) {
        for (name, beside, room) in [(SEARCH_AREA, "SearchBoxToggleButton", STRIP), (FOOTER_AREA, "NavPanePlaceholder", FOOTER)] {
            // The tree says whether it is there. Windows can take it away without telling: it goes in again then.
            if self.nodes.values().any(|n| &*n.name == name) {
                continue;
            }
            let Some(mut row) = self.named(beside) else { continue };
            // The field is in a row of its own, the bar is the row.
            if name == SEARCH_AREA {
                row = self.nodes.get(&row).map_or(row, |n| n.parent);
            }
            if self.nodes.get(&row).is_none_or(|n| self.name_of(n.parent) != "MainContent") {
                continue;
            }
            self.take_out(name);
            if let Err(e) = self.insert_area(name, row, room) {
                server::emit(json!({ "t": "error", "message": say!("I can't prepare the strips of the Start menu: {}", "Non riesco a preparare le fasce del menu Start: {}"; e.message()) }));
            }
            // What is around looks different now.
            let around = ["AcrylicOverlay", beside].map(|name| self.named(name));
            self.dirty.extend(around.into_iter().flatten());
        }
        self.fit_field();
    }

    /// The box of the search field as Windows made it. Ours comes before it.
    fn windows_field(&self) -> Option<Handle> {
        let one = self.nodes.iter().find(|(h, n)| &*n.name == FIELD && self.in_field(**h))?;
        self.children(one.1.parent).iter().copied().rfind(|h| self.name_of(*h) == FIELD)
    }

    /// Windows holds the look of the search box with an animation that never ends, over any other. So as soon as the style
    /// has something to say of it, one of ours takes its place.
    fn fit_field(&mut self) -> Option<()> {
        let field = self.windows_field()?;
        let wanted = self.sheet.cascade(&View(self, field, States::All)).iter().any(|d| map::is_box(&d.name));
        if self.added.contains_key(OWN_FIELD) != wanted {
            self.take_out(OWN_FIELD);
            if wanted {
                let panel: Panel = self.element(self.nodes.get(&field)?.parent)?;
                let new = field_like(&self.element(field)?)?;
                self.put_in(OWN_FIELD, panel, new, field, 0)?;
            }
            self.dirty.insert(field);
        }
        Some(())
    }

    fn insert_area(&mut self, name: &'static str, row: Handle, room: [f32; 4]) -> windows_core::Result<()> {
        let panel: Panel = self.element(self.nodes.get(&row).map_or(0, |n| n.parent)).ok_or(E_FAIL)?;
        let beside: FrameworkElement = self.element(row).ok_or(E_FAIL)?;
        let border = Border::new()?;
        // With a background, even one nobody sees, it can be picked.
        border.SetBackground(&SolidColorBrush::CreateInstanceWithColor(Color::default())?)?;
        // Empty, it takes no notice; the editor reads here how much room there is.
        let [t, r, b, l] = room;
        border.SetPadding(Thickness { left: l.into(), top: t.into(), right: r.into(), bottom: b.into() })?;
        let border: FrameworkElement = border.cast()?;
        Grid::SetRow(&border, Grid::GetRow(&beside)?)?;
        Grid::SetColumnSpan(&border, 99)?;
        border.cast::<UIElement>()?.SetIsHitTestVisible(false)?;
        self.put_in(name, panel, border, row, 0).ok_or(E_FAIL)?;
        Ok(())
    }

    /// Adds an element of ours before another, or `after` places later.
    pub fn put_in(&mut self, name: &'static str, panel: Panel, new: FrameworkElement, beside: Handle, after: u32) -> Option<()> {
        let mut at = 0;
        let children = panel.Children().ok()?;
        children.IndexOf(&self.element::<UIElement>(beside)?, &mut at).ok()?.then_some(())?;
        new.SetName(name).ok()?;
        let new: UIElement = new.cast().ok()?;
        children.InsertAt(at + after, &new).ok()?;
        self.added.insert(name, (panel, new));
        // XAML has reported the new element by now.
        self.drain();
        Some(())
    }

    pub fn take_out(&mut self, name: &str) {
        if let Some((panel, e)) = self.added.remove(name) {
            remove_from(&panel, &e);
        }
    }

    /// The strip is only seen because Windows lightens everything below it. So whoever wants no strip wants that to go
    /// too, and the whole menu gets the one background it was given.
    pub fn no_strip(&self, area: &[&Decl]) -> Option<[Decl; 2]> {
        let own = area.iter().rfind(|d| d.name.starts_with("background"))?;
        let make = |name: &str, value: &str| Decl { name: name.into(), value: value.into(), line: own.line, important: false };
        map::is_clear(&own.value).then(|| [make("background", "transparent"), make("border-width", "0px")])
    }

    /// The line above the bar, as the border of the preview of the windows.
    fn bar_line(&self) -> Option<Decl> {
        let line = self.nodes.iter().find(|(h, n)| {
            &*n.name == "BackgroundStroke" && self.ancestors(**h).any(|a| self.is_a(a, "TaskbarFrame"))
        });
        let said = self.sheet.cascade(&View(self, *line?.0, States::Current)).into_iter().rfind(|d| d.name.starts_with("background"))?;
        map::parse_color(&said.value).ok()?;
        Some(Decl { name: "border-color".into(), important: false, ..said.clone() })
    }

    pub fn named(&self, name: &str) -> Option<Handle> {
        self.nodes.iter().find(|(_, n)| &*n.name == name).map(|(h, _)| *h)
    }

    /// What the style says of an element, in pixels.
    fn said(&mut self, h: Handle, name: &str) -> Option<Decl> {
        let mut found: Vec<Decl> = self.sheet.cascade(&View(self, h, States::Current)).into_iter().filter(|d| d.name == name).cloned().collect();
        self.resolve_lengths(h, &mut found);
        found.pop()
    }

    /// `gap: 8px 12px`: between the rows, then between the columns.
    fn gap(&mut self, h: Handle) -> Option<(f32, f32, usize)> {
        let d = self.said(h, "gap")?;
        let [rows, columns, ..] = map::edges(&d.value)?;
        Some((rows.max(0.0), columns.max(0.0), d.line))
    }

    /// Windows spreads the room in the Start menu over many elements, some without a name. Here what a style says of the
    /// ones people know reaches those: the padding of the search strip, and the gap between pinned apps or folders.
    fn arrange(&mut self, h: Handle, decls: &mut Vec<Decl>) -> Option<()> {
        let node = self.nodes.get(&h)?;
        let (name, ty) = (node.name.clone(), short_type(&node.ty).to_string());
        let parent = node.parent;
        let children = node.children.clone();
        let px = |name: &str, value: String, line| Decl { name: name.into(), value, line, important: false };
        let mut give = |d: Decl| {
            if !decls.iter().any(|o| o.name == d.name) {
                decls.insert(0, d);
            }
        };
        match (&*name, &*ty) {
            ("PinnedList", _) => decls.retain(|d| d.name != "gap" && (d.name != "height" || d.value != FIT)),
            ("Root", "Grid") if self.name_of(parent) == PINNED => {
                let list = self.named("PinnedList")?;
                if self.said(list, "gap").is_some() || self.said(list, "margin").is_some() {
                    return None;
                }
                let (room, line) = self.wider()?;
                // The list keeps some more on its right, where nobody sees why.
                const INSIDE: f32 = 24.0;
                let columns = ((room - 36.0 - INSIDE) / TILE.0).floor();
                let side = (room - columns * TILE.0) / 2.0;
                if columns < 1.0 || side < INSIDE {
                    return None;
                }
                give(px("padding", format!("0px {}px 0px {side}px", side - INSIDE), line));
            }
            // With all of them there already, it would do nothing.
            ("ShowMorePinnedGrid", _) => {
                let list = self.named("PinnedList")?;
                let all = self.said(list, "height").filter(|d| d.value == FIT)?;
                give(px("display", "none".into(), all.line));
            }
            (_, "CategoryControl") => decls.retain(|d| d.name != "gap" && (d.name != "grid-template-columns" || map::columns(&d.value).is_none())),
            ("SearchBoxToggleButton", _) => {
                let area = self.named(SEARCH_AREA)?;
                if let Some(line) = self.hidden(area) {
                    give(px("display", "none".into(), line));
                }
                if let Some(f) = self.field() {
                    give(px("height", format!("{}px", f.height), f.line));
                }
                if let Some(d) = self.windows_field().and_then(|box_| self.said(box_, "width")) {
                    give(d);
                }
                let d = self.said(area, "padding")?;
                let [t, r, b, l] = map::edges(&d.value)?;
                // It is centered in the strip, and Windows has moved both of its ends already.
                give(px("margin", format!("{t}px {}px {b}px {}px", r - STRIP[1] + 4.0, l - STRIP[3]), d.line));
            }
            // Its size is the one of the button around it, or the two would part.
            (FIELD, _) if self.in_field(h) => decls.retain(|d| !matches!(&*d.name, "width" | "height")),
            ("SearchIconOn" | "SearchIconOff", _) => {
                let f = self.field()?;
                give(px("margin", format!("{}px 12px 0px {}px", f.lower(), f.padding[3]), f.line));
            }
            ("ContentPresenter", _) if self.in_field(h) => {
                let f = self.field()?;
                give(px("margin", format!("{}px {}px 1px 0px", f.lower(), f.padding[1] - Field::PADDING[1]), f.line));
            }
            ("NavPanePlaceholder", _) => {
                let area = self.named(FOOTER_AREA)?;
                if let Some(line) = self.hidden(area) {
                    give(px("display", "none".into(), line));
                }
                if let Some((bar, line)) = self.footer_bar() {
                    give(px("height", format!("{bar}px"), line));
                }
                let d = self.said(area, "padding")?;
                let [t, r, b, l] = map::edges(&d.value)?;
                give(px("margin", format!("{t}px {r}px {b}px {l}px"), d.line));
            }
            // Its height is the one of the placeholder around it.
            ("RootPanel", _) => decls.retain(|d| d.name != "height"),
            ("MainMenu", _) => decls.retain(|d| !matches!(&*d.name, "height" | "min-height" | "max-height")),
            ("MaxHeightEnforcer", _) => {
                let (height, line) = self.menu_height()?;
                give(px("height", format!("{}px", height + MENU_AROUND), line));
            }
            ("FrameRoot", _) => {
                let (height, line) = self.menu_height()?;
                give(px("max-height", format!("{}px", height + MENU_AROUND), line));
            }
            // Without the apps, their title and the room for them would stay.
            ("PinnedListHeaderGrid", _) => {
                let list = self.named("PinnedList")?;
                let line = self.hidden(list)?;
                give(px("display", "none".into(), line));
            }
            (_, "GridViewItem") if children.iter().any(|c| self.name_of(*c) == "RootGrid") => {
                let mut inside = children;
                for _ in 0..2 {
                    inside = inside.iter().flat_map(|c| self.children(*c).to_vec()).collect();
                }
                let folder = inside.into_iter().find(|c| self.is_a(*c, "CategoryControl"))?;
                if let Some(line) = self.hidden(folder) {
                    // Its place goes too.
                    give(px("display", "none".into(), line));
                }
                let f = self.folders(folder)?;
                // The gaps of Windows are a margin inside, which it holds with an animation. So this one makes up the difference.
                let more = f.rows - FOLDER_GAP.0;
                give(px("margin", format!("{}px {}px {}px 0px", more * 0.75, f.gap - FOLDER_GAP.1, more * 0.25), f.line));
            }
            ("AllListHeading", _) => {
                // Without what it is the title of, it would head nothing.
                let folder = self.any_folder()?;
                let line = self.hidden(folder)?;
                give(px("display", "none".into(), line));
            }
            (_, "ItemsWrapGrid") if self.folder_list() == Some(h) => {
                let folder = self.any_folder()?;
                let f = self.folders(folder)?;
                // The gap after the last one is outside of what is seen.
                give(px("margin", format!("0px {}px 11px 64px", (FOLDERS_BESIDE - 66.0 - f.gap - 2.0).min(0.0)), f.line));
                give(px("grid-template-columns", format!("repeat({}, 1fr)", f.columns), f.line));
            }
            ("", "Border") | ("SeeAllButton" | "ScrollViewer", _) if self.name_of(parent) == "RootGrid" => {
                let folder = self.nodes.get(&parent)?.parent;
                if !self.is_a(folder, "CategoryControl") {
                    return None;
                }
                let f = self.folders(folder)?;
                let square = f.width.min(FOLDER);
                match &*name {
                    "ScrollViewer" if f.width < FOLDER => {
                        // Four icons as big as there is room for.
                        let less = square - FOLDER + FOLDER_PADDING;
                        give(px("margin", format!("{FOLDER_PADDING}px {less}px {less}px {FOLDER_PADDING}px"), f.line));
                        give(px("scale", format!("{}", (square - 2.0 * FOLDER_PADDING) / (FOLDER - 2.0 * FOLDER_PADDING)), f.line));
                        give(px("transform-origin", "0px 0px".into(), f.line));
                    }
                    "ScrollViewer" => {
                        let left = FOLDER_PADDING + (f.width - FOLDER) / 2.0;
                        give(px("margin", format!("{FOLDER_PADDING}px {FOLDER_PADDING}px {FOLDER_PADDING}px {left}px"), f.line));
                    }
                    _ => {
                        give(px("width", format!("{}px", f.width), f.line));
                        if name.is_empty() {
                            give(px("height", format!("{square}px"), f.line));
                        }
                    }
                }
            }
            (PINNED, _) => {
                if let Some(line) = self.named("PinnedList").and_then(|list| self.hidden(list)) {
                    give(px("display", "none".into(), line));
                }
                // Windows counts the rows with its own tiles, and would leave one empty.
                let list = self.nodes.iter().find(|(l, n)| &*n.name == "PinnedList" && self.ancestors(**l).any(|a| a == h)).map(|(l, _)| *l)?;
                let all = self.said(list, "height").filter(|d| d.value == FIT);
                let less = self.room(62.0);
                let menu = self.named("MainMenu")?;
                if all.is_some() {
                    self.tell_when_sized(menu);
                }
                let room = less.map_or_else(|| self.size_now(menu).map(|s| s.0 - 62.0), |l| Some(l.0)).filter(|r| *r > TILE.0)?;
                // Not the elements: Windows keeps some around after their app is gone.
                let count = self.element::<IItemsControl>(list)?.Items().ok()?.Size().ok()? as usize;
                let rows = count.div_ceil((room / TILE.0).floor() as usize).max(1);
                let height = format!("{}px", rows as f32 * TILE.1);
                if let Some(d) = all {
                    give(px("height", height.clone(), d.line));
                }
                give(px("max-height", height, less?.2));
            }
            (n, _) if n.starts_with("RecommendedItemRoot") => {
                let Some((room, lost, line)) = self.room(54.0) else {
                    // As many as Windows puts side by side, up to where the button above them ends.
                    let (room, line) = self.wider()?;
                    let each = RECOMMENDED + RECOMMENDED_GAP;
                    let columns = ((room - RECOMMENDED_SIDE) / each).floor();
                    let width = ((room - 2.0 * RECOMMENDED_SIDE + RECOMMENDED_GAP) / columns - RECOMMENDED_GAP).floor();
                    if columns < 1.0 || width <= RECOMMENDED {
                        return None;
                    }
                    give(px("min-width", format!("{width}px"), line));
                    return None;
                };
                let cell = 256.0f32.min(((room - lost) / (room / 256.0).floor()).floor());
                give(px("min-width", format!("{}px", cell - 20.0), line));
                give(px("max-width", format!("{}px", cell - 20.0), line));
            }
            ("ContentBorder", _) if self.is_a(parent, "GridViewItem") => {
                let (rows, columns, line) = self.pinned(h).and_then(|list| self.gap(list))?;
                give(px("margin", format!("{}px {}px", rows / 2.0, columns / 2.0), line));
            }
            ("", "Grid") if self.name_of(parent) == "ContentPresenter" => {
                let above = self.nodes.get(&parent)?.parent;
                if self.name_of(above) != "DroppedFlickerWorkaroundWrapper" {
                    return None;
                }
                let list = self.pinned(h)?;
                let gap = self.gap(list);
                let room = self.room(62.0);
                let line = gap.map(|g| g.2).or(room.map(|r| r.2))?;
                let width = room.map_or(TILE.0, |(room, lost, _)| TILE.0.min(((room - lost) / (room / TILE.0).floor()).floor()));
                let (rows, columns, _) = gap.unwrap_or_default();
                give(px("width", format!("{}px", (width - columns).max(1.0)), line));
                give(px("height", format!("{}px", (TILE.1 - rows).max(1.0)), line));
            }
            _ => {}
        }
        Some(())
    }

    /// How the style wants the folders. None when it says nothing, and Windows' own sizes stay.
    fn folders(&mut self, folder: Handle) -> Option<Folders> {
        if let Some(known) = self.folders {
            return known;
        }
        let found = self.lay_folders(folder);
        self.folders = Some(found);
        found
    }

    fn lay_folders(&mut self, folder: Handle) -> Option<Folders> {
        let gap = self.gap(folder);
        let columns = self.said(folder, "grid-template-columns").and_then(|d| Some((map::columns(&d.value)?, d.line)));
        let taken = self.room(FOLDERS_BESIDE);
        let line = gap.map(|g| g.2).or(columns.map(|c| c.1)).or(taken.map(|t| t.2))?;
        let room = match taken {
            Some((room, lost, _)) => room - lost,
            None => self.size_now(self.named("MainMenu")?)?.0 - FOLDERS_BESIDE,
        };
        let count = columns.map_or(FOLDER_COLUMNS, |c| c.0).clamp(1, 12);
        let between = (count - 1) as f32;
        let (rows, gap) = match gap {
            Some((rows, gap, _)) => (rows, gap),
            // As big as they are, as long as there is something left between them.
            None if count > 1 => (FOLDER_GAP.0, ((room - FOLDER * count as f32) / between).floor().clamp(FOLDER_GAP.0, FOLDER_GAP.1)),
            None => FOLDER_GAP,
        };
        let width = ((room - gap * between) / count as f32).floor().max(40.0);
        Some(Folders { rows, gap, columns: count, width, line })
    }

    fn any_folder(&self) -> Option<Handle> {
        self.nodes.iter().find(|(_, n)| short_type(&n.ty) == "CategoryControl").map(|(h, _)| *h)
    }

    /// The line that hides an element, if one does.
    fn hidden(&mut self, h: Handle) -> Option<usize> {
        [("display", "none"), ("visibility", "hidden")].into_iter().find_map(|(name, off)| self.said(h, name).filter(|d| d.value == off).map(|d| d.line))
    }

    /// What lays the folders out.
    fn folder_list(&self) -> Option<Handle> {
        let folder = self.any_folder()?;
        self.ancestors(folder).find(|a| self.is_a(*a, "ItemsWrapGrid"))
    }

    fn is_a(&self, h: Handle, ty: &str) -> bool {
        self.nodes.get(&h).is_some_and(|n| short_type(&n.ty) == ty)
    }

    fn pinned(&self, h: Handle) -> Option<Handle> {
        self.ancestors(h).find(|a| self.name_of(*a) == "PinnedList")
    }

    /// With a width of its own, how much room the menu has for its content, and which line says so. Windows starts everything
    /// from the left, and what is too much would all be on the right.
    fn wider(&mut self) -> Option<(f32, usize)> {
        let menu = self.named("MainMenu")?;
        let line = self.said(menu, "width")?.line;
        let lost = self.room(0.0).map_or(0.0, |r| r.1);
        Some((self.size_now(menu)?.0 - 2.0 - lost, line))
    }

    /// How wide the menu is less `beside`, how much of that the padding around its content takes, and which line says so.
    /// None when it takes nothing.
    fn room(&mut self, beside: f32) -> Option<(f32, f32, usize)> {
        let (menu, content) = (self.named("MainMenu")?, self.named("AllAppsGrid")?);
        let (mut lost, mut line) = (0.0, 0);
        for name in ["padding", "margin"] {
            if let Some(d) = self.said(content, name)
                && let Some([_, r, _, l]) = map::edges(&d.value)
            {
                (lost, line) = (lost + r + l, d.line);
            }
        }
        (lost > 0.0).then_some((self.size_now(menu)?.0 - beside, lost, line))
    }

    /// Whether an element is part of the search field of the menu.
    fn in_field(&self, h: Handle) -> bool {
        self.ancestors(h).nth(1).is_some_and(|a| self.name_of(a) == "SearchBoxToggleButton")
    }

    /// The search field as the style wants it.
    fn field(&mut self) -> Option<Field> {
        let h = self.windows_field()?;
        let (height, padding) = (self.said(h, "height"), self.said(h, "padding"));
        Field::new(height.as_ref(), padding.as_ref())
    }

    /// How tall the bar at the bottom is, and which line says so. None when Windows decides.
    fn footer_bar(&mut self) -> Option<(f32, usize)> {
        let bar = self.named("RootPanel")?;
        if let Some(d) = self.said(bar, "height")
            && let Ok(n) = d.value.trim_end_matches("px").parse::<f32>()
        {
            return Some((n.max(1.0), d.line));
        }
        let d = self.said(bar, "padding")?;
        let [t, _, b, _] = map::edges(&d.value)?;
        Some((FOOTER_BAR + t + b, d.line))
    }

    /// The rows have a height of their own, so they have to follow what is in the strips.
    fn fit_rows(&mut self) {
        let height = |s: &mut Self, area: &str, bar: Option<f32>, usual: [f32; 4], usual_bar: f32| {
            let area = s.named(area)?;
            if s.hidden(area).is_some() {
                return Some(0.0);
            }
            let padding = s.said(area, "padding").and_then(|d| map::edges(&d.value));
            if padding.is_none() && bar.is_none() {
                return None;
            }
            let [t, _, b, _] = padding.unwrap_or(usual);
            Some((t + bar.unwrap_or(usual_bar) + b).max(0.0))
        };
        let field = self.field().map(|f| f.height);
        let search = height(self, SEARCH_AREA, field, STRIP, Field::HEIGHT);
        let bar = self.footer_bar().map(|b| b.0);
        let footer = height(self, FOOTER_AREA, bar, FOOTER, FOOTER_BAR);
        for (i, height) in [(0, search), (2, footer)] {
            let Some(height) = height else {
                if let Some((row, usual)) = self.rows.remove(&i) {
                    _ = row.SetHeight(usual);
                }
                continue;
            };
            if !self.rows.contains_key(&i) {
                let Some(row) = self.menu_row(i) else { continue };
                let Ok(usual) = row.Height() else { continue };
                self.rows.insert(i, (row, usual));
            }
            _ = self.rows[&i].0.SetHeight(GridLength { value: height.into(), grid_unit_type: GridUnitType::Pixel });
        }
    }

    fn menu_row(&self, i: u32) -> Option<RowDefinition> {
        self.element::<Grid>(self.named("MainContent")?)?.RowDefinitions().ok()?.GetAt(i).ok()
    }

    /// Its corners are those of the menu, less the border around it. `top` says which two.
    pub fn corners_of(&self, menu: &str, top: bool) -> Option<Decl> {
        let menu = self.named(menu)?;
        let own = self.sheet.cascade(&View(self, menu, States::Current)).into_iter().rfind(|d| d.name == "border-radius");
        let usual = || self.radius(menu);
        // One relative to the menu's size would mean another size here.
        let value = own.map(|d| d.value.clone()).filter(|v| !v.contains(['%', 'v', 'e'])).or_else(usual)?;
        let [tl, tr, br, bl] = map::edges(&value)?.map(|c| (c - 1.0).max(0.0));
        let value = if top { format!("{tl}px {tr}px 0px 0px") } else { format!("0px 0px {br}px {bl}px") };
        Some(Decl { name: "border-radius".into(), value, ..Decl::default() })
    }

    // ---- The height of the Start menu -------------------------------------------------

    /// What the menu scrolls through.
    fn menu_content(&self) -> Option<Handle> {
        let mut level = vec![self.named("AllAppsGrid")?];
        while !level.is_empty() {
            if let Some(h) = level.iter().find(|h| self.is_a(**h, "ItemsPresenter")) {
                return Some(*h);
            }
            level = level.iter().flat_map(|h| self.children(*h).to_vec()).collect();
        }
        None
    }

    /// How tall what is in there would like to be. Its own height says less: it is never smaller than what shows of it.
    fn tall(&self, content: Handle) -> f32 {
        let parts = self.children(content).iter().filter_map(|c| self.element::<UIElement>(*c)?.DesiredSize().ok()).map(|s| s.height);
        // What the list keeps free after the last one.
        let after = self.named("AllAppsGrid").and_then(|g| self.element::<IControl>(g)?.Padding().ok()).map_or(10.0, |p| p.top + p.bottom);
        let sum = parts.sum::<f32>();
        if sum > 0.0 { sum + after as f32 } else { 0.0 }
    }

    /// How tall the style wants the menu, and which line says so. None when Windows decides.
    fn menu_height(&mut self) -> Option<(f32, usize)> {
        let menu = self.named("MainMenu")?;
        let [height, min, max] = ["height", "min-height", "max-height"].map(|name| self.said(menu, name));
        let line = height.as_ref().or(min.as_ref()).or(max.as_ref())?.line;
        let frame = self.named("FrameRoot")?;
        let usual = match self.nodes.get(&frame)?.applied.get("MaxHeight").map(|a| &a.original) {
            Some(Original::Text(_, text)) => text.parse().ok()?,
            Some(Original::Object(value)) => value.cast::<IPropertyValue>().ok()?.GetDouble().ok()?,
            _ => self.element::<FrameworkElement>(frame)?.MaxHeight().ok()?,
        } as f32;
        let room = self.size_now(self.nodes.get(&frame)?.parent)?.1 - MENU_ABOVE - MENU_AROUND;
        let content = self.menu_content().map_or(0.0, |h| self.tall(h));
        let strips: f32 = [0, 2].map(|i| self.menu_row(i).and_then(|r| r.Height().ok()).filter(|h| h.grid_unit_type == GridUnitType::Pixel).map_or(0.0, |h| h.value as f32)).iter().sum();
        // Not laid out yet, it says nothing of its height.
        let content = if content > 0.0 { content + strips + 2.0 } else { usual - MENU_AROUND };
        let value = |d: &Option<Decl>| d.as_ref().map(|d| d.value.clone());
        let [height, min, max] = [value(&height), value(&min), value(&max)];
        Some((map::menu_height(content, usual - MENU_AROUND, room, height.as_deref(), min.as_deref(), max.as_deref()).round(), line))
    }

    /// Gives the menu the height the style wants. Two elements of Windows' decide it together.
    fn fit_menu(&mut self) {
        if !self.start_menu {
            return;
        }
        if let Some(content) = self.menu_content()
            && self.menu_height().is_some()
        {
            for part in self.children(content).to_vec() {
                self.tell_when_sized(part);
            }
        }
        if let Some(menu) = self.named("MainMenu").filter(|m| self.applied(*m, "Width").is_some()) {
            self.tell_when_sized(menu);
        }
        for h in ["FrameRoot", "MaxHeightEnforcer"].into_iter().filter_map(|n| self.named(n)).collect::<Vec<_>>() {
            self.style(h);
        }
    }

    /// Looks at every element again, as something other than the style has changed.
    pub fn restyle(&mut self) {
        for h in self.nodes.keys().copied().collect::<Vec<_>>() {
            self.style(h);
        }
    }

    /// Puts every element back and forgets the style sheet.
    pub fn reset(&mut self) {
        self.start_menu = false;
        self.search = false;
        for (_, (row, usual)) in self.rows.drain() {
            _ = row.SetHeight(usual);
        }
        for name in self.added.keys().copied().collect::<Vec<_>>() {
            self.take_out(name);
        }
        self.stop_picking();
        self.drop_extras();
        self.sheet = Sheet::default();
        self.brushes.clear();
        self.watches.clear();
        self.natural.clear();
        self.sized.clear();
        let all: Vec<_> = self.nodes.keys().copied().collect();
        for h in all {
            self.style(h);
        }
        self.drop_plates();
    }

    /// Forgets every element: a new connection is about to tell of all of them.
    pub fn begin_again(&mut self, diag: IXamlDiagnostics, service: &IVisualTreeService3) {
        self.reset();
        self.drain();
        for (panel, e) in std::mem::take(&mut self.leaving) {
            remove_from(&panel, &e);
        }
        // The names of our elements go on from where they were: two can't share one.
        *self = Self { named: self.named, ..Self::new(diag, service) };
        QUEUE.with(|q| q.borrow_mut().clear());
    }

    /// Windows can tell of an element and yet not find it by its handle, as with the parts of the Start button after 0.5.0 has
    /// run. Asking for the handle, with the element taken from its panel, makes Windows find it again.
    fn recognize(&self) {
        let lost = |h: Handle| unsafe { self.diag.GetIInspectableFromHandle(h) }.is_err();
        let parents: BTreeSet<_> = self.nodes.iter().filter(|(h, _)| lost(**h)).map(|(_, n)| n.parent).collect();
        for children in parents.into_iter().filter_map(|p| self.element::<Panel>(p)?.Children().ok()) {
            for e in (0..children.Size().unwrap_or(0)).filter_map(|i| children.GetAt(i).ok()?.cast::<IInspectable>().ok()) {
                _ = unsafe { self.diag.GetHandleFromIInspectable(&e) };
            }
        }
    }

    /// Forgets what a new connection told of but is gone: it goes by a list from just before the style was taken off.
    pub fn prune(&mut self) {
        self.recognize();
        let gone = |h: &Handle| {
            let panel = self.element::<Panel>(self.nodes.get(h)?.parent)?;
            let e = self.element::<UIElement>(*h)?;
            let there = panel.Children().ok()?.IndexOf(&e, &mut 0).ok()?;
            (!there).then_some(*h)
        };
        for h in self.nodes.keys().filter_map(gone).collect::<Vec<_>>() {
            if let Some(parent) = self.nodes.get(&h).map(|n| n.parent).and_then(|p| self.nodes.get_mut(&p)) {
                parent.children.retain(|c| *c != h);
            }
            self.forget(h);
        }
    }

    // ---- States -----------------------------------------------------------------------

    /// Follows the visual states of the controls these elements belong to.
    fn watch(&mut self, elements: Vec<Handle>) {
        if !self.sheet.uses_states() {
            return;
        }
        for h in elements {
            // A control keeps its states on the root of its template.
            let Some(control) = self.nodes.get(&h).map(|n| n.parent) else { continue };
            let bar = self.name_of(control) == LOADING;
            if self.watches.contains_key(&control) || !bar && !self.nodes.get(&control).is_some_and(|n| is_button(&n.ty)) {
                continue;
            }
            let Some(root) = self.element::<FrameworkElement>(h) else { continue };
            let Ok(groups) = VisualStateManager::GetVisualStateGroups(&root) else { continue };
            let mut watch = Watch { bar, current: vec![], _events: vec![] };
            for i in 0..groups.Size().unwrap_or(0) {
                let Ok(group) = groups.GetAt(i) else { continue };
                let index = watch.current.len();
                watch.current.push(group.CurrentState().and_then(|s| s.Name()).map(|n| n.to_string()).unwrap_or_default());
                let event = group.CurrentStateChanging(move |_, e| {
                    let name = e.as_ref().and_then(|e| e.NewState().ok()?.Name().ok()).map(|n| n.to_string()).unwrap_or_default();
                    ui::post(move |s| s.state_changed(control, index, name));
                });
                watch._events.extend(event);
            }
            if !watch.current.is_empty() {
                self.watches.insert(control, watch);
            }
        }
    }

    /// What has no states of its own, as the bin, is told of them: the names are those Windows uses.
    pub fn say_state(&mut self, control: Handle, name: &str) {
        if !self.sheet.uses_states() || !self.nodes.contains_key(&control) {
            return;
        }
        self.watches.entry(control).or_insert_with(|| Watch { bar: false, current: vec![String::new(), "NoRunningIndicator".into()], _events: vec![] });
        self.state_changed(control, 0, name.into());
    }

    fn state_changed(&mut self, control: Handle, group: usize, name: String) {
        let around = self.ancestors(control).nth(1);
        let Some(w) = self.watches.get_mut(&control) else { return };
        // What a loading bar says is for the whole button.
        let whole = around.filter(|_| w.bar).unwrap_or(control);
        let Some(current) = w.current.get_mut(group) else { return };
        let means = |name: &str| css::State::ALL.map(|(_, s)| s.is_in(name));
        let same = means(current) == means(&name);
        *current = name;
        if !same {
            self.style_subtree(whole, &mut HashSet::new());
        }
    }

    // ---- Styles -----------------------------------------------------------------------

    fn style_subtree(&mut self, h: Handle, done: &mut HashSet<Handle>) {
        if !self.nodes.contains_key(&h) || !done.insert(h) {
            return;
        }
        self.style(h);
        for c in self.nodes.get(&h).map(|n| n.children.clone()).unwrap_or_default() {
            self.style_subtree(c, done);
        }
    }

    /// The box a button or tray icon draws its background with, and the unnamed one beneath it.
    /// Windows recolors the first when the button is hovered or active, but not the second.
    fn surface(&self, h: Handle, depth: usize) -> Option<Handle> {
        self.nodes.get(&h)?.children.iter().find_map(|c| {
            let n = self.nodes.get(c)?;
            match &*n.name {
                "BackgroundElement" | "BackgroundBorder" => Some(*c),
                _ if depth == 0 || is_button(&n.ty) => None,
                _ => self.surface(*c, depth - 1),
            }
        })
    }

    fn plate(&self, surface: Handle) -> Option<Handle> {
        let parent = self.nodes.get(&self.nodes.get(&surface)?.parent)?;
        if self.name_of(surface) == SECOND {
            // The one of the button comes before it, so only its neighbor can be its own.
            let at = parent.children.iter().position(|c| *c == surface)?;
            let before = *parent.children.get(at.checked_sub(1)?)?;
            return (self.plates.contains_key(&surface) && self.name_of(before).is_empty() && self.is_a(before, "Border")).then_some(before);
        }
        parent.children.iter().copied().take_while(|c| *c != surface).find(|c| {
            self.nodes.get(c).is_some_and(|n| n.name.is_empty() && short_type(&n.ty) == "Border")
        })
    }

    /// Puts a box beneath one that has none, so that what is drawn on it shows in every state.
    fn add_plate(&mut self, surface: Handle) -> Option<()> {
        let box_: FrameworkElement = self.element(surface)?;
        let panel: Panel = self.element(self.nodes.get(&surface)?.parent)?;
        let mut at = 0;
        let children = panel.Children().ok()?;
        children.IndexOf(&box_.cast::<UIElement>().ok()?, &mut at).ok()?.then_some(())?;
        let border: FrameworkElement = Border::new().ok()?.cast().ok()?;
        _ = border.SetMargin(box_.Margin().ok()?);
        _ = border.SetHorizontalAlignment(box_.HorizontalAlignment().ok()?);
        _ = border.SetVerticalAlignment(box_.VerticalAlignment().ok()?);
        _ = border.SetWidth(box_.Width().ok()?);
        _ = border.SetHeight(box_.Height().ok()?);
        _ = Grid::SetRow(&border, Grid::GetRow(&box_).ok()?);
        _ = Grid::SetColumn(&border, Grid::GetColumn(&box_).ok()?);
        _ = Grid::SetRowSpan(&border, Grid::GetRowSpan(&box_).ok()?);
        _ = Grid::SetColumnSpan(&border, Grid::GetColumnSpan(&box_).ok()?);
        let border: UIElement = border.cast().ok()?;
        _ = border.SetIsHitTestVisible(false);
        children.InsertAt(at, &border).ok()?;
        let radius = self.radius(surface);
        // With a second window Windows makes room for it, and hides it again when the window is closed.
        let sync = move || _ = ui::post(move |s| s.follow(surface));
        let watch = Listener::new(&box_, UIElement::VisibilityProperty(), sync);
        let sized = box_.SizeChanged(move |_, _| sync()).ok();
        self.plates.insert(surface, Plate { panel, border, _sized: sized, _watch: watch, radius });
        // XAML has reported the new element by now.
        self.drain();
        self.follow(surface);
        Some(())
    }

    /// The same for a box of Windows' own, which stays as big as ever when there is a second window.
    fn use_plate(&mut self, surface: Handle) -> Option<()> {
        if self.followers.contains_key(&surface) || self.plates.contains_key(&surface) {
            return None;
        }
        let plate: FrameworkElement = self.element(self.plate(surface)?)?;
        let margin = plate.Margin().ok()?;
        let sized = self.element::<FrameworkElement>(surface)?.SizeChanged(move |_, _| _ = ui::post(move |s| s.follow(surface))).ok();
        self.followers.insert(surface, (sized, plate, margin));
        self.follow(surface);
        Some(())
    }

    /// Keeps a box of ours where the one it lies beneath is.
    fn follow(&mut self, surface: Handle) {
        if self.within {
            return;
        }
        let Some(plate) = self.plate(surface) else { return };
        let (Some(from), Some(to)) = (self.element::<FrameworkElement>(surface), self.element::<FrameworkElement>(plate)) else { return };
        let free = |h| self.applied(h, "Margin").is_none() && self.applied(h, "Width").is_none();
        if self.name_of(surface) == "BackgroundElement" && self.is_single(surface) {
            if free(surface) && free(plate) {
                _ = to.SetMargin(Thickness::default());
            }
        } else if free(surface) && free(plate) {
            _ = (|| {
                if !from.Width()?.is_nan() {
                    to.SetWidth(from.Width()?)?;
                    to.SetHorizontalAlignment(from.HorizontalAlignment()?)?;
                    return to.SetMargin(from.Margin()?);
                }
                // The margin is animated and reads as the one before, so it is worked out from where the two are drawn.
                let own = Rect { x: 0.0, y: 0.0, width: from.ActualWidth()? as f32, height: from.ActualHeight()? as f32 };
                let r = from.cast::<UIElement>()?.TransformToVisual(&to.cast::<UIElement>()?)?.TransformBounds(own)?;
                let (w, h, m) = (to.ActualWidth()?, to.ActualHeight()?, to.Margin()?);
                if own.width > 0.0 && w > 0.0 {
                    let (x, y, right, bottom) = (f64::from(r.x), f64::from(r.y), f64::from(r.x + r.width), f64::from(r.y + r.height));
                    to.SetMargin(Thickness { left: m.left + x, top: m.top + y, right: m.right + w - right, bottom: m.bottom + h - bottom })?;
                }
                windows_core::Result::Ok(())
            })();
        }
        if self.applied(surface, "Visibility").is_none() && self.applied(plate, "Visibility").is_none() {
            _ = from.cast::<UIElement>().and_then(|e| e.Visibility()).and_then(|v| to.cast::<UIElement>()?.SetVisibility(v));
        }
    }

    /// The corners Windows gives an element, as CSS.
    fn radius(&self, h: Handle) -> Option<String> {
        let c = if let Some(b) = self.element::<IBorder>(h) {
            b.CornerRadius()
        } else if let Some(b) = self.element::<IContentPresenter4>(h) {
            b.CornerRadius()
        } else {
            self.element::<IGrid2>(h)?.CornerRadius()
        }
        .ok()?;
        Some(format!("{}px {}px {}px {}px", c.top_left, c.top_right, c.bottom_right, c.bottom_left))
    }

    /// The corners of what is drawn for an element, before any style. None once a style has changed them.
    fn usual_radius(&self, h: Handle) -> Option<String> {
        let h = self.surface(h, 4).filter(|_| self.nodes.get(&h).is_some_and(|n| is_button(&n.ty))).unwrap_or(h);
        if let Some(p) = self.plates.get(&h) {
            return p.radius.clone();
        }
        self.applied(h, "CornerRadius").is_none().then(|| self.radius(h)).flatten()
    }

    /// Removes the boxes nothing is drawn on any more.
    fn drop_plates(&mut self) {
        let unused: Vec<_> = self.plates.keys().copied().filter(|s| !self.wants_plate(*s)).collect();
        for p in unused.iter().filter_map(|s| self.plates.remove(s)) {
            remove_from(&p.panel, &p.border);
        }
        let unused: Vec<_> = self.followers.keys().copied().filter(|s| !self.wants_plate(*s)).collect();
        for (_, plate, margin) in unused.iter().filter_map(|s| self.followers.remove(s)) {
            _ = plate.SetMargin(margin);
        }
    }

    /// Whether any state of its button has a box of its own.
    fn wants_plate(&self, surface: Handle) -> bool {
        // The second one is styled by itself.
        let button = self.ancestors(surface).find(|a| self.nodes.get(a).is_some_and(|n| is_button(&n.ty))).filter(|_| self.name_of(surface) != SECOND);
        [Some(surface), button].into_iter().flatten().any(|h| {
            self.sheet.cascade(&View(self, h, States::All)).iter().any(|d| map::is_box(&d.name))
        })
    }

    pub fn ancestors(&self, h: Handle) -> impl Iterator<Item = Handle> {
        std::iter::successors(self.nodes.get(&h).map(|n| n.parent), |p| self.nodes.get(p).map(|n| n.parent))
            .take_while(|p| self.nodes.contains_key(p))
    }

    /// The declarations that end up on an element, weakest first. Most are its own; boxes also
    /// draw for their button, and text inherits.
    fn declarations(&self, h: Handle) -> Vec<Decl> {
        let Some(node) = self.nodes.get(&h) else { return vec![] };
        let of = |h: Handle| self.sheet.cascade(&View(self, h, States::Current)).into_iter().cloned();
        let mut parts: Vec<Decl> = vec![];
        let mut hidden = None;
        let mut usual = vec![];
        let own = of(h);

        if short_type(&node.ty) == "TextBlock" {
            let around: Vec<_> = self.ancestors(h).collect();
            for a in around.into_iter().rev() {
                // As in CSS, what is inherited never wins over what is said of the text itself.
                parts.extend(of(a).filter(|d| map::is_inherited(&d.name)).map(|d| Decl { important: false, ..d }));
            }
            parts.extend(own);
            // Symbols are letters of a special font, and turn into empty boxes in any other.
            if self.element::<TextBlock>(h).and_then(|t| t.Text().ok()).is_some_and(|t| is_symbol(&t.to_string())) {
                parts.retain(|d| !matches!(&*d.name, "font-family" | "line-height"));
            }
        } else {
            let button = self.ancestors(h).find(|a| self.nodes.get(a).is_some_and(|n| is_button(&n.ty)));
            let surface = button.and_then(|b| self.surface(b, 4));
            let boxes = |h: Handle| of(h).filter(|d| map::is_box(&d.name) || d.name == "transition");
            let second = self.nodes.get(&node.parent).and_then(|p| {
                let at = p.children.iter().position(|c| *c == h)?;
                p.children.get(at + 1).copied().filter(|s| self.name_of(*s) == SECOND && self.plate(*s) == Some(h))
            });
            match (button, surface) {
                // Beneath the second background of an app with several windows, it takes all that is said of it.
                _ if second.is_some() => {
                    let s = second.unwrap_or_default();
                    if let Some(value) = self.plates.get(&s).and_then(|p| p.radius.clone()) {
                        usual.push(Decl { name: "border-radius".into(), value, ..Decl::default() });
                    }
                    parts.extend(of(s));
                    // Windows' own border is there without being asked for.
                    if let Some(d) = parts.iter().find(|d| d.name == "border-color") {
                        usual.push(Decl { name: "border-width".into(), value: "1px".into(), line: d.line, important: false });
                    }
                }
                _ if &*node.name == SECOND => {
                    let ours = self.plate(h).is_some();
                    let background = |states| self.sheet.cascade(&View(self, h, states)).into_iter().rfind(|d| d.name.starts_with("background"));
                    let now = background(States::Current);
                    if ours && now.is_some_and(|d| map::is_clear(&d.value) || Some(d) != background(States::None)) {
                        hidden = Some(Decl { name: "opacity".into(), value: "0".into(), line: now.map_or(0, |d| d.line), important: true });
                    }
                    let own: Vec<_> = own.collect();
                    // Two borders, one over the other, would both be seen.
                    if ours && let Some(d) = own.iter().find(|d| d.name.starts_with("border") && d.name != "border-radius") {
                        usual.push(Decl { name: "border-width".into(), value: "0px".into(), line: d.line, important: false });
                    }
                    parts.extend(own.into_iter().filter(|d| !ours || !(map::is_box(&d.name) || d.name == "transition") || d.name == "border-radius"));
                }
                // Only the shape of the parts of a loading bar: for an error Windows animates the color within the brush
                // they have, and with none there, or one of another kind, Explorer crashes. They take their colors from the whole.
                _ if self.loading(h).is_some() => {
                    let bar = self.loading(h).unwrap_or_default();
                    parts.extend(of(bar).filter(|d| d.name == "border-radius"));
                    // A stroke covers what is animated, and is never animated itself.
                    if &*node.name != "ProgressBarTrack"
                        && let Some(d) = of(bar).rfind(|d| d.name == "color").filter(|_| self.covers_loading(bar))
                    {
                        let height = self.element::<FrameworkElement>(bar).and_then(|e| e.ActualHeight().ok()).filter(|n| *n > 0.0).unwrap_or(3.0);
                        parts.push(Decl { name: "border-width".into(), value: format!("{}px", height * 0.55), ..d.clone() });
                        parts.push(Decl { name: "border-color".into(), ..d });
                    }
                }
                _ if &*node.name == LOADING => {
                    let plain = |d: &Decl| !map::is_box(&d.name) || d.name.starts_with("background") && (d.value == "none" || map::parse_color(&d.value).is_ok());
                    parts.extend(own.filter(plain));
                    if let Some(d) = parts.iter().find(|d| d.name == "height").cloned() {
                        // Windows keeps it from being thinner than its own.
                        usual.push(Decl { name: "min-height".into(), value: "0px".into(), ..d });
                    }
                }
                _ if is_button(&node.ty) && self.surface(h, 4).is_some() => {
                    parts.extend(own.filter(|d| !map::is_box(&d.name)));
                }
                (Some(b), Some(s)) if s == h => {
                    let plate = self.plate(h).is_some();
                    // Windows lights this box up. That must not cover a background made for the
                    // current state, nor show where none is wanted.
                    let background = |states| {
                        [b, s].map(|h| self.sheet.cascade(&View(self, h, states))).into_iter().flatten().rfind(|d| d.name.starts_with("background"))
                    };
                    let now = background(States::Current);
                    if plate && now.is_some_and(|d| matches!(&*d.value, "none" | "transparent") || Some(d) != background(States::None)) {
                        hidden = Some(Decl { name: "opacity".into(), value: "0".into(), line: now.map_or(0, |d| d.line), important: true });
                    }
                    parts.extend(boxes(b).chain(own).filter(|d| !plate || !(map::is_box(&d.name) || d.name == "transition") || d.name == "border-radius"));
                }
                (Some(b), Some(s)) if self.plate(s) == Some(h) => {
                    // It stands in for the box of Windows, so it starts with the same corners.
                    if let Some(value) = self.plates.get(&s).and_then(|p| p.radius.clone()) {
                        usual.push(Decl { name: "border-radius".into(), value, ..Decl::default() });
                    }
                    parts.extend(boxes(b).chain(boxes(s)).chain(own));
                }
                _ => {
                    if matches!(&*node.name, SEARCH_AREA | FOOTER_AREA) {
                        usual.extend(self.corners_of("AcrylicBorder", &*node.name == SEARCH_AREA));
                    }
                    if &*node.name == "AcrylicOverlay" {
                        let area = self.named(SEARCH_AREA).map(|a| self.sheet.cascade(&View(self, a, States::Current)));
                        usual.extend(self.no_strip(&area.unwrap_or_default()).into_iter().flatten());
                    }
                    if &*node.name == "HoverFlyoutBackground" {
                        usual.extend(self.bar_line());
                    }
                    if &*node.name == MENU_SHADOW
                        && let Some(menu) = self.named("AcrylicBorder")
                    {
                        // The shadow has the corners of its own box, and goes with the background it is of.
                        usual.extend(of(menu).filter(|d| map::casts_shadow(&d.name)));
                    }
                    parts.extend(own);
                    if &*node.name == "AcrylicBorder" {
                        parts.retain(|d| d.name != "shadow");
                    }
                    if &*node.name == FIELD && self.added.contains_key(OWN_FIELD) && self.windows_field() == Some(h) {
                        hidden = Some(Decl { name: "opacity".into(), value: "0".into(), important: true, ..Decl::default() });
                        parts.retain(|d| !map::is_box(&d.name) && d.name != "transition");
                    }
                    // The preview of the windows has a background like the one of the bar, but not its size.
                    if matches!(&*node.name, "BackgroundFill" | "BackgroundStroke") && self.ancestors(h).any(|a| self.name_of(a) == "HoverFlyoutBackground") {
                        parts.retain(|d| d.name.starts_with("background") || matches!(&*d.name, "backdrop-filter" | "grain" | "opacity" | "transition"));
                    }
                }
            }
            parts.retain(|d| !map::is_inherited(&d.name) || &*node.name == LOADING && d.name == "color");
        }

        if matches!(&*node.name, "" | "BackgroundElement" | SECOND) && short_type(&node.ty) == "Border" && self.is_single(h) {
            let beneath = self.children(node.parent).iter().copied().find(|c| self.name_of(*c) == SECOND).and_then(|s| self.plate(s));
            if &*node.name == SECOND || beneath == Some(h) {
                parts.retain(|d| d.name != "opacity");
                hidden = Some(Decl { name: "opacity".into(), value: "0".into(), important: true, ..Decl::default() });
            } else if &*node.name == "BackgroundElement" && self.plate(h).is_none()
                && let Some(by) = self.widened(h)
            {
                usual.push(Decl { name: "scale".into(), value: format!("{by} 1"), ..Decl::default() });
                usual.push(Decl { name: "transform-origin".into(), value: "0% 50%".into(), ..Decl::default() });
            }
        }

        let mut out: Vec<Decl> = hidden.into_iter().chain(usual).collect();
        for d in parts {
            css::add(&mut out, d);
        }
        out.sort_by_key(|d| d.important);
        out
    }

    /// Whether the app of a button, or of a part of it, shows a loading bar.
    fn is_loading(&self, h: Handle) -> bool {
        self.loading_bar(h).is_some()
    }

    fn loading_bar(&self, h: Handle) -> Option<Handle> {
        let button = std::iter::once(h).chain(self.ancestors(h)).find(|a| self.nodes.get(a).is_some_and(|n| is_button(&n.ty)));
        self.children(button?).iter().flat_map(|c| self.children(*c)).copied().find(|c| self.name_of(*c) == LOADING)
    }

    /// The loading bar an element is a part of.
    fn loading(&self, h: Handle) -> Option<Handle> {
        let part = matches!(self.name_of(h), "ProgressBarTrack" | "DeterminateProgressBarIndicator" | "IndeterminateProgressBarIndicator" | "IndeterminateProgressBarIndicator2");
        self.ancestors(h).take(5).find(|a| part && self.name_of(*a) == LOADING)
    }

    /// Whether the color of a loading bar is one made for the state its app is in. Then it has to cover the one Windows
    /// shows for an error or a pause; the usual color leaves them.
    fn covers_loading(&self, h: Handle) -> bool {
        let color = |states| self.sheet.cascade(&View(self, h, states)).into_iter().rfind(|d| d.name == "color");
        color(States::Current) != color(States::None)
    }

    fn style(&mut self, h: Handle) {
        let Some(node) = self.nodes.get(&h) else { return };
        // The boxes of a button go in at once, or it would flash.
        let may_add = !self.within || &*node.name != SECOND;
        if may_add && matches!(&*node.name, "BackgroundElement" | "BackgroundBorder" | SECOND) && !self.followers.contains_key(&h) && !self.plates.contains_key(&h) && self.wants_plate(h) {
            _ = if self.plate(h).is_none() { self.add_plate(h) } else { self.use_plate(h) };
        }
        let mut decls = if self.search { self.search_declarations(h) } else { self.declarations(h) };
        if self.start_menu {
            self.arrange(h, &mut decls);
            if matches!(self.name_of(h), SEARCH_AREA | FOOTER_AREA) {
                self.fit_rows();
            }
        }
        if self.name_of(h) == MARK {
            self.fit_marks(h, &mut decls);
        }
        if self.name_of(h) == ICON && self.type_of(h) == "AnimatedVisualPlayer" {
            self.fit_still(h, &mut decls);
        }
        if self.name_of(h) == "Icon" && self.extras.grows_icons() && self.ancestors(h).any(|a| self.is_a(a, "TaskListButton")) {
            // An icon that already grows under the pointer and moves up as well would leave the bar.
            let moves = |d: &Decl| matches!(&*d.name, "translate" | "scale");
            decls.retain(|d| !moves(d));
            decls.extend(self.sheet.cascade(&View(self, h, States::None)).into_iter().filter(|d| moves(d)).cloned());
        }
        let grown = if self.search { None } else { self.grown(h, &mut decls) };
        self.resolve_lengths(h, &mut decls);
        if decls.iter().any(|d| d.name == "line-height") {
            let own = decls.iter().find(|d| d.name == "font-size").and_then(|d| d.value.trim_end_matches("px").parse().ok());
            let font = own.or_else(|| Some(self.element::<TextBlock>(h)?.FontSize().ok()? as f32)).unwrap_or(14.0);
            for d in decls.iter_mut().filter(|d| d.name == "line-height") {
                d.value = units::line_height(&d.value, font);
            }
        }
        let Some(node) = self.nodes.get(&h) else { return };
        if decls.is_empty() && node.applied.is_empty() && grown.is_none() {
            return;
        }
        let (mut props, errors) = map::map(&decls.iter().collect::<Vec<_>>(), &node.ty);
        if &*node.name == MARK {
            map::hold_indicator(&mut props, (6.0, 3.0));
        }
        if let Some((by, line)) = grown {
            if !props.iter().any(|p| p.name == map::TRANSFORM) {
                props.push(Prop { name: map::TRANSFORM.into(), value: Value::Transform(map::Transform::default()), line });
            }
            for p in &mut props {
                if let Value::Transform(t) = &mut p.value {
                    t.scale = (t.scale.0 * by, t.scale.1 * by);
                }
            }
        }
        let stale: Vec<_> = node.applied.keys().filter(|k| !props.iter().any(|p| p.name == **k)).cloned().collect();
        self.problems.extend(errors.into_iter().map(|e| (e.line, e.message)));
        for name in stale {
            self.restore(h, &name);
        }
        let mut sources = None;
        for p in props {
            if self.nodes.get(&h).is_some_and(|n| n.applied.get(&p.name).is_some_and(|a| a.value == p.value)) {
                continue;
            }
            if let Err(message) = self.apply(h, &p, &mut sources) {
                self.problems.insert((p.line, message));
            }
        }
        let held: &[&'static str] = match self.name_of(h) {
            MARK => &["Width"],
            "MainMenu" => &["Width"],
            "FrameRoot" => &["MaxHeight"],
            "MaxHeightEnforcer" | PINNED => &["Height"],
            n if n.starts_with("RecommendedItemRoot") => &["MinWidth"],
            _ => &[],
        };
        if self.search && self.name_of(h) == "SearchBoxControl" {
            self.keep_still(h);
        }
        for name in held {
            if self.applied(h, name).is_some() {
                self.hold(h, name);
            }
        }
    }

    // ---- One mark for each window ------------------------------------------------------

    /// With `count: windows`, draws under an app as many marks as it has windows. They have the name of Windows' own, so
    /// that every rule for it is for them too, and that one is hidden.
    fn fit_marks(&mut self, h: Handle, decls: &mut Vec<Decl>) -> Option<()> {
        let take = |decls: &mut Vec<Decl>, name: &str| decls.iter().position(|d| d.name == name).map(|i| decls.remove(i));
        let (count, gap) = (take(decls, "count"), take(decls, "gap"));
        let parent = self.nodes.get(&h)?.parent;
        // While XAML is at work only the look changes; the pass that follows adds what is missing.
        if self.name_of(parent) == MARKS || self.within {
            return None;
        }
        let most = count.as_ref().and_then(|d| map::count(&d.value)).unwrap_or(1);
        let button = self.ancestors(h).find(|a| self.nodes.get(a).is_some_and(|n| is_button(&n.ty)))?;
        let shown = self.element::<UIElement>(h)?.Visibility() == Ok(Visibility::Visible) || self.applied(h, "Visibility").is_some();
        let count_now = if most > 1 && shown { map::windows_in(&self.title(button).unwrap_or_default()).min(most) } else { 1 };
        let gap = gap.and_then(|mut d| {
            d.value = units::to_pixels("gap", &d.value, &Sizes::default());
            Some(f64::from(map::edges(&d.value)?[1].max(0.0)))
        }).unwrap_or(3.0);
        if most > 1 && !self.counted.contains_key(&h) {
            let e: DependencyObject = self.element(button)?;
            let listener = Listener::new(&e, AutomationProperties::NameProperty(), move || _ = ui::post(move |s| s.style(h)))?;
            self.counted.insert(h, listener);
        } else if most <= 1 {
            self.counted.remove(&h);
        }
        if (count_now < 2 || self.marks.get(&h).is_some_and(|m| m.count != count_now || m.gap != gap))
            && let Some(m) = self.marks.remove(&h)
        {
            remove_from(&m.panel, &m.holder);
            self.drain();
            ui::post(move |s| s.fit_backgrounds(parent));
        }
        if count_now < 2 {
            return None;
        }
        if !self.marks.contains_key(&h) {
            self.add_marks(h, parent, count_now, gap)?;
        }
        self.follow_mark(h);
        decls.retain(|d| d.name != "opacity");
        decls.push(Decl { name: "opacity".into(), value: "0".into(), line: count?.line, important: true });
        Some(())
    }

    fn add_marks(&mut self, h: Handle, parent: Handle, count: usize, gap: f64) -> Option<()> {
        // They start from what Windows gives to its own mark, and not from what a style made of it.
        for name in self.nodes.get(&h)?.applied.keys().cloned().collect::<Vec<_>>() {
            self.restore(h, &name);
        }
        let from: FrameworkElement = self.element(h)?;
        let panel: Panel = self.element(parent)?;
        let row = StackPanel::new().ok()?;
        row.SetOrientation(Orientation::Horizontal).ok()?;
        row.cast::<IStackPanel4>().ok()?.SetSpacing(gap).ok()?;
        let inside = row.cast::<Panel>().ok()?.Children().ok()?;
        for _ in 0..count {
            let mark = Rectangle::new().ok()?;
            let own: Option<Rectangle> = from.cast().ok();
            if let Some(own) = &own {
                _ = own.RadiusX().and_then(|r| mark.SetRadiusX(r));
                _ = own.RadiusY().and_then(|r| mark.SetRadiusY(r));
            }
            let mark: FrameworkElement = mark.cast().ok()?;
            self.named += 1;
            _ = mark.SetName(&format!("{OWN_MARK}{}", self.named));
            _ = from.Height().and_then(|n| mark.SetHeight(n));
            inside.Append(&mark.cast::<UIElement>().ok()?).ok()?;
        }
        let holder: FrameworkElement = row.cast().ok()?;
        holder.SetName(&format!("{OWN_ROW}{}", self.named)).ok()?;
        _ = from.Margin().and_then(|m| holder.SetMargin(m));
        // Windows' mark is stretched, which leaves it in the middle because it has a width; a row would start from the left.
        let middle = |a| if a == HorizontalAlignment::Stretch { HorizontalAlignment::Center } else { a };
        _ = from.HorizontalAlignment().and_then(|a| holder.SetHorizontalAlignment(middle(a)));
        _ = from.VerticalAlignment().and_then(|a| holder.SetVerticalAlignment(a));
        _ = Grid::GetRow(&from).and_then(|n| Grid::SetRow(&holder, n));
        _ = Grid::GetColumn(&from).and_then(|n| Grid::SetColumn(&holder, n));
        _ = Grid::GetRowSpan(&from).and_then(|n| Grid::SetRowSpan(&holder, n));
        _ = Grid::GetColumnSpan(&from).and_then(|n| Grid::SetColumnSpan(&holder, n));
        let holder: UIElement = holder.cast().ok()?;
        holder.SetIsHitTestVisible(false).ok()?;
        let sync = move || _ = ui::post(move |s| _ = s.follow_mark(h));
        let restyle = move || _ = ui::post(move |s| s.style(h));
        let watch = [Listener::new(&from, FrameworkElement::WidthProperty(), sync), Listener::new(&from, Shape::FillProperty(), sync), Listener::new(&from, UIElement::VisibilityProperty(), restyle)];
        let children = panel.Children().ok()?;
        let mut at = 0;
        children.IndexOf(&from.cast::<UIElement>().ok()?, &mut at).ok()?.then_some(())?;
        children.InsertAt(at + 1, &holder).ok()?;
        let refit = move || _ = ui::post(move |s| s.fit_backgrounds(parent));
        let box_ = self.nodes.get(&parent)?.children.iter().copied().find(|c| self.name_of(*c) == "BackgroundElement");
        let sized = box_.and_then(|b| self.element::<FrameworkElement>(b)?.SizeChanged(move |_, _| refit()).ok());
        self.marks.insert(h, Marks { panel, holder, count, gap, _watch: watch.into_iter().flatten().collect(), _sized: sized });
        // XAML has reported the new elements by now.
        self.drain();
        refit();
        Some(())
    }

    /// Whether the app of this part of a button shows one mark for each of its windows. They tell already how many there
    /// are, so the button keeps a single background, as wide as with one window.
    fn is_single(&self, h: Handle) -> bool {
        let Some(parent) = self.nodes.get(&h).map(|n| n.parent) else { return false };
        self.children(parent).iter().any(|c| self.marks.contains_key(c))
    }

    fn fit_backgrounds(&mut self, parent: Handle) {
        for c in self.children(parent).to_vec() {
            if self.is_a(c, "Border") {
                self.style(c);
            }
            if self.name_of(c) == "BackgroundElement" {
                self.follow(c);
            }
        }
    }

    /// How much wider than now the background of a button is with one window. Windows animates its margin, which nobody
    /// else can set meanwhile, so where there is no box of ours it's stretched.
    fn widened(&self, h: Handle) -> Option<f64> {
        let (e, panel) = (self.element::<FrameworkElement>(h)?, self.element::<FrameworkElement>(self.nodes.get(&h)?.parent)?);
        let at = e.cast::<UIElement>().ok()?.TransformToVisual(&panel.cast::<UIElement>().ok()?).ok()?.TransformPoint(Point { x: 0.0, y: 0.0 }).ok()?;
        let (width, whole) = (e.ActualWidth().ok()?, panel.ActualWidth().ok()? - 2.0 * f64::from(at.x));
        (width > 0.0 && whole > width + 0.5 && whole < width * 1.5).then(|| whole / width)
    }

    /// Where the style says nothing, the marks look like the one of Windows, which changes as the app comes to the front.
    fn follow_mark(&mut self, h: Handle) -> Option<()> {
        let m = self.marks.get(&h)?;
        let from: FrameworkElement = self.element(h)?;
        let fill = from.cast::<Shape>().ok()?.Fill().ok();
        let count = m.count as f64;
        // All of them stay within their button.
        let width = from.Width().ok()?.min((34.0 - m.gap * (count - 1.0)) / count).max(3.0);
        let holder = self.nodes.get(&self.nodes.get(&h)?.parent)?.children.iter().copied().find(|c| self.name_of(*c) == MARKS && self.children(*c).len() == m.count)?;
        for mark in self.children(holder) {
            let Some(e) = self.element::<FrameworkElement>(*mark) else { continue };
            if self.applied(*mark, "Width").is_none() {
                _ = e.SetWidth(width);
            }
            if self.applied(*mark, "Fill").is_none() {
                _ = e.cast::<Shape>().and_then(|e| e.SetFill(fill.as_ref()));
            }
        }
        Some(())
    }

    /// With `icon`, puts a picture where Windows has an animation, and hides that. The picture has the same name, so that
    /// every rule for the icon is for it too.
    fn fit_still(&mut self, h: Handle, decls: &mut Vec<Decl>) -> Option<()> {
        let icon = decls.iter().position(|d| d.name == "icon").map(|i| decls.remove(i)).filter(|d| d.value != "none");
        // While XAML is at work nothing can be added; the pass that follows does it.
        if self.within {
            return None;
        }
        let Some(icon) = icon else {
            let (panel, picture) = self.stills.remove(&h)?;
            remove_from(&panel, &picture);
            self.drain();
            return None;
        };
        if !self.stills.contains_key(&h) {
            self.add_still(h)?;
        }
        decls.retain(|d| d.name != "opacity");
        decls.push(Decl { name: "opacity".into(), value: "0".into(), line: icon.line, important: true });
        Some(())
    }

    fn add_still(&mut self, h: Handle) -> Option<()> {
        // It is as big as Windows has the animation, and not as a style made it.
        for name in self.nodes.get(&h)?.applied.keys().cloned().collect::<Vec<_>>() {
            self.restore(h, &name);
        }
        let from: FrameworkElement = self.element(h)?;
        let panel: Panel = self.element(self.nodes.get(&h)?.parent)?;
        let picture: FrameworkElement = Image::new().ok()?.cast().ok()?;
        self.named += 1;
        picture.SetName(&format!("{OWN_ICON}{}", self.named)).ok()?;
        _ = from.Width().and_then(|n| picture.SetWidth(n));
        _ = from.Height().and_then(|n| picture.SetHeight(n));
        _ = from.Margin().and_then(|m| picture.SetMargin(m));
        _ = from.HorizontalAlignment().and_then(|a| picture.SetHorizontalAlignment(a));
        _ = from.VerticalAlignment().and_then(|a| picture.SetVerticalAlignment(a));
        _ = Grid::GetRow(&from).and_then(|n| Grid::SetRow(&picture, n));
        _ = Grid::GetColumn(&from).and_then(|n| Grid::SetColumn(&picture, n));
        let picture: UIElement = picture.cast().ok()?;
        picture.SetIsHitTestVisible(false).ok()?;
        let children = panel.Children().ok()?;
        let mut at = 0;
        children.IndexOf(&from.cast::<UIElement>().ok()?, &mut at).ok()?.then_some(())?;
        children.InsertAt(at + 1, &picture).ok()?;
        self.stills.insert(h, (panel, picture));
        self.drain();
        Some(())
    }

    /// A picture with another size in some state, such as an icon under the pointer. A new size would take its place at
    /// once, and Windows would slide it there while the rest of the transition is still on its way. So the picture
    /// keeps the size it has in no state, and is drawn larger around its middle: by how much, and because of which line.
    fn grown(&mut self, h: Handle, decls: &mut Vec<Decl>) -> Option<(f32, usize)> {
        if short_type(&self.nodes.get(&h)?.ty) != "Image" {
            return None;
        }
        let is_side = |d: &Decl| matches!(&*d.name, "width" | "height");
        let mut now: Vec<Decl> = decls.iter().filter(|d| is_side(d)).cloned().collect();
        let mut usual: Vec<Decl> = self.sheet.cascade(&View(self, h, States::None)).into_iter().filter(|d| is_side(d)).cloned().collect();
        let value = |all: &[Decl], name: &str| all.iter().find(|d| d.name == name).map(|d| d.value.clone());
        if ["width", "height"].iter().all(|n| value(&now, n) == value(&usual, n)) {
            return None;
        }
        decls.retain(|d| !is_side(d));
        decls.extend(usual.iter().cloned());
        let line = now.first().map_or(0, |d| d.line);
        self.resolve_lengths(h, &mut now);
        self.resolve_lengths(h, &mut usual);
        let px = |all: &[Decl], name: &str| value(all, name)?.trim_end_matches("px").parse::<f32>().ok();
        let mut by = None::<f32>;
        for (name, prop) in [("width", "Width"), ("height", "Height")] {
            // Left from a style that has just been changed, it isn't the size Windows gives.
            if value(&usual, name).is_none() {
                self.restore(h, prop);
            }
            let e: FrameworkElement = self.element(h)?;
            let (set, drawn) = if name == "width" { (e.Width(), e.ActualWidth()) } else { (e.Height(), e.ActualHeight()) };
            let windows = [set, drawn].into_iter().filter_map(|n| n.ok()).find(|n| n.is_finite() && *n > 0.0).map(|n| n as f32);
            let from = px(&usual, name).or(windows).filter(|n| *n > 0.0);
            if let (Some(to), Some(from)) = (px(&now, name), from) {
                // The whole picture has to fit in the new size.
                by = Some(by.map_or(to / from, |b| b.min(to / from)));
            }
        }
        by.map(|by| (by.max(0.0), line))
    }

    /// Windows sets some sizes anew, such as the width of a running dot whenever its app comes to the front or leaves.
    fn hold(&mut self, h: Handle, name: &'static str) {
        if self.held.contains_key(&(h, name)) {
            return;
        }
        let Some(e) = self.element::<FrameworkElement>(h) else { return };
        let property = match name {
            "Width" => FrameworkElement::WidthProperty(),
            "Height" => FrameworkElement::HeightProperty(),
            "MinWidth" => FrameworkElement::MinWidthProperty(),
            _ => FrameworkElement::MaxHeightProperty(),
        };
        if let Some(listener) = Listener::new(&e, property, move || _ = ui::post(move |s| s.retake(h, name))) {
            self.held.insert((h, name), Held { e, tries: (std::time::Instant::now(), 0), _watch: listener });
            // Windows can have answered already.
            ui::post(move |s| s.retake(h, name));
        }
    }

    fn retake(&mut self, h: Handle, name: &'static str) {
        let Some(kind) = self.kind(h, name) else { return };
        let Some(Held { e, tries, .. }) = self.held.get_mut(&(h, name)) else { return };
        let Some(a) = self.nodes.get_mut(&h).and_then(|n| n.applied.get_mut(name)) else { return };
        let Value::Text { text, .. } = &a.value else { return };
        let now = match name {
            "Width" => e.Width(),
            "Height" => e.Height(),
            "MinWidth" => e.MinWidth(),
            _ => e.MaxHeight(),
        };
        if let (Ok(now), Ok(ours)) = (now, text.parse::<f64>())
            && (now - ours).abs() > 0.01
        {
            // What Windows wants now is what must come back when the style goes.
            a.original = Original::Text(kind.ty.clone(), now.to_string());
            if tries.0.elapsed().as_secs() > 0 {
                *tries = (std::time::Instant::now(), 0);
            }
            tries.1 += 1;
            if tries.1 > 20 {
                return;
            }
            _ = match name {
                "Width" => e.SetWidth(ours),
                "Height" => e.SetHeight(ours),
                "MinWidth" => e.SetMinWidth(ours),
                _ => e.SetMaxHeight(ours),
            };
        }
    }

    fn apply(&mut self, h: Handle, p: &Prop, sources: &mut Option<Sources>) -> Result<(), String> {
        let node = self.nodes.get(&h).ok_or_else(|| say!("The element is gone", "L'elemento non c'è più"))?;
        let ty = short_type(&node.ty).to_string();
        let first = !node.applied.contains_key(&p.name);
        let original = if let Value::Fade(motion) = p.value {
            // The one for the opacity is only remembered.
            if p.name == map::FADE_BACKGROUND {
                self.fade_background(h, motion.ms).map_err(|e| say!("{ty} doesn't take this transition: {}", "{ty} non accetta questa transizione: {}"; e.message()))?
            } else {
                Original::Unset
            }
        } else if let Value::Depth(z) = p.value {
            self.depth(h, z).map_err(|_| say!("{ty} has no shadow in Windows", "{ty} non ha un'ombra in Windows"))?
        } else if p.name.starts_with('@') {
            self.transform(h, &p.value).map_err(|e| say!("{ty} can't be transformed: {}", "{ty} non può essere trasformato: {}"; e.message()))?
        } else {
            let kind = self.kind(h, &p.name).ok_or_else(|| say!("{ty} has no property {}", "{ty} non ha la proprietà {}"; p.name))?;
            let original = if first { self.original(h, &kind, sources) } else { Original::Unset };
            let bad = |_: windows_core::Error| say!("{ty}.{} doesn't take this value", "{ty}.{} non accetta questo valore"; p.name);
            let value = match &p.value {
                Value::Svg(source) => self.drawing(source).map_err(|e| say!("I can't draw this icon: {e}", "Non riesco a disegnare questa icona: {e}"))?,
                Value::Paint(paint) => self.brush(h, paint).map_err(|e| say!("This background doesn't work: {}", "Questo sfondo non funziona: {}"; e.message()))?,
                Value::Text { ty, text: source } => {
                    let class = ty.unwrap_or(&kind.ty);
                    unsafe { self.base.CreateInstance(&BSTR::from(class), &BSTR::from(source.as_str())) }.map_err(bad)?
                }
                _ => return Err(bad(E_FAIL.into())),
            };
            let set = |s: &mut Self| unsafe { s.base.SetProperty(h, value, kind.index) };
            let result = if p.name == "Opacity" { self.fade_opacity(h, set) } else { set(self) };
            result.ok().map_err(bad)?;
            original
        };
        if let Some(n) = self.nodes.get_mut(&h) {
            match n.applied.get_mut(&p.name) {
                Some(a) => a.value = p.value.clone(),
                None => _ = n.applied.insert(p.name.clone(), Applied { value: p.value.clone(), original }),
            }
        }
        Ok(())
    }

    /// XAML makes a picture of an SVG only when told to, never from a plain path.
    fn drawing(&self, source: &str) -> Result<Handle, String> {
        let make = |svg: &str| {
            let image = SvgImageSource::new()?;
            // Without a size of its own Windows refuses to draw it, and says only “Other”.
            image.SetRasterizePixelWidth(64.0)?;
            image.SetRasterizePixelHeight(64.0)?;
            image.SetSourceAsync(&paint::stream(svg.as_bytes())?)?.when(|status| {
                if status != Ok(SvgImageSourceLoadStatus::Success) {
                    server::emit(json!({ "t": "error", "message": "Windows non riesce a disegnare questo SVG: prova con un PNG" }));
                }
            })?;
            unsafe { self.diag.RegisterInstance(&image.cast::<IInspectable>()?) }
        };
        if source.starts_with('<') {
            return make(source).map_err(|e| e.message());
        }
        let file = std::fs::read(source).map_err(|e| e.to_string())?;
        make(&symbols::fit(&String::from_utf8_lossy(&file))).map_err(|e| e.message())
    }

    fn brush(&mut self, h: Handle, paint: &map::Paint) -> windows_core::Result<Handle> {
        if let Some((_, handle, _)) = self.brushes.iter().find(|(p, ..)| p == paint) {
            return Ok(*handle);
        }
        // Asking an element for its visual blocks its scale and rotation from then on, so ask
        // the outermost one, which nobody styles.
        let mut top = h;
        while let Some(p) = self.nodes.get(&top).map(|n| n.parent)
            && self.element::<UIElement>(p).is_some()
        {
            top = p;
        }
        let element: UIElement = self.element(top).ok_or(E_FAIL)?;
        let compositor = ElementCompositionPreview::GetElementVisual(&element)?.cast::<CompositionObject>()?.Compositor()?;
        let brush: IInspectable = paint::brush(compositor, paint.clone())?.cast()?;
        let handle = unsafe { self.diag.RegisterInstance(&brush) }?;
        self.brushes.push((paint.clone(), handle, brush));
        Ok(handle)
    }

    fn restore(&mut self, h: Handle, name: &str) {
        let Some(a) = self.nodes.get_mut(&h).and_then(|n| n.applied.remove(name)) else { return };
        if name.starts_with('@') {
            if let Original::Fade(old) = a.original {
                _ = self.set_background_transition(h, old.as_ref());
            } else if let Original::Depth(shadow, at) = &a.original {
                _ = self.set_depth(h, Some(shadow), *at);
            } else if let (Original::Transform(old, origin), Some(e)) = (a.original, self.element::<UIElement>(h)) {
                _ = e.SetRenderTransform(old.as_ref());
                _ = e.SetRenderTransformOrigin(origin);
            }
            return;
        }
        self.held.retain(|(held, what), _| (*held, *what) != (h, name));
        let Some(index) = self.kind(h, name).map(|k| k.index) else { return };
        // The icons of a folder are bound to its padding, and Windows can't say so: it reads as nothing, and nothing
        // would come back.
        let bound = name == "Margin" && self.name_of(h) == "ScrollViewer" && self.ancestors(h).nth(1).is_some_and(|a| self.is_a(a, "CategoryControl"));
        let set_back = |s: &mut Self| unsafe {
            match a.original {
                _ if bound => match s.base.CreateInstance(&BSTR::from("Windows.UI.Xaml.Thickness"), &BSTR::from(format!("{FOLDER_PADDING}"))) {
                    Ok(value) => s.base.SetProperty(h, value, index),
                    Err(e) => e.code(),
                },
                Original::Object(old) => match s.diag.RegisterInstance(&old) {
                    Ok(old) => s.base.SetProperty(h, old, index),
                    Err(e) => e.code(),
                },
                Original::Text(ty, value) => match s.base.CreateInstance(&BSTR::from(&*ty), &BSTR::from(value)) {
                    Ok(value) => s.base.SetProperty(h, value, index),
                    Err(e) => e.code(),
                },
                Original::Null => s.base.SetProperty(h, 0, index),
                _ => s.base.ClearProperty(h, index),
            }
        };
        let hr = if name == "Opacity" { self.fade_opacity(h, set_back) } else { set_back(self) };
        if name == "Visibility" {
            ui::wake_later();
        }
        // A box of ours that has just been taken away has nothing to put back.
        let gone = hr.0 as u32 == 0x8007_0490; // ERROR_NOT_FOUND
        if hr.is_err() && !gone {
            let ty = self.nodes.get(&h).map_or("", |n| short_type(&n.ty)).to_string();
            server::emit(json!({ "t": "error", "message": say!("I can't restore {ty}.{name}: {hr:?}", "Non riesco a ripristinare {ty}.{name}: {hr:?}") }));
        }
    }

    /// The dots under running apps grow from nothing when they appear. After being hidden they
    /// can stay stuck at the start of that animation, until a layout pass changes their size.
    /// Returns true when a second call has to put the size back.
    pub fn wake_indicators(&mut self) -> bool {
        for (h, width) in std::mem::take(&mut self.waking) {
            if let Some(e) = self.element::<FrameworkElement>(h) {
                _ = e.SetWidth(width);
            }
        }
        for (h, _) in self.nodes.iter().filter(|(_, n)| &*n.name == MARK) {
            if let Some(e) = self.element::<FrameworkElement>(*h)
                && let Ok(width) = e.Width()
                && width > 0.0
                && e.ActualWidth().is_ok_and(|w| w > 0.0)
                && self.bounds(*h).is_some_and(|r| r.width < 0.5)
            {
                _ = e.SetWidth(width + 1.0);
                self.waking.push((*h, width));
            }
        }
        !self.waking.is_empty()
    }

    fn transform(&self, h: Handle, value: &Value) -> windows_core::Result<Original> {
        let Value::Transform(t) = value else { return Err(E_FAIL.into()) };
        let e: UIElement = self.element(h).ok_or(E_FAIL)?;
        let original = Original::Transform(e.RenderTransform().ok(), e.RenderTransformOrigin()?);
        // On an element that has ours already, this is a change to show.
        let before = self.nodes.get(&h).filter(|n| t.motion.ms > 0.0 && n.applied.contains_key(map::TRANSFORM));
        let before = before.and_then(|_| e.RenderTransform().ok()?.cast::<CompositeTransform>().ok());
        let before = before.map(|b| Ok::<_, windows_core::Error>([b.ScaleX()?, b.ScaleY()?, b.TranslateX()?, b.TranslateY()?, b.Rotation()?])).transpose()?;
        let new = CompositeTransform::new()?;
        new.SetScaleX(t.scale.0.into())?;
        new.SetScaleY(t.scale.1.into())?;
        new.SetTranslateX(t.translate.0.into())?;
        new.SetTranslateY(t.translate.1.into())?;
        new.SetRotation(t.rotate.into())?;
        e.SetRenderTransformOrigin(Point { x: t.origin.0, y: t.origin.1 })?;
        e.SetRenderTransform(&new)?;
        if let Some(before) = before {
            let after = [t.scale.0, t.scale.1, t.translate.0, t.translate.1, t.rotate].map(f64::from);
            let names = ["ScaleX", "ScaleY", "TranslateX", "TranslateY", "Rotation"];
            let changes: [_; 5] = std::array::from_fn(|i| (names[i], before[i], after[i]));
            play(&new.cast()?, &changes, t.motion)?;
        }
        Ok(original)
    }

    /// The higher an element lies, the larger the shadow Windows gives it.
    fn depth(&self, h: Handle, z: f32) -> windows_core::Result<Original> {
        let (shadow, at) = match self.nodes.get(&h).and_then(|n| n.applied.get(map::SHADOW)) {
            Some(Applied { original: Original::Depth(shadow, at), .. }) => (shadow.clone(), *at),
            _ => self.shadow_of(h).ok_or(E_FAIL)?,
        };
        self.set_depth(h, (z > 0.0).then_some(&shadow), windows_numerics::Vector3 { z, ..at })?;
        Ok(Original::Depth(shadow, at))
    }

    fn set_depth(&self, h: Handle, shadow: Option<&Shadow>, at: windows_numerics::Vector3) -> windows_core::Result<()> {
        self.element::<IUIElement10>(h).ok_or(E_FAIL)?.SetShadow(shadow)?;
        self.element::<IUIElement9>(h).ok_or(E_FAIL)?.SetTranslation(at)
    }

    /// The shadow Windows gives an element, if any, and where it lies.
    pub fn shadow_of(&self, h: Handle) -> Option<(Shadow, windows_numerics::Vector3)> {
        Some((self.element::<IUIElement10>(h)?.Shadow().ok()?, self.element::<IUIElement9>(h)?.Translation().ok()?))
    }

    /// Lets XAML itself change a background little by little, at its own even pace. Elements
    /// without this kind of transition change at once.
    fn fade_background(&self, h: Handle, ms: f32) -> windows_core::Result<Original> {
        let new = BrushTransition::new()?;
        new.SetDuration(span(ms))?;
        let border = self.element::<IBorder2>(h).map(|e| e.BackgroundTransition());
        let old = border.or_else(|| self.element::<IPanel2>(h).map(|e| e.BackgroundTransition()));
        self.set_background_transition(h, Some(&new))?;
        Ok(Original::Fade(old.and_then(|t| t.ok())))
    }

    fn set_background_transition(&self, h: Handle, t: Option<&BrushTransition>) -> windows_core::Result<()> {
        match self.element::<IBorder2>(h) {
            Some(e) => e.SetBackgroundTransition(t),
            None => self.element::<IPanel2>(h).map_or(Ok(()), |e| e.SetBackgroundTransition(t)),
        }
    }

    /// Changes something, then shows the opacity going from where it was to where it is. XAML has
    /// a transition for this too, but the taskbar gives it a pace of its own.
    fn fade_opacity<T>(&mut self, h: Handle, change: impl FnOnce(&mut Self) -> T) -> T {
        let motion = match self.nodes.get(&h).and_then(|n| n.applied.get(map::FADE_OPACITY)) {
            Some(Applied { value: Value::Fade(m), .. }) => Some(*m),
            _ => None,
        };
        let before = motion.and_then(|m| {
            let e: UIElement = self.element(h)?;
            let from = e.Opacity().ok()?;
            Some((e, from, m))
        });
        let done = change(self);
        if let Some((e, from, m)) = before {
            _ = e.Opacity().and_then(|to| play(&e.cast()?, &[("Opacity", from, to)], m));
        }
        done
    }

    /// Looks a property up once per element type; reading the whole list is slow.
    fn kind(&mut self, h: Handle, name: &str) -> Option<Rc<Kind>> {
        let ty = self.nodes.get(&h)?.ty.clone();
        if !self.kinds.contains_key(&ty) {
            let mut all = HashMap::new();
            self.chain(h, |p, _| {
                if p.MetadataBits & IS_READ_ONLY == 0 {
                    all.insert(text(&p.PropertyName), Rc::new(Kind { index: p.Index, ty: text(&p.Type) }));
                }
            });
            if all.is_empty() {
                return None;
            }
            self.kinds.insert(ty.clone(), all);
        }
        self.kinds[&ty].get(name).cloned()
    }

    fn original(&self, h: Handle, kind: &Kind, sources: &mut Option<Sources>) -> Original {
        let sources = sources.get_or_insert_with(|| {
            let mut all = Sources::new();
            self.chain(h, |p, source| {
                // Hovered and active buttons are animated. What must come back later is the value
                // underneath: keeping the animated one would leave the button lit for good.
                if source < SOURCE_ANIMATION && all.get(&p.Index).is_none_or(|b| b.source < source) {
                    let base = Base { source, bits: p.MetadataBits, text: text(&p.Value), animated: p.Overridden.as_bool() };
                    all.insert(p.Index, base);
                }
            });
            all
        });
        let Some(base) = sources.get(&kind.index) else { return Original::Unset };
        // Clearing a property brings defaults and styles back by itself. Anything else, values
        // set by a template included, would be lost, so the value is kept.
        if matches!(base.source, SOURCE_DEFAULT | SOURCE_BUILT_IN_STYLE | SOURCE_STYLE) {
            return Original::Unset;
        }
        if base.bits & IS_NULL != 0 {
            return Original::Null;
        }
        if !base.animated {
            let mut value = 0;
            let read = unsafe { self.props.GetProperty(h, kind.index, &mut value) };
            if read.is_err() || value == 0 {
                return Original::Null;
            }
            return unsafe { self.diag.GetIInspectableFromHandle(value) }.map_or(Original::Null, Original::Object);
        }
        if base.bits & IS_HANDLE != 0 {
            let object = base.text.parse().ok().and_then(|v| unsafe { self.diag.GetIInspectableFromHandle(v) }.ok());
            return object.map_or(Original::Null, Original::Object);
        }
        Original::Text(kind.ty.clone(), base.text.clone())
    }

    fn property_text(&self, h: Handle, name: &str) -> Option<String> {
        let mut found = None;
        self.chain(h, |p, _| {
            if !p.Overridden.as_bool() && text(&p.PropertyName) == name {
                found = Some(text(&p.Value));
            }
        });
        found
    }

    fn properties(&self, h: Handle) -> Vec<Json> {
        let mut out = vec![];
        self.chain(h, |p, source| {
            if p.Overridden.as_bool() {
                return;
            }
            let mut value = text(&p.Value);
            let bits = p.MetadataBits;
            if bits & IS_NULL != 0 {
                value.clear();
            } else if bits & IS_HANDLE != 0 {
                value = value.parse().ok().and_then(|v| self.summary(v)).unwrap_or_default();
            }
            out.push(json!({
                "name": text(&p.PropertyName),
                "type": text(&p.Type),
                "vt": text(&p.ValueType),
                "value": value,
                "src": source,
                "ro": bits & IS_READ_ONLY != 0,
            }));
        });
        out
    }

    /// A readable form of an object value, such as a brush's color.
    fn summary(&self, value: Handle) -> Option<String> {
        ["Color", "UriSource", "Source"].iter().find_map(|n| self.property_text(value, n)).filter(|t| !t.is_empty())
    }

    /// Visits every property value of an element with the kind of source it came from.
    fn chain(&self, h: Handle, mut visit: impl FnMut(&PropertyChainValue, i32)) {
        let (mut source_count, mut sources) = (0, std::ptr::null_mut());
        let (mut count, mut values) = (0, std::ptr::null_mut());
        unsafe {
            if self.base.GetPropertyValuesChain(h, &mut source_count, &mut sources, &mut count, &mut values).is_err() {
                return;
            }
            let kinds: Vec<i32> = (0..source_count as usize)
                .map(|i| {
                    let s = &mut *sources.add(i);
                    for b in [&mut s.TargetType, &mut s.Name, &mut s.SrcInfo.FileName, &mut s.SrcInfo.Hash] {
                        ManuallyDrop::drop(b);
                    }
                    s.Source
                })
                .collect();
            for i in 0..count as usize {
                let p = &mut *values.add(i);
                visit(p, kinds.get(p.PropertyChainIndex as usize).copied().unwrap_or(0));
                for b in [&mut p.Type, &mut p.DeclaringType, &mut p.ValueType, &mut p.ItemType, &mut p.Value, &mut p.PropertyName] {
                    ManuallyDrop::drop(b);
                }
            }
            CoTaskMemFree(sources.cast());
            CoTaskMemFree(values.cast());
        }
    }
}
