// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel color and attribute resolution for software drawing.

mod resolve;
mod theme;

pub(crate) use resolve::{CellStyle, resolve};
pub use theme::Theme;
