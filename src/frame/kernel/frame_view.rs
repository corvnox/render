// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame view implementation for [`KernelView`].

use corvnox_types::Rgb8;

use super::cells::{cell_at, cursor_at, scrollback_cell_at};
use super::view::KernelView;
use crate::frame::{CellView, CursorView, FrameView};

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
