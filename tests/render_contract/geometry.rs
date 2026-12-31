// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface geometry and resize tests.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, Rgb8, SoftwareRenderer};

use super::fixtures::hidden_terminal;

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
