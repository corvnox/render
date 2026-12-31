// SPDX-License-Identifier: GPL-3.0-or-later

//! Rounded box-drawing arcs and diagonal strokes (`U+256D..=U+2573`).

mod arcs;
mod diagonals;
mod dispatch;

pub(super) use dispatch::draw;
