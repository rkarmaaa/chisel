//! The language Chisel speaks. English, unless the person chose Italian.

use std::sync::atomic::{AtomicBool, Ordering};

static ITALIAN: AtomicBool = AtomicBool::new(false);

/// `it`, or anything else for English.
pub fn set(code: &str) {
    ITALIAN.store(code == "it", Ordering::Relaxed);
}

pub fn is_italian() -> bool {
    ITALIAN.load(Ordering::Relaxed)
}

pub fn code() -> &'static str {
    if is_italian() { "it" } else { "en" }
}

/// A text in both languages, with the same values in it: `say!("No {name}", "Manca {name}")`. What has no name of its own
/// comes after a semicolon.
#[macro_export]
macro_rules! say {
    ($en:literal, $it:literal $(; $($value:tt)*)?) => {
        if $crate::lang::is_italian() { format!($it $(, $($value)*)?) } else { format!($en $(, $($value)*)?) }
    };
}
