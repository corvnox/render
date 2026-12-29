// SPDX-License-Identifier: GPL-3.0-or-later

//! Clipped cell-local drawing canvas for geometric sprites.

use corvnox_types::Rgb8;

use crate::surface::Surface;

/// Draws cell-local opaque pixels clipped to the cell rectangle.
pub(crate) struct Canvas<'a> {
    surface: &'a mut Surface,
    origin: (u32, u32),
    width: u32,
    height: u32,
    color: Rgb8,
    bold: bool,
}

impl<'a> Canvas<'a> {
    pub(crate) fn new(
        surface: &'a mut Surface,
        origin: (u32, u32),
        width: u32,
        height: u32,
        color: Rgb8,
        bold: bool,
    ) -> Self {
        Self {
            surface,
            origin,
            width,
            height,
            color,
            bold,
        }
    }

    pub(crate) const fn width(&self) -> u32 {
        self.width
    }

    pub(crate) const fn height(&self) -> u32 {
        self.height
    }

    pub(crate) const fn origin(&self) -> (u32, u32) {
        self.origin
    }

    /// Paints one cell-local pixel, applying synthetic bold double-strike.
    pub(crate) fn put(&mut self, x: u32, y: u32) {
        if x >= self.width || y >= self.height {
            return;
        }
        self.stamp(x, y);
        if self.bold {
            let shifted = x.saturating_add(1);
            if shifted < self.width {
                self.stamp(shifted, y);
            }
        }
    }

    /// Fills the half-open rectangle `x0..x1` by `y0..y1`, clipped to the cell.
    pub(crate) fn fill(&mut self, x0: u32, y0: u32, x1: u32, y1: u32) {
        let x_end = x1.min(self.width);
        let y_end = y1.min(self.height);
        let x_start = x0.min(self.width);
        let y_start = y0.min(self.height);
        for y in y_start..y_end {
            for x in x_start..x_end {
                self.put(x, y);
            }
        }
    }

    fn stamp(&mut self, x: u32, y: u32) {
        let px = self.origin.0.saturating_add(x);
        let py = self.origin.1.saturating_add(y);
        let _ = self.surface.set_pixel(px, py, self.color);
    }
}
