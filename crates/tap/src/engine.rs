//! The element tree and the style engine. Everything here runs on the taskbar's thread.

use crate::bindings::*;
use crate::{E_FAIL, S_OK, Shared, guard, paint, scene, server, ui};
use crate::picker::{self, Picker};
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
/// The room Windows leaves around the search field: top, right, bottom, left.
const STRIP: [f32; 4] = [16.0, 32.0, 16.0, 32.0];
/// A pinned app takes this much of the Start menu, and a folder this much with the gaps after it.
const TILE: (f32, f32) = (96.0, 84.0);
const FOLDER: f32 = 156.0;
/// Between the box of a folder and its icons.
const FOLDER_PADDING: f32 = 10.0;
const FOLDER_GAP: (f32, f32) = (12.0, 27.0);
const FOLDER_COLUMNS: usize = 4;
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
            with_state(|_| {});
        });
        S_OK
    }
}

impl IVisualTreeServiceCallback2_Impl for Watcher_Impl {
    fn OnElementStateChanged(&self, _: Handle, _: VisualElementState, _: &windows_core::PCWSTR) -> HRESULT {
        S_OK
    }
}

struct Node {
    parent: Handle,
    children: Vec<Handle>,
    ty: Rc<str>,
    name: Rc<str>,
    applied: HashMap<String, Applied>,
}

/// The visual states of a button or tray icon, followed while the style sheet asks for them.
struct Watch {
    current: Vec<String>,
    _events: Vec<EventRevoker>,
}

/// A box of our own beneath the one Windows animates.
struct Plate {
    panel: Panel,
    border: UIElement,
    /// The corners of the box it stands in for.
    radius: Option<String>,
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
    nodes: HashMap<Handle, Node>,
    kinds: HashMap<Rc<str>, HashMap<String, Rc<Kind>>>,
    sheet: Sheet,
    /// One brush serves every element with the same background.
    brushes: Vec<(map::Paint, Handle, IInspectable)>,
    pub picker: Picker,
    waking: Vec<(Handle, f64)>,
    /// By control.
    watches: HashMap<Handle, Watch>,
    /// Running dots whose width is ours, with the callback that notices Windows changing it.
    widths: HashMap<Handle, (FrameworkElement, i64)>,
    /// By the box they lie beneath.
    plates: HashMap<Handle, Plate>,
    /// The box behind the search field, and what holds it.
    search_area: Option<(Panel, UIElement)>,
    start_menu: bool,
    /// The row the search strip is in, with the height Windows gives it.
    strip_row: Option<(RowDefinition, GridLength)>,
    /// The same for every part of every folder, so worked out once for each pass.
    folders: Option<Option<Folders>>,
    /// How big Windows makes each element, known while the sheet has lengths relative to it.
    natural: HashMap<Handle, (f32, f32)>,
    /// Elements to hear from when their size changes: windows, and what has no size yet.
    sized: HashMap<Handle, EventRevoker>,
    dirty: HashSet<Handle>,
    settling: bool,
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
                let control = std::iter::once(self.1).chain(self.0.ancestors(self.1)).find_map(|h| self.0.watches.get(&h));
                control.is_some_and(|w| w.current.iter().any(|v| state.is_in(v)))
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
            widths: HashMap::new(),
            search_area: None,
            start_menu: false,
            strip_row: None,
            folders: None,
            natural: HashMap::new(),
            sized: HashMap::new(),
            dirty: HashSet::new(),
            settling: false,
            problems: BTreeSet::new(),
        }
    }

    // ---- Tree -------------------------------------------------------------------------

    fn drain(&mut self) {
        self.folders = None;
        while let Some(c) = QUEUE.with(|q| q.borrow_mut().pop_front()) {
            match c {
                Change::Add { handle, parent, index, ty, name } => {
                    if let Some(p) = self.nodes.get_mut(&parent) {
                        p.children.retain(|c| *c != handle);
                        let at = index.min(p.children.len());
                        p.children.insert(at, handle);
                    }
                    match self.nodes.get_mut(&handle) {
                        Some(n) => n.parent = parent,
                        None => {
                            let node = Node { parent, children: vec![], ty: ty.into(), name: name.into(), applied: HashMap::new() };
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
        self.plates.remove(&handle);
        self.release_width(handle);
        if self.name_of(handle) == SEARCH_AREA {
            self.search_area = None;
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
        if self.start_menu {
            self.add_search_area();
        }
        let dirty = std::mem::take(&mut self.dirty);
        if !self.sheet.rules.is_empty() {
            // How many apps are pinned decides how tall their list is.
            if self.start_menu {
                // The list of the folders comes before them, and is only known by them.
                for list in [self.named("StartMenuPinnedList"), self.named("AllListHeading"), self.folder_list()].into_iter().flatten() {
                    self.style(list);
                }
            }
            let mut done = HashSet::new();
            self.watch(dirty.iter().copied().collect());
            for h in dirty {
                self.style_subtree(h, &mut done);
            }
        }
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
        ui.TransformToVisual(None).ok()?.TransformBounds(size).ok()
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
    fn draws(&self, h: Handle) -> bool {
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
            "css" => self.load(m["text"].as_str().unwrap_or(""), m["start"].as_bool().unwrap_or(false)),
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
        self.sheet.keep(start_menu);
        self.start_menu = start_menu;
        if start_menu {
            self.add_search_area();
        }
        self.brushes.clear();
        self.problems = self.sheet.errors.iter().map(|e| (e.line, e.message.clone())).collect();
        // Windows draws nothing for a picture that isn't there, and doesn't say so.
        for d in self.sheet.rules.iter().flat_map(|r| &r.decls) {
            if let Some(path) = map::local_file(&d.value).filter(|p| !std::path::Path::new(p).is_file()) {
                self.problems.insert((d.line, format!("Non trovo l'immagine {path}")));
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
    fn resolve_lengths(&mut self, h: Handle, decls: &mut Vec<Decl>) {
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

    /// Puts a box behind the search field, over the whole width of the menu. Empty, it changes nothing.
    fn add_search_area(&mut self) {
        // The tree says whether it is there. Windows can take it away without telling: it goes in again then.
        if self.nodes.values().any(|n| &*n.name == SEARCH_AREA) {
            return;
        }
        let Some(button) = self.nodes.iter().find(|(_, n)| &*n.name == "SearchBoxToggleButton").map(|(h, _)| *h) else { return };
        let Some(row) = self.nodes.get(&button).map(|n| n.parent) else { return };
        let Some(content) = self.nodes.get(&row).map(|n| n.parent).filter(|c| self.name_of(*c) == "MainContent") else { return };
        self.drop_search_area();
        if let Err(e) = self.insert_search_area(row, content) {
            server::emit(json!({ "t": "error", "message": format!("Non riesco a preparare la fascia della ricerca: {}", e.message()) }));
        }
        // What is below looks different once the strip is empty.
        let around = ["AcrylicOverlay", "SearchBoxToggleButton"].map(|name| self.named(name));
        self.dirty.extend(around.into_iter().flatten());
    }

    fn insert_search_area(&mut self, row: Handle, content: Handle) -> windows_core::Result<()> {
        let panel: Panel = self.element(content).ok_or(E_FAIL)?;
        let row: FrameworkElement = self.element(row).ok_or(E_FAIL)?;
        let children = panel.Children()?;
        let mut at = 0;
        if !children.IndexOf(&row.cast::<UIElement>()?, &mut at)? {
            return Err(E_FAIL.into());
        }
        let border = Border::new()?;
        // With a background, even one nobody sees, it can be picked.
        border.SetBackground(&SolidColorBrush::CreateInstanceWithColor(Color::default())?)?;
        let border: FrameworkElement = border.cast()?;
        border.SetName(SEARCH_AREA)?;
        // Empty, it takes no notice; the editor reads here how much room there is.
        let [t, r, b, l] = STRIP;
        border.cast::<Border>()?.SetPadding(Thickness { left: l.into(), top: t.into(), right: r.into(), bottom: b.into() })?;
        Grid::SetRow(&border, Grid::GetRow(&row)?)?;
        Grid::SetColumnSpan(&border, 99)?;
        let border: UIElement = border.cast()?;
        border.SetIsHitTestVisible(false)?;
        children.InsertAt(at, &border)?;
        self.search_area = Some((panel, border));
        // XAML has reported the new element by now.
        self.drain();
        Ok(())
    }

    /// The strip is only seen because Windows lightens everything below it. So whoever wants no strip wants that to go
    /// too, and the whole menu gets the one background it was given.
    fn no_strip(&self) -> Option<[Decl; 2]> {
        let area = *self.nodes.iter().find(|(_, n)| &*n.name == SEARCH_AREA)?.0;
        let own = self.sheet.cascade(&View(self, area, States::Current)).into_iter().rfind(|d| d.name.starts_with("background"))?;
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

    fn named(&self, name: &str) -> Option<Handle> {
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
            ("PinnedList", _) => decls.retain(|d| d.name != "gap"),
            (_, "CategoryControl") => decls.retain(|d| d.name != "gap" && (d.name != "grid-template-columns" || map::columns(&d.value).is_none())),
            ("SearchBoxToggleButton", _) => {
                let area = self.named(SEARCH_AREA)?;
                let d = self.said(area, "padding")?;
                let [t, r, b, l] = map::edges(&d.value)?;
                // It is centered in the strip, and Windows has moved both of its ends already.
                give(px("margin", format!("{t}px {}px {b}px {}px", r - STRIP[1] + 4.0, l - STRIP[3]), d.line));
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
            ("StartMenuPinnedList", _) => {
                // Windows counts the rows with its own tiles, and would leave one empty.
                let (room, _, line) = self.room(62.0)?;
                let list = self.nodes.iter().find(|(l, n)| &*n.name == "PinnedList" && self.ancestors(**l).any(|a| a == h)).map(|(l, _)| *l)?;
                let count = self.nodes.iter().filter(|(i, n)| short_type(&n.ty) == "GridViewItem" && self.pinned(**i) == Some(list)).count();
                let rows = count.div_ceil((room / TILE.0).floor().max(1.0) as usize).max(1);
                give(px("max-height", format!("{}px", rows as f32 * TILE.1), line));
            }
            (n, _) if n.starts_with("RecommendedItemRoot") => {
                let (room, lost, line) = self.room(54.0)?;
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

    /// The row has a height of its own, so it has to follow the padding of the strip.
    fn fit_strip(&mut self) -> Option<()> {
        let area = self.named(SEARCH_AREA)?;
        let padding = self.said(area, "padding").and_then(|d| map::edges(&d.value));
        let Some([t, _, b, _]) = padding else {
            self.free_strip();
            return None;
        };
        let button = self.named("SearchBoxToggleButton")?;
        let field = self.said(button, "height").and_then(|d| d.value.trim_end_matches("px").parse().ok()).unwrap_or(32.0);
        if self.strip_row.is_none() {
            let grid: Grid = self.element(self.nodes.get(&area)?.parent)?;
            let row = grid.RowDefinitions().ok()?.GetAt(0).ok()?;
            let usual = row.Height().ok()?;
            self.strip_row = Some((row, usual));
        }
        let height = GridLength { value: (t + field + b).max(0.0).into(), grid_unit_type: GridUnitType::Pixel };
        self.strip_row.as_ref()?.0.SetHeight(height).ok()
    }

    fn free_strip(&mut self) {
        if let Some((row, usual)) = self.strip_row.take() {
            _ = row.SetHeight(usual);
        }
    }

    fn drop_search_area(&mut self) {
        self.free_strip();
        let Some((panel, border)) = self.search_area.take() else { return };
        let mut at = 0;
        if let Ok(children) = panel.Children()
            && children.IndexOf(&border, &mut at).unwrap_or(false)
        {
            _ = children.RemoveAt(at);
        }
    }

    /// Its upper corners are those of the menu, less the border around it.
    fn search_corners(&self) -> Option<Decl> {
        let menu = *self.nodes.iter().find(|(_, n)| &*n.name == "AcrylicBorder")?.0;
        let own = self.sheet.cascade(&View(self, menu, States::Current)).into_iter().rfind(|d| d.name == "border-radius");
        let usual = || self.radius(menu);
        // One relative to the menu's size would mean another size here.
        let value = own.map(|d| d.value.clone()).filter(|v| !v.contains(['%', 'v', 'e'])).or_else(usual)?;
        let corners: Vec<f32> = value.split_whitespace().filter_map(|c| c.trim_end_matches("px").parse().ok()).collect();
        let left = corners.first()?;
        let [left, right] = [left, corners.get(1).unwrap_or(left)].map(|c| (c - 1.0).max(0.0));
        Some(Decl { name: "border-radius".into(), value: format!("{left}px {right}px 0px 0px"), ..Decl::default() })
    }

    /// Puts every element back and forgets the style sheet.
    pub fn reset(&mut self) {
        self.start_menu = false;
        self.drop_search_area();
        self.stop_picking();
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

    // ---- States -----------------------------------------------------------------------

    /// Follows the visual states of the controls these elements belong to.
    fn watch(&mut self, elements: Vec<Handle>) {
        if !self.sheet.uses_states() {
            return;
        }
        for h in elements {
            // A control keeps its states on the root of its template.
            let Some(control) = self.nodes.get(&h).map(|n| n.parent) else { continue };
            if self.watches.contains_key(&control) || !self.nodes.get(&control).is_some_and(|n| is_button(&n.ty)) {
                continue;
            }
            let Some(root) = self.element::<FrameworkElement>(h) else { continue };
            let Ok(groups) = VisualStateManager::GetVisualStateGroups(&root) else { continue };
            let mut watch = Watch { current: vec![], _events: vec![] };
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

    fn state_changed(&mut self, control: Handle, group: usize, name: String) {
        let Some(current) = self.watches.get_mut(&control).and_then(|w| w.current.get_mut(group)) else { return };
        let means = |name: &str| css::State::ALL.map(|(_, s)| s.is_in(name));
        let same = means(current) == means(&name);
        *current = name;
        if !same {
            self.style_subtree(control, &mut HashSet::new());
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
        self.plates.insert(surface, Plate { panel, border, radius });
        // XAML has reported the new element by now.
        self.drain();
        Some(())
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
            let mut at = 0;
            if let Ok(children) = p.panel.Children()
                && children.IndexOf(&p.border, &mut at).unwrap_or(false)
            {
                _ = children.RemoveAt(at);
            }
        }
    }

    /// Whether any state of its button has a box of its own.
    fn wants_plate(&self, surface: Handle) -> bool {
        let button = self.ancestors(surface).find(|a| self.nodes.get(a).is_some_and(|n| is_button(&n.ty)));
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
            match (button, surface) {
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
                    if &*node.name == SEARCH_AREA {
                        usual.extend(self.search_corners());
                    }
                    if &*node.name == "AcrylicOverlay" {
                        usual.extend(self.no_strip().into_iter().flatten());
                    }
                    if &*node.name == "HoverFlyoutBackground" {
                        usual.extend(self.bar_line());
                    }
                    parts.extend(own);
                    // The preview of the windows has a background like the one of the bar, but not its size.
                    if matches!(&*node.name, "BackgroundFill" | "BackgroundStroke") && self.ancestors(h).any(|a| self.name_of(a) == "HoverFlyoutBackground") {
                        parts.retain(|d| d.name.starts_with("background") || matches!(&*d.name, "backdrop-filter" | "grain" | "opacity" | "transition"));
                    }
                }
            }
            parts.retain(|d| !map::is_inherited(&d.name));
        }

        let mut out: Vec<Decl> = hidden.into_iter().chain(usual).collect();
        for d in parts {
            css::add(&mut out, d);
        }
        out.sort_by_key(|d| d.important);
        out
    }

    fn style(&mut self, h: Handle) {
        let Some(node) = self.nodes.get(&h) else { return };
        if matches!(&*node.name, "BackgroundElement" | "BackgroundBorder") && self.plate(h).is_none() && self.wants_plate(h) {
            _ = self.add_plate(h);
        }
        let mut decls = self.declarations(h);
        if self.start_menu {
            self.arrange(h, &mut decls);
            if self.name_of(h) == SEARCH_AREA {
                self.fit_strip();
            }
        }
        let grown = self.grown(h, &mut decls);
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
        if &*node.name == "RunningIndicator" {
            map::hold_indicator(&mut props);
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
        if self.nodes.get(&h).is_some_and(|n| &*n.name == "RunningIndicator" && n.applied.contains_key("Width")) {
            self.hold_width(h);
        }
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

    /// Windows sets the width of a running dot anew whenever its app comes to the front or leaves.
    fn hold_width(&mut self, h: Handle) {
        if self.widths.contains_key(&h) {
            return;
        }
        let Some(e) = self.element::<FrameworkElement>(h) else { return };
        let changed = DependencyPropertyChangedCallback::new(move |_, _| {
            ui::post(move |s| s.retake_width(h));
        });
        let token = FrameworkElement::WidthProperty()
            .and_then(|p| e.cast::<IDependencyObject2>()?.RegisterPropertyChangedCallback(&p, &changed));
        if let Ok(token) = token {
            self.widths.insert(h, (e, token));
        }
    }

    fn release_width(&mut self, h: Handle) {
        if let Some((e, token)) = self.widths.remove(&h)
            && let (Ok(p), Ok(e)) = (FrameworkElement::WidthProperty(), e.cast::<IDependencyObject2>())
        {
            _ = e.UnregisterPropertyChangedCallback(&p, token);
        }
    }

    fn retake_width(&mut self, h: Handle) {
        let Some(kind) = self.kind(h, "Width") else { return };
        let Some((e, _)) = self.widths.get(&h) else { return };
        let Some(a) = self.nodes.get_mut(&h).and_then(|n| n.applied.get_mut("Width")) else { return };
        let Value::Text { text, .. } = &a.value else { return };
        if let (Ok(now), Ok(ours)) = (e.Width(), text.parse::<f64>())
            && (now - ours).abs() > 0.01
        {
            // What Windows wants now is what must come back when the style goes.
            a.original = Original::Text(kind.ty.clone(), now.to_string());
            _ = e.SetWidth(ours);
        }
    }

    fn apply(&mut self, h: Handle, p: &Prop, sources: &mut Option<Sources>) -> Result<(), String> {
        let node = self.nodes.get(&h).ok_or("L'elemento non c'è più")?;
        let ty = short_type(&node.ty).to_string();
        let first = !node.applied.contains_key(&p.name);
        let original = if let Value::Fade(motion) = p.value {
            // The one for the opacity is only remembered.
            if p.name == map::FADE_BACKGROUND {
                self.fade_background(h, motion.ms).map_err(|e| format!("{ty} non accetta questa transizione: {}", e.message()))?
            } else {
                Original::Unset
            }
        } else if p.name.starts_with('@') {
            self.transform(h, &p.value).map_err(|e| format!("{ty} non può essere trasformato: {}", e.message()))?
        } else {
            let kind = self.kind(h, &p.name).ok_or_else(|| format!("{ty} non ha la proprietà {}", p.name))?;
            let original = if first { self.original(h, &kind, sources) } else { Original::Unset };
            let bad = |_: windows_core::Error| format!("{ty}.{} non accetta questo valore", p.name);
            let value = match &p.value {
                Value::Svg(source) => self.drawing(source).map_err(|e| format!("Non riesco a disegnare questa icona: {e}"))?,
                Value::Paint(paint) => self.brush(h, paint).map_err(|e| format!("Questo sfondo non funziona: {}", e.message()))?,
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
            } else if let (Original::Transform(old, origin), Some(e)) = (a.original, self.element::<UIElement>(h)) {
                _ = e.SetRenderTransform(old.as_ref());
                _ = e.SetRenderTransformOrigin(origin);
            }
            return;
        }
        if name == "Width" {
            self.release_width(h);
        }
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
        if hr.is_err() {
            let ty = self.nodes.get(&h).map_or("", |n| short_type(&n.ty)).to_string();
            server::emit(json!({ "t": "error", "message": format!("Non riesco a ripristinare {ty}.{name}: {hr:?}") }));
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
        for (h, _) in self.nodes.iter().filter(|(_, n)| &*n.name == "RunningIndicator") {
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
