// SPDX-License-Identifier: GPL-3.0-or-later

//! Optional theme overrides applied over the kernel's terminal palette.

use corvnox_types::Rgb8;

/// Visual theme overrides for the software renderer.
///
/// `None` fields fall back to the kernel screen's current OSC/default palette,
/// so default rendering remains unchanged unless a theme is supplied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Theme {
    /// Default window/terminal background override.
    pub background: Option<Rgb8>,
    /// Default foreground override.
    pub foreground: Option<Rgb8>,
    /// Cursor color override.
    pub cursor: Option<Rgb8>,
}

impl Theme {
    /// Creates an empty theme (all kernel defaults).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            background: None,
            foreground: None,
            cursor: None,
        }
    }

    /// Resolves the effective background for a screen default.
    #[must_use]
    pub fn background_or(self, fallback: Rgb8) -> Rgb8 {
        self.background.unwrap_or(fallback)
    }

    /// Resolves the effective foreground for a screen default.
    #[must_use]
    pub fn foreground_or(self, fallback: Rgb8) -> Rgb8 {
        self.foreground.unwrap_or(fallback)
    }

    /// Resolves the effective cursor color for a screen default.
    #[must_use]
    pub fn cursor_or(self, fallback: Rgb8) -> Rgb8 {
        self.cursor.unwrap_or(fallback)
    }
}
