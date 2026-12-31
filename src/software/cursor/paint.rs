// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor overlay: block inversion, underline and bar styles with animation.

use corvnox_types::Rgb8;

use crate::frame::{FrameView, effective_offset};
use crate::metrics::CellMetrics;
use crate::options::RenderOptions;
use crate::software::origin;
use crate::style::Theme;
use crate::surface::Surface;

use super::animation;

pub(crate) fn paint<V: FrameView + ?Sized>(
    surface: &mut Surface,
    view: &V,
    metrics: CellMetrics,
    theme: Theme,
    options: RenderOptions,
    phase: f32,
) {
    if effective_offset(view) > 0 {
        return;
    }
    let cursor = view.cursor();
    if !cursor.visible || !animation::visible(options.cursor_blink, phase) {
        return;
    }
    let position = cursor.position;
    if position.row >= view.rows() || position.col >= view.cols() {
        return;
    }
    let Some((x, y)) = origin::cell_origin(metrics, position.row, position.col) else {
        return;
    };
    let width = metrics.cell_width();
    let height = metrics.cell_height();
    let pulse = animation::scale(options.cursor_blink, phase);
    match cursor.style {
        3 | 4 => {
            let line_height = if height > 1 { 2 } else { 1 };
            let top = y.saturating_add(height.saturating_sub(line_height));
            let (rx, ry, rw, rh) = animation::scaled_rect(x, top, width, line_height, pulse);
            surface.fill_rect(rx, ry, rw, rh, theme.cursor_or(cursor.color), u8::MAX);
        }
        5 | 6 => {
            let bar_width = if width >= 4 { 2 } else { 1 };
            let (rx, ry, rw, rh) = animation::scaled_rect(x, y, bar_width, height, pulse);
            surface.fill_rect(rx, ry, rw, rh, theme.cursor_or(cursor.color), u8::MAX);
        }
        _ => {
            let (rx, ry, rw, rh) = animation::scaled_rect(x, y, width, height, pulse);
            invert_rect(surface, rx, ry, rw, rh);
        }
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
