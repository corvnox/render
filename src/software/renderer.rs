// SPDX-License-Identifier: GPL-3.0-or-later

//! Public software renderer: read-only terminal view to pixel surface.

use corvnox_kernel::{Modes, Screen, Terminal};

use crate::error::RenderError;
use crate::font::{GlyphMetrics, GlyphSource};
use crate::metrics::CellMetrics;
use crate::software::{ImageLayer, background, content, cursor, images};
use crate::style::Theme;
use crate::surface::Surface;

/// Renders a read-only `corvnox-kernel` terminal into an RGB surface.
///
/// The renderer holds only [`CellMetrics`]; the built-in bitmap font is
/// static. Rendering never mutates the terminal, takes no locks, and performs
/// no I/O. Output dimensions are `padding * 2 + cols * cell_width` by
/// `padding * 2 + rows * cell_height`; dimensions that overflow or exceed the
/// surface limits return [`RenderError::TooLarge`].
///
/// [`Self::render_with_glyphs`] replaces the built-in bitmap font with glyphs
/// from an external [`GlyphSource`]. Cell width and height then come from the
/// source's [`GlyphMetrics`]; the renderer's padding is preserved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SoftwareRenderer {
    metrics: CellMetrics,
}

impl SoftwareRenderer {
    /// Creates a renderer with the given cell metrics.
    #[must_use]
    pub const fn new(metrics: CellMetrics) -> Self {
        Self { metrics }
    }

    /// Returns the metrics used by this renderer.
    #[must_use]
    pub const fn metrics(&self) -> CellMetrics {
        self.metrics
    }

    /// Renders `terminal`'s current screen and modes into a new surface.
    pub fn render(&self, terminal: &Terminal) -> Result<Surface, RenderError> {
        self.render_themed(terminal, Theme::default())
    }

    /// Renders `terminal` with optional theme overrides over the kernel palette.
    pub fn render_themed(&self, terminal: &Terminal, theme: Theme) -> Result<Surface, RenderError> {
        self.render_themed_with_images(terminal, theme, &[])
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
        render_view(
            terminal.screen(),
            terminal.modes(),
            self.metrics,
            theme,
            images,
        )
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
        self.render_with_glyphs_and_images(terminal, theme, glyphs, &[])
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
        let glyph_metrics = glyphs.metrics();
        let metrics = CellMetrics::new(
            glyph_metrics.cell_width,
            glyph_metrics.cell_height,
            self.metrics.padding(),
        )?;
        render_view_with_glyphs(
            terminal.screen(),
            terminal.modes(),
            metrics,
            theme,
            glyph_metrics,
            glyphs,
            images,
        )
    }
}

fn render_view_with_glyphs(
    screen: &Screen,
    modes: &Modes,
    metrics: CellMetrics,
    theme: Theme,
    glyph_metrics: GlyphMetrics,
    glyphs: &mut (impl GlyphSource + ?Sized),
    images: &[ImageLayer<'_>],
) -> Result<Surface, RenderError> {
    let (width, height) = dimensions(screen, metrics)?;
    let background = theme.background_or(screen.default_bg());
    let mut surface = Surface::new(width, height, background)?;
    background::paint(&mut surface, screen, metrics, theme);
    images::paint(&mut surface, images);
    content::paint_with_source(&mut surface, screen, metrics, theme, glyph_metrics, glyphs);
    if modes.cursor_visible() {
        cursor::paint(&mut surface, screen, modes, metrics, theme);
    }
    Ok(surface)
}

fn render_view(
    screen: &Screen,
    modes: &Modes,
    metrics: CellMetrics,
    theme: Theme,
    images: &[ImageLayer<'_>],
) -> Result<Surface, RenderError> {
    let (width, height) = dimensions(screen, metrics)?;
    let background = theme.background_or(screen.default_bg());
    let mut surface = Surface::new(width, height, background)?;
    background::paint(&mut surface, screen, metrics, theme);
    images::paint(&mut surface, images);
    content::paint(&mut surface, screen, metrics, theme);
    if modes.cursor_visible() {
        cursor::paint(&mut surface, screen, modes, metrics, theme);
    }
    Ok(surface)
}

fn dimensions(screen: &Screen, metrics: CellMetrics) -> Result<(u32, u32), RenderError> {
    let size = screen.size();
    let cols = u32::try_from(size.cols).map_err(|_| RenderError::TooLarge)?;
    let rows = u32::try_from(size.rows).map_err(|_| RenderError::TooLarge)?;
    let padding = metrics
        .padding()
        .checked_mul(2)
        .ok_or(RenderError::TooLarge)?;
    let width = cols
        .checked_mul(metrics.cell_width())
        .and_then(|value| value.checked_add(padding))
        .ok_or(RenderError::TooLarge)?;
    let height = rows
        .checked_mul(metrics.cell_height())
        .and_then(|value| value.checked_add(padding))
        .ok_or(RenderError::TooLarge)?;
    Ok((width, height))
}
