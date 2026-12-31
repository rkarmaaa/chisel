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
        // A page can't read files, so this only marks the place.
        Fill::Image(_) => "repeating-linear-gradient(45deg, #8884 0 6px, #8882 6px 12px)".into(),
    }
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
    } else if s.type_of(h) == "Image" {
        j["image"] = json!(true);
    }
    let back = match s.applied(h, "Background").or_else(|| s.applied(h, "Fill")) {
        Some(Value::Paint(p)) => Some(paint(p)),
        _ => back.and_then(brush),
    };
    if let Some(b) = back.filter(|b| !b.ends_with("00") || b.len() != 9) {
        j["back"] = json!(b);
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
