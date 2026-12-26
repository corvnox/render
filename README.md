# corvnox-render

Software renderer for Corvnox Terminal: a pure `no_std + alloc`, `unsafe`-free
library that turns a read-only `corvnox-kernel` terminal view into an in-memory
RGB pixel surface. It includes a built-in 5x7 bitmap ASCII font, a replacement
glyph for non-ASCII clusters, and binary P6 PPM output. An external font engine
can supply anti-aliased coverage bitmaps through the `no_std`-friendly
`GlyphSource` contract without adding any dependency to this crate.

## Layout (RFMT)

- `src/surface/` — `Surface`, bounds-checked pixels, P6 PPM encoding.
- `src/font/` — built-in ASCII glyph table, fallback replacement glyph, and the
  public `GlyphSource` / `GlyphBitmap` / `GlyphMetrics` contract.
- `src/style/` — palette and attribute resolution.
- `src/software/` — `SoftwareRenderer`: backgrounds, image overlays, glyphs,
  coverage compositing, decorations, cursor.
- `src/{error,metrics}.rs` — `RenderError` and `CellMetrics`.
- `tests/` — surface/PPM, rendering, colors, wide cells, cursor, image
  overlay, contract tests.

Dependencies resolve from git: `corvnox-kernel` (`corvnox/kernel`) and
`corvnox-types` (`corvnox/libs`), pinned in `Cargo.lock`.

## External glyph sources

`SoftwareRenderer::render` and `render_themed` keep using the built-in bitmap
font unchanged. `SoftwareRenderer::render_with_glyphs(terminal, theme, &mut
source)` takes any type implementing `GlyphSource`, lays out cells from the
source's `GlyphMetrics` (preserving the renderer's padding), and composites
8-bit coverage bitmaps at native size with clipping, synthetic bold, and a
built-in bitmap fallback when `glyph_for` returns `None`.

The `fonts` crate implements `GlyphSource` for `FontEngine`; the dependency
runs from `fonts` to this crate, never the reverse.

## Local image overlays

`SoftwareRenderer::render_themed_with_images` and
`render_with_glyphs_and_images` accept a slice of `ImageLayer` values:
straight-alpha RGBA8 pixel buffers placed at a destination rectangle, clipped to
the surface, scaled with nearest-neighbour sampling, and composited in slice
order after cell backgrounds but beneath glyphs, decorations and the cursor.
Invalid or short layers are ignored. Rendering allocates no per-frame memory
and the existing `render`, `render_themed` and `render_with_glyphs` methods
keep their behavior by delegating with an empty slice.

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
