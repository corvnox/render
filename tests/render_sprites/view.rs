// SPDX-License-Identifier: GPL-3.0-or-later

//! Fake frame view for sprite rendering tests.

use corvnox_render::{Attrs, CellExtent, CellPos, CellView, CursorView, FrameView, Rgb8};

pub(super) const BACKGROUND: Rgb8 = Rgb8::new(10, 20, 30);
pub(super) const FOREGROUND: Rgb8 = Rgb8::new(230, 220, 210);

pub(super) struct FakeView {
    cols: usize,
    rows: usize,
    cells: Vec<&'static str>,
}

impl FakeView {
    pub(super) fn new(cols: usize, rows: usize) -> Self {
        Self {
            cols,
            rows,
            cells: vec![""; cols * rows],
        }
    }

    pub(super) fn set(&mut self, row: usize, col: usize, text: &'static str) {
        self.cells[row * self.cols + col] = text;
    }
}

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
        let text = self.cells[row * self.cols + col];
        let text = if text.is_empty() { None } else { Some(text) };
        Some(CellView::new(Attrs::default(), CellExtent::Narrow, text))
    }

    fn default_fg(&self) -> Rgb8 {
        FOREGROUND
    }

    fn default_bg(&self) -> Rgb8 {
        BACKGROUND
    }

    fn palette_color(&self, _index: u8) -> Rgb8 {
        Rgb8::new(0, 0, 0)
    }

    fn cursor(&self) -> CursorView {
        CursorView::new(CellPos::new(0, 0), 0, Rgb8::new(255, 255, 255), false)
    }
}
