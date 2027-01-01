//! What the bar gets besides a style: icons that grow under the pointer, the bin, and the differences between monitors.
//! The tap does the work; here is what the person chose, and what a click on the bin asks for.

use chisel_core::say;
use crate::bindings::*;
use crate::update::{recall, remember};
use crate::{genie, pictures, tray};
use chisel_core::{monitors, symbols};
use serde_json::{Value, json};
use std::fmt::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use windows_core::{PCWSTR, w};

/// How big the icon under the pointer gets, in hundredths, unless the person chose otherwise, and what can be chosen.
const SIZE_OF_ICON: u64 = 150;
/// More than an icon could ever need.
const MAX_ICON: usize = 1 << 20;
const SIZES: std::ops::RangeInclusive<u64> = 110..=190;

fn dock_size() -> u64 {
    recall("dockSize").as_u64().map_or(SIZE_OF_ICON, |n| n.clamp(*SIZES.start(), *SIZES.end()))
}

pub fn has_bin() -> bool {
    recall("bin") == true
}

/// As the tap wants it.
pub fn wanted() -> Value {
    json!({
        "dock": (recall("dock") == true).then(dock_size),
        "bin": has_bin().then(|| json!({ "line": recall("binLine") != false })),
        "bars": recall("bars"),
    })
}

/// How the bin looks in each of its two states: as in Windows, or a picture of the person's own by its path.
const STATES: [&str; 2] = ["empty", "full"];
const AS_WINDOWS: &str = "windows";

fn bin_icon(state: &str) -> String {
    recall("binIcons")[state].as_str().unwrap_or(AS_WINDOWS).to_string()
}

/// As the page shows it.
pub fn chosen() -> Value {
    let bars = recall("bars");
    let list: Vec<_> = monitors::all().iter().map(|m| json!({ "id": m.id, "width": m.at[2] - m.at[0], "height": m.at[3] - m.at[1], "primary": m.primary, "hide": bars[&m.id]["hide"] == true, "arrow": bars[&m.id]["arrow"] == true })).collect();
    json!({ "dock": recall("dock") == true, "dockSize": dock_size(), "bin": has_bin(), "binLine": recall("binLine") != false, "binIcons": { "empty": bin_icon("empty"), "full": bin_icon("full") }, "binEmpty": is_bin_empty(), "monitors": list })
}

/// Changes one of them. Nothing else can be written this way.
pub fn set(name: &str, value: &Value) -> Result<(), String> {
    match name {
        "dock" | "bin" | "binLine" => remember(name, json!(value.as_bool().ok_or_else(|| say!("It takes yes or no", "Serve sì o no"))?))?,
        "dockSize" => remember(name, json!(value.as_u64().filter(|n| SIZES.contains(n)).ok_or_else(|| say!("The size goes from 110 to 190%", "L'ingrandimento va da 110 a 190 %"))?))?,
        "binIcons" => {
            let mut icons = json!({});
            for state in STATES {
                let icon = value[state].as_str().unwrap_or(AS_WINDOWS);
                if icon != AS_WINDOWS && pictures::file(icon).is_none_or(|(_, bytes)| bytes.len() > MAX_ICON) {
                    return Err(say!("I can't use this picture for the bin", "Non posso usare questa immagine per il cestino"));
                }
                icons[state] = json!(icon);
            }
            bin_changed();
            remember(name, icons)?;
        }
        "bar" => {
            let id = value["id"].as_str().ok_or_else(|| say!("Which monitor?", "Quale monitor?"))?;
            let mut bars = recall("bars");
            if !bars.is_object() {
                bars = json!({});
            }
            // Of one that is not connected what was chosen stays.
            bars[id] = json!({ "hide": value["hide"] == true, "arrow": value["arrow"] == true });
            remember("bars", bars)?;
        }
        _ => return Err(say!("Unknown request", "Richiesta sconosciuta")),
    }
    if name == "bin" {
        tray::follow_bin();
    }
    Ok(())
}

/// Listens to what the taskbar says. Returns whether it was for here.
pub fn hear(line: &str) -> bool {
    if line.contains(r#""t":"bin""#)
        && let Ok(m) = serde_json::from_str::<Value>(line)
    {
        match m["do"].as_str() {
            Some("open") => open_bin(),
            _ => tray::show_bin_menu(),
        }
        return true;
    }
    genie::hear(line)
}

// ---- The bin --------------------------------------------------------------------------------

/// Its picture as it is now, for the tap. Kept, as it goes along with every style.
static PICTURE: Mutex<Option<String>> = Mutex::new(None);
static FOLLOWED: AtomicU32 = AtomicU32::new(0);

fn draw_bin() -> Option<Vec<u8>> {
    let state = STATES[usize::from(!is_bin_empty())];
    let windows = || pictures::bin(state);
    match bin_icon(state) {
        icon if icon == AS_WINDOWS => windows(),
        // The picture can have been deleted since.
        icon => pictures::file(&icon)
            .map(|(kind, bytes)| if kind == "image/svg+xml" { symbols::fit(&String::from_utf8_lossy(&bytes)).into_bytes() } else { bytes })
            .or_else(windows),
    }
}

/// The message with the picture, when the bin is wanted.
pub fn bin_message() -> Option<String> {
    if !has_bin() {
        return None;
    }
    let mut picture = PICTURE.lock().unwrap();
    if picture.is_none() {
        *picture = draw_bin().map(|png| {
            png.iter().fold(String::with_capacity(png.len() * 2), |mut hex, b| {
                _ = write!(hex, "{b:02x}");
                hex
            })
        });
    }
    Some(json!({ "t": "bin", "hex": picture.as_deref()? }).to_string())
}

/// Something went in or out.
pub fn bin_changed() {
    *PICTURE.lock().unwrap() = None;
}

/// Asks Windows to tell a window when something goes in or out of the bin, or to stop. Nothing has to look meanwhile.
pub fn follow_bin(window: HWND, message: u32) {
    const RECYCLE_BIN_CHANGES: i32 = 0x2 | 0x4 | 0x8 | 0x10 | 0x1000 | 0x2000; // Created, deleted, folders too, updated.
    const SHELL_AND_NEW_DELIVERY: i32 = 0x2 | 0x8000;
    unsafe {
        let old = FOLLOWED.swap(0, Ordering::AcqRel);
        if old != 0 {
            _ = SHChangeNotifyDeregister(old);
        }
        if !has_bin() {
            *PICTURE.lock().unwrap() = None;
            return;
        }
        let mut bin = std::ptr::null_mut();
        if SHParseDisplayName(w!("shell:RecycleBinFolder"), std::ptr::null_mut(), &mut bin, 0, std::ptr::null_mut()).is_ok() {
            let entry = SHChangeNotifyEntry { pidl: bin, fRecursive: true.into() };
            FOLLOWED.store(SHChangeNotifyRegister(window, SHELL_AND_NEW_DELIVERY, RECYCLE_BIN_CHANGES, message, 1, &entry), Ordering::Release);
            CoTaskMemFree(bin.cast());
        }
    }
}

pub fn open_bin() {
    let none = PCWSTR::null();
    unsafe { ShellExecuteW(std::ptr::null_mut(), w!("open"), w!("shell:RecycleBinFolder"), none, none, 1) };
}

pub fn is_bin_empty() -> bool {
    let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) }.is_ok() && info.i64NumItems == 0
}

/// Windows asks for confirmation itself, if it is set to.
pub fn empty_bin() {
    std::thread::spawn(|| unsafe {
        _ = CoInitializeEx(std::ptr::null_mut(), 2);
        _ = SHEmptyRecycleBinW(std::ptr::null_mut(), PCWSTR::null(), 0);
    });
}
