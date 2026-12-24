// SPDX-License-Identifier: GPL-3.0-or-later

//! Glyph blitting with nearest-neighbor scaling and bold double-strike.

use corvnox_types::Rgb8;

use crate::font::Glyph;
use crate::surface::Surface;

pub(crate) fn draw_glyph(
    surface: &mut Surface,
    origin: (u32, u32),
    width: u32,
    height: u32,
    glyph: Glyph,
    color: Rgb8,
    bold: bool,
) {
    let (x, y) = origin;
    if width == 0 || height == 0 {
        return;
    }
    for py in 0..height {
        let sy = py.saturating_mul(8) / height;
        let dest_y = y.saturating_add(py);
        for px in 0..width {
            let sx = px.saturating_mul(8) / width;
            if !glyph.pixel(sx, sy) {
                continue;
            }
            let dest_x = x.saturating_add(px);
            let _ = surface.set_pixel(dest_x, dest_y, color);
            if bold && px.saturating_add(1) < width {
                let shifted = x.saturating_add(px.saturating_add(1));
                let _ = surface.set_pixel(shifted, dest_y, color);
            }
        }
    }
}
