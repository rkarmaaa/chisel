//! Getting the tap into Explorer and talking to it.

use crate::bindings::*;
use chisel_core::pipe::Pipe;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows_core::{GUID, HRESULT, HSTRING, PCWSTR, s, w};

/// Must match `TAP_CLSID` in the tap.
const TAP_CLSID: GUID = GUID::from_u128(0x8f3b1c52_6d0e_4b7a_9a41_c415e1c4150e);

/// The process that owns the taskbar.
pub fn explorer() -> Option<u32> {
    unsafe {
        let tray = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null());
        let mut pid = 0;
        if !tray.is_null() {
            GetWindowThreadProcessId(tray, &mut pid);
        }
        (pid != 0).then_some(pid)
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

/// Connects to the tap, loading it into Explorer first if it isn't there yet.
pub fn connect() -> Result<Pipe, ConnectError> {
    let pid = explorer().ok_or_else(|| "La barra delle applicazioni non è attiva".to_string())?;
    let (dll, id) = stage()?;
    let name = format!("chisel-tap-{pid}-{id}");
    match Pipe::connect(&name) {
        Ok(p) => return Ok(p),
        Err(e) if e.raw_os_error() == Some(231) => {
            return Err(ConnectError { message: "Un altro Chisel è già collegato alla barra".into(), busy: true });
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
                return Err(format!("Chisel è stato caricato in Explorer ma non risponde: {e}").into());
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
        last.ok().map_err(|e| format!("Explorer ha rifiutato il collegamento: {e}"))
    }
}
