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
#[cfg(test)]
pub(crate) fn draw_glyph(
    surface: &mut Surface,
    origin: (u32, u32),
    span: (u32, u32),
    baseline: u32,
    glyph: &GlyphBitmap<'_>,
    color: Rgb8,
    bold: bool,
) {
    draw(surface, origin, span, baseline, glyph, color, bold, true);
}

/// Draws `glyph` clipped to the row span but free to overhang horizontally.
///
/// Wide glyphs (box-drawing, block elements, Nerd Font icons) may exceed a
/// narrow cell; only the surface bounds clip them horizontally so ink is not
/// truncated, while vertical clipping still prevents row bleed.
pub(crate) fn draw_glyph_overhang(
    surface: &mut Surface,
    origin: (u32, u32),
    span: (u32, u32),
    baseline: u32,
    glyph: &GlyphBitmap<'_>,
    color: Rgb8,
    bold: bool,
) {
    draw(surface, origin, span, baseline, glyph, color, bold, false);
}

#[allow(clippy::too_many_arguments)]
fn draw(
    surface: &mut Surface,
    origin: (u32, u32),
    span: (u32, u32),
    baseline: u32,
    glyph: &GlyphBitmap<'_>,
    color: Rgb8,
    bold: bool,
    clip_horizontal: bool,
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

    // Intersect the glyph's (possibly shifted) bitmap, the chosen horizontal
    // clip, the cell row span, and the surface bounds once so the inner loops
    // need no per-pixel range checks.
    let clip_x0 = if clip_horizontal { cell_x } else { 0 };
    let clip_x1 = if clip_horizontal {
        cell_x + i64::from(span_width)
    } else {
        i64::from(surface.width())
    };
    let start_x = clip_x0.max(glyph_x0).max(0);
    let end_x = clip_x1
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
