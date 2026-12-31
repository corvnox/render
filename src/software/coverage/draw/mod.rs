// SPDX-License-Identifier: GPL-3.0-or-later

//! Coverage-bitmap glyph compositing with native placement, clipping and bold.

mod blit;
mod clip;
mod entry;

#[cfg(test)]
pub(crate) use entry::draw_glyph;
pub(crate) use entry::draw_glyph_overhang;
