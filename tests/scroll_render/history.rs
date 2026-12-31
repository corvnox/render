// SPDX-License-Identifier: GPL-3.0-or-later

//! Wide and wrapped history rendering tests.

use corvnox_kernel::CellWidth;
use corvnox_render::{FrameView, KernelView};

use super::fixtures::{new_terminal, render_active, render_scrolled, trimmed_row};

#[test]
fn scrolled_terminal_renders_wide_and_wrapped_history_rows() {
    let mut wide = new_terminal(6, 2);
    wide.feed_str("\x1b[?25l\x1b[41m中a\x1b[0m\r\nxy\r\n12");
    assert_eq!(wide.screen().scrollback_len(), 1);
    assert_eq!(
        wide.screen().scrollback_cell(0, 1).map(|cell| cell.width()),
        Some(CellWidth::Continuation)
    );
    assert_eq!(trimmed_row(&wide, 0), "xy");
    assert_eq!(trimmed_row(&wide, 1), "12");
    let mut wide_ref = new_terminal(6, 2);
    wide_ref.feed_str("\x1b[?25l\x1b[41m中a\x1b[0m\r\nxy");
    assert_eq!(render_scrolled(&wide, 1), render_active(&wide_ref));

    let mut wrapped = new_terminal(4, 2);
    wrapped.feed_str("\x1b[?25l\x1b[32mabcdef\x1b[0m\r\ngh\r\n");
    assert_eq!(wrapped.screen().scrollback_len(), 2);
    assert_eq!(trimmed_row(&wrapped, 0), "gh");
    let mut wrapped_ref = new_terminal(4, 2);
    wrapped_ref.feed_str("\x1b[?25l\x1b[32mabcdef\x1b[0m");
    assert_eq!(render_scrolled(&wrapped, 2), render_active(&wrapped_ref));

    let view = KernelView::from_terminal(&wrapped).with_scroll_offset(2);
    assert!(view.row_wrapped(0));
    assert!(!view.row_wrapped(1));
    assert!(!view.row_wrapped(2));
    assert_eq!(view.cell(0, 0).and_then(|cell| cell.text()), Some("g"));
}
