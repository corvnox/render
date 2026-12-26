// SPDX-License-Identifier: GPL-3.0-or-later

//! Interface for external glyph rasterisation.

/// Supplies antialiased glyph coverage for terminal cells.
pub trait GlyphRasterizer {
    /// Returns a row-major coverage mask of width * height bytes.
    ///
    /// Coverage ranges from 0 (transparent) to 255 (opaque).
    /// Returning None selects the built-in bitmap fallback.
    fn rasterize(&mut self, text: &str, width: u32, height: u32, bold: bool) -> Option<&[u8]>;
}
