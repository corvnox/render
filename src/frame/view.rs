// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only frame view trait consumed by rendering backends.

use corvnox_types::Rgb8;

use crate::frame::{CellView, CursorView};

/// Read-only snapshot of a terminal frame for rendering.
///
/// Implementations expose the grid geometry, a bounds-checked cell lookup,
/// the current default and palette colors, and the cursor state. The trait is
/// object-safe (`&dyn FrameView` works) and must never mutate terminal state,
/// take locks, or perform I/O.
///
/// The default `kernel` feature implements this trait for
/// `corvnox_kernel::Terminal` and for `KernelView`; without it, embedders and
/// tests can implement the contract over their own snapshot type.
pub trait FrameView {
    /// Returns the number of columns in the active grid.
    fn cols(&self) -> usize;

    /// Returns the number of rows in the active grid.
    fn rows(&self) -> usize;

    /// Looks up the cell at zero-based `(row, col)`.
    ///
    /// Returns `None` when either coordinate is outside the active grid.
    fn cell(&self, row: usize, col: usize) -> Option<CellView<'_>>;

    /// Returns the current default foreground color (OSC 10).
    fn default_fg(&self) -> Rgb8;

    /// Returns the current default background color (OSC 11).
    fn default_bg(&self) -> Rgb8;

    /// Returns the current color for palette index `index` (OSC 4).
    fn palette_color(&self, index: u8) -> Rgb8;

    /// Returns the cursor position, style, color, and visibility.
    fn cursor(&self) -> CursorView;
}
