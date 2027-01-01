//! Getting the tap into Explorer and talking to it.

use chisel_core::say;
use crate::bindings::*;
use chisel_core::pipe::Pipe;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows_core::{GUID, HRESULT, HSTRING, PCWSTR, s, w};

/// Must match `TAP_CLSID` in the tap.
const TAP_CLSID: GUID = GUID::from_u128(0x8f3b1c52_6d0e_4b7a_9a41_c415e1c4150e);

/// What Chisel can style. Each is drawn by a process of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Taskbar,
    Start,
    /// What takes the place of the Start menu while something is searched.
    Search,
}

impl Target {
    pub fn name(self) -> String {
        match self {
            Self::Taskbar => say!("the taskbar", "la barra"),
            Self::Start => say!("the Start menu", "il menu Start"),
            Self::Search => say!("the search", "la ricerca"),
        }
    }

    /// The process, if it is running.
    fn process(self) -> Option<u32> {
        let (class, program) = match self {
            Self::Taskbar => (w!("Shell_TrayWnd"), "explorer.exe"),
            Self::Start => (w!("Windows.UI.Core.CoreWindow"), "StartMenuExperienceHost.exe"),
            Self::Search => (w!("Windows.UI.Core.CoreWindow"), "SearchHost.exe"),
        };
        let mut window = std::ptr::null_mut();
        loop {
            window = unsafe { FindWindowExW(std::ptr::null_mut(), window, class, PCWSTR::null()) };
            if window.is_null() {
                return None;
            }
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(window, &mut pid) };
            if pid != 0 && program_of(pid).is_some_and(|p| p.eq_ignore_ascii_case(program)) {
                return Some(pid);
            }
        }
    }
}

fn program_of(pid: u32) -> Option<String> {
    const QUERY_LIMITED: u32 = 0x1000;
    unsafe {
        let process = OpenProcess(QUERY_LIMITED, false.into(), pid);
        if process.is_null() {
            return None;
        }
        let mut path = [0u16; 512];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, windows_core::PWSTR(path.as_mut_ptr()), &mut len);
        _ = CloseHandle(process);
        let path = String::from_utf16_lossy(&path[..len as usize]);
        ok.as_bool().then(|| path.rsplit('\\').next().unwrap_or("").to_string())
    }
}

/// The container a program runs in, as the folder its pipes have for everybody else. The search window has one, the
/// taskbar and the Start menu don't.
fn container_of(pid: u32) -> Option<String> {
    const QUERY_LIMITED: u32 = 0x1000;
    const TOKEN_QUERY: u32 = 8;
    unsafe {
        let process = OpenProcess(QUERY_LIMITED, false.into(), pid);
        if process.is_null() {
            return None;
        }
        let mut token = std::ptr::null_mut();
        let opened = OpenProcessToken(process, TOKEN_QUERY, &mut token).as_bool();
        _ = CloseHandle(process);
        if !opened {
            return None;
        }
        // The answer is a pointer with what it points to behind it.
        let (mut answer, mut len) = ([0u64; 32], 0);
        let read = GetTokenInformation(token, TokenAppContainerSid, answer.as_mut_ptr().cast(), size_of_val(&answer) as u32, &mut len).as_bool();
        _ = CloseHandle(token);
        let sid = (*answer.as_ptr().cast::<TOKEN_APPCONTAINER_INFORMATION>()).TokenAppContainer;
        let (mut text, mut session) = (windows_core::PWSTR::null(), 0);
        if !read || sid.is_null() || !ConvertSidToStringSidW(sid, &mut text).as_bool() {
            return None;
        }
        let sid = text.to_string();
        LocalFree(text.0.cast());
        ProcessIdToSessionId(pid, &mut session).as_bool().then_some(())?;
        Some(format!("Sessions\\{session}\\AppContainerNamedObjects\\{}\\", sid.ok()?))
    }
}

/// Lets programs in a container read our copy of the tap, or Windows can't load it there. Nothing else changes.
fn let_containers_read(dll: &Path) {
    const NO_WINDOW: u32 = 0x0800_0000;
    const ALL_APP_PACKAGES: &str = "*S-1-15-2-1:(RX)";
    let system = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from).join("System32");
    _ = std::process::Command::new(system.join("icacls.exe")).arg(dll).args(["/grant", ALL_APP_PACKAGES]).creation_flags(NO_WINDOW).output();
}

/// Copies the tap under a name made from its contents. Explorer keeps the copy open, so the
/// original can still be replaced by a new build.
fn stage() -> Result<(PathBuf, String), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or_else(|| say!("Chisel can't find its own folder", "Chisel non trova la sua cartella"))?;
    let source = dir.join("chisel_tap.dll");
    let bytes = std::fs::read(&source).map_err(|e| say!("I can't read {}: {e}", "Non riesco a leggere {}: {e}"; source.display()))?;
    let mut hash = DefaultHasher::new();
    bytes.hash(&mut hash);
    // The same file from two folders is loaded twice, and each has to answer under a name of its own.
    dir.hash(&mut hash);
    let id = format!("{:016x}", hash.finish());
    let target_dir = dir.join("tap");
    let target = target_dir.join(format!("chisel-{id}.dll"));
    if !target.exists() {
        std::fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
        for old in std::fs::read_dir(&target_dir).into_iter().flatten().flatten() {
            let name = old.file_name().to_string_lossy().into_owned();
            if name.starts_with("chisel-") && name.ends_with(".dll") {
                _ = std::fs::remove_file(old.path()); // Fails while Explorer still uses it.
            }
        }
        std::fs::write(&target, bytes).map_err(|e| e.to_string())?;
    }
    Ok((target, id))
}

pub struct ConnectError {
    pub message: String,
    /// Another Chisel holds the connection, so retrying is pointless.
    pub busy: bool,
}

impl From<String> for ConnectError {
    fn from(message: String) -> Self {
        Self { message, busy: false }
    }
}

/// Connects to the tap, loading it into the target first if it isn't there yet.
pub fn connect(target: Target) -> Result<Pipe, ConnectError> {
    let pid = target.process().ok_or_else(|| say!("I can't find {}", "Non trovo {}"; target.name()))?;
    let (dll, id) = stage()?;
    let name = format!("chisel-tap-{pid}-{id}");
    // A program in a container opens its pipes in a place of its own, which it calls LOCAL.
    let (own_name, name) = match container_of(pid) {
        Some(folder) => (format!("LOCAL\\{name}"), folder + &name),
        None => (name.clone(), name),
    };
    let there = match Pipe::connect(&name) {
        Ok(p) => Some(p),
        Err(e) if e.raw_os_error() == Some(231) => {
            return Err(ConnectError { message: say!("Another Chisel is already using {}", "Un altro Chisel usa già {}"; target.name()), busy: true });
        }
        Err(_) => None,
    };
    if own_name != name {
        let_containers_read(&dll);
    }
    // Also where the tap is already: Windows tells only the newest connection of what changes (`listen` in the tap).
    // A separate process does the loading, so this one never has to load XAML itself.
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let out = std::process::Command::new(exe)
        .arg("inject")
        .arg(pid.to_string())
        .arg(&dll)
        .arg(&own_name)
        .output()
        .map_err(|e| e.to_string())?;
    if let Some(pipe) = there {
        // At worst it hears of less.
        return Ok(pipe);
    }
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("chisel: ").to_string().into());
    }
    let start = Instant::now();
    loop {
        match Pipe::connect(&name) {
            Ok(p) => return Ok(p),
            Err(e) if start.elapsed() > Duration::from_secs(10) => {
                return Err(say!("Chisel was loaded but doesn't answer: {e}", "Chisel è stato caricato ma non risponde: {e}").into());
            }
            Err(_) => std::thread::sleep(Duration::from_millis(30)),
        }
    }
}

type Initialize =
    unsafe extern "system" fn(PCWSTR, u32, PCWSTR, PCWSTR, GUID, PCWSTR) -> HRESULT;

/// Runs in the short-lived helper process.
pub fn inject(pid: u32, dll: &str, name: &str) -> Result<(), String> {
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
    const NOT_FOUND: HRESULT = HRESULT(0x8007_0490_u32 as i32);
    unsafe {
        _ = CoInitializeEx(std::ptr::null_mut(), 0);
        let xaml = LoadLibraryExW(w!("Windows.UI.Xaml.dll"), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        if xaml.is_null() {
            return Err(say!("Windows.UI.Xaml.dll doesn't load", "Windows.UI.Xaml.dll non si carica"));
        }
        let f = GetProcAddress(xaml, s!("InitializeXamlDiagnosticsEx")).ok_or_else(|| say!("This version of Windows has no XAML diagnostics", "Questa versione di Windows non ha la diagnostica XAML"))?;
        let initialize: Initialize = std::mem::transmute(f);
        let (dll, name) = (HSTRING::from(dll), HSTRING::from(name));
        let mut last = NOT_FOUND;
        // Each XAML runtime in the process waits under its own number.
        for i in 1..=64 {
            let endpoint = HSTRING::from(format!("VisualDiagConnection{i}"));
            last = initialize(
                PCWSTR(endpoint.as_ptr()),
                pid,
                PCWSTR::null(),
                PCWSTR(dll.as_ptr()),
                TAP_CLSID,
                PCWSTR(name.as_ptr()),
            );
            if last != NOT_FOUND {
                break;
            }
        }
        last.ok().map_err(|e| say!("Windows refused the connection: {e}", "Windows ha rifiutato il collegamento: {e}"))
    }
}
