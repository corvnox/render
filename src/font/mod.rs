// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in glyph bitmaps, fallback replacement glyph, and external sources.

mod ascii;
mod fallback;
mod glyph;
mod source;

pub(crate) use glyph::{Glyph, glyph_for};
pub use source::{GlyphBitmap, GlyphMetrics, GlyphSource};
