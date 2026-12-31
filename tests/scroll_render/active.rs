// SPDX-License-Identifier: GPL-3.0-or-later

//! Active-row reference and clamp tests.

use corvnox_render::{KernelView, Theme};

use super::fixtures::{new_terminal, render_active, render_scrolled, renderer, trimmed_row};

#[test]
fn scrolled_terminal_matches_active_reference_and_clamps() {
    let mut terminal = new_terminal(8, 2);
    terminal.feed_str(
        "\x1b[?25l\x1b[31mone\x1b[0m\r\n\x1b[44mtwo\x1b[0m\r\n\x1b[32mthree\x1b[0m\r\nfour",
    );
    assert_eq!(terminal.screen().scrollback_len(), 2);
    assert_eq!(trimmed_row(&terminal, 0), "three");
    assert_eq!(trimmed_row(&terminal, 1), "four");

    let mut offset_one_ref = new_terminal(8, 2);
    offset_one_ref.feed_str("\x1b[?25l\x1b[44mtwo\x1b[0m\r\n\x1b[32mthree\x1b[0m");
    let mut offset_two_ref = new_terminal(8, 2);
    offset_two_ref.feed_str("\x1b[?25l\x1b[31mone\x1b[0m\r\n\x1b[44mtwo\x1b[0m");

    let scrolled_one = render_scrolled(&terminal, 1);
    assert_eq!(scrolled_one, render_active(&offset_one_ref));
    let scrolled_two = render_scrolled(&terminal, 2);
    assert_eq!(scrolled_two, render_active(&offset_two_ref));
    assert_eq!(render_scrolled(&terminal, 3), scrolled_two);
    assert_eq!(render_scrolled(&terminal, 0), render_active(&terminal));

    let view = KernelView::from_terminal(&terminal).with_scroll_offset(1);
    let themed = renderer()
        .render_frame(&view, Theme::default(), &[])
        .expect("kernel view render");
    assert_eq!(themed, scrolled_one);
    assert_eq!(terminal.screen().scrollback_len(), 2);
}
