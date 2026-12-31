// SPDX-License-Identifier: GPL-3.0-or-later

//! SGR and OSC color resolution tests.

use corvnox_render::Rgb8;

use super::fixtures::{count_color, hidden_terminal, render};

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
