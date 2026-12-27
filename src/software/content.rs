// SPDX-License-Identifier: GPL-3.0-or-later

//! Second rendering pass: glyphs and text decorations on top of backgrounds.

use corvnox_kernel::{CellWidth, Screen};
use corvnox_types::CellPos;

use crate::font;
use crate::metrics::CellMetrics;
use crate::software::{decoration, origin, raster};
use crate::style;
use crate::surface::Surface;

pub(crate) fn paint<const HISTORY: bool>(
    surface: &mut Surface,
    screen: &Screen,
    metrics: CellMetrics,
    mut source: Option<&mut dyn font::GlyphRasterizer>,
    offset: usize,
) {
    let size = screen.size();
    for row in 0..size.rows {
        for col in 0..size.cols {
            let pos = CellPos::new(row, col);
            let cell = if HISTORY {
                screen.viewport_cell(offset, pos)
            } else {
                screen.cell(pos)
            };

            let Some(cell) = cell else {
                continue;
            };
            if cell.width() == CellWidth::Continuation || cell.is_blank() {
                continue;
            }
            let cell_style = style::resolve(screen, cell.attrs());
            if cell_style.hidden {
                continue;
            }
            let Some((x, y)) = origin::cell_origin(metrics, row, col) else {
                continue;
            };
            let desired = if cell.width() == CellWidth::Wide {
                2
            } else {
                1
            };
            let available = size.cols.saturating_sub(col).min(desired);
            if available == 0 {
                continue;
            }
            let Ok(cells) = u32::try_from(available) else {
                continue;
            };
            let Some(draw_width) = cells.checked_mul(metrics.cell_width()) else {
                continue;
            };
            let text = if HISTORY {
                screen.viewport_text_at(offset, pos)
            } else {
                screen.text_at(pos)
            };
            let text = text.unwrap_or("");
            let custom_drawn = source
                .as_deref_mut()
                .and_then(|font| {
                    font.rasterize(text, draw_width, metrics.cell_height(), cell_style.bold)
                })
                .is_some_and(|coverage| {
                    raster::draw_mask(
                        surface,
                        (x, y),
                        draw_width,
                        metrics.cell_height(),
                        coverage,
                        cell_style.fg,
                    )
                });

            if !custom_drawn {
                raster::draw_glyph(
                    surface,
                    (x, y),
                    draw_width,
                    metrics.cell_height(),
                    font::glyph_for(text),
                    cell_style.fg,
                    cell_style.bold,
                );
            }
            decoration::draw(
                surface,
                x,
                y,
                draw_width,
                metrics.cell_height(),
                &cell_style,
            );
        }
    }
}
