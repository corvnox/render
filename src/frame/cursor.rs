// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor snapshot exposed by the read-only frame contract.

use corvnox_types::{CellPos, Rgb8};

/// Cursor state reported by a [`FrameView`](super::FrameView).
///
/// `style` uses DECSCUSR values: `0..=2` draw a block (inverting the cell),
/// `3..=4` draw a bottom underline, `5..=6` draw a left bar, and unknown
/// values fall back to a block. Blink is intentionally not part of this view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CursorView {
    /// Zero-based cursor cell position.
    pub position: CellPos,
    /// DECSCUSR cursor style value.
    pub style: u8,
    /// Cursor color reported by the terminal (OSC 12).
    pub color: Rgb8,
    /// Whether the cursor is currently visible (`?25`).
    pub visible: bool,
}

impl CursorView {
    /// Creates a cursor snapshot from its position, style, color, and visibility.
    #[must_use]
    pub const fn new(position: CellPos, style: u8, color: Rgb8, visible: bool) -> Self {
        Self {
            position,
            style,
            color,
            visible,
        }
    }
}
