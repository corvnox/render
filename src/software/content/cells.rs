// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared cell iteration for content passes.

use crate::frame::{CellExtent, FrameView, viewport_cell};
use crate::metrics::CellMetrics;
use crate::software::decoration;
use crate::style::{self, CellStyle, Theme};
use crate::surface::Surface;

pub(super) fn for_each_cell<V: FrameView + ?Sized>(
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
