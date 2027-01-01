//! Which program a window belongs to, and whether it is a game.

use crate::bindings::*;
use crate::window;
use std::path::Path;
use windows_core::{BOOL, HSTRING, PCWSTR, PWSTR, w};

const CURRENT_USER: isize = 0x8000_0001_u32 as i32 as isize;
const LOCAL_MACHINE: isize = 0x8000_0002_u32 as i32 as isize;

fn path_of(process: u32) -> Option<String> {
    const QUERY_LIMITED: u32 = 0x1000;
    unsafe {
        let process = OpenProcess(QUERY_LIMITED, false.into(), process);
        if process.is_null() {
            return None;
        }
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, PWSTR(path.as_mut_ptr()), &mut len).as_bool();
        _ = CloseHandle(process);
        ok.then(|| String::from_utf16_lossy(&path[..len as usize]))
    }
}

/// Where the program of a window is on the disk.
pub fn of(window: HWND) -> Option<String> {
    let process = |window: HWND| {
        let mut id = 0;
        unsafe { GetWindowThreadProcessId(window, &mut id) };
        id
    };
    let own = process(window);
    let path = path_of(own)?;
    if !name(&path).eq_ignore_ascii_case("ApplicationFrameHost.exe") {
        return Some(path);
    }
    // Apps from the Store are drawn in a frame of Windows': the one inside is the app.
    let mut inside = std::ptr::null_mut();
    loop {
        inside = unsafe { FindWindowExW(window, inside, w!("Windows.UI.Core.CoreWindow"), PCWSTR::null()) };
        if inside.is_null() {
            return Some(path);
        }
        if process(inside) != own {
            return path_of(process(inside));
        }
    }
}

/// `chrome.exe`
pub fn name(path: &str) -> &str {
    path.rsplit('\\').next().unwrap_or(path)
}

/// What a program calls itself, such as “Google Chrome”.
fn title(path: &str) -> Option<String> {
    let file = HSTRING::from(path);
    unsafe {
        let size = GetFileVersionInfoSizeW(PCWSTR(file.as_ptr()), std::ptr::null_mut());
        let mut data = vec![0u8; size as usize];
        if size == 0 || !GetFileVersionInfoW(PCWSTR(file.as_ptr()), 0, size, data.as_mut_ptr().cast()).as_bool() {
            return None;
        }
        let (mut at, mut len) = (std::ptr::null_mut(), 0);
        if !VerQueryValueW(data.as_ptr().cast(), w!(r"\VarFileInfo\Translation"), &mut at, &mut len).as_bool() || len < 4 {
            return None;
        }
        let [language, page] = *at.cast::<[u16; 2]>();
        let what = HSTRING::from(format!(r"\StringFileInfo\{language:04x}{page:04x}\FileDescription"));
        if !VerQueryValueW(data.as_ptr().cast(), PCWSTR(what.as_ptr()), &mut at, &mut len).as_bool() || len < 2 {
            return None;
        }
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(at.cast::<u16>(), len as usize));
        Some(text.trim_matches(['\0', ' ']).to_string()).filter(|t| !t.is_empty())
    }
}

/// Programs with a window that can be minimized, as file name and title.
pub fn open() -> Vec<(String, String)> {
    unsafe extern "system" fn each(window: HWND, list: LPARAM) -> BOOL {
        if crate::genie::can_minimize(window)
            && !crate::genie::is_cloaked(window)
            && let Some(path) = of(window)
        {
            unsafe { &mut *(list as *mut Vec<String>) }.push(path);
        }
        true.into()
    }
    let mut paths: Vec<String> = vec![];
    unsafe { _ = EnumWindows(Some(each), &raw mut paths as isize) };
    paths.sort_by_key(|p| name(p).to_lowercase());
    paths.dedup_by_key(|p| name(p).to_lowercase());
    let mut all: Vec<_> = paths.iter().map(|p| (name(p).to_lowercase(), title(p).unwrap_or_else(|| name(p).trim_end_matches(".exe").to_string()))).collect();
    all.sort_by_key(|(_, title)| title.to_lowercase());
    all
}

// ---- Games ----------------------------------------------------------------------------------

/// Windows keeps a list of the games it has seen, for the Game Bar. Shops have a folder of their own for theirs.
pub fn is_game(path: &str) -> bool {
    let path = path.to_lowercase();
    [r"\steamapps\common\", r"\epic games\", r"\xboxgames\", r"\riot games\", r"\gog galaxy\games\", r"\ubisoft game launcher\games\"].iter().any(|f| path.contains(f))
        || known_games().contains(&path)
}

fn known_games() -> Vec<String> {
    const READ: u32 = 0x2_0019;
    let root = w!(r"System\GameConfigStore\Children");
    let mut key: HKEY = std::ptr::null_mut();
    let mut games = vec![];
    unsafe {
        if RegOpenKeyExW(CURRENT_USER as HKEY, root, 0, READ, &mut key) != 0 {
            return games;
        }
        for i in 0.. {
            let mut name = [0u16; 128];
            let mut len = name.len() as u32;
            if RegEnumKeyExW(key, i, PWSTR(name.as_mut_ptr()), &mut len, std::ptr::null_mut(), PWSTR::null(), std::ptr::null_mut(), std::ptr::null_mut()) != 0 {
                break;
            }
            games.extend(text_at(key, PCWSTR(name.as_ptr()), w!("MatchedExeFullPath")).map(|p| p.to_lowercase()));
        }
        _ = RegCloseKey(key);
    }
    games
}

/// A text of the person's own in the registry.
pub fn text_of_user(key: PCWSTR, value: &HSTRING) -> Option<String> {
    text_at(CURRENT_USER as HKEY, key, PCWSTR(value.as_ptr()))
}

fn text_at(root: HKEY, key: PCWSTR, value: PCWSTR) -> Option<String> {
    const RRF_RT_REG_SZ: u32 = 2;
    let mut text = [0u16; 1024];
    let mut size = size_of_val(&text) as u32;
    let found = unsafe { RegGetValueW(root, key, value, RRF_RT_REG_SZ, std::ptr::null_mut(), text.as_mut_ptr().cast(), &mut size) } == 0;
    found.then(|| String::from_utf16_lossy(&text[..(size as usize / 2).saturating_sub(1)]))
}

/// Whether the apps are in the middle of the bar, as they are unless the person moved them.
pub fn is_bar_centered() -> bool {
    number_of_user(w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced"), w!("TaskbarAl")) != Some(0)
}

/// What the title bar says.
pub fn title_of(window: HWND) -> String {
    let mut text = [0u16; 256];
    let n = unsafe { GetWindowTextW(window, PWSTR(text.as_mut_ptr()), text.len() as i32) };
    String::from_utf16_lossy(&text[..n.max(0) as usize])
}

// ---- The window of the editor -----------------------------------------------------------------

/// Opens the editor: in a window with nothing of a browser around it, unless the person prefers a tab.
pub fn open_editor(url: &str) {
    if !(has_own_window() && window::open(url)) {
        let url = HSTRING::from(url);
        let none = PCWSTR::null();
        unsafe { ShellExecuteW(std::ptr::null_mut(), w!("open"), PCWSTR(url.as_ptr()), none, none, 1) };
    }
}

pub fn has_own_window() -> bool {
    crate::update::recall("window") != false
}

/// Where the engine of Edge for other programs is. Windows 11 comes with it.
pub fn engine_folder() -> Option<String> {
    let machine = w!(r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\ClientState\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}");
    let person = w!(r"Software\Microsoft\EdgeUpdate\ClientState\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}");
    [(LOCAL_MACHINE, machine), (CURRENT_USER, person)].into_iter().find_map(|(root, key)| text_at(root as HKEY, key, w!("EBWebView"))).filter(|p| Path::new(p).is_dir())
}

/// Whether windows are light. The taskbar has a setting of its own.
pub fn is_light() -> bool {
    number_of_user(w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"), w!("AppsUseLightTheme")) != Some(0)
}

/// A number of the person's own in the registry.
pub fn number_of_user(key: PCWSTR, value: PCWSTR) -> Option<u32> {
    const RRF_RT_REG_DWORD: u32 = 0x10;
    let (mut n, mut size) = (0u32, 4);
    (unsafe { RegGetValueW(CURRENT_USER as HKEY, key, value, RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut n).cast(), &mut size) } == 0).then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_are_known_by_their_folder() {
        assert!(is_game(r"D:\SteamLibrary\steamapps\common\Portal 2\portal2.exe"));
        assert!(!is_game(r"C:\Windows\explorer.exe"));
        assert_eq!(name(r"C:\Windows\explorer.exe"), "explorer.exe");
    }

    #[test]
    fn programs_say_their_name() {
        let explorer = format!("{}\\explorer.exe", std::env::var("WINDIR").unwrap());
        assert!(title(&explorer).is_some_and(|t| !t.is_empty()));
    }
}
