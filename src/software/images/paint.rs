// SPDX-License-Identifier: GPL-3.0-or-later

//! Image layer paint driver.

use super::geometry::Prepared;
use super::layer::ImageLayer;
use super::row::paint_row;
use crate::surface::Surface;

/// Composites `layers` over `surface` in slice order, clipped to its bounds.
pub(crate) fn paint(surface: &mut Surface, layers: &[ImageLayer<'_>]) {
    for layer in layers {
        paint_layer(surface, layer);
    }
}

fn paint_layer(surface: &mut Surface, layer: &ImageLayer<'_>) {
    let Some(prepared) = Prepared::new(surface, layer) else {
        return;
    };
    for py in prepared.start_y..prepared.end_y {
        paint_row(surface, layer, &prepared, py);
    }
}
