//! Pictures for the editor's drawing of the Start menu: icons of apps and files, the wallpaper, and the pictures a
//! style uses. Only the editor asks for them.

use crate::bindings::*;
use crate::programs;
use chisel_core::png;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use windows_core::{HSTRING, Interface, PCWSTR, PWSTR, w};

/// What a page needs to show a file: its type and its bytes.
pub type Picture = (&'static str, Vec<u8>);

/// By the name an app has in the Start menu, its id, or a path.
pub fn icon(name: &str) -> Option<Picture> {
    // Every request has a thread of its own.
    unsafe { _ = CoInitializeEx(std::ptr::null_mut(), 2) };
    let item = if name.contains(":\\") { item(name) } else { item(&format!("shell:AppsFolder\\{name}")).or_else(|| by_name(name)) };
    Some(("image/png", draw(&item?)?))
}

/// The bin as Windows draws it, `empty` or `full`. Who has given it other icons gets those.
pub fn bin(state: &str) -> Option<Vec<u8>> {
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\DefaultIcon");
    let own = programs::text_of_user(key, &HSTRING::from(state));
    let usual = format!(r"{}\System32\imageres.dll,{}", std::env::var("WINDIR").ok()?, if state == "full" { -54 } else { -55 });
    own.and_then(|at| from_file(&at)).or_else(|| from_file(&usual))
}

/// An icon inside a program, as `C:\path\file.dll,-55`.
fn from_file(at: &str) -> Option<Vec<u8>> {
    const SIDE: i32 = 64;
    let (path, number) = at.rsplit_once(',').unwrap_or((at, "0"));
    let mut name = [0u16; 260];
    for (to, c) in name[..259].iter_mut().zip(path.encode_utf16()) {
        *to = c;
    }
    unsafe {
        let mut icon = std::ptr::null_mut();
        if PrivateExtractIconsW(PCWSTR(name.as_ptr()), number.trim().parse().ok()?, SIDE, SIDE, &mut icon, std::ptr::null_mut(), 1, 0) != 1 || icon.is_null() {
            return None;
        }
        let mut parts = ICONINFO::default();
        let ok = GetIconInfo(icon, &mut parts).as_bool();
        _ = DestroyIcon(icon);
        _ = DeleteObject(parts.hbmMask.cast());
        if ok { read_bitmap(parts.hbmColor) } else { None }
    }
}

fn item(path: &str) -> Option<IShellItem> {
    let mut found = std::ptr::null_mut();
    unsafe {
        SHCreateItemFromParsingName(PCWSTR(HSTRING::from(path).as_ptr()), std::ptr::null_mut(), &IShellItem::IID, &mut found).ok().ok()?;
        Some(IShellItem::from_raw(found))
    }
}

fn text(item: &IShellItem, kind: SIGDN) -> Option<String> {
    let mut s = PWSTR::null();
    unsafe {
        item.GetDisplayName(kind, &mut s).ok().ok()?;
        let text = s.to_string().ok();
        CoTaskMemFree(s.0.cast());
        text
    }
}

fn by_name(name: &str) -> Option<IShellItem> {
    static APPS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    let mut apps = APPS.lock().unwrap();
    let id = apps.get_or_insert_with(|| all_apps().unwrap_or_default()).get(&name.to_lowercase())?;
    item(&format!("shell:AppsFolder\\{id}"))
}

/// Every app's id, by its name.
fn all_apps() -> Option<HashMap<String, String>> {
    let list: IEnumShellItems = unsafe { item("shell:AppsFolder")?.BindToHandler(None::<&IBindCtx>, &BHID_EnumItems) }.ok()?;
    let mut out = HashMap::new();
    loop {
        let mut next = None;
        if unsafe { list.Next(1, &mut next, None) }.is_err() {
            return Some(out);
        }
        let Some(app) = next else { return Some(out) };
        if let (Some(name), Some(id)) = (text(&app, SIGDN_NORMALDISPLAY), text(&app, SIGDN_PARENTRELATIVEPARSING)) {
            out.entry(name.to_lowercase()).or_insert(id);
        }
    }
}

/// Twice the size it is shown at, for screens with a higher scale.
fn draw(item: &IShellItem) -> Option<Vec<u8>> {
    const SIZE_: i32 = 64;
    let mut bitmap = std::ptr::null_mut();
    unsafe { item.cast::<IShellItemImageFactory>().ok()?.GetImage(SIZE { cx: SIZE_, cy: SIZE_ }, SIIGBF_ICONONLY, &mut bitmap).ok().ok()? };
    read_bitmap(bitmap)
}

/// As a PNG. The bitmap goes.
fn read_bitmap(bitmap: HBITMAP) -> Option<Vec<u8>> {
    let mut b = BITMAP::default();
    unsafe {
        GetObjectW(bitmap.cast(), size_of::<BITMAP>() as i32, (&raw mut b).cast());
        let (w, h) = (b.bmWidth, b.bmHeight);
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        // A negative height asks for the rows from the top.
        let head = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() };
        let mut info = BITMAPINFO { bmiHeader: head, ..Default::default() };
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let read = GetDIBits(dc, bitmap, 0, h as u32, pixels.as_mut_ptr().cast(), &mut info, 0);
        _ = DeleteDC(dc);
        _ = DeleteObject(bitmap.cast());
        if read == 0 {
            return None;
        }
        // Old icons have no transparency at all, which reads as fully transparent.
        let solid = pixels.as_chunks::<4>().0.iter().all(|p| p[3] == 0);
        for p in pixels.as_chunks_mut::<4>().0 {
            let a = if solid { 255 } else { p[3] };
            // Colors come multiplied by their opacity, in the order blue, green, red.
            let c = |n: u8| if a == 0 { 0 } else { (u32::from(n) * 255 / u32::from(a)).min(255) as u8 };
            *p = [c(p[2]), c(p[1]), c(p[0]), a];
        }
        Some(png::encode(w as usize, png::Pixels::Rgba, &pixels))
    }
}

/// Windows keeps a copy of the current one, unless the background is a plain color.
pub fn wallpaper() -> Option<Picture> {
    read(&Path::new(&std::env::var_os("APPDATA")?).join(r"Microsoft\Windows\Themes\TranscodedWallpaper"))
}

/// A picture on this computer that the style or the Start menu uses.
pub fn file(path: &str) -> Option<Picture> {
    read(Path::new(path.trim_start_matches("file:///")))
}

/// Only pictures: the type comes from the first bytes, so no other file can be read this way.
fn read(path: &Path) -> Option<Picture> {
    // Nothing is asked of other computers.
    if path.to_str().is_none_or(|p| p.starts_with(['/', '\\'])) {
        return None;
    }
    if std::fs::metadata(path).ok()?.len() > 64 << 20 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let kind = match &bytes[..] {
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [0xff, 0xd8, 0xff, ..] => "image/jpeg",
        [b'G', b'I', b'F', b'8', ..] => "image/gif",
        [b'B', b'M', ..] => "image/bmp",
        [0, 0, 1, 0, ..] => "image/x-icon",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        _ if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")) => "image/svg+xml",
        _ => return None,
    };
    Some((kind, bytes))
}

/// `%C3%A8` → `è`
pub fn decode(s: &str) -> String {
    let mut out = vec![];
    let mut rest = s.as_bytes();
    while let [first, after @ ..] = rest {
        let hex = after.get(..2).filter(|_| *first == b'%').and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        out.push(hex.unwrap_or(*first));
        rest = if hex.is_some() { &after[2..] } else { after };
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_decoded() {
        assert_eq!(decode("Caff%C3%A8%20%26%20t%C3%A8"), "Caffè & tè");
        assert_eq!(decode("100%"), "100%");
        assert_eq!(decode("%zz"), "%zz");
    }

    #[test]
    fn icons_are_pictures_and_other_files_are_not() {
        let explorer = format!("{}\\explorer.exe", std::env::var("WINDIR").unwrap());
        let (kind, bytes) = icon(&explorer).unwrap();
        assert!(kind == "image/png" && bytes.len() > 64 * 64 * 4);
        assert!(file(&explorer).is_none());
    }
}
