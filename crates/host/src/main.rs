//! Chisel: live, CSS-like styling for the Windows 11 taskbar.
#![windows_subsystem = "windows"] // No console window; output still reaches a terminal.

#[allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, clippy::all)]
mod bindings;
mod server;
mod startup;
mod tap;
mod tray;

use std::path::PathBuf;
use chisel_core::pipe::Pipe;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows_core::{HSTRING, PCWSTR, w};

const HELP: &str = "\
Chisel: stili dal vivo per la barra delle applicazioni di Windows 11

  chisel                         apre l'editor nel browser
  chisel run [file.css]          applica lo stile, senza editor
  chisel stop                    chiude Chisel e ripristina la barra
  chisel autostart on|off        avvio insieme a Windows

  chisel dev [file.css] [--port N] [--no-open] [--stay]

Senza un file usa .chisel\\style.css nella tua cartella utente.";

const STARTER: &str = include_str!("../../../ui/starter.css");

fn main() {
    unsafe { _ = bindings::AttachConsole(u32::MAX) };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    let result = match args.first().map(String::as_str) {
        None => dev(&[]),
        Some("inject") if args.len() == 4 => tap::inject(args[1].parse().unwrap_or(0), &args[2], &args[3]),
        Some("probe") => probe(rest),
        Some("dev") => dev(rest),
        Some("run") => run(rest),
        Some("stop") => {
            startup::stop_other();
            Ok(())
        }
        Some("autostart") => autostart(rest),
        _ => {
            println!("{HELP}");
            Ok(())
        }
    };
    if let Err(e) = result {
        eprintln!("chisel: {e}");
        // Started with a double click there is no terminal to read.
        if args.is_empty() {
            let text = HSTRING::from(&e);
            unsafe { bindings::MessageBoxW(std::ptr::null_mut(), PCWSTR(text.as_ptr()), w!("Chisel"), 0x10) };
        }
        std::process::exit(1);
    }
}

fn autostart(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("on") => startup::set(true)?,
        Some("off") => startup::set(false)?,
        _ => {}
    }
    println!("Avvio con Windows: {}", if startup::is_on() { "attivo" } else { "disattivato" });
    Ok(())
}

fn style_file(arg: Option<&String>) -> Result<PathBuf, String> {
    let path = match arg {
        Some(p) => std::path::absolute(p).map_err(|e| e.to_string())?,
        None => startup::home()?.join("style.css"),
    };
    if !path.exists() {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, STARTER).map_err(|e| format!("Non riesco a creare {}: {e}", path.display()))?;
    }
    Ok(path)
}

fn dev(args: &[String]) -> Result<(), String> {
    let mut options = server::Options { file: PathBuf::new(), custom_file: false, port: 7411, open: true, stay: false };
    let mut file = None;
    let mut args = args.iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--port" => options.port = args.next().and_then(|p| p.parse().ok()).ok_or("--port vuole un numero")?,
            "--no-open" => options.open = false,
            "--stay" => options.stay = true,
            _ => file = Some(a),
        }
    }
    options.custom_file = file.is_some();
    options.file = style_file(file)?;
    server::run(options)
}

/// The everyday mode: no server and no polling, just threads waiting on the pipe, for a click
/// on the icon and for `stop`.
fn run(args: &[String]) -> Result<(), String> {
    let file = style_file(args.first())?;
    startup::stop_other();
    std::thread::sleep(Duration::from_millis(200));
    startup::stop_when_asked();

    let current: Arc<Mutex<Option<Arc<Pipe>>>> = Arc::default();
    let apply = {
        let (file, current) = (file.clone(), current.clone());
        move || {
            let pipe = current.lock().unwrap().clone();
            let css = if tray::is_paused() { Ok(String::new()) } else { std::fs::read_to_string(&file) };
            if let (Some(pipe), Ok(css)) = (pipe, css) {
                _ = pipe.send(&serde_json::json!({ "t": "css", "text": css }).to_string());
            }
        }
    };
    let custom = args.first().map(|_| file);
    let resume = apply.clone();
    tray::start(move |c| match c {
        tray::Command::Pause => resume(),
        // The editor asks this process to leave once it is up.
        tray::Command::Edit => {
            let mut editor = std::process::Command::new(std::env::current_exe().unwrap_or_default());
            _ = editor.arg("dev").args(&custom).spawn();
        }
    });

    let start = Instant::now();
    let mut short = 0;
    loop {
        match tap::connect() {
            Ok(pipe) => {
                // Closing the terminal this was started from must not close Chisel.
                unsafe { _ = bindings::FreeConsole() };
                let (pipe, since) = (Arc::new(pipe), Instant::now());
                *current.lock().unwrap() = Some(pipe.clone());
                apply();
                _ = pipe.read_lines(|_| {});
                *current.lock().unwrap() = None;
                // If Explorer keeps closing just after getting the style, the style may be why.
                short = if since.elapsed() < Duration::from_secs(60) { short + 1 } else { 0 };
                if short == 2 {
                    tray::pause_because("La barra si è riavviata due volte di fila, quindi ho sospeso il tuo stile.");
                }
            }
            // The copy that ran before may need a moment to leave.
            Err(e) if e.busy && start.elapsed() > Duration::from_secs(5) => {
                tray::remove();
                return Err(e.message);
            }
            Err(_) => {}
        }
        // Explorer restarted, or isn't up yet.
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Sends each argument as one message and prints the replies. Useful while working on the tap.
fn probe(messages: &[String]) -> Result<(), String> {
    let pipe = Arc::new(tap::connect().map_err(|e| e.message)?);
    let reader = pipe.clone();
    std::thread::spawn(move || _ = reader.read_lines(|l| println!("{l}")));
    for m in messages {
        match m.strip_prefix("sleep ") {
            Some(ms) => std::thread::sleep(Duration::from_millis(ms.parse().unwrap_or(0))),
            None => pipe.send(m).map_err(|e| e.to_string())?,
        }
    }
    Ok(())
}
