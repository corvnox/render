// SPDX-License-Identifier: GPL-3.0-or-later

//! Second rendering pass: glyphs and text decorations on top of backgrounds.

mod builtin;
mod cells;
mod source;

pub(crate) use builtin::paint;
pub(crate) use source::paint_with_source;
