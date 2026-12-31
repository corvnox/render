// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrolled fake view storage and cell helpers.

use corvnox_render::{Attrs, CellExtent, CellPos, CursorView, Rgb8};

#[derive(Clone, Copy)]
pub(super) struct TestCell {
    pub(super) attrs: Attrs,
    pub(super) extent: CellExtent,
    pub(super) text: Option<&'static str>,
}

impl Default for TestCell {
    fn default() -> Self {
        Self {
            attrs: Attrs::default(),
            extent: CellExtent::Narrow,
            text: None,
        }
    }
}

pub(super) struct ScrolledView {
    pub(super) cols: usize,
    pub(super) rows: usize,
    pub(super) active: Vec<TestCell>,
    pub(super) history: Vec<TestCell>,
    pub(super) offset: usize,
    pub(super) cursor: CursorView,
}

impl ScrolledView {
    pub(super) fn new(cols: usize, rows: usize, history_rows: usize) -> Self {
        Self {
            cols,
            rows,
            active: vec![TestCell::default(); cols * rows],
            history: vec![TestCell::default(); cols * history_rows],
            offset: 0,
            cursor: CursorView::new(CellPos::new(0, 0), 0, Rgb8::new(255, 255, 255), false),
        }
    }

    pub(super) fn set_active(&mut self, row: usize, col: usize, cell: TestCell) {
        self.active[row * self.cols + col] = cell;
    }

    pub(super) fn set_history(&mut self, row: usize, col: usize, cell: TestCell) {
        self.history[row * self.cols + col] = cell;
    }

    pub(super) fn text_cell(text: &'static str, extent: CellExtent, attrs: Attrs) -> TestCell {
        TestCell {
            attrs,
            extent,
            text: Some(text),
        }
    }

    pub(super) fn narrow(text: &'static str) -> TestCell {
        Self::text_cell(text, CellExtent::Narrow, Attrs::default())
    }
}
