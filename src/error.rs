// SPDX-License-Identifier: GPL-3.0-or-later

//! Error values returned by rendering and surface encoding.

use core::fmt;

/// Errors returned by the software renderer and surface helpers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RenderError {
    /// Computed dimensions, arithmetic, or pixel count exceed the safe limit.
    TooLarge,
    /// A cell width or height in `CellMetrics` is zero.
    InvalidMetrics,
    /// The PPM destination rejected written bytes.
    WriteFailed,
}

impl fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => formatter.write_str("surface too large"),
            Self::InvalidMetrics => formatter.write_str("invalid cell metrics"),
            Self::WriteFailed => formatter.write_str("ppm write failed"),
        }
    }
}

impl core::error::Error for RenderError {}
