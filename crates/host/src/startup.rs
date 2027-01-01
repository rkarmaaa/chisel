//! Starting with Windows, and handing over between two copies of Chisel.

use chisel_core::say;
use crate::bindings::*;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use windows_core::{HSTRING, PCWSTR, w};

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const VALUE: PCWSTR = w!("Chisel");
const CURRENT_USER: isize = 0x8000_0001_u32 as i32 as isize;
const REG_SZ: u32 = 1;
const RRF_RT_REG_SZ: u32 = 2;
const NOT_FOUND: i32 = 2;

/// Chisel's own folder. Not AppData: apps installed as packages see a private copy of that.
pub fn home() -> Result<PathBuf, String> {
    Ok(PathBuf::from(std::env::var_os("USERPROFILE").ok_or_else(|| say!("USERPROFILE is not set", "USERPROFILE non è definita"))?).join(".chisel"))
}

pub fn is_on() -> bool {
    let none = std::ptr::null_mut;
    unsafe { RegGetValueW(CURRENT_USER as HKEY, RUN_KEY, VALUE, RRF_RT_REG_SZ, none(), std::ptr::null_mut(), std::ptr::null_mut()) == 0 }
}

/// Windows then starts a copy in Chisel's folder, so moving or rebuilding this one is harmless.
pub fn set(on: bool) -> Result<(), String> {
    let status = if on {
        let exe = install()?;
        let command = HSTRING::from(format!("\"{}\" run", exe.display()));
        let bytes = (command.len() as u32 + 1) * 2;
        unsafe { RegSetKeyValueW(CURRENT_USER as HKEY, RUN_KEY, VALUE, REG_SZ, command.as_ptr().cast(), bytes) }
    } else {
        match unsafe { RegDeleteKeyValueW(CURRENT_USER as HKEY, RUN_KEY, VALUE) } {
            NOT_FOUND => 0,
            s => s,
        }
    };
    if status == 0 { Ok(()) } else { Err(std::io::Error::from_raw_os_error(status).to_string()) }
}

/// Copies the program to its folder, unless it already runs from there or was installed: then it
/// stays where it is, and updates replace it there.
pub fn install() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let from = exe.parent().ok_or_else(|| say!("Chisel can't find its own folder", "Chisel non trova la sua cartella"))?;
    if from.join("unins000.exe").exists() {
        return Ok(exe);
    }
    let to = home()?.join("bin");
    if from != to {
        std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
        for name in ["chisel.exe", "chisel_tap.dll"] {
            replace(&from.join(name), &to.join(name)).map_err(|e| say!("I can't copy {name}: {e}", "Non riesco a copiare {name}: {e}"))?;
        }
    }
    Ok(to.join("chisel.exe"))
}

fn replace(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::read(to).ok() == Some(std::fs::read(from)?) {
        return Ok(());
    }
    // A program that is running can't be overwritten, but it can be renamed.
    let old = to.with_extension("old");
    _ = std::fs::remove_file(&old);
    _ = std::fs::rename(to, &old);
    std::fs::copy(from, to).map(|_| ())
}

fn stop_event() -> HANDLE {
    unsafe { CreateEventW(std::ptr::null_mut(), false.into(), false.into(), w!(r"Local\ChiselStop")) }
}

/// Asks the copy that is running, if any, to make room.
pub fn stop_other() {
    unsafe { _ = SetEvent(stop_event()) };
}

/// Ends this process when another copy asks for it. Call after `stop_other`.
pub fn stop_when_asked() {
    let event = stop_event() as isize;
    // Forget a request nobody was there to hear.
    unsafe { WaitForSingleObject(event as HANDLE, 0) };
    std::thread::spawn(move || {
        unsafe { WaitForSingleObject(event as HANDLE, u32::MAX) };
        quit();
    });
}

/// Another program, to be started with nothing of what this one reads from and writes to. Those can be of a terminal that
/// was closed since, and then Windows doesn't start it at all.
pub fn apart(program: impl AsRef<OsStr>) -> Command {
    let mut c = Command::new(program);
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    c
}

/// Another Chisel.
pub fn another() -> Command {
    apart(std::env::current_exe().unwrap_or_default())
}

/// Ends Chisel. The tap notices and puts the taskbar back.
pub fn quit() -> ! {
    crate::genie::stop();
    crate::tray::remove();
    std::process::exit(0)
}
