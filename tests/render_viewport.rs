// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, GlyphRasterizer, SoftwareRenderer};

#[test]
fn history_viewport_preserves_background_colors() {
    let mut terminal = Terminal::new(TerminalConfig::new(6, 2));
    terminal.feed_str("\x1b[?25l\x1b[41m A\x1b[0m\r\n\x1b[42m B\x1b[0m\r\n\x1b[44m C\x1b[0m");

    let metrics = CellMetrics::DEFAULT;
    let renderer = SoftwareRenderer::new(metrics);
    let live = renderer.render(&terminal).unwrap();
    let history = renderer.render_viewport(&terminal, 1).unwrap();
    let screen = terminal.screen();
    let p = metrics.padding();

    assert_eq!(screen.scrollback_len(), 1);
    assert_eq!(history.pixel(p, p), Some(screen.palette_color(1)));
    assert_eq!(live.pixel(p, p), Some(screen.palette_color(2)));
    assert_eq!(
        history.pixel(p, p + metrics.cell_height()),
        Some(screen.palette_color(2))
    );

    assert_eq!(renderer.render_viewport(&terminal, 0).unwrap(), live);
    assert_eq!(
        renderer.render_viewport(&terminal, usize::MAX).unwrap(),
        history
    );
}

#[test]
fn historical_viewport_does_not_paint_live_cursor() {
    let mut terminal = Terminal::new(TerminalConfig::new(6, 2));
    terminal.feed_str("aa\r\nbb\r\ncc");

    let renderer = SoftwareRenderer::new(CellMetrics::DEFAULT);
    let visible = renderer.render_viewport(&terminal, 1).unwrap();

    terminal.feed_str("\x1b[?25l");

    let hidden = renderer.render_viewport(&terminal, 1).unwrap();

    assert_eq!(visible, hidden);
}

#[derive(Default)]
struct RecordingFont {
    seen: Vec<String>,
}

impl GlyphRasterizer for RecordingFont {
    fn rasterize(&mut self, text: &str, _width: u32, _height: u32, _bold: bool) -> Option<&[u8]> {
        self.seen.push(text.to_owned());
        None
    }
}

#[test]
fn external_font_receives_historical_text() {
    let mut terminal = Terminal::new(TerminalConfig::new(6, 2));
    terminal.feed_str("A\r\nB\r\nC");

    let renderer = SoftwareRenderer::new(CellMetrics::DEFAULT);
    let mut font = RecordingFont::default();

    renderer
        .render_viewport_with_font(&terminal, 1, &mut font)
        .unwrap();

    assert!(font.seen.iter().any(|text| text == "A"));
    assert!(font.seen.iter().any(|text| text == "B"));
    assert!(!font.seen.iter().any(|text| text == "C"));
}
