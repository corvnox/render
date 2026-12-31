// SPDX-License-Identifier: GPL-3.0-or-later

//! Integer grid metrics for external glyph sources.

/// Integer grid metrics for a [`GlyphSource`](super::GlyphSource).
///
/// `cell_width` and `cell_height` describe one narrow terminal cell. Glyph
/// placement is relative to the baseline, which sits `baseline` pixels below
/// the top of the cell; `ascent` is the font's ascent reported by the source.
/// Terminal fonts normally place the baseline at the ascent. Both cell
/// dimensions must be non-zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlyphMetrics {
    /// Width of one narrow terminal cell in pixels.
    pub cell_width: u32,
    /// Height of one terminal cell in pixels.
    pub cell_height: u32,
    /// Font ascent in pixels from the cell top to the baseline.
    pub ascent: u32,
    /// Baseline y offset in pixels from the cell top.
    pub baseline: u32,
}

impl GlyphMetrics {
    /// Creates metrics whose baseline is placed at `ascent`.
    #[must_use]
    pub const fn new(cell_width: u32, cell_height: u32, ascent: u32) -> Self {
        Self {
            cell_width,
            cell_height,
            ascent,
            baseline: ascent,
        }
    }

    /// Returns a copy with an explicit baseline offset.
    #[must_use]
    pub const fn with_baseline(mut self, baseline: u32) -> Self {
        self.baseline = baseline;
        self
    }
}
