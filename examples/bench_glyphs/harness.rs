// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal setup, timing and reporting for the benchmark.

use std::hint::black_box;
use std::time::{Duration, Instant};

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{SoftwareRenderer, Theme};

use super::source::BenchSource;

pub(crate) const COLS: usize = 80;
pub(crate) const ROWS: usize = 24;
pub(crate) const TRIALS: usize = 5;

pub(crate) fn terminal_with(text: &str, bold: bool) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(COLS, ROWS));
    terminal.feed(b"\x1b[?25l");
    if bold {
        terminal.feed(b"\x1b[1m");
    }
    for row in 0..ROWS {
        let line = format!("{row:02} {text}");
        terminal.feed_str(&line);
        if row + 1 < ROWS {
            terminal.feed_str("\r\n");
        }
    }
    terminal
}

pub(crate) fn time_frames(
    renderer: &SoftwareRenderer,
    terminal: &Terminal,
    source: &mut BenchSource,
    theme: Theme,
    frames: usize,
) -> Duration {
    let started = Instant::now();
    let mut checksum = 0_usize;
    for _ in 0..frames {
        let surface = renderer
            .render_with_glyphs(terminal, theme, source)
            .expect("render with glyphs");
        checksum = checksum.wrapping_add(surface.pixels().len());
        black_box(surface.pixels().first().copied());
    }
    let elapsed = started.elapsed();
    black_box(checksum);
    elapsed
}

pub(crate) fn report(label: &str, elapsed: Duration, frames: usize) {
    let ms = elapsed.as_secs_f64() * 1e3 / frames as f64;
    let cells = (COLS * ROWS * frames) as f64 / elapsed.as_secs_f64();
    println!("{label}: {ms:.3} ms/frame ({cells:.0} cells/s over {frames} frames)");
}
