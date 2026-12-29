// SPDX-License-Identifier: GPL-3.0-or-later

//! Overhang drawing keeps wide glyph ink outside the narrow cell span.

use corvnox_types::Rgb8;

use super::draw_glyph_overhang;
use crate::font::GlyphBitmap;
use crate::surface::Surface;

#[test]
fn overhang_draws_left_and_right_beyond_cell_span() {
    let mut surface = Surface::new(12, 4, Rgb8::new(0, 0, 0)).expect("surface");
    let coverage = [255_u8; 21];
    let glyph = GlyphBitmap::new(7, 3, -1, 0, 7.0, &coverage);
    draw_glyph_overhang(
        &mut surface,
        (4, 1),
        (4, 2),
        0,
        &glyph,
        Rgb8::new(255, 255, 255),
        false,
    );
    let white = Rgb8::new(255, 255, 255);
    assert_eq!(surface.pixel(3, 1), Some(white), "left overhang");
    assert_eq!(surface.pixel(9, 1), Some(white), "right overhang");
    assert_eq!(surface.pixel(3, 3), Some(Rgb8::new(0, 0, 0)), "row clip");
}
