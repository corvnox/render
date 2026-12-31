// SPDX-License-Identifier: GPL-3.0-or-later

//! Styled history cell rendering tests.

use corvnox_render::{Attrs, CellExtent, ColorSpec};

use super::palette::{BACKGROUND, FOREGROUND, PALETTE_1, PALETTE_2};
use super::probe::{count_color, count_foreground, render};
use super::view::{ScrolledView, TestCell};

#[test]
fn fake_scrolled_view_renders_wide_styled_history_cells() {
    let mut view = ScrolledView::new(4, 2, 1);
    let wide = Attrs {
        bg: ColorSpec::Indexed(2),
        ..Attrs::default()
    };
    view.set_history(0, 0, ScrolledView::text_cell("中", CellExtent::Wide, wide));
    view.set_history(
        0,
        1,
        TestCell {
            attrs: wide,
            extent: CellExtent::Continuation,
            ..TestCell::default()
        },
    );
    let styled = Attrs {
        fg: ColorSpec::Indexed(1),
        bg: ColorSpec::Indexed(2),
        ..Attrs::default()
    };
    view.set_history(
        0,
        2,
        ScrolledView::text_cell("X", CellExtent::Narrow, styled),
    );
    view.set_active(0, 0, ScrolledView::narrow("Z"));
    view.offset = 1;

    let surface = render(&view);
    assert!(count_color(&surface, 0, 8, 0, 16, PALETTE_2) > 0);
    assert!(count_color(&surface, 8, 16, 0, 16, PALETTE_2) > 0);
    assert!(count_color(&surface, 16, 24, 0, 16, PALETTE_2) > 0);
    assert!(count_color(&surface, 0, 16, 0, 16, FOREGROUND) > 0);
    assert!(count_color(&surface, 16, 24, 0, 16, PALETTE_1) > 0);
    assert_eq!(surface.pixel(24, 15), Some(BACKGROUND));
    assert!(count_foreground(&surface, 16, 32) > 0);
}
