// SPDX-License-Identifier: GPL-3.0-or-later

//! Rendering and pixel-counting helpers.

use corvnox_render::{CellMetrics, Renderer, Rgb8, SoftwareRenderer, Surface, Theme};

use super::palette::FOREGROUND;
use super::view::ScrolledView;

pub(super) fn render(view: &ScrolledView) -> Surface {
    let renderer: &dyn Renderer = &SoftwareRenderer::new(CellMetrics::default());
    renderer
        .render_frame(view, Theme::default(), &[])
        .expect("render")
}

pub(super) fn count_foreground(surface: &Surface, y0: u32, y1: u32) -> usize {
    let mut count = 0_usize;
    for y in y0..y1 {
        for x in 0..surface.width() {
            if surface.pixel(x, y) == Some(FOREGROUND) {
                count += 1;
            }
        }
    }
    count
}

pub(super) fn count_color(
    surface: &Surface,
    x0: u32,
    x1: u32,
    y0: u32,
    y1: u32,
    color: Rgb8,
) -> usize {
    let mut count = 0_usize;
    for y in y0..y1 {
        for x in x0..x1 {
            if surface.pixel(x, y) == Some(color) {
                count += 1;
            }
        }
    }
    count
}
