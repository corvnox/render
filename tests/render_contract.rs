// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(feature = "kernel")]

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{
    CellMetrics, KernelView, RenderError, Renderer, Rgb8, SoftwareRenderer, Theme,
};

fn hidden_terminal(cols: usize, rows: usize) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(b"\x1b[?25l");
    terminal
}

#[test]
fn blank_terminal_matches_default_background() {
    let mut terminal = Terminal::new(TerminalConfig::new(4, 2));
    terminal.feed(b"\x1b[?25l");
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let surface = renderer.render(&terminal).expect("render");
    let background = terminal.screen().default_bg();
    assert_eq!((surface.width(), surface.height()), (32, 32));
    assert!(surface.pixels().iter().all(|pixel| *pixel == background));

    terminal.feed(b"\x1b]11;#123456\x07");
    let surface = renderer.render(&terminal).expect("render");
    let custom = Rgb8::new(0x12, 0x34, 0x56);
    assert_eq!(terminal.screen().default_bg(), custom);
    assert!(surface.pixels().iter().all(|pixel| *pixel == custom));
}

#[test]
fn width_height_follow_cells_and_padding() {
    let terminal = hidden_terminal(5, 3);
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let surface = renderer.render(&terminal).expect("render");
    assert_eq!((surface.width(), surface.height()), (40, 48));

    let metrics = CellMetrics::new(6, 10, 2).expect("metrics");
    let surface = SoftwareRenderer::new(metrics)
        .render(&terminal)
        .expect("render");
    assert_eq!((surface.width(), surface.height()), (34, 34));
    let background = terminal.screen().default_bg();
    assert_eq!(surface.pixel(0, 0), Some(background));
    assert_eq!(surface.pixel(1, 1), Some(background));
    assert_eq!(surface.pixel(33, 33), Some(background));
    assert_eq!(surface.pixel(34, 0), None);
}

#[test]
fn resize_changes_rendered_dimensions() {
    let mut terminal = hidden_terminal(4, 2);
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    assert_eq!(
        renderer
            .render(&terminal)
            .map(|surface| (surface.width(), surface.height())),
        Ok((32, 32))
    );
    terminal.resize(10, 3);
    assert_eq!(
        renderer
            .render(&terminal)
            .map(|surface| (surface.width(), surface.height())),
        Ok((80, 48))
    );
}

#[test]
fn too_large_terminal_returns_error() {
    let terminal = Terminal::new(TerminalConfig::new(4096, 2048));
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    assert_eq!(renderer.render(&terminal), Err(RenderError::TooLarge));

    let tiny = Terminal::new(TerminalConfig::new(1, 1));
    let padding = CellMetrics::new(8, 16, u32::MAX).expect("metrics");
    assert_eq!(
        SoftwareRenderer::new(padding).render(&tiny),
        Err(RenderError::TooLarge)
    );
}

#[test]
fn render_does_not_mutate_terminal() {
    let mut terminal = Terminal::new(TerminalConfig::new(12, 3));
    terminal.feed_str("\x1b[1;31mhi\x1b[0m\r\n");
    terminal.feed_str("中");
    terminal.feed(b"\x1b[44;4mX\x1b[0m\x1b[38;2;9;8;7mY");
    let size = terminal.screen().size();
    let rows_before: Vec<String> = (0..size.rows)
        .map(|row| terminal.screen().row_text(row))
        .collect();
    let cursor_before = terminal.screen().cursor();
    let modes_before = terminal.modes().clone();
    let damage_before = terminal.screen().damage().clone();
    let fg_before = terminal.screen().default_fg();
    let bg_before = terminal.screen().default_bg();
    let palette_before = terminal.screen().palette_color(1);

    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render(&terminal)
        .expect("render");
    assert_eq!(surface.width(), 96);

    let rows_after: Vec<String> = (0..size.rows)
        .map(|row| terminal.screen().row_text(row))
        .collect();
    assert_eq!(rows_before, rows_after);
    assert_eq!(cursor_before, terminal.screen().cursor());
    assert_eq!(modes_before, *terminal.modes());
    assert_eq!(damage_before, *terminal.screen().damage());
    assert_eq!(fg_before, terminal.screen().default_fg());
    assert_eq!(bg_before, terminal.screen().default_bg());
    assert_eq!(palette_before, terminal.screen().palette_color(1));
}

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
