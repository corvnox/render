// SPDX-License-Identifier: GPL-3.0-or-later

//! Local image overlays composited beneath glyphs, decorations and the cursor.
//!
//! [`ImageLayer`] is a straight-alpha RGBA8 image placed into a destination
//! rectangle of a [`Surface`](crate::surface::Surface), composited after
//! backgrounds and beneath text.

mod geometry;
mod layer;
mod paint;
mod row;

pub use layer::ImageLayer;
pub(crate) use paint::paint;
