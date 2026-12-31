// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic glyph rendering throughput benchmark (std::time only).
//!
//! Run with: `cargo run --release --example bench_glyphs -- [frames]`

mod harness;
mod runner;
mod source;

use std::process::ExitCode;

fn main() -> ExitCode {
    runner::run()
}
