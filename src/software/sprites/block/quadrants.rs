// SPDX-License-Identifier: GPL-3.0-or-later

//! Quadrant block elements (`U+2596..=U+259F`).

use super::super::canvas::Canvas;

pub(super) fn draw_quadrants(canvas: &mut Canvas<'_>, code: u32) {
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
