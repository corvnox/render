// SPDX-License-Identifier: GPL-3.0-or-later

//! Borrowed frame view over a kernel screen and modes.

use corvnox_kernel::{Modes, Screen, Terminal};

/// Borrowed frame view over a kernel `Screen` and `Modes`.
///
/// Use this when the caller already holds separate screen and mode references.
/// `Terminal` also implements [`FrameView`](crate::frame::FrameView) directly
/// at scroll offset `0`.
#[derive(Clone, Copy)]
pub struct KernelView<'a> {
    pub(super) screen: &'a Screen,
    pub(super) modes: &'a Modes,
    pub(super) scroll_offset: usize,
}

impl<'a> KernelView<'a> {
    /// Creates a view borrowing `screen` and `modes` at scroll offset `0`.
    #[must_use]
    pub const fn new(screen: &'a Screen, modes: &'a Modes) -> Self {
        Self {
            screen,
            modes,
            scroll_offset: 0,
        }
    }

    /// Creates a view borrowing a terminal's current screen and modes.
    #[must_use]
    pub fn from_terminal(terminal: &'a Terminal) -> Self {
        Self::new(terminal.screen(), terminal.modes())
    }

    /// Returns a copy of this view scrolled up by `scroll_offset` history rows.
    ///
    /// Offset `0` matches [`Self::new`]. Positive offsets show scrollback rows
    /// at the top and active rows below, hide the cursor, and clamp to
    /// `scrollback_len()` while rendering. While the alternate screen is
    /// active the effective offset stays `0`, so primary scrollback is not
    /// shown over alternate content.
    #[must_use]
    pub const fn with_scroll_offset(self, scroll_offset: usize) -> Self {
        Self {
            screen: self.screen,
            modes: self.modes,
            scroll_offset,
        }
    }
}
