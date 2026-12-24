// SPDX-License-Identifier: GPL-3.0-or-later

//! Replacement glyph for non-ASCII and unsupported clusters.

use crate::font::glyph::Glyph;

const REPLACEMENT: [u8; 8] = [0xFF, 0x81, 0xA5, 0x99, 0x99, 0xA5, 0x81, 0xFF];

pub(crate) const fn replacement() -> Glyph {
    Glyph::from_rows(REPLACEMENT)
}
