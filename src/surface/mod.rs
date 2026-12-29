// SPDX-License-Identifier: GPL-3.0-or-later

//! Pixel surface and P6 PPM encoding.

mod pixels;
mod ppm;

pub(crate) use pixels::blend;
pub use pixels::{MAX_SURFACE_DIMENSION, MAX_SURFACE_PIXELS, Surface};
pub use ppm::PpmSink;
