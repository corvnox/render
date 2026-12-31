// SPDX-License-Identifier: GPL-3.0-or-later

//! Pixel mutation and PPM export methods.

use alloc::vec::Vec;

use corvnox_types::Rgb8;

use crate::error::RenderError;
use crate::surface::pixels::Surface;
use crate::surface::ppm::PpmSink;

impl Surface {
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
}
