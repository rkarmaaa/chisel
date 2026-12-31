//! The accent color chosen in Windows' settings. In a style it is `AccentColor`, and its lighter and
//! darker shades are `AccentColorLight1` to `3` and `AccentColorDark1` to `3`.

use crate::bindings::*;
use std::borrow::Cow;
use windows_core::w;

/// In the order Windows keeps them.
pub const NAMES: [&str; 7] =
    ["AccentColorLight3", "AccentColorLight2", "AccentColorLight1", "AccentColor", "AccentColorDark1", "AccentColorDark2", "AccentColorDark3"];
const WORD: &str = "accentcolor";

pub type Palette = [[u8; 3]; 7];

/// What Windows uses now, or its original blue.
pub fn read() -> Palette {
    let mut bytes = [0u8; 32];
    let mut size = bytes.len() as u32;
    const RRF_RT_REG_BINARY: u32 = 8;
    let status = unsafe {
        RegGetValueW(
            0x8000_0001_u32 as i32 as isize as HKEY,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent"),
            w!("AccentPalette"),
            RRF_RT_REG_BINARY,
            std::ptr::null_mut(),
            bytes.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if status != 0 || size < 28 {
        return [[153, 235, 255], [76, 194, 255], [0, 145, 248], [0, 120, 212], [0, 103, 192], [0, 62, 146], [0, 26, 104]];
    }
    std::array::from_fn(|i| [bytes[i * 4], bytes[i * 4 + 1], bytes[i * 4 + 2]])
}

pub fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

pub fn is_used(css: &str) -> bool {
    css.to_ascii_lowercase().contains(WORD)
}

/// Writes the colors in place of their names. Lines stay where they are, so errors still point right.
pub fn fill<'a>(css: &'a str, palette: &Palette) -> Cow<'a, str> {
    // ASCII only, so positions are the same in both.
    let low = css.to_ascii_lowercase();
    let part = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let (mut out, mut done, mut from) = (String::new(), 0, 0);
    while let Some(at) = low[from..].find(WORD).map(|i| i + from) {
        let end = at + low[at..].find(|c| !part(c)).unwrap_or(low.len() - at);
        from = end;
        if css[..at].ends_with(part) {
            continue;
        }
        if let Some(i) = NAMES.iter().position(|n| n.eq_ignore_ascii_case(&css[at..end])) {
            out.push_str(&css[done..at]);
            out.push_str(&hex(palette[i]));
            done = end;
        }
    }
    if done == 0 { Cow::Borrowed(css) } else { Cow::Owned(out + &css[done..]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_become_colors() {
        let palette = std::array::from_fn(|i| [i as u8; 3]);
        let fill = |css| fill(css, &palette).into_owned();
        assert_eq!(fill("è{a: AccentColor;b:accentcolor}"), "è{a: #030303;b:#030303}");
        assert_eq!(fill("border: 1px solid AccentColorDark2"), "border: 1px solid #050505");
        for same in ["--AccentColor: red", "var(--accentcolor)", "AccentColorText", "AccentColorDark9", "xAccentColor", ""] {
            assert_eq!(fill(same), same);
        }
    }
}
