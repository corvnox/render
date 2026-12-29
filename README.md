# corvnox-render

Software renderer for Corvnox Terminal: a pure `no_std + alloc`, `unsafe`-free
library that turns a read-only frame view into an in-memory RGB pixel surface.
It includes a built-in 5x7 bitmap ASCII font, a replacement glyph for non-ASCII
clusters, and binary P6 PPM output. An external font engine can supply
anti-aliased coverage bitmaps through the `no_std`-friendly `GlyphSource`
contract without adding any dependency to this crate.

## Renderer contracts

- `FrameView` (`src/frame/`): read-only snapshot contract exposing grid geometry
  (`cols`/`rows`), cell lookup (`CellView` with `CellExtent` narrow/wide/
  continuation flags, blank state, attributes, and cluster text), default
  fg/bg, `palette_color`, and `CursorView` (position, style, color, visibility).
  Software background, content, style, and cursor passes consume only this
  contract, never `corvnox_kernel::Screen` or `Modes`.
- `Renderer` (`src/renderer.rs`): backend-neutral, object-safe trait taking
  `&dyn FrameView` plus `Theme` and `[ImageLayer]` (and optional
  `&mut dyn GlyphSource`) and returning `Surface`. `SoftwareRenderer` implements
  it.
- `KernelView` and `impl FrameView for corvnox_kernel::Terminal` live in
  `src/frame/kernel.rs` behind the `kernel` feature.

## Feature gate

`kernel` is enabled by default. Disable it with `default-features = false` (or
`--no-default-features`) to compile against `corvnox-types` only:

```toml
corvnox-render = { git = "https://github.com/corvnox/render", default-features = false }
```

- With `kernel`: the `corvnox-kernel` dependency, `KernelView`, `FrameView` for
  `Terminal`, the terminal-facing methods `render`, `render_themed`,
  `render_themed_with_images`, `render_with_glyphs`,
  `render_with_glyphs_and_images`, and the `bench_glyphs` example.
- Without `kernel`: render any `FrameView` implementation (including test fakes)
  through `SoftwareRenderer::render_view`, `render_view_themed`,
  `render_frame`, or `render_frame_with_glyphs`, or through the `Renderer`
  trait.

## Layout (RFMT)

- `src/frame/` — `FrameView`, `CellView`, `CellExtent`, `CursorView`, and the
  feature-gated kernel adapter.
- `src/renderer.rs` — backend-neutral `Renderer` trait.
- `src/surface/` — `Surface`, bounds-checked pixels, P6 PPM encoding.
- `src/font/` — built-in ASCII glyph table, fallback replacement glyph, and the
  public `GlyphSource` / `GlyphBitmap` / `GlyphMetrics` contract.
- `src/style/` — palette and attribute resolution.
- `src/software/` — `SoftwareRenderer`, pipeline, backgrounds, image overlays,
  glyphs, coverage compositing, decorations, cursor; `kernel.rs` holds the
  feature-gated terminal methods.
- `src/{error,metrics}.rs` — `RenderError` and `CellMetrics`.
- `tests/` — surface/PPM, fake frame view contract, rendering, colors, wide
  cells, cursor, glyphs, image overlay, contract tests.

Dependencies resolve from git: `corvnox-kernel` (`corvnox/kernel`, optional) and
`corvnox-types` (`corvnox/libs`), pinned in `Cargo.lock`.

## External glyph sources

`SoftwareRenderer::render` and `render_themed` keep using the built-in bitmap
font unchanged. `render_frame_with_glyphs` (and the terminal-facing
`render_with_glyphs`) takes any type implementing `GlyphSource`, lays out cells
from the source's `GlyphMetrics` (preserving the renderer's padding), and
composites 8-bit coverage bitmaps at native size (row-clipped, horizontal
overhang for wide glyphs, synthetic bold) with a bitmap fallback when
`glyph_for` returns `None`.

The `fonts` crate implements `GlyphSource` for `FontEngine`; the dependency
runs from `fonts` to this crate, never the reverse.

## Local image overlays

`render_frame` (and the terminal-facing `render_themed_with_images` and
`render_with_glyphs_and_images`) accept a slice of `ImageLayer` values:
straight-alpha RGBA8 pixel buffers placed at a destination rectangle, clipped to
the surface, scaled with nearest-neighbour sampling, and composited in slice
order after cell backgrounds but beneath glyphs, decorations, and the cursor.
Invalid or short layers are ignored. Rendering allocates no per-frame memory and
the methods without images delegate with an empty slice.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo check --no-default-features
cargo test --no-default-features
```

## Documentation

[`docs/README.md`](docs/README.md):
[English index](docs/en/00-index.md) · [Índice en español](docs/es/00-index.md).

## License

Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0 unless stated
otherwise; code snippets inherit GPL-3.0-or-later.
