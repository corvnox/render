// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic mock glyph source.

use corvnox_render::{GlyphBitmap, GlyphMetrics, GlyphSource};

struct OwnedGlyph {
    width: u32,
    height: u32,
    left: i32,
    top: i32,
    advance: f32,
    coverage: Vec<u8>,
}

pub(crate) struct BenchSource {
    metrics: GlyphMetrics,
    glyphs: Vec<Option<OwnedGlyph>>,
}

impl BenchSource {
    pub(crate) fn new(metrics: GlyphMetrics) -> Self {
        let mut glyphs = Vec::with_capacity(128);
        let (width, height) = (7_u32, 12_u32);
        for code in 0_u32..128 {
            if code == u32::from(b' ') || code < 0x21 {
                glyphs.push(Some(OwnedGlyph {
                    width: 0,
                    height: 0,
                    left: 0,
                    top: 0,
                    advance: f32::from(metrics.cell_width as u16),
                    coverage: Vec::new(),
                }));
                continue;
            }
            let mut coverage = vec![0_u8; (width * height) as usize];
            for y in 0..height {
                for x in 0..width {
                    let mix = x.wrapping_mul(31)
                        ^ y.wrapping_mul(47)
                        ^ code.wrapping_mul(13)
                        ^ (x.wrapping_add(y)).wrapping_mul(7);
                    coverage[(y * width + x) as usize] =
                        if mix % 9 == 0 { 0 } else { (mix % 256) as u8 };
                }
            }
            glyphs.push(Some(OwnedGlyph {
                width,
                height,
                left: 0,
                top: -11,
                advance: f32::from(metrics.cell_width as u16),
                coverage,
            }));
        }
        Self { metrics, glyphs }
    }
}

impl GlyphSource for BenchSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        let ch = cluster.chars().next()?;
        let code = ch as usize;
        if code >= self.glyphs.len() {
            return None;
        }
        let glyph = self.glyphs[code].as_ref()?;
        Some(GlyphBitmap::new(
            glyph.width,
            glyph.height,
            glyph.left,
            glyph.top,
            glyph.advance,
            &glyph.coverage,
        ))
    }
}
