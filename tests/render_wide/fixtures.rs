// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared terminal, render and pixel-counting helpers.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, Rgb8, SoftwareRenderer, Surface};

pub(super) fn hidden_terminal(cols: usize, rows: usize) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(b"\x1b[?25l");
    terminal
}

pub(super) fn render(terminal: &Terminal) -> Surface {
    SoftwareRenderer::new(CellMetrics::default())
        .render(terminal)
        .expect("render")
}

pub(super) fn count_non_background(surface: &Surface, x0: u32, x1: u32, background: Rgb8) -> usize {
    let mut count = 0_usize;
    for y in 0..surface.height() {
        for x in x0..x1 {
            if surface.pixel(x, y).is_some_and(|pixel| pixel != background) {
                count += 1;
            }
        }
    }
    count
}
