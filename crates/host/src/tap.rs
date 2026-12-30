//! Getting the tap into Explorer and talking to it.

use crate::bindings::*;
use chisel_core::pipe::Pipe;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows_core::{GUID, HRESULT, HSTRING, PCWSTR, s, w};

/// Must match `TAP_CLSID` in the tap.
const TAP_CLSID: GUID = GUID::from_u128(0x8f3b1c52_6d0e_4b7a_9a41_c415e1c4150e);

/// What Chisel can style. Each is drawn by a process of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Taskbar,
    Start,
}

impl Target {
    pub fn name(self) -> &'static str {
        match self {
            Self::Taskbar => "la barra",
            Self::Start => "il menu Start",
        }
    }

    /// The process, if it is running.
    fn process(self) -> Option<u32> {
        let (class, program) = match self {
            Self::Taskbar => (w!("Shell_TrayWnd"), "explorer.exe"),
            Self::Start => (w!("Windows.UI.Core.CoreWindow"), "StartMenuExperienceHost.exe"),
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

/// Copies the tap under a name made from its contents. Explorer keeps the copy open, so the
/// original can still be replaced by a new build.
fn stage() -> Result<(PathBuf, String), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("Chisel non trova la sua cartella")?;
    let source = dir.join("chisel_tap.dll");
    let bytes = std::fs::read(&source).map_err(|e| format!("Non riesco a leggere {}: {e}", source.display()))?;
    let mut hash = DefaultHasher::new();
    bytes.hash(&mut hash);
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
    let pid = target.process().ok_or_else(|| format!("Non trovo {}", target.name()))?;
    let (dll, id) = stage()?;
    let name = format!("chisel-tap-{pid}-{id}");
    match Pipe::connect(&name) {
        Ok(p) => return Ok(p),
        Err(e) if e.raw_os_error() == Some(231) => {
            return Err(ConnectError { message: format!("Un altro Chisel usa già {}", target.name()), busy: true });
        }
        Err(_) => {}
    }
    // A separate process does the loading, so this one never has to load XAML itself.
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let out = std::process::Command::new(exe)
        .arg("inject")
        .arg(pid.to_string())
        .arg(&dll)
        .arg(&name)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("chisel: ").to_string().into());
    }
    let start = Instant::now();
    loop {
        match Pipe::connect(&name) {
            Ok(p) => return Ok(p),
            Err(e) if start.elapsed() > Duration::from_secs(10) => {
                return Err(format!("Chisel è stato caricato ma non risponde: {e}").into());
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
            return Err("Windows.UI.Xaml.dll non si carica".into());
        }
        let f = GetProcAddress(xaml, s!("InitializeXamlDiagnosticsEx")).ok_or("Questa versione di Windows non ha la diagnostica XAML")?;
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
        last.ok().map_err(|e| format!("Windows ha rifiutato il collegamento: {e}"))
    }
}
