// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(feature = "kernel")]

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{
    CellMetrics, CursorBlink, KernelView, RenderOptions, Rgb8, SoftwareRenderer, Surface, Theme,
};

fn render_with(options: RenderOptions, phase: f32) -> (Terminal, Surface) {
    let terminal = Terminal::new(TerminalConfig::new(1, 1));
    let view = KernelView::from_terminal(&terminal);
    let surface = SoftwareRenderer::with_options(CellMetrics::default(), options)
        .render_frame_animated(&view, Theme::default(), &[], phase)
        .expect("render");
    (terminal, surface)
}

fn inverted(terminal: &Terminal, pixel: Option<Rgb8>) -> bool {
    let bg = terminal.screen().default_bg();
    pixel == Some(Rgb8::new(u8::MAX - bg.r, u8::MAX - bg.g, u8::MAX - bg.b))
}

#[test]
fn default_compress_cursor_is_full_at_zero_and_small_at_half() {
    let (terminal, full) = render_with(RenderOptions::default(), 0.0);
    assert!(inverted(&terminal, full.pixel(0, 0)));
    assert!(inverted(&terminal, full.pixel(7, 15)));

    let (terminal, small) = render_with(RenderOptions::default(), 0.5);
    let bg = terminal.screen().default_bg();
    assert_eq!(small.pixel(0, 0), Some(bg));
    assert_eq!(small.pixel(7, 15), Some(bg));
    assert!(inverted(&terminal, small.pixel(4, 8)));
    assert!(inverted(&terminal, small.pixel(3, 7)));
}

#[test]
fn steady_and_blink_styles_override_phase() {
    let steady = RenderOptions {
        cursor_blink: CursorBlink::Steady,
        ..RenderOptions::default()
    };
    let (terminal, surface) = render_with(steady, 0.5);
    assert!(inverted(&terminal, surface.pixel(0, 0)));
    assert!(inverted(&terminal, surface.pixel(7, 15)));

    let blink = RenderOptions {
        cursor_blink: CursorBlink::Blink,
        ..RenderOptions::default()
    };
    let (terminal, visible) = render_with(blink, 0.2);
    assert!(inverted(&terminal, visible.pixel(0, 0)));
    let (terminal, hidden) = render_with(blink, 0.7);
    let bg = terminal.screen().default_bg();
    assert_eq!(hidden.pixel(0, 0), Some(bg));
    assert_eq!(hidden.pixel(7, 15), Some(bg));
}

#[test]
fn expand_starts_small_and_reaches_full_at_half() {
    let expand = RenderOptions {
        cursor_blink: CursorBlink::Expand,
        ..RenderOptions::default()
    };
    let (terminal, small) = render_with(expand, 0.0);
    let bg = terminal.screen().default_bg();
    assert_eq!(small.pixel(0, 0), Some(bg));
    assert!(inverted(&terminal, small.pixel(4, 8)));
    let (terminal, full) = render_with(expand, 0.5);
    assert!(inverted(&terminal, full.pixel(0, 0)));
    assert!(inverted(&terminal, full.pixel(7, 15)));
}
