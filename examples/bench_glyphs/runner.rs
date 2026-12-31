// SPDX-License-Identifier: GPL-3.0-or-later

//! Benchmark orchestration.

use std::env;
use std::process::ExitCode;

use corvnox_render::{CellMetrics, GlyphMetrics, Rgb8, SoftwareRenderer, Theme};

use super::harness::{COLS, ROWS, TRIALS, report, terminal_with, time_frames};
use super::source::BenchSource;

pub(crate) fn run() -> ExitCode {
    let frames = env::args()
        .nth(1)
        .and_then(|arg| arg.parse::<usize>().ok())
        .unwrap_or(200);
    let metrics = GlyphMetrics::new(8, 16, 12);
    let renderer = SoftwareRenderer::new(CellMetrics::new(8, 16, 0).expect("valid metrics"));
    let theme = Theme {
        background: Some(Rgb8::new(16, 18, 24)),
        foreground: Some(Rgb8::new(220, 223, 228)),
        cursor: None,
    };
    let normal_text = "The quick brown fox jumps over the lazy dog 0123456789 !@#$%^&*()";
    let normal = terminal_with(normal_text, false);
    let bold = terminal_with(normal_text, true);

    let mut source = BenchSource::new(metrics);
    // Warm up allocator/cache-independent paths.
    for _ in 0..3 {
        let _ = renderer
            .render_with_glyphs(&normal, theme, &mut source)
            .expect("warmup");
    }

    let mut normal_times = Vec::with_capacity(TRIALS);
    let mut bold_times = Vec::with_capacity(TRIALS);
    for _ in 0..TRIALS {
        normal_times.push(time_frames(&renderer, &normal, &mut source, theme, frames));
        bold_times.push(time_frames(&renderer, &bold, &mut source, theme, frames));
    }
    normal_times.sort();
    bold_times.sort();
    println!(
        "grid: {COLS}x{ROWS} cells, glyph 7x12 from 8x16 cell, {frames} frames/trial, {TRIALS} trials (best / median)"
    );
    report("render_ascii (best)  ", normal_times[0], frames);
    report("render_ascii (median)", normal_times[TRIALS / 2], frames);
    report("render_bold  (best)  ", bold_times[0], frames);
    report("render_bold  (median)", bold_times[TRIALS / 2], frames);
    ExitCode::SUCCESS
}
