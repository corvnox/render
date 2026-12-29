// SPDX-License-Identifier: GPL-3.0-or-later

//! Pixel surface and P6 PPM encoding.

mod blend;
mod pixels;
mod ppm;
mod rows;

#[cfg(test)]
pub(crate) use blend::blend;
pub(crate) use blend::composite;
pub use pixels::{MAX_SURFACE_DIMENSION, MAX_SURFACE_PIXELS, Surface};
pub use ppm::PpmSink;
