// SPDX-License-Identifier: GPL-3.0-or-later

//! Fake frame view storage and mutation helpers.

use corvnox_render::{Attrs, CellExtent, CellPos, CursorView, Rgb8};

use super::palette::{PALETTE_1, PALETTE_2};

pub(super) struct FakeCell {
    pub(super) attrs: Attrs,
    pub(super) extent: CellExtent,
    pub(super) text: Option<String>,
}

pub(super) struct FakeView {
    pub(super) cols: usize,
    pub(super) rows: usize,
    pub(super) cells: Vec<FakeCell>,
    pub(super) cursor: CursorView,
}

impl FakeView {
    pub(super) fn new(cols: usize, rows: usize) -> Self {
        Self {
            cols,
            rows,
            cells: (0..cols * rows)
                .map(|_| FakeCell {
                    attrs: Attrs::default(),
                    extent: CellExtent::Narrow,
                    text: None,
                })
                .collect(),
            cursor: CursorView::new(CellPos::new(0, 0), 0, Rgb8::new(255, 255, 255), false),
        }
    }

    pub(super) fn set(
        &mut self,
        row: usize,
        col: usize,
        attrs: Attrs,
        extent: CellExtent,
        text: Option<&str>,
    ) {
        let cell = &mut self.cells[row * self.cols + col];
        cell.attrs = attrs;
        cell.extent = extent;
        cell.text = text.map(str::to_string);
    }

    pub(super) fn palette(&self, index: u8) -> Rgb8 {
        match index {
            1 => PALETTE_1,
            2 => PALETTE_2,
            _ => Rgb8::new(0, 0, 0),
        }
    }
}
