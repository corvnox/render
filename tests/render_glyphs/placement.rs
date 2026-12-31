// SPDX-License-Identifier: GPL-3.0-or-later

//! Glyph baseline placement and coverage tests.

use corvnox_render::{CellMetrics, GlyphMetrics, Rgb8, SoftwareRenderer};

use super::fixtures::{MockSource, OwnedGlyph, alpha_at, contrast_theme, hidden_terminal};

#[test]
fn glyph_placement_and_coverage_follow_baseline_offsets() {
    let metrics = GlyphMetrics::new(4, 4, 3).with_baseline(3);
    let mut source = MockSource::new(metrics);
    source.insert(
        "A",
        OwnedGlyph {
            width: 2,
            height: 2,
            left: 1,
            top: -2,
            advance: 4.0,
            coverage: vec![255, 128, 0, 255],
        },
    );
    let mut terminal = hidden_terminal(2, 1);
    terminal.feed(b"A");
    let renderer = SoftwareRenderer::new(CellMetrics::new(8, 16, 1).expect("metrics"));
    let surface = renderer
        .render_with_glyphs(&terminal, contrast_theme(), &mut source)
        .expect("render");
    assert_eq!((surface.width(), surface.height()), (10, 6));
    let background = Rgb8::new(0, 0, 0);
    let foreground = Rgb8::new(255, 255, 255);
    assert_eq!(surface.pixel(2, 2), Some(foreground), "full coverage pixel");
    assert_eq!(alpha_at(&surface, 2, 2), 255);
    assert_eq!(surface.pixel(3, 2), Some(foreground));
    assert_eq!(alpha_at(&surface, 3, 2), 128);
    assert_eq!(surface.pixel(2, 3), Some(background), "zero coverage pixel");
    assert_eq!(alpha_at(&surface, 2, 3), 0);
    assert_eq!(surface.pixel(3, 3), Some(foreground));
    assert_eq!(alpha_at(&surface, 3, 3), 255);
    assert_eq!(surface.pixel(2, 1), Some(background));
    assert_eq!(surface.pixel(5, 2), Some(background), "next cell untouched");
}
