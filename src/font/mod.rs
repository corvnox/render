// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in glyph bitmaps and fallback replacement glyph.

mod ascii;
mod fallback;
mod glyph;

pub(crate) use glyph::{Glyph, glyph_for};

mod source;

pub use source::GlyphRasterizer;
