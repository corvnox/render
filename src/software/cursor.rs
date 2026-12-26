// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor overlay: block inversion, underline and bar styles.

use corvnox_kernel::{Modes, Screen};
use corvnox_types::Rgb8;

use crate::metrics::CellMetrics;
use crate::software::origin;
use crate::style::Theme;
use crate::surface::Surface;

pub(crate) fn paint(
    surface: &mut Surface,
    screen: &Screen,
    modes: &Modes,
    metrics: CellMetrics,
    theme: Theme,
) {
    let position = screen.cursor();
    let size = screen.size();
    if position.row >= size.rows || position.col >= size.cols {
        return;
    }
    let Some((x, y)) = origin::cell_origin(metrics, position.row, position.col) else {
        return;
    };
    let width = metrics.cell_width();
    let height = metrics.cell_height();
    match modes.cursor_style() {
        3 | 4 => {
            let line_height = if height > 1 { 2 } else { 1 };
            let top = y.saturating_add(height.saturating_sub(line_height));
            surface.fill_rect(
                x,
                top,
                width,
                line_height,
                theme.cursor_or(screen.cursor_color()),
            );
        }
        5 | 6 => {
            let bar_width = if width >= 4 { 2 } else { 1 };
            surface.fill_rect(
                x,
                y,
                bar_width,
                height,
                theme.cursor_or(screen.cursor_color()),
            );
        }
        _ => invert_rect(surface, x, y, width, height),
    }
}

fn invert_rect(surface: &mut Surface, x: u32, y: u32, width: u32, height: u32) {
    for dy in 0..height {
        let py = y.saturating_add(dy);
        for dx in 0..width {
            let px = x.saturating_add(dx);
            let Some(color) = surface.pixel(px, py) else {
                continue;
            };
            let inverted = Rgb8::new(u8::MAX - color.r, u8::MAX - color.g, u8::MAX - color.b);
            let _ = surface.set_pixel(px, py, inverted);
        }
    }
}
