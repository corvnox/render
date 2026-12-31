// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in compact 5x7 bitmap glyphs for printable ASCII (`0x20..=0x7E`).
//!
//! Each glyph is stored as eight 8-bit rows, left-aligned in columns 1..=5;
//! row 7 is empty. Renderers scale these glyphs to the cell metrics.

mod high;
mod lookup;
mod low;

pub(crate) use lookup::lookup;
