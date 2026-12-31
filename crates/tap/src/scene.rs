//! What an element tree looks like, for the editor to draw. The Start menu closes as soon as the
//! editor gets a click, and Windows doesn't redraw it until it opens again, but its elements go on
//! existing with the sizes, colors and texts they will have.

use crate::bindings::*;
use crate::engine::State;
use chisel_core::map::{Fill, Paint, Value};
use serde_json::{Value as Json, json};
use windows_core::Interface;

type Handle = InstanceHandle;

fn hex(c: [u8; 4]) -> String {
    let [r, g, b, a] = c;
    format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
}

fn color(c: Color, opacity: f64) -> String {
    hex([c.r, c.g, c.b, (f64::from(c.a) * opacity).round() as u8])
}

fn brush(b: Brush) -> Option<String> {
    let opacity = b.Opacity().ok()?;
    if let Ok(solid) = b.cast::<SolidColorBrush>() {
        return Some(color(solid.Color().ok()?, opacity));
    }
    // Acrylic and the like: the color they fall back to is the nearest a page can get.
    Some(color(b.cast::<XamlCompositionBrushBase>().ok()?.FallbackColor().ok()?, opacity))
}

fn paint(p: &Paint) -> String {
    match &p.fill {
        Fill::None => "transparent".into(),
        Fill::Color(c) => hex(*c),
        Fill::Gradient(angle, stops) => {
            let stops: Vec<_> = stops.iter().map(|(at, c)| format!("{} {}%", hex(*c), at * 100.0)).collect();
            format!("linear-gradient({angle}deg, {})", stops.join(", "))
        }
        // The editor knows how to ask for the file.
        Fill::Image(url) => url.clone(),
    }
}

/// The program or file an icon stands for, by the name or the path that Windows gives to what is around it.
fn stands_for(s: &State, h: Handle) -> Option<String> {
    // Recommended files and apps carry their path, or the app's id, in a name: “W~C:\\…”.
    let around: Vec<_> = std::iter::once(h).chain(s.ancestors(h).take(12)).collect();
    if let Some(id) = around.iter().find_map(|a| s.name_of(*a).strip_prefix("W~")) {
        return Some(id.into());
    }
    let title = around.iter().find_map(|a| s.title(*a))?;
    // In a group, the group's name follows.
    let in_group = around.iter().any(|a| s.type_of(*a) == "Button" && s.name_of(*a) == LOGO);
    Some(title.rsplit_once(", ").filter(|_| in_group).map_or(title.as_str(), |t| t.0).into())
}

const LOGO: &str = "LogoContainer";

/// The file a picture is read from, if it is one.
fn file_of(image: &IImage) -> Option<String> {
    let source = image.Source().ok()?;
    let uri = source.cast::<BitmapImage>().ok()?.UriSource().ok()?;
    uri.AbsoluteUri().ok().map(|u| u.to_string()).filter(|u| u.starts_with("file:///"))
}

fn holds_image(inside: &[Json]) -> bool {
    inside.iter().any(|j| j.get("image").is_some() || j["c"].as_array().is_some_and(|c| holds_image(c)))
}

/// An element and what is in it. Those that draw nothing are left to their parents.
pub fn describe(s: &State, h: Handle, out: &mut Vec<Json>) {
    let Some(e) = s.element::<UIElement>(h) else {
        return s.children(h).iter().for_each(|c| describe(s, *c, out));
    };
    let opacity = e.Opacity().unwrap_or(1.0);
    if s.name_of(h) == crate::picker::COVER || e.Visibility() != Ok(Visibility::Visible) || opacity == 0.0 {
        return;
    }
    let Some(r) = s.bounds(h) else { return };
    let mut j = json!({});
    let mut inside = vec![];
    s.children(h).iter().for_each(|c| describe(s, *c, &mut inside));

    let mut edge = |b: Option<Brush>, t: Option<Thickness>| {
        let t = t.map(|t| [t.top, t.right, t.bottom, t.left]).filter(|t| t.iter().any(|w| *w > 0.0));
        if let (Some(c), Some(t)) = (b.and_then(brush), t) {
            j["edge"] = json!([c, t]);
        }
    };
    let (mut back, mut round) = (None, None);
    if let Some(b) = s.element::<IBorder>(h) {
        (back, round) = (b.Background().ok(), b.CornerRadius().ok());
        edge(b.BorderBrush().ok(), b.BorderThickness().ok());
    } else if let Some(b) = s.element::<IContentPresenter4>(h) {
        (back, round) = (b.Background().ok(), b.CornerRadius().ok());
        edge(b.BorderBrush().ok(), b.BorderThickness().ok());
    } else if let Some(p) = s.element::<IPanel>(h) {
        back = p.Background().ok();
        if let Some(g) = s.element::<IGrid2>(h) {
            round = g.CornerRadius().ok();
            edge(g.BorderBrush().ok(), g.BorderThickness().ok());
        }
    } else if let Some(shape) = s.element::<IShape>(h) {
        back = shape.Fill().ok();
        if s.type_of(h) == "Ellipse" {
            // The picture of the account, which stays in Windows.
            if back.as_ref().is_some_and(|b| b.cast::<SolidColorBrush>().is_err()) {
                j["image"] = json!({ "person": true });
            }
            round = Some(CornerRadius { top_left: 999.0, top_right: 999.0, bottom_right: 999.0, bottom_left: 999.0 });
        }
    } else if let Some(t) = s.element::<ITextBlock>(h) {
        let text = t.Text().map(|t| t.to_string()).unwrap_or_default();
        if !text.trim().is_empty() {
            let align = t.TextAlignment().map_or(1, |a| a.0);
            let ink = t.Foreground().ok().and_then(brush);
            j["text"] = json!({ "s": text, "size": t.FontSize().unwrap_or(14.0), "weight": t.FontWeight().map_or(400, |w| w.weight), "align": align,
                "font": t.FontFamily().and_then(|f| f.Source()).unwrap_or_default().to_string(), "ink": ink });
        }
    } else if let Some(image) = s.element::<IImage>(h) {
        j["image"] = match s.applied(h, "Source") {
            Some(Value::Svg(svg)) if svg.starts_with('<') => json!({ "svg": svg }),
            Some(Value::Svg(path)) => json!({ "file": format!("file:///{path}") }),
            _ => match file_of(&image) {
                Some(file) => json!({ "file": file }),
                None => json!({ "app": stands_for(s, h) }),
            },
        };
    }
    // These icons are drawn without an Image.
    if s.name_of(h) == LOGO && !holds_image(&inside) {
        j["image"] = json!({ "app": stands_for(s, h) });
    }
    if s.name_of(h) == crate::engine::SEARCH_AREA {
        j["area"] = json!(true);
    }
    let own = s.applied(h, "Background").or_else(|| s.applied(h, "Fill"));
    if let Some(Value::Paint(p)) = own {
        j["glass"] = json!({ "blur": p.blur, "saturation": p.saturation, "grain": p.grain });
    } else if back.as_ref().is_some_and(|b| b.cast::<XamlCompositionBrushBase>().is_ok()) {
        j["acrylic"] = json!(true);
    }
    let back = match own {
        Some(Value::Paint(p)) => Some(paint(p)),
        _ => back.and_then(brush),
    };
    if let Some(b) = back.filter(|b| !b.ends_with("00") || b.len() != 9) {
        j["back"] = json!(b);
    }
    // The shadow of the menu belongs to a box that shows nothing else.
    let casts = if s.name_of(h) == "AcrylicBorder" { s.named("StartDropShadow") } else { Some(h) };
    if let Some((_, at)) = casts.and_then(|h| s.shadow_of(h)).filter(|(_, at)| at.z > 0.0) {
        j["shadow"] = json!(at.z);
    }
    let draws = j.as_object().is_some_and(|o| !o.is_empty());
    let clips = s.type_of(h) == "ScrollContentPresenter";
    if !draws && !clips && opacity == 1.0 {
        return out.append(&mut inside);
    }
    if r.width < 1.0 || r.height < 1.0 {
        return;
    }
    if let Some(c) = round.map(|c| [c.top_left, c.top_right, c.bottom_right, c.bottom_left]).filter(|c| c.iter().any(|c| *c > 0.0)) {
        j["round"] = json!(c);
    }
    if clips {
        j["clip"] = json!(true);
    }
    if opacity < 1.0 {
        j["opacity"] = json!(opacity);
    }
    j["h"] = json!(h.to_string());
    j["r"] = json!([r.x, r.y, r.width, r.height]);
    if !inside.is_empty() {
        j["c"] = json!(inside);
    }
    out.push(j);
}
