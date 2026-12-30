//! Chisel: live, CSS-like styling for the Windows 11 taskbar.

#[allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, clippy::all)]
mod bindings;
mod server;
mod tap;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const HELP: &str = "\
Chisel: stili dal vivo per la barra delle applicazioni di Windows 11

  chisel dev [file.css] [--port N] [--no-open]   apre l'inspector nel browser
  chisel run [file.css]                          applica lo stile e resta in ascolto

Senza un file usa .chisel\\style.css nella tua cartella utente.
Quando Chisel si chiude, la barra torna com'era.";

const STARTER: &str = include_str!("../../../ui/starter.css");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("inject") if args.len() == 4 => tap::inject(args[1].parse().unwrap_or(0), &args[2], &args[3]),
        Some("probe") => probe(&args[1..]),
        Some("dev") => dev(&args[1..]),
        Some("run") => run(&args[1..]),
        _ => {
            println!("{HELP}");
            Ok(())
        }
    };
    if let Err(e) = result {
        eprintln!("chisel: {e}");
        std::process::exit(1);
    }
}

fn style_file(arg: Option<&String>) -> Result<PathBuf, String> {
    let path = match arg {
        Some(p) => std::path::absolute(p).map_err(|e| e.to_string())?,
        // Not AppData: apps installed as packages see a private copy of that folder.
        None => PathBuf::from(std::env::var_os("USERPROFILE").ok_or("USERPROFILE non è definita")?).join(".chisel/style.css"),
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
    let mut port = 7411;
    let mut open = true;
    let mut file = None;
    let mut args = args.iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--port" => port = args.next().and_then(|p| p.parse().ok()).ok_or("--port vuole un numero")?,
            "--no-open" => open = false,
            _ => file = Some(a),
        }
    }
    server::run(style_file(file)?, port, open)
}

/// The everyday mode: no server and no polling, just one thread waiting on the pipe.
fn run(args: &[String]) -> Result<(), String> {
    let file = style_file(args.first())?;
    loop {
        match tap::connect() {
            Ok(pipe) => {
                let css = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
                if pipe.send(&serde_json::json!({ "t": "css", "text": css }).to_string()).is_ok() {
                    _ = pipe.read_lines(|_| {});
                }
            }
            Err(e) if e.busy => return Err(e.message),
            Err(_) => {}
        }
        // Explorer restarted, or isn't up yet.
        std::thread::sleep(Duration::from_secs(1));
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
