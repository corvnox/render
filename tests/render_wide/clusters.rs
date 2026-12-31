// SPDX-License-Identifier: GPL-3.0-or-later

//! Replacement and DEC graphics fallback tests.

use corvnox_types::CellPos;

use super::fixtures::{count_non_background, hidden_terminal, render};

#[test]
fn non_ascii_narrow_cluster_uses_replacement_glyph() {
    let mut terminal = hidden_terminal(2, 1);
    terminal.feed_str("e\u{0301}");
    assert_eq!(
        terminal.screen().text_at(CellPos::new(0, 0)),
        Some("e\u{0301}")
    );
    let surface = render(&terminal);
    let background = terminal.screen().default_bg();
    assert!(count_non_background(&surface, 0, 8, background) > 0);
    assert_eq!(count_non_background(&surface, 8, 16, background), 0);
}

#[test]
fn dec_graphics_fallback_draws_inside_cells() {
    let mut terminal = hidden_terminal(2, 1);
    terminal.feed(b"\x1b(0qx\x1b(B");
    let surface = render(&terminal);
    let background = terminal.screen().default_bg();
    assert!(count_non_background(&surface, 0, 8, background) > 0);
    assert!(count_non_background(&surface, 8, 16, background) > 0);
    assert_eq!(
        surface
            .pixels()
            .iter()
            .filter(|p| **p != background)
            .count(),
        count_non_background(&surface, 0, 8, background)
            + count_non_background(&surface, 8, 16, background)
    );
}
