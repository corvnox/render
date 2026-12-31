// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounds-checked RGB pixel surface with parallel straight-alpha storage.

mod limits;
mod mutate;
mod surface;

pub use limits::{MAX_SURFACE_DIMENSION, MAX_SURFACE_PIXELS};
pub use surface::Surface;
