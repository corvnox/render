// SPDX-License-Identifier: GPL-3.0-or-later

//! Synthetic bold double-strike tests.

use corvnox_render::{CellMetrics, GlyphMetrics, Rgb8, SoftwareRenderer};

use super::fixtures::{MockSource, OwnedGlyph, alpha_at, contrast_theme, hidden_terminal};

#[test]
fn bold_applies_a_single_max_coverage_double_strike() {
    let metrics = GlyphMetrics::new(4, 2, 2);
    let mut source = MockSource::new(metrics);
    source.insert(
        "X",
        OwnedGlyph {
            width: 2,
            height: 1,
            left: 0,
            top: -1,
            advance: 4.0,
            coverage: vec![100, 200],
        },
    );
    let mut normal = hidden_terminal(1, 1);
    normal.feed(b"X");
    let mut bold = hidden_terminal(1, 1);
    bold.feed(b"\x1b[1mX");
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let normal_surface = renderer
        .render_with_glyphs(&normal, contrast_theme(), &mut source)
        .expect("render");
    let foreground = Rgb8::new(255, 255, 255);
    assert_eq!(normal_surface.pixel(0, 1), Some(foreground));
    assert_eq!(alpha_at(&normal_surface, 0, 1), 100);
    assert_eq!(normal_surface.pixel(1, 1), Some(foreground));
    assert_eq!(alpha_at(&normal_surface, 1, 1), 200);
    assert_eq!(normal_surface.pixel(2, 1), Some(Rgb8::new(0, 0, 0)));
    assert_eq!(alpha_at(&normal_surface, 2, 1), 0);

    let bold_surface = renderer
        .render_with_glyphs(&bold, contrast_theme(), &mut source)
        .expect("render");
    assert_eq!(bold_surface.pixel(0, 1), Some(foreground));
    assert_eq!(alpha_at(&bold_surface, 0, 1), 100);
    assert_eq!(bold_surface.pixel(1, 1), Some(foreground));
    assert_eq!(alpha_at(&bold_surface, 1, 1), 200);
    assert_eq!(
        bold_surface.pixel(2, 1),
        Some(foreground),
        "shifted strike uses the left neighbour's coverage once"
    );
    assert_eq!(alpha_at(&bold_surface, 2, 1), 200);
    assert_eq!(bold_surface.pixel(3, 1), Some(Rgb8::new(0, 0, 0)));
    assert_eq!(alpha_at(&bold_surface, 3, 1), 0);
}
