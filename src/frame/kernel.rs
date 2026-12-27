// SPDX-License-Identifier: GPL-3.0-or-later

//! Adapters from `corvnox-kernel` terminal state to the frame view contract.

use corvnox_kernel::{CellWidth, Modes, Screen, Terminal};
use corvnox_types::{CellPos, Rgb8};

use crate::frame::{CellExtent, CellView, CursorView, FrameView};

/// Borrowed frame view over a kernel `Screen` and `Modes`.
///
/// Use this when the caller already holds separate screen and mode references.
/// `Terminal` also implements [`FrameView`] directly.
#[derive(Clone, Copy)]
pub struct KernelView<'a> {
    screen: &'a Screen,
    modes: &'a Modes,
}

impl<'a> KernelView<'a> {
    /// Creates a view borrowing `screen` and `modes`.
    #[must_use]
    pub const fn new(screen: &'a Screen, modes: &'a Modes) -> Self {
        Self { screen, modes }
    }

    /// Creates a view borrowing a terminal's current screen and modes.
    #[must_use]
    pub fn from_terminal(terminal: &'a Terminal) -> Self {
        Self::new(terminal.screen(), terminal.modes())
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

fn cell_at(screen: &Screen, row: usize, col: usize) -> Option<CellView<'_>> {
    let pos = CellPos::new(row, col);
    let cell = screen.cell(pos)?;
    let extent = match cell.width() {
        CellWidth::Narrow => CellExtent::Narrow,
        CellWidth::Wide => CellExtent::Wide,
        CellWidth::Continuation => CellExtent::Continuation,
    };
    Some(CellView::new(cell.attrs(), extent, screen.text_at(pos)))
}

fn cursor_at(screen: &Screen, modes: &Modes) -> CursorView {
    CursorView::new(
        screen.cursor(),
        modes.cursor_style(),
        screen.cursor_color(),
        modes.cursor_visible(),
    )
}
