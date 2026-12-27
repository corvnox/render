// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame contract tests using a fake view, independent of `corvnox-kernel`.

use corvnox_render::{
    AttrFlags, Attrs, CellExtent, CellMetrics, CellPos, CellView, ColorSpec, CursorView, FrameView,
    GlyphBitmap, GlyphMetrics, GlyphSource, ImageLayer, Renderer, Rgb8, SoftwareRenderer, Theme,
};

const BACKGROUND: Rgb8 = Rgb8::new(10, 20, 30);
const FOREGROUND: Rgb8 = Rgb8::new(230, 220, 210);
const PALETTE_1: Rgb8 = Rgb8::new(1, 2, 3);
const PALETTE_2: Rgb8 = Rgb8::new(40, 50, 60);

struct FakeCell {
    attrs: Attrs,
    extent: CellExtent,
    text: Option<String>,
}

struct FakeView {
    cols: usize,
    rows: usize,
    cells: Vec<FakeCell>,
    cursor: CursorView,
}

impl FakeView {
    fn new(cols: usize, rows: usize) -> Self {
        Self {
            cols,
            rows,
            cells: (0..cols * rows)
                .map(|_| FakeCell {
                    attrs: Attrs::default(),
                    extent: CellExtent::Narrow,
                    text: None,
                })
                .collect(),
            cursor: CursorView::new(CellPos::new(0, 0), 0, Rgb8::new(255, 255, 255), false),
        }
    }

    fn set(
        &mut self,
        row: usize,
        col: usize,
        attrs: Attrs,
        extent: CellExtent,
        text: Option<&str>,
    ) {
        let cell = &mut self.cells[row * self.cols + col];
        cell.attrs = attrs;
        cell.extent = extent;
        cell.text = text.map(str::to_string);
    }

    fn palette(&self, index: u8) -> Rgb8 {
        match index {
            1 => PALETTE_1,
            2 => PALETTE_2,
            _ => Rgb8::new(0, 0, 0),
        }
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
        let cell = &self.cells[row * self.cols + col];
        Some(CellView::new(cell.attrs, cell.extent, cell.text.as_deref()))
    }

    fn default_fg(&self) -> Rgb8 {
        FOREGROUND
    }

    fn default_bg(&self) -> Rgb8 {
        BACKGROUND
    }

    fn palette_color(&self, index: u8) -> Rgb8 {
        self.palette(index)
    }

    fn cursor(&self) -> CursorView {
        self.cursor
    }
}

struct HugeView;

impl FrameView for HugeView {
    fn cols(&self) -> usize {
        4096
    }

    fn rows(&self) -> usize {
        2048
    }

    fn cell(&self, _row: usize, _col: usize) -> Option<CellView<'_>> {
        None
    }

    fn default_fg(&self) -> Rgb8 {
        FOREGROUND
    }

    fn default_bg(&self) -> Rgb8 {
        BACKGROUND
    }

    fn palette_color(&self, _index: u8) -> Rgb8 {
        Rgb8::default()
    }

    fn cursor(&self) -> CursorView {
        CursorView::new(CellPos::new(0, 0), 0, Rgb8::default(), false)
    }
}

const DOT: [u8; 1] = [255];

struct DotSource {
    metrics: GlyphMetrics,
}

impl GlyphSource for DotSource {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        if cluster == "A" {
            Some(GlyphBitmap::new(1, 1, 0, 0, 4.0, &DOT))
        } else {
            None
        }
    }
}

fn count_non_background(surface: &corvnox_render::Surface, x0: u32, x1: u32) -> usize {
    let mut count = 0_usize;
    for y in 0..surface.height() {
        for x in x0..x1 {
            if surface.pixel(x, y).is_some_and(|pixel| pixel != BACKGROUND) {
                count += 1;
            }
        }
    }
    count
}

#[test]
fn fake_view_renders_backgrounds_glyphs_and_palette_without_kernel() {
    let mut view = FakeView::new(3, 1);
    let indexed = Attrs {
        fg: ColorSpec::Indexed(1),
        bg: ColorSpec::Indexed(2),
        ..Attrs::default()
    };
    view.set(0, 0, indexed, CellExtent::Narrow, Some("A"));
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let surface = renderer.render_view(&view).expect("render view");

    assert_eq!((surface.width(), surface.height()), (24, 16));
    assert_eq!(surface.pixel(0, 0), Some(PALETTE_2));
    assert!(surface.pixels().contains(&PALETTE_1));
    assert_eq!(surface.pixel(8, 0), Some(BACKGROUND));
    assert_eq!(surface.pixel(0, 15), Some(PALETTE_2));
}

#[test]
fn fake_view_honors_wide_continuation_blank_and_attributes() {
    let mut view = FakeView::new(4, 1);
    view.set(0, 0, Attrs::default(), CellExtent::Wide, Some("中"));
    view.set(0, 1, Attrs::default(), CellExtent::Continuation, None);
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let surface = renderer.render_view(&view).expect("render view");
    assert!(count_non_background(&surface, 0, 8) > 0);
    assert!(count_non_background(&surface, 8, 16) > 0);
    assert_eq!(count_non_background(&surface, 16, 32), 0);

    let mut hidden = FakeView::new(1, 1);
    let attrs = Attrs {
        flags: AttrFlags::HIDDEN,
        ..Attrs::default()
    };
    hidden.set(0, 0, attrs, CellExtent::Narrow, Some("A"));
    let surface = renderer.render_view(&hidden).expect("render hidden");
    assert!(surface.pixels().iter().all(|pixel| *pixel == BACKGROUND));
}

#[test]
fn fake_view_cursor_visibility_style_and_color() {
    let mut view = FakeView::new(2, 1);
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let hidden = renderer.render_view(&view).expect("hidden cursor");
    assert!(hidden.pixels().iter().all(|pixel| *pixel == BACKGROUND));

    view.cursor = CursorView::new(CellPos::new(0, 1), 0, Rgb8::new(255, 255, 255), true);
    let block = renderer.render_view(&view).expect("block cursor");
    let inverted = Rgb8::new(255 - BACKGROUND.r, 255 - BACKGROUND.g, 255 - BACKGROUND.b);
    assert_eq!(block.pixel(8, 0), Some(inverted));
    assert_eq!(block.pixel(0, 0), Some(BACKGROUND));

    let cursor_color = Rgb8::new(7, 8, 9);
    view.cursor = CursorView::new(CellPos::new(0, 0), 4, cursor_color, true);
    let underline = renderer.render_view(&view).expect("underline cursor");
    assert_eq!(underline.pixel(0, 14), Some(cursor_color));
    assert_eq!(underline.pixel(0, 0), Some(BACKGROUND));
}

#[test]
fn renderer_trait_is_object_safe_and_matches_inherent_methods() {
    let mut view = FakeView::new(2, 1);
    view.set(0, 0, Attrs::default(), CellExtent::Narrow, Some("A"));
    let theme = Theme {
        background: Some(Rgb8::new(0, 0, 0)),
        foreground: Some(Rgb8::new(255, 255, 255)),
        cursor: None,
    };
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let inherent = renderer
        .render_frame(&view, theme, &[])
        .expect("inherent frame");
    let object: &dyn Renderer = &renderer;
    let dynamic = object.render_frame(&view, theme, &[]).expect("trait frame");
    assert_eq!(inherent, dynamic);

    let mut source = DotSource {
        metrics: GlyphMetrics::new(4, 4, 2),
    };
    let glyph_frame = object
        .render_frame_with_glyphs(&view, theme, &mut source, &[])
        .expect("trait glyph frame");
    assert_eq!((glyph_frame.width(), glyph_frame.height()), (8, 4));
    assert_eq!(glyph_frame.pixel(0, 2), Some(Rgb8::new(255, 255, 255)));
}

#[test]
fn fake_view_accepts_theme_and_image_layers() {
    let mut view = FakeView::new(1, 1);
    view.set(0, 0, Attrs::default(), CellExtent::Narrow, Some("A"));
    let theme = Theme {
        background: Some(Rgb8::new(0, 0, 0)),
        foreground: Some(Rgb8::new(255, 255, 255)),
        cursor: None,
    };
    let pixels = [255, 0, 0, 255];
    let layer = ImageLayer::new(&pixels, 1, 1, 0, 0, 4, 4);
    let surface = SoftwareRenderer::new(CellMetrics::default())
        .render_frame(&view, theme, &[layer])
        .expect("render with image");
    assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(255, 0, 0)));
    assert!(surface.pixels().contains(&Rgb8::new(255, 255, 255)));
    assert_eq!(surface.pixel(4, 0), Some(Rgb8::new(0, 0, 0)));
}

#[test]
fn fake_view_too_large_returns_error() {
    let renderer = SoftwareRenderer::new(CellMetrics::default());
    assert_eq!(
        renderer
            .render_view(&HugeView)
            .map(|surface| (surface.width(), surface.height())),
        Err(corvnox_render::RenderError::TooLarge)
    );
}
