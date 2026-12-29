// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_render::{
    AttrFlags, Attrs, CellExtent, CellMetrics, CellPos, CellView, ColorSpec, CursorView, FrameView,
    GlyphBitmap, GlyphMetrics, GlyphSource, Rgb8, SoftwareRenderer, Surface, Theme,
};

const BACKGROUND: Rgb8 = Rgb8::new(10, 20, 30);
const FOREGROUND: Rgb8 = Rgb8::new(230, 220, 210);

struct FakeView {
    cols: usize,
    rows: usize,
    cells: Vec<(Attrs, CellExtent, Option<&'static str>)>,
    cursor: CursorView,
}

impl FakeView {
    fn new(cols: usize, rows: usize) -> Self {
        Self {
            cols,
            rows,
            cells: vec![(Attrs::default(), CellExtent::Narrow, None); cols * rows],
            cursor: CursorView::new(CellPos::new(0, 0), 0, Rgb8::new(255, 255, 255), false),
        }
    }

    fn set(&mut self, row: usize, col: usize, attrs: Attrs, text: Option<&'static str>) {
        self.cells[row * self.cols + col] = (attrs, CellExtent::Narrow, text);
    }
}

impl FrameView for FakeView {
    fn cols(&self) -> usize {
        self.cols
    }

    fn rows(&self) -> usize {
        self.rows
    }

    fn cell(&self, row: usize, col: usize) -> Option<CellView<'_>> {
        if row >= self.rows || col >= self.cols {
            return None;
        }
        let (attrs, extent, text) = self.cells[row * self.cols + col];
        Some(CellView::new(attrs, extent, text))
    }

    fn default_fg(&self) -> Rgb8 {
        FOREGROUND
    }

    fn default_bg(&self) -> Rgb8 {
        BACKGROUND
    }

    fn palette_color(&self, _index: u8) -> Rgb8 {
        Rgb8::new(0, 0, 0)
    }

    fn cursor(&self) -> CursorView {
        self.cursor
    }
}

fn alpha_at(surface: &Surface, x: u32, y: u32) -> u8 {
    let index = ((y * surface.width() + x) * 4 + 3) as usize;
    surface.rgba()[index]
}

#[test]
fn surface_rgba_is_packed_and_starts_transparent() {
    let mut surface = Surface::new(2, 1, Rgb8::new(1, 2, 3)).expect("surface");
    assert_eq!(surface.rgba(), &[1, 2, 3, 0, 1, 2, 3, 0]);
    assert!(surface.set_pixel(1, 0, Rgb8::new(4, 5, 6)));
    assert_eq!(surface.rgba(), &[1, 2, 3, 0, 4, 5, 6, 255]);
    assert_eq!(surface.pixel(1, 0), Some(Rgb8::new(4, 5, 6)));
}

#[test]
fn default_background_is_transparent_and_explicit_background_is_opaque() {
    let view = FakeView::new(1, 1);
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_view(&view)
        .expect("render");
    assert_eq!(surface.pixel(0, 0), Some(BACKGROUND));
    assert_eq!(surface.rgba().len(), surface.pixels().len() * 4);
    assert_eq!(alpha_at(&surface, 0, 0), 0);

    let mut explicit = FakeView::new(1, 1);
    let attrs = Attrs {
        bg: ColorSpec::Rgb(Rgb8::new(1, 2, 3)),
        ..Attrs::default()
    };
    explicit.set(0, 0, attrs, None);
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_view(&explicit)
        .expect("render");
    assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(1, 2, 3)));
    assert_eq!(alpha_at(&surface, 7, 15), 255);

    let mut reversed = FakeView::new(1, 1);
    let attrs = Attrs {
        flags: AttrFlags::REVERSE,
        ..Attrs::default()
    };
    reversed.set(0, 0, attrs, Some("A"));
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_view(&reversed)
        .expect("render");
    assert_eq!(alpha_at(&surface, 0, 15), 255);
}

struct CoverageSource {
    metrics: GlyphMetrics,
    coverage: [u8; 1],
}

impl GlyphSource for CoverageSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, _cluster: &str) -> Option<GlyphBitmap<'_>> {
        Some(GlyphBitmap::new(1, 1, 0, 0, 4.0, &self.coverage))
    }
}

#[test]
fn glyph_over_transparent_background_sets_alpha_to_coverage() {
    let mut view = FakeView::new(1, 1);
    view.set(0, 0, Attrs::default(), Some("A"));
    for (coverage, expected) in [(0_u8, 0_u8), (128, 128), (255, 255)] {
        let mut source = CoverageSource {
            metrics: GlyphMetrics::new(4, 4, 0),
            coverage: [coverage],
        };
        let surface = SoftwareRenderer::new(CellMetrics::default())
            .render_frame_with_glyphs(&view, Theme::default(), &mut source, &[])
            .expect("render");
        assert_eq!(alpha_at(&surface, 0, 0), expected, "coverage {coverage}");
        if coverage == 0 {
            assert_eq!(surface.pixel(0, 0), Some(BACKGROUND));
        } else {
            assert_eq!(surface.pixel(0, 0), Some(FOREGROUND));
        }
        assert_eq!(alpha_at(&surface, 1, 0), 0);
    }
}

#[test]
fn glyph_over_explicit_background_blends_toward_foreground() {
    let mut view = FakeView::new(1, 1);
    let bg = Rgb8::new(10, 20, 30);
    let attrs = Attrs {
        bg: ColorSpec::Rgb(bg),
        ..Attrs::default()
    };
    view.set(0, 0, attrs, Some("A"));
    let mut source = CoverageSource {
        metrics: GlyphMetrics::new(4, 4, 0),
        coverage: [128],
    };
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_frame_with_glyphs(&view, Theme::default(), &mut source, &[])
        .expect("render");
    let blend =
        |fg: u8, bg: u8| -> u8 { ((u32::from(fg) * 128 + u32::from(bg) * 127 + 127) / 255) as u8 };
    let expected = Rgb8::new(
        blend(FOREGROUND.r, bg.r),
        blend(FOREGROUND.g, bg.g),
        blend(FOREGROUND.b, bg.b),
    );
    assert_eq!(surface.pixel(0, 0), Some(expected));
    assert_eq!(alpha_at(&surface, 0, 0), 255);
}

#[test]
fn cursor_overlay_is_opaque() {
    let mut view = FakeView::new(1, 1);
    view.cursor = CursorView::new(CellPos::new(0, 0), 0, Rgb8::new(255, 255, 255), true);
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_view(&view)
        .expect("render");
    for y in 0..16 {
        for x in 0..8 {
            assert_eq!(alpha_at(&surface, x, y), 255);
        }
    }
}
