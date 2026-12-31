// SPDX-License-Identifier: GPL-3.0-or-later

//! Block element dispatch.

use super::super::canvas::Canvas;
use super::{fill, quadrants, shade};

pub(crate) fn draw(canvas: &mut Canvas<'_>, code: u32) {
    let width = canvas.width();
    let height = canvas.height();
    if width == 0 || height == 0 {
        return;
    }
    match code {
        0x2580 => fill::fill_top(canvas, 4),
        0x2581..=0x2587 => {
            let eighths = code - 0x2580;
            let size = fill::fraction(height, eighths);
            canvas.fill(0, height.saturating_sub(size), width, height);
        }
        0x2588 => canvas.fill(0, 0, width, height),
        0x2589..=0x258F => {
            let eighths = 0x2590 - code;
            let size = fill::fraction(width, eighths);
            canvas.fill(0, 0, size, height);
        }
        0x2590 => canvas.fill(width / 2, 0, width, height),
        0x2591..=0x2593 => shade::draw_shade(canvas, code),
        0x2594 => fill::fill_top(canvas, 1),
        0x2595 => {
            let size = fill::fraction(width, 1);
            canvas.fill(width.saturating_sub(size), 0, width, height);
        }
        0x2596..=0x259F => quadrants::draw_quadrants(canvas, code),
        _ => {}
    }
}
