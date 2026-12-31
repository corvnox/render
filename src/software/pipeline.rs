// SPDX-License-Identifier: GPL-3.0-or-later

//! Rendering pipeline from a frame view to a surface.

use crate::error::RenderError;
use crate::font::{GlyphMetrics, GlyphSource};
use crate::frame::FrameView;
use crate::metrics::CellMetrics;
use crate::options::RenderOptions;
use crate::software::{ImageLayer, background, content, cursor, images};
use crate::style::Theme;
use crate::surface::Surface;

pub(crate) fn render<V: FrameView + ?Sized>(
    view: &V,
    metrics: CellMetrics,
    theme: Theme,
    images: &[ImageLayer<'_>],
    options: RenderOptions,
    cursor_phase: f32,
) -> Result<Surface, RenderError> {
    let (width, height) = dimensions(view, metrics)?;
    let background_color = theme.background_or(view.default_bg());
    let mut surface = Surface::new(width, height, background_color)?;
    background::paint(&mut surface, view, metrics, theme);
    images::paint(&mut surface, images);
    content::paint(&mut surface, view, metrics, theme, options);
    cursor::paint(&mut surface, view, metrics, theme, options, cursor_phase);
    Ok(surface)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_with_glyphs<V: FrameView + ?Sized, G: GlyphSource + ?Sized>(
    view: &V,
    metrics: CellMetrics,
    theme: Theme,
    glyph_metrics: GlyphMetrics,
    glyphs: &mut G,
    images: &[ImageLayer<'_>],
    options: RenderOptions,
    cursor_phase: f32,
) -> Result<Surface, RenderError> {
    let (width, height) = dimensions(view, metrics)?;
    let background_color = theme.background_or(view.default_bg());
    let mut surface = Surface::new(width, height, background_color)?;
    background::paint(&mut surface, view, metrics, theme);
    images::paint(&mut surface, images);
    content::paint_with_source(
        &mut surface,
        view,
        metrics,
        theme,
        glyph_metrics,
        glyphs,
        options,
    );
    cursor::paint(&mut surface, view, metrics, theme, options, cursor_phase);
    Ok(surface)
}

fn dimensions<V: FrameView + ?Sized>(
    view: &V,
    metrics: CellMetrics,
) -> Result<(u32, u32), RenderError> {
    let cols = u32::try_from(view.cols()).map_err(|_| RenderError::TooLarge)?;
    let rows = u32::try_from(view.rows()).map_err(|_| RenderError::TooLarge)?;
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
