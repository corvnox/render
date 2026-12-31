// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared terminal, rendering and hash helpers.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, Rgb8, SoftwareRenderer, Surface};

pub(super) const SNAPSHOT_HASH: u64 = 7349113920667472293;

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

pub(super) fn count_color(surface: &Surface, color: Rgb8) -> usize {
    surface
        .pixels()
        .iter()
        .filter(|pixel| **pixel == color)
        .count()
}

pub(super) fn fnv1a(surface: &Surface) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for pixel in surface.pixels() {
        for byte in [pixel.r, pixel.g, pixel.b] {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}
