// SPDX-License-Identifier: GPL-3.0-or-later

//! Glyph source trait.

use super::bitmap::GlyphBitmap;
use super::metrics::GlyphMetrics;

/// Supplies rasterized glyphs for terminal cells and UI text.
///
/// The renderer queries [`metrics`](GlyphSource::metrics) once per render to
/// lay out the grid, then calls [`glyph_for`](GlyphSource::glyph_for) for each
/// visible cell cluster. The returned bitmap borrows from the source and is
/// consumed immediately, so engines can hand out cached coverage buffers
/// without copying. Rendering remains `no_std` and independent of `std`.
pub trait GlyphSource {
    /// Returns the grid metrics used to place glyphs from this source.
    fn metrics(&self) -> GlyphMetrics;

    /// Looks up a glyph for a terminal cluster or single character.
    ///
    /// Implementations may cache and rasterize on demand and decide how to
    /// substitute missing characters. A blank glyph such as space is returned
    /// as `Some` with an empty bitmap and a positive `advance`. Returning
    /// `None` tells the renderer to draw its built-in bitmap fallback for the
    /// cluster (including wide replacement boxes).
    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>>;
}
