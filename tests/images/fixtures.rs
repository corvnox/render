// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared terminal, theme and glyph-source fixtures.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{
    CellMetrics, GlyphBitmap, GlyphMetrics, GlyphSource, Rgb8, SoftwareRenderer, Theme,
};

pub(super) fn background() -> Rgb8 {
    Rgb8::new(10, 20, 30)
}

pub(super) fn foreground() -> Rgb8 {
    Rgb8::new(255, 255, 255)
}

pub(super) fn theme() -> Theme {
    Theme {
        background: Some(background()),
        foreground: Some(foreground()),
        cursor: None,
    }
}

pub(super) fn hidden_terminal(cols: usize, rows: usize) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(b"\x1b[?25l");
    terminal
}

pub(super) fn renderer() -> SoftwareRenderer {
    SoftwareRenderer::new(CellMetrics::default())
}

pub(super) struct FallbackSource {
    pub(super) metrics: GlyphMetrics,
}

impl GlyphSource for FallbackSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, _cluster: &str) -> Option<GlyphBitmap<'_>> {
        None
    }
}

pub(super) struct DotSource {
    pub(super) metrics: GlyphMetrics,
}

const FULL_COVERAGE: [u8; 1] = [255];

impl GlyphSource for DotSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        if cluster == "A" {
            Some(GlyphBitmap::new(1, 1, 0, 0, 4.0, &FULL_COVERAGE))
        } else {
            None
        }
    }
}
