// SPDX-License-Identifier: GPL-3.0-or-later

//! Inherent frame rendering methods.

use crate::error::RenderError;
use crate::frame::FrameView;
use crate::software::{ImageLayer, SoftwareRenderer, pipeline};
use crate::style::Theme;
use crate::surface::Surface;

impl SoftwareRenderer {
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
        pipeline::render(view, self.metrics(), theme, images, self.options(), 0.0)
    }

    /// Renders `view` with a cursor blink phase in `0.0..1.0`.
    pub fn render_frame_animated<V: FrameView + ?Sized>(
        &self,
        view: &V,
        theme: Theme,
        images: &[ImageLayer<'_>],
        cursor_phase: f32,
    ) -> Result<Surface, RenderError> {
        pipeline::render(
            view,
            self.metrics(),
            theme,
            images,
            self.options(),
            cursor_phase,
        )
    }
}
