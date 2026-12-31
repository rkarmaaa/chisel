//! The development server behind the inspector. It only listens on this computer, and only
//! answers pages it served itself.

use crate::bindings::*;
use crate::link::Link;
use crate::tap::Target;
use crate::{accent, genie, pictures, startup, themes, tray, update};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use windows_core::{HSTRING, PCWSTR, w};

macro_rules! assets {
    ($($name:literal $kind:literal),* $(,)?) => {
        &[$((concat!("/", $name), $kind, include_str!(concat!("../../../ui/", $name)))),*]
    };
}
const ASSETS: &[(&str, &str, &str)] = assets![
    "index.html" "text/html",
    "app.css" "text/css",
    "app.js" "text/javascript",
    "app-preview.js" "text/javascript",
    "backdrops.js" "text/javascript",
    "genie.js" "text/javascript",
    "home.js" "text/javascript",
    "catalog.js" "text/javascript",
    "code.js" "text/javascript",
    "codemirror.js" "text/javascript",
    "format.js" "text/javascript",
    "preview.js" "text/javascript",
    "prettier.js" "text/javascript",
    "icons.js" "text/javascript",
    "sheet.js" "text/javascript",
    "box.js" "text/javascript",
    "symbols.js" "text/javascript",
    "themes.js" "text/javascript",
    "theme-menu.js" "text/javascript",
    "icon.svg" "image/svg+xml",
];

const MAX_BODY: usize = 4 << 20;
const MAX_IMAGE: usize = 32 << 20;

pub struct Options {
    pub file: PathBuf,
    pub custom_file: bool,
    pub port: u16,
    pub open: bool,
    /// Keep serving after the last page is closed.
    pub stay: bool,
}

struct Hub {
    options: Options,
    bar: Link,
    start: Link,
    /// The window with the results of a search, which only takes the style.
    search: Link,
    pages: Mutex<Vec<Sender<String>>>,
    css: Mutex<String>,
    status: Mutex<Value>,
    /// A newer version, once one is found.
    newer: Mutex<Option<update::Release>>,
}

pub fn run(options: Options) -> Result<(), String> {
    let (port, open) = (options.port, options.open);
    let css = std::fs::read_to_string(&options.file).map_err(|e| format!("{}: {e}", options.file.display()))?;
    startup::stop_other();
    let start = Instant::now();
    let listener = loop {
        match TcpListener::bind(("127.0.0.1", port)) {
            Ok(l) => break l,
            Err(e) if start.elapsed() > Duration::from_secs(3) => return Err(format!("La porta {port} non è disponibile: {e}")),
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    };
    startup::stop_when_asked();
    // A build made while working on Chisel must not become the one that starts with Windows.
    if startup::is_on() && !cfg!(debug_assertions) {
        // Keep the copy that starts with Windows as new as this one. If this one was installed, it is the one to
        // start: updates replace it, and not a copy made before.
        _ = if update::is_installed() { startup::set(true) } else { startup::install().map(|_| ()) };
    }
    let hub = Arc::new(Hub {
        options,
        bar: Link::new(Target::Taskbar),
        start: Link::new(Target::Start),
        search: Link::new(Target::Search),
        pages: Mutex::default(),
        css: Mutex::new(css),
        status: Mutex::new(json!({ "t": "status", "ok": false, "message": "Mi collego alla barra" })),
        newer: Mutex::default(),
    });
    let url = format!("http://localhost:{port}/");
    println!("Editor: {url}\nStile:  {}", hub.options.file.display());
    // Closing the terminal this was started from must not close Chisel.
    unsafe { _ = FreeConsole() };

    for work in [Hub::keep_connected, Hub::keep_start_connected, Hub::keep_search_connected, Hub::watch_file, Hub::leave_when_unused, Hub::look_for_updates] {
        let hub = hub.clone();
        std::thread::spawn(move || work(&hub));
    }
    let show = move || {
        let url = HSTRING::from(&url);
        let none = PCWSTR::null();
        unsafe { ShellExecuteW(std::ptr::null_mut(), w!("open"), PCWSTR(url.as_ptr()), none, none, 1) };
    };
    if open {
        show();
    }
    let taskbar = hub.clone();
    genie::start(move |message| taskbar.bar.send(message));
    let paused = hub.clone();
    tray::start(move |c| match c {
        tray::Command::Edit => show(),
        tray::Command::Pause => paused.send_css(),
        tray::Command::Check => {
            let hub = paused.clone();
            update::ask(move || hub.find_update());
        }
        tray::Command::Update => {
            let hub = paused.clone();
            update::accept(move || {
                hub.find_update()?;
                hub.update("install")
            });
        }
        tray::Command::Accent => {
            paused.broadcast(&json!({ "t": "accent", "colors": accents() }).to_string());
            paused.send_css();
        }
    });
    // Windows tries IPv6 first for “localhost” and loses a fifth of a second when nobody answers.
    if let Ok(v6) = TcpListener::bind(("::1", port)) {
        let hub = hub.clone();
        std::thread::spawn(move || serve(v6, hub));
    }
    serve(listener, hub);
    Ok(())
}

fn serve(listener: TcpListener, hub: Arc<Hub>) {
    for stream in listener.incoming().flatten() {
        let hub = hub.clone();
        std::thread::spawn(move || _ = hub.answer(stream));
    }
}

impl Hub {
    fn broadcast(&self, line: &str) {
        self.pages.lock().unwrap().retain(|p| p.send(line.into()).is_ok());
    }

    fn set_status(&self, ok: bool, message: &str) {
        let status = json!({ "t": "status", "ok": ok, "message": message });
        let mut old = self.status.lock().unwrap();
        if *old != status {
            self.broadcast(&status.to_string());
            *old = status;
        }
    }

    fn send(&self, message: &Value) -> bool {
        match message["t"].as_str() {
            Some("css") => self.send_both(message["text"].as_str().unwrap_or("")),
            _ if message["start"] == true => self.start.send(message.to_string()),
            _ => self.bar.send(message.to_string()),
        }
    }

    fn send_css(&self) {
        let css = if tray::is_paused() { String::new() } else { self.css.lock().unwrap().clone() };
        self.send_both(&css);
    }

    fn send_both(&self, css: &str) -> bool {
        self.start.send_css(css);
        self.search.send_css(css);
        self.bar.send_css(css)
    }

    /// Explorer can restart at any time; the style comes back with it.
    fn keep_connected(&self) {
        loop {
            let ready = || {
                self.set_status(true, "Collegato alla barra");
                self.send_css();
            };
            let on_line = |line: &str| {
                if !genie::hear(line) {
                    self.broadcast(line);
                }
            };
            match self.bar.hold(ready, on_line) {
                Ok(()) => self.set_status(false, "Explorer si è chiuso, aspetto che torni"),
                Err(e) => self.set_status(false, &e.message),
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    /// The Start menu is an extra: without it, everything else works the same.
    fn keep_start_connected(&self) {
        loop {
            let ready = || {
                self.send_css();
                self.broadcast(r#"{"start":true,"t":"changed"}"#);
            };
            // Its messages look like the taskbar's, so they are marked.
            let held = self.start.hold(ready, |line| {
                if let Some(rest) = line.strip_prefix('{') {
                    self.broadcast(&format!("{{\"start\":true,{rest}"));
                }
            });
            if held.is_ok() {
                self.broadcast(r#"{"start":true,"t":"tree","roots":[]}"#);
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }

    /// Only once the style has something for it.
    fn keep_search_connected(&self) {
        loop {
            if Link::is_for(Target::Search, &self.css.lock().unwrap()) {
                _ = self.search.hold(|| self.send_css(), |_| {});
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }

    fn look_for_updates(&self) {
        if update::is_auto() && update::is_installed() && update::is_due() {
            // Without a connection there is nothing to say: it will be there next time.
            _ = self.find_update();
        }
    }

    /// Looks for a newer version and tells the pages.
    fn find_update(&self) -> Result<(), String> {
        *self.newer.lock().unwrap() = update::check()?;
        self.broadcast(&json!({ "t": "update", "update": self.about_updates() }).to_string());
        Ok(())
    }

    fn about_updates(&self) -> Value {
        let newer = self.newer.lock().unwrap().as_ref().map(|r| r.version.clone());
        json!({ "version": update::VERSION, "newer": newer, "auto": update::is_auto(), "installed": update::is_installed() })
    }

    fn update(&self, what: &str) -> Result<(), String> {
        match what {
            "on" | "off" => update::set_auto(what == "on"),
            "check" => self.find_update(),
            "install" => {
                let newer = self.newer.lock().unwrap().clone();
                update::install(&newer.ok_or("Non ci sono versioni nuove")?, "editor")
            }
            _ => Err("Richiesta sconosciuta".into()),
        }
    }

    /// Once the editor is closed, the light mode takes over and this server goes away.
    fn leave_when_unused(&self) {
        if self.options.stay {
            return;
        }
        let mut unused = 0;
        let mut seen = false;
        loop {
            std::thread::sleep(Duration::from_secs(5));
            // Sending notices the pages that are gone.
            self.broadcast(r#"{"t":"ping"}"#);
            let open = !self.pages.lock().unwrap().is_empty();
            seen |= open;
            unused = if open { 0 } else { unused + 1 };
            // Longer at first: the browser may still be starting.
            if unused >= if seen { 4 } else { 24 } {
                let mut light = std::process::Command::new(std::env::current_exe().unwrap_or_default());
                light.arg("run");
                if self.options.custom_file {
                    light.arg(&self.options.file);
                }
                _ = light.spawn();
                return;
            }
        }
    }

    /// Picks up changes made in another editor.
    fn watch_file(&self) {
        let modified = || std::fs::metadata(&self.options.file).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
        let mut last = modified();
        loop {
            std::thread::sleep(Duration::from_millis(400));
            let now = modified();
            if now == last {
                continue;
            }
            last = now;
            let Ok(text) = std::fs::read_to_string(&self.options.file) else { continue };
            let changed = {
                let mut css = self.css.lock().unwrap();
                let changed = *css != text;
                css.clone_from(&text);
                changed
            };
            if changed {
                self.send_css();
                self.broadcast(&json!({ "t": "file", "text": text }).to_string());
            }
        }
    }

    fn answer(&self, stream: TcpStream) -> std::io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;
        let mut input = BufReader::new(stream.try_clone()?);
        let mut head = input.by_ref().take(32 << 10);
        let mut line = String::new();
        head.read_line(&mut line)?;
        let mut parts = line.split_whitespace();
        let (method, path) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
        let (mut host, mut own, mut length, mut from_page) = (String::new(), false, 0usize, false);
        loop {
            let mut line = String::new();
            if head.read_line(&mut line)? == 0 || line == "\r\n" {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                match name.to_ascii_lowercase().as_str() {
                    "host" => host = value.trim().into(),
                    "content-length" => length = value.trim().parse().unwrap_or(0),
                    // Another site can't send this header without a permission we never give.
                    "x-chisel" => own = true,
                    // Browsers write this one by themselves. It keeps other sites from finding out what is installed.
                    "sec-fetch-site" => from_page = value.trim() == "same-origin",
                    _ => {}
                }
            }
        }
        // Checking the host stops other names from being pointed at this computer.
        if host != format!("localhost:{}", self.options.port) && host != format!("127.0.0.1:{}", self.options.port) {
            return reply(&stream, "403 Forbidden", "text/plain", b"");
        }
        match (method.as_str(), path.as_str()) {
            ("GET", "/events") => self.events(stream),
            ("GET", "/themes") if own => reply(&stream, "200 OK", "application/json", themes::list().to_string().as_bytes()),
            ("POST", "/theme/save" | "/theme/delete") if own && length <= MAX_BODY => {
                let mut body = vec![0; length];
                input.read_exact(&mut body)?;
                let m = serde_json::from_slice(&body).unwrap_or_default();
                match if path == "/theme/save" { themes::save(&m) } else { themes::delete(&m) } {
                    Ok(file) => reply(&stream, "200 OK", "text/plain", file.as_bytes()),
                    Err(e) => reply(&stream, "400 Bad Request", "text/plain", e.as_bytes()),
                }
            }
            ("GET", picture) if from_page && picture.starts_with("/picture/") => {
                let (kind, name) = picture["/picture/".len()..].split_once('/').unwrap_or_default();
                let name = pictures::decode(name);
                let found = match kind {
                    "icon" => pictures::icon(&name),
                    "file" => pictures::file(&name),
                    "wallpaper" => pictures::wallpaper(),
                    _ => None,
                };
                match found {
                    Some((kind, bytes)) => reply_with(&stream, "200 OK", kind, "private, max-age=600", &bytes),
                    None => reply(&stream, "404 Not Found", "text/plain", b""),
                }
            }
            ("POST", what) if own && what.starts_with("/update/") => match self.update(&what["/update/".len()..]) {
                Ok(()) => reply(&stream, "200 OK", "application/json", self.about_updates().to_string().as_bytes()),
                Err(e) => reply(&stream, "500 Internal Server Error", "text/plain", e.as_bytes()),
            },
            ("GET", _) => match ASSETS.iter().find(|(name, ..)| path == *name || path == "/" && *name == "/index.html") {
                Some((name, kind, built_in)) => asset(&stream, kind, name, built_in),
                None => reply(&stream, "404 Not Found", "text/plain", b""),
            },
            ("POST", "/send" | "/css") if own && length <= MAX_BODY => {
                let mut body = vec![0; length];
                input.read_exact(&mut body)?;
                let ok = if path == "/css" {
                    let text = String::from_utf8_lossy(&body).into_owned();
                    // Remembering the text first keeps the file watcher from echoing it.
                    self.css.lock().unwrap().clone_from(&text);
                    // Changing the style is asking to see it.
                    tray::set_paused(false);
                    self.send_css();
                    themes::write(&self.options.file, &text).is_ok()
                } else {
                    serde_json::from_slice(&body).is_ok_and(|m| self.send(&m))
                };
                reply(&stream, if ok { "200 OK" } else { "503 Service Unavailable" }, "text/plain", b"")
            }
            ("POST", image) if own && image.starts_with("/image/") => {
                if length > MAX_IMAGE {
                    return reply(&stream, "413 Content Too Large", "text/plain", "L'immagine supera i 32 MB".as_bytes());
                }
                let mut body = vec![0; length];
                input.read_exact(&mut body)?;
                match save_image(&image["/image/".len()..], &body) {
                    Ok(path) => reply(&stream, "200 OK", "text/plain", path.as_bytes()),
                    Err(e) => reply(&stream, "400 Bad Request", "text/plain", e.as_bytes()),
                }
            }
            ("POST", "/autostart/on" | "/autostart/off" | "/genie/on" | "/genie/off") if own => {
                let set = if path.starts_with("/genie") { genie::set } else { startup::set };
                let done = set(path.ends_with("on"));
                let ok = done.is_ok();
                reply(&stream, if ok { "200 OK" } else { "500 Internal Server Error" }, "text/plain", done.err().unwrap_or_default().as_bytes())
            }
            ("POST", length) if own && length.starts_with("/genie/long/") => {
                let done = genie::set_long(&length["/genie/long/".len()..]);
                reply(&stream, if done.is_ok() { "200 OK" } else { "400 Bad Request" }, "text/plain", done.err().unwrap_or_default().as_bytes())
            }
            // Never a path from the page: only the file being edited.
            ("POST", "/reveal") if own => {
                let ok = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", self.options.file.display())).spawn().is_ok();
                reply(&stream, if ok { "200 OK" } else { "500 Internal Server Error" }, "text/plain", b"")
            }
            ("POST", "/quit") if own => {
                reply(&stream, "200 OK", "text/plain", b"")?;
                startup::quit()
            }
            _ => reply(&stream, "404 Not Found", "text/plain", b""),
        }
    }

    /// Server-sent events: everything the tap says, plus the state of the connection.
    fn events(&self, mut stream: TcpStream) -> std::io::Result<()> {
        write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\r\n")?;
        let (tx, rx): (_, Receiver<String>) = channel();
        let start = json!({
            "t": "start",
            "file": self.options.file.display().to_string(),
            "text": *self.css.lock().unwrap(),
            "autostart": startup::is_on(),
            "genie": genie::is_on(),
            "genieLong": genie::long(),
            "accents": accents(),
            "update": self.about_updates(),
        });
        _ = tx.send(start.to_string());
        _ = tx.send(self.status.lock().unwrap().to_string());
        self.pages.lock().unwrap().push(tx);
        loop {
            match rx.recv_timeout(Duration::from_secs(20)) {
                Ok(line) => write!(stream, "data: {line}\n\n")?,
                Err(RecvTimeoutError::Timeout) => write!(stream, ":\n\n")?, // Notices closed pages.
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
        }
    }
}

/// Windows' accent colors by name, for the editor to show.
fn accents() -> Value {
    accent::NAMES.iter().zip(accent::read()).map(|(name, c)| (name.to_string(), json!(accent::hex(c)))).collect::<serde_json::Map<_, _>>().into()
}

/// Keeps a copy of a picture beside the style, never replacing a different one.
fn save_image(name: &str, bytes: &[u8]) -> Result<String, String> {
    let (stem, kind) = name.rsplit_once('.').ok_or("Il file non ha un'estensione")?;
    if !["png", "jpg", "jpeg", "webp", "gif", "bmp", "ico", "svg"].contains(&kind.to_ascii_lowercase().as_str()) {
        return Err(format!("“.{kind}” non è un'immagine che Windows sa mostrare qui"));
    }
    // Only plain names: nothing that could lead to another folder.
    if stem.is_empty() || !stem.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
        return Err("Nome del file non valido".into());
    }
    let folder = startup::home()?.join("images");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    for n in 1.. {
        let path = folder.join(if n == 1 { name.to_string() } else { format!("{stem}-{n}.{kind}") });
        match std::fs::read(&path) {
            Ok(old) if old != bytes => continue,
            Ok(_) => {}
            Err(_) => std::fs::write(&path, bytes).map_err(|e| e.to_string())?,
        }
        return Ok(path.display().to_string());
    }
    unreachable!()
}

/// Development builds read the page from disk, so a reload is enough to see a change.
fn asset(stream: &TcpStream, kind: &str, name: &str, built_in: &str) -> std::io::Result<()> {
    let live = cfg!(debug_assertions)
        .then(|| std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui").join(name.trim_start_matches('/'))).ok())
        .flatten();
    reply(stream, "200 OK", kind, live.as_deref().unwrap_or(built_in.as_bytes()))
}

fn reply(stream: &TcpStream, status: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    reply_with(stream, status, kind, "no-store", body)
}

fn reply_with(mut stream: &TcpStream, status: &str, kind: &str, keep: &str, body: &[u8]) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: {keep}\r\n\
         X-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'\r\n\
         Connection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}
