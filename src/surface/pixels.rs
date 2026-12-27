// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounds-checked RGB pixel surface.

use alloc::vec;
use alloc::vec::Vec;

use corvnox_types::Rgb8;

use crate::error::RenderError;
use crate::surface::ppm::PpmSink;

/// Maximum width or height of a surface, in pixels.
pub const MAX_SURFACE_DIMENSION: u32 = 16_384;

/// Maximum number of pixels in a surface (64 Mi pixels, 192 MiB of RGB data).
pub const MAX_SURFACE_PIXELS: usize = 64 * 1024 * 1024;

/// Row-major RGB pixel buffer with explicit width and height.
///
/// `pixels` always has `width * height` entries in row-major order. Fields are
/// private so the invariant cannot be broken from outside the crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    width: u32,
    height: u32,
    pixels: Vec<Rgb8>,
}

impl Surface {
    /// Allocates a surface filled with `fill`, rejecting oversized dimensions.
    pub fn new(width: u32, height: u32, fill: Rgb8) -> Result<Self, RenderError> {
        let count = checked_pixel_count(width, height)?;
        Ok(Self {
            width,
            height,
            pixels: vec![fill; count],
        })
    }

    /// Returns the surface width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns the surface height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Returns the pixel buffer in row-major order.
    #[must_use]
    pub fn pixels(&self) -> &[Rgb8] {
        &self.pixels
    }

    /// Returns the pixel buffer as a slice (alias of [`Surface::pixels`]).
    #[must_use]
    pub fn as_slice(&self) -> &[Rgb8] {
        &self.pixels
    }

    /// Returns the pixel at `(x, y)`, or `None` when out of bounds.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<Rgb8> {
        let index = self.index(x, y)?;
        self.pixels.get(index).copied()
    }

    /// Sets the pixel at `(x, y)`; returns `false` when out of bounds.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Rgb8) -> bool {
        let Some(index) = self.index(x, y) else {
            return false;
        };
        let Some(slot) = self.pixels.get_mut(index) else {
            return false;
        };
        *slot = color;
        true
    }

    /// Writes a binary P6 PPM image to `out`.
    pub fn write_ppm(&self, out: &mut impl PpmSink) -> Result<(), RenderError> {
        crate::surface::ppm::write(self, out)
    }

    /// Encodes the surface as a binary P6 PPM byte vector.
    pub fn to_ppm(&self) -> Result<Vec<u8>, RenderError> {
        let mut output = Vec::new();
        self.write_ppm(&mut output)?;
        Ok(output)
    }

    pub(crate) fn fill_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: Rgb8) {
        if width == 0 || height == 0 || x >= self.width || y >= self.height {
            return;
        }

        let bottom = y.saturating_add(height).min(self.height);

        for row in y..bottom {
            if let Some(span) = self.row_span_mut(x, row, width) {
                span.fill(color);
            }
        }
    }

    pub(crate) fn row_span_mut(&mut self, x: u32, y: u32, width: u32) -> Option<&mut [Rgb8]> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let count = width.min(self.width - x);
        let stride = usize::try_from(self.width).ok()?;
        let start = usize::try_from(y)
            .ok()?
            .checked_mul(stride)?
            .checked_add(usize::try_from(x).ok()?)?;
        let end = start.checked_add(usize::try_from(count).ok()?)?;

        self.pixels.get_mut(start..end)
    }

    fn index(&self, x: u32, y: u32) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let row = usize::try_from(y).ok()?;
        let col = usize::try_from(x).ok()?;
        let width = usize::try_from(self.width).ok()?;
        let index = row.checked_mul(width)?.checked_add(col)?;
        let count = checked_pixel_count(self.width, self.height).ok()?;
        if index >= count {
            return None;
        }
        Some(index)
    }
}

pub(crate) fn checked_pixel_count(width: u32, height: u32) -> Result<usize, RenderError> {
    if width > MAX_SURFACE_DIMENSION || height > MAX_SURFACE_DIMENSION {
        return Err(RenderError::TooLarge);
    }
    let width = usize::try_from(width).map_err(|_| RenderError::TooLarge)?;
    let height = usize::try_from(height).map_err(|_| RenderError::TooLarge)?;
    let count = width.checked_mul(height).ok_or(RenderError::TooLarge)?;
    if count > MAX_SURFACE_PIXELS {
        return Err(RenderError::TooLarge);
    }
    Ok(count)
}

#[cfg(test)]
mod rect_tests {
    use super::*;

    #[test]
    fn fill_rect_clips_large_rectangles() {
        let bg = Rgb8::new(0, 0, 0);
        let fg = Rgb8::new(128, 64, 32);
        let mut surface = Surface::new(4, 3, bg).unwrap();

        surface.fill_rect(2, 1, u32::MAX, u32::MAX, fg);

        assert_eq!(surface.pixel(1, 1), Some(bg));
        assert_eq!(surface.pixel(2, 0), Some(bg));
        assert_eq!(surface.pixel(2, 1), Some(fg));
        assert_eq!(surface.pixel(3, 2), Some(fg));

        surface.fill_rect(0, 0, 0, 3, fg);
        surface.fill_rect(4, 0, 10, 10, fg);
        assert_eq!(surface.pixel(0, 0), Some(bg));
    }
}
