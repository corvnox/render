// SPDX-License-Identifier: GPL-3.0-or-later

//! ASCII glyph lookup across table chunks.

use super::high;
use super::low;
use crate::font::glyph::Glyph;

pub(crate) fn lookup(ch: char) -> Option<Glyph> {
    let code = u32::from(ch);
    if !(0x20..=0x7E).contains(&code) {
        return None;
    }
    let index = usize::try_from(code - 0x20).ok()?;
    let rows = if index < low::GLYPHS.len() {
        low::GLYPHS.get(index)?
    } else {
        high::GLYPHS.get(index - low::GLYPHS.len())?
    };
    Some(Glyph::from_rows(*rows))
}
