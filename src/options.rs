// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure render feature options for geometric Unicode sprites.

/// Selects which built-in geometric glyph ranges are drawn as dynamic sprites.
///
/// By default (`prefer_font = false`) enabled ranges are drawn as compact
/// cell-exact geometry even when a system [`GlyphSource`](crate::GlyphSource)
/// is available. Set `prefer_font = true` to prefer the font glyph for those
/// ranges and use the geometric sprites only when the source declines a
/// cluster. Without a glyph source the built-in bitmap font lacks these
/// ranges, so enabled sprites are used directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RenderOptions {
    /// Prefer the glyph source for box/block/braille glyphs when it provides one.
    pub prefer_font: bool,
    /// Draw box-drawing characters (`U+2500..=U+257F`) as geometry.
    pub box_drawing: bool,
    /// Draw block elements and shades (`U+2580..=U+259F`) as geometry.
    pub block_elements: bool,
    /// Draw braille patterns (`U+2800..=U+28FF`) as geometry.
    pub braille: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            prefer_font: false,
            box_drawing: true,
            block_elements: true,
            braille: true,
        }
    }
}
