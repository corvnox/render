// SPDX-License-Identifier: GPL-3.0-or-later

//! Wide glyph span and overhang tests.

use corvnox_render::{CellMetrics, GlyphMetrics, Rgb8, SoftwareRenderer};

use super::fixtures::{MockSource, OwnedGlyph, contrast_theme, hidden_terminal};

#[test]
fn wide_glyph_spans_two_cells_and_overhangs_horizontally() {
    let metrics = GlyphMetrics::new(4, 2, 2);
    let mut source = MockSource::new(metrics);
    source.insert(
        "中",
        OwnedGlyph {
            width: 12,
            height: 2,
            left: 0,
            top: -2,
            advance: 8.0,
            coverage: vec![255; 24],
        },
    );
    let mut terminal = hidden_terminal(4, 1);
    terminal.feed_str("中");
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_with_glyphs(&terminal, contrast_theme(), &mut source)
        .expect("render");
    let foreground = Rgb8::new(255, 255, 255);
    let background = Rgb8::new(0, 0, 0);
    for y in 0..2 {
        for x in 0..8 {
            assert_eq!(surface.pixel(x, y), Some(foreground), "cell pixel {x},{y}");
        }
        for x in 8..12 {
            assert_eq!(surface.pixel(x, y), Some(foreground), "overhang {x},{y}");
        }
        for x in 12..16 {
            assert_eq!(surface.pixel(x, y), Some(background), "outside {x},{y}");
        }
    }
}
