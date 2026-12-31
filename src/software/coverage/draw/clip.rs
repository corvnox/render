// SPDX-License-Identifier: GPL-3.0-or-later

//! Glyph and surface clipping bounds.

use crate::font::GlyphBitmap;
use crate::surface::Surface;

pub(super) struct Clip {
    pub(super) dest_x_start: usize,
    pub(super) dest_x_end: usize,
    pub(super) start_y: i64,
    pub(super) end_y: i64,
    pub(super) row_stride: usize,
    pub(super) gx_start: u32,
    pub(super) glyph_y0: i64,
}

impl Clip {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        surface: &Surface,
        origin: (u32, u32),
        span: (u32, u32),
        baseline: u32,
        glyph: &GlyphBitmap<'_>,
        bold: bool,
        clip_horizontal: bool,
    ) -> Option<Self> {
        let (span_width, span_height) = span;
        if span_width == 0 || span_height == 0 || glyph.is_empty() || glyph.coverage.is_empty() {
            return None;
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
            return None;
        }

        let dest_x_start = start_x as usize;
        let dest_x_end = end_x as usize;
        let row_stride = usize::try_from(glyph.width).ok()?;
        let gx_start = u32::try_from(start_x - glyph_x0).ok()?;

        Some(Self {
            dest_x_start,
            dest_x_end,
            start_y,
            end_y,
            row_stride,
            gx_start,
            glyph_y0,
        })
    }
}
