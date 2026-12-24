// SPDX-License-Identifier: GPL-3.0-or-later

//! 8x8 glyph bitmap type and text-to-glyph selection.

use crate::font::{ascii, fallback};

/// An 8x8 monochrome bitmap glyph; bit 7 of each row is the leftmost pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Glyph {
    rows: [u8; 8],
}

impl Glyph {
    pub(crate) const fn from_rows(rows: [u8; 8]) -> Self {
        Self { rows }
    }

    pub(crate) fn pixel(&self, x: u32, y: u32) -> bool {
        if x >= 8 || y >= 8 {
            return false;
        }
        let Ok(row_index) = usize::try_from(y) else {
            return false;
        };
        let Some(row) = self.rows.get(row_index).copied() else {
            return false;
        };
        let mask = 0x80_u8 >> x;
        row & mask != 0
    }
}

/// Selects the built-in glyph for a cluster text, or the fallback glyph.
///
/// Only a single printable ASCII scalar (`0x20..=0x7E`) maps to its own glyph.
/// Every other cluster (combining marks, CJK, emoji, controls, empty text)
/// uses the replacement box glyph.
pub(crate) fn glyph_for(text: &str) -> Glyph {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(ch), None) => match ascii::lookup(ch) {
            Some(glyph) => glyph,
            None => fallback::replacement(),
        },
        _ => fallback::replacement(),
    }
}
