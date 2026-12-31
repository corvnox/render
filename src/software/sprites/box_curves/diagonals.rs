// SPDX-License-Identifier: GPL-3.0-or-later

//! Diagonal box-drawing strokes (`U+2571..=U+2573`).

use super::super::box_drawing::unit;
use super::super::canvas::Canvas;

pub(super) fn draw_diagonals(canvas: &mut Canvas<'_>, code: u32) {
    let (width, height) = (canvas.width(), canvas.height());
    if width == 0 || height == 0 {
        return;
    }
    let stroke = unit(width, height).min(width.min(height)).max(1);
    if code == 0x2571 || code == 0x2573 {
        draw_diagonal(canvas, true, stroke);
    }
    if code == 0x2572 || code == 0x2573 {
        draw_diagonal(canvas, false, stroke);
    }
}

fn draw_diagonal(canvas: &mut Canvas<'_>, slash: bool, stroke: u32) {
    let (width, height) = (canvas.width(), canvas.height());
    let span_x = width.saturating_sub(1);
    let span_y = height.saturating_sub(1);
    let steps = span_x.max(span_y).max(1);
    for step in 0..=steps {
        let gx = scaled(step, span_x, steps);
        let offset = scaled(step, span_y, steps);
        let gy = if slash {
            span_y.saturating_sub(offset)
        } else {
            offset
        };
        for dy in 0..stroke {
            for dx in 0..stroke {
                canvas.put(gx.saturating_add(dx), gy.saturating_add(dy));
            }
        }
    }
}

fn scaled(step: u32, span: u32, steps: u32) -> u32 {
    let value = u64::from(step) * u64::from(span) / u64::from(steps.max(1));
    u32::try_from(value).unwrap_or(span)
}
