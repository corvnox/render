// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(feature = "kernel")]

//! Kernel-backed scrolled viewport rendering tests.

use corvnox_kernel::{CellWidth, Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, FrameView, KernelView, Rgb8, SoftwareRenderer, Surface, Theme};

fn new_terminal(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

fn renderer() -> SoftwareRenderer {
    SoftwareRenderer::new(CellMetrics::default())
}

fn render_scrolled(terminal: &Terminal, offset: usize) -> Surface {
    renderer()
        .render_scrolled(terminal, offset)
        .expect("render scrolled")
}

fn render_active(terminal: &Terminal) -> Surface {
    renderer().render(terminal).expect("render active")
}

fn trimmed_row(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}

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

#[test]
fn scrolled_kernel_view_stays_at_offset_zero_on_alt_screen() {
    let mut terminal = new_terminal(4, 2);
    terminal.feed_str("a\r\nb\r\nc");
    assert_eq!(terminal.screen().scrollback_len(), 1);
    terminal.feed_str("\x1b[?1049hX");

    let view = KernelView::from_terminal(&terminal).with_scroll_offset(1);
    assert_eq!(view.scroll_offset(), 0);
    let rendered = renderer()
        .render_frame(&view, Theme::default(), &[])
        .expect("alt render");
    assert_eq!(rendered, render_active(&terminal));
}
