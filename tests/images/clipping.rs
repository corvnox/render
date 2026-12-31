// SPDX-License-Identifier: GPL-3.0-or-later

//! Clipping and hostile geometry tests.

use corvnox_render::{ImageLayer, Rgb8};

use super::fixtures::{background, hidden_terminal, renderer, theme};

#[test]
fn clips_negative_and_overflowing_destination_rectangles() {
    let terminal = hidden_terminal(2, 1);
    let mut pixels = Vec::new();
    for y in 0..4_u8 {
        for x in 0..4_u8 {
            pixels.extend_from_slice(&[x * 10, y * 10, 0, 255]);
        }
    }

    let left = ImageLayer::from_rgba(&pixels, 4, 4, -2, -3);
    let surface = renderer()
        .render_themed_with_images(&terminal, theme(), &[left])
        .expect("render");
    assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(20, 30, 0)));
    assert_eq!(surface.pixel(1, 0), Some(Rgb8::new(30, 30, 0)));
    assert_eq!(surface.pixel(2, 0), Some(background()));
    assert_eq!(surface.pixel(0, 1), Some(background()));

    let right = ImageLayer::from_rgba(&pixels, 4, 4, 14, 14);
    let surface = renderer()
        .render_themed_with_images(&terminal, theme(), &[right])
        .expect("render");
    assert_eq!(surface.pixel(14, 14), Some(Rgb8::new(0, 0, 0)));
    assert_eq!(surface.pixel(15, 14), Some(Rgb8::new(10, 0, 0)));
    assert_eq!(surface.pixel(14, 15), Some(Rgb8::new(0, 10, 0)));
    assert_eq!(surface.pixel(15, 15), Some(Rgb8::new(10, 10, 0)));
    assert_eq!(surface.pixel(13, 14), Some(background()));
    assert_eq!(surface.pixel(14, 13), Some(background()));
}

#[test]
fn zero_sized_and_short_pixel_layers_are_ignored() {
    let terminal = hidden_terminal(2, 1);
    let renderer = renderer();
    let baseline = renderer
        .render_themed(&terminal, theme())
        .expect("baseline");
    let rgba = [255, 0, 255, 255];
    let layers = [
        ImageLayer::new(&rgba, 0, 1, 0, 0, 8, 8),
        ImageLayer::new(&rgba, 1, 0, 0, 0, 8, 8),
        ImageLayer::new(&rgba, 1, 1, 0, 0, 0, 8),
        ImageLayer::new(&rgba, 1, 1, 0, 0, 8, 0),
        ImageLayer::new(&[], 1, 1, 0, 0, 8, 8),
        ImageLayer::new(&rgba[..3], 1, 1, 0, 0, 8, 8),
        ImageLayer::new(&rgba, 2, 1, 0, 0, 8, 8),
        ImageLayer::new(&rgba, u32::MAX, u32::MAX, 0, 0, 8, 8),
    ];
    let surface = renderer
        .render_themed_with_images(&terminal, theme(), &layers)
        .expect("render");
    assert_eq!(surface, baseline);
}

#[test]
fn extreme_geometry_is_clipped_without_panicking() {
    let terminal = hidden_terminal(1, 1);
    let renderer = renderer();
    let pixel = [1, 2, 3, 255];
    let layers = [
        ImageLayer::new(&pixel, 1, 1, i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        ImageLayer::new(&pixel, 1, 1, i32::MAX, i32::MAX, u32::MAX, u32::MAX),
        ImageLayer::new(&pixel, 1, 1, i32::MIN, i32::MAX, u32::MAX, u32::MAX),
        ImageLayer::new(&pixel, 1, 1, i32::MAX, i32::MIN, u32::MAX, u32::MAX),
        ImageLayer::new(&pixel, 1, 1, -1, -1, 1, 1),
        ImageLayer::new(&pixel, 1, 1, 8, 16, 4, 4),
        ImageLayer::new(&pixel, u32::MAX, u32::MAX, 0, 0, 8, 16),
    ];
    let surface = renderer
        .render_themed_with_images(&terminal, theme(), &layers)
        .expect("render");
    assert_eq!((surface.width(), surface.height()), (8, 16));
    assert!(surface.pixels().iter().all(|p| *p == Rgb8::new(1, 2, 3)));

    let mut source = super::fixtures::FallbackSource {
        metrics: corvnox_render::GlyphMetrics::new(8, 16, 12),
    };
    let glyph_surface = renderer
        .render_with_glyphs_and_images(&terminal, theme(), &mut source, &layers)
        .expect("render");
    assert_eq!((glyph_surface.width(), glyph_surface.height()), (8, 16));
}
