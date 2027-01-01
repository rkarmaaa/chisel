//! A connection to the taskbar or the Start menu that outlives their restarts.

use crate::{accent, extras};
use crate::tap::{self, ConnectError, Target};
use chisel_core::lang;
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

    /// Whether a style has anything for this one. What it leaves alone costs nothing.
    pub fn is_for(target: Target, css: &str) -> bool {
        match target {
            Target::Taskbar => true,
            Target::Start => css.contains("StartMenu"),
            Target::Search => css.contains("StartMenu") && ["#AcrylicBorder", "#SearchArea", "#SearchBoxToggleButton", "#SearchIcon", "#PlaceholderText"].iter().any(|n| css.contains(n)),
        }
    }

    pub fn is(&self, target: Target) -> bool {
        self.target == target
    }

    /// Queues a message. Never waits, so a busy Start menu can't hold up the taskbar.
    pub fn send(&self, message: String) -> bool {
        self.out.lock().unwrap().as_ref().is_some_and(|out| out.send(message).is_ok())
    }

    /// `plain` is the bar as Windows has it, without the bin and the rest either.
    pub fn send_css(&self, css: &str, plain: bool) -> bool {
        let extras = (self.target == Target::Taskbar && !plain).then(extras::wanted);
        if let Some(picture) = extras.as_ref().and_then(|_| extras::bin_message()) {
            self.send(picture);
        }
        self.send(json!({ "t": "css", "lang": lang::code(), "extras": extras, "text": accent::fill(css, &accent::read()), "start": self.target == Target::Start, "search": self.target == Target::Search }).to_string())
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
