// SPDX-License-Identifier: GPL-3.0-or-later

//! Software rasterizer from a read-only frame view to an RGB surface.

mod background;
mod content;
mod coverage;
mod cursor;
mod decoration;
mod images;
#[cfg(feature = "kernel")]
mod kernel;
mod origin;
mod pipeline;
mod raster;
mod renderer;
#[cfg(feature = "kernel")]
mod scroll;
mod sprites;

pub use images::ImageLayer;
pub use renderer::SoftwareRenderer;
