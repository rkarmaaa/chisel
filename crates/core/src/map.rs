//! Turns CSS declarations into the XAML properties the tap sets.

use crate::say;
use crate::colors::NAMES;
use crate::css::{self, Decl, short_type};
use crate::symbols;

pub type Rgba = [u8; 4];

#[derive(Debug, Clone, PartialEq)]
pub enum Fill {
    None,
    Color(Rgba),
    /// CSS angle (0 = to top, 90 = to right) and stops from 0 to 1.
    Gradient(f32, Vec<(f32, Rgba)>),
    Image(String),
}

/// A background with optional effects on what is behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct Paint {
    pub fill: Fill,
    pub blur: f32,
    pub saturation: f32,
    pub grain: f32,
}

impl Paint {
    pub fn uses_effects(&self) -> bool {
        self.blur > 0.0 || self.grain > 0.0 || self.saturation != 1.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Parsed by XAML itself. `ty` names a class when the property's own type is abstract.
    Text { ty: Option<&'static str>, text: String },
    Paint(Paint),
    /// A drawing: its markup, or the path of its file.
    Svg(String),
    Transform(Transform),
    /// How later changes of another property happen.
    Fade(Motion),
    /// How far from what is behind it an element lies, which makes the shadow Windows gives it.
    Depth(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub scale: (f32, f32),
    pub translate: (f32, f32),
    pub rotate: f32,
    /// The point that stays where it is, as a part of the element: (0.5, 0.5) is its middle.
    pub origin: (f32, f32),
    pub motion: Motion,
}

impl Default for Transform {
    fn default() -> Self {
        Self { scale: (1.0, 1.0), translate: (0.0, 0.0), rotate: 0.0, origin: (0.5, 0.5), motion: Motion::default() }
    }
}

/// How a transform gets to its new value.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Motion {
    pub ms: f32,
    pub ease: Ease,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Ease {
    Linear,
    In,
    #[default]
    Out,
    InOut,
    /// The two points that bend the curve, as in CSS.
    Bezier([f32; 4]),
}

impl Ease {
    /// How far along a movement is after a part of its time, both from 0 to 1. Only for `Bezier`.
    pub fn at(self, time: f32) -> f32 {
        let Self::Bezier([x1, y1, x2, y2]) = self else { return time };
        let along = |a: f32, b: f32, t: f32| 3.0 * (1.0 - t).powi(2) * t * a + 3.0 * (1.0 - t) * t * t * b + t * t * t;
        // Time only goes forward, so halving finds the point of the curve.
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..20 {
            let middle = (low + high) / 2.0;
            *if along(x1, x2, middle) < time { &mut low } else { &mut high } = middle;
        }
        along(y1, y2, (low + high) / 2.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    pub name: String,
    pub value: Value,
    pub line: usize,
}

/// Scale, translation and rotation are one value, set on the element itself.
pub const TRANSFORM: &str = "@transform";
pub const SHADOW: &str = "@shadow";
/// Not properties, but how two of them change.
pub const FADE_BACKGROUND: &str = "@background";
pub const FADE_OPACITY: &str = "@opacity";

/// What a button's inner box draws on its behalf.
pub fn is_box(name: &str) -> bool {
    matches!(name, "background" | "background-color" | "backdrop-filter" | "grain") || name.starts_with("border")
}

/// What the box that casts the shadow of the Start menu takes from the background it is of.
pub fn casts_shadow(name: &str) -> bool {
    matches!(name, "shadow" | "border-radius" | "display" | "visibility")
}

/// What text takes from the elements around it, as in CSS.
pub fn is_inherited(name: &str) -> bool {
    matches!(name, "color" | "font-family" | "font-size" | "line-height" | "font-weight" | "font-style" | "letter-spacing" | "text-align")
}

const BITMAP: &str = "Windows.UI.Xaml.Media.Imaging.BitmapImage";
const SOLID: &str = "Windows.UI.Xaml.Media.SolidColorBrush";

fn is_shape(ty: &str) -> bool {
    matches!(short_type(ty), "Rectangle" | "Ellipse" | "Path" | "Polygon" | "Polyline" | "Line")
}

/// Maps the cascaded declarations of one element.
pub fn map(decls: &[&Decl], ty: &str) -> (Vec<Prop>, Vec<css::Error>) {
    let shape = is_shape(ty);
    let mut out: Vec<Prop> = vec![];
    let mut errors = vec![];
    let mut paint = Paint { fill: Fill::None, blur: 0.0, saturation: 1.0, grain: 0.0 };
    let mut paint_line = None;
    let mut transform = Transform::default();
    let mut transform_line = None;
    let mut fades = Transition::default();
    for d in decls {
        let v = d.value.as_str();
        let mut set = |name: &str, value| {
            out.retain(|p| p.name != name);
            out.push(Prop { name: name.into(), value, line: d.line });
        };
        let text = |s: String| Value::Text { ty: None, text: s };
        let solid = |c: Rgba| Value::Text { ty: Some(SOLID), text: hex(c) };
        let r: Result<(), String> = (|| {
            match d.name.as_str() {
                "background" | "background-color" | "fill" => {
                    paint.fill = fill(v)?;
                    paint_line = Some(d.line);
                }
                "backdrop-filter" => {
                    (paint.blur, paint.saturation) = filters(v)?;
                    paint_line.get_or_insert(d.line);
                }
                "grain" => {
                    paint.grain = ratio(v)?.clamp(0.0, 1.0);
                    paint_line.get_or_insert(d.line);
                }
                "shadow" => set(SHADOW, Value::Depth(if v == "none" { 0.0 } else { length(v)?.max(0.0) })),
                "border" => {
                    let (mut width, mut color) = (None, None);
                    for part in css::split_top(v, ' ').into_iter().filter(|p| !p.is_empty()) {
                        match part {
                            "solid" => {}
                            "none" => width = Some(0.0),
                            _ => match length(part) {
                                Ok(n) => width = Some(n),
                                Err(_) => color = Some(parse_color(part)?),
                            },
                        }
                    }
                    let (w, b) = if shape { ("StrokeThickness", "Stroke") } else { ("BorderThickness", "BorderBrush") };
                    set(w, text(num(width.unwrap_or(1.0))));
                    if let Some(c) = color {
                        set(b, solid(c));
                    }
                }
                "border-color" => set(if shape { "Stroke" } else { "BorderBrush" }, solid(parse_color(v)?)),
                "border-width" if shape => set("StrokeThickness", text(num(length(v)?))),
                "border-width" => set("BorderThickness", text(sides(v)?)),
                "border-radius" if shape => {
                    let r = num(length(v)?);
                    set("RadiusX", text(r.clone()));
                    set("RadiusY", text(r));
                }
                "border-radius" => set("CornerRadius", text(corners(v)?)),
                "color" => set("Foreground", solid(parse_color(v)?)),
                "font-family" => set("FontFamily", text(v.replace(['"', '\''], ""))),
                "font-size" => set("FontSize", text(num(length(v)?))),
                "line-height" => {
                    let normal = v == "normal";
                    set("LineHeight", text(if normal { "0".into() } else { num(length(v)?) }));
                    // Otherwise Windows only takes it as the least a line can be.
                    set("LineStackingStrategy", text(if normal { "MaxHeight" } else { "BlockLineHeight" }.into()));
                }
                "font-weight" => set("FontWeight", text(weight(v)?.into())),
                "font-style" => set("FontStyle", text(capital(v))),
                "letter-spacing" => {
                    // XAML counts in thousandths of an em.
                    let em = match v.strip_suffix("em") {
                        Some(n) => number(n)?,
                        None => length(v)? / 14.0,
                    };
                    set("CharacterSpacing", text(format!("{}", (em * 1000.0).round())))
                }
                "text-align" => set("TextAlignment", text(capital(v))),
                "width" | "height" | "min-width" | "min-height" | "max-width" | "max-height" => {
                    let name: String = d.name.split('-').map(capital).collect();
                    let value = match v {
                        "auto" => "NaN".into(),
                        "none" => "Infinity".into(),
                        _ => num(length(v)?),
                    };
                    set(&name, text(value))
                }
                "margin" | "padding" => set(&capital(&d.name), text(sides(v)?)),
                // Followed by the tap, which draws the marks of the other windows.
                "count" => _ = count(v).ok_or_else(|| say!("“{v}”: write windows, or windows 8 for 8 at most", "“{v}”: scrivi windows, oppure windows 8 per averne al massimo 8"))?,
                "gap" => set("Spacing", text(num(length(v)?))),
                "grid-template-columns" => {
                    let n = columns(v).ok_or_else(|| say!("“{v}”: write how many columns, like repeat(4, 1fr)", "“{v}”: scrivi quante colonne, come repeat(4, 1fr)"))?;
                    set("MaximumRowsOrColumns", text(n.to_string()));
                }
                "opacity" => set("Opacity", text(num(ratio(v)?.clamp(0.0, 1.0)))),
                "visibility" => set("Visibility", text(if v == "hidden" { "Collapsed" } else { "Visible" }.into())),
                "display" => set("Visibility", text(if v == "none" { "Collapsed" } else { "Visible" }.into())),
                "scale" => {
                    let (x, y) = pair(v, ratio)?;
                    transform.scale = (x, y.unwrap_or(x));
                    transform_line.get_or_insert(d.line);
                }
                "translate" => {
                    let (x, y) = pair(v, length)?;
                    transform.translate = (x, y.unwrap_or(0.0));
                    transform_line.get_or_insert(d.line);
                }
                "rotate" => {
                    transform.rotate = angle(v)?;
                    transform_line.get_or_insert(d.line);
                }
                // Does nothing by itself.
                "transform-origin" => transform.origin = origin(v)?,
                "transition" => {
                    fades = transition(v)?;
                    transform.motion = fades.motion;
                    if fades.motion.ms > 0.0 {
                        // Without a value of its own it still has to travel back from another state's.
                        transform_line.get_or_insert(d.line);
                    }
                    for (name, motion) in [(FADE_BACKGROUND, fades.background), (FADE_OPACITY, fades.opacity)] {
                        if motion.ms > 0.0 && !(shape && name == FADE_BACKGROUND) {
                            set(name, Value::Fade(motion));
                        }
                    }
                }
                "icon" | "src" => set("Source", icon(v)?),
                "content" => set("Text", text(v.trim_matches(['"', '\'']).into())),
                n if n.starts_with(|c: char| c.is_ascii_uppercase()) => set(n, text(v.trim_matches(['"', '\'']).into())),
                n => return Err(say!("Unknown property “{n}”", "Proprietà “{n}” sconosciuta")),
            }
            Ok(())
        })();
        if let Err(message) = r {
            errors.push(css::Error { line: d.line, message });
        }
    }
    // These have to be there before what they slow down changes.
    out.sort_by_key(|p| !matches!(p.value, Value::Fade(_)));
    if let Some(line) = paint_line {
        let value = match paint.fill {
            Fill::Color(c) if !paint.uses_effects() => Value::Text { ty: Some(SOLID), text: hex(c) },
            Fill::None if !paint.uses_effects() => Value::Text { ty: Some(SOLID), text: hex([0; 4]) },
            _ => Value::Paint(paint),
        };
        out.push(Prop { name: if shape { "Fill" } else { "Background" }.into(), value, line });
    }
    if let Some(line) = transform_line {
        out.push(Prop { name: TRANSFORM.into(), value: Value::Transform(transform), line });
    }
    let find = |out: &[Prop], name: &str| out.iter().find(|p| p.name == name).cloned();
    let text = |s: &str| Value::Text { ty: None, text: s.into() };
    if short_type(ty) == "Image" {
        // Like an <img>: with one side given, the other follows the picture.
        for (one, other) in [("Width", "Height"), ("Height", "Width")] {
            if let (Some(p), None) = (find(&out, one), find(&out, other)) {
                out.push(Prop { name: other.into(), value: text("NaN"), line: p.line });
                break;
            }
        }
    }
    if let Some(p) = find(&out, "Visibility").filter(|p| p.value == text("Collapsed")) {
        // Windows shows some elements again by itself; it leaves their opacity alone.
        out.retain(|p| p.name != "Opacity");
        out.push(Prop { name: "Opacity".into(), value: text("0"), line: p.line });
    }
    (out, errors)
}

/// Windows animates the color of the dots under running apps, which covers ours. A stroke that
/// fills the dot looks the same and stays. `sides` are its width and height where the style doesn't say.
pub fn hold_indicator(props: &mut Vec<Prop>, sides: (f32, f32)) {
    if let Some(fill) = props.iter().find(|p| p.name == "Fill").cloned()
        && !props.iter().any(|p| p.name.starts_with("Stroke"))
    {
        let size = |name: &str, default| {
            let p = props.iter().find(|p| p.name == name);
            p.and_then(|p| if let Value::Text { text, .. } = &p.value { text.parse::<f32>().ok() } else { None }).unwrap_or(default)
        };
        // Half the shorter side covers all of it; much more would draw outside.
        let thickness = size("Height", sides.1).min(size("Width", sides.0)) * 0.55;
        let thickness = Value::Text { ty: None, text: thickness.to_string() };
        props.push(Prop { name: "Stroke".into(), ..fill.clone() });
        props.push(Prop { name: "StrokeThickness".into(), value: thickness, line: fill.line });
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn num(n: f32) -> String {
    format!("{n}")
}

fn number(s: &str) -> Result<f32, String> {
    s.trim().parse().ok().filter(|n: &f32| n.is_finite()).ok_or_else(|| say!("“{s}” is not a number", "“{s}” non è un numero"))
}

fn length(s: &str) -> Result<f32, String> {
    number(s.trim().trim_end_matches("px")).map_err(|_| say!("“{s}” is not a length, try 12px for example", "“{s}” non è una misura, prova per esempio 12px"))
}

fn ratio(s: &str) -> Result<f32, String> {
    match s.trim().strip_suffix('%') {
        Some(n) => Ok(number(n)? / 100.0),
        None => number(s),
    }
}

fn angle(s: &str) -> Result<f32, String> {
    let s = s.trim();
    let (n, degrees) = match (s.strip_suffix("turn"), s.strip_suffix("rad")) {
        (Some(n), _) => (n, 360.0),
        (_, Some(n)) => (n, 180.0 / std::f32::consts::PI),
        _ => (s.trim_end_matches("deg"), 1.0),
    };
    number(n).map(|n| n * degrees).map_err(|_| say!("“{s}” is not an angle, try 45deg for example", "“{s}” non è un angolo, prova per esempio 45deg"))
}

#[derive(Default)]
struct Transition {
    background: Motion,
    opacity: Motion,
    motion: Motion,
}

/// `200ms`, `background 0.2s, scale 150ms ease-out`, `none`.
fn transition(v: &str) -> Result<Transition, String> {
    let mut out = Transition::default();
    if v == "none" {
        return Ok(out);
    }
    for part in css::split_top(v, ',') {
        let (mut what, mut time, mut ease) = ("all", None, Ease::default());
        for word in css::split_top(part, ' ').into_iter().filter(|w| !w.is_empty()) {
            if let Some(points) = call(word, "cubic-bezier") {
                ease = bezier(points)?;
                continue;
            }
            let ms = word.strip_suffix("ms").map(|n| (n, 1.0)).or(word.strip_suffix('s').map(|n| (n, 1000.0)));
            let ms = ms.and_then(|(n, by)| Some(n.parse::<f32>().ok()? * by)).filter(|n| (0.0..=10_000.0).contains(n));
            match (word, ms) {
                (_, Some(_)) if time.is_some() => return Err(say!("Transitions start right away: remove the second time", "Le transizioni partono subito: togli il secondo tempo")),
                (_, Some(ms)) => time = Some(ms),
                ("linear", _) => ease = Ease::Linear,
                ("ease-in", _) => ease = Ease::In,
                ("ease" | "ease-out", _) => ease = Ease::Out,
                ("ease-in-out", _) => ease = Ease::InOut,
                ("all" | "background" | "background-color" | "opacity" | "transform" | "scale" | "translate" | "rotate", _) => what = word,
                _ => return Err(say!("“{word}” can't have a transition: use background, opacity, scale, translate or rotate", "“{word}” non può avere una transizione: usa background, opacity, scale, translate o rotate")),
            }
        }
        let motion = Motion { ms: time.ok_or_else(|| say!("The duration is missing, for example 200ms", "Manca la durata, per esempio 200ms"))?, ease };
        if matches!(what, "all" | "background" | "background-color") {
            out.background = motion;
        }
        if matches!(what, "all" | "opacity") {
            out.opacity = motion;
        }
        // The three are one value in XAML, so they move together.
        if !matches!(what, "background" | "background-color" | "opacity") {
            out.motion = motion;
        }
    }
    Ok(out)
}

/// `left top`, `50% 100%`, `bottom`. Pixels have become percentages by now.
fn origin(v: &str) -> Result<(f32, f32), String> {
    let bad = || say!("“{v}” is not a point, try left top or 50% 100% for example", "“{v}” non è un punto, prova per esempio left top oppure 50% 100%");
    let words: Vec<_> = v.split_whitespace().collect();
    let (x, y) = match words[..] {
        [y @ ("top" | "bottom")] => ("center", y),
        [x] => (x, "center"),
        [y @ ("top" | "bottom"), x] | [y, x @ ("left" | "right")] => (x, y),
        [x, y] => (x, y),
        _ => return Err(bad()),
    };
    let part = |word: &str, start: &str, end: &str| match word {
        "center" => Ok(0.5),
        w if w == start => Ok(0.0),
        w if w == end => Ok(1.0),
        w => w.strip_suffix('%').and_then(|n| number(n).ok()).map(|n| n / 100.0).or((w == "0").then_some(0.0)).ok_or_else(bad),
    };
    Ok((part(x, "left", "right")?, part(y, "top", "bottom")?))
}

/// Whether a background leaves nothing to see.
pub fn is_clear(background: &str) -> bool {
    matches!(fill(background), Ok(Fill::None | Fill::Color([_, _, _, 0])))
}

fn bezier(points: &str) -> Result<Ease, String> {
    let n = points.split(',').map(number).collect::<Result<Vec<_>, _>>()?;
    let n: [f32; 4] = n.try_into().map_err(|_| say!("cubic-bezier takes four numbers, for example cubic-bezier(0.3, 1.5, 0.6, 1)", "cubic-bezier vuole quattro numeri, per esempio cubic-bezier(0.3, 1.5, 0.6, 1)"))?;
    if [n[0], n[2]].iter().any(|x| !(0.0..=1.0).contains(x)) || [n[1], n[3]].iter().any(|y| y.abs() > 5.0) {
        return Err(say!("In cubic-bezier the first and third numbers go from 0 to 1", "In cubic-bezier il primo e il terzo numero vanno da 0 a 1"));
    }
    Ok(Ease::Bezier(n))
}

fn pair(s: &str, f: fn(&str) -> Result<f32, String>) -> Result<(f32, Option<f32>), String> {
    let mut parts = s.split_whitespace();
    let x = f(parts.next().unwrap_or(""))?;
    Ok((x, parts.next().map(f).transpose()?))
}

fn four(v: &str) -> Result<[f32; 4], String> {
    let n = v.split_whitespace().map(length).collect::<Result<Vec<_>, _>>()?;
    match n[..] {
        [a] => Ok([a; 4]),
        [a, b] => Ok([a, b, a, b]),
        [a, b, c] => Ok([a, b, c, b]),
        [a, b, c, d] => Ok([a, b, c, d]),
        _ => Err(say!("“{v}”: one to four lengths are needed", "“{v}”: servono da una a quattro misure")),
    }
}

/// How many columns, all as wide as each other: `repeat(4, 1fr)` or `1fr 1fr`.
pub fn columns(v: &str) -> Option<usize> {
    let n = match v.trim().strip_prefix("repeat(").and_then(|v| v.strip_suffix(')')) {
        Some(inside) => {
            let (n, each) = inside.split_once(',')?;
            (each.trim() == "1fr").then(|| n.trim().parse().ok())??
        }
        None => v.split_whitespace().all(|w| w == "1fr").then(|| v.split_whitespace().count())?,
    };
    (n > 0).then_some(n)
}

/// How tall the Start menu is with these values of the style: `content` is what it holds, `usual` what Windows would
/// choose and `room` what there is on the screen. Never so small that nobody could use it.
pub fn menu_height(content: f32, usual: f32, room: f32, height: Option<&str>, min: Option<&str>, max: Option<&str>) -> f32 {
    let px = |v: Option<&str>| v.and_then(|v| length(v).ok());
    let wanted = match height {
        Some("fit-content" | "max-content" | "min-content") => content,
        v => px(v).unwrap_or(usual),
    };
    wanted.min(px(max).unwrap_or(f32::INFINITY)).max(px(min).unwrap_or(0.0)).max(200.0).min(room)
}

/// How many marks an open app gets at most: one, or with `windows` one for each of its windows.
pub fn count(v: &str) -> Option<usize> {
    let mut words = v.split_whitespace();
    let most = match (words.next()?, words.next()) {
        ("1" | "none", None) => 1,
        ("windows", None) => 5,
        ("windows", Some(n)) => n.parse().ok()?,
        _ => return None,
    };
    (words.next().is_none() && (1..=12).contains(&most)).then_some(most)
}

/// The number of windows in the name Windows gives to a button: “Chrome - 2 finestre in esecuzione”.
pub fn windows_in(title: &str) -> usize {
    // The name of the app can have numbers of its own, the count comes last.
    let Some((_, last)) = title.rsplit_once(" - ") else { return 1 };
    let digits: String = last.chars().skip_while(|c| !c.is_ascii_digit()).take_while(char::is_ascii_digit).collect();
    digits.parse().unwrap_or(1)
}

/// The sides of a `margin` or `padding` in pixels: top, right, bottom, left.
pub fn edges(v: &str) -> Option<[f32; 4]> {
    four(v).ok()
}

/// CSS goes top, right, bottom, left; XAML goes left, top, right, bottom.
fn sides(v: &str) -> Result<String, String> {
    let [t, r, b, l] = four(v)?;
    Ok(format!("{l},{t},{r},{b}"))
}

/// Both go clockwise from the top left.
fn corners(v: &str) -> Result<String, String> {
    let c = four(v)?;
    if c.iter().any(|n| *n < 0.0) {
        return Err(say!("“border-radius” can't be negative", "“border-radius” non può essere negativo"));
    }
    Ok(format!("{},{},{},{}", c[0], c[1], c[2], c[3]))
}

fn weight(v: &str) -> Result<&'static str, String> {
    Ok(match v {
        "100" => "Thin",
        "200" => "ExtraLight",
        "300" => "Light",
        "400" | "normal" => "Normal",
        "500" => "Medium",
        "600" => "SemiBold",
        "700" | "bold" => "Bold",
        "800" => "ExtraBold",
        "900" => "Black",
        _ => return Err(say!("“{v}” is not a valid weight, use 100 to 900", "“{v}” non è un peso valido, usa da 100 a 900")),
    })
}

fn call<'a>(v: &'a str, name: &str) -> Option<&'a str> {
    v.trim().strip_prefix(name)?.strip_prefix('(')?.strip_suffix(')')
}

fn url(v: &str) -> Result<String, String> {
    let raw = call(v, "url").ok_or_else(|| say!("“{v}”: write it as url(\"C:/icons/app.png\")", "“{v}”: usa la forma url(\"C:/icons/app.png\")"))?;
    let raw = raw.trim().trim_matches(['"', '\'']).replace('\\', "/");
    Ok(if raw.contains("://") || raw.starts_with("ms-") { raw } else { format!("file:///{raw}") })
}

/// `url("C:/icons/app.png")` or `symbol(lens, #ffffff)`.
fn icon(v: &str) -> Result<Value, String> {
    if let Some(args) = call(v, "symbol") {
        let (name, color) = args.split_once(',').ok_or_else(|| say!("Write a name and a color, for example symbol(lens, #ffffff)", "Scrivi nome e colore, per esempio symbol(lens, #ffffff)"))?;
        let name = name.trim();
        return symbols::svg(name, parse_color(color)?).map(Value::Svg).ok_or_else(|| say!("There is no symbol “{name}”", "Il simbolo “{name}” non esiste"));
    }
    match local_file(v).filter(|p| is_svg(p)) {
        Some(path) => Ok(Value::Svg(path)),
        None => Ok(Value::Text { ty: Some(BITMAP), text: url(v)? }),
    }
}

fn is_svg(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".svg")
}

/// The file a `url(…)` stands for, if it is on this computer.
pub fn local_file(v: &str) -> Option<String> {
    url(v).ok()?.strip_prefix("file:///").map(Into::into)
}

fn fill(v: &str) -> Result<Fill, String> {
    if v == "none" {
        return Ok(Fill::None);
    }
    if v.starts_with("url(") {
        let file = url(v)?;
        return if is_svg(&file) { Err(say!("An SVG can't be a background: use a PNG or a JPG", "Un SVG non può fare da sfondo: usa un PNG o un JPG")) } else { Ok(Fill::Image(file)) };
    }
    let Some(args) = call(v, "linear-gradient") else { return Ok(Fill::Color(parse_color(v)?)) };
    let mut parts = css::split_top(args, ',');
    let direction = match parts[0] {
        "to top" => Some(0.0),
        "to right" => Some(90.0),
        "to bottom" => Some(180.0),
        "to left" => Some(270.0),
        p if p.ends_with("deg") => Some(angle(p)?),
        _ => None,
    };
    if direction.is_some() {
        parts.remove(0);
    }
    if parts.len() < 2 {
        return Err(say!("A gradient needs at least two colors", "Una sfumatura ha bisogno di almeno due colori"));
    }
    let last = (parts.len() - 1) as f32;
    let stops = parts
        .iter()
        .enumerate()
        .map(|(i, p)| match p.rsplit_once(' ') {
            Some((c, at)) if at.ends_with('%') => Ok((ratio(at)?, parse_color(c)?)),
            _ => Ok((i as f32 / last, parse_color(p)?)),
        })
        .collect::<Result<_, String>>()?;
    Ok(Fill::Gradient(direction.unwrap_or(180.0), stops))
}

fn filters(v: &str) -> Result<(f32, f32), String> {
    let (mut blur, mut saturation) = (0.0, 1.0);
    if v != "none" {
        for f in css::split_top(v, ' ').into_iter().filter(|f| !f.is_empty()) {
            if let Some(n) = call(f, "blur") {
                blur = length(n)?.clamp(0.0, 250.0);
            } else if let Some(n) = call(f, "saturate") {
                saturation = ratio(n)?.clamp(0.0, 2.0);
            } else {
                return Err(say!("“{f}” isn't supported here, use blur() or saturate()", "“{f}” qui non è supportato, usa blur() o saturate()"));
            }
        }
    }
    Ok((blur, saturation))
}

/// `#AARRGGBB`, the way XAML writes it.
fn hex([r, g, b, a]: Rgba) -> String {
    format!("#{a:02X}{r:02X}{g:02X}{b:02X}")
}

pub fn parse_color(v: &str) -> Result<Rgba, String> {
    let bad = || say!("“{v}” is not a color", "“{v}” non è un colore");
    let t = v.trim().to_ascii_lowercase();
    if let Some(h) = t.strip_prefix('#') {
        let d = h.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect::<Option<Vec<_>>>().ok_or_else(bad)?;
        return match d[..] {
            [r, g, b] => Ok([r * 17, g * 17, b * 17, 255]),
            [r, g, b, a] => Ok([r * 17, g * 17, b * 17, a * 17]),
            [r, r2, g, g2, b, b2] => Ok([r * 16 + r2, g * 16 + g2, b * 16 + b2, 255]),
            [r, r2, g, g2, b, b2, a, a2] => Ok([r * 16 + r2, g * 16 + g2, b * 16 + b2, a * 16 + a2]),
            _ => Err(bad()),
        };
    }
    let byte = |n: f32| n.round().clamp(0.0, 255.0) as u8;
    let args = |s: &str| -> Vec<String> {
        s.split([',', '/', ' ']).filter(|p| !p.is_empty()).map(String::from).collect()
    };
    if let Some(a) = call(&t, "rgba").or_else(|| call(&t, "rgb")).map(args) {
        if a.len() != 3 && a.len() != 4 {
            return Err(bad());
        }
        let part = |s: &String| if s.ends_with('%') { ratio(s).map(|n| n * 255.0) } else { number(s) };
        let alpha = a.get(3).map_or(Ok(1.0), |s| ratio(s))?;
        return Ok([byte(part(&a[0])?), byte(part(&a[1])?), byte(part(&a[2])?), byte(alpha * 255.0)]);
    }
    if let Some(a) = call(&t, "hsla").or_else(|| call(&t, "hsl")).map(args) {
        if a.len() != 3 && a.len() != 4 {
            return Err(bad());
        }
        let (h, s, l) = (angle(&a[0])?.rem_euclid(360.0) / 30.0, ratio(&a[1])?, ratio(&a[2])?);
        let f = |n: f32| {
            let k = (n + h) % 12.0;
            byte(255.0 * (l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)))
        };
        let alpha = a.get(3).map_or(Ok(1.0), |s| ratio(s))?;
        return Ok([f(0.0), f(8.0), f(4.0), byte(alpha * 255.0)]);
    }
    if t == "transparent" {
        return Ok([0; 4]);
    }
    let i = NAMES.binary_search_by_key(&t.as_str(), |(n, _)| n).map_err(|_| bad())?;
    let [r, g, b] = NAMES[i].1;
    Ok([r, g, b, 255])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(css: &str, ty: &str) -> (Vec<Prop>, Vec<css::Error>) {
        let s = css::parse(&format!("* {{ {css} }}"));
        assert_eq!(s.errors, []);
        map(&s.rules[0].decls.iter().collect::<Vec<_>>(), ty)
    }
    fn texts(css: &str, ty: &str) -> Vec<(String, String)> {
        let (p, e) = one(css, ty);
        assert_eq!(e, [], "{css}");
        p.into_iter()
            .map(|p| match p.value {
                Value::Text { text, .. } => (p.name, text),
                v => (p.name, format!("{v:?}")),
            })
            .collect()
    }
    fn t(a: &str, b: &str) -> (String, String) {
        (a.into(), b.into())
    }

    #[test]
    fn colors() {
        assert_eq!(parse_color("#0f08").unwrap(), [0, 255, 0, 136]);
        assert_eq!(parse_color("rgb(255 0 0 / 50%)").unwrap(), [255, 0, 0, 128]);
        assert_eq!(parse_color("rgba(1, 2, 3, .5)").unwrap(), [1, 2, 3, 128]);
        assert_eq!(parse_color("hsl(120, 100%, 50%)").unwrap(), [0, 255, 0, 255]);
        assert_eq!(parse_color("Lime").unwrap(), [0, 255, 0, 255]);
        assert!(NAMES.is_sorted_by_key(|(n, _)| n));
        for bad in ["#12", "rgb(1,2)", "nope", "#ggg", "", "#è"] {
            assert!(parse_color(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn boxes_follow_xaml_order() {
        assert_eq!(texts("margin: 1px 2px 3px 4px", "Grid"), [t("Margin", "4,1,2,3")]);
        assert_eq!(texts("padding: 1px 2px", "Grid"), [t("Padding", "2,1,2,1")]);
        assert_eq!(texts("border-radius: 1px 2px 3px 4px", "Grid"), [t("CornerRadius", "1,2,3,4")]);
    }

    #[test]
    fn shadows() {
        let depth = |css| one(css, "Border").0.pop().map(|p| (p.name, p.value));
        assert_eq!(depth("shadow: 48px"), Some((SHADOW.into(), Value::Depth(48.0))));
        assert_eq!(depth("shadow: none"), Some((SHADOW.into(), Value::Depth(0.0))));
        assert_eq!(depth("shadow: big"), None);
    }

    #[test]
    fn shapes_use_their_own_properties() {
        let shape = "Windows.UI.Xaml.Shapes.Rectangle";
        assert_eq!(texts("background: red", shape), [t("Fill", "#FFFF0000")]);
        assert_eq!(texts("border: 2px solid rgb(0, 0, 0)", shape), [t("StrokeThickness", "2"), t("Stroke", "#FF000000")]);
        assert_eq!(texts("border: 2px solid rgb(0, 0, 0)", "Grid"), [t("BorderThickness", "2"), t("BorderBrush", "#FF000000")]);
    }

    #[test]
    fn indicators_hold_their_color() {
        let (mut p, _) = one("width: 20px; height: 5px; background: red", "Rectangle");
        hold_indicator(&mut p, (6.0, 3.0));
        let names: Vec<_> = p.iter().map(|p| &*p.name).collect();
        assert_eq!(names, ["Width", "Height", "Fill", "Stroke", "StrokeThickness"]);
        assert_eq!(p[4].value, Value::Text { ty: None, text: "2.75".into() });
    }

    #[test]
    fn one_mark_for_each_window() {
        assert_eq!(["1", "none", "windows", "windows 8", "windows 0", "windows 99", "2", "windows 3 4"].map(count), [Some(1), Some(1), Some(5), Some(8), None, None, None, None]);
        let names = ["Chrome - 2 finestre in esecuzione", "Foo 7 - bar - 12 running windows", "Studio 2026 bloccato", "Edge - 3 个运行窗口", "A - in esecuzione"];
        assert_eq!(names.map(windows_in), [2, 12, 1, 3, 1]);
    }

    #[test]
    fn a_menu_as_tall_as_what_it_holds() {
        let fit = |height, min, max| menu_height(700.0, 866.0, 1300.0, height, min, max);
        assert_eq!(fit(Some("fit-content"), None, None), 700.0);
        assert_eq!(fit(Some("fit-content"), Some("800px"), None), 800.0);
        assert_eq!(fit(Some("fit-content"), None, Some("500px")), 500.0);
        // As in CSS, the least wins over the most.
        assert_eq!(fit(Some("fit-content"), Some("600px"), Some("500px")), 600.0);
        assert_eq!(fit(None, None, Some("500px")), 500.0);
        assert_eq!(fit(Some("4000px"), None, Some("none")), 1300.0);
        assert_eq!(fit(Some("auto"), None, None), 866.0);
        assert_eq!(fit(Some("10px"), None, None), 200.0);
    }

    #[test]
    fn equal_columns() {
        assert_eq!(["repeat(4, 1fr)", "repeat(3,1fr)", "1fr 1fr"].map(columns), [Some(4), Some(3), Some(2)]);
        assert_eq!(["", "none", "repeat(0, 1fr)", "repeat(2, 80px)", "1fr 2fr", "4"].map(columns), [None; 6]);
    }

    #[test]
    fn line_heights() {
        let of = |v: &str| one(&format!("line-height: {v}"), "TextBlock").0.into_iter().map(|p| (p.name, p.value)).collect::<Vec<_>>();
        let text = |s: &str| Value::Text { ty: None, text: s.into() };
        assert_eq!(of("18px"), [("LineHeight".into(), text("18")), ("LineStackingStrategy".into(), text("BlockLineHeight"))]);
        assert_eq!(of("normal")[0].1, text("0"));
    }

    #[test]
    fn transforms_are_one_value() {
        let (p, _) = one("scale: 1.2; rotate: 5deg; translate: 0px -2px", "Grid");
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].value, Value::Transform(Transform { scale: (1.2, 1.2), translate: (0.0, -2.0), rotate: 5.0, ..Transform::default() }));
    }

    #[test]
    fn transitions() {
        let names = |css, ty| one(css, ty).0.into_iter().map(|p| p.name).collect::<Vec<_>>();
        assert_eq!(names("background: red; transition: 200ms", "Border"), [FADE_BACKGROUND, FADE_OPACITY, "Background", TRANSFORM]);
        assert_eq!(names("transition: opacity .2s", "Rectangle"), [FADE_OPACITY]);
        assert_eq!(one("transition: background 0.15s", "Border").0[0].value, Value::Fade(Motion { ms: 150.0, ease: Ease::Out }));
        let (p, e) = one("scale: 1.1; transition: scale 0.1s linear, opacity 0s", "Border");
        let Value::Transform(t) = &p[0].value else { panic!() };
        assert!(e.is_empty() && p.len() == 1 && t.motion == Motion { ms: 100.0, ease: Ease::Linear } && t.scale.0 == 1.1);
        assert!(names("transition: none", "Border").is_empty());
        let (p, e) = one("scale: 1; transition: scale 0.2s cubic-bezier(0.34, 1.56, 0.64, 1), opacity 1s", "Border");
        let Some(Value::Transform(t)) = p.iter().find(|p| p.name == TRANSFORM).map(|p| &p.value) else { panic!() };
        assert!(e.is_empty() && t.motion == Motion { ms: 200.0, ease: Ease::Bezier([0.34, 1.56, 0.64, 1.0]) });
        assert!(t.motion.ease.at(0.0).abs() < 0.01 && (t.motion.ease.at(1.0) - 1.0).abs() < 0.01 && t.motion.ease.at(0.6) > 1.02);
        assert!((Ease::Bezier([0.3, 0.3, 0.7, 0.7]).at(0.4) - 0.4).abs() < 0.01);
        let at = |v: &str| {
            let (p, e) = one(&format!("scale: 2; transform-origin: {v}"), "Border");
            let Some(Value::Transform(t)) = p.iter().find(|p| p.name == TRANSFORM).map(|p| &p.value) else { panic!() };
            (t.origin, e.len())
        };
        assert_eq!(at("left"), ((0.0, 0.5), 0));
        assert_eq!(at("bottom right"), ((1.0, 1.0), 0));
        assert_eq!(at("top 25%"), ((0.25, 0.0), 0));
        assert_eq!(at("0 100%"), ((0.0, 1.0), 0));
        assert_eq!(at("left left").1 + at("1 2 3").1 + at("no").1, 3);
        assert!(is_clear("none") && is_clear("transparent") && is_clear("#ffffff00") && !is_clear("#ffffff01") && !is_clear("x"));
        for bad in ["fast", "scale", "width 1s", "1s 1s", "-1s", "1s cubic-bezier(1, 2)", "1s cubic-bezier(2, 0, 0, 1)"] {
            assert_eq!(one(&format!("transition: {bad}"), "Border").1.len(), 1, "{bad}");
        }
    }

    #[test]
    fn images_keep_their_shape_and_hidden_means_hidden() {
        assert_eq!(texts("width: 30px", "Image"), [t("Width", "30"), t("Height", "NaN")]);
        assert_eq!(texts("width: 30px; height: 20px", "Image"), [t("Width", "30"), t("Height", "20")]);
        assert_eq!(texts("opacity: .5; display: none", "Image"), [t("Visibility", "Collapsed"), t("Opacity", "0")]);
    }

    #[test]
    fn effects_make_a_paint() {
        let (p, _) = one("backdrop-filter: blur(20px) saturate(140%); background: #0008; grain: .1", "Grid");
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].value, Value::Paint(Paint { fill: Fill::Color([0, 0, 0, 136]), blur: 20.0, saturation: 1.4, grain: 0.1 }));
    }

    #[test]
    fn gradients() {
        let (p, e) = one("background: linear-gradient(to right, rgb(1, 2, 3) 20%, #fff)", "Grid");
        assert_eq!(e, []);
        let Value::Paint(p) = &p[0].value else { panic!() };
        assert_eq!(p.fill, Fill::Gradient(90.0, vec![(0.2, [1, 2, 3, 255]), (1.0, [255; 4])]));
    }

    #[test]
    fn urls_and_raw_xaml() {
        assert_eq!(texts(r#"icon: url("C:\a b.png")"#, "Image"), [t("Source", "file:///C:/a b.png")]);
        assert_eq!(texts("HorizontalAlignment: Center", "Grid"), [t("HorizontalAlignment", "Center")]);
    }

    #[test]
    fn icons_can_be_drawings() {
        let value = |css| one(css, "Image").0.remove(0).value;
        assert_eq!(value(r#"icon: url("C:\a.SVG")"#), Value::Svg("C:/a.SVG".into()));
        assert!(matches!(value("icon: symbol(lens, rgb(1, 2, 3))"), Value::Svg(s) if s.starts_with("<svg") && s.contains("#010203")));
        for bad in ["icon: symbol(lens)", "icon: symbol(nope, #fff)", "icon: symbol(lens, nope)", "background: url(a.svg)"] {
            assert_eq!(one(bad, "Image").1.len(), 1, "{bad}");
        }
    }

    #[test]
    fn mistakes_are_reported_and_the_rest_still_applies() {
        let (p, e) = one("width: big; height: 3px; foo: 1; border-radius: -1px", "Grid");
        assert_eq!(p.len(), 1);
        assert_eq!(e.len(), 3);
    }
}
