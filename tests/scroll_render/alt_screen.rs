// SPDX-License-Identifier: GPL-3.0-or-later

//! Alternate-screen scroll offset tests.

use corvnox_render::{FrameView, KernelView, Theme};

use super::fixtures::{new_terminal, render_active, renderer};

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
