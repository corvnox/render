// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback mapping and cursor hiding tests.

use corvnox_render::{Attrs, CellPos, ColorSpec, CursorView, Rgb8};

use super::palette::{BACKGROUND, PALETTE_2};
use super::probe::{count_foreground, render};
use super::view::{ScrolledView, TestCell};

#[test]
fn fake_scrolled_view_maps_history_above_active_and_hides_cursor() {
    let mut view = ScrolledView::new(3, 3, 2);
    view.set_history(0, 0, ScrolledView::narrow("o"));
    view.set_history(1, 0, ScrolledView::narrow("H"));
    view.set_history(1, 1, ScrolledView::narrow("i"));
    view.set_history(
        1,
        2,
        TestCell {
            attrs: Attrs {
                bg: ColorSpec::Indexed(2),
                ..Attrs::default()
            },
            ..TestCell::default()
        },
    );
    view.set_active(0, 0, ScrolledView::narrow("A"));
    view.cursor = CursorView::new(CellPos::new(1, 0), 0, Rgb8::new(255, 255, 255), true);

    view.offset = 1;
    let scrolled = render(&view);
    assert_eq!(scrolled.pixel(16, 15), Some(PALETTE_2));
    assert!(count_foreground(&scrolled, 0, 16) > 0);
    assert!(count_foreground(&scrolled, 16, 32) > 0);
    assert_eq!(count_foreground(&scrolled, 32, 48), 0);
    assert_eq!(scrolled.pixel(0, 32), Some(BACKGROUND));

    let saved_cursor = view.cursor;
    view.cursor = CursorView::new(CellPos::new(1, 0), 0, Rgb8::new(255, 255, 255), false);
    assert_eq!(scrolled, render(&view));
    view.cursor = saved_cursor;

    view.offset = 0;
    let active = render(&view);
    let inverted = Rgb8::new(255 - BACKGROUND.r, 255 - BACKGROUND.g, 255 - BACKGROUND.b);
    assert_eq!(active.pixel(0, 16), Some(inverted));
    assert_ne!(active, scrolled);

    view.offset = 99;
    let clamped = render(&view);
    view.offset = 2;
    assert_eq!(clamped, render(&view));
}
