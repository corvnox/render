// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(feature = "kernel")]

use std::collections::HashMap;

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{
    CellMetrics, GlyphBitmap, GlyphMetrics, GlyphSource, Rgb8, SoftwareRenderer, Surface, Theme,
};

fn alpha_at(surface: &Surface, x: u32, y: u32) -> u8 {
    let index = ((y * surface.width() + x) * 4 + 3) as usize;
    surface.rgba()[index]
}

struct OwnedGlyph {
    width: u32,
    height: u32,
    left: i32,
    top: i32,
    advance: f32,
    coverage: Vec<u8>,
}
struct MockSource {
    metrics: GlyphMetrics,
    glyphs: HashMap<String, OwnedGlyph>,
}
impl MockSource {
    fn new(metrics: GlyphMetrics) -> Self {
        Self {
            metrics,
            glyphs: HashMap::new(),
        }
    }

    fn insert(&mut self, cluster: &str, glyph: OwnedGlyph) {
        self.glyphs.insert(cluster.to_string(), glyph);
    }
}
impl GlyphSource for MockSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        let glyph = self.glyphs.get(cluster)?;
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

fn hidden_terminal(cols: usize, rows: usize) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(b"\x1b[?25l");
    terminal
}

fn contrast_theme() -> Theme {
    Theme {
        background: Some(Rgb8::new(0, 0, 0)),
        foreground: Some(Rgb8::new(255, 255, 255)),
        cursor: None,
    }
}

#[test]
fn glyph_placement_and_coverage_follow_baseline_offsets() {
    let metrics = GlyphMetrics::new(4, 4, 3).with_baseline(3);
    let mut source = MockSource::new(metrics);
    source.insert(
        "A",
        OwnedGlyph {
            width: 2,
            height: 2,
            left: 1,
            top: -2,
            advance: 4.0,
            coverage: vec![255, 128, 0, 255],
        },
    );
    let mut terminal = hidden_terminal(2, 1);
    terminal.feed(b"A");
    let renderer = SoftwareRenderer::new(CellMetrics::new(8, 16, 1).expect("metrics"));
    let surface = renderer
        .render_with_glyphs(&terminal, contrast_theme(), &mut source)
        .expect("render");
    assert_eq!((surface.width(), surface.height()), (10, 6));
    let background = Rgb8::new(0, 0, 0);
    let foreground = Rgb8::new(255, 255, 255);
    assert_eq!(surface.pixel(2, 2), Some(foreground), "full coverage pixel");
    assert_eq!(alpha_at(&surface, 2, 2), 255);
    assert_eq!(surface.pixel(3, 2), Some(foreground));
    assert_eq!(alpha_at(&surface, 3, 2), 128);
    assert_eq!(surface.pixel(2, 3), Some(background), "zero coverage pixel");
    assert_eq!(alpha_at(&surface, 2, 3), 0);
    assert_eq!(surface.pixel(3, 3), Some(foreground));
    assert_eq!(alpha_at(&surface, 3, 3), 255);
    assert_eq!(surface.pixel(2, 1), Some(background));
    assert_eq!(surface.pixel(5, 2), Some(background), "next cell untouched");
}

#[test]
fn glyph_is_clipped_to_its_cell_and_negative_offsets() {
    let metrics = GlyphMetrics::new(4, 4, 2).with_baseline(2);
    let mut source = MockSource::new(metrics);
    source.insert(
        "N",
        OwnedGlyph {
            width: 3,
            height: 3,
            left: -2,
            top: -3,
            advance: 4.0,
            coverage: vec![255; 9],
        },
    );
    let mut terminal = hidden_terminal(1, 1);
    terminal.feed(b"N");
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_with_glyphs(&terminal, contrast_theme(), &mut source)
        .expect("render");
    assert_eq!((surface.width(), surface.height()), (4, 4));
    let foreground = Rgb8::new(255, 255, 255);
    let background = Rgb8::new(0, 0, 0);
    // Bitmap origin is (-2, -1) with size 3x3: only column 0, rows 0..2 are visible.
    assert_eq!(surface.pixel(0, 0), Some(foreground));
    assert_eq!(surface.pixel(0, 1), Some(foreground));
    assert_eq!(surface.pixel(0, 2), Some(background));
    assert_eq!(surface.pixel(1, 0), Some(background));
    assert_eq!(surface.pixel(3, 1), Some(background));
}

#[test]
fn bold_applies_a_single_max_coverage_double_strike() {
    let metrics = GlyphMetrics::new(4, 2, 2);
    let mut source = MockSource::new(metrics);
    source.insert(
        "X",
        OwnedGlyph {
            width: 2,
            height: 1,
            left: 0,
            top: -1,
            advance: 4.0,
            coverage: vec![100, 200],
        },
    );
    let mut normal = hidden_terminal(1, 1);
    normal.feed(b"X");
    let mut bold = hidden_terminal(1, 1);
    bold.feed(b"\x1b[1mX");
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let normal_surface = renderer
        .render_with_glyphs(&normal, contrast_theme(), &mut source)
        .expect("render");
    let foreground = Rgb8::new(255, 255, 255);
    assert_eq!(normal_surface.pixel(0, 1), Some(foreground));
    assert_eq!(alpha_at(&normal_surface, 0, 1), 100);
    assert_eq!(normal_surface.pixel(1, 1), Some(foreground));
    assert_eq!(alpha_at(&normal_surface, 1, 1), 200);
    assert_eq!(normal_surface.pixel(2, 1), Some(Rgb8::new(0, 0, 0)));
    assert_eq!(alpha_at(&normal_surface, 2, 1), 0);

    let bold_surface = renderer
        .render_with_glyphs(&bold, contrast_theme(), &mut source)
        .expect("render");
    assert_eq!(bold_surface.pixel(0, 1), Some(foreground));
    assert_eq!(alpha_at(&bold_surface, 0, 1), 100);
    assert_eq!(bold_surface.pixel(1, 1), Some(foreground));
    assert_eq!(alpha_at(&bold_surface, 1, 1), 200);
    assert_eq!(
        bold_surface.pixel(2, 1),
        Some(foreground),
        "shifted strike uses the left neighbour's coverage once"
    );
    assert_eq!(alpha_at(&bold_surface, 2, 1), 200);
    assert_eq!(bold_surface.pixel(3, 1), Some(Rgb8::new(0, 0, 0)));
    assert_eq!(alpha_at(&bold_surface, 3, 1), 0);
}
#[test]
fn wide_glyph_spans_two_cells_and_overhangs_horizontally() {
    let metrics = GlyphMetrics::new(4, 2, 2);
    let mut source = MockSource::new(metrics);
    source.insert(
        "中",
        OwnedGlyph {
            width: 12,
            height: 2,
            left: 0,
            top: -2,
            advance: 8.0,
            coverage: vec![255; 24],
        },
    );
    let mut terminal = hidden_terminal(4, 1);
    terminal.feed_str("中");
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_with_glyphs(&terminal, contrast_theme(), &mut source)
        .expect("render");
    let foreground = Rgb8::new(255, 255, 255);
    let background = Rgb8::new(0, 0, 0);
    for y in 0..2 {
        for x in 0..8 {
            assert_eq!(surface.pixel(x, y), Some(foreground), "cell pixel {x},{y}");
        }
        for x in 8..12 {
            assert_eq!(surface.pixel(x, y), Some(foreground), "overhang {x},{y}");
        }
        for x in 12..16 {
            assert_eq!(surface.pixel(x, y), Some(background), "outside {x},{y}");
        }
    }
}
