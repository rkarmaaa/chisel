//! The element tree and the style engine. Everything here runs on the taskbar's thread.

use crate::bindings::*;
use crate::{E_FAIL, S_OK, Shared, guard, paint, server, ui};
use crate::picker::Picker;
use chisel_core::css::{self, Sheet, short_type};
use chisel_core::map::{self, Prop, Value};
use serde_json::{Value as Json, json};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::mem::ManuallyDrop;
use std::rc::Rc;
use windows_core::{BSTR, HRESULT, IInspectable, Interface, implement};
use windows_numerics::Vector3;

type Handle = InstanceHandle;

const IS_HANDLE: i64 = 1;
const IS_READ_ONLY: i64 = 2;
const IS_NULL: i64 = 0x20;
const SOURCE_DEFAULT: i32 = 1;
const SOURCE_BUILT_IN_STYLE: i32 = 2;
const SOURCE_STYLE: i32 = 3;

fn text(s: &BSTR) -> String {
    String::from_utf16_lossy(s)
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
                if ui::taskbar_thread() != unsafe { GetCurrentThreadId() } {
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

struct Applied {
    value: Value,
    original: Original,
}

/// What a property held before Chisel touched it.
enum Original {
    /// Nothing was set on the element itself, so clearing brings the old value back.
    Unset,
    Object(IInspectable),
    Null,
    /// Scale, translation and rotation are not XAML properties with a source.
    Vector(Vector3),
    Number(f32),
}

/// How a property is addressed: its number and declared type.
struct Kind {
    index: u32,
    ty: String,
}

/// Where each property's current value comes from, and whether it is null.
type Sources = HashMap<u32, (i32, bool)>;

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
    dirty: HashSet<Handle>,
    settling: bool,
    /// Problems found while applying, by line.
    problems: BTreeSet<(usize, String)>,
}

/// An element as the selectors see it.
struct View<'a>(&'a State, Handle);

impl css::Element for View<'_> {
    fn ty(&self) -> &str {
        self.0.nodes.get(&self.1).map_or("", |n| &n.ty)
    }
    fn name(&self) -> &str {
        self.0.nodes.get(&self.1).map_or("", |n| &n.name)
    }
    fn parent(&self) -> Option<Self> {
        let p = self.0.nodes.get(&self.1)?.parent;
        self.0.nodes.contains_key(&p).then_some(View(self.0, p))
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
            dirty: HashSet::new(),
            settling: false,
            problems: BTreeSet::new(),
        }
    }

    // ---- Tree -------------------------------------------------------------------------

    fn drain(&mut self) {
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
        if let Some(n) = self.nodes.remove(&handle) {
            for c in n.children {
                if self.nodes.get(&c).is_some_and(|c| c.parent == handle) {
                    self.forget(c);
                }
            }
        }
    }

    pub fn settle(&mut self) {
        self.settling = false;
        let dirty = std::mem::take(&mut self.dirty);
        if !self.sheet.rules.is_empty() {
            let mut done = HashSet::new();
            for h in dirty {
                self.style_subtree(h, &mut done);
            }
        }
        server::emit(json!({ "t": "changed" }));
    }

    pub fn element<T: Interface>(&self, h: Handle) -> Option<T> {
        unsafe { self.diag.GetIInspectableFromHandle(h) }.ok()?.cast().ok()
    }

    fn title(&self, h: Handle) -> Option<String> {
        let e: DependencyObject = self.element(h)?;
        AutomationProperties::GetName(&e).ok().map(|s| s.to_string()).filter(|s| !s.is_empty())
    }

    pub fn roots(&self) -> Vec<Handle> {
        let mut r: Vec<_> = self.nodes.iter().filter(|(_, n)| !self.nodes.contains_key(&n.parent)).map(|(h, _)| *h).collect();
        r.sort();
        r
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
        let shown = self.element::<UIElement>(h).is_none_or(|e| e.Visibility().is_ok_and(|v| v == Visibility::Visible));
        if !shown {
            return None;
        }
        let node = self.nodes.get(&h)?;
        if let Some(found) = node.children.iter().rev().find_map(|c| self.hit(*c, x, y)) {
            return Some(found);
        }
        let r = self.bounds(h)?;
        (x >= r.x && y >= r.y && x < r.x + r.width && y < r.y + r.height).then_some(h)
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
            "css" => self.load(m["text"].as_str().unwrap_or("")),
            "tree" => {
                let roots: Vec<_> = self.roots().into_iter().map(|h| self.describe(h, true)).collect();
                server::emit(json!({ "t": "tree", "roots": roots }));
            }
            "props" => {
                if let Some(h) = handle() {
                    let props = self.properties(h);
                    server::emit(json!({ "t": "props", "h": h.to_string(), "props": props }));
                }
            }
            "pick" => self.pick(m["on"].as_bool().unwrap_or(false)),
            "highlight" => self.highlight(handle()),
            _ => {}
        }
    }

    fn load(&mut self, text: &str) {
        let start = std::time::Instant::now();
        self.sheet = css::parse(text);
        self.brushes.clear();
        self.problems = self.sheet.errors.iter().map(|e| (e.line, e.message.clone())).collect();
        let all: Vec<_> = self.nodes.keys().copied().collect();
        for h in all {
            self.style(h);
        }
        let hits: Vec<_> = self
            .sheet
            .rules
            .iter()
            .map(|r| {
                let n = self.nodes.keys().filter(|h| r.selectors.iter().any(|s| s.matches(&View(self, **h)))).count();
                json!({ "line": r.line, "n": n })
            })
            .collect();
        let problems: Vec<_> = self.problems.iter().map(|(l, m)| json!({ "line": l, "message": m })).collect();
        server::emit(json!({ "t": "applied", "us": start.elapsed().as_micros() as u64, "rules": hits, "errors": problems }));
    }

    /// Puts every element back and forgets the style sheet.
    pub fn reset(&mut self) {
        self.stop_picking();
        self.sheet = Sheet::default();
        self.brushes.clear();
        let all: Vec<_> = self.nodes.keys().copied().collect();
        for h in all {
            self.style(h);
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

    fn style(&mut self, h: Handle) {
        let Some(node) = self.nodes.get(&h) else { return };
        let decls = self.sheet.cascade(&View(self, h));
        if decls.is_empty() && node.applied.is_empty() {
            return;
        }
        let (props, errors) = map::map(&decls, &node.ty);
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
    }

    fn apply(&mut self, h: Handle, p: &Prop, sources: &mut Option<Sources>) -> Result<(), String> {
        let node = self.nodes.get(&h).ok_or("L'elemento non c'è più")?;
        let ty = short_type(&node.ty).to_string();
        let first = !node.applied.contains_key(&p.name);
        let original = if p.name.starts_with('@') {
            self.transform(h, &p.name, &p.value).map_err(|e| match e.code().0 as u32 {
                // XAML refuses because the taskbar's own code moves this element.
                0x8007_0005 => format!("{ty} è animato da Windows: trasforma l'elemento che lo contiene o quelli al suo interno, per esempio #IconPanel"),
                _ => format!("{ty} non può essere trasformato: {}", e.message()),
            })?
        } else {
            let kind = self.kind(h, &p.name).ok_or_else(|| format!("{ty} non ha la proprietà {}", p.name))?;
            let original = if first { self.original(h, &kind, sources) } else { Original::Unset };
            let bad = |_: windows_core::Error| format!("{ty}.{} non accetta questo valore", p.name);
            let value = match &p.value {
                Value::Paint(paint) => self.brush(h, paint).map_err(|e| format!("Questo sfondo non funziona: {}", e.message()))?,
                Value::Text { ty, text: source } => {
                    let class = ty.unwrap_or(&kind.ty);
                    unsafe { self.base.CreateInstance(&BSTR::from(class), &BSTR::from(source.as_str())) }.map_err(bad)?
                }
                _ => return Err(bad(E_FAIL.into())),
            };
            unsafe { self.base.SetProperty(h, value, kind.index) }.ok().map_err(bad)?;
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
            let v = match a.original {
                Original::Vector(v) => (v, 0.0),
                Original::Number(n) => (Vector3::default(), n),
                _ => return,
            };
            if let Some(e) = self.element::<IUIElement9>(h) {
                _ = match name {
                    map::SCALE => e.SetScale(v.0),
                    map::TRANSLATE => e.SetTranslation(v.0),
                    _ => e.SetRotation(v.1),
                };
            }
            return;
        }
        let Some(index) = self.kind(h, name).map(|k| k.index) else { return };
        let hr = unsafe {
            match a.original {
                Original::Object(old) => match self.diag.RegisterInstance(&old) {
                    Ok(old) => self.base.SetProperty(h, old, index),
                    Err(e) => e.code(),
                },
                Original::Null => self.base.SetProperty(h, 0, index),
                _ => self.base.ClearProperty(h, index),
            }
        };
        if hr.is_err() {
            let ty = self.nodes.get(&h).map_or("", |n| short_type(&n.ty)).to_string();
            server::emit(json!({ "t": "error", "message": format!("Non riesco a ripristinare {ty}.{name}: {hr:?}") }));
        }
    }

    fn transform(&self, h: Handle, name: &str, value: &Value) -> windows_core::Result<Original> {
        let e: IUIElement9 = self.element(h).ok_or(E_FAIL)?;
        if name != map::TRANSLATE {
            // Around the middle, like CSS.
            let f: FrameworkElement = e.cast()?;
            let center = Vector3 { x: f.ActualWidth()? as f32 / 2.0, y: f.ActualHeight()? as f32 / 2.0, z: 0.0 };
            e.SetCenterPoint(center)?;
        }
        Ok(match *value {
            Value::Vector(x, y) if name == map::SCALE => {
                let old = e.Scale()?;
                e.SetScale(Vector3 { x, y, z: 1.0 })?;
                Original::Vector(old)
            }
            Value::Vector(x, y) => {
                let old = e.Translation()?;
                e.SetTranslation(Vector3 { x, y, z: 0.0 })?;
                Original::Vector(old)
            }
            Value::Number(n) => {
                let old = e.Rotation()?;
                e.SetRotation(n)?;
                Original::Number(old)
            }
            _ => return Err(E_FAIL.into()),
        })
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
                if !p.Overridden.as_bool() {
                    all.insert(p.Index, (source, p.MetadataBits & IS_NULL != 0));
                }
            });
            all
        });
        let (source, null) = sources.get(&kind.index).copied().unwrap_or((SOURCE_DEFAULT, false));
        // Clearing a property brings defaults and styles back by itself. Anything else, values
        // set by a template included, would be lost, so the value is kept as an object.
        if matches!(source, SOURCE_DEFAULT | SOURCE_BUILT_IN_STYLE | SOURCE_STYLE) {
            return Original::Unset;
        }
        let mut value = 0;
        let read = unsafe { self.props.GetProperty(h, kind.index, &mut value) };
        if null || read.is_err() || value == 0 {
            return Original::Null;
        }
        match unsafe { self.diag.GetIInspectableFromHandle(value) } {
            Ok(v) => Original::Object(v),
            Err(_) => Original::Null,
        }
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
