// SPDX-License-Identifier: GPL-3.0-or-later

//! Horizontal and vertical box-drawing arm rasterization.

use super::super::canvas::Canvas;
use super::bands::axis_bands;

pub(crate) fn draw_h(canvas: &mut Canvas<'_>, x0: u32, x1: u32, style: u8, unit: u32) {
    if style == 0 || x0 >= x1 || canvas.height() == 0 {
        return;
    }
    let bands = axis_bands(canvas.height(), style, unit);
    bands.each(|y0, y1| {
        for y in y0..y1 {
            for x in x0..x1 {
                canvas.put(x, y);
            }
        }
    });
}

pub(crate) fn draw_v(canvas: &mut Canvas<'_>, y0: u32, y1: u32, style: u8, unit: u32) {
    if style == 0 || y0 >= y1 || canvas.width() == 0 {
        return;
    }
    let bands = axis_bands(canvas.width(), style, unit);
    bands.each(|x0, x1| {
        for x in x0..x1 {
            for y in y0..y1 {
                canvas.put(x, y);
            }
        }
    });
}
