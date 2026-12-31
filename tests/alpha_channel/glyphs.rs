// SPDX-License-Identifier: GPL-3.0-or-later

//! Glyph alpha compositing tests.

use corvnox_render::{Attrs, CellMetrics, ColorSpec, GlyphMetrics, Rgb8, SoftwareRenderer, Theme};

use super::probe::alpha_at;
use super::source::CoverageSource;
use super::view::{BACKGROUND, FOREGROUND, FakeView};

#[test]
fn glyph_over_transparent_background_sets_alpha_to_coverage() {
    let mut view = FakeView::new(1, 1);
    view.set(0, 0, Attrs::default(), Some("A"));
    for (coverage, expected) in [(0_u8, 0_u8), (128, 128), (255, 255)] {
        let mut source = CoverageSource {
            metrics: GlyphMetrics::new(4, 4, 0),
            coverage: [coverage],
        };
        let surface = SoftwareRenderer::new(CellMetrics::default())
            .render_frame_with_glyphs(&view, Theme::default(), &mut source, &[])
            .expect("render");
        assert_eq!(alpha_at(&surface, 0, 0), expected, "coverage {coverage}");
        if coverage == 0 {
            assert_eq!(surface.pixel(0, 0), Some(BACKGROUND));
        } else {
            assert_eq!(surface.pixel(0, 0), Some(FOREGROUND));
        }
        assert_eq!(alpha_at(&surface, 1, 0), 0);
    }
}

#[test]
fn glyph_over_explicit_background_blends_toward_foreground() {
    let mut view = FakeView::new(1, 1);
    let bg = Rgb8::new(10, 20, 30);
    let attrs = Attrs {
        bg: ColorSpec::Rgb(bg),
        ..Attrs::default()
    };
    view.set(0, 0, attrs, Some("A"));
    let mut source = CoverageSource {
        metrics: GlyphMetrics::new(4, 4, 0),
        coverage: [128],
    };
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_frame_with_glyphs(&view, Theme::default(), &mut source, &[])
        .expect("render");
    let blend =
        |fg: u8, bg: u8| -> u8 { ((u32::from(fg) * 128 + u32::from(bg) * 127 + 127) / 255) as u8 };
    let expected = Rgb8::new(
        blend(FOREGROUND.r, bg.r),
        blend(FOREGROUND.g, bg.g),
        blend(FOREGROUND.b, bg.b),
    );
    assert_eq!(surface.pixel(0, 0), Some(expected));
    assert_eq!(alpha_at(&surface, 0, 0), 255);
}
