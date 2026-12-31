// SPDX-License-Identifier: GPL-3.0-or-later

//! Attribute and decoration rendering tests.

use corvnox_render::Rgb8;

use super::fixtures::{count_color, hidden_terminal, render};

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
