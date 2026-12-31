// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in fallback and cluster text tests.

use corvnox_render::{CellMetrics, GlyphMetrics, SoftwareRenderer, Theme};

use super::fixtures::{EmptySource, count_non_background, hidden_terminal};

#[test]
fn missing_glyphs_fall_back_to_builtin_ascii_and_wide_replacement() {
    let mut terminal = hidden_terminal(4, 1);
    terminal.feed_str("中");
    let background = terminal.screen().default_bg();
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let default_surface = renderer.render(&terminal).expect("render");
    let mut source = EmptySource {
        metrics: GlyphMetrics::new(8, 16, 12).with_baseline(12),
        seen: Vec::new(),
    };
    let surface = renderer
        .render_with_glyphs(&terminal, Theme::default(), &mut source)
        .expect("render with glyphs");
    assert_eq!(surface, default_surface);
    assert_eq!(source.seen, vec!["中".to_string()]);
    assert!(count_non_background(&surface, 0, 8, background) > 0);
    assert!(count_non_background(&surface, 8, 16, background) > 0);
    assert_eq!(count_non_background(&surface, 16, 32, background), 0);
}

#[test]
fn cluster_text_is_passed_to_the_source_verbatim() {
    let mut terminal = hidden_terminal(2, 1);
    terminal.feed_str("e\u{0301}");
    let background = terminal.screen().default_bg();
    let mut source = EmptySource {
        metrics: GlyphMetrics::new(8, 16, 12),
        seen: Vec::new(),
    };
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_with_glyphs(&terminal, Theme::default(), &mut source)
        .expect("render");
    assert_eq!(source.seen, vec!["e\u{0301}".to_string()]);
    assert!(surface.pixels().iter().any(|pixel| *pixel != background));
}
