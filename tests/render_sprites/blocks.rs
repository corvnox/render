// SPDX-License-Identifier: GPL-3.0-or-later

//! Full block element rendering tests.

use corvnox_render::{CellMetrics, RenderOptions};

use super::probe::{alpha_at, render_text};
use super::view::BACKGROUND;

#[test]
fn full_block_fills_cell_at_multiple_sizes() {
    let defaults = RenderOptions::default();
    for metrics in [
        CellMetrics::new(6, 10, 0).expect("metrics"),
        CellMetrics::new(8, 16, 0).expect("metrics"),
        CellMetrics::new(13, 21, 2).expect("metrics"),
    ] {
        let surface = render_text("\u{2588}", metrics, defaults);
        let pad = metrics.padding();
        assert_eq!(
            (surface.width(), surface.height()),
            (
                metrics.cell_width() + pad * 2,
                metrics.cell_height() + pad * 2
            )
        );
        if pad > 0 {
            assert_eq!(surface.pixel(0, 0), Some(BACKGROUND));
            assert_eq!(alpha_at(&surface, 0, 0), 0);
        }
        for y in 0..metrics.cell_height() {
            for x in 0..metrics.cell_width() {
                let px = pad + x;
                let py = pad + y;
                assert_eq!(surface.pixel(px, py), Some(super::view::FOREGROUND));
                assert_eq!(alpha_at(&surface, px, py), 255);
            }
        }
    }
}
