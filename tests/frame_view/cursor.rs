// SPDX-License-Identifier: GPL-3.0-or-later

//! Fake-view cursor tests.

use corvnox_render::{CellMetrics, CellPos, CursorView, Rgb8, SoftwareRenderer};

use super::palette::BACKGROUND;
use super::view::FakeView;

#[test]
fn fake_view_cursor_visibility_style_and_color() {
    let mut view = FakeView::new(2, 1);
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let hidden = renderer.render_view(&view).expect("hidden cursor");
    assert!(hidden.pixels().iter().all(|pixel| *pixel == BACKGROUND));

    view.cursor = CursorView::new(CellPos::new(0, 1), 0, Rgb8::new(255, 255, 255), true);
    let block = renderer.render_view(&view).expect("block cursor");
    let inverted = Rgb8::new(255 - BACKGROUND.r, 255 - BACKGROUND.g, 255 - BACKGROUND.b);
    assert_eq!(block.pixel(8, 0), Some(inverted));
    assert_eq!(block.pixel(0, 0), Some(BACKGROUND));

    let cursor_color = Rgb8::new(7, 8, 9);
    view.cursor = CursorView::new(CellPos::new(0, 0), 4, cursor_color, true);
    let underline = renderer.render_view(&view).expect("underline cursor");
    assert_eq!(underline.pixel(0, 14), Some(cursor_color));
    assert_eq!(underline.pixel(0, 0), Some(BACKGROUND));
}
