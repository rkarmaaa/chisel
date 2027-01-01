//! New versions, from the releases on GitHub. The light mode never comes here itself: once, a while after it starts, it
//! runs `chisel update`, a process of its own that leaves as soon as it is done.

use chisel_core::say;
use crate::bindings::*;
use crate::{startup, tray};
use serde_json::{Value, json};
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use windows_core::{HSTRING, PCWSTR, w};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const DOWNLOADS: &str = "https://github.com/rkarmaaa/chisel/releases/download/";
const DAY: u64 = 24 * 60 * 60;
const MAX_SIZE: usize = 64 << 20;

#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub version: String,
    /// On github.com.
    path: String,
    sha256: String,
}

// ---- What is remembered -------------------------------------------------------------------

fn file() -> Option<PathBuf> {
    Some(startup::home().ok()?.join("update.json"))
}

fn memory() -> Value {
    file().and_then(|f| serde_json::from_slice(&std::fs::read(f).ok()?).ok()).filter(Value::is_object).unwrap_or_else(|| json!({}))
}

/// One of the things kept beside the style.
pub fn recall(name: &str) -> Value {
    memory()[name].take()
}

pub fn remember(name: &str, value: Value) -> Result<(), String> {
    let mut m = memory();
    m[name] = value;
    let file = file().ok_or_else(|| say!("I can't find Chisel's folder", "Non trovo la cartella di Chisel"))?;
    if let Some(folder) = file.parent() {
        _ = std::fs::create_dir_all(folder);
    }
    std::fs::write(file, m.to_string()).map_err(|e| e.to_string())
}

/// On, unless the person turned it off.
pub fn is_auto() -> bool {
    recall("auto") != false
}

pub fn set_auto(on: bool) -> Result<(), String> {
    remember("auto", json!(on))
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Once a day is enough, or when a new version is known and still waiting.
pub fn is_due() -> bool {
    let m = memory();
    let last = m["checked"].as_u64().unwrap_or(0);
    now().abs_diff(last) > DAY || waiting().is_some()
}

/// A newer version that was seen the last time anybody looked.
pub fn waiting() -> Option<String> {
    memory()["latest"].as_str().filter(|v| is_newer(v, VERSION)).map(Into::into)
}

/// Only a copy that the installer put there can be replaced by it.
pub fn is_installed() -> bool {
    std::env::current_exe().is_ok_and(|e| e.with_file_name("unins000.exe").exists())
}

// ---- Looking, downloading, installing -----------------------------------------------------

/// The latest release, if it is newer than this one.
pub fn check() -> Result<Option<Release>, String> {
    let answer = get("api.github.com", "/repos/rkarmaaa/chisel/releases/latest", 4 << 20)?;
    let release = read(&serde_json::from_slice(&answer).map_err(|_| say!("GitHub answered in a way I don't understand", "GitHub ha risposto in un modo che non capisco"))?)?;
    _ = remember("checked", json!(now()));
    _ = remember("latest", json!(release.version));
    Ok(Some(release).filter(|r| is_newer(&r.version, VERSION)))
}

fn read(m: &Value) -> Result<Release, String> {
    let version = m["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
    let setup = m["assets"].as_array().into_iter().flatten().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with("-setup.exe")));
    let of = |name: &str| setup.and_then(|s| s[name].as_str()).unwrap_or("");
    let sha256 = of("digest").strip_prefix("sha256:").unwrap_or("").to_ascii_lowercase();
    let url = of("browser_download_url");
    if parse(&version).is_none() || !url.starts_with(DOWNLOADS) || sha256.len() != 64 {
        return Err(say!("The latest version has no installer that can be verified", "L'ultima versione non ha un programma di installazione verificabile"));
    }
    Ok(Release { version, path: url["https://github.com".len()..].into(), sha256 })
}

/// Puts the installer in Chisel's folder, unless it is there, and makes sure it is the published one.
pub fn download(r: &Release) -> Result<PathBuf, String> {
    let folder = startup::home()?.join("updates");
    let path = folder.join(format!("Chisel-{}-setup.exe", r.version));
    if std::fs::read(&path).is_ok_and(|b| sha256(&b) == r.sha256) {
        return Ok(path);
    }
    let bytes = get("github.com", &r.path, MAX_SIZE)?;
    if sha256(&bytes) != r.sha256 {
        return Err(say!("The downloaded file is not the published one, so I won't install it", "Il file scaricato non è quello pubblicato, quindi non lo installo"));
    }
    // Those of older versions are of no use any more.
    _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    std::fs::write(&path, bytes).map_err(|e| say!("I can't save the update: {e}", "Non riesco a salvare l'aggiornamento: {e}"))?;
    Ok(path)
}

/// Starts the installer, which closes Chisel, replaces it and opens it again as `reopen` says.
pub fn install(r: &Release, reopen: &str) -> Result<(), String> {
    if !is_installed() {
        return Err(say!("This copy didn't come from the installer: download the new version from GitHub", "Questa copia non viene dal programma di installazione: scarica la nuova versione da GitHub"));
    }
    let setup = download(r)?;
    // The choices made since the first installation stay as they are.
    std::process::Command::new(setup)
        .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/MERGETASKS=!autostart,!desktopicon"])
        .arg(format!("/REOPEN={reopen}"))
        .spawn()
        .map(|_| ())
        .map_err(|e| say!("I can't open the update: {e}", "Non riesco ad aprire l'aggiornamento: {e}"))
}

/// `chisel update`: what the light mode does by itself.
pub fn run_quietly() -> Result<(), String> {
    if !is_auto() || !is_installed() || !is_due() {
        return Ok(());
    }
    let Some(release) = check()? else {
        // This may be the new version: its installer has done its job.
        _ = std::fs::remove_dir_all(startup::home()?.join("updates"));
        return Ok(());
    };
    // A version that couldn't be installed must not close Chisel again at every start.
    if memory()["tried"] == release.version.as_str() {
        return Ok(());
    }
    download(&release)?;
    // The editor may have been opened in the meantime. There, the person chooses when.
    if std::net::TcpStream::connect(("127.0.0.1", crate::PORT)).is_ok() {
        return Ok(());
    }
    remember("tried", json!(release.version))?;
    install(&release, "run")
}

// ---- Asked from the icon beside the clock --------------------------------------------------

static BUSY: AtomicBool = AtomicBool::new(false);

/// Looks for a new version in the background, and says beside the clock what came of it.
pub fn ask(check: impl FnOnce() -> Result<(), String> + Send + 'static) {
    in_background(move || {
        check()?;
        match waiting() {
            Some(v) => tray::tell(&say!("Chisel {v} is available", "Chisel {v} è disponibile"), &say!("Click here to update.", "Fai clic qui per aggiornare."), true),
            None => tray::tell(&say!("Chisel is up to date", "Chisel è aggiornato"), &say!("You have {VERSION}, the latest version.", "Hai la {VERSION}, la versione più recente."), false),
        }
        Ok(())
    });
}

/// Installs the new version, or shows where it is to a copy that can't be replaced.
pub fn accept(install: impl FnOnce() -> Result<(), String> + Send + 'static) {
    if !is_installed() {
        let none = PCWSTR::null();
        unsafe { ShellExecuteW(std::ptr::null_mut(), w!("open"), w!("https://github.com/rkarmaaa/chisel/releases/latest"), none, none, 1) };
        return;
    }
    in_background(move || {
        tray::tell(&say!("Updating Chisel", "Aggiorno Chisel"), &say!("The taskbar goes back to normal for a few seconds.", "La barra torna com'era per qualche secondo."), false);
        install()
    });
}

fn in_background(work: impl FnOnce() -> Result<(), String> + Send + 'static) {
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(move || {
        if let Err(why) = work() {
            tray::tell(&say!("The update failed", "Aggiornamento non riuscito"), &why, false);
        }
        BUSY.store(false, Ordering::Release);
    });
}

/// `chisel update check` and `chisel update install`: the light mode has another process do it, so that nothing of it
/// stays in memory.
pub fn elsewhere(what: &str) -> Result<(), String> {
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    let done = std::process::Command::new(program).args(["update", what]).output().map_err(|e| e.to_string())?;
    let said = String::from_utf8_lossy(&done.stderr);
    if done.status.success() { Ok(()) } else { Err(said.trim().trim_start_matches("chisel: ").into()) }
}

pub fn command(what: Option<&str>) -> Result<(), String> {
    match what {
        Some("check") => check().map(|_| ()),
        Some("install") => install(&check()?.ok_or_else(|| say!("There is no new version", "Non ci sono versioni nuove"))?, "run"),
        _ => run_quietly(),
    }
}

fn parse(v: &str) -> Option<[u32; 3]> {
    let n = v.split('.').map(|n| n.parse().ok()).collect::<Option<Vec<_>>>()?;
    n.try_into().ok()
}

fn is_newer(v: &str, than: &str) -> bool {
    parse(v).zip(parse(than)).is_some_and(|(a, b)| a > b)
}

fn sha256(bytes: &[u8]) -> String {
    let mut out = [0u8; 32];
    let done = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, std::ptr::null_mut(), 0, bytes.as_ptr().cast_mut(), bytes.len() as u32, out.as_mut_ptr(), 32) };
    if done.0 == 0 { out.iter().map(|b| format!("{b:02x}")).collect() } else { String::new() }
}

/// Closes what WinHTTP opens.
struct Http(HINTERNET);

impl Http {
    fn new(h: HINTERNET) -> Result<Self, String> {
        if h.is_null() { Err(offline()) } else { Ok(Self(h)) }
    }
}

impl Drop for Http {
    fn drop(&mut self) {
        unsafe { _ = WinHttpCloseHandle(self.0) };
    }
}

fn offline() -> String {
    say!("I can't reach GitHub: check your connection", "Non riesco a collegarmi a GitHub: controlla la connessione")
}

/// A file from the web, over a connection that Windows checks. Redirects stay on HTTPS.
fn get(host: &str, path: &str, most: usize) -> Result<Vec<u8>, String> {
    let (host, path) = (HSTRING::from(host), HSTRING::from(path));
    let none = std::ptr::null_mut::<c_void>();
    let ok = |b: windows_core::BOOL| if b.as_bool() { Ok(()) } else { Err(offline()) };
    unsafe {
        let session = Http::new(WinHttpOpen(w!("Chisel"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY as u32, PCWSTR::null(), PCWSTR::null(), 0))?;
        ok(WinHttpSetTimeouts(session.0, 10_000, 10_000, 20_000, 20_000))?;
        let connection = Http::new(WinHttpConnect(session.0, PCWSTR(host.as_ptr()), 443, 0))?;
        let request = Http::new(WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            PCWSTR(path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null_mut(),
            WINHTTP_FLAG_SECURE as u32,
        ))?;
        ok(WinHttpSendRequest(request.0, PCWSTR::null(), 0, none, 0, 0, 0))?;
        ok(WinHttpReceiveResponse(request.0, none))?;
        let (mut status, mut size) = (0u32, 4u32);
        let what = (WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER) as u32;
        ok(WinHttpQueryHeaders(request.0, what, PCWSTR::null(), (&raw mut status).cast(), &mut size, std::ptr::null_mut()))?;
        if status != 200 {
            return Err(say!("GitHub answered with error {status}: try again later", "GitHub ha risposto con l'errore {status}: riprova più tardi"));
        }
        let mut out = vec![];
        let mut part = vec![0u8; 64 << 10];
        loop {
            let mut read = 0;
            ok(WinHttpReadData(request.0, part.as_mut_ptr().cast(), part.len() as u32, &mut read))?;
            if read == 0 {
                return Ok(out);
            }
            out.extend(&part[..read as usize]);
            if out.len() > most {
                return Err(say!("The file to download is bigger than expected", "Il file da scaricare è più grande del previsto"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(is_newer("0.10.0", "0.9.9") && is_newer("1.0.0", "0.9.9"));
        for v in ["0.1.0", "0.0.9", "0.2", "0.2.0-beta", ""] {
            assert!(!is_newer(v, "0.1.0"), "{v}");
        }
    }

    #[test]
    fn hashes() {
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    /// Needs a connection: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn the_published_installer_can_be_verified() {
        let answer = get("api.github.com", "/repos/rkarmaaa/chisel/releases/latest", 4 << 20).unwrap();
        let r = read(&serde_json::from_slice(&answer).unwrap()).unwrap();
        assert_eq!(sha256(&get("github.com", &r.path, MAX_SIZE).unwrap()), r.sha256);
    }

    #[test]
    fn only_verifiable_installers_from_the_project_count() {
        let release = |url: &str, digest: &str| {
            let asset = json!({ "name": "Chisel-0.2.0-setup.exe", "browser_download_url": url, "digest": digest });
            read(&json!({ "tag_name": "v0.2.0", "assets": [{ "name": "notes.txt" }, asset] }))
        };
        let good = format!("sha256:{}", "a".repeat(64));
        let r = release(&format!("{DOWNLOADS}v0.2.0/x-setup.exe"), &good).unwrap();
        assert_eq!((&*r.version, &*r.path), ("0.2.0", "/rkarmaaa/chisel/releases/download/v0.2.0/x-setup.exe"));
        assert!(release("https://example.com/x-setup.exe", &good).is_err());
        assert!(release(&format!("{DOWNLOADS}x-setup.exe"), "").is_err());
        assert!(read(&json!({ "tag_name": "v0.2.0", "assets": [] })).is_err());
    }
}
