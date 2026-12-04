use std::io::IsTerminal;
use std::sync::{OnceLock, atomic::{AtomicBool, Ordering}};

static COLOR: OnceLock<bool> = OnceLock::new();
static NO_EMOJI: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "windows")]
pub fn enable_utf8() {
    unsafe extern "system" {
        fn SetConsoleOutputCP(wCodePageID: u32) -> i32;
    }
    unsafe { SetConsoleOutputCP(65001); }
}

#[cfg(not(target_os = "windows"))]
pub fn enable_utf8() {}

pub fn use_color() -> bool {
    *COLOR.get_or_init(|| {
        std::io::stdout().is_terminal()
            && std::env::var_os("NO_COLOR").is_none()
            && std::env::var("TERM").map(|t| t != "dumb").unwrap_or(true)
    })
}

pub fn set_no_emoji(v: bool) {
    NO_EMOJI.store(v, Ordering::Relaxed);
}

pub fn use_emoji() -> bool {
    !NO_EMOJI.load(Ordering::Relaxed)
}

pub fn c(code: &'static str) -> &'static str {
    if use_color() { code } else { "" }
}

pub fn e(emoji: &'static str) -> &'static str {
    if use_emoji() { emoji } else { "" }
}
