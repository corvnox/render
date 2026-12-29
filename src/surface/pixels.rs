// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounds-checked RGB pixel surface with parallel straight-alpha storage.

use alloc::vec;
use alloc::vec::Vec;

use corvnox_types::Rgb8;

use crate::error::RenderError;
use crate::surface::ppm::PpmSink;

/// Maximum width or height of a surface, in pixels.
pub const MAX_SURFACE_DIMENSION: u32 = 16_384;

/// Maximum number of pixels in a surface (64 Mi pixels, 192 MiB of RGB data).
pub const MAX_SURFACE_PIXELS: usize = 64 * 1024 * 1024;

/// Row-major RGB pixel buffer with explicit width, height and alpha channel.
///
/// `pixels` always has `width * height` entries in row-major order and `rgba`
/// always has `width * height * 4` packed straight-alpha entries mirroring
/// them. Fields are private so the invariants cannot be broken externally.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) pixels: Vec<Rgb8>,
    pub(crate) rgba: Vec<u8>,
}

impl Surface {
    /// Allocates a surface filled with `fill` at alpha 0, rejecting oversized
    /// dimensions.
    pub fn new(width: u32, height: u32, fill: Rgb8) -> Result<Self, RenderError> {
        let count = checked_pixel_count(width, height)?;
        let rgba_len = count.checked_mul(4).ok_or(RenderError::TooLarge)?;
        let mut rgba = vec![0_u8; rgba_len];
        for chunk in rgba.as_chunks_mut::<4>().0 {
            let [red, green, blue, _] = chunk;
            *red = fill.r;
            *green = fill.g;
            *blue = fill.b;
        }
        Ok(Self {
            width,
            height,
            pixels: vec![fill; count],
            rgba,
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

    /// Returns packed row-major straight-alpha RGBA bytes (`width * height * 4`).
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Returns the pixel at `(x, y)`, or `None` when out of bounds.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<Rgb8> {
        let index = self.index(x, y)?;
        self.pixels.get(index).copied()
    }

    /// Sets the opaque pixel at `(x, y)`; returns `false` when out of bounds.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Rgb8) -> bool {
        let Some(index) = self.index(x, y) else {
            return false;
        };
        let Some(slot) = self.pixels.get_mut(index) else {
            return false;
        };
        *slot = color;
        let Some(base) = index.checked_mul(4) else {
            return false;
        };
        let Some(end) = base.checked_add(4) else {
            return false;
        };
        let Some(chunk) = self.rgba.get_mut(base..end) else {
            return false;
        };
        if let [red, green, blue, alpha] = chunk {
            *red = color.r;
            *green = color.g;
            *blue = color.b;
            *alpha = u8::MAX;
        }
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
