// SPDX-License-Identifier: GPL-3.0-or-later

//! Text and glyph compositing above image layers.

use corvnox_render::{GlyphMetrics, ImageLayer, Rgb8};

use super::fixtures::{DotSource, FallbackSource, foreground, hidden_terminal, renderer, theme};

#[test]
fn text_draws_over_images_in_both_render_paths() {
    let mut terminal = hidden_terminal(2, 1);
    terminal.feed(b"Hi");
    let renderer = renderer();
    let red = [255, 0, 0, 255];
    let layer = ImageLayer::new(&red, 1, 1, 0, 0, 16, 16);
    let surface = renderer
        .render_themed_with_images(&terminal, theme(), &[layer])
        .expect("render");
    let red_color = Rgb8::new(255, 0, 0);
    let white = Rgb8::new(255, 255, 255);
    assert!(surface.pixels().contains(&red_color));
    assert!(
        surface.pixels().contains(&white),
        "glyph pixels stay visible over the image"
    );
    assert!(
        surface
            .pixels()
            .iter()
            .all(|pixel| *pixel == red_color || *pixel == white)
    );

    let blank = hidden_terminal(2, 1);
    let image_only = renderer
        .render_themed_with_images(&blank, theme(), &[layer])
        .expect("render");
    assert!(image_only.pixels().iter().all(|p| *p == red_color));

    let mut source = FallbackSource {
        metrics: GlyphMetrics::new(8, 16, 12),
    };
    let glyph_surface = renderer
        .render_with_glyphs_and_images(&terminal, theme(), &mut source, &[layer])
        .expect("render");
    assert_eq!(glyph_surface, surface);

    let mut fallback = FallbackSource {
        metrics: GlyphMetrics::new(8, 16, 12),
    };
    let no_images = renderer
        .render_with_glyphs(&terminal, theme(), &mut fallback)
        .expect("render");
    assert_eq!(
        no_images,
        renderer
            .render_themed(&terminal, theme())
            .expect("render themed")
    );
}

#[test]
fn glyph_source_composites_over_images() {
    let mut terminal = hidden_terminal(1, 1);
    terminal.feed(b"A");
    let red = [255, 0, 0, 255];
    let layer = ImageLayer::new(&red, 1, 1, 0, 0, 4, 4);
    let mut source = DotSource {
        metrics: GlyphMetrics::new(4, 4, 2),
    };
    let surface = renderer()
        .render_with_glyphs_and_images(&terminal, theme(), &mut source, &[layer])
        .expect("render");
    assert_eq!((surface.width(), surface.height()), (4, 4));
    assert_eq!(surface.pixel(0, 2), Some(foreground()));
    assert_eq!(surface.pixel(1, 2), Some(Rgb8::new(255, 0, 0)));
    assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(255, 0, 0)));
}
