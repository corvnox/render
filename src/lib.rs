// SPDX-License-Identifier: GPL-3.0-or-later

//! Software renderer for Corvnox Terminal.
//!
//! The crate turns a read-only frame view into an in-memory RGB pixel surface
//! using a built-in bitmap font. It is `#![no_std]` with `alloc`, forbids
//! `unsafe`, has no third-party dependencies, and never mutates terminal
//! state, opens windows or touches the operating system.
//!
//! The renderer core depends only on [`FrameView`]; the optional `kernel`
//! feature (enabled by default) adds the `corvnox_kernel::Terminal` adapter and
//! terminal-facing convenience methods. Disable it with
//! `--no-default-features` to compile against `corvnox-types` only.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod error;
mod font;
mod frame;
mod metrics;
mod options;
mod renderer;
mod software;
mod style;
mod surface;

pub use corvnox_types::{AttrFlags, Attrs, CellPos, ColorSpec, Rgb8, UnderlineStyle};
pub use error::RenderError;
pub use font::{GlyphBitmap, GlyphMetrics, GlyphSource};
#[cfg(feature = "kernel")]
pub use frame::KernelView;
pub use frame::{CellExtent, CellView, CursorView, FrameView};
pub use metrics::CellMetrics;
pub use options::{CursorBlink, RenderOptions};
pub use renderer::Renderer;
pub use software::ImageLayer;
pub use software::SoftwareRenderer;
pub use style::Theme;
pub use surface::{MAX_SURFACE_DIMENSION, MAX_SURFACE_PIXELS, PpmSink, Surface};
