# corvnox-render

Software renderer for Corvnox Terminal: a pure `no_std + alloc`, `unsafe`-free
library that turns a read-only `corvnox-kernel` terminal view into an in-memory
RGB pixel surface. It includes a built-in 5x7 bitmap ASCII font, a replacement
glyph for non-ASCII clusters, and binary P6 PPM output.

## Layout (RFMT)

- `src/surface/` — `Surface`, bounds-checked pixels, P6 PPM encoding.
- `src/font/` — built-in ASCII glyph table and fallback replacement glyph.
- `src/style/` — palette and attribute resolution.
- `src/software/` — `SoftwareRenderer`: backgrounds, glyphs, decorations, cursor.
- `src/{error,metrics}.rs` — `RenderError` and `CellMetrics`.
- `tests/` — surface/PPM, rendering, colors, wide cells, cursor, contract tests.

Dependencies resolve from git: `corvnox-kernel` (`corvnox/kernel`) and
`corvnox-types` (`corvnox/libs`), pinned in `Cargo.lock`.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Documentation

[`docs/README.md`](docs/README.md):
[English index](docs/en/00-index.md) · [Índice en español](docs/es/00-index.md).

## License

Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0 unless stated
otherwise; code snippets inherit GPL-3.0-or-later.
