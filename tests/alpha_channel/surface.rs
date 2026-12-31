// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface RGBA storage tests.

use corvnox_render::{AttrFlags, Attrs, CellMetrics, ColorSpec, Rgb8, SoftwareRenderer, Surface};

use super::probe::alpha_at;
use super::view::{BACKGROUND, FakeView};

#[test]
fn surface_rgba_is_packed_and_starts_transparent() {
    let mut surface = Surface::new(2, 1, Rgb8::new(1, 2, 3)).expect("surface");
    assert_eq!(surface.rgba(), &[1, 2, 3, 0, 1, 2, 3, 0]);
    assert!(surface.set_pixel(1, 0, Rgb8::new(4, 5, 6)));
    assert_eq!(surface.rgba(), &[1, 2, 3, 0, 4, 5, 6, 255]);
    assert_eq!(surface.pixel(1, 0), Some(Rgb8::new(4, 5, 6)));
}

#[test]
fn default_background_is_transparent_and_explicit_background_is_opaque() {
    let view = FakeView::new(1, 1);
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_view(&view)
        .expect("render");
    assert_eq!(surface.pixel(0, 0), Some(BACKGROUND));
    assert_eq!(surface.rgba().len(), surface.pixels().len() * 4);
    assert_eq!(alpha_at(&surface, 0, 0), 0);

    let mut explicit = FakeView::new(1, 1);
    let attrs = Attrs {
        bg: ColorSpec::Rgb(Rgb8::new(1, 2, 3)),
        ..Attrs::default()
    };
    explicit.set(0, 0, attrs, None);
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_view(&explicit)
        .expect("render");
    assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(1, 2, 3)));
    assert_eq!(alpha_at(&surface, 7, 15), 255);

    let mut reversed = FakeView::new(1, 1);
    let attrs = Attrs {
        flags: AttrFlags::REVERSE,
        ..Attrs::default()
    };
    reversed.set(0, 0, attrs, Some("A"));
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_view(&reversed)
        .expect("render");
    assert_eq!(alpha_at(&surface, 0, 15), 255);
}
