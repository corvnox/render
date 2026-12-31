// SPDX-License-Identifier: GPL-3.0-or-later

//! Glyph clipping tests.

use corvnox_render::{CellMetrics, GlyphMetrics, Rgb8, SoftwareRenderer};

use super::fixtures::{MockSource, OwnedGlyph, contrast_theme, hidden_terminal};

#[test]
fn glyph_is_clipped_to_its_cell_and_negative_offsets() {
    let metrics = GlyphMetrics::new(4, 4, 2).with_baseline(2);
    let mut source = MockSource::new(metrics);
    source.insert(
        "N",
        OwnedGlyph {
            width: 3,
            height: 3,
            left: -2,
            top: -3,
            advance: 4.0,
            coverage: vec![255; 9],
        },
    );
    let mut terminal = hidden_terminal(1, 1);
    terminal.feed(b"N");
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_with_glyphs(&terminal, contrast_theme(), &mut source)
        .expect("render");
    assert_eq!((surface.width(), surface.height()), (4, 4));
    let foreground = Rgb8::new(255, 255, 255);
    let background = Rgb8::new(0, 0, 0);
    // Bitmap origin is (-2, -1) with size 3x3: only column 0, rows 0..2 are visible.
    assert_eq!(surface.pixel(0, 0), Some(foreground));
    assert_eq!(surface.pixel(0, 1), Some(foreground));
    assert_eq!(surface.pixel(0, 2), Some(background));
    assert_eq!(surface.pixel(1, 0), Some(background));
    assert_eq!(surface.pixel(3, 1), Some(background));
}
