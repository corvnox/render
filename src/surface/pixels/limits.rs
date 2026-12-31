// SPDX-License-Identifier: GPL-3.0-or-later

//! Surface size limits.

use crate::error::RenderError;

/// Maximum width or height of a surface, in pixels.
pub const MAX_SURFACE_DIMENSION: u32 = 16_384;

/// Maximum number of pixels in a surface (64 Mi pixels, 192 MiB of RGB data).
pub const MAX_SURFACE_PIXELS: usize = 64 * 1024 * 1024;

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
