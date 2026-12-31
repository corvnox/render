// SPDX-License-Identifier: GPL-3.0-or-later

//! Nearest-neighbor image scaling tests.

use corvnox_render::{ImageLayer, Rgb8};

use super::fixtures::{background, hidden_terminal, renderer, theme};

#[test]
fn nearest_neighbor_scaling_doubles_pixels() {
    let terminal = hidden_terminal(1, 1);
    let pixels = [
        255, 0, 0, 255, // red
        0, 255, 0, 255, // green
        0, 0, 255, 255, // blue
        255, 255, 0, 255, // yellow
    ];
    let colors = [
        Rgb8::new(255, 0, 0),
        Rgb8::new(0, 255, 0),
        Rgb8::new(0, 0, 255),
        Rgb8::new(255, 255, 0),
    ];
    let layer = ImageLayer::new(&pixels, 2, 2, 0, 0, 4, 4);
    let surface = renderer()
        .render_themed_with_images(&terminal, theme(), &[layer])
        .expect("render");
    for y in 0..4 {
        for x in 0..4 {
            let source = (y / 2) * 2 + (x / 2);
            assert_eq!(
                surface.pixel(x, y),
                Some(colors[usize::try_from(source).expect("index")]),
                "pixel {x},{y}"
            );
        }
    }
    assert_eq!(surface.pixel(4, 0), Some(background()));
    assert_eq!(surface.pixel(0, 4), Some(background()));
}
