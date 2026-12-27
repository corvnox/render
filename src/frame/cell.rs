// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only cell view returned by [`FrameView::cell`](super::FrameView::cell).

use corvnox_types::Attrs;

/// Horizontal extent classification of one cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellExtent {
    /// A normal one-column cell, including blank cells.
    #[default]
    Narrow,
    /// The leading cell of a two-column grapheme.
    Wide,
    /// The trailing placeholder cell of a wide grapheme.
    Continuation,
}

/// Borrowed description of a single cell for rendering.
///
/// A view returns this value from [`FrameView::cell`](super::FrameView::cell).
/// It carries the cell attributes, its horizontal extent, and the cluster text
/// when the cell holds one. A cell is blank when it is narrow and has no text;
/// continuation cells are never blank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellView<'a> {
    attrs: Attrs,
    extent: CellExtent,
    text: Option<&'a str>,
}

impl<'a> CellView<'a> {
    /// Creates a cell view from attributes, extent, and optional cluster text.
    #[must_use]
    pub const fn new(attrs: Attrs, extent: CellExtent, text: Option<&'a str>) -> Self {
        Self {
            attrs,
            extent,
            text,
        }
    }

    /// Creates a blank narrow cell with the given attributes.
    #[must_use]
    pub const fn blank(attrs: Attrs) -> Self {
        Self {
            attrs,
            extent: CellExtent::Narrow,
            text: None,
        }
    }

    /// Creates a continuation cell with the given attributes.
    #[must_use]
    pub const fn continuation(attrs: Attrs) -> Self {
        Self {
            attrs,
            extent: CellExtent::Continuation,
            text: None,
        }
    }

    /// Returns the cell's resolved attributes.
    #[must_use]
    pub const fn attrs(&self) -> Attrs {
        self.attrs
    }

    /// Returns the cell's horizontal extent classification.
    #[must_use]
    pub const fn extent(&self) -> CellExtent {
        self.extent
    }

    /// Returns `true` when this is the leading cell of a wide grapheme.
    #[must_use]
    pub const fn is_wide(&self) -> bool {
        matches!(self.extent, CellExtent::Wide)
    }

    /// Returns `true` when this is the trailing placeholder of a wide grapheme.
    #[must_use]
    pub const fn is_continuation(&self) -> bool {
        matches!(self.extent, CellExtent::Continuation)
    }

    /// Returns `true` when the cell is narrow and carries no cluster text.
    #[must_use]
    pub const fn is_blank(&self) -> bool {
        self.text.is_none() && matches!(self.extent, CellExtent::Narrow)
    }

    /// Returns the cell's cluster text, if it carries one.
    #[must_use]
    pub const fn text(&self) -> Option<&'a str> {
        self.text
    }
}
