// SPDX-License-Identifier: GPL-3.0-or-later

//! Coverage-bitmap glyph compositing.

mod draw;
#[cfg(test)]
mod overhang_tests;
#[cfg(test)]
mod tests;

pub(crate) use draw::draw_glyph_overhang;
