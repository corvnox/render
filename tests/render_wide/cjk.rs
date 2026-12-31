// SPDX-License-Identifier: GPL-3.0-or-later

//! Wide CJK cell rendering tests.

use corvnox_kernel::CellWidth;
use corvnox_types::CellPos;

use super::fixtures::{count_non_background, hidden_terminal, render};

#[test]
fn wide_cjk_fallback_spans_two_cells_without_orphans() {
    let mut terminal = hidden_terminal(4, 1);
    terminal.feed_str("中");
    let first = terminal.screen().cell(CellPos::new(0, 0));
    let second = terminal.screen().cell(CellPos::new(0, 1));
    assert_eq!(first.map(|cell| cell.width()), Some(CellWidth::Wide));
    assert_eq!(
        second.map(|cell| cell.width()),
        Some(CellWidth::Continuation)
    );

    let surface = render(&terminal);
    let background = terminal.screen().default_bg();
    assert!(count_non_background(&surface, 0, 8, background) > 0);
    assert!(count_non_background(&surface, 8, 16, background) > 0);
    assert_eq!(count_non_background(&surface, 16, 32, background), 0);
}

#[test]
fn wide_fallback_background_covers_continuation_cell() {
    let mut terminal = hidden_terminal(3, 1);
    terminal.feed(b"\x1b[44m");
    terminal.feed_str("中");
    let surface = render(&terminal);
    let palette4 = terminal.screen().palette_color(4);
    let default_bg = terminal.screen().default_bg();
    let count_cell = |x0: u32, x1: u32| -> usize {
        let mut count = 0_usize;
        for y in 0..surface.height() {
            for x in x0..x1 {
                if surface.pixel(x, y) == Some(palette4) {
                    count += 1;
                }
            }
        }
        count
    };
    assert!(count_cell(0, 8) > 0);
    assert!(count_cell(8, 16) > 0);
    assert_eq!(count_non_background(&surface, 16, 24, default_bg), 0);
}
