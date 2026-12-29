// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic glyph rendering throughput benchmark (std::time only).
//!
//! Run with: `cargo run --release --example bench_glyphs -- [frames]`

use std::env;
use std::hint::black_box;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{
    CellMetrics, GlyphBitmap, GlyphMetrics, GlyphSource, Rgb8, SoftwareRenderer, Theme,
};

const COLS: usize = 80;
const ROWS: usize = 24;
const TRIALS: usize = 5;

struct OwnedGlyph {
    width: u32,
    height: u32,
    left: i32,
    top: i32,
    advance: f32,
    coverage: Vec<u8>,
}

struct BenchSource {
    metrics: GlyphMetrics,
    glyphs: Vec<Option<OwnedGlyph>>,
}

impl BenchSource {
    fn new(metrics: GlyphMetrics) -> Self {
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

fn terminal_with(text: &str, bold: bool) -> Terminal {
    let mut terminal = Terminal::new(TerminalConfig::new(COLS, ROWS));
    terminal.feed(b"\x1b[?25l");
    if bold {
        terminal.feed(b"\x1b[1m");
    }
    for row in 0..ROWS {
        let line = format!("{row:02} {text}");
        terminal.feed_str(&line);
        if row + 1 < ROWS {
            terminal.feed_str("\r\n");
        }
    }
    terminal
}

fn time_frames(
    renderer: &SoftwareRenderer,
    terminal: &Terminal,
    source: &mut BenchSource,
    theme: Theme,
    frames: usize,
) -> Duration {
    let started = Instant::now();
    let mut checksum = 0_usize;
    for _ in 0..frames {
        let surface = renderer
            .render_with_glyphs(terminal, theme, source)
            .expect("render with glyphs");
        checksum = checksum.wrapping_add(surface.pixels().len());
        black_box(surface.pixels().first().copied());
    }
    let elapsed = started.elapsed();
    black_box(checksum);
    elapsed
}

fn report(label: &str, elapsed: Duration, frames: usize) {
    let ms = elapsed.as_secs_f64() * 1e3 / frames as f64;
    let cells = (COLS * ROWS * frames) as f64 / elapsed.as_secs_f64();
    println!("{label}: {ms:.3} ms/frame ({cells:.0} cells/s over {frames} frames)");
}

fn main() -> ExitCode {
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
