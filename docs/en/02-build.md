# Build and test

## Toolchain and edition

- Toolchain `1.100.0` pinned in `rust-toolchain.toml` (`rustfmt`, `clippy`,
  minimal profile).
- Edition 2024; MSRV `rust-version = "1.100"`.
- Lints: `unsafe_code = "forbid"`, `clippy::all = "warn"` in `Cargo.toml`;
  `src/lib.rs` also carries `#![no_std]`, `#![forbid(unsafe_code)]`, and
  `#![warn(missing_docs)]`.
- No crates.io packages. Git dependencies:
  `corvnox-types = { git = "https://github.com/corvnox/libs", package =
  "corvnox-types" }` (always) and `corvnox-kernel = { git =
  "https://github.com/corvnox/kernel", package = "corvnox-kernel" }` (optional,
  behind the default `kernel` feature).
- `Cargo.lock` is committed at the repository root and pins the git revisions.

## Features

- `default = ["kernel"]`; `kernel = ["dep:corvnox-kernel"]`.
- With `kernel`: kernel adapters (`KernelView`, `FrameView` for `Terminal`),
  terminal-facing render methods, and the `bench_glyphs` example
  (`required-features = ["kernel"]`).
- With `--no-default-features`: only `corvnox-types` is compiled; the
  `FrameView` contract, `Renderer` trait, `SoftwareRenderer` view methods, and
  fake-view tests remain available.

## Layout

- `src/` follows RFMT: responsibility folders `frame/`, `surface/` (including
  `blend.rs`, `rows.rs`), `font/`, `style/`, `software/` (including dynamic
  geometry under `sprites/`), plus `options.rs` and `renderer.rs`; `mod.rs`
  files are wiring only; source files stay under 200 lines.
- `tests/` holds integration files: `surface_and_ppm.rs`, `frame_view.rs`,
  `alpha_channel.rs`, `render_sprites.rs`, `scroll_view.rs`, and kernel-gated
  suites (`images.rs`, `render_contract.rs`, `render_cursor.rs`,
  `render_glyph_contract.rs`, `render_glyphs.rs`, `render_text.rs`,
  `render_wide.rs`, `scroll_render.rs`) marked `#![cfg(feature = "kernel")]`.
- `docs/` holds bilingual EN/ES docs plus `docs/README.md`.

## Commands

From the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo check --no-default-features
cargo test --no-default-features
```

## CI

`.github/workflows/ci.yml` runs on pushes to `main` and pull requests with
`contents: read` on `ubuntu-latest`. It installs Rust 1.100.0 with `rustfmt` and
`clippy`, then runs format check, clippy `-D warnings`, default tests, and the
no-default-features check and tests. Checkout and toolchain actions are pinned
to commit SHAs, mirroring the `libs/` workflow.

`deny.toml` mirrors `libs/deny.toml`: allows only `GPL-3.0-or-later`, ignores
private workspace crates, denies duplicate versions and yanked advisories.

## Tests

Integration tests import through `corvnox_render` (plus `corvnox_kernel` and
`corvnox_types` only in kernel-gated suites). They cover surface bounds, PPM
header/bytes and sink errors, metric validation, the fake `FrameView` contract
without the kernel (backgrounds, palette, wide/continuation/blank cells, hidden
attributes, cursor visibility/style/color, theme and image layers, `Renderer`
object safety, too-large guard), dimensions and resize, terminal immutability,
blank background and OSC 11, ASCII glyph pixels with a fixed snapshot hash,
SGR/OSC colors, reverse/hidden/dim/bold/underline/strike, wide CJK fallback and
continuation backgrounds, non-ASCII replacement glyphs, glyph sources, image
overlays, and cursor visibility, position, and styles. `alpha_channel.rs`
covers packed `Surface::rgba()` storage, transparent default backgrounds,
opaque explicit/reverse/cursor pixels, and coverage-alpha glyphs.
`render_sprites.rs` covers `RenderOptions` defaults/accessors, cell-sized box
drawing/block/braille geometry, edge connectivity at multiple cell sizes, and
fallback to `GlyphSource`/bitmap when options are disabled. Tests use
deterministic input and no clocks, filesystem, or network.

## License headers

Every source and test file starts with
`// SPDX-License-Identifier: GPL-3.0-or-later`. `LICENSE` is the full GNU GPL v3
text; `NOTICE` states the GPL-3.0-or-later grant. Documentation is CC-BY-SA-4.0
unless stated otherwise.
