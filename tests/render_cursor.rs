// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(feature = "kernel")]

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, Rgb8, SoftwareRenderer, Surface};
use corvnox_types::CellPos;

fn terminal(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

fn render(terminal: &Terminal) -> Surface {
    SoftwareRenderer::new(CellMetrics::default())
        .render(terminal)
        .expect("render")
}

fn is_inverted(pixel: Option<Rgb8>, original: Rgb8) -> bool {
    pixel
        == Some(Rgb8::new(
            u8::MAX - original.r,
            u8::MAX - original.g,
            u8::MAX - original.b,
        ))
}

#[test]
fn cursor_visible_and_invisible_states() {
    let mut terminal = terminal(4, 2);
    terminal.feed(b"\x1b[?25l");
    let hidden = render(&terminal);
    let background = terminal.screen().default_bg();
    assert!(hidden.pixels().iter().all(|pixel| *pixel == background));

    terminal.feed(b"\x1b[?25h");
    let visible = render(&terminal);
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 0));
    assert!(is_inverted(visible.pixel(0, 0), background));
    assert!(is_inverted(visible.pixel(7, 15), background));
    assert_eq!(visible.pixel(8, 0), Some(background));
    assert_eq!(visible.pixel(0, 16), Some(background));
}

#[test]
fn cursor_position_moves_the_inverted_cell() {
    let mut terminal = terminal(4, 2);
    terminal.feed(b"\x1b[2;3H");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 2));
    let surface = render(&terminal);
    let background = terminal.screen().default_bg();
    assert_eq!(surface.pixel(0, 0), Some(background));
    assert!(is_inverted(surface.pixel(16, 16), background));
    assert!(is_inverted(surface.pixel(23, 31), background));
    assert_eq!(surface.pixel(24, 16), Some(background));
}

#[test]
fn cursor_underline_and_bar_styles() {
    let mut underline = terminal(1, 1);
    underline.feed(b"\x1b[4 q");
    let surface = render(&underline);
    let cursor = underline.screen().cursor_color();
    assert_eq!(surface.pixel(0, 14), Some(cursor));
    assert_eq!(surface.pixel(7, 15), Some(cursor));
    assert_eq!(surface.pixel(0, 0), Some(underline.screen().default_bg()));

    let mut bar = terminal(1, 1);
    bar.feed(b"\x1b[6 q");
    let surface = render(&bar);
    let cursor = bar.screen().cursor_color();
    assert_eq!(surface.pixel(0, 0), Some(cursor));
    assert_eq!(surface.pixel(1, 15), Some(cursor));
    assert_eq!(surface.pixel(2, 0), Some(bar.screen().default_bg()));

    let mut block = terminal(1, 1);
    block.feed(b"\x1b[2 q");
    let surface = render(&block);
    let background = block.screen().default_bg();
    assert!(is_inverted(surface.pixel(0, 0), background));
    assert!(is_inverted(surface.pixel(7, 15), background));
}

#[test]
fn cursor_inverts_glyph_pixels_too() {
    let mut terminal = terminal(1, 1);
    terminal.feed(b"A");
    let surface = render(&terminal);
    let background = terminal.screen().default_bg();
    let foreground = terminal.screen().default_fg();
    assert!(
        surface
            .pixels()
            .iter()
            .any(|pixel| *pixel != background && *pixel != foreground)
    );
}
