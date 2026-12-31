// SPDX-License-Identifier: GPL-3.0-or-later

//! Box-drawing connection and edge tests.

use corvnox_render::{CellMetrics, RenderOptions, SoftwareRenderer};

use super::probe::{alpha_at, render_text};
use super::view::{FOREGROUND, FakeView};

#[test]
fn box_drawing_reaches_cell_edges_and_connects() {
    let defaults = RenderOptions::default();
    let metrics = CellMetrics::default();

    let horizontal = render_text("\u{2500}", metrics, defaults);
    let row = (0..16)
        .find(|&y| horizontal.pixel(0, y) == Some(FOREGROUND))
        .expect("horizontal arm starts at left edge");
    for x in 0..8 {
        assert_eq!(horizontal.pixel(x, row), Some(FOREGROUND));
        assert_eq!(alpha_at(&horizontal, x, row), 255);
    }
    assert_eq!(horizontal.pixel(7, row), Some(FOREGROUND));

    let vertical = render_text("\u{2502}", metrics, defaults);
    let col = (0..8)
        .find(|&x| vertical.pixel(x, 0) == Some(FOREGROUND))
        .expect("vertical arm starts at top edge");
    for y in 0..16 {
        assert_eq!(vertical.pixel(col, y), Some(FOREGROUND));
    }

    let corner = render_text("\u{250C}", metrics, defaults);
    assert!((0..16).any(|y| corner.pixel(7, y) == Some(FOREGROUND)));
    assert!((0..8).any(|x| corner.pixel(x, 15) == Some(FOREGROUND)));

    let arc = render_text("\u{256D}", metrics, defaults);
    assert!((0..16).any(|y| arc.pixel(7, y) == Some(FOREGROUND)));
    assert!((0..8).any(|x| arc.pixel(x, 15) == Some(FOREGROUND)));

    let double = render_text("\u{2550}", metrics, defaults);
    let double_rows = (0..16)
        .filter(|&y| {
            double.pixel(0, y) == Some(FOREGROUND) && double.pixel(7, y) == Some(FOREGROUND)
        })
        .count();
    assert_eq!(double_rows, 4);

    let mut chain = FakeView::new(2, 1);
    chain.set(0, 0, "\u{2500}");
    chain.set(0, 1, "\u{2500}");
    let surface = SoftwareRenderer::new(metrics)
        .render_view(&chain)
        .expect("render");
    let row = (0..16)
        .find(|&y| surface.pixel(0, y) == Some(FOREGROUND))
        .expect("chained row");
    for x in 0..16 {
        assert_eq!(surface.pixel(x, row), Some(FOREGROUND), "x={x}");
    }
}
