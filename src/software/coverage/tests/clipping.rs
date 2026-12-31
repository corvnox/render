// SPDX-License-Identifier: GPL-3.0-or-later

//! Clipping tests for short coverage slices.

use corvnox_types::Rgb8;

use super::reference::{patterned_surface, reference_draw_glyph};
use crate::font::GlyphBitmap;
use crate::software::coverage::draw::draw_glyph;

#[test]
fn missing_coverage_bytes_never_bleed_from_following_rows() {
    // 2x2 glyph with coverage for only the first row plus one byte of the
    // second: the last cell of row 0 must not read row 1's first byte.
    let coverage = [255_u8, 0, 255];
    let glyph = GlyphBitmap::new(2, 2, 0, 0, 2.0, &coverage);
    let mut actual = patterned_surface(3, 3);
    draw_glyph(
        &mut actual,
        (0, 0),
        (3, 3),
        0,
        &glyph,
        Rgb8::new(255, 255, 255),
        false,
    );
    let mut expected = patterned_surface(3, 3);
    reference_draw_glyph(
        &mut expected,
        (0, 0),
        (3, 3),
        0,
        &glyph,
        Rgb8::new(255, 255, 255),
        false,
    );
    assert_eq!(actual, expected);
    assert_eq!(actual.pixel(0, 0), Some(Rgb8::new(255, 255, 255)));
    assert_eq!(
        actual.pixel(1, 0),
        Some(patterned_surface(3, 3).pixel(1, 0).unwrap())
    );
    assert_eq!(actual.pixel(0, 1), Some(Rgb8::new(255, 255, 255)));
    assert_eq!(
        actual.pixel(1, 1),
        Some(patterned_surface(3, 3).pixel(1, 1).unwrap())
    );
}
