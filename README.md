# corvnox-render

Software renderer for Corvnox Terminal: a pure `no_std + alloc`, `unsafe`-free
library that turns a read-only frame view into an in-memory RGB pixel surface
with a parallel straight-alpha channel (`rgba()`). It includes a built-in 5x7
bitmap ASCII font, a replacement glyph for non-ASCII clusters, dynamic geometric
sprites for box drawing, block elements and braille, and binary P6 PPM output.
An external font engine can supply anti-aliased coverage bitmaps through the
`no_std`-friendly `GlyphSource` contract without adding any dependency to this
crate.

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
  it. `KernelView` and `impl FrameView for corvnox_kernel::Terminal` live in
  `src/frame/kernel.rs` behind the `kernel` feature.
## Feature gate
`kernel` is enabled by default. Disable it with `default-features = false` (or
`--no-default-features`) to compile against `corvnox-types` only:

```toml
corvnox-render = { git = "https://github.com/corvnox/render", default-features = false }
```
- With `kernel`: the `corvnox-kernel` dependency, `KernelView`, `FrameView` for
  `Terminal`, terminal methods `render`, `render_themed`,
  `render_themed_with_images`, `render_with_glyphs`,
  `render_with_glyphs_and_images`, and the `bench_glyphs` example.
- Without `kernel`: render any `FrameView` implementation through
  `SoftwareRenderer::render_view`, `render_view_themed`, `render_frame`,
  `render_frame_with_glyphs`, or the `Renderer` trait.

## Layout (RFMT)
- `src/frame/` — `FrameView`, `CellView`, `CellExtent`, `CursorView`, kernel adapter.
- `src/renderer.rs` — `Renderer` trait; `src/options.rs` — `RenderOptions`.
- `src/surface/` — `Surface` (RGB + parallel straight RGBA), `blend.rs`,
  `rows.rs`, bounds-checked pixels, P6 PPM encoding.
- `src/font/` — built-in ASCII glyph table, replacement glyph, public
  `GlyphSource` / `GlyphBitmap` / `GlyphMetrics` contract; `src/style/` — palette
  and attribute resolution.
- `src/software/` — `SoftwareRenderer`, pipeline, backgrounds, image overlays,
  glyphs, coverage compositing, decorations, cursor, `sprites/` dynamic geometry;
  `kernel.rs` holds the feature-gated terminal methods.
- `src/{error,metrics}.rs` — `RenderError` and `CellMetrics`.
- `tests/` — surface/PPM, fake frame view, rendering, colors, wide cells, cursor,
  glyphs, image overlay, alpha channel, sprites, contract tests.
- Dependencies resolve from git: `corvnox-kernel` (`corvnox/kernel`, optional) and
  `corvnox-types` (`corvnox/libs`), pinned in `Cargo.lock`.

## Alpha and geometric sprites
`Surface::pixels()`/`as_slice()` and P6 PPM stay RGB; `Surface::rgba()` returns
straight-alpha RGBA (`width * height * 4`). The default background has alpha `0`;
explicit cell backgrounds/SGR bg, reverse, cursor, selection and bitmap glyphs
are `255`; coverage glyphs compose alpha by coverage; image layers keep source
alpha. `SoftwareRenderer::{with_options, options, set_options}` control
`RenderOptions` (`prefer_font = false`, `box_drawing`/`block_elements`/`braille`
`true` by default). Enabled ranges draw compact cell-sized geometry for box
drawing `U+2500..=257F`, block elements/shades `U+2580..=259F` and braille
`U+2800..=28FF`; by default sprites take priority over `GlyphSource`/font,
`prefer_font = true` prefers the font glyph with sprites as fallback when the
source declines, and disabling an option restores the glyph-source/bitmap
fallback. Shades `░▒▓` dither in global surface coordinates (no cell seams), box
strokes scale per axis (horizontal ~2 px on tall cells, vertical 1 px), and
braille dots use `div_ceil(2)` height.
## External glyph sources
`SoftwareRenderer::render` and `render_themed` keep using the built-in bitmap
font unchanged. `render_frame_with_glyphs` (and `render_with_glyphs`) takes any
type implementing `GlyphSource`, lays out cells from the source's `GlyphMetrics`
(preserving padding), and composites 8-bit coverage bitmaps at native size
(row-clipped, horizontal overhang for wide glyphs, synthetic bold) with a bitmap
fallback when `glyph_for` returns `None`. The `fonts` crate implements
`GlyphSource` for `FontEngine`; the dependency runs from `fonts` to this crate.
## Local image overlays
`render_frame` (and `render_themed_with_images`, `render_with_glyphs_and_images`)
accept a slice of `ImageLayer` values: straight-alpha RGBA8 pixel buffers placed
at a destination rectangle, clipped to the surface, scaled with nearest-neighbour
sampling, and composited in slice order after cell backgrounds but beneath
glyphs, decorations, and the cursor. Invalid or short layers are ignored.
Rendering allocates no per-frame memory and methods without images pass an empty
slice.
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
