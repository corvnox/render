// SPDX-License-Identifier: GPL-3.0-or-later

//! Underline, strikethrough and overline drawing for one cell span.

use corvnox_types::{Rgb8, UnderlineStyle};

use crate::style::CellStyle;
use crate::surface::Surface;

pub(crate) fn draw(
    surface: &mut Surface,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    style: &CellStyle,
) {
    if width == 0 || height == 0 {
        return;
    }
    if style.overline {
        fill_row(surface, x, y, width, style.fg);
    }
    if style.strikethrough {
        let row = y.saturating_add(height / 2);
        fill_row(surface, x, row, width, style.fg);
    }
    match style.underline {
        UnderlineStyle::None => {}
        UnderlineStyle::Single => {
            let row = underline_row(y, height, 0);
            fill_row(surface, x, row, width, style.underline_color);
        }
        UnderlineStyle::Double => {
            let first = underline_row(y, height, 2);
            let second = underline_row(y, height, 0);
            fill_row(surface, x, first, width, style.underline_color);
            fill_row(surface, x, second, width, style.underline_color);
        }
        UnderlineStyle::Curly => {
            let base = underline_row(y, height, 0);
            for dx in 0..width {
                let wave = (dx / 2) % 2;
                let row = if wave == 1 && base > y {
                    base - 1
                } else {
                    base
                };
                let _ = surface.set_pixel(x.saturating_add(dx), row, style.underline_color);
            }
        }
        UnderlineStyle::Dotted => {
            let row = underline_row(y, height, 0);
            for dx in 0..width {
                if dx % 2 == 0 {
                    let _ = surface.set_pixel(x.saturating_add(dx), row, style.underline_color);
                }
            }
        }
        UnderlineStyle::Dashed => {
            let row = underline_row(y, height, 0);
            for dx in 0..width {
                if (dx / 2) % 2 == 0 {
                    let _ = surface.set_pixel(x.saturating_add(dx), row, style.underline_color);
                }
            }
        }
    }
}

fn underline_row(y: u32, height: u32, offset_up: u32) -> u32 {
    let max_dy = height.saturating_sub(1);
    let dy = height
        .saturating_sub(2)
        .saturating_sub(offset_up)
        .min(max_dy);
    y.saturating_add(dy)
}

fn fill_row(surface: &mut Surface, x: u32, y: u32, width: u32, color: Rgb8) {
    for dx in 0..width {
        let _ = surface.set_pixel(x.saturating_add(dx), y, color);
    }
}
