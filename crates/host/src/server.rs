//! The development server behind the inspector. It only listens on this computer, and only
//! answers pages it served itself.

use crate::bindings::*;
use crate::tap;
use chisel_core::pipe::Pipe;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};
use windows_core::{HSTRING, PCWSTR, w};

const MAX_BODY: usize = 4 << 20;

struct Hub {
    file: PathBuf,
    port: u16,
    pipe: Mutex<Option<Arc<Pipe>>>,
    pages: Mutex<Vec<Sender<String>>>,
    css: Mutex<String>,
    status: Mutex<Value>,
}

pub fn run(file: PathBuf, port: u16, open: bool) -> Result<(), String> {
    let css = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("La porta {port} non è disponibile: {e}"))?;
    let hub = Arc::new(Hub {
        file,
        port,
        pipe: Mutex::new(None),
        pages: Mutex::default(),
        css: Mutex::new(css),
        status: Mutex::new(json!({ "t": "status", "ok": false, "message": "Mi collego alla barra" })),
    });
    let url = format!("http://localhost:{port}/");
    println!("Inspector: {url}\nStile:     {}\nCtrl+C chiude Chisel e ripristina la barra.", hub.file.display());

    let h = hub.clone();
    std::thread::spawn(move || h.keep_connected());
    let h = hub.clone();
    std::thread::spawn(move || h.watch_file());
    if open {
        let url = HSTRING::from(&url);
        let none = PCWSTR::null();
        unsafe { ShellExecuteW(std::ptr::null_mut(), w!("open"), PCWSTR(url.as_ptr()), none, none, 1) };
    }
    for stream in listener.incoming().flatten() {
        let hub = hub.clone();
        std::thread::spawn(move || _ = hub.answer(stream));
    }
    Ok(())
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
        let pipe = self.pipe.lock().unwrap().clone();
        pipe.is_some_and(|p| p.send(&message.to_string()).is_ok())
    }

    fn send_css(&self) {
        let css = self.css.lock().unwrap().clone();
        self.send(&json!({ "t": "css", "text": css }));
    }

    /// Explorer can restart at any time; the style comes back with it.
    fn keep_connected(&self) {
        loop {
            match tap::connect() {
                Ok(pipe) => {
                    let pipe = Arc::new(pipe);
                    *self.pipe.lock().unwrap() = Some(pipe.clone());
                    self.set_status(true, "Collegato alla barra");
                    self.send_css();
                    _ = pipe.read_lines(|line| self.broadcast(line));
                    *self.pipe.lock().unwrap() = None;
                    self.set_status(false, "Explorer si è chiuso, aspetto che torni");
                }
                Err(e) => self.set_status(false, &e.message),
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    /// Picks up changes made in another editor.
    fn watch_file(&self) {
        let modified = || std::fs::metadata(&self.file).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
        let mut last = modified();
        loop {
            std::thread::sleep(Duration::from_millis(400));
            let now = modified();
            if now == last {
                continue;
            }
            last = now;
            let Ok(text) = std::fs::read_to_string(&self.file) else { continue };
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
        if host != format!("localhost:{}", self.port) && host != format!("127.0.0.1:{}", self.port) {
            return reply(&stream, "403 Forbidden", "text/plain", b"");
        }
        match (method.as_str(), path.as_str()) {
            ("GET", "/") => asset(&stream, "text/html", "index.html", include_str!("../../../ui/index.html")),
            ("GET", "/app.css") => asset(&stream, "text/css", "app.css", include_str!("../../../ui/app.css")),
            ("GET", "/app.js") => asset(&stream, "text/javascript", "app.js", include_str!("../../../ui/app.js")),
            ("GET", "/sheet.js") => asset(&stream, "text/javascript", "sheet.js", include_str!("../../../ui/sheet.js")),
            ("GET", "/icon.svg") => asset(&stream, "image/svg+xml", "icon.svg", include_str!("../../../ui/icon.svg")),
            ("GET", "/events") => self.events(stream),
            ("POST", "/send" | "/css") if own && length <= MAX_BODY => {
                let mut body = vec![0; length];
                input.read_exact(&mut body)?;
                let ok = if path == "/css" {
                    let text = String::from_utf8_lossy(&body).into_owned();
                    // Remembering the text first keeps the file watcher from echoing it.
                    self.css.lock().unwrap().clone_from(&text);
                    self.send_css();
                    std::fs::write(&self.file, text).is_ok()
                } else {
                    serde_json::from_slice(&body).is_ok_and(|m| self.send(&m))
                };
                reply(&stream, if ok { "200 OK" } else { "503 Service Unavailable" }, "text/plain", b"")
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
            "file": self.file.display().to_string(),
            "text": *self.css.lock().unwrap(),
            "properties": chisel_core::map::PROPERTIES,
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

/// Development builds read the page from disk, so a reload is enough to see a change.
fn asset(stream: &TcpStream, kind: &str, name: &str, built_in: &str) -> std::io::Result<()> {
    let live = cfg!(debug_assertions)
        .then(|| std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui").join(name)).ok())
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
