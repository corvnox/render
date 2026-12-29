// SPDX-License-Identifier: GPL-3.0-or-later

//! First rendering pass: fill each cell rectangle with its background color.

use crate::frame::{FrameView, viewport_cell};
use crate::metrics::CellMetrics;
use crate::software::origin;
use crate::style::{self, Theme};
use crate::surface::Surface;

pub(crate) fn paint<V: FrameView + ?Sized>(
    surface: &mut Surface,
    view: &V,
    metrics: CellMetrics,
    theme: Theme,
) {
    for row in 0..view.rows() {
        for col in 0..view.cols() {
            let Some(cell) = viewport_cell(view, row, col) else {
                continue;
            };
            let Some((x, y)) = origin::cell_origin(metrics, row, col) else {
                continue;
            };
            let cell_style = style::resolve(view, cell.attrs(), theme);
            let alpha = if cell_style.explicit_bg { u8::MAX } else { 0 };
            surface.fill_rect(
                x,
                y,
                metrics.cell_width(),
                metrics.cell_height(),
                cell_style.bg,
                alpha,
            );
        }
    }
}
