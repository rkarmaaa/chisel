//! The tap's end of the pipe: one client at a time.

use crate::engine::State;
use crate::ui;
use chisel_core::pipe::Pipe;
use serde_json::{Value, json};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows_core::HRESULT;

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
        ui::post(State::reset);
        *CLIENT.lock().unwrap() = None;
        _ = writer.join();
    }
}

fn handle(m: Value) {
    let sent = ui::post(move |s| s.command(&m));
    if !sent {
        emit(json!({ "t": "error", "message": chisel_core::say!("The taskbar isn't ready yet", "La barra non è ancora pronta") }));
    }
}
