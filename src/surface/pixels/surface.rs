// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface type, allocation, accessors and indexing.

use alloc::vec;
use alloc::vec::Vec;

use corvnox_types::Rgb8;

use crate::error::RenderError;
use crate::surface::pixels::limits::checked_pixel_count;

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

    pub(super) fn index(&self, x: u32, y: u32) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let row = usize::try_from(y).ok()?;
        let col = usize::try_from(x).ok()?;
        let width = usize::try_from(self.width).ok()?;
        row.checked_mul(width)?.checked_add(col)
    }
}
