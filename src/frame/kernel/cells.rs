// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel cell and cursor adapters.

use corvnox_kernel::{Cell, CellWidth, Modes, Screen};
use corvnox_types::CellPos;

use crate::frame::{CellExtent, CellView, CursorView};

fn cell_view<'a>(cell: &Cell, text: Option<&'a str>) -> CellView<'a> {
    let extent = match cell.width() {
        CellWidth::Narrow => CellExtent::Narrow,
        CellWidth::Wide => CellExtent::Wide,
        CellWidth::Continuation => CellExtent::Continuation,
    };
    CellView::new(cell.attrs(), extent, text)
}

pub(super) fn cell_at(screen: &Screen, row: usize, col: usize) -> Option<CellView<'_>> {
    let pos = CellPos::new(row, col);
    let cell = screen.cell(pos)?;
    Some(cell_view(cell, screen.text_at(pos)))
}

pub(super) fn scrollback_cell_at(screen: &Screen, row: usize, col: usize) -> Option<CellView<'_>> {
    let cell = screen.scrollback_cell(row, col)?;
    Some(cell_view(cell, screen.scrollback_text_at(row, col)))
}

pub(super) fn cursor_at(screen: &Screen, modes: &Modes) -> CursorView {
    CursorView::new(
        screen.cursor(),
        modes.cursor_style(),
        screen.cursor_color(),
        modes.cursor_visible(),
    )
}
