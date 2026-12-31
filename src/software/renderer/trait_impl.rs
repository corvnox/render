// SPDX-License-Identifier: GPL-3.0-or-later

//! Object-safe renderer trait implementation.

use crate::error::RenderError;
use crate::font::GlyphSource;
use crate::frame::FrameView;
use crate::metrics::CellMetrics;
use crate::renderer::Renderer;
use crate::software::{ImageLayer, SoftwareRenderer, pipeline};
use crate::style::Theme;
use crate::surface::Surface;

impl Renderer for SoftwareRenderer {
    fn render_frame(
        &self,
        view: &dyn FrameView,
        theme: Theme,
        images: &[ImageLayer<'_>],
    ) -> Result<Surface, RenderError> {
        pipeline::render(view, self.metrics(), theme, images, self.options(), 0.0)
    }

    fn render_frame_with_glyphs(
        &self,
        view: &dyn FrameView,
        theme: Theme,
        glyphs: &mut dyn GlyphSource,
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
}
