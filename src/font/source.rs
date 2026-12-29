// SPDX-License-Identifier: GPL-3.0-or-later

//! Public contract for external rasterized glyph sources.
//!
//! `corvnox-render` never loads font files or depends on a font crate. An
//! embedder that owns a font engine (for example the std-based `fonts` crate)
//! implements [`GlyphSource`] and passes it to
//! [`SoftwareRenderer::render_with_glyphs`](crate::SoftwareRenderer::render_with_glyphs).
//! The default [`SoftwareRenderer::render`](crate::SoftwareRenderer::render)
//! and [`SoftwareRenderer::render_themed`](crate::SoftwareRenderer::render_themed)
//! paths keep using the built-in bitmap font and never call this trait.

/// Integer grid metrics for a [`GlyphSource`].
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

/// A rasterized glyph bitmap with 8-bit coverage and baseline-relative offsets.
///
/// # Coordinate convention
///
/// `left` and `top` are pixel offsets from the baseline origin (the pen
/// position on the baseline) to the bitmap's top-left corner. X grows right and
/// y grows down, so `top` is normally negative for glyphs above the baseline.
/// For a cell whose top-left corner is `(cell_x, cell_y)`, bitmap pixel
/// `(gx, gy)` is composited at:
///
/// ```text
/// x = cell_x + left + gx
/// y = cell_y + baseline + top + gy
/// ```
///
/// `coverage` is a row-major, top-to-bottom array of linear alpha values:
/// `0` is transparent and `255` is fully covered. An empty bitmap
/// (`width == 0` or `height == 0`, with empty coverage) draws nothing; the
/// renderer still respects a blank glyph's `advance`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphBitmap<'a> {
    /// Bitmap width in pixels.
    pub width: u32,
    /// Bitmap height in pixels.
    pub height: u32,
    /// Horizontal offset from the baseline origin to the bitmap's left edge.
    pub left: i32,
    /// Vertical offset from the baseline origin to the bitmap's top edge.
    pub top: i32,
    /// Pen advance in pixels reported by the source font.
    pub advance: f32,
    /// Row-major coverage values; the first `width * height` entries are used.
    pub coverage: &'a [u8],
}

impl<'a> GlyphBitmap<'a> {
    /// Creates a borrowed glyph bitmap view without allocating or copying.
    #[must_use]
    pub const fn new(
        width: u32,
        height: u32,
        left: i32,
        top: i32,
        advance: f32,
        coverage: &'a [u8],
    ) -> Self {
        Self {
            width,
            height,
            left,
            top,
            advance,
            coverage,
        }
    }

    /// Returns `true` when the bitmap has no drawable pixels.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Returns the coverage at `(x, y)`, or `0` when outside the bitmap.
    #[must_use]
    pub fn coverage_at(&self, x: u32, y: u32) -> u8 {
        if x >= self.width || y >= self.height {
            return 0;
        }
        let index = usize::try_from(y)
            .ok()
            .and_then(|row| row.checked_mul(self.width as usize))
            .and_then(|row| row.checked_add(x as usize));
        index
            .and_then(|index| self.coverage.get(index))
            .copied()
            .unwrap_or(0)
    }
}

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
