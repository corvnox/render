// SPDX-License-Identifier: GPL-3.0-or-later

//! Destination row rasterization with nearest-neighbour sampling.

use corvnox_types::Rgb8;

use super::geometry::Prepared;
use super::layer::ImageLayer;
use crate::surface::{Surface, composite};

pub(super) fn paint_row(
    surface: &mut Surface,
    layer: &ImageLayer<'_>,
    prepared: &Prepared,
    py: i64,
) {
    let Ok(dest_y) = u32::try_from(py) else {
        return;
    };
    let Ok(offset_y) = u64::try_from(py - prepared.dest_y0) else {
        return;
    };
    let source_y = offset_y * prepared.source_height / prepared.dest_height;
    let Ok(source_y) = usize::try_from(source_y) else {
        return;
    };
    let Some(row_offset) = source_y.checked_mul(prepared.row_bytes) else {
        return;
    };
    let Some((dest_row, rgba_row)) = surface.row_pair_mut(dest_y) else {
        return;
    };
    let Some(dest_row) = dest_row.get_mut(prepared.dest_x_start..prepared.dest_x_end) else {
        return;
    };
    let Some(rgba_start) = prepared.dest_x_start.checked_mul(4) else {
        return;
    };
    let Some(rgba_end) = prepared.dest_x_end.checked_mul(4) else {
        return;
    };
    let Some(rgba_row) = rgba_row.get_mut(rgba_start..rgba_end) else {
        return;
    };
    for (dx, (dest_pixel, dest_rgba)) in dest_row
        .iter_mut()
        .zip(rgba_row.as_chunks_mut::<4>().0)
        .enumerate()
    {
        let Ok(dx) = u64::try_from(dx) else {
            continue;
        };
        let offset_x = prepared.offset_x_start + dx;
        let source_x = offset_x * prepared.source_width / prepared.dest_width;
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
