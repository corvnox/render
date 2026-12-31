// SPDX-License-Identifier: GPL-3.0-or-later

//! Pixel blitting for a clipped glyph.

use corvnox_types::Rgb8;

use super::clip::Clip;
use crate::font::GlyphBitmap;
use crate::surface::{Surface, composite};

pub(super) fn blit(
    surface: &mut Surface,
    glyph: &GlyphBitmap<'_>,
    color: Rgb8,
    bold: bool,
    clip: &Clip,
) {
    for py in clip.start_y..clip.end_y {
        let dest_y = py as u32;
        let source_y = (py - clip.glyph_y0) as usize;
        let Some(row_start) = source_y.checked_mul(clip.row_stride) else {
            continue;
        };
        // Bound each source row to `width` so coverage from following rows can
        // never bleed in, while a short coverage slice still reads partially
        // and yields zero for missing bytes (matching `coverage_at`).
        let row_remaining = glyph
            .coverage
            .len()
            .saturating_sub(row_start)
            .min(clip.row_stride);
        let source_row = glyph
            .coverage
            .get(row_start..row_start.saturating_add(row_remaining))
            .unwrap_or(&[]);
        let Some((dest_row, rgba_row)) = surface.row_pair_mut(dest_y) else {
            continue;
        };
        let Some(dest_row) = dest_row.get_mut(clip.dest_x_start..clip.dest_x_end) else {
            continue;
        };
        let Some(rgba_start) = clip.dest_x_start.checked_mul(4) else {
            continue;
        };
        let Some(rgba_end) = clip.dest_x_end.checked_mul(4) else {
            continue;
        };
        let Some(rgba_row) = rgba_row.get_mut(rgba_start..rgba_end) else {
            continue;
        };
        let source = source_row.get(clip.gx_start as usize..).unwrap_or(&[]);
        let mut previous = if bold && clip.gx_start > 0 {
            source_row
                .get(clip.gx_start as usize - 1)
                .copied()
                .unwrap_or(0)
        } else {
            0
        };
        for (index, (pixel, rgba)) in dest_row
            .iter_mut()
            .zip(rgba_row.as_chunks_mut::<4>().0)
            .enumerate()
        {
            let current = source.get(index).copied().unwrap_or(0);
            let alpha = if bold {
                let value = current.max(previous);
                previous = current;
                value
            } else {
                current
            };
            if alpha == 0 {
                continue;
            }
            composite(pixel, rgba, color, alpha);
        }
    }
}
