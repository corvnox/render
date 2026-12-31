// SPDX-License-Identifier: GPL-3.0-or-later

//! Additional fake views and glyph sources.

use corvnox_render::{
    CellPos, CellView, CursorView, FrameView, GlyphBitmap, GlyphMetrics, GlyphSource, Rgb8,
};

use super::palette::{BACKGROUND, FOREGROUND};

pub(super) struct HugeView;

impl FrameView for HugeView {
    fn cols(&self) -> usize {
        4096
    }

    fn rows(&self) -> usize {
        2048
    }

    fn cell(&self, _row: usize, _col: usize) -> Option<CellView<'_>> {
        None
    }

    fn default_fg(&self) -> Rgb8 {
        FOREGROUND
    }

    fn default_bg(&self) -> Rgb8 {
        BACKGROUND
    }

    fn palette_color(&self, _index: u8) -> Rgb8 {
        Rgb8::default()
    }

    fn cursor(&self) -> CursorView {
        CursorView::new(CellPos::new(0, 0), 0, Rgb8::default(), false)
    }
}

const DOT: [u8; 1] = [255];

pub(super) struct DotSource {
    pub(super) metrics: GlyphMetrics,
}

impl GlyphSource for DotSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        if cluster == "A" {
            Some(GlyphBitmap::new(1, 1, 0, 0, 4.0, &DOT))
        } else {
            None
        }
    }
}
