// SPDX-License-Identifier: GPL-3.0-or-later

//! External glyph-source rendering methods.

use crate::error::RenderError;
use crate::font::GlyphSource;
use crate::frame::FrameView;
use crate::metrics::CellMetrics;
use crate::software::{ImageLayer, SoftwareRenderer, pipeline};
use crate::style::Theme;
use crate::surface::Surface;

impl SoftwareRenderer {
    /// Renders `view` using glyphs supplied by `glyphs` and image overlays.
    ///
    /// The surface is laid out with the source's cell width and height plus
    /// this renderer's padding. Glyph bitmaps are composited natively with
    /// 8-bit coverage, clipped to each cell span, with synthetic bold applied
    /// as a one-pixel rightward double-strike. Clusters for which
    /// [`GlyphSource::glyph_for`] returns `None` fall back to the built-in
    /// bitmap glyph.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::InvalidMetrics`] when the source reports a zero
    /// cell width or height, and [`RenderError::TooLarge`] when the resulting
    /// surface exceeds the limits.
    pub fn render_frame_with_glyphs<V: FrameView + ?Sized, G: GlyphSource + ?Sized>(
        &self,
        view: &V,
        theme: Theme,
        glyphs: &mut G,
        images: &[ImageLayer<'_>],
    ) -> Result<Surface, RenderError> {
        let glyph_metrics = glyphs.metrics();
        let metrics = CellMetrics::new(
            glyph_metrics.cell_width,
            glyph_metrics.cell_height,
            self.metrics().padding(),
        )?;
        pipeline::render_with_glyphs(
            view,
            metrics,
            theme,
            glyph_metrics,
            glyphs,
            images,
            self.options(),
            0.0,
        )
    }

    /// Renders `view` with glyphs and a cursor blink phase in `0.0..1.0`.
    pub fn render_frame_with_glyphs_animated<V: FrameView + ?Sized, G: GlyphSource + ?Sized>(
        &self,
        view: &V,
        theme: Theme,
        glyphs: &mut G,
        images: &[ImageLayer<'_>],
        cursor_phase: f32,
    ) -> Result<Surface, RenderError> {
        let glyph_metrics = glyphs.metrics();
        let metrics = CellMetrics::new(
            glyph_metrics.cell_width,
            glyph_metrics.cell_height,
            self.metrics().padding(),
        )?;
        pipeline::render_with_glyphs(
            view,
            metrics,
            theme,
            glyph_metrics,
            glyphs,
            images,
            self.options(),
            cursor_phase,
        )
    }
}
