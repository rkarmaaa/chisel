//! The search window, which takes the place of the Start menu as soon as something is typed. Its elements have other
//! names, so the rules for the search box of the Start menu are read as if they were in that menu, and given to them.

use crate::bindings::*;
use crate::engine::{Listener, SEARCH_AREA, State};
use crate::ui;
use chisel_core::css::{self, Decl};
use chisel_core::map;
use windows_core::Interface;

type Path = &'static [(&'static str, &'static str)];

const FIELD: Path = &[("Grid", "MainMenu"), ("Grid", "MainContent"), ("Grid", ""), ("SearchBoxToggleButton", "SearchBoxToggleButton"), ("Grid", ""), ("Border", "BorderElement")];
const ICON: Path = &[("Grid", "MainMenu"), ("Grid", "MainContent"), ("Grid", ""), ("SearchBoxToggleButton", "SearchBoxToggleButton"), ("Grid", ""), ("Image", "SearchIconOn")];
const TEXT: Path = &[("Grid", "MainMenu"), ("Grid", "MainContent"), ("Grid", ""), ("SearchBoxToggleButton", "SearchBoxToggleButton"), ("Grid", ""), ("ContentPresenter", "ContentPresenter"), ("TextBlock", "PlaceholderText")];
const MENU: Path = &[("Grid", "MainMenu"), ("Border", "AcrylicBorder")];
const OVERLAY: Path = &[("Grid", "MainMenu"), ("Grid", "MainContent"), ("Border", "AcrylicOverlay")];
const AREA: Path = &[("Grid", "MainMenu"), ("Grid", "MainContent"), ("Border", SEARCH_AREA)];

/// The icon of the style. Windows' own is an animation, which can't show a picture.
const OWN_ICON: &str = "ChiselSearchIcon";

/// The box of the field. Windows animates the look of its own, which covers any other.
pub const OWN_FIELD: &str = "ChiselSearchField";

/// What Windows leaves around the field here: top, right, bottom, left.
const AROUND: [f32; 4] = [16.0, 32.0, 10.0, 32.0];

/// An element of the Start menu that isn't here.
struct Echo(&'static [(&'static str, &'static str)]);

impl css::Element for Echo {
    fn ty(&self) -> &str {
        self.0.last().map_or("", |e| e.0)
    }
    fn name(&self) -> &str {
        self.0.last().map_or("", |e| e.1)
    }
    fn parent(&self) -> Option<Self> {
        (self.0.len() > 1).then(|| Echo(&self.0[..self.0.len() - 1]))
    }
    fn index(&self) -> usize {
        1
    }
    fn attr(&self, _: &str) -> Option<String> {
        None
    }
    fn state(&self, _: css::State) -> bool {
        false
    }
}

/// The search field of the menu as the style wants it.
pub struct Field {
    /// What it holds is 18 pixels tall.
    pub height: f32,
    /// Top, right, bottom, left.
    pub padding: [f32; 4],
    pub line: usize,
}

impl Field {
    pub const HEIGHT: f32 = 32.0;
    pub const PADDING: [f32; 4] = [7.0, 16.0, 7.0, 16.0];

    /// None when the style leaves both to Windows.
    pub fn new(height: Option<&Decl>, padding: Option<&Decl>) -> Option<Self> {
        let sides = padding.and_then(|d| map::edges(&d.value)).map(|p| p.map(|n| n.max(0.0)));
        let own = height.and_then(|d| d.value.trim_end_matches("px").parse::<f32>().ok());
        let line = padding.or(height)?.line;
        if sides.is_none() && own.is_none() {
            return None;
        }
        let height = own.or(sides.map(|[t, _, b, _]| t + 18.0 + b)).unwrap_or(Self::HEIGHT).max(1.0);
        Some(Self { height, padding: sides.unwrap_or(Self::PADDING), line })
    }

    /// What is in it is centered, so a difference between above and below moves it by half of that.
    pub fn lower(&self) -> f32 {
        self.padding[0] - self.padding[2]
    }
}

fn px(name: &str, value: String, line: usize) -> Decl {
    Decl { name: name.into(), value, line, important: false }
}

impl State {
    fn echo(&mut self, h: Handle, path: Path) -> Vec<Decl> {
        let mut found: Vec<Decl> = self.sheet.cascade(&Echo(path)).into_iter().cloned().collect();
        self.resolve_lengths(h, &mut found);
        found
    }

    /// What is said of the text, with what it inherits.
    fn echo_text(&mut self, h: Handle) -> Vec<Decl> {
        let mut out = vec![];
        for end in 1..TEXT.len() {
            for d in self.echo(h, &TEXT[..end]).into_iter().filter(|d| map::is_inherited(&d.name)) {
                css::add(&mut out, Decl { important: false, ..d });
            }
        }
        for d in self.echo(h, TEXT) {
            css::add(&mut out, d);
        }
        out
    }

    /// The declarations for an element of the search window, weakest first.
    pub fn search_declarations(&mut self, h: Handle) -> Vec<Decl> {
        let name = self.name_of(h).to_string();
        // The window has the background of the menu, with the same veil over it.
        if let "AppBorder" | "LayerBorder" = &*name {
            let veil = name == "LayerBorder";
            let mut out = if veil { self.no_strip(&self.sheet.cascade(&Echo(AREA))).into_iter().flatten().collect() } else { vec![] };
            for d in self.echo(h, if veil { OVERLAY } else { MENU }).into_iter().filter(|d| map::is_box(&d.name)) {
                css::add(&mut out, d);
            }
            return out;
        }
        // The shadow comes from a box of its own, with its own corners.
        if name == "dropshadow" {
            return self.echo(h, MENU).into_iter().filter(|d| map::casts_shadow(&d.name)).collect();
        }
        if !matches!(&*name, SEARCH_AREA | OWN_ICON | OWN_FIELD | "TaskbarSearchBackground" | "SearchBoxControl" | "SearchTextBox" | "ContentElement" | "PlaceholderTextContentPresenter" | "SearchIconPlayer") {
            return vec![];
        }
        let find = |all: &[Decl], name: &str| all.iter().rfind(|d| d.name == name).cloned();
        let box_ = self.echo(h, FIELD);
        let field = Field::new(find(&box_, "height").as_ref(), find(&box_, "padding").as_ref());
        let (any, width) = (box_.first().map(|d| d.line), find(&box_, "width"));
        let area = self.echo(h, AREA);
        let around = find(&area, "padding").and_then(|d| Some((map::edges(&d.value)?, d.line)));
        let mut out = vec![];
        match &*name {
            "TaskbarSearchBackground" | "SearchBoxControl" | OWN_FIELD => {
                if name == OWN_FIELD {
                    out.extend(box_.into_iter().filter(|d| map::is_box(&d.name) || matches!(&*d.name, "opacity" | "display" | "visibility")));
                } else if name == "TaskbarSearchBackground"
                    && let Some(d) = box_.iter().find(|d| map::is_box(&d.name))
                {
                    out.push(Decl { important: true, ..px("opacity", "0".into(), d.line) });
                }
                let sized = field.as_ref().map(|f| f.line).or(around.map(|a| a.1));
                if name == "SearchBoxControl"
                    && let Some(line) = sized.or(any)
                {
                    // Windows shifts it to where the field of the menu was, as if ours were still in the usual place.
                    out.push(px("translate", "0px 0px".into(), line));
                }
                out.extend(width);
                if let Some(([t, r, b, l], line)) = around {
                    // The border of the window is around it.
                    out.push(px("margin", format!("{}px {}px {b}px {}px", t + 1.0, r + 1.0, l + 1.0), line));
                }
                if let Some(line) = sized {
                    out.push(px("height", format!("{}px", field.map_or(Field::HEIGHT, |f| f.height)), line));
                }
            }
            "SearchTextBox" => {
                out.extend(self.echo_text(h).into_iter().filter(|d| map::is_inherited(&d.name) && !matches!(&*d.name, "line-height" | "text-align")));
            }
            "ContentElement" | "PlaceholderTextContentPresenter" => {
                let text = self.echo_text(h);
                let keep = |d: &Decl| if name == "ContentElement" { d.name == "color" } else { map::is_inherited(&d.name) || d.name == "opacity" };
                out.extend(text.into_iter().filter(keep));
                if let Some(f) = field {
                    // The padding of the box around it is animated, so what differs from the usual one goes here.
                    let [_, r, _, l] = f.padding;
                    out.push(px("margin", format!("{}px {}px 1px {}px", f.lower(), r - Field::PADDING[1], l - Field::PADDING[3]), f.line));
                }
            }
            "SearchIconPlayer" | OWN_ICON => {
                let icon = self.echo(h, ICON);
                let own = name == OWN_ICON;
                if own {
                    out.extend(icon);
                } else {
                    out.extend(icon.iter().filter(|d| matches!(&*d.name, "opacity" | "display" | "visibility" | "color")).cloned());
                    if let Some(d) = find(&icon, "icon") {
                        out.push(Decl { important: true, ..px("opacity", "0".into(), d.line) });
                    }
                }
                if let Some(f) = field.filter(|_| !out.iter().any(|d| d.name == "margin")) {
                    // Ours has no room of its own above and below.
                    let y = if own { 0.0 } else { 8.0 };
                    out.push(px("margin", format!("{}px 12px {y}px {}px", y + f.lower(), f.padding[3]), f.line));
                }
            }
            _ => {
                let [t, _, b, _] = around.map_or(AROUND, |a| a.0);
                let line = area.first().map_or(0, |d| d.line);
                out.push(px("height", format!("{}px", t + field.map_or(Field::HEIGHT, |f| f.height) + b), line));
                out.extend(self.corners_of("AppBorder", true));
                out.extend(area.into_iter().filter(|d| map::is_box(&d.name) || matches!(&*d.name, "opacity" | "display" | "visibility")));
            }
        }
        out.sort_by_key(|d| d.important);
        out
    }

    /// Adds what the style draws here and Windows doesn't have: the strip and the icon. Takes away what isn't wanted.
    pub fn fit_search(&mut self) {
        let wants = |path, what: &str| self.sheet.cascade(&Echo(path)).iter().any(|d| d.name.starts_with(what) && !map::is_clear(&d.value));
        let (strip, icon) = (wants(AREA, "background"), wants(ICON, "icon"));
        let field = self.sheet.cascade(&Echo(FIELD)).iter().any(|d| map::is_box(&d.name));
        for (wanted, name, beside) in [(field, OWN_FIELD, "TaskbarSearchBackground"), (strip, SEARCH_AREA, "LayerBorder"), (icon, OWN_ICON, "SearchIconPlayer")] {
            if self.named(name).is_some() != wanted {
                self.take_out(name);
                if wanted {
                    _ = self.put_in_search(name, beside);
                }
            }
        }
    }

    /// Keeps the search box where the style has it, as Windows moves it every time the window opens.
    pub fn keep_still(&mut self, h: Handle) -> Option<()> {
        self.still = None;
        self.applied(h, map::TRANSFORM)?;
        let e: UIElement = self.element(h)?;
        let moved = |t: &CompositeTransform| t.TranslateX().is_ok_and(|n| n != 0.0) || t.TranslateY().is_ok_and(|n| n != 0.0);
        let mut now: CompositeTransform = e.RenderTransform().ok()?.cast().ok()?;
        if moved(&now) {
            // A new one, because an animation goes on holding the old.
            now = CompositeTransform::new().ok()?;
            e.SetRenderTransform(&now).ok()?;
        }
        let again = move || _ = ui::post(move |s| _ = s.keep_still(h));
        let of = |property| Listener::new(&now, property, again);
        self.still = Some([Listener::new(&e, UIElement::RenderTransformProperty(), again), of(CompositeTransform::TranslateXProperty()), of(CompositeTransform::TranslateYProperty())]);
        Some(())
    }

    fn put_in_search(&mut self, name: &'static str, beside: &str) -> Option<()> {
        let beside = self.named(beside)?;
        let beside_it: FrameworkElement = self.element(beside)?;
        let panel: Panel = self.element(self.nodes.get(&beside)?.parent)?;
        let new: FrameworkElement = if name == OWN_ICON {
            let image: FrameworkElement = Image::new().ok()?.cast().ok()?;
            image.SetWidth(16.0).ok()?;
            image.SetHorizontalAlignment(HorizontalAlignment::Left).ok()?;
            image.SetVerticalAlignment(VerticalAlignment::Center).ok()?;
            image.SetMargin(Thickness { left: 16.0, top: 0.0, right: 12.0, bottom: 0.0 }).ok()?;
            image
        } else if name == OWN_FIELD {
            field_like(&beside_it)?
        } else {
            let strip: FrameworkElement = Border::new().ok()?.cast().ok()?;
            strip.SetVerticalAlignment(VerticalAlignment::Top).ok()?;
            strip.SetMargin(Thickness { left: 1.0, top: 1.0, right: 1.0, bottom: 0.0 }).ok()?;
            strip
        };
        stand_where(&new, &beside_it)?;
        self.put_in(name, panel, new, beside, 1)
    }
}

fn stand_where(new: &FrameworkElement, beside: &FrameworkElement) -> Option<()> {
    _ = Grid::GetRow(beside).and_then(|n| Grid::SetRow(new, n));
    _ = Grid::GetColumnSpan(beside).and_then(|n| Grid::SetColumnSpan(new, n));
    new.cast::<UIElement>().ok()?.SetIsHitTestVisible(false).ok()
}

/// A box to stand for one of Windows'. Where the style says nothing it looks like it.
pub fn field_like(windows: &FrameworkElement) -> Option<FrameworkElement> {
    let (field, from) = (Border::new().ok()?, windows.cast::<Border>().ok()?);
    _ = from.Background().and_then(|b| field.SetBackground(&b));
    _ = from.BorderBrush().and_then(|b| field.SetBorderBrush(&b));
    _ = from.BorderThickness().and_then(|t| field.SetBorderThickness(t));
    _ = from.CornerRadius().and_then(|c| field.SetCornerRadius(c));
    let field: FrameworkElement = field.cast().ok()?;
    _ = windows.Margin().and_then(|m| field.SetMargin(m));
    stand_where(&field, windows)?;
    Some(field)
}

type Handle = InstanceHandle;
