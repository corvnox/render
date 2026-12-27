// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(feature = "kernel")]

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, Rgb8, SoftwareRenderer, Surface};

fn hidden_terminal(cols: usize, rows: usize) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(b"\x1b[?25l");
    terminal
}

fn render(terminal: &Terminal) -> Surface {
    SoftwareRenderer::new(CellMetrics::default())
        .render(terminal)
        .expect("render")
}

fn count_color(surface: &Surface, color: Rgb8) -> usize {
    surface
        .pixels()
        .iter()
        .filter(|pixel| **pixel == color)
        .count()
}

fn fnv1a(surface: &Surface) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for pixel in surface.pixels() {
        for byte in [pixel.r, pixel.g, pixel.b] {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

const SNAPSHOT_HASH: u64 = 7349113920667472293;

#[test]
fn ascii_text_differs_from_background_and_has_snapshot_hash() {
    let mut terminal = hidden_terminal(4, 2);
    terminal.feed_str("Hi");
    let surface = render(&terminal);
    let background = terminal.screen().default_bg();
    let foreground = terminal.screen().default_fg();
    assert_eq!((surface.width(), surface.height()), (32, 32));

    let mut changed = 0_usize;
    for pixel in surface.pixels() {
        if *pixel != background {
            assert_eq!(*pixel, foreground);
            changed += 1;
        }
    }
    assert!(changed > 0);
    assert_eq!(fnv1a(&surface), SNAPSHOT_HASH);

    let second = render(&terminal);
    assert_eq!(surface, second);
    assert_eq!(fnv1a(&second), SNAPSHOT_HASH);
}

#[test]
fn reverse_hidden_and_dim_attributes() {
    let mut terminal = hidden_terminal(1, 1);
    terminal.feed(b"\x1b[7mA");
    let reversed = render(&terminal);
    assert_eq!(reversed.pixel(0, 0), Some(terminal.screen().default_fg()));
    assert!(count_color(&reversed, terminal.screen().default_bg()) > 0);

    let mut hidden = hidden_terminal(1, 1);
    hidden.feed(b"\x1b[8mA");
    let hidden_surface = render(&hidden);
    let background = hidden.screen().default_bg();
    assert!(hidden_surface.pixels().iter().all(|p| *p == background));

    let mut dim = hidden_terminal(1, 1);
    dim.feed(b"\x1b[2mA");
    let dim_surface = render(&dim);
    let dimmed = Rgb8::new(0x68, 0x68, 0x68);
    assert!(count_color(&dim_surface, dimmed) > 0);
}

#[test]
fn bold_and_underline_decorations() {
    let mut normal = hidden_terminal(1, 1);
    normal.feed(b"A");
    let normal_surface = render(&normal);

    let mut bold = hidden_terminal(1, 1);
    bold.feed(b"\x1b[1mA");
    let bold_surface = render(&bold);
    let fg = bold.screen().default_fg();
    assert!(count_color(&bold_surface, fg) >= count_color(&normal_surface, fg));
    assert_ne!(normal_surface, bold_surface);

    let mut underline = hidden_terminal(1, 1);
    underline.feed(b"\x1b[4mA");
    let underlined = render(&underline);
    assert_eq!(underlined.pixel(0, 14), Some(fg));
    assert_eq!(underlined.pixel(7, 14), Some(fg));
    assert_eq!(
        underlined.pixel(0, 15),
        Some(underline.screen().default_bg())
    );

    let mut strike = hidden_terminal(1, 1);
    strike.feed(b"\x1b[9mA");
    let struck = render(&strike);
    assert_eq!(struck.pixel(0, 8), Some(fg));
    assert_eq!(struck.pixel(7, 8), Some(fg));
}

#[test]
fn colors_resolve_from_sgr_and_osc_palette() {
    let mut terminal = hidden_terminal(2, 1);
    terminal.feed(b"\x1b[38;2;10;20;30;48;5;4mA");
    terminal.feed(b"\x1b[0;38;5;2;48;2;7;8;9mB");
    let surface = render(&terminal);
    let palette4 = terminal.screen().palette_color(4);
    let palette2 = terminal.screen().palette_color(2);
    assert_eq!(surface.pixel(0, 0), Some(palette4));
    assert!(count_color(&surface, Rgb8::new(10, 20, 30)) > 0);
    assert_eq!(surface.pixel(8, 0), Some(Rgb8::new(7, 8, 9)));
    assert!(count_color(&surface, palette2) > 0);

    let mut osc = hidden_terminal(1, 1);
    osc.feed(b"\x1b]4;1;#112233\x07\x1b[31mA");
    let osc_surface = render(&osc);
    assert!(count_color(&osc_surface, Rgb8::new(0x11, 0x22, 0x33)) > 0);
    assert_eq!(osc_surface.pixel(0, 0), Some(osc.screen().default_bg()));

    let mut defaults = hidden_terminal(1, 1);
    defaults.feed_str("\x1b]10;#aabbcc\x07\x1b]11;#010203\x07A");
    let default_surface = render(&defaults);
    assert_eq!(default_surface.pixel(0, 0), Some(Rgb8::new(1, 2, 3)));
    assert!(count_color(&default_surface, Rgb8::new(0xaa, 0xbb, 0xcc)) > 0);
}
