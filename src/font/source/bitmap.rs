// SPDX-License-Identifier: GPL-3.0-or-later

//! Rasterized glyph bitmap view.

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
