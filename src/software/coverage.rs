// SPDX-License-Identifier: GPL-3.0-or-later

//! Coverage-bitmap glyph compositing with native placement, clipping and bold.

use corvnox_types::Rgb8;

use crate::font::GlyphBitmap;
use crate::surface::{Surface, blend};

/// Draws `glyph` natively into the cell span starting at `origin`.
///
/// Bitmap pixel `(gx, gy)` lands at
/// `(origin.0 + glyph.left + gx, origin.1 + baseline + glyph.top + gy)`.
/// Pixels outside the `span` rectangle are clipped. Bold applies a one-pixel
/// rightward double-strike by taking the maximum of each pixel's coverage and
/// its left neighbour's coverage, so overlapping strokes blend once.
pub(crate) fn draw_glyph(
    surface: &mut Surface,
    origin: (u32, u32),
    span: (u32, u32),
    baseline: u32,
    glyph: &GlyphBitmap<'_>,
    color: Rgb8,
    bold: bool,
) {
    let (span_width, span_height) = span;
    if span_width == 0 || span_height == 0 || glyph.is_empty() || glyph.coverage.is_empty() {
        return;
    }

    let cell_x = i64::from(origin.0);
    let cell_y = i64::from(origin.1);
    let glyph_x0 = cell_x + i64::from(glyph.left);
    let glyph_y0 = cell_y + i64::from(baseline) + i64::from(glyph.top);
    let bold_width = i64::from(glyph.width) + i64::from(bold);

    // Intersect the glyph's (possibly shifted) bitmap, the cell span, and the
    // surface bounds once so the inner loops need no per-pixel range checks.
    let start_x = cell_x.max(glyph_x0);
    let end_x = (cell_x + i64::from(span_width))
        .min(glyph_x0 + bold_width)
        .min(i64::from(surface.width()));
    let start_y = cell_y.max(glyph_y0);
    let end_y = (cell_y + i64::from(span_height))
        .min(glyph_y0 + i64::from(glyph.height))
        .min(i64::from(surface.height()));
    if start_x >= end_x || start_y >= end_y {
        return;
    }

    let dest_x_start = start_x as usize;
    let dest_x_end = end_x as usize;
    let Ok(row_stride) = usize::try_from(glyph.width) else {
        return;
    };
    let Ok(gx_start) = u32::try_from(start_x - glyph_x0) else {
        return;
    };

    for py in start_y..end_y {
        let dest_y = py as u32;
        let source_y = (py - glyph_y0) as usize;
        let Some(row_start) = source_y.checked_mul(row_stride) else {
            continue;
        };
        // Bound each source row to `width` so coverage from following rows can
        // never bleed in, while a short coverage slice still reads partially
        // and yields zero for missing bytes (matching `coverage_at`).
        let row_remaining = glyph
            .coverage
            .len()
            .saturating_sub(row_start)
            .min(row_stride);
        let source_row = glyph
            .coverage
            .get(row_start..row_start.saturating_add(row_remaining))
            .unwrap_or(&[]);
        let Some(dest_row) = surface.row_mut(dest_y) else {
            continue;
        };
        let Some(dest_row) = dest_row.get_mut(dest_x_start..dest_x_end) else {
            continue;
        };
        let source = source_row.get(gx_start as usize..).unwrap_or(&[]);
        if bold {
            // Each destination column takes max(current, left neighbour).
            // Missing source bytes are transparent, so only the first column
            // past a short row can still receive the previous column's ink.
            let mut previous = if gx_start > 0 {
                source_row.get(gx_start as usize - 1).copied().unwrap_or(0)
            } else {
                0
            };
            let paired = dest_row.len().min(source.len());
            let (dest_paired, dest_rest) = dest_row.split_at_mut(paired);
            for (pixel, &current) in dest_paired.iter_mut().zip(&source[..paired]) {
                let alpha = current.max(previous);
                previous = current;
                if alpha != 0 {
                    *pixel = blend(*pixel, color, alpha);
                }
            }
            if let Some(pixel) = dest_rest.first_mut()
                && previous != 0
            {
                *pixel = blend(*pixel, color, previous);
            }
        } else {
            let paired = dest_row.len().min(source.len());
            for (pixel, &alpha) in dest_row.iter_mut().zip(&source[..paired]) {
                if alpha != 0 {
                    *pixel = blend(*pixel, color, alpha);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;

    fn reference_draw_glyph(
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

    fn patterned_surface(width: u32, height: u32) -> Surface {
        let mut surface = Surface::new(width, height, Rgb8::new(1, 2, 3)).expect("surface");
        for y in 0..height {
            for x in 0..width {
                let value = ((x * 37 + y * 71) % 251) as u8;
                let _ = surface.set_pixel(x, y, Rgb8::new(value, value / 2, 255 - value));
            }
        }
        surface
    }

    #[test]
    fn coverage_draw_matches_reference_for_clipped_ascii_wide_and_bold_cases() {
        let color = Rgb8::new(240, 200, 160);
        let origins = [(0, 0), (1, 2), (5, 3)];
        let spans = [(0, 0), (1, 1), (2, 3), (4, 2), (8, 6)];
        let bounds = [(-3, 1), (-1, 4)];
        let mut checked = 0_usize;
        for origin in origins {
            for span in spans {
                for &(left, top) in &bounds {
                    for (glyph_width, glyph_height) in [(0, 0), (1, 1), (2, 3), (3, 2), (4, 4)] {
                        let full = (glyph_width * glyph_height) as usize;
                        for coverage_len in [0, full / 2, full] {
                            let coverage: Vec<u8> = (0..coverage_len)
                                .map(|index| {
                                    if index % 5 == 0 {
                                        0
                                    } else {
                                        (index * 29 % 251) as u8
                                    }
                                })
                                .collect();
                            let glyph = GlyphBitmap::new(
                                glyph_width,
                                glyph_height,
                                left,
                                top,
                                glyph_width as f32,
                                &coverage,
                            );
                            for bold in [false, true] {
                                let mut expected = patterned_surface(8, 6);
                                reference_draw_glyph(
                                    &mut expected,
                                    origin,
                                    span,
                                    2,
                                    &glyph,
                                    color,
                                    bold,
                                );
                                let mut actual = patterned_surface(8, 6);
                                draw_glyph(&mut actual, origin, span, 2, &glyph, color, bold);
                                assert_eq!(
                                    actual, expected,
                                    "origin={origin:?} span={span:?} left={left} top={top} \
                                     glyph={glyph_width}x{glyph_height} cov={coverage_len} \
                                     bold={bold}"
                                );
                                checked += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(checked, 900);
    }

    #[test]
    fn missing_coverage_bytes_never_bleed_from_following_rows() {
        // 2x2 glyph with coverage for only the first row plus one byte of the
        // second: the last cell of row 0 must not read row 1's first byte.
        let coverage = [255_u8, 0, 255];
        let glyph = GlyphBitmap::new(2, 2, 0, 0, 2.0, &coverage);
        let mut actual = patterned_surface(3, 3);
        draw_glyph(
            &mut actual,
            (0, 0),
            (3, 3),
            0,
            &glyph,
            Rgb8::new(255, 255, 255),
            false,
        );
        let mut expected = patterned_surface(3, 3);
        reference_draw_glyph(
            &mut expected,
            (0, 0),
            (3, 3),
            0,
            &glyph,
            Rgb8::new(255, 255, 255),
            false,
        );
        assert_eq!(actual, expected);
        assert_eq!(actual.pixel(0, 0), Some(Rgb8::new(255, 255, 255)));
        assert_eq!(
            actual.pixel(1, 0),
            Some(patterned_surface(3, 3).pixel(1, 0).unwrap())
        );
        assert_eq!(actual.pixel(0, 1), Some(Rgb8::new(255, 255, 255)));
        assert_eq!(
            actual.pixel(1, 1),
            Some(patterned_surface(3, 3).pixel(1, 1).unwrap())
        );
    }
}
