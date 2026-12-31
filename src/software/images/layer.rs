// SPDX-License-Identifier: GPL-3.0-or-later

//! RGBA8 image layer description.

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
