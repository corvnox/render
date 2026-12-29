// SPDX-License-Identifier: GPL-3.0-or-later

//! Local image overlays composited beneath glyphs, decorations and the cursor.
//!
//! [`ImageLayer`] is a straight-alpha RGBA8 image placed into a destination
//! rectangle of a [`Surface`], composited after backgrounds and beneath text.

use corvnox_types::Rgb8;

use crate::surface::{Surface, composite};

/// RGBA8 image layer composited into a rendered surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageLayer<'a> {
    /// Straight-alpha row-major RGBA8 pixels (`width * height * 4` bytes).
    pub pixels: &'a [u8],
    /// Source width in pixels.
    pub width: u32,
    /// Source height in pixels.
    pub height: u32,
    /// Destination x relative to surface top-left (may be negative for clipping).
    pub dest_x: i32,
    /// Destination y relative to surface top-left (may be negative for clipping).
    pub dest_y: i32,
    /// Destination width in pixels (nearest-neighbour scaled; 0 draws nothing).
    pub dest_width: u32,
    /// Destination height in pixels (nearest-neighbour scaled; 0 draws nothing).
    pub dest_height: u32,
}

impl<'a> ImageLayer<'a> {
    /// Creates a layer from straight-alpha RGBA8 pixels and destination geometry.
    #[must_use]
    pub const fn new(
        pixels: &'a [u8],
        width: u32,
        height: u32,
        dest_x: i32,
        dest_y: i32,
        dest_width: u32,
        dest_height: u32,
    ) -> Self {
        Self {
            pixels,
            width,
            height,
            dest_x,
            dest_y,
            dest_width,
            dest_height,
        }
    }

    /// Creates a layer drawn one-to-one at `(dest_x, dest_y)`.
    #[must_use]
    pub const fn from_rgba(
        pixels: &'a [u8],
        width: u32,
        height: u32,
        dest_x: i32,
        dest_y: i32,
    ) -> Self {
        Self {
            pixels,
            width,
            height,
            dest_x,
            dest_y,
            dest_width: width,
            dest_height: height,
        }
    }

    /// Returns `true` when the layer draws nothing because a dimension is zero.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0 || self.dest_width == 0 || self.dest_height == 0
    }
}

/// Composites `layers` over `surface` in slice order, clipped to its bounds.
pub(crate) fn paint(surface: &mut Surface, layers: &[ImageLayer<'_>]) {
    for layer in layers {
        paint_layer(surface, layer);
    }
}

fn paint_layer(surface: &mut Surface, layer: &ImageLayer<'_>) {
    if layer.is_empty() {
        return;
    }

    // Validate the source buffer without overflowing on hostile dimensions.
    let Some(row_bytes) = usize::try_from(layer.width)
        .ok()
        .and_then(|width| width.checked_mul(4))
    else {
        return;
    };
    let Some(required) = usize::try_from(layer.height)
        .ok()
        .and_then(|height| height.checked_mul(row_bytes))
    else {
        return;
    };
    if layer.pixels.len() < required {
        return;
    }

    // Intersect the destination rectangle with the surface in wide signed
    // math so negative offsets and huge widths clip instead of overflowing.
    let dest_x0 = i64::from(layer.dest_x);
    let dest_y0 = i64::from(layer.dest_y);
    let dest_x1 = dest_x0 + i64::from(layer.dest_width);
    let dest_y1 = dest_y0 + i64::from(layer.dest_height);
    let start_x = dest_x0.max(0);
    let start_y = dest_y0.max(0);
    let end_x = dest_x1.min(i64::from(surface.width()));
    let end_y = dest_y1.min(i64::from(surface.height()));
    if start_x >= end_x || start_y >= end_y {
        return;
    }
    let Ok(dest_x_start) = usize::try_from(start_x) else {
        return;
    };
    let Ok(dest_x_end) = usize::try_from(end_x) else {
        return;
    };

    let dest_width = u64::from(layer.dest_width);
    let dest_height = u64::from(layer.dest_height);
    let source_width = u64::from(layer.width);
    let source_height = u64::from(layer.height);
    let Ok(offset_x_start) = u64::try_from(start_x - dest_x0) else {
        return;
    };

    for py in start_y..end_y {
        let Ok(dest_y) = u32::try_from(py) else {
            continue;
        };
        let Ok(offset_y) = u64::try_from(py - dest_y0) else {
            continue;
        };
        let source_y = offset_y * source_height / dest_height;
        let Ok(source_y) = usize::try_from(source_y) else {
            continue;
        };
        let Some(row_offset) = source_y.checked_mul(row_bytes) else {
            continue;
        };
        let Some((dest_row, rgba_row)) = surface.row_pair_mut(dest_y) else {
            continue;
        };
        let Some(dest_row) = dest_row.get_mut(dest_x_start..dest_x_end) else {
            continue;
        };
        let Some(rgba_start) = dest_x_start.checked_mul(4) else {
            continue;
        };
        let Some(rgba_end) = dest_x_end.checked_mul(4) else {
            continue;
        };
        let Some(rgba_row) = rgba_row.get_mut(rgba_start..rgba_end) else {
            continue;
        };
        for (dx, (dest_pixel, dest_rgba)) in dest_row
            .iter_mut()
            .zip(rgba_row.as_chunks_mut::<4>().0)
            .enumerate()
        {
            let Ok(dx) = u64::try_from(dx) else {
                continue;
            };
            let offset_x = offset_x_start + dx;
            let source_x = offset_x * source_width / dest_width;
            let Some(source_index) = usize::try_from(source_x)
                .ok()
                .and_then(|x| x.checked_mul(4))
                .and_then(|x| row_offset.checked_add(x))
            else {
                continue;
            };
            let Some(source) = source_index
                .checked_add(4)
                .and_then(|end| layer.pixels.get(source_index..end))
            else {
                continue;
            };
            let (Some(&red), Some(&green), Some(&blue), Some(&coverage)) =
                (source.first(), source.get(1), source.get(2), source.get(3))
            else {
                continue;
            };
            let foreground = Rgb8::new(red, green, blue);
            composite(dest_pixel, dest_rgba, foreground, coverage);
        }
    }
}
