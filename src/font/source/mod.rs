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

mod bitmap;
mod metrics;
mod source_trait;

pub use bitmap::GlyphBitmap;
pub use metrics::GlyphMetrics;
pub use source_trait::GlyphSource;
