// SPDX-License-Identifier: GPL-3.0-or-later

//! Second rendering pass: glyphs and text decorations on top of backgrounds.

use corvnox_kernel::{CellWidth, Screen};
use corvnox_types::CellPos;

use crate::font::{self, GlyphMetrics, GlyphSource};
use crate::metrics::CellMetrics;
use crate::software::{coverage, decoration, raster};
use crate::style::{self, CellStyle, Theme};
use crate::surface::Surface;

/// Draws the built-in bitmap glyph for every visible cell.
pub(crate) fn paint(surface: &mut Surface, screen: &Screen, metrics: CellMetrics, theme: Theme) {
    for_each_cell(
        surface,
        screen,
        metrics,
        theme,
        |surface, text, origin, span, style| {
            let glyph = font::glyph_for(text);
            raster::draw_glyph(surface, origin, span.0, span.1, glyph, style.fg, style.bold);
        },
    );
}

/// Draws glyphs supplied by `source`, falling back to the built-in bitmap
/// glyph for clusters the source declines to draw.
pub(crate) fn paint_with_source(
    surface: &mut Surface,
    screen: &Screen,
    metrics: CellMetrics,
    theme: Theme,
    glyph_metrics: GlyphMetrics,
    source: &mut (impl GlyphSource + ?Sized),
) {
    for_each_cell(
        surface,
        screen,
        metrics,
        theme,
        |surface, text, origin, span, style| match source.glyph_for(text) {
            Some(glyph) => coverage::draw_glyph(
                surface,
                origin,
                span,
                glyph_metrics.baseline,
                &glyph,
                style.fg,
                style.bold,
            ),
            None => {
                let fallback = font::glyph_for(text);
                raster::draw_glyph(
                    surface, origin, span.0, span.1, fallback, style.fg, style.bold,
                );
            }
        },
    );
}

fn for_each_cell(
    surface: &mut Surface,
    screen: &Screen,
    metrics: CellMetrics,
    theme: Theme,
    mut draw: impl FnMut(&mut Surface, &str, (u32, u32), (u32, u32), &CellStyle),
) {
    let size = screen.size();
    let cell_width = metrics.cell_width();
    let cell_height = metrics.cell_height();
    let padding = metrics.padding();
    for row in 0..size.rows {
        let Some(row_y) = u32::try_from(row)
            .ok()
            .and_then(|row| row.checked_mul(cell_height))
            .and_then(|y| y.checked_add(padding))
        else {
            continue;
        };
        for col in 0..size.cols {
            let Some(cell) = screen.cell(CellPos::new(row, col)) else {
                continue;
            };
            let cell_span = cell.width();
            if cell_span == CellWidth::Continuation || cell.is_blank() {
                continue;
            }
            let style = style::resolve(screen, cell.attrs(), theme);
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
            let desired = if cell_span == CellWidth::Wide { 2 } else { 1 };
            let available = size.cols.saturating_sub(col).min(desired);
            if available == 0 {
                continue;
            }
            let Ok(cells) = u32::try_from(available) else {
                continue;
            };
            let Some(draw_width) = cells.checked_mul(cell_width) else {
                continue;
            };
            let text = screen.text_at(CellPos::new(row, col)).unwrap_or("");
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
