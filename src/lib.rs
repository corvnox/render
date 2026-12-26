// SPDX-License-Identifier: GPL-3.0-or-later

//! Software renderer for Corvnox Terminal.
//!
//! The crate turns a read-only `corvnox-kernel` terminal state into an
//! in-memory RGB pixel surface using a built-in bitmap font. It is
//! `#![no_std]` with `alloc`, forbids `unsafe`, has no third-party
//! dependencies, and never mutates the terminal, opens windows or touches the
//! operating system.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod error;
mod font;
mod metrics;
mod software;
mod style;
mod surface;

pub use corvnox_types::Rgb8;
pub use error::RenderError;
pub use font::{GlyphBitmap, GlyphMetrics, GlyphSource};
pub use metrics::CellMetrics;
pub use software::ImageLayer;
pub use software::SoftwareRenderer;
pub use style::Theme;
pub use surface::{MAX_SURFACE_DIMENSION, MAX_SURFACE_PIXELS, PpmSink, Surface};
