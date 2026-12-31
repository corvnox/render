// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared mock glyph source and terminal fixtures.

use std::collections::HashMap;

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{GlyphBitmap, GlyphMetrics, GlyphSource, Rgb8, Surface, Theme};

pub(super) fn alpha_at(surface: &Surface, x: u32, y: u32) -> u8 {
    let index = ((y * surface.width() + x) * 4 + 3) as usize;
    surface.rgba()[index]
}

pub(super) struct OwnedGlyph {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) left: i32,
    pub(super) top: i32,
    pub(super) advance: f32,
    pub(super) coverage: Vec<u8>,
}

pub(super) struct MockSource {
    metrics: GlyphMetrics,
    glyphs: HashMap<String, OwnedGlyph>,
}

impl MockSource {
    pub(super) fn new(metrics: GlyphMetrics) -> Self {
        Self {
            metrics,
            glyphs: HashMap::new(),
        }
    }

    pub(super) fn insert(&mut self, cluster: &str, glyph: OwnedGlyph) {
        self.glyphs.insert(cluster.to_string(), glyph);
    }
}

impl GlyphSource for MockSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        let glyph = self.glyphs.get(cluster)?;
        Some(GlyphBitmap::new(
            glyph.width,
            glyph.height,
            glyph.left,
            glyph.top,
            glyph.advance,
            &glyph.coverage,
        ))
    }
}

pub(super) fn hidden_terminal(cols: usize, rows: usize) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(b"\x1b[?25l");
    terminal
}

pub(super) fn contrast_theme() -> Theme {
    Theme {
        background: Some(Rgb8::new(0, 0, 0)),
        foreground: Some(Rgb8::new(255, 255, 255)),
        cursor: None,
    }
}
