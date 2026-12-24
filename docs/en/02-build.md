# Build and test

## Toolchain and edition

- Toolchain `1.100.0` pinned in `rust-toolchain.toml` (`rustfmt`, `clippy`,
  minimal profile).
- Edition 2024; MSRV `rust-version = "1.100"`.
- Lints: `unsafe_code = "forbid"`, `clippy::all = "warn"` in `Cargo.toml`;
  `src/lib.rs` also carries `#![no_std]`, `#![forbid(unsafe_code)]`, and
  `#![warn(missing_docs)]`.
- No crates.io packages. Git dependencies:
  `corvnox-kernel = { git = "https://github.com/corvnox/kernel" }` and
  `corvnox-types = { git = "https://github.com/corvnox/libs" }`.
- `Cargo.lock` is committed at the repository root and pins the git revisions.

## Layout

- `src/` follows RFMT: responsibility folders `surface/`, `font/`, `style/`,
  `software/`; `mod.rs` files are wiring only; source files stay under 200 lines.
- `tests/` holds five integration files: `surface_and_ppm.rs`,
  `render_contract.rs`, `render_text.rs`, `render_wide.rs`, `render_cursor.rs`.
- `docs/` holds bilingual EN/ES docs plus `docs/README.md`.

## Commands

From the repository root:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## CI

`.github/workflows/ci.yml` runs on pushes to `main` and pull requests with
`contents: read` on `ubuntu-latest`. It installs Rust 1.100.0 with `rustfmt` and
`clippy`, then runs format check, clippy `-D warnings`, and `cargo test
--workspace`. Checkout and toolchain actions are pinned to commit SHAs, mirroring
the `libs/` workflow.

`deny.toml` mirrors `libs/deny.toml`: allows only `GPL-3.0-or-later`, ignores
private workspace crates, denies duplicate versions and yanked advisories.

## Tests

Integration tests import through `corvnox_render` (plus `corvnox_kernel` and
`corvnox_types` for setup). They cover surface bounds, PPM header/bytes and sink
errors, metric validation, dimensions and resize, the too-large guard, terminal
immutability, blank background and OSC 11, ASCII glyph pixels with a fixed
snapshot hash, SGR/OSC colors, reverse/hidden/dim/bold/underline/strike, wide CJK
fallback and continuation backgrounds, non-ASCII replacement glyphs, and cursor
visibility, position, and styles. Tests use deterministic input and no clocks,
filesystem, or network.

## License headers

Every source and test file starts with
`// SPDX-License-Identifier: GPL-3.0-or-later`. `LICENSE` is the full GNU GPL v3
text; `NOTICE` states the GPL-3.0-or-later grant. Documentation is CC-BY-SA-4.0
unless stated otherwise.
