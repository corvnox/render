// SPDX-License-Identifier: GPL-3.0-or-later

//! External glyph-source pass with built-in fallback.

use super::cells::for_each_cell;
use crate::font::{self, GlyphMetrics, GlyphSource};
use crate::frame::FrameView;
use crate::metrics::CellMetrics;
use crate::options::RenderOptions;
use crate::software::sprites::{self, SpriteRequest};
use crate::software::{coverage, raster};
use crate::style::Theme;
use crate::surface::Surface;

/// Draws glyphs supplied by `source`, falling back to the built-in bitmap
/// glyph for clusters the source declines to draw.
pub(crate) fn paint_with_source<V: FrameView + ?Sized, G: GlyphSource + ?Sized>(
    surface: &mut Surface,
    view: &V,
    metrics: CellMetrics,
    theme: Theme,
    glyph_metrics: GlyphMetrics,
    source: &mut G,
    options: RenderOptions,
) {
    for_each_cell(
        surface,
        view,
        metrics,
        theme,
        |surface, text, origin, span, style| {
            let request = || SpriteRequest {
                origin,
                width: metrics.cell_width(),
                height: metrics.cell_height(),
                text,
                color: style.fg,
                bold: style.bold,
                options,
            };
            if !options.prefer_font && sprites::draw(surface, request()) {
                return;
            }
            match source.glyph_for(text) {
                Some(glyph) => coverage::draw_glyph_overhang(
                    surface,
                    origin,
                    span,
                    glyph_metrics.baseline,
                    &glyph,
                    style.fg,
                    style.bold,
                ),
                None => {
                    if sprites::draw(surface, request()) {
                        return;
                    }
                    let fallback = font::glyph_for(text);
                    raster::draw_glyph(
                        surface, origin, span.0, span.1, fallback, style.fg, style.bold,
                    );
                }
            }
        },
    );
}
