// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrolled cursor hiding tests.

use corvnox_render::Rgb8;

use super::fixtures::{new_terminal, render_scrolled, renderer, trimmed_row};

#[test]
fn scrolled_terminal_hides_cursor_until_offset_zero() {
    let mut terminal = new_terminal(4, 2);
    terminal.feed_str("a\r\nb\r\nc");
    assert_eq!(trimmed_row(&terminal, 0), "b");
    assert_eq!(trimmed_row(&terminal, 1), "c");
    assert_eq!(terminal.screen().cursor().row, 1);
    assert_eq!(terminal.screen().cursor().col, 1);

    let background = terminal.screen().default_bg();
    let inverted = Rgb8::new(
        u8::MAX - background.r,
        u8::MAX - background.g,
        u8::MAX - background.b,
    );
    let at_offset_zero = renderer().render(&terminal).expect("render active");
    assert_eq!(at_offset_zero.pixel(8, 16), Some(inverted));

    let visible_scrolled = render_scrolled(&terminal, 1);
    assert_eq!(visible_scrolled.pixel(8, 16), Some(background));
    assert!(
        visible_scrolled
            .pixels()
            .iter()
            .all(|pixel| *pixel != inverted)
    );

    terminal.feed_str("\x1b[?25l");
    let hidden_scrolled = render_scrolled(&terminal, 1);
    assert_eq!(visible_scrolled, hidden_scrolled);
}
