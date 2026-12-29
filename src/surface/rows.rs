// SPDX-License-Identifier: GPL-3.0-or-later

//! Row-level and rectangular mutation helpers for [`Surface`].

use corvnox_types::Rgb8;

use crate::surface::Surface;

impl Surface {
    /// Fills a rectangle with `color` and an explicit straight alpha value.
    pub(crate) fn fill_rect(
        &mut self,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        color: Rgb8,
        alpha: u8,
    ) {
        if width == 0 || height == 0 {
            return;
        }
        let Ok(width_usize) = usize::try_from(width) else {
            return;
        };
        let Ok(x_usize) = usize::try_from(x) else {
            return;
        };
        for dy in 0..height {
            let py = y.saturating_add(dy);
            let Some((row, rgba)) = self.row_pair_mut(py) else {
                continue;
            };
            let start = x_usize.min(row.len());
            let end = start.saturating_add(width_usize).min(row.len());
            if start >= end {
                continue;
            }
            if let Some(slice) = row.get_mut(start..end) {
                slice.fill(color);
            }
            let Some(rgba_start) = start.checked_mul(4) else {
                continue;
            };
            let Some(rgba_end) = end.checked_mul(4) else {
                continue;
            };
            if let Some(slice) = rgba.get_mut(rgba_start..rgba_end) {
                for chunk in slice.as_chunks_mut::<4>().0 {
                    let [red, green, blue, slot] = chunk;
                    *red = color.r;
                    *green = color.g;
                    *blue = color.b;
                    *slot = alpha;
                }
            }
        }
    }

    /// Returns one mutable RGB row and its matching RGBA row.
    pub(crate) fn row_pair_mut(&mut self, y: u32) -> Option<(&mut [Rgb8], &mut [u8])> {
        if y >= self.height {
            return None;
        }
        let row = usize::try_from(y).ok()?;
        let width = usize::try_from(self.width).ok()?;
        let start = row.checked_mul(width)?;
        let end = start.checked_add(width)?;
        let rgba_start = start.checked_mul(4)?;
        let rgba_end = end.checked_mul(4)?;
        let pixels = self.pixels.get_mut(start..end)?;
        let rgba = self.rgba.get_mut(rgba_start..rgba_end)?;
        Some((pixels, rgba))
    }
}
