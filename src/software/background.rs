// SPDX-License-Identifier: GPL-3.0-or-later

//! First rendering pass: fill each cell rectangle with its background color.

use corvnox_kernel::Screen;
use corvnox_types::CellPos;

use crate::metrics::CellMetrics;
use crate::software::origin;
use crate::style::{self, Theme};
use crate::surface::Surface;

pub(crate) fn paint(surface: &mut Surface, screen: &Screen, metrics: CellMetrics, theme: Theme) {
    let size = screen.size();
    for row in 0..size.rows {
        for col in 0..size.cols {
            let Some(cell) = screen.cell(CellPos::new(row, col)) else {
                continue;
            };
            let Some((x, y)) = origin::cell_origin(metrics, row, col) else {
                continue;
            };
            let cell_style = style::resolve(screen, cell.attrs(), theme);
            surface.fill_rect(
                x,
                y,
                metrics.cell_width(),
                metrics.cell_height(),
                cell_style.bg,
            );
        }
    }
}
