// SPDX-License-Identifier: GPL-3.0-or-later

//! Adapters from `corvnox-kernel` terminal state to the frame view contract.

use corvnox_kernel::{Cell, CellWidth, Modes, Screen, Terminal};
use corvnox_types::{CellPos, Rgb8};

use crate::frame::{CellExtent, CellView, CursorView, FrameView};

/// Borrowed frame view over a kernel `Screen` and `Modes`.
///
/// Use this when the caller already holds separate screen and mode references.
/// `Terminal` also implements [`FrameView`] directly at scroll offset `0`.
#[derive(Clone, Copy)]
pub struct KernelView<'a> {
    screen: &'a Screen,
    modes: &'a Modes,
    scroll_offset: usize,
}

impl<'a> KernelView<'a> {
    /// Creates a view borrowing `screen` and `modes` at scroll offset `0`.
    #[must_use]
    pub const fn new(screen: &'a Screen, modes: &'a Modes) -> Self {
        Self {
            screen,
            modes,
            scroll_offset: 0,
        }
    }

    /// Creates a view borrowing a terminal's current screen and modes.
    #[must_use]
    pub fn from_terminal(terminal: &'a Terminal) -> Self {
        Self::new(terminal.screen(), terminal.modes())
    }

    /// Returns a copy of this view scrolled up by `scroll_offset` history rows.
    ///
    /// Offset `0` matches [`Self::new`]. Positive offsets show scrollback rows
    /// at the top and active rows below, hide the cursor, and clamp to
    /// `scrollback_len()` while rendering. While the alternate screen is
    /// active the effective offset stays `0`, so primary scrollback is not
    /// shown over alternate content.
    #[must_use]
    pub const fn with_scroll_offset(self, scroll_offset: usize) -> Self {
        Self {
            screen: self.screen,
            modes: self.modes,
            scroll_offset,
        }
    }
}

impl FrameView for KernelView<'_> {
    fn cols(&self) -> usize {
        self.screen.size().cols
    }

    fn rows(&self) -> usize {
        self.screen.size().rows
    }

    fn cell(&self, row: usize, col: usize) -> Option<CellView<'_>> {
        cell_at(self.screen, row, col)
    }

    fn scroll_offset(&self) -> usize {
        if self.screen.alt_active() {
            0
        } else {
            self.scroll_offset.min(self.screen.scrollback_len())
        }
    }

    fn scrollback_len(&self) -> usize {
        self.screen.scrollback_len()
    }

    fn scrollback_cell(&self, row: usize, col: usize) -> Option<CellView<'_>> {
        scrollback_cell_at(self.screen, row, col)
    }

    fn row_wrapped(&self, row: usize) -> bool {
        if row >= self.rows() {
            return false;
        }
        let offset = self.scroll_offset();
        if row < offset {
            let history_row = self
                .screen
                .scrollback_len()
                .saturating_sub(offset)
                .saturating_add(row);
            self.screen.scrollback_row_wrapped(history_row)
        } else {
            self.screen.row_wrapped(row - offset)
        }
    }

    fn default_fg(&self) -> Rgb8 {
        self.screen.default_fg()
    }

    fn default_bg(&self) -> Rgb8 {
        self.screen.default_bg()
    }

    fn palette_color(&self, index: u8) -> Rgb8 {
        self.screen.palette_color(index)
    }

    fn cursor(&self) -> CursorView {
        cursor_at(self.screen, self.modes)
    }
}

impl FrameView for Terminal {
    fn cols(&self) -> usize {
        self.screen().size().cols
    }

    fn rows(&self) -> usize {
        self.screen().size().rows
    }

    fn cell(&self, row: usize, col: usize) -> Option<CellView<'_>> {
        cell_at(self.screen(), row, col)
    }

    fn scrollback_len(&self) -> usize {
        self.screen().scrollback_len()
    }

    fn scrollback_cell(&self, row: usize, col: usize) -> Option<CellView<'_>> {
        scrollback_cell_at(self.screen(), row, col)
    }

    fn row_wrapped(&self, row: usize) -> bool {
        row < self.rows() && self.screen().row_wrapped(row)
    }

    fn default_fg(&self) -> Rgb8 {
        self.screen().default_fg()
    }

    fn default_bg(&self) -> Rgb8 {
        self.screen().default_bg()
    }

    fn palette_color(&self, index: u8) -> Rgb8 {
        self.screen().palette_color(index)
    }

    fn cursor(&self) -> CursorView {
        cursor_at(self.screen(), self.modes())
    }
}

fn cell_view<'a>(cell: &Cell, text: Option<&'a str>) -> CellView<'a> {
    let extent = match cell.width() {
        CellWidth::Narrow => CellExtent::Narrow,
        CellWidth::Wide => CellExtent::Wide,
        CellWidth::Continuation => CellExtent::Continuation,
    };
    CellView::new(cell.attrs(), extent, text)
}

fn cell_at(screen: &Screen, row: usize, col: usize) -> Option<CellView<'_>> {
    let pos = CellPos::new(row, col);
    let cell = screen.cell(pos)?;
    Some(cell_view(cell, screen.text_at(pos)))
}

fn scrollback_cell_at(screen: &Screen, row: usize, col: usize) -> Option<CellView<'_>> {
    let cell = screen.scrollback_cell(row, col)?;
    Some(cell_view(cell, screen.scrollback_text_at(row, col)))
}

fn cursor_at(screen: &Screen, modes: &Modes) -> CursorView {
    CursorView::new(
        screen.cursor(),
        modes.cursor_style(),
        screen.cursor_color(),
        modes.cursor_visible(),
    )
}
