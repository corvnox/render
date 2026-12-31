// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface probing and single-cell rendering helpers.

use corvnox_render::{CellMetrics, RenderOptions, SoftwareRenderer, Surface};

use super::view::{FOREGROUND, FakeView};

pub(super) fn alpha_at(surface: &Surface, x: u32, y: u32) -> u8 {
    let index = ((y * surface.width() + x) * 4 + 3) as usize;
    surface.rgba()[index]
}

pub(super) fn lit_count(surface: &Surface, x0: u32, x1: u32, y0: u32, y1: u32) -> usize {
    let mut count = 0_usize;
    for y in y0..y1 {
        for x in x0..x1 {
            if surface.pixel(x, y) == Some(FOREGROUND) {
                count += 1;
            }
        }
    }
    count
}

pub(super) fn render_text(
    text: &'static str,
    metrics: CellMetrics,
    options: RenderOptions,
) -> Surface {
    let mut view = FakeView::new(1, 1);
    view.set(0, 0, text);
    SoftwareRenderer::with_options(metrics, options)
        .render_view(&view)
        .expect("render")
}
