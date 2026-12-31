// SPDX-License-Identifier: GPL-3.0-or-later

//! Dynamic geometric sprites drawn independently of any font source.

mod block;
mod box_curves;
mod box_dash;
mod box_drawing;
mod box_table;
mod braille;
mod canvas;
mod dispatch;
mod request;

pub(crate) use dispatch::draw;
pub(crate) use request::SpriteRequest;
