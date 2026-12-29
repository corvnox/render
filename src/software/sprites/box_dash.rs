// SPDX-License-Identifier: GPL-3.0-or-later

//! Dashed box-drawing lines (`U+2504..=U+250B`, `U+254C..=U+254F`).

use super::box_drawing::axis_bands;
use super::canvas::Canvas;

pub(super) fn dash_count(code: u32) -> Option<u32> {
    match code {
        0x2504..=0x2507 => Some(3),
        0x2508..=0x250B => Some(4),
        0x254C..=0x254F => Some(2),
        _ => None,
    }
}

pub(super) fn draw(canvas: &mut Canvas<'_>, horizontal: bool, style: u8, count: u32, unit: u32) {
    let length = if horizontal {
        canvas.width()
    } else {
        canvas.height()
    };
    if length == 0 || style == 0 || count == 0 {
        return;
    }
    let bands = if horizontal {
        axis_bands(canvas.height(), style, unit)
    } else {
        axis_bands(canvas.width(), style, unit)
    };
    bands.each(|b0, b1| {
        for band in b0..b1 {
            for pos in 0..length {
                let segment = u64::from(pos) * u64::from(count) / u64::from(length);
                if segment % 2 != 0 {
                    continue;
                }
                if horizontal {
                    canvas.put(pos, band);
                } else {
                    canvas.put(band, pos);
                }
            }
        }
    });
}
