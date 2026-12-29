// SPDX-License-Identifier: GPL-3.0-or-later

//! Fake-view scrolled viewport tests independent of `corvnox-kernel`.

use corvnox_render::{
    Attrs, CellExtent, CellMetrics, CellPos, CellView, ColorSpec, CursorView, FrameView, Renderer,
    Rgb8, SoftwareRenderer, Surface, Theme,
};

const BACKGROUND: Rgb8 = Rgb8::new(10, 20, 30);
const FOREGROUND: Rgb8 = Rgb8::new(230, 220, 210);
const PALETTE_1: Rgb8 = Rgb8::new(1, 2, 3);
const PALETTE_2: Rgb8 = Rgb8::new(40, 50, 60);

#[derive(Clone, Copy)]
struct TestCell {
    attrs: Attrs,
    extent: CellExtent,
    text: Option<&'static str>,
}

impl Default for TestCell {
    fn default() -> Self {
        Self {
            attrs: Attrs::default(),
            extent: CellExtent::Narrow,
            text: None,
        }
    }
}

struct ScrolledView {
    cols: usize,
    rows: usize,
    active: Vec<TestCell>,
    history: Vec<TestCell>,
    offset: usize,
    cursor: CursorView,
}

impl ScrolledView {
    fn new(cols: usize, rows: usize, history_rows: usize) -> Self {
        Self {
            cols,
            rows,
            active: vec![TestCell::default(); cols * rows],
            history: vec![TestCell::default(); cols * history_rows],
            offset: 0,
            cursor: CursorView::new(CellPos::new(0, 0), 0, Rgb8::new(255, 255, 255), false),
        }
    }

    fn set_active(&mut self, row: usize, col: usize, cell: TestCell) {
        self.active[row * self.cols + col] = cell;
    }

    fn set_history(&mut self, row: usize, col: usize, cell: TestCell) {
        self.history[row * self.cols + col] = cell;
    }

    fn text_cell(text: &'static str, extent: CellExtent, attrs: Attrs) -> TestCell {
        TestCell {
            attrs,
            extent,
            text: Some(text),
        }
    }

    fn narrow(text: &'static str) -> TestCell {
        Self::text_cell(text, CellExtent::Narrow, Attrs::default())
    }
}

impl FrameView for ScrolledView {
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
        let cell = &self.active[row * self.cols + col];
        Some(CellView::new(cell.attrs, cell.extent, cell.text))
    }

    fn scroll_offset(&self) -> usize {
        self.offset
    }

    fn scrollback_len(&self) -> usize {
        self.history.len() / self.cols
    }

    fn scrollback_cell(&self, row: usize, col: usize) -> Option<CellView<'_>> {
        let history_rows = self.scrollback_len();
        if row >= history_rows || col >= self.cols {
            return None;
        }
        let cell = &self.history[row * self.cols + col];
        Some(CellView::new(cell.attrs, cell.extent, cell.text))
    }

    fn default_fg(&self) -> Rgb8 {
        FOREGROUND
    }

    fn default_bg(&self) -> Rgb8 {
        BACKGROUND
    }

    fn palette_color(&self, index: u8) -> Rgb8 {
        match index {
            1 => PALETTE_1,
            2 => PALETTE_2,
            _ => Rgb8::default(),
        }
    }

    fn cursor(&self) -> CursorView {
        self.cursor
    }
}

fn render(view: &ScrolledView) -> Surface {
    let renderer: &dyn Renderer = &SoftwareRenderer::new(CellMetrics::default());
    renderer
        .render_frame(view, Theme::default(), &[])
        .expect("render")
}

fn count_foreground(surface: &Surface, y0: u32, y1: u32) -> usize {
    let mut count = 0_usize;
    for y in y0..y1 {
        for x in 0..surface.width() {
            if surface.pixel(x, y) == Some(FOREGROUND) {
                count += 1;
            }
        }
    }
    count
}

fn count_color(surface: &Surface, x0: u32, x1: u32, y0: u32, y1: u32, color: Rgb8) -> usize {
    let mut count = 0_usize;
    for y in y0..y1 {
        for x in x0..x1 {
            if surface.pixel(x, y) == Some(color) {
                count += 1;
            }
        }
    }
    count
}

#[test]
fn fake_scrolled_view_maps_history_above_active_and_hides_cursor() {
    let mut view = ScrolledView::new(3, 3, 2);
    view.set_history(0, 0, ScrolledView::narrow("o"));
    view.set_history(1, 0, ScrolledView::narrow("H"));
    view.set_history(1, 1, ScrolledView::narrow("i"));
    view.set_history(
        1,
        2,
        TestCell {
            attrs: Attrs {
                bg: ColorSpec::Indexed(2),
                ..Attrs::default()
            },
            ..TestCell::default()
        },
    );
    view.set_active(0, 0, ScrolledView::narrow("A"));
    view.cursor = CursorView::new(CellPos::new(1, 0), 0, Rgb8::new(255, 255, 255), true);

    view.offset = 1;
    let scrolled = render(&view);
    assert_eq!(scrolled.pixel(16, 15), Some(PALETTE_2));
    assert!(count_foreground(&scrolled, 0, 16) > 0);
    assert!(count_foreground(&scrolled, 16, 32) > 0);
    assert_eq!(count_foreground(&scrolled, 32, 48), 0);
    assert_eq!(scrolled.pixel(0, 32), Some(BACKGROUND));

    let saved_cursor = view.cursor;
    view.cursor = CursorView::new(CellPos::new(1, 0), 0, Rgb8::new(255, 255, 255), false);
    assert_eq!(scrolled, render(&view));
    view.cursor = saved_cursor;

    view.offset = 0;
    let active = render(&view);
    let inverted = Rgb8::new(255 - BACKGROUND.r, 255 - BACKGROUND.g, 255 - BACKGROUND.b);
    assert_eq!(active.pixel(0, 16), Some(inverted));
    assert_ne!(active, scrolled);

    view.offset = 99;
    let clamped = render(&view);
    view.offset = 2;
    assert_eq!(clamped, render(&view));
}

#[test]
fn fake_scrolled_view_renders_wide_styled_history_cells() {
    let mut view = ScrolledView::new(4, 2, 1);
    let wide = Attrs {
        bg: ColorSpec::Indexed(2),
        ..Attrs::default()
    };
    view.set_history(0, 0, ScrolledView::text_cell("中", CellExtent::Wide, wide));
    view.set_history(
        0,
        1,
        TestCell {
            attrs: wide,
            extent: CellExtent::Continuation,
            ..TestCell::default()
        },
    );
    let styled = Attrs {
        fg: ColorSpec::Indexed(1),
        bg: ColorSpec::Indexed(2),
        ..Attrs::default()
    };
    view.set_history(
        0,
        2,
        ScrolledView::text_cell("X", CellExtent::Narrow, styled),
    );
    view.set_active(0, 0, ScrolledView::narrow("Z"));
    view.offset = 1;

    let surface = render(&view);
    assert!(count_color(&surface, 0, 8, 0, 16, PALETTE_2) > 0);
    assert!(count_color(&surface, 8, 16, 0, 16, PALETTE_2) > 0);
    assert!(count_color(&surface, 16, 24, 0, 16, PALETTE_2) > 0);
    assert!(count_color(&surface, 0, 16, 0, 16, FOREGROUND) > 0);
    assert!(count_color(&surface, 16, 24, 0, 16, PALETTE_1) > 0);
    assert_eq!(surface.pixel(24, 15), Some(BACKGROUND));
    assert!(count_foreground(&surface, 16, 32) > 0);
}
