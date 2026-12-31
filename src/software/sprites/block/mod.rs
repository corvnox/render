// SPDX-License-Identifier: GPL-3.0-or-later

//! Dynamic geometry for block elements and shades (`U+2580..=U+259F`).

mod dispatch;
mod fill;
mod quadrants;
mod shade;

pub(super) use dispatch::draw;
