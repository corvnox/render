// SPDX-License-Identifier: GPL-3.0-or-later

//! Independent reference drawing model and patterned surfaces.

use corvnox_types::Rgb8;

use crate::font::GlyphBitmap;
use crate::surface::{Surface, blend};

pub(super) fn reference_draw_glyph(
    surface: &mut Surface,
    origin: (u32, u32),
    span: (u32, u32),
    baseline: u32,
    glyph: &GlyphBitmap<'_>,
    color: Rgb8,
    bold: bool,
) {
    let (width, height) = span;
    if width == 0 || height == 0 || glyph.is_empty() || glyph.coverage.is_empty() {
        return;
    }
    let cell_x = i64::from(origin.0);
    let cell_y = i64::from(origin.1);
    let glyph_x0 = cell_x + i64::from(glyph.left);
    let glyph_y0 = cell_y + i64::from(baseline) + i64::from(glyph.top);
    let bold_width = i64::from(glyph.width) + i64::from(bold);
    let start_x = cell_x.max(glyph_x0);
    let end_x = (cell_x + i64::from(width)).min(glyph_x0 + bold_width);
    let start_y = cell_y.max(glyph_y0);
    let end_y = (cell_y + i64::from(height)).min(glyph_y0 + i64::from(glyph.height));
    if start_x >= end_x || start_y >= end_y {
        return;
    }
    let coverage_at = |x: i64, y: u32| -> u8 {
        let Ok(x) = u32::try_from(x) else {
            return 0;
        };
        glyph.coverage_at(x, y)
    };
    for py in start_y..end_y {
        let Ok(source_y) = u32::try_from(py - glyph_y0) else {
            continue;
        };
        let Ok(dest_y) = u32::try_from(py) else {
            continue;
        };
        for px in start_x..end_x {
            let gx = px - glyph_x0;
            let mut alpha = coverage_at(gx, source_y);
            if bold && gx > 0 {
                alpha = alpha.max(coverage_at(gx - 1, source_y));
            }
            if alpha == 0 {
                continue;
            }
            let Ok(dest_x) = u32::try_from(px) else {
                continue;
            };
            if let Some(background) = surface.pixel(dest_x, dest_y) {
                let _ = surface.set_pixel(dest_x, dest_y, blend(background, color, alpha));
            }
        }
    }
}

pub(super) fn patterned_surface(width: u32, height: u32) -> Surface {
    let mut surface = Surface::new(width, height, Rgb8::new(1, 2, 3)).expect("surface");
    for y in 0..height {
        for x in 0..width {
            let value = ((x * 37 + y * 71) % 251) as u8;
            let _ = surface.set_pixel(x, y, Rgb8::new(value, value / 2, 255 - value));
        }
    }
    surface
}
