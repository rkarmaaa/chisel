//! Chisel's icon beside the clock: pause, open the editor, update, quit. Its thread sleeps until clicked.

use crate::bindings::*;
use crate::{accent, startup, update};
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use windows_core::{HSTRING, PCSTR, PCWSTR, w};

pub enum Command {
    Edit,
    Pause,
    /// Look for a new version.
    Check,
    /// Install the one that was found.
    Update,
    /// Windows has another accent color.
    Accent,
}

const WM_ICON: u32 = 0x8000 + 1; // WM_APP + 1
const WM_PAUSED: u32 = 0x8000 + 2;
const WM_SETTINGCHANGE: u32 = 0x1A;
const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x320;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONUP: u32 = 0x205;
const EDIT: usize = 1;
const PAUSE: usize = 2;
const AUTOSTART: usize = 3;
const QUIT: usize = 4;
const UPDATE: usize = 5;
const WM_COMMAND: u32 = 0x111;
const BALLOON_CLICKED: u32 = 0x405; // NIN_BALLOONUSERCLICK

static WINDOW: AtomicIsize = AtomicIsize::new(0);
static PAUSED: AtomicBool = AtomicBool::new(false);
/// Whether the last balloon offers the new version.
static OFFER: AtomicBool = AtomicBool::new(false);
static ACCENT: Mutex<Option<accent::Palette>> = Mutex::new(None);
static ACT: OnceLock<Box<dyn Fn(Command) + Send + Sync>> = OnceLock::new();
/// Explorer sends this to every window when it starts, because its icons are gone then.
static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();

pub fn start(act: impl Fn(Command) + Send + Sync + 'static) {
    _ = ACT.set(Box::new(act));
    *ACCENT.lock().unwrap() = Some(accent::read());
    std::thread::spawn(|| unsafe {
        let instance = GetModuleHandleW(PCWSTR::null());
        let class = WNDCLASSW { lpfnWndProc: Some(window_proc), hInstance: instance.cast(), lpszClassName: w!("ChiselTray"), ..Default::default() };
        RegisterClassW(&class);
        _ = TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        let none = std::ptr::null_mut();
        // Not a message-only window: those don't get broadcasts.
        let hwnd = CreateWindowExW(0, w!("ChiselTray"), w!("Chisel"), 0, 0, 0, 0, 0, none, none.cast(), instance.cast(), none.cast());
        WINDOW.store(hwnd as isize, Ordering::Release);
        show(NIM_ADD, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
    });
}

/// Takes the icon away. Windows would otherwise leave it until the pointer passes over it.
pub fn remove() {
    show(NIM_DELETE, None);
}

/// Pauses from the inside, telling the person why.
pub fn pause_because(why: &str) {
    PAUSED.store(true, Ordering::Release);
    tell("Chisel è in pausa", why, false);
}

/// Says something beside the clock. An offer installs the new version when clicked.
pub fn tell(title: &str, text: &str, offer: bool) {
    OFFER.store(offer, Ordering::Release);
    show(NIM_MODIFY, Some((title, text)));
}

pub fn is_paused() -> bool {
    PAUSED.load(Ordering::Acquire)
}

/// Resumes when the style is changed in the editor.
pub fn set_paused(on: bool) {
    if PAUSED.swap(on, Ordering::AcqRel) != on {
        unsafe { _ = PostMessageW(WINDOW.load(Ordering::Acquire) as HWND, WM_PAUSED, 0, 0) };
    }
}

fn copy(text: &str, to: &mut [u16]) {
    let last = to.len() - 1;
    for (t, c) in to[..last].iter_mut().zip(text.encode_utf16()) {
        *t = c;
    }
}

fn show(action: i32, balloon: Option<(&str, &str)>) {
    let hwnd = WINDOW.load(Ordering::Acquire) as HWND;
    if hwnd.is_null() {
        return;
    }
    unsafe {
        let icon = LoadIconW(GetModuleHandleW(PCWSTR::null()).cast(), PCWSTR(1 as _));
        let mut d = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: (NIF_MESSAGE | NIF_ICON | NIF_TIP) as u32,
            uCallbackMessage: WM_ICON,
            hIcon: icon,
            ..Default::default()
        };
        copy(if is_paused() { "Chisel, in pausa" } else { "Chisel" }, &mut d.szTip);
        if let Some((title, text)) = balloon {
            d.uFlags |= NIF_INFO as u32;
            copy(title, &mut d.szInfoTitle);
            copy(text, &mut d.szInfo);
        }
        _ = Shell_NotifyIconW(action as u32, &mut d);
    }
}

fn act(c: Command) {
    if let Some(f) = ACT.get() {
        f(c);
    }
}

/// Whether the taskbar is light.
fn is_light() -> bool {
    const RRF_RT_REG_DWORD: u32 = 0x10;
    let (mut light, mut size) = (1u32, 4u32);
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let user = 0x8000_0001_u32 as i32 as isize as HKEY;
    unsafe { RegGetValueW(user, key, w!("SystemUsesLightTheme"), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut light).cast(), &mut size) };
    light != 0
}

/// Menus are light unless a program says otherwise, with two functions that Windows has only by number. Where they are
/// missing the menu stays light.
unsafe fn follow_theme() {
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
    const SET_PREFERRED_APP_MODE: usize = 135;
    const FLUSH_MENU_THEMES: usize = 136;
    const FORCE_DARK: i32 = 2;
    const FORCE_LIGHT: i32 = 3;
    unsafe {
        let theme = LoadLibraryExW(w!("uxtheme.dll"), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        let find = |number: usize| GetProcAddress(theme, PCSTR(number as _));
        if let (false, Some(prefer), Some(flush)) = (theme.is_null(), find(SET_PREFERRED_APP_MODE), find(FLUSH_MENU_THEMES)) {
            let prefer: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(prefer);
            let flush: unsafe extern "system" fn() = std::mem::transmute(flush);
            prefer(if is_light() { FORCE_LIGHT } else { FORCE_DARK });
            flush();
        }
    }
}

unsafe fn menu(hwnd: HWND) {
    unsafe {
        follow_theme();
        let menu = CreatePopupMenu();
        let item = |id: usize, text: &str, checked: bool| {
            let text = HSTRING::from(text);
            _ = AppendMenuW(menu, (if checked { MF_CHECKED } else { MF_STRING }) as u32, id, PCWSTR(text.as_ptr()));
        };
        let line = || _ = AppendMenuW(menu, MF_SEPARATOR as u32, 0, PCWSTR::null());
        item(EDIT, "Apri l'editor", false);
        line();
        item(PAUSE, "Stile attivo", !is_paused());
        item(AUTOSTART, "Avvia con Windows", startup::is_on());
        line();
        item(UPDATE, &update::waiting().map_or("Verifica aggiornamenti".into(), |v| format!("Aggiorna a {v}")), false);
        line();
        item(QUIT, "Esci e ripristina la barra", false);
        let mut at = POINT::default();
        _ = GetCursorPos(&mut at);
        // Without this the menu stays open when the person clicks elsewhere.
        _ = SetForegroundWindow(hwnd);
        // The choice arrives as WM_COMMAND.
        _ = TrackPopupMenu(menu, (TPM_RIGHTBUTTON | TPM_BOTTOMALIGN) as u32, at.x, at.y, 0, hwnd, std::ptr::null());
        _ = DestroyMenu(menu);
    }
}

fn choose(item: usize) {
    match item {
        EDIT => act(Command::Edit),
        PAUSE => {
            let on = !is_paused();
            PAUSED.store(on, Ordering::Release);
            show(NIM_MODIFY, None);
            act(Command::Pause);
        }
        AUTOSTART => _ = startup::set(!startup::is_on()),
        UPDATE => act(if update::waiting().is_some() { Command::Update } else { Command::Check }),
        QUIT => startup::quit(),
        _ => {}
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_ICON => match l as u32 {
            WM_LBUTTONUP => act(Command::Edit),
            WM_RBUTTONUP => unsafe { menu(hwnd) },
            BALLOON_CLICKED if OFFER.load(Ordering::Acquire) => act(Command::Update),
            _ => {}
        },
        WM_COMMAND => choose(w & 0xffff),
        WM_PAUSED => show(NIM_MODIFY, None),
        // Both arrive for many other reasons, and several times for one change.
        WM_SETTINGCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED => {
            let now = Some(accent::read());
            if std::mem::replace(&mut *ACCENT.lock().unwrap(), now) != now {
                act(Command::Accent);
            }
        }
        m if Some(&m) == TASKBAR_CREATED.get() => show(NIM_ADD, None),
        _ => return unsafe { DefWindowProcW(hwnd, message, w, l) },
    }
    0
}
