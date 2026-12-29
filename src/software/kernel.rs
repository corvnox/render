// SPDX-License-Identifier: GPL-3.0-or-later

//! Convenience renderer methods accepting a `corvnox-kernel` terminal.

use corvnox_kernel::Terminal;

use crate::error::RenderError;
use crate::font::GlyphSource;
use crate::software::{ImageLayer, SoftwareRenderer};
use crate::style::Theme;
use crate::surface::Surface;

impl SoftwareRenderer {
    /// Renders `terminal`'s current screen and modes into a new surface.
    pub fn render(&self, terminal: &Terminal) -> Result<Surface, RenderError> {
        self.render_frame(terminal, Theme::default(), &[])
    }

    /// Renders `terminal` with optional theme overrides over the kernel palette.
    pub fn render_themed(&self, terminal: &Terminal, theme: Theme) -> Result<Surface, RenderError> {
        self.render_frame(terminal, theme, &[])
    }

    /// Renders `terminal` with optional theme overrides and image overlays.
    ///
    /// Images are composited in slice order after cell backgrounds and before
    /// glyphs and the cursor, so text and the cursor remain visible above
    /// them. Each [`ImageLayer`] is clipped to the surface, scaled with
    /// nearest-neighbour sampling, and blended using straight alpha.
    pub fn render_themed_with_images(
        &self,
        terminal: &Terminal,
        theme: Theme,
        images: &[ImageLayer<'_>],
    ) -> Result<Surface, RenderError> {
        self.render_frame(terminal, theme, images)
    }

    /// Renders `terminal` using glyphs supplied by `glyphs`.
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
    pub fn render_with_glyphs(
        &self,
        terminal: &Terminal,
        theme: Theme,
        glyphs: &mut (impl GlyphSource + ?Sized),
    ) -> Result<Surface, RenderError> {
        self.render_frame_with_glyphs(terminal, theme, glyphs, &[])
    }

    /// Renders `terminal` using glyphs supplied by `glyphs` and image overlays.
    ///
    /// Image layers follow the same compositing rules as
    /// [`Self::render_themed_with_images`]: they are drawn in slice order over
    /// cell backgrounds and beneath glyphs and the cursor.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::InvalidMetrics`] when the source reports a zero
    /// cell width or height, and [`RenderError::TooLarge`] when the resulting
    /// surface exceeds the limits.
    pub fn render_with_glyphs_and_images(
        &self,
        terminal: &Terminal,
        theme: Theme,
        glyphs: &mut (impl GlyphSource + ?Sized),
        images: &[ImageLayer<'_>],
    ) -> Result<Surface, RenderError> {
        self.render_frame_with_glyphs(terminal, theme, glyphs, images)
    }
}
