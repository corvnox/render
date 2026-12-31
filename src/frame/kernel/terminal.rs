// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame view implementation for kernel terminals.

use corvnox_kernel::Terminal;
use corvnox_types::Rgb8;

use super::cells::{cell_at, cursor_at, scrollback_cell_at};
use crate::frame::{CellView, CursorView, FrameView};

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
