// SPDX-License-Identifier: GPL-3.0-or-later

//! Recording glyph source used by option tests.

use corvnox_render::{GlyphBitmap, GlyphMetrics, GlyphSource};

const FULL: [u8; 1] = [255];

pub(super) struct PixelSource {
    pub(super) metrics: GlyphMetrics,
    pub(super) seen: usize,
}

impl GlyphSource for PixelSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, _cluster: &str) -> Option<GlyphBitmap<'_>> {
        self.seen += 1;
        Some(GlyphBitmap::new(1, 1, 0, 0, 8.0, &FULL))
    }
}
