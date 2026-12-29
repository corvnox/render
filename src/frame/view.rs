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

    /// Looks up the active grid cell at zero-based `(row, col)`.
    ///
    /// Returns `None` when either coordinate is outside the active grid.
    /// Scrollback rows are exposed separately via [`Self::scrollback_cell`];
    /// renderers compose them with [`Self::scroll_offset`].
    fn cell(&self, row: usize, col: usize) -> Option<CellView<'_>>;

    /// Returns how many rows the viewport is scrolled up into scrollback.
    ///
    /// `0` (the default) renders the active grid unchanged. When positive, the
    /// top rows come from scrollback history and the remaining rows from active
    /// rows starting at row `0`; values beyond [`Self::scrollback_len`] are
    /// clamped while rendering. The cursor is hidden whenever the effective
    /// offset is positive.
    fn scroll_offset(&self) -> usize {
        0
    }

    /// Returns the number of scrollback history rows above the active grid.
    ///
    /// Defaults to `0` for views without scrollback access.
    fn scrollback_len(&self) -> usize {
        0
    }

    /// Looks up a scrollback cell at `(row, col)`, where `row` is zero-based
    /// from the oldest retained history row.
    ///
    /// Returns `None` when outside scrollback or when the view has no
    /// scrollback support (the default). Cells preserve width class, extent,
    /// attributes and cluster text just like active cells.
    fn scrollback_cell(&self, row: usize, col: usize) -> Option<CellView<'_>> {
        let _ = (row, col);
        None
    }

    /// Reports whether viewport row `row` is soft-wrapped into the next row.
    ///
    /// `row` is a viewport row after applying [`Self::scroll_offset`], not an
    /// active-grid or scrollback index. Defaults to `false`.
    fn row_wrapped(&self, row: usize) -> bool {
        let _ = row;
        false
    }

    /// Returns the current default foreground color (OSC 10).
    fn default_fg(&self) -> Rgb8;

    /// Returns the current default background color (OSC 11).
    fn default_bg(&self) -> Rgb8;

    /// Returns the current color for palette index `index` (OSC 4).
    fn palette_color(&self, index: u8) -> Rgb8;

    /// Returns the cursor position, style, color, and visibility.
    fn cursor(&self) -> CursorView;
}
