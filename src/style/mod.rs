// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel color and attribute resolution for software drawing.

mod resolve;

pub(crate) use resolve::{CellStyle, resolve};
