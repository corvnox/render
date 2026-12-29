// SPDX-License-Identifier: GPL-3.0-or-later

//! Viewport mapping for rows scrolled up into scrollback history.
//!
//! A scrolled viewport of `rows` rows with effective offset `o` shows
//! `scrollback_len - o .. scrollback_len` followed by active rows
//! `0 .. rows - o`. Offset `0` resolves directly to active cells, preserving
//! the original contract for views without scrollback.

use crate::frame::{CellView, FrameView};

/// Returns `scroll_offset()` clamped to the available history rows.
pub(crate) fn effective_offset<V: FrameView + ?Sized>(view: &V) -> usize {
    view.scroll_offset().min(view.scrollback_len())
}

/// Resolves viewport cell `(row, col)` from history or active rows.
pub(crate) fn viewport_cell<'a, V: FrameView + ?Sized>(
    view: &'a V,
    row: usize,
    col: usize,
) -> Option<CellView<'a>> {
    let offset = effective_offset(view);
    if row < offset {
        let history_row = view
            .scrollback_len()
            .saturating_sub(offset)
            .saturating_add(row);
        view.scrollback_cell(history_row, col)
    } else {
        view.cell(row.saturating_sub(offset), col)
    }
}
