// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel view adapter and renderer trait parity tests.

use corvnox_render::{CellMetrics, KernelView, Renderer, SoftwareRenderer, Theme};

use super::fixtures::hidden_terminal;

#[test]
fn kernel_view_adapter_and_renderer_trait_match_terminal_render() {
    let mut terminal = hidden_terminal(4, 2);
    terminal.feed_str("\x1b[31mA\x1b[0m");
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let expected = renderer.render(&terminal).expect("terminal render");

    let view = KernelView::new(terminal.screen(), terminal.modes());
    let from_view = renderer
        .render_frame(&view, Theme::default(), &[])
        .expect("view render");
    assert_eq!(from_view, expected);

    let through_trait: &dyn Renderer = &renderer;
    let from_trait = through_trait
        .render_frame(&terminal, Theme::default(), &[])
        .expect("trait render");
    assert_eq!(from_trait, expected);
}
