// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(feature = "kernel")]

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{
    CellMetrics, GlyphBitmap, GlyphMetrics, GlyphSource, RenderError, Rgb8, SoftwareRenderer, Theme,
};

struct EmptySource {
    metrics: GlyphMetrics,
    seen: Vec<String>,
}

impl GlyphSource for EmptySource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        self.seen.push(cluster.to_string());
        None
    }
}

fn hidden_terminal(cols: usize, rows: usize) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(b"\x1b[?25l");
    terminal
}

fn count_non_background(
    surface: &corvnox_render::Surface,
    x0: u32,
    x1: u32,
    background: Rgb8,
) -> usize {
    let mut count = 0_usize;
    for y in 0..surface.height() {
        for x in x0..x1 {
            if surface.pixel(x, y).is_some_and(|pixel| pixel != background) {
                count += 1;
            }
        }
    }
    count
}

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

#[test]
fn source_metrics_override_cell_size_and_keep_renderer_padding() {
    let terminal = hidden_terminal(3, 2);
    let renderer = SoftwareRenderer::new(CellMetrics::new(8, 16, 2).expect("metrics"));
    let default_surface = renderer.render(&terminal).expect("render");
    assert_eq!(
        (default_surface.width(), default_surface.height()),
        (28, 36)
    );

    let mut source = EmptySource {
        metrics: GlyphMetrics::new(5, 7, 5),
        seen: Vec::new(),
    };
    let surface = renderer
        .render_with_glyphs(&terminal, Theme::default(), &mut source)
        .expect("render with glyphs");
    assert_eq!((surface.width(), surface.height()), (19, 18));
}

#[test]
fn zero_source_cell_dimensions_return_invalid_metrics() {
    let terminal = hidden_terminal(1, 1);
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    for metrics in [GlyphMetrics::new(0, 16, 12), GlyphMetrics::new(8, 0, 12)] {
        let mut source = EmptySource {
            metrics,
            seen: Vec::new(),
        };
        assert_eq!(
            renderer
                .render_with_glyphs(&terminal, Theme::default(), &mut source)
                .map(|surface| (surface.width(), surface.height())),
            Err(RenderError::InvalidMetrics)
        );
    }
}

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
