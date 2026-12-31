// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame view implementation for the scrolled fake view.

use corvnox_render::{CellView, CursorView, FrameView, Rgb8};

use super::palette::{BACKGROUND, FOREGROUND, PALETTE_1, PALETTE_2};
use super::view::ScrolledView;

impl FrameView for ScrolledView {
    fn cols(&self) -> usize {
        self.cols
    }

    fn rows(&self) -> usize {
        self.rows
    }

    fn cell(&self, row: usize, col: usize) -> Option<CellView<'_>> {
        if row >= self.rows || col >= self.cols {
            return None;
        }
        let cell = &self.active[row * self.cols + col];
        Some(CellView::new(cell.attrs, cell.extent, cell.text))
    }

    fn scroll_offset(&self) -> usize {
        self.offset
    }

    fn scrollback_len(&self) -> usize {
        self.history.len() / self.cols
    }

    fn scrollback_cell(&self, row: usize, col: usize) -> Option<CellView<'_>> {
        let history_rows = self.scrollback_len();
        if row >= history_rows || col >= self.cols {
            return None;
        }
        let cell = &self.history[row * self.cols + col];
        Some(CellView::new(cell.attrs, cell.extent, cell.text))
    }

    fn default_fg(&self) -> Rgb8 {
        FOREGROUND
    }

    fn default_bg(&self) -> Rgb8 {
        BACKGROUND
    }

    fn palette_color(&self, index: u8) -> Rgb8 {
        match index {
            1 => PALETTE_1,
            2 => PALETTE_2,
            _ => Rgb8::default(),
        }
    }

    fn cursor(&self) -> CursorView {
        self.cursor
    }
}
