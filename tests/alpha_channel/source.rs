// SPDX-License-Identifier: GPL-3.0-or-later

//! Single-coverage glyph source.

use corvnox_render::{GlyphBitmap, GlyphMetrics, GlyphSource};

pub(super) struct CoverageSource {
    pub(super) metrics: GlyphMetrics,
    pub(super) coverage: [u8; 1],
}

impl GlyphSource for CoverageSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, _cluster: &str) -> Option<GlyphBitmap<'_>> {
        Some(GlyphBitmap::new(1, 1, 0, 0, 4.0, &self.coverage))
    }
}
