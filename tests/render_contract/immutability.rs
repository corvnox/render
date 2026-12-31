// SPDX-License-Identifier: GPL-3.0-or-later

//! Render immutability test.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, SoftwareRenderer};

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
