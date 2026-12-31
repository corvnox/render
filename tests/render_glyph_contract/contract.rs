// SPDX-License-Identifier: GPL-3.0-or-later

//! Default rendering invariance tests.

use corvnox_render::{CellMetrics, GlyphMetrics, Rgb8, SoftwareRenderer, Theme};

use super::fixtures::{EmptySource, hidden_terminal};

#[test]
fn default_render_and_themed_render_remain_unchanged() {
    let mut terminal = hidden_terminal(6, 2);
    terminal.feed_str("\x1b[1;31mHi\x1b[0m");
    terminal.feed_str("中");
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let default_surface = renderer.render(&terminal).expect("render");
    let themed_surface = renderer
        .render_themed(&terminal, Theme::default())
        .expect("render themed");
    assert_eq!(default_surface, themed_surface);

    let mut source = EmptySource {
        metrics: GlyphMetrics::new(8, 16, 12),
        seen: Vec::new(),
    };
    let custom = renderer
        .render_with_glyphs(
            &terminal,
            Theme {
                background: Some(Rgb8::new(9, 9, 9)),
                foreground: None,
                cursor: None,
            },
            &mut source,
        )
        .expect("render with glyphs");
    assert_ne!(default_surface, custom);
    assert!(!source.seen.is_empty());
    assert!(source.seen.iter().any(|cluster| cluster == "中"));

    let after = renderer.render(&terminal).expect("render again");
    assert_eq!(
        default_surface, after,
        "glyph rendering leaves defaults untouched"
    );
}
