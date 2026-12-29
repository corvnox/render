// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_render::{
    Attrs, CellExtent, CellMetrics, CellPos, CellView, CursorView, FrameView, GlyphBitmap,
    GlyphMetrics, GlyphSource, RenderOptions, Rgb8, SoftwareRenderer, Surface, Theme,
};

const BACKGROUND: Rgb8 = Rgb8::new(10, 20, 30);
const FOREGROUND: Rgb8 = Rgb8::new(230, 220, 210);
const FULL: [u8; 1] = [255];

struct FakeView {
    cols: usize,
    rows: usize,
    cells: Vec<&'static str>,
}

impl FakeView {
    fn new(cols: usize, rows: usize) -> Self {
        Self {
            cols,
            rows,
            cells: vec![""; cols * rows],
        }
    }

    fn set(&mut self, row: usize, col: usize, text: &'static str) {
        self.cells[row * self.cols + col] = text;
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
        let text = self.cells[row * self.cols + col];
        let text = if text.is_empty() { None } else { Some(text) };
        Some(CellView::new(Attrs::default(), CellExtent::Narrow, text))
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
        CursorView::new(CellPos::new(0, 0), 0, Rgb8::new(255, 255, 255), false)
    }
}

fn alpha_at(surface: &Surface, x: u32, y: u32) -> u8 {
    let index = ((y * surface.width() + x) * 4 + 3) as usize;
    surface.rgba()[index]
}

fn lit_count(surface: &Surface, x0: u32, x1: u32, y0: u32, y1: u32) -> usize {
    let mut count = 0_usize;
    for y in y0..y1 {
        for x in x0..x1 {
            if surface.pixel(x, y) == Some(FOREGROUND) {
                count += 1;
            }
        }
    }
    count
}

fn render_text(text: &'static str, metrics: CellMetrics, options: RenderOptions) -> Surface {
    let mut view = FakeView::new(1, 1);
    view.set(0, 0, text);
    SoftwareRenderer::with_options(metrics, options)
        .render_view(&view)
        .expect("render")
}

#[test]
fn render_options_defaults_and_renderer_accessors() {
    let defaults = RenderOptions::default();
    assert!(defaults.box_drawing);
    assert!(defaults.block_elements);
    assert!(defaults.braille);
    let metrics = CellMetrics::default();
    let mut renderer = SoftwareRenderer::new(metrics);
    assert_eq!(renderer.options(), defaults);
    assert!(!defaults.prefer_font);
    let custom = RenderOptions {
        box_drawing: false,
        ..RenderOptions::default()
    };
    let configured = SoftwareRenderer::with_options(metrics, custom);
    assert_eq!(configured.options(), custom);
    renderer.set_options(custom);
    assert_eq!(renderer.options(), custom);
}

#[test]
fn full_block_fills_cell_at_multiple_sizes() {
    let defaults = RenderOptions::default();
    for metrics in [
        CellMetrics::new(6, 10, 0).expect("metrics"),
        CellMetrics::new(8, 16, 0).expect("metrics"),
        CellMetrics::new(13, 21, 2).expect("metrics"),
    ] {
        let surface = render_text("\u{2588}", metrics, defaults);
        let pad = metrics.padding();
        assert_eq!(
            (surface.width(), surface.height()),
            (
                metrics.cell_width() + pad * 2,
                metrics.cell_height() + pad * 2
            )
        );
        if pad > 0 {
            assert_eq!(surface.pixel(0, 0), Some(BACKGROUND));
            assert_eq!(alpha_at(&surface, 0, 0), 0);
        }
        for y in 0..metrics.cell_height() {
            for x in 0..metrics.cell_width() {
                let px = pad + x;
                let py = pad + y;
                assert_eq!(surface.pixel(px, py), Some(FOREGROUND));
                assert_eq!(alpha_at(&surface, px, py), 255);
            }
        }
    }
}

#[test]
fn box_drawing_reaches_cell_edges_and_connects() {
    let defaults = RenderOptions::default();
    let metrics = CellMetrics::default();

    let horizontal = render_text("\u{2500}", metrics, defaults);
    let row = (0..16)
        .find(|&y| horizontal.pixel(0, y) == Some(FOREGROUND))
        .expect("horizontal arm starts at left edge");
    for x in 0..8 {
        assert_eq!(horizontal.pixel(x, row), Some(FOREGROUND));
        assert_eq!(alpha_at(&horizontal, x, row), 255);
    }
    assert_eq!(horizontal.pixel(7, row), Some(FOREGROUND));

    let vertical = render_text("\u{2502}", metrics, defaults);
    let col = (0..8)
        .find(|&x| vertical.pixel(x, 0) == Some(FOREGROUND))
        .expect("vertical arm starts at top edge");
    for y in 0..16 {
        assert_eq!(vertical.pixel(col, y), Some(FOREGROUND));
    }

    let corner = render_text("\u{250C}", metrics, defaults);
    assert!((0..16).any(|y| corner.pixel(7, y) == Some(FOREGROUND)));
    assert!((0..8).any(|x| corner.pixel(x, 15) == Some(FOREGROUND)));

    let arc = render_text("\u{256D}", metrics, defaults);
    assert!((0..16).any(|y| arc.pixel(7, y) == Some(FOREGROUND)));
    assert!((0..8).any(|x| arc.pixel(x, 15) == Some(FOREGROUND)));

    let double = render_text("\u{2550}", metrics, defaults);
    let double_rows = (0..16)
        .filter(|&y| {
            double.pixel(0, y) == Some(FOREGROUND) && double.pixel(7, y) == Some(FOREGROUND)
        })
        .count();
    assert_eq!(double_rows, 4);

    let mut chain = FakeView::new(2, 1);
    chain.set(0, 0, "\u{2500}");
    chain.set(0, 1, "\u{2500}");
    let surface = SoftwareRenderer::new(metrics)
        .render_view(&chain)
        .expect("render");
    let row = (0..16)
        .find(|&y| surface.pixel(0, y) == Some(FOREGROUND))
        .expect("chained row");
    for x in 0..16 {
        assert_eq!(surface.pixel(x, row), Some(FOREGROUND), "x={x}");
    }
}

#[test]
fn braille_lights_exact_dots() {
    let defaults = RenderOptions::default();
    let metrics = CellMetrics::default();

    let empty = render_text("\u{2800}", metrics, defaults);
    assert_eq!(lit_count(&empty, 0, 8, 0, 16), 0);
    assert_eq!(alpha_at(&empty, 1, 1), 0);

    let dot_one = render_text("\u{2801}", metrics, defaults);
    assert_eq!(lit_count(&dot_one, 0, 8, 0, 16), 4);
    assert_eq!(lit_count(&dot_one, 0, 4, 0, 4), 4);
    assert_eq!(dot_one.pixel(1, 1), Some(FOREGROUND));
    assert_eq!(alpha_at(&dot_one, 1, 1), 255);
    assert_eq!(dot_one.pixel(4, 1), Some(BACKGROUND));
    assert_eq!(dot_one.pixel(1, 4), Some(BACKGROUND));

    let all = render_text("\u{28FF}", metrics, defaults);
    for y in [1, 5, 9, 13] {
        for x in [1, 5] {
            assert_eq!(all.pixel(x, y), Some(FOREGROUND), "dot at {x},{y}");
            assert_eq!(alpha_at(&all, x, y), 255);
        }
    }
    assert_eq!(lit_count(&all, 0, 8, 0, 16), 32);
}

struct PixelSource {
    metrics: GlyphMetrics,
    seen: usize,
}

impl GlyphSource for PixelSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, _cluster: &str) -> Option<GlyphBitmap<'_>> {
        self.seen += 1;
        Some(GlyphBitmap::new(1, 1, 0, 0, 8.0, &FULL))
    }
}

#[test]
fn disabled_options_use_glyph_source_or_fallback() {
    let mut view = FakeView::new(1, 1);
    view.set(0, 0, "\u{2588}");
    let metrics = CellMetrics::default();
    let off = RenderOptions {
        prefer_font: true,
        box_drawing: false,
        block_elements: false,
        braille: false,
    };

    let enabled = SoftwareRenderer::new(metrics)
        .render_view(&view)
        .expect("enabled");
    assert_eq!(lit_count(&enabled, 0, 8, 0, 16), 128);

    let denied_metrics = GlyphMetrics::new(8, 16, 0);
    let mut font_first_source = PixelSource {
        metrics: denied_metrics,
        seen: 0,
    };
    let font_first = RenderOptions {
        prefer_font: true,
        ..RenderOptions::default()
    };
    let from_font = SoftwareRenderer::with_options(metrics, font_first)
        .render_frame_with_glyphs(&view, Theme::default(), &mut font_first_source, &[])
        .expect("font render");
    assert_eq!(font_first_source.seen, 1);
    assert_eq!(from_font.pixel(0, 0), Some(FOREGROUND));
    assert_eq!(from_font.pixel(1, 0), Some(BACKGROUND));

    let forced = RenderOptions {
        prefer_font: false,
        ..RenderOptions::default()
    };
    let mut enabled_source = PixelSource {
        metrics: denied_metrics,
        seen: 0,
    };
    let sprited = SoftwareRenderer::with_options(metrics, forced)
        .render_frame_with_glyphs(&view, Theme::default(), &mut enabled_source, &[])
        .expect("sprite render");
    assert_eq!(enabled_source.seen, 0);
    assert_eq!(sprited.pixel(1, 0), Some(FOREGROUND));

    let mut source = PixelSource {
        metrics: denied_metrics,
        seen: 0,
    };
    let from_source = SoftwareRenderer::with_options(metrics, off)
        .render_frame_with_glyphs(&view, Theme::default(), &mut source, &[])
        .expect("source render");
    assert_eq!(source.seen, 1);
    assert_eq!(from_source.pixel(0, 0), Some(FOREGROUND));
    assert_eq!(from_source.pixel(1, 0), Some(BACKGROUND));

    let fallback = render_text("\u{2588}", metrics, off);
    let lit = lit_count(&fallback, 0, 8, 0, 16);
    assert!(
        lit > 0 && lit < 128,
        "fallback replacement is not full block"
    );

    let braille_off = render_text("\u{2800}", metrics, off);
    assert!(lit_count(&braille_off, 0, 8, 0, 16) > 0);
}
