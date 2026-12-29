// SPDX-License-Identifier: GPL-3.0-or-later

//! Dynamic geometry for block elements and shades (`U+2580..=U+259F`).

use super::canvas::Canvas;

pub(super) fn draw(canvas: &mut Canvas<'_>, code: u32) {
    let width = canvas.width();
    let height = canvas.height();
    if width == 0 || height == 0 {
        return;
    }
    match code {
        0x2580 => fill_top(canvas, 4),
        0x2581..=0x2587 => {
            let eighths = code - 0x2580;
            let size = fraction(height, eighths);
            canvas.fill(0, height.saturating_sub(size), width, height);
        }
        0x2588 => canvas.fill(0, 0, width, height),
        0x2589..=0x258F => {
            let eighths = 0x2590 - code;
            let size = fraction(width, eighths);
            canvas.fill(0, 0, size, height);
        }
        0x2590 => canvas.fill(width / 2, 0, width, height),
        0x2591..=0x2593 => draw_shade(canvas, code),
        0x2594 => fill_top(canvas, 1),
        0x2595 => {
            let size = fraction(width, 1);
            canvas.fill(width.saturating_sub(size), 0, width, height);
        }
        0x2596..=0x259F => draw_quadrants(canvas, code),
        _ => {}
    }
}

fn fraction(dim: u32, eighths: u32) -> u32 {
    let value = u64::from(dim) * u64::from(eighths);
    let rounded = value.div_ceil(8);
    u32::try_from(rounded).unwrap_or(dim).min(dim)
}

fn fill_top(canvas: &mut Canvas<'_>, eighths: u32) {
    let size = fraction(canvas.height(), eighths);
    let width = canvas.width();
    canvas.fill(0, 0, width, size);
}

fn draw_shade(canvas: &mut Canvas<'_>, code: u32) {
    let (width, height) = (canvas.width(), canvas.height());
    let (origin_x, origin_y) = canvas.origin();
    for y in 0..height {
        let gy = origin_y.saturating_add(y);
        for x in 0..width {
            let gx = origin_x.saturating_add(x);
            let lit = match code {
                0x2591 => gx % 2 == 0 && gy % 2 == 0,
                0x2592 => (gx + gy) % 2 == 0,
                0x2593 => !(gx % 2 == 1 && gy % 2 == 1),
                _ => false,
            };
            if lit {
                canvas.put(x, y);
            }
        }
    }
}

fn draw_quadrants(canvas: &mut Canvas<'_>, code: u32) {
    let width = canvas.width();
    let height = canvas.height();
    let left_end = width.div_ceil(2);
    let right_start = width / 2;
    let top_end = height.div_ceil(2);
    let bottom_start = height / 2;
    let top_left = (0, 0, left_end, top_end);
    let top_right = (right_start, 0, width, top_end);
    let bottom_left = (0, bottom_start, left_end, height);
    let bottom_right = (right_start, bottom_start, width, height);
    match code {
        0x2596 => rect(canvas, bottom_left),
        0x2597 => rect(canvas, bottom_right),
        0x2598 => rect(canvas, top_left),
        0x2599 => {
            rect(canvas, top_left);
            rect(canvas, bottom_left);
            rect(canvas, bottom_right);
        }
        0x259A => {
            rect(canvas, top_left);
            rect(canvas, bottom_right);
        }
        0x259B => {
            rect(canvas, top_left);
            rect(canvas, top_right);
            rect(canvas, bottom_left);
        }
        0x259C => {
            rect(canvas, top_left);
            rect(canvas, top_right);
            rect(canvas, bottom_right);
        }
        0x259D => rect(canvas, top_right),
        0x259E => {
            rect(canvas, top_right);
            rect(canvas, bottom_left);
        }
        0x259F => {
            rect(canvas, top_right);
            rect(canvas, bottom_left);
            rect(canvas, bottom_right);
        }
        _ => {}
    }
}

fn rect(canvas: &mut Canvas<'_>, area: (u32, u32, u32, u32)) {
    canvas.fill(area.0, area.1, area.2, area.3);
}
