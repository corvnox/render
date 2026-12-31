// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared recording glyph source and terminal helpers.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{GlyphBitmap, GlyphMetrics, GlyphSource, Rgb8};

pub(super) struct EmptySource {
    pub(super) metrics: GlyphMetrics,
    pub(super) seen: Vec<String>,
}

impl GlyphSource for EmptySource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        self.seen.push(cluster.to_string());
        None
    }
}

pub(super) fn hidden_terminal(cols: usize, rows: usize) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(b"\x1b[?25l");
    terminal
}

pub(super) fn count_non_background(
    surface: &corvnox_render::Surface,
    x0: u32,
    x1: u32,
    background: Rgb8,
) -> usize {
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
