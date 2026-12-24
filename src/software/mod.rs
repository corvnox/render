// SPDX-License-Identifier: GPL-3.0-or-later

//! Software rasterizer from a read-only terminal view to an RGB surface.

mod background;
mod content;
mod cursor;
mod decoration;
mod origin;
mod raster;
mod renderer;

pub use renderer::SoftwareRenderer;
