// SPDX-License-Identifier: GPL-3.0-or-later

//! Public software renderer: read-only frame view to pixel surface.

use crate::error::RenderError;
use crate::font::GlyphSource;
use crate::frame::FrameView;
use crate::metrics::CellMetrics;
use crate::options::RenderOptions;
use crate::renderer::Renderer;
use crate::software::{ImageLayer, pipeline};
use crate::style::Theme;
use crate::surface::Surface;

/// Renders a read-only frame view into an RGB surface.
///
/// The renderer holds only [`CellMetrics`]; the built-in bitmap font is
/// static. Rendering never mutates the view, takes no locks, and performs no
/// I/O. Output dimensions are `padding * 2 + cols * cell_width` by
/// `padding * 2 + rows * cell_height`; dimensions that overflow or exceed the
/// surface limits return [`RenderError::TooLarge`].
///
/// The `render_frame*` methods accept any [`FrameView`] implementation. With
/// the default `kernel` feature, the `render*` methods in `kernel.rs` accept a
/// `corvnox_kernel::Terminal` and delegate to the same pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SoftwareRenderer {
    metrics: CellMetrics,
    options: RenderOptions,
}

impl SoftwareRenderer {
    /// Creates a renderer with the given cell metrics and all sprite options on.
    #[must_use]
    pub const fn new(metrics: CellMetrics) -> Self {
        Self {
            metrics,
            options: RenderOptions {
                prefer_font: false,
                box_drawing: true,
                block_elements: true,
                braille: true,
            },
        }
    }

    /// Creates a renderer with explicit cell metrics and sprite options.
    #[must_use]
    pub const fn with_options(metrics: CellMetrics, options: RenderOptions) -> Self {
        Self { metrics, options }
    }

    /// Returns the metrics used by this renderer.
    #[must_use]
    pub const fn metrics(&self) -> CellMetrics {
        self.metrics
    }

    /// Returns the sprite options used by this renderer.
    #[must_use]
    pub const fn options(&self) -> RenderOptions {
        self.options
    }

    /// Replaces the sprite options used by this renderer.
    pub fn set_options(&mut self, options: RenderOptions) {
        self.options = options;
    }

    /// Renders `view` with the default theme and no image overlays.
    pub fn render_view<V: FrameView + ?Sized>(&self, view: &V) -> Result<Surface, RenderError> {
        self.render_frame(view, Theme::default(), &[])
    }

    /// Renders `view` with theme overrides and no image overlays.
    pub fn render_view_themed<V: FrameView + ?Sized>(
        &self,
        view: &V,
        theme: Theme,
    ) -> Result<Surface, RenderError> {
        self.render_frame(view, theme, &[])
    }

    /// Renders `view` with optional theme overrides and image overlays.
    ///
    /// Images are composited in slice order after cell backgrounds and before
    /// glyphs and the cursor, so text and the cursor remain visible above
    /// them. Each [`ImageLayer`] is clipped to the surface, scaled with
    /// nearest-neighbour sampling, and blended using straight alpha.
    pub fn render_frame<V: FrameView + ?Sized>(
        &self,
        view: &V,
        theme: Theme,
        images: &[ImageLayer<'_>],
    ) -> Result<Surface, RenderError> {
        pipeline::render(view, self.metrics, theme, images, self.options)
    }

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
            self.metrics.padding(),
        )?;
        pipeline::render_with_glyphs(
            view,
            metrics,
            theme,
            glyph_metrics,
            glyphs,
            images,
            self.options,
        )
    }
}

impl Renderer for SoftwareRenderer {
    fn render_frame(
        &self,
        view: &dyn FrameView,
        theme: Theme,
        images: &[ImageLayer<'_>],
    ) -> Result<Surface, RenderError> {
        pipeline::render(view, self.metrics, theme, images, self.options)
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
            self.metrics.padding(),
        )?;
        pipeline::render_with_glyphs(
            view,
            metrics,
            theme,
            glyph_metrics,
            glyphs,
            images,
            self.options,
        )
    }
}
