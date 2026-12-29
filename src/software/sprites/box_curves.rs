// SPDX-License-Identifier: GPL-3.0-or-later

//! Rounded box-drawing arcs and diagonal strokes (`U+256D..=U+2573`).

use super::box_drawing::{axis_bands, draw_h, draw_v, unit};
use super::canvas::Canvas;

pub(super) fn draw(canvas: &mut Canvas<'_>, code: u32) {
    match code {
        0x256D..=0x2570 => draw_arc(canvas, code),
        0x2571..=0x2573 => draw_diagonals(canvas, code),
        _ => {}
    }
}

fn band_center(band: (u32, u32)) -> u32 {
    if band.0 >= band.1 {
        band.0
    } else {
        band.0 + (band.1 - band.0 - 1) / 2
    }
}

fn draw_arc(canvas: &mut Canvas<'_>, code: u32) {
    let (width, height) = (canvas.width(), canvas.height());
    if width == 0 || height == 0 {
        return;
    }
    let stroke = unit(width, height);
    let cx = band_center(axis_bands(width, 1, stroke).first);
    let cy = band_center(axis_bands(height, 1, stroke).first);
    let radius = (width.min(height) / 4).max(1);
    let (down, right) = match code {
        0x256D => (true, true),
        0x256E => (true, false),
        0x256F => (false, false),
        0x2570 => (false, true),
        _ => return,
    };
    let circle_x = if right {
        cx.saturating_add(radius)
    } else {
        cx.saturating_sub(radius)
    };
    let circle_y = if down {
        cy.saturating_add(radius)
    } else {
        cy.saturating_sub(radius)
    };
    let inner = radius.saturating_sub(stroke);
    let outer_sq = u64::from(radius) * u64::from(radius);
    let inner_sq = u64::from(inner) * u64::from(inner);
    for dx in 0..=radius {
        for dy in 0..=radius {
            let distance = u64::from(dx) * u64::from(dx) + u64::from(dy) * u64::from(dy);
            if distance > outer_sq || distance < inner_sq {
                continue;
            }
            let gx = if right {
                circle_x.saturating_sub(dx)
            } else {
                circle_x.saturating_add(dx)
            };
            let gy = if down {
                circle_y.saturating_sub(dy)
            } else {
                circle_y.saturating_add(dy)
            };
            canvas.put(gx, gy);
        }
    }
    if down {
        draw_v(canvas, cy.saturating_add(radius), height, 1, stroke);
    } else {
        let end = cy.saturating_sub(radius).saturating_add(1).min(height);
        draw_v(canvas, 0, end, 1, stroke);
    }
    if right {
        draw_h(canvas, cx.saturating_add(radius), width, 1, stroke);
    } else {
        let end = cx.saturating_sub(radius).saturating_add(1).min(width);
        draw_h(canvas, 0, end, 1, stroke);
    }
}

fn draw_diagonals(canvas: &mut Canvas<'_>, code: u32) {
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
