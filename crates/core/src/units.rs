//! Lengths relative to something, such as `80%` or `2em`, turned into pixels.

use crate::css::Sheet;

/// Windows' own text size, which `em` and `rem` stand for.
const TEXT: f32 = 14.0;

/// What the units are relative to, as (width, height).
#[derive(Debug, Clone, Copy, Default)]
pub struct Sizes {
    pub own: (f32, f32),
    pub parent: (f32, f32),
    /// The whole taskbar or Start menu window.
    pub view: (f32, f32),
}

fn takes_lengths(name: &str) -> bool {
    matches!(
        name,
        "width" | "height" | "min-width" | "min-height" | "max-width" | "max-height" | "margin" | "padding" | "translate" | "gap"
            | "border-width" | "border-radius" | "font-size"
    )
}

fn split(token: &str) -> Option<(f32, &str)> {
    let at = token.find(|c: char| !matches!(c, '0'..='9' | '.' | '-' | '+')).unwrap_or(token.len());
    Some((token[..at].parse().ok()?, &token[at..]))
}

/// Whether a value is relative to the element itself, not to the one around it.
pub fn of_itself(name: &str) -> bool {
    matches!(name, "translate" | "border-radius" | "transform-origin")
}

/// Whether a value needs `Sizes` to be known.
pub fn needs_sizes(name: &str, value: &str) -> bool {
    if name == "transform-origin" {
        return value.split_whitespace().filter_map(split).any(|(_, unit)| unit == "px");
    }
    takes_lengths(name)
        && value.split_whitespace().filter_map(split).any(|(_, unit)| unit.ends_with(['w', 'h']) || unit == "%" && name != "font-size")
}

pub fn sheet_needs_sizes(sheet: &Sheet) -> bool {
    sheet.rules.iter().flat_map(|r| &r.decls).any(|d| needs_sizes(&d.name, &d.value))
}

/// Rewrites a value in pixels. What it doesn't know stays, for the parser to complain about.
pub fn to_pixels(name: &str, value: &str, sizes: &Sizes) -> String {
    if name == "transform-origin" {
        return origin(value, sizes.own);
    }
    if !takes_lengths(name) {
        return value.into();
    }
    let one = |(i, token): (usize, &str)| {
        let Some((n, unit)) = split(token) else { return token.to_string() };
        let whole = match unit {
            "em" | "rem" => TEXT * 100.0,
            "vw" | "svw" | "lvw" | "dvw" => sizes.view.0,
            "vh" | "svh" | "lvh" | "dvh" => sizes.view.1,
            "%" => match name {
                "font-size" => TEXT,
                "border-radius" => sizes.own.0.min(sizes.own.1),
                "translate" if i == 1 => sizes.own.1,
                "translate" => sizes.own.0,
                _ if name.ends_with("height") => sizes.parent.1,
                // As in CSS, margins count from the width on every side.
                _ => sizes.parent.0,
            },
            _ => return token.to_string(),
        };
        format!("{}px", (n * whole / 100.0 * 100.0).round() / 100.0)
    };
    value.split_whitespace().enumerate().map(one).collect::<Vec<_>>().join(" ")
}

/// `1.4`, `140%` and `1.4em` are all relative to the text itself, whose size is `font`.
pub fn line_height(value: &str, font: f32) -> String {
    match split(value.trim()) {
        Some((n, "" | "em")) => format!("{}px", (n * font * 100.0).round() / 100.0),
        Some((n, "%")) => format!("{}px", (n * font).round() / 100.0),
        _ => value.into(),
    }
}

/// XAML wants this one as a part of the element, so here pixels become percentages.
fn origin(value: &str, own: (f32, f32)) -> String {
    let words: Vec<_> = value.split_whitespace().collect();
    let turned = matches!(words.first(), Some(&("top" | "bottom")));
    let one = |(i, token): (usize, &&str)| match split(token) {
        Some((n, "px")) => {
            let side = if (i == 1) != turned { own.1 } else { own.0 };
            if side > 0.0 { format!("{}%", n / side * 100.0) } else { "50%".into() }
        }
        _ => token.to_string(),
    };
    words.iter().enumerate().map(one).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_lengths() {
        let s = Sizes { own: (40.0, 20.0), parent: (200.0, 48.0), view: (2560.0, 48.0) };
        let px = |name, value| to_pixels(name, value, &s);
        assert_eq!(px("width", "80%"), "160px");
        assert_eq!(px("height", "50%"), "24px");
        assert_eq!(px("width", "50vw"), "1280px");
        assert_eq!(px("translate", "50% -50%"), "20px -10px");
        assert_eq!(px("margin", "4px 1em auto"), "4px 14px auto");
        assert_eq!(px("border-radius", "50%"), "10px");
        assert_eq!(px("opacity", "50%"), "50%");
        assert_eq!(px("transform-origin", "10px 5px"), "25% 25%");
        assert_eq!(px("transform-origin", "top 10px"), "top 25%");
        assert_eq!(["1.5", "150%", "1.5em", "18px", "normal"].map(|v| line_height(v, 12.0)), ["18px", "18px", "18px", "18px", "normal"]);
        assert!(needs_sizes("transform-origin", "0 4px") && !needs_sizes("transform-origin", "left 20%"));
        assert!(needs_sizes("width", "80%") && needs_sizes("margin", "0 2vw"));
        assert!(!needs_sizes("width", "2em") && !needs_sizes("opacity", "50%") && !needs_sizes("font-size", "120%"));
    }
}
