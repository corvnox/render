// SPDX-License-Identifier: GPL-3.0-or-later

//! Source metric override and validation tests.

use corvnox_render::{CellMetrics, GlyphMetrics, RenderError, SoftwareRenderer, Theme};

use super::fixtures::{EmptySource, hidden_terminal};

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
