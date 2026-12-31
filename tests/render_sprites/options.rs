// SPDX-License-Identifier: GPL-3.0-or-later

//! Render option defaults and accessor tests.

use corvnox_render::{CellMetrics, RenderOptions, SoftwareRenderer};

#[test]
fn render_options_defaults_and_renderer_accessors() {
    let defaults = RenderOptions::default();
    assert!(defaults.box_drawing);
    assert!(defaults.block_elements);
    assert!(defaults.braille);
    let metrics = CellMetrics::default();
    let mut renderer = SoftwareRenderer::new(metrics);
    assert_eq!(renderer.options(), defaults);
    assert!(!defaults.prefer_font);
    let custom = RenderOptions {
        box_drawing: false,
        ..RenderOptions::default()
    };
    let configured = SoftwareRenderer::with_options(metrics, custom);
    assert_eq!(configured.options(), custom);
    renderer.set_options(custom);
    assert_eq!(renderer.options(), custom);
}
