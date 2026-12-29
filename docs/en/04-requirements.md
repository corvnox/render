# corvnox-render — requirements

## Functional

- Render a read-only `FrameView` (frame contract) into an RGB `Surface` without
  mutating the source state.
- `FrameView` exposes `cols`, `rows`, `cell(row, col) -> Option<CellView<'_>>`
  (extent, blank, attributes, text), `default_fg`, `default_bg`, `palette_color`,
  and `cursor` (position, style, color, visible).
- Provide a backend-neutral, object-safe `Renderer` trait taking a `&dyn
  FrameView` plus theme and image layers (and optional `GlyphSource`) and
  returning `Surface`; `SoftwareRenderer` implements it.
- Compute dimensions as `padding*2 + cols*cell_width` by `padding*2 +
  rows*cell_height` with checked arithmetic, enforcing 16384 pixels per axis and
  64 Mi pixels total (`RenderError::TooLarge` on violation or overflow).
- Fill with `theme.background_or(view.default_bg())`; resolve per-cell fg/bg from
  `ColorSpec::Default`, `Indexed(n)` via `view.palette_color(n)`, and `Rgb`.
- Maintain straight alpha per pixel: default background alpha `0`, explicit
  cell backgrounds/SGR bg, reverse, cursor, selection and bitmap glyphs `255`,
  coverage glyphs composed by coverage, and image layers with their source
  alpha. Expose `Surface::rgba() -> &[u8]` (`width * height * 4`) while
  `pixels()`/`as_slice()` and PPM remain RGB.
- Cover printable ASCII `0x20..=0x7E` with a built-in compact bitmap font; use a
  replacement glyph for other clusters; span wide cells across two cells; skip
  continuation cells; keep blank cells background-only.
- Default `RenderOptions { prefer_font, box_drawing, block_elements, braille }`
  with `prefer_font = false` and the three range toggles `true`, exposing
  `SoftwareRenderer::{with_options, options, set_options}`. Enabled ranges draw
  compact cell-sized geometric sprites for box drawing `U+2500..=257F`, block
  elements/shades `U+2580..=259F`, and braille `U+2800..=28FF`, ahead of
  `GlyphSource`/font by default; `prefer_font = true` prefers the font glyph and
  keeps sprites as fallback when the source declines; disabled options fall back
  to the glyph source or bitmap. Shades `░▒▓` dither in global surface
  coordinates (no cell seams), box-drawing strokes scale per axis (horizontal
  ~2 px on tall cells, vertical 1 px), and braille dots use `div_ceil(2)` height.
- Apply reverse, dim (50% fg/bg blend), bold (one-pixel double-strike), hidden
  (skip glyph/decorations), underline styles, strikethrough, and overline. Ignore
  italic and blink.
- Draw the cursor when `CursorView::visible`: block inversion for styles 0/1/2,
  bottom underline for 3/4, left bar for 5/6.
- Composite `ImageLayer` slices after backgrounds and beneath glyphs, decorations,
  and cursor. Provide `Surface` bounds-checked pixel access, `write_ppm`, and
  `to_ppm` for binary P6 output.
- Keep `Theme`, `CellMetrics`, `GlyphSource`, `GlyphBitmap`, `GlyphMetrics`, and
  `Surface` public APIs compatible. Under the default `kernel` feature keep
  `render`, `render_themed`, `render_themed_with_images`, `render_with_glyphs`,
  and `render_with_glyphs_and_images` working on `&Terminal`.

## Non-functional

- `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, no third-party
  dependencies. Optional default feature `kernel` adds `corvnox-kernel`; without
  it only `corvnox-types` is required.
- Deterministic output; no clocks, randomness, environment, filesystem, or network
  access in the library.
- RFMT layout under `src/` with responsibility folders, wiring-only `mod.rs`
  files, and source files under 200 lines.
- Bilingual EN/ES docs at most 100 lines each with valid relative links.
- GPL-3.0-or-later with SPDX headers in source/test files; docs CC-BY-SA-4.0.

## Security

- Untrusted terminal output cannot panic the renderer: no `unwrap`/`expect`/
  indexing panics or unchecked arithmetic in library code; pixels are
  bounds-checked and dimension calculations are checked.
- Allocation is bounded before `Vec` creation by surface limits; the built-in font
  is static data with no external files or discovery.
- Rendering performs no side effects and takes no locks; policy events stay in the
  kernel/host.
- PPM sinks receive bounded row buffers; sink failures surface as
  `RenderError::WriteFailed`.

## Compatibility

- Edition 2024, toolchain 1.100.0 pinned, MSRV 1.100.
- `no_std + alloc` library; host applications add `std` for file output.
- Pre-1.0 (`0.1.0`) public API; breaking changes may occur before 1.0.

## Intentionally not implemented yet

- No windowing, GPU/wgpu backend, device/atlas management, or presentation.
- No text-engine crate, shaping, ligatures, italic synthesis, font files, or
  fallback chains; non-ASCII uses one replacement box glyph.
- No sixel/kitty/iTerm2 compositing, selection overlays, grapheme-aware shaping,
  OSC 66 sizing, or color emoji.
- No damage-aware incremental redraw, scroll blitting, or benchmarks.

## Testing and next steps

- Integration files cover surface/PPM, the fake-`FrameView` contract without
  the kernel (including `Renderer` object safety, themes, images, cursor), the
  full kernel-gated rendering suite, glyph sources, image overlays, cursor
  styles, straight-alpha semantics (`alpha_channel.rs`), and sprite geometry,
  options, and fallbacks (`render_sprites.rs`).
- Next: golden PPM fixtures, damage-equivalence tests, property tests for bounds
  and scaling, more glyph/decoration coverage, and GPU backend parity.
