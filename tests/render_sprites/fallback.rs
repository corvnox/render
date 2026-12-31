// SPDX-License-Identifier: GPL-3.0-or-later

//! Disabled sprite option fallback tests.

use corvnox_render::{CellMetrics, GlyphMetrics, RenderOptions, SoftwareRenderer, Theme};

use super::pixel_source::PixelSource;
use super::probe::{lit_count, render_text};
use super::view::{BACKGROUND, FOREGROUND, FakeView};

#[test]
fn disabled_options_use_glyph_source_or_fallback() {
    let mut view = FakeView::new(1, 1);
    view.set(0, 0, "\u{2588}");
    let metrics = CellMetrics::default();
    let off = RenderOptions {
        prefer_font: true,
        box_drawing: false,
        block_elements: false,
        braille: false,
        cursor_blink: corvnox_render::CursorBlink::Steady,
    };

    let enabled = SoftwareRenderer::new(metrics)
        .render_view(&view)
        .expect("enabled");
    assert_eq!(lit_count(&enabled, 0, 8, 0, 16), 128);

    let denied_metrics = GlyphMetrics::new(8, 16, 0);
    let mut font_first_source = PixelSource {
        metrics: denied_metrics,
        seen: 0,
    };
    let font_first = RenderOptions {
        prefer_font: true,
        ..RenderOptions::default()
    };
    let from_font = SoftwareRenderer::with_options(metrics, font_first)
        .render_frame_with_glyphs(&view, Theme::default(), &mut font_first_source, &[])
        .expect("font render");
    assert_eq!(font_first_source.seen, 1);
    assert_eq!(from_font.pixel(0, 0), Some(FOREGROUND));
    assert_eq!(from_font.pixel(1, 0), Some(BACKGROUND));

    let forced = RenderOptions {
        prefer_font: false,
        ..RenderOptions::default()
    };
    let mut enabled_source = PixelSource {
        metrics: denied_metrics,
        seen: 0,
    };
    let sprited = SoftwareRenderer::with_options(metrics, forced)
        .render_frame_with_glyphs(&view, Theme::default(), &mut enabled_source, &[])
        .expect("sprite render");
    assert_eq!(enabled_source.seen, 0);
    assert_eq!(sprited.pixel(1, 0), Some(FOREGROUND));

    let mut source = PixelSource {
        metrics: denied_metrics,
        seen: 0,
    };
    let from_source = SoftwareRenderer::with_options(metrics, off)
        .render_frame_with_glyphs(&view, Theme::default(), &mut source, &[])
        .expect("source render");
    assert_eq!(source.seen, 1);
    assert_eq!(from_source.pixel(0, 0), Some(FOREGROUND));
    assert_eq!(from_source.pixel(1, 0), Some(BACKGROUND));

    let fallback = render_text("\u{2588}", metrics, off);
    let lit = lit_count(&fallback, 0, 8, 0, 16);
    assert!(
        lit > 0 && lit < 128,
        "fallback replacement is not full block"
    );

    let braille_off = render_text("\u{2800}", metrics, off);
    assert!(lit_count(&braille_off, 0, 8, 0, 16) > 0);
}
