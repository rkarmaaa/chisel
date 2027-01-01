//! The tap's end of the pipe: one client at a time.

use crate::engine::State;
use crate::ui;
use chisel_core::pipe::Pipe;
use serde_json::{Value, json};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows_core::HRESULT;

/// The last style and the last picture of the bin that came from the client.
static LASTING: Mutex<Vec<Value>> = Mutex::new(vec![]);
static CLIENT: Mutex<Option<Sender<String>>> = Mutex::new(None);

/// Queues a message for the client. Never blocks, so the UI thread can call it.
pub fn emit(message: Value) {
    if let Some(tx) = &*CLIENT.lock().unwrap() {
        _ = tx.send(message.to_string());
    }
}

pub fn run(name: &str, advised: HRESULT) {
    loop {
        let Ok(pipe) = Pipe::accept(name) else {
            std::thread::sleep(Duration::from_secs(1));
            continue;
        };
        let pipe = Arc::new(pipe);
        let (tx, rx) = channel::<String>();
        *CLIENT.lock().unwrap() = Some(tx);
        let out = pipe.clone();
        let writer = std::thread::spawn(move || {
            for line in rx {
                if out.send(&line).is_err() {
                    break;
                }
            }
        });
        emit(json!({ "t": "hello", "version": env!("CARGO_PKG_VERSION"), "advised": advised.0 }));
        _ = pipe.read_lines(|line| {
            if let Ok(m) = serde_json::from_str::<Value>(line) {
                handle(m);
            }
        });
        // The host is gone, so the taskbar goes back to how Windows drew it.
        LASTING.lock().unwrap().clear();
        ui::post(State::reset);
        *CLIENT.lock().unwrap() = None;
        _ = writer.join();
    }
}

/// Does once more what has to hold for elements that are only known now.
pub fn say_again() {
    let all = std::mem::take(&mut *LASTING.lock().unwrap());
    all.into_iter().for_each(handle);
}

fn handle(m: Value) {
    if matches!(m["t"].as_str(), Some("css" | "bin")) {
        let mut all = LASTING.lock().unwrap();
        all.retain(|old| old["t"] != m["t"]);
        all.push(m.clone());
    }
    let sent = ui::post(move |s| s.command(&m));
    if !sent {
        emit(json!({ "t": "error", "message": chisel_core::say!("The taskbar isn't ready yet", "La barra non è ancora pronta") }));
    }
}
