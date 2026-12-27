// SPDX-License-Identifier: GPL-3.0-or-later

//! Public software renderer: read-only terminal view to pixel surface.

use corvnox_kernel::{Modes, Screen, Terminal};

use crate::error::RenderError;
use crate::font::GlyphRasterizer;
use crate::metrics::CellMetrics;
use crate::software::{background, content, cursor};
use crate::surface::Surface;

/// Renders a read-only `corvnox-kernel` terminal into an RGB surface.
///
/// The renderer holds only [`CellMetrics`]; the built-in bitmap font is
/// static. Rendering never mutates the terminal, takes no locks, and performs
/// no I/O. Output dimensions are `padding * 2 + cols * cell_width` by
/// `padding * 2 + rows * cell_height`; dimensions that overflow or exceed the
/// surface limits return [`RenderError::TooLarge`].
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
        render_view::<false>(terminal.screen(), terminal.modes(), self.metrics, None, 0)
    }

    /// Renders a terminal with an external font rasterizer.
    pub fn render_with_font(
        &self,
        terminal: &Terminal,
        source: &mut dyn GlyphRasterizer,
    ) -> Result<Surface, RenderError> {
        render_view::<false>(
            terminal.screen(),
            terminal.modes(),
            self.metrics,
            Some(source),
            0,
        )
    }
    /// Renders a viewport over the terminal's stored history.
    pub fn render_viewport(
        &self,
        terminal: &Terminal,
        offset: usize,
    ) -> Result<Surface, RenderError> {
        let offset = terminal.screen().clamp_viewport_offset(offset);

        if offset == 0 {
            return self.render(terminal);
        }

        render_view::<true>(
            terminal.screen(),
            terminal.modes(),
            self.metrics,
            None,
            offset,
        )
    }

    /// Renders a history viewport with an external font rasterizer.
    pub fn render_viewport_with_font(
        &self,
        terminal: &Terminal,
        offset: usize,
        source: &mut dyn GlyphRasterizer,
    ) -> Result<Surface, RenderError> {
        let offset = terminal.screen().clamp_viewport_offset(offset);

        if offset == 0 {
            return self.render_with_font(terminal, source);
        }

        render_view::<true>(
            terminal.screen(),
            terminal.modes(),
            self.metrics,
            Some(source),
            offset,
        )
    }
}

fn render_view<const HISTORY: bool>(
    screen: &Screen,
    modes: &Modes,
    metrics: CellMetrics,
    source: Option<&mut dyn GlyphRasterizer>,
    offset: usize,
) -> Result<Surface, RenderError> {
    let (width, height) = dimensions(screen, metrics)?;
    let mut surface = Surface::new(width, height, screen.default_bg())?;
    background::paint::<HISTORY>(&mut surface, screen, metrics, offset);
    content::paint::<HISTORY>(&mut surface, screen, metrics, source, offset);
    if !HISTORY && modes.cursor_visible() {
        cursor::paint(&mut surface, screen, modes, metrics);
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
