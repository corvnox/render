// SPDX-License-Identifier: GPL-3.0-or-later

//! Exhaustive reference comparison test.

use alloc::vec::Vec;

use corvnox_types::Rgb8;

use super::reference::{patterned_surface, reference_draw_glyph};
use crate::font::GlyphBitmap;
use crate::software::coverage::draw::draw_glyph;

#[test]
fn coverage_draw_matches_reference_for_clipped_ascii_wide_and_bold_cases() {
    let color = Rgb8::new(240, 200, 160);
    let origins = [(0, 0), (1, 2), (5, 3)];
    let spans = [(0, 0), (1, 1), (2, 3), (4, 2), (8, 6)];
    let bounds = [(-3, 1), (-1, 4)];
    let mut checked = 0_usize;
    for origin in origins {
        for span in spans {
            for &(left, top) in &bounds {
                for (glyph_width, glyph_height) in [(0, 0), (1, 1), (2, 3), (3, 2), (4, 4)] {
                    let full = (glyph_width * glyph_height) as usize;
                    for coverage_len in [0, full / 2, full] {
                        let coverage: Vec<u8> = (0..coverage_len)
                            .map(|index| {
                                if index % 5 == 0 {
                                    0
                                } else {
                                    (index * 29 % 251) as u8
                                }
                            })
                            .collect();
                        let glyph = GlyphBitmap::new(
                            glyph_width,
                            glyph_height,
                            left,
                            top,
                            glyph_width as f32,
                            &coverage,
                        );
                        for bold in [false, true] {
                            let mut expected = patterned_surface(8, 6);
                            reference_draw_glyph(
                                &mut expected,
                                origin,
                                span,
                                2,
                                &glyph,
                                color,
                                bold,
                            );
                            let mut actual = patterned_surface(8, 6);
                            draw_glyph(&mut actual, origin, span, 2, &glyph, color, bold);
                            assert_eq!(
                                actual, expected,
                                "origin={origin:?} span={span:?} left={left} top={top} \
                                 glyph={glyph_width}x{glyph_height} cov={coverage_len} \
                                 bold={bold}"
                            );
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(checked, 900);
}
