// SPDX-License-Identifier: GPL-3.0-or-later

//! Basic compositing order and straight-alpha behavior.

use corvnox_render::{ImageLayer, Rgb8};

use super::fixtures::{background, hidden_terminal, renderer, theme};

#[test]
fn opaque_image_replaces_cell_background() {
    let terminal = hidden_terminal(2, 1);
    let pixels = [
        10, 20, 30, 255, // (0, 0)
        40, 50, 60, 255, // (1, 0)
        70, 80, 90, 255, // (0, 1)
        1, 2, 3, 255, // (1, 1)
    ];
    let layer = ImageLayer::from_rgba(&pixels, 2, 2, 3, 4);
    let surface = renderer()
        .render_themed_with_images(&terminal, theme(), &[layer])
        .expect("render");
    assert_eq!((surface.width(), surface.height()), (16, 16));
    assert_eq!(surface.pixel(3, 4), Some(Rgb8::new(10, 20, 30)));
    assert_eq!(surface.pixel(4, 4), Some(Rgb8::new(40, 50, 60)));
    assert_eq!(surface.pixel(3, 5), Some(Rgb8::new(70, 80, 90)));
    assert_eq!(surface.pixel(4, 5), Some(Rgb8::new(1, 2, 3)));
    assert_eq!(surface.pixel(2, 4), Some(background()));
    assert_eq!(surface.pixel(5, 4), Some(background()));
    assert_eq!(surface.pixel(3, 3), Some(background()));
    assert_eq!(surface.pixel(3, 6), Some(background()));
}

#[test]
fn alpha_blends_use_straight_alpha_rounding() {
    let terminal = hidden_terminal(1, 1);
    let pixels = [
        200, 100, 50, 128, // 50% over background
        255, 255, 255, 0, // transparent no-op
        1, 2, 3, 255, // opaque replace
    ];
    let layer = ImageLayer::new(&pixels, 3, 1, 0, 0, 3, 1);
    let surface = renderer()
        .render_themed_with_images(&terminal, theme(), &[layer])
        .expect("render");
    // Straight alpha over a transparent default background keeps the source
    // colour and stores 50% coverage; the compositor blends it over the scene.
    assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(200, 100, 50)));
    assert_eq!(surface.rgba()[3], 128);
    assert_eq!(surface.pixel(1, 0), Some(background()));
    assert_eq!(surface.pixel(2, 0), Some(Rgb8::new(1, 2, 3)));
    assert_eq!(surface.pixel(3, 0), Some(background()));
}

#[test]
fn multiple_layers_composite_in_slice_order() {
    let terminal = hidden_terminal(1, 1);
    let red = [255, 0, 0, 255];
    let blue_half = [0, 0, 255, 128];
    let green = [0, 255, 0, 255];
    let layers = [
        ImageLayer::new(&red, 1, 1, 0, 0, 8, 16),
        ImageLayer::new(&blue_half, 1, 1, 2, 2, 4, 4),
        ImageLayer::new(&green, 1, 1, 3, 3, 2, 2),
    ];
    let surface = renderer()
        .render_themed_with_images(&terminal, theme(), &layers)
        .expect("render");
    let blended = Rgb8::new(127, 0, 128);
    assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(255, 0, 0)));
    assert_eq!(surface.pixel(2, 2), Some(blended));
    assert_eq!(surface.pixel(5, 4), Some(blended));
    assert_eq!(surface.pixel(2, 3), Some(blended));
    assert_eq!(surface.pixel(3, 3), Some(Rgb8::new(0, 255, 0)));
    assert_eq!(surface.pixel(4, 4), Some(Rgb8::new(0, 255, 0)));
    assert_eq!(surface.pixel(6, 3), Some(Rgb8::new(255, 0, 0)));
}
