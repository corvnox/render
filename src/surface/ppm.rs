// SPDX-License-Identifier: GPL-3.0-or-later

//! Binary P6 PPM encoding and byte sink abstraction.

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use crate::error::RenderError;
use crate::surface::pixels::Surface;

/// Destination for encoded PPM bytes.
///
/// The crate is `no_std`, so it defines this small sink instead of using
/// `std::io::Write`. `Vec<u8>` appends bytes and never fails.
pub trait PpmSink {
    /// Writes all bytes of `bytes`, or returns an error.
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), RenderError>;
}

impl PpmSink for Vec<u8> {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), RenderError> {
        self.extend_from_slice(bytes);
        Ok(())
    }
}

pub(crate) fn write(surface: &Surface, out: &mut impl PpmSink) -> Result<(), RenderError> {
    let header = format!("P6\n{} {}\n255\n", surface.width(), surface.height());
    out.write_all(header.as_bytes())?;

    let width = usize::try_from(surface.width()).map_err(|_| RenderError::TooLarge)?;
    let row_len = width.checked_mul(3).ok_or(RenderError::TooLarge)?;
    let mut row = vec![0_u8; row_len];

    for y in 0..surface.height() {
        for (x, triple) in row.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let px = u32::try_from(x).map_err(|_| RenderError::TooLarge)?;
            let Some(color) = surface.pixel(px, y) else {
                return Err(RenderError::WriteFailed);
            };
            let [red, green, blue] = triple;
            *red = color.r;
            *green = color.g;
            *blue = color.b;
        }
        out.write_all(&row)?;
    }
    Ok(())
}
