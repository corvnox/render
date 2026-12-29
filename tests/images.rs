// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(feature = "kernel")]

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{
    CellMetrics, GlyphBitmap, GlyphMetrics, GlyphSource, ImageLayer, Rgb8, SoftwareRenderer, Theme,
};

fn background() -> Rgb8 {
    Rgb8::new(10, 20, 30)
}

fn foreground() -> Rgb8 {
    Rgb8::new(255, 255, 255)
}

fn theme() -> Theme {
    Theme {
        background: Some(background()),
        foreground: Some(foreground()),
        cursor: None,
    }
}

fn hidden_terminal(cols: usize, rows: usize) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(b"\x1b[?25l");
    terminal
}

fn renderer() -> SoftwareRenderer {
    SoftwareRenderer::new(CellMetrics::default())
}

struct FallbackSource {
    metrics: GlyphMetrics,
}

impl GlyphSource for FallbackSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, _cluster: &str) -> Option<GlyphBitmap<'_>> {
        None
    }
}

struct DotSource {
    metrics: GlyphMetrics,
}

const FULL_COVERAGE: [u8; 1] = [255];

impl GlyphSource for DotSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        if cluster == "A" {
            Some(GlyphBitmap::new(1, 1, 0, 0, 4.0, &FULL_COVERAGE))
        } else {
            None
        }
    }
}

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

    let mut source = FallbackSource {
        metrics: GlyphMetrics::new(8, 16, 12),
    };
    let glyph_surface = renderer
        .render_with_glyphs_and_images(&terminal, theme(), &mut source, &layers)
        .expect("render");
    assert_eq!((glyph_surface.width(), glyph_surface.height()), (8, 16));
}
