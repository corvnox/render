// SPDX-License-Identifier: GPL-3.0-or-later

//! Basic fake-view rendering tests.

use corvnox_render::{AttrFlags, Attrs, CellExtent, CellMetrics, ColorSpec, SoftwareRenderer};

use super::palette::{BACKGROUND, PALETTE_1, PALETTE_2};
use super::probe::count_non_background;
use super::view::FakeView;

#[test]
fn fake_view_renders_backgrounds_glyphs_and_palette_without_kernel() {
    let mut view = FakeView::new(3, 1);
    let indexed = Attrs {
        fg: ColorSpec::Indexed(1),
        bg: ColorSpec::Indexed(2),
        ..Attrs::default()
    };
    view.set(0, 0, indexed, CellExtent::Narrow, Some("A"));
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let surface = renderer.render_view(&view).expect("render view");

    assert_eq!((surface.width(), surface.height()), (24, 16));
    assert_eq!(surface.pixel(0, 0), Some(PALETTE_2));
    assert!(surface.pixels().contains(&PALETTE_1));
    assert_eq!(surface.pixel(8, 0), Some(BACKGROUND));
    assert_eq!(surface.pixel(0, 15), Some(PALETTE_2));
}

#[test]
fn fake_view_honors_wide_continuation_blank_and_attributes() {
    let mut view = FakeView::new(4, 1);
    view.set(0, 0, Attrs::default(), CellExtent::Wide, Some("中"));
    view.set(0, 1, Attrs::default(), CellExtent::Continuation, None);
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let surface = renderer.render_view(&view).expect("render view");
    assert!(count_non_background(&surface, 0, 8) > 0);
    assert!(count_non_background(&surface, 8, 16) > 0);
    assert_eq!(count_non_background(&surface, 16, 32), 0);

    let mut hidden = FakeView::new(1, 1);
    let attrs = Attrs {
        flags: AttrFlags::HIDDEN,
        ..Attrs::default()
    };
    hidden.set(0, 0, attrs, CellExtent::Narrow, Some("A"));
    let surface = renderer.render_view(&hidden).expect("render hidden");
    assert!(surface.pixels().iter().all(|pixel| *pixel == BACKGROUND));
}
