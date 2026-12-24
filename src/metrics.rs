// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell metrics: the pixel size of one cell and the surface padding.

use crate::error::RenderError;

/// Pixel geometry used to lay out terminal cells on a surface.
///
/// The default is an 8x16 cell with no padding. Cell width and height must be
/// non-zero; padding is added on all four sides by the renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellMetrics {
    cell_width: u32,
    cell_height: u32,
    padding: u32,
}

impl CellMetrics {
    /// Default metrics: 8x16 cells with padding 0.
    pub const DEFAULT: Self = Self {
        cell_width: 8,
        cell_height: 16,
        padding: 0,
    };

    /// Creates validated metrics, rejecting zero cell dimensions.
    pub const fn new(cell_width: u32, cell_height: u32, padding: u32) -> Result<Self, RenderError> {
        if cell_width == 0 || cell_height == 0 {
            return Err(RenderError::InvalidMetrics);
        }
        Ok(Self {
            cell_width,
            cell_height,
            padding,
        })
    }

    /// Returns the width of one cell in pixels.
    #[must_use]
    pub const fn cell_width(&self) -> u32 {
        self.cell_width
    }

    /// Returns the height of one cell in pixels.
    #[must_use]
    pub const fn cell_height(&self) -> u32 {
        self.cell_height
    }

    /// Returns the padding around the grid in pixels.
    #[must_use]
    pub const fn padding(&self) -> u32 {
        self.padding
    }
}

impl Default for CellMetrics {
    fn default() -> Self {
        Self::DEFAULT
    }
}
