// SPDX-License-Identifier: GPL-3.0-or-later

//! Second rendering pass: glyphs and text decorations on top of backgrounds.

use crate::font::{self, GlyphMetrics, GlyphSource};
use crate::frame::{CellExtent, FrameView, viewport_cell};
use crate::metrics::CellMetrics;
use crate::options::RenderOptions;
use crate::software::sprites::{self, SpriteRequest};
use crate::software::{coverage, decoration, raster};
use crate::style::{self, CellStyle, Theme};
use crate::surface::Surface;

/// Draws the built-in bitmap glyph for every visible cell.
pub(crate) fn paint<V: FrameView + ?Sized>(
    surface: &mut Surface,
    view: &V,
    metrics: CellMetrics,
    theme: Theme,
    options: RenderOptions,
) {
    for_each_cell(
        surface,
        view,
        metrics,
        theme,
        |surface, text, origin, span, style| {
            let request = SpriteRequest {
                origin,
                width: metrics.cell_width(),
                height: metrics.cell_height(),
                text,
                color: style.fg,
                bold: style.bold,
                options,
            };
            if sprites::draw(surface, request) {
                return;
            }
            let glyph = font::glyph_for(text);
            raster::draw_glyph(surface, origin, span.0, span.1, glyph, style.fg, style.bold);
        },
    );
}

/// Draws glyphs supplied by `source`, falling back to the built-in bitmap
/// glyph for clusters the source declines to draw.
pub(crate) fn paint_with_source<V: FrameView + ?Sized, G: GlyphSource + ?Sized>(
    surface: &mut Surface,
    view: &V,
    metrics: CellMetrics,
    theme: Theme,
    glyph_metrics: GlyphMetrics,
    source: &mut G,
    options: RenderOptions,
) {
    for_each_cell(
        surface,
        view,
        metrics,
        theme,
        |surface, text, origin, span, style| {
            let request = || SpriteRequest {
                origin,
                width: metrics.cell_width(),
                height: metrics.cell_height(),
                text,
                color: style.fg,
                bold: style.bold,
                options,
            };
            if !options.prefer_font && sprites::draw(surface, request()) {
                return;
            }
            match source.glyph_for(text) {
                Some(glyph) => coverage::draw_glyph_overhang(
                    surface,
                    origin,
                    span,
                    glyph_metrics.baseline,
                    &glyph,
                    style.fg,
                    style.bold,
                ),
                None => {
                    if sprites::draw(surface, request()) {
                        return;
                    }
                    let fallback = font::glyph_for(text);
                    raster::draw_glyph(
                        surface, origin, span.0, span.1, fallback, style.fg, style.bold,
                    );
                }
            }
        },
    );
}

fn for_each_cell<V: FrameView + ?Sized>(
    surface: &mut Surface,
    view: &V,
    metrics: CellMetrics,
    theme: Theme,
    mut draw: impl FnMut(&mut Surface, &str, (u32, u32), (u32, u32), &CellStyle),
) {
    let cell_width = metrics.cell_width();
    let cell_height = metrics.cell_height();
    let padding = metrics.padding();
    for row in 0..view.rows() {
        let Some(row_y) = u32::try_from(row)
            .ok()
            .and_then(|row| row.checked_mul(cell_height))
            .and_then(|y| y.checked_add(padding))
        else {
            continue;
        };
        for col in 0..view.cols() {
            let Some(cell) = viewport_cell(view, row, col) else {
                continue;
            };
            let extent = cell.extent();
            if extent == CellExtent::Continuation || cell.is_blank() {
                continue;
            }
            let style = style::resolve(view, cell.attrs(), theme);
            if style.hidden {
                continue;
            }
            let Some(col_x) = u32::try_from(col)
                .ok()
                .and_then(|col| col.checked_mul(cell_width))
                .and_then(|x| x.checked_add(padding))
            else {
                continue;
            };
            let desired = if extent == CellExtent::Wide { 2 } else { 1 };
            let available = view.cols().saturating_sub(col).min(desired);
            if available == 0 {
                continue;
            }
            let Ok(cells) = u32::try_from(available) else {
                continue;
            };
            let Some(draw_width) = cells.checked_mul(cell_width) else {
                continue;
            };
            let text = cell.text().unwrap_or("");
            draw(
                surface,
                text,
                (col_x, row_y),
                (draw_width, cell_height),
                &style,
            );
            decoration::draw(surface, col_x, row_y, draw_width, cell_height, &style);
        }
    }
}
