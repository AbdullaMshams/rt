//! Small hand-rolled ANSI terminal output for a themed CLI presentation —
//! no crates, just raw escape codes (same approach as 0-shell's `theme.rs`).
//! Everything here writes to stderr, so stdout stays a clean .ppm stream.

use std::io::{self, Write};
use std::time::Duration;

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const CYAN: &str = "\x1b[36m";
const YELLOW: &str = "\x1b[33m";
const GREEN: &str = "\x1b[32m";

const BAR_WIDTH: usize = 24;

pub fn print_banner() {
    eprintln!("{BOLD}{CYAN}rt{RESET}{DIM} — a hand-rolled ray tracer{RESET}");
}

pub fn print_render_info(summary: &str) {
    eprintln!("{DIM}scene ▸{RESET} {YELLOW}{summary}{RESET}");
}

/// Redraws a single progress line in place using `\r`, so the terminal
/// shows one live-updating bar instead of one line per row rendered.
pub fn print_progress(row: usize, height: usize) {
    let fraction = (row + 1) as f64 / height.max(1) as f64;
    let filled = (fraction * BAR_WIDTH as f64).round() as usize;
    let bar: String = "█".repeat(filled) + &"░".repeat(BAR_WIDTH.saturating_sub(filled));
    eprint!("\r{DIM}rendering{RESET} [{GREEN}{bar}{RESET}] {:>3}%", (fraction * 100.0) as u32);
    let _ = io::stderr().flush();
}

pub fn print_progress_done(_height: usize) {
    let bar: String = "█".repeat(BAR_WIDTH);
    eprintln!("\r{DIM}rendering{RESET} [{GREEN}{bar}{RESET}] 100%");
}

pub fn print_done(out_path: Option<&str>, elapsed: Duration) {
    let dest = out_path.unwrap_or("stdout");
    eprintln!("{BOLD}{GREEN}done{RESET} {DIM}→{RESET} {dest} {DIM}in {:.2}s{RESET}", elapsed.as_secs_f64());
}
