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

pub(crate) fn draw_mask(
    surface: &mut Surface,
    origin: (u32, u32),
    width: u32,
    height: u32,
    coverage: &[u8],
    foreground: Rgb8,
) -> bool {
    let Some(length) = width
        .checked_mul(height)
        .and_then(|size| usize::try_from(size).ok())
    else {
        return false;
    };

    if width == 0 || height == 0 || coverage.len() != length {
        return false;
    }

    let Ok(stride) = usize::try_from(width) else {
        return false;
    };

    for (row, source) in coverage.chunks_exact(stride).enumerate() {
        let Ok(row) = u32::try_from(row) else {
            return false;
        };

        let y = origin.1.saturating_add(row);

        let Some(destination) = surface.row_span_mut(origin.0, y, width) else {
            continue;
        };

        for (&alpha, pixel) in source.iter().zip(destination) {
            match alpha {
                0 => {}
                255 => *pixel = foreground,
                _ => {
                    *pixel = Rgb8::new(
                        mix(pixel.r, foreground.r, alpha),
                        mix(pixel.g, foreground.g, alpha),
                        mix(pixel.b, foreground.b, alpha),
                    );
                }
            }
        }
    }

    true
}

fn mix(background: u8, foreground: u8, alpha: u8) -> u8 {
    let a = u32::from(alpha);
    let value = (u32::from(foreground) * a + u32::from(background) * (255 - a) + 127) / 255;

    u8::try_from(value).unwrap_or(foreground)
}

#[cfg(test)]
mod mask_tests {
    use super::*;

    #[test]
    fn coverage_blends_with_background() {
        let mut surface = Surface::new(2, 1, Rgb8::new(0, 0, 0)).unwrap();

        assert!(draw_mask(
            &mut surface,
            (0, 0),
            2,
            1,
            &[0, 128],
            Rgb8::new(200, 100, 50),
        ));

        assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(0, 0, 0)));
        assert_eq!(surface.pixel(1, 0), Some(Rgb8::new(100, 50, 25)));
    }
}

#[cfg(test)]
mod mask_span_tests {
    use super::*;

    #[test]
    fn mask_clips_rows_and_preserves_alpha() {
        let bg = Rgb8::new(20, 40, 60);
        let fg = Rgb8::new(200, 100, 50);
        let mut surface = Surface::new(3, 2, bg).unwrap();

        assert!(draw_mask(
            &mut surface,
            (1, 0),
            3,
            3,
            &[0, 255, 255, 128, 0, 255, 255, 255, 255],
            fg,
        ));

        assert_eq!(surface.pixel(0, 0), Some(bg));
        assert_eq!(surface.pixel(1, 0), Some(bg));
        assert_eq!(surface.pixel(2, 0), Some(fg));
        assert_eq!(surface.pixel(0, 1), Some(bg));
        assert_eq!(surface.pixel(1, 1), Some(Rgb8::new(110, 70, 55)));
        assert_eq!(surface.pixel(2, 1), Some(bg));
    }
}
