// SPDX-License-Identifier: GPL-3.0-or-later

//! Backend-neutral renderer contract from a frame view to a pixel surface.

use crate::error::RenderError;
use crate::font::GlyphSource;
use crate::frame::FrameView;
use crate::software::ImageLayer;
use crate::style::Theme;
use crate::surface::Surface;

/// Renders a read-only [`FrameView`] into a pixel [`Surface`].
///
/// The trait is object-safe: backends accept `&dyn FrameView` and callers can
/// hold a `&dyn Renderer`. Implementations must not mutate the view, hold
/// locks, or perform I/O. `SoftwareRenderer` implements this trait; other
/// backends (for example a GPU renderer) can do the same without depending on
/// any kernel type.
pub trait Renderer {
    /// Renders `view` using `theme` and optional `images`, returning a surface.
    ///
    /// Images are composited in slice order after cell backgrounds and before
    /// glyphs, decorations, and the cursor. Implementations choose their
    /// default glyph source.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::TooLarge`] when surface dimensions overflow or
    /// exceed the surface limits.
    fn render_frame(
        &self,
        view: &dyn FrameView,
        theme: Theme,
        images: &[ImageLayer<'_>],
    ) -> Result<Surface, RenderError>;

    /// Renders `view` using glyphs supplied by `glyphs`.
    ///
    /// # Errors
    ///
    /// Returns [`RenderError::InvalidMetrics`] when the source reports a zero
    /// cell width or height, and [`RenderError::TooLarge`] when the resulting
    /// surface exceeds the limits.
    fn render_frame_with_glyphs(
        &self,
        view: &dyn FrameView,
        theme: Theme,
        glyphs: &mut dyn GlyphSource,
        images: &[ImageLayer<'_>],
    ) -> Result<Surface, RenderError>;
}
