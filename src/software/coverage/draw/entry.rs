// SPDX-License-Identifier: GPL-3.0-or-later

//! Public glyph drawing entry points.

use corvnox_types::Rgb8;

use super::blit::blit;
use super::clip::Clip;
use crate::font::GlyphBitmap;
use crate::surface::Surface;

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
    let Some(clip) = Clip::new(
        surface,
        origin,
        span,
        baseline,
        glyph,
        bold,
        clip_horizontal,
    ) else {
        return;
    };
    blit(surface, glyph, color, bold, &clip);
}
