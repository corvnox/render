// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor overlay alpha tests.

use corvnox_render::{CellMetrics, CellPos, CursorView, Rgb8, SoftwareRenderer};

use super::probe::alpha_at;
use super::view::FakeView;

#[test]
fn cursor_overlay_is_opaque() {
    let mut view = FakeView::new(1, 1);
    view.cursor = CursorView::new(CellPos::new(0, 0), 0, Rgb8::new(255, 255, 255), true);
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_view(&view)
        .expect("render");
    for y in 0..16 {
        for x in 0..8 {
            assert_eq!(alpha_at(&surface, x, y), 255);
        }
    }
}
