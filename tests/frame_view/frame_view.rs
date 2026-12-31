// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame view implementation for the fake view.

use corvnox_render::{CellView, CursorView, FrameView, Rgb8};

use super::palette::{BACKGROUND, FOREGROUND};
use super::view::FakeView;

impl FrameView for FakeView {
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
        let cell = &self.cells[row * self.cols + col];
        Some(CellView::new(cell.attrs, cell.extent, cell.text.as_deref()))
    }

    fn default_fg(&self) -> Rgb8 {
        FOREGROUND
    }

    fn default_bg(&self) -> Rgb8 {
        BACKGROUND
    }

    fn palette_color(&self, index: u8) -> Rgb8 {
        self.palette(index)
    }

    fn cursor(&self) -> CursorView {
        self.cursor
    }
}
