// SPDX-License-Identifier: GPL-3.0-or-later

//! Dynamic geometry for box-drawing characters (`U+2500..=U+257F`).

mod arms;
mod bands;
mod dispatch;
mod geometry;

pub(super) use arms::{draw_h, draw_v};
pub(super) use bands::axis_bands;
pub(super) use dispatch::draw;
pub(super) use geometry::unit;
