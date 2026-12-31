// SPDX-License-Identifier: GPL-3.0-or-later

//! Renderer trait, theme, image and error API tests.

use corvnox_render::{
    Attrs, CellExtent, CellMetrics, GlyphMetrics, ImageLayer, Renderer, Rgb8, SoftwareRenderer,
    Theme,
};

use super::doubles::{DotSource, HugeView};
use super::view::FakeView;

#[test]
fn renderer_trait_is_object_safe_and_matches_inherent_methods() {
    let mut view = FakeView::new(2, 1);
    view.set(0, 0, Attrs::default(), CellExtent::Narrow, Some("A"));
    let theme = Theme {
        background: Some(Rgb8::new(0, 0, 0)),
        foreground: Some(Rgb8::new(255, 255, 255)),
        cursor: None,
    };
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let inherent = renderer
        .render_frame(&view, theme, &[])
        .expect("inherent frame");
    let object: &dyn Renderer = &renderer;
    let dynamic = object.render_frame(&view, theme, &[]).expect("trait frame");
    assert_eq!(inherent, dynamic);

    let mut source = DotSource {
        metrics: GlyphMetrics::new(4, 4, 2),
    };
    let glyph_frame = object
        .render_frame_with_glyphs(&view, theme, &mut source, &[])
        .expect("trait glyph frame");
    assert_eq!((glyph_frame.width(), glyph_frame.height()), (8, 4));
    assert_eq!(glyph_frame.pixel(0, 2), Some(Rgb8::new(255, 255, 255)));
}

#[test]
fn fake_view_accepts_theme_and_image_layers() {
    let mut view = FakeView::new(1, 1);
    view.set(0, 0, Attrs::default(), CellExtent::Narrow, Some("A"));
    let theme = Theme {
        background: Some(Rgb8::new(0, 0, 0)),
        foreground: Some(Rgb8::new(255, 255, 255)),
        cursor: None,
    };
    let pixels = [255, 0, 0, 255];
    let layer = ImageLayer::new(&pixels, 1, 1, 0, 0, 4, 4);
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_frame(&view, theme, &[layer])
        .expect("render with image");
    assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(255, 0, 0)));
    assert!(surface.pixels().contains(&Rgb8::new(255, 255, 255)));
    assert_eq!(surface.pixel(4, 0), Some(Rgb8::new(0, 0, 0)));
}

#[test]
fn fake_view_too_large_returns_error() {
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    assert_eq!(
        renderer
            .render_view(&HugeView)
            .map(|surface| (surface.width(), surface.height())),
        Err(corvnox_render::RenderError::TooLarge)
    );
}
