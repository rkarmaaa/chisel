//! The development server behind the inspector. It only listens on this computer, and only
//! answers pages it served itself.

use crate::bindings::*;
use crate::link::Link;
use crate::tap::Target;
use crate::{accent, startup, themes, tray};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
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
    "catalog.js" "text/javascript",
    "code.js" "text/javascript",
    "codemirror.js" "text/javascript",
    "format.js" "text/javascript",
    "preview.js" "text/javascript",
    "prettier.js" "text/javascript",
    "icons.js" "text/javascript",
    "sheet.js" "text/javascript",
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
    pages: Mutex<Vec<Sender<String>>>,
    css: Mutex<String>,
    status: Mutex<Value>,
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
    if startup::is_on() {
        // Keep the copy that starts with Windows as new as this one.
        _ = startup::install();
    }
    let hub = Arc::new(Hub {
        options,
        bar: Link::new(Target::Taskbar),
        start: Link::new(Target::Start),
        pages: Mutex::default(),
        css: Mutex::new(css),
        status: Mutex::new(json!({ "t": "status", "ok": false, "message": "Mi collego alla barra" })),
    });
    let url = format!("http://localhost:{port}/");
    println!("Editor: {url}\nStile:  {}", hub.options.file.display());
    // Closing the terminal this was started from must not close Chisel.
    unsafe { _ = FreeConsole() };

    for work in [Hub::keep_connected, Hub::keep_start_connected, Hub::watch_file, Hub::leave_when_unused] {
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
    let paused = hub.clone();
    tray::start(move |c| match c {
        tray::Command::Edit => show(),
        tray::Command::Pause => paused.send_css(),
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
        self.bar.send_css(css)
    }

    /// Explorer can restart at any time; the style comes back with it.
    fn keep_connected(&self) {
        loop {
            let ready = || {
                self.set_status(true, "Collegato alla barra");
                self.send_css();
            };
            match self.bar.hold(ready, |line| self.broadcast(line)) {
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
        let (mut host, mut own, mut length) = (String::new(), false, 0usize);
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
            ("POST", "/autostart/on" | "/autostart/off") if own => {
                let done = startup::set(path.ends_with("on"));
                let ok = done.is_ok();
                reply(&stream, if ok { "200 OK" } else { "500 Internal Server Error" }, "text/plain", done.err().unwrap_or_default().as_bytes())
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
            "accents": accents(),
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
    if !["png", "jpg", "jpeg", "webp", "gif", "bmp", "ico"].contains(&kind.to_ascii_lowercase().as_str()) {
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

fn reply(mut stream: &TcpStream, status: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'\r\n\
         Connection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}
