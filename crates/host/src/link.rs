//! A connection to the taskbar or the Start menu that outlives their restarts.

use crate::accent;
use crate::tap::{self, ConnectError, Target};
use serde_json::json;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};

pub struct Link {
    target: Target,
    out: Mutex<Option<Sender<String>>>,
}

impl Link {
    pub fn new(target: Target) -> Self {
        Self { target, out: Mutex::default() }
    }

    /// Queues a message. Never waits, so a busy Start menu can't hold up the taskbar.
    pub fn send(&self, message: String) -> bool {
        self.out.lock().unwrap().as_ref().is_some_and(|out| out.send(message).is_ok())
    }

    pub fn send_css(&self, css: &str) -> bool {
        self.send(json!({ "t": "css", "text": accent::fill(css, &accent::read()), "start": self.target == Target::Start }).to_string())
    }

    /// Connects, then passes on what the other side says until it goes away.
    pub fn hold(&self, ready: impl FnOnce(), on_line: impl FnMut(&str)) -> Result<(), ConnectError> {
        let pipe = Arc::new(tap::connect(self.target)?);
        let (tx, rx) = channel::<String>();
        let out = pipe.clone();
        let writer = std::thread::spawn(move || {
            for message in rx {
                if out.send(&message).is_err() {
                    break;
                }
            }
        });
        *self.out.lock().unwrap() = Some(tx);
        ready();
        _ = pipe.read_lines(on_line);
        *self.out.lock().unwrap() = None;
        _ = writer.join();
        Ok(())
    }
}
