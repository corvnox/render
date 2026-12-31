// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure render feature options for geometric Unicode sprites and cursor motion.

/// Cursor blink presentation style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CursorBlink {
    /// Smooth compression/expansion pulse inside the cursor cell (default).
    #[default]
    Compress,
    /// Classic on/off blink.
    Blink,
    /// No animation; always full size.
    Steady,
    /// Inverse smooth pulse: expands from small to full.
    Expand,
}

/// Selects which built-in geometric glyph ranges are drawn as dynamic sprites
/// and how the cursor blinks.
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
    /// Cursor blink animation style.
    pub cursor_blink: CursorBlink,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            prefer_font: false,
            box_drawing: true,
            block_elements: true,
            braille: true,
            cursor_blink: CursorBlink::Compress,
        }
    }
}
