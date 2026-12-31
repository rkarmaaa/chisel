//! Icons that need no file. They are drawn as SVG, so they stay sharp and take any color.

use crate::map::Rgba;

/// The editor's own list, so that what it shows is what Windows gets.
const LIST: &str = include_str!("../../../ui/symbols.js");

fn all() -> impl Iterator<Item = (&'static str, &'static str)> {
    LIST.lines().filter_map(|l| {
        let (name, rest) = l.strip_prefix("  ")?.split_once(": ['")?;
        let (_, shape) = rest.split_once("', '")?;
        Some((name.trim_matches('\''), shape.strip_suffix("'],")?))
    })
}

pub fn svg(name: &str, [r, g, b, a]: Rgba) -> Option<String> {
    let shape = all().find(|(n, _)| *n == name)?.1;
    let color = format!("#{r:02x}{g:02x}{b:02x}");
    // Windows reads a part of SVG that has neither `currentColor` nor colors with transparency.
    let shape = shape.replace("currentColor", &color);
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><g opacity=\"{:.3}\" fill=\"none\" stroke=\"{color}\" \
         stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{shape}</g></svg>",
        f32::from(a) / 255.0
    ))
}

/// Makes a drawing fill whatever room it is given: with a width and a height it would keep them, in a corner.
pub fn fit(svg: &str) -> String {
    let Some(at) = svg.find("<svg") else { return svg.into() };
    let Some(end) = svg[at..].find('>').map(|e| at + e) else { return svg.into() };
    let mut head = svg[at..end].to_string();
    let mut sides = [None, None];
    for (name, side) in ["width", "height"].iter().zip(&mut sides) {
        let Some((from, to, value)) = attribute(&head, name) else { continue };
        *side = value.trim().trim_end_matches("px").parse::<f32>().ok();
        head.replace_range(from..to, "");
    }
    let frame = match sides {
        _ if attribute(&head, "viewBox").is_some() => String::new(),
        [Some(w), Some(h)] => format!(" viewBox=\"0 0 {w} {h}\""),
        // Nothing says how big it is.
        _ => return svg.into(),
    };
    head.insert_str("<svg".len(), &frame);
    format!("{}{head}{}", &svg[..at], &svg[end..])
}

/// Where an attribute is, with the space before it, and its value.
fn attribute(tag: &str, name: &str) -> Option<(usize, usize, String)> {
    let mut from = 0;
    loop {
        let at = from + tag[from..].find(name)?;
        from = at + name.len();
        // `stroke-width` is another one.
        let rest = tag[from..].trim_start().strip_prefix('=').map(str::trim_start);
        let Some(rest) = rest.filter(|_| tag[..at].ends_with(char::is_whitespace)) else { continue };
        let quote = rest.chars().next().filter(|q| matches!(q, '"' | '\''))?;
        let value = rest[1..].split(quote).next()?;
        let to = tag.len() - rest.len() + value.len() + 2;
        return Some((at - 1, to.min(tag.len()), value.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_list_of_the_editor() {
        assert_eq!(all().count(), LIST.lines().filter(|l| l.contains(": ['")).count());
        assert!(all().count() > 10);
        let s = svg("dot", [255, 0, 0, 128]).unwrap();
        assert!(s.contains("fill=\"#ff0000\"") && s.contains("opacity=\"0.502\"") && !s.contains("currentColor"));
        assert!(svg("lens-bold", [0; 4]).is_some() && svg("nope", [0; 4]).is_none());
    }

    #[test]
    fn drawings_fill_their_room() {
        let shown = |a, b| assert_eq!(fit(a), b);
        shown(r#"<?xml?><svg stroke-width="2" width="24" height='24px'><g/></svg>"#, r#"<?xml?><svg viewBox="0 0 24 24" stroke-width="2"><g/></svg>"#);
        shown(r#"<svg width = "9" viewBox="0 0 1 1" height="9"/>"#, r#"<svg viewBox="0 0 1 1"/>"#);
        shown(r#"<svg width="50%" height="50%"></svg>"#, r#"<svg width="50%" height="50%"></svg>"#);
        shown("<svg", "<svg");
        shown("è", "è");
    }
}
