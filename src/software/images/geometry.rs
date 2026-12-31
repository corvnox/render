// SPDX-License-Identifier: GPL-3.0-or-later

//! Validated source and clipped destination geometry for one image layer.

use super::layer::ImageLayer;
use crate::surface::Surface;

pub(super) struct Prepared {
    pub(super) row_bytes: usize,
    pub(super) dest_y0: i64,
    pub(super) start_y: i64,
    pub(super) end_y: i64,
    pub(super) dest_x_start: usize,
    pub(super) dest_x_end: usize,
    pub(super) dest_width: u64,
    pub(super) dest_height: u64,
    pub(super) source_width: u64,
    pub(super) source_height: u64,
    pub(super) offset_x_start: u64,
}

impl Prepared {
    pub(super) fn new(surface: &Surface, layer: &ImageLayer<'_>) -> Option<Self> {
        if layer.is_empty() {
            return None;
        }

        // Validate the source buffer without overflowing on hostile dimensions.
        let row_bytes = usize::try_from(layer.width)
            .ok()
            .and_then(|width| width.checked_mul(4))?;
        let required = usize::try_from(layer.height)
            .ok()
            .and_then(|height| height.checked_mul(row_bytes))?;
        if layer.pixels.len() < required {
            return None;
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
            return None;
        }
        let dest_x_start = usize::try_from(start_x).ok()?;
        let dest_x_end = usize::try_from(end_x).ok()?;

        let dest_width = u64::from(layer.dest_width);
        let dest_height = u64::from(layer.dest_height);
        let source_width = u64::from(layer.width);
        let source_height = u64::from(layer.height);
        let offset_x_start = u64::try_from(start_x - dest_x0).ok()?;

        Some(Self {
            row_bytes,
            dest_y0,
            start_y,
            end_y,
            dest_x_start,
            dest_x_end,
            dest_width,
            dest_height,
            source_width,
            source_height,
            offset_x_start,
        })
    }
}
