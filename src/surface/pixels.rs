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
        if width == 0 || height == 0 {
            return;
        }
        for dy in 0..height {
            let py = y.saturating_add(dy);
            let Some(row) = self.row_mut(py) else {
                continue;
            };
            let start = (x as usize).min(row.len());
            let end = (x as usize).saturating_add(width as usize).min(row.len());
            if start < end {
                row[start..end].fill(color);
            }
        }
    }

    /// Returns one mutable row of pixels, or `None` when `y` is out of bounds.
    pub(crate) fn row_mut(&mut self, y: u32) -> Option<&mut [Rgb8]> {
        if y >= self.height {
            return None;
        }
        let row = usize::try_from(y).ok()?;
        let width = usize::try_from(self.width).ok()?;
        let start = row.checked_mul(width)?;
        self.pixels.get_mut(start..start.checked_add(width)?)
    }

    fn index(&self, x: u32, y: u32) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let row = usize::try_from(y).ok()?;
        let col = usize::try_from(x).ok()?;
        let width = usize::try_from(self.width).ok()?;
        row.checked_mul(width)?.checked_add(col)
    }
}

/// Blends `foreground` over `background` with 8-bit linear coverage.
#[inline]
pub(crate) fn blend(background: Rgb8, foreground: Rgb8, coverage: u8) -> Rgb8 {
    if coverage == 0 {
        return background;
    }
    if coverage == u8::MAX {
        return foreground;
    }
    let alpha = u32::from(coverage);
    let inverse = 255 - alpha;
    let channel = |foreground: u8, background: u8| -> u8 {
        let value = (u32::from(foreground) * alpha + u32::from(background) * inverse + 127) / 255;
        u8::try_from(value).unwrap_or(background)
    };
    Rgb8::new(
        channel(foreground.r, background.r),
        channel(foreground.g, background.g),
        channel(foreground.b, background.b),
    )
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
