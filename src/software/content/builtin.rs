// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in bitmap glyph pass.

use super::cells::for_each_cell;
use crate::font;
use crate::frame::FrameView;
use crate::metrics::CellMetrics;
use crate::options::RenderOptions;
use crate::software::raster;
use crate::software::sprites::{self, SpriteRequest};
use crate::style::Theme;
use crate::surface::Surface;

/// Draws the built-in bitmap glyph for every visible cell.
pub(crate) fn paint<V: FrameView + ?Sized>(
    surface: &mut Surface,
    view: &V,
    metrics: CellMetrics,
    theme: Theme,
    options: RenderOptions,
) {
    for_each_cell(
        surface,
        view,
        metrics,
        theme,
        |surface, text, origin, span, style| {
            let request = SpriteRequest {
                origin,
                width: metrics.cell_width(),
                height: metrics.cell_height(),
                text,
                color: style.fg,
                bold: style.bold,
                options,
            };
            if sprites::draw(surface, request) {
                return;
            }
            let glyph = font::glyph_for(text);
            raster::draw_glyph(surface, origin, span.0, span.1, glyph, style.fg, style.bold);
        },
    );
}
