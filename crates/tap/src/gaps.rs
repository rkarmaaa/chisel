//! The empty space in and around an element, shown in numbers while Alt is down during a pick.

use crate::bindings::*;
use crate::engine::State;
use crate::picker;

/// Less than this isn't space, but rounding.
const NOTHING: f32 = 0.5;
/// The smallest room a number needs, in the pixels of XAML.
const LABEL: f32 = 15.0;

/// A stretch of empty space, in the pixels of XAML.
pub struct Gap {
    pub at: Rect,
    /// Where its number goes.
    pub label: Rect,
    pub size: f32,
    /// Between the element and its content, rather than around it.
    pub inside: bool,
}

impl Gap {
    pub fn text(&self) -> String {
        text((self.size * 10.0).round() as isize)
    }

    /// Green for a padding and pink for the space around, as tools for the web and for drawing have it.
    pub fn color(&self) -> Color {
        if self.inside { Color { a: 255, r: 0x1a, g: 0x8a, b: 0x4a } } else { Color { a: 255, r: 0xd9, g: 0x1e, b: 0x6e } }
    }
}

/// A number in tenths, without a zero nobody needs.
pub fn text(tenths: isize) -> String {
    if tenths % 10 == 0 { (tenths / 10).to_string() } else { format!("{}.{}", tenths / 10, tenths % 10) }
}

/// Left, top, right and bottom.
type Edges = [f32; 4];

fn edges(r: Rect) -> Edges {
    [r.x, r.y, r.x + r.width, r.y + r.height]
}

/// The space between two boxes, one within the other, on each side.
fn between(outer: Edges, inner: Edges) -> Edges {
    [inner[0] - outer[0], inner[1] - outer[1], outer[2] - inner[2], outer[3] - inner[3]]
}

/// How far a neighbor is from a box, and on which side. None when it lies over it or isn't next to it.
fn beside(of: Edges, other: Edges) -> Option<(usize, f32)> {
    let apart = [of[0] - other[2], of[1] - other[3], other[0] - of[2], other[1] - of[3]];
    let side = (0..4).find(|i| apart[*i] >= -NOTHING)?;
    let across = 1 - side % 2;
    (other[across] < of[across + 2] && other[across + 2] > of[across]).then_some((side, apart[side].max(0.0)))
}

/// The gaps of these sizes along the edges of a box, outside of it or within.
fn along(of: Edges, sizes: Edges, inside: bool) -> impl Iterator<Item = Gap> {
    let [l, t, r, b] = of;
    (0..4).filter(move |i| sizes[*i] > NOTHING).map(move |side| {
        let size = sizes[side];
        let out = if inside { -size } else { size };
        let (from, to) = match side {
            0 => (l - out, l),
            1 => (t - out, t),
            2 => (r, r + out),
            _ => (b, b + out),
        };
        let (from, to) = (from.min(to), from.max(to));
        let wide = 7.0 * text((size * 10.0).round() as isize).len() as f32 + 6.0;
        // A number that is bigger than its gap begins at the edge and sticks out on the far side.
        let need = if side % 2 == 0 { wide } else { LABEL };
        let middle = if size >= need {
            (from + to) / 2.0
        } else if (side < 2) == inside {
            from + need / 2.0
        } else {
            to - need / 2.0
        };
        let (x, y) = if side % 2 == 0 { (middle, (t + b) / 2.0) } else { ((l + r) / 2.0, middle) };
        let at = if side % 2 == 0 {
            Rect { x: from, y: t, width: to - from, height: b - t }
        } else {
            Rect { x: l, y: from, width: r - l, height: to - from }
        };
        Gap { at, label: Rect { x: x - wide / 2.0, y: y - LABEL / 2.0, width: wide, height: LABEL }, size, inside }
    })
}

impl State {
    /// Where an element is, if there is anything to see of it.
    fn seen(&self, h: u64) -> Option<Edges> {
        let e = self.element::<UIElement>(h)?;
        let shown = e.Visibility().is_ok_and(|v| v == Visibility::Visible) && e.Opacity().is_ok_and(|o| o > 0.0);
        let r = self.bounds(h).filter(|_| shown && self.name_of(h) != picker::COVER)?;
        (r.width > NOTHING && r.height > NOTHING).then(|| edges(r))
    }

    /// Adds to `all` the boxes of what is drawn in an element. What is as big as `outer` is its background, not its content.
    fn drawn_in(&self, h: u64, outer: Edges, all: &mut Vec<Edges>) {
        for c in self.children(h) {
            let Some(at) = self.seen(*c) else { continue };
            if self.draws(*c) && between(outer, at).iter().any(|n| *n > NOTHING) {
                all.push(at);
            } else {
                self.drawn_in(*c, outer, all);
            }
        }
    }

    /// The space between an element and its content, and between it and what is next to it or around it.
    pub fn gaps(&self, h: u64) -> Vec<Gap> {
        // Not `seen`: what lies under the pointer can be a box that shows only then.
        let Some(own) = self.bounds(h).map(edges) else { return vec![] };
        let mut content = vec![];
        self.drawn_in(h, own, &mut content);
        if !matches!(self.type_of(h), "TextBlock" | "Image" | "FontIcon" | "AnimatedVisualPlayer") {
            // Windows often draws a box next to its content rather than around it.
            for outer in self.ancestors(h).take(3) {
                if !content.is_empty() {
                    break;
                }
                self.drawn_in(outer, own, &mut content);
                content.retain(|c| between(own, *c).iter().all(|n| *n >= -NOTHING));
            }
        }
        let content = content.into_iter().reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
        let mut found: Vec<Gap> = content.into_iter().flat_map(|c| along(own, between(own, c), true)).collect();

        let mut around = [f32::INFINITY; 4];
        let mut inner = h;
        for outer in self.ancestors(h) {
            for c in self.children(outer).iter().filter(|c| **c != inner) {
                if let Some((side, n)) = self.seen(*c).and_then(|at| beside(own, at)) {
                    around[side] = around[side].min(n);
                }
            }
            if let Some(at) = self.seen(outer) {
                let room = between(at, own);
                if room.iter().any(|n| *n > NOTHING) {
                    for (n, room) in around.iter_mut().zip(room) {
                        *n = n.min(room);
                    }
                    break;
                }
            }
            inner = outer;
        }
        // Without anything around it there is nothing to measure to.
        found.extend(along(own, around.map(|n| if n.is_finite() { n } else { 0.0 }), false));
        found
    }
}

/// Writes the number of a window of ours in it. Its class fills the background.
pub fn paint(hwnd: HWND) {
    const WHITE: u32 = 0x00ff_ffff;
    const TRANSPARENT: i32 = 1;
    const SEMIBOLD: i32 = 600;
    const CLEARTYPE: u32 = 5;
    /// In the middle both ways, on one line.
    const MIDDLE: u32 = 0x1 | 0x4 | 0x20;
    unsafe {
        let mut p = PAINTSTRUCT::default();
        let dc = BeginPaint(hwnd, &mut p);
        let tenths = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
        if tenths > 0 {
            let mut r = RECT::default();
            _ = GetClientRect(hwnd, &mut r);
            let high = -(r.bottom * 11 / LABEL as i32);
            let font = CreateFontW(high, 0, 0, 0, SEMIBOLD, 0, 0, 0, 0, 0, 0, CLEARTYPE, 0, windows_core::w!("Segoe UI"));
            let old = SelectObject(dc, font.cast());
            _ = SetBkMode(dc, TRANSPARENT);
            _ = SetTextColor(dc, WHITE);
            let text: Vec<u16> = text(tenths).encode_utf16().collect();
            _ = DrawTextW(dc, windows_core::PCWSTR(text.as_ptr()), text.len() as i32, &mut r, MIDDLE);
            SelectObject(dc, old);
            _ = DeleteObject(font.cast());
        }
        _ = EndPaint(hwnd, &p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_to_the_neighbor_on_its_side() {
        let of = [10.0, 10.0, 20.0, 20.0];
        assert_eq!(beside(of, [0.0, 12.0, 6.0, 18.0]), Some((0, 4.0)));
        assert_eq!(beside(of, [20.0, 0.0, 30.0, 40.0]), Some((2, 0.0)));
        // Lower down, and right over it.
        assert_eq!(beside(of, [30.0, 25.0, 40.0, 30.0]), None);
        assert_eq!(beside(of, [0.0, 0.0, 40.0, 40.0]), None);
    }

    #[test]
    fn a_gap_lies_on_its_side() {
        let of = [10.0, 10.0, 50.0, 50.0];
        let all: Vec<_> = along(of, [4.0, 0.0, 0.0, 30.0], false).collect();
        assert_eq!(all.iter().map(|g| edges(g.at)).collect::<Vec<_>>(), [[6.0, 10.0, 10.0, 50.0], [10.0, 50.0, 50.0, 80.0]]);
        // The number doesn't cover the element.
        assert!(edges(all[0].label)[2] <= 10.0);
        let within = along(of, [4.0, 0.0, 4.5, 0.0], true).collect::<Vec<_>>();
        assert_eq!(edges(within[0].at), [10.0, 10.0, 14.0, 50.0]);
        assert_eq!(edges(within[1].at), [45.5, 10.0, 50.0, 50.0]);
        assert!(edges(within[0].label)[0] >= 10.0 && edges(within[1].label)[2] <= 50.0);
        assert_eq!((within[0].text(), within[1].text()), ("4".into(), "4.5".into()));
    }
}
