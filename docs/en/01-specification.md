# corvnox-render specification
English | [Español](../es/01-specification.md)
## Responsibilities
Convert a read-only frame view into a software-rendered RGB surface plus a
parallel straight-alpha channel. The crate is `#![no_std]`, uses `alloc`, forbids
`unsafe`, and performs no window, GPU, OS, filesystem, font-discovery or
terminal-state mutation.
## Module layout (RFMT)
`src/lib.rs` is entry wiring only; `mod.rs` files declare children and curate
re-exports.
| Path | Responsibility |
|---|---|
| `src/error.rs` | `RenderError` (`TooLarge`, `InvalidMetrics`, `WriteFailed`) |
| `src/metrics.rs` | `CellMetrics`: `cell_width`, `cell_height`, `padding`; default 8x16, padding 0 |
| `src/options.rs` | `RenderOptions`: `prefer_font` (default `false`), `box_drawing`, `block_elements`, `braille` (default `true`) |
| `src/frame/` | `FrameView`, `CellView`, `CellExtent`, `CursorView`; `scroll.rs` viewport mapping; `kernel.rs` kernel adapter |
| `src/renderer.rs` | Backend-neutral object-safe `Renderer` trait |
| `src/surface/` | `Surface` RGB + parallel straight RGBA, `pixels.rs`, `blend.rs`, `rows.rs`, `PpmSink`, PPM P6 |
| `src/font/` | 8x8 `Glyph`, 5x7 ASCII table, replacement glyph, selection, `GlyphSource` |
| `src/style/` | Palette and cell attribute resolution over `FrameView` |
| `src/software/` | `SoftwareRenderer`, pipeline, backgrounds, content, coverage, decorations, cursor, raster, images, `sprites/` geometry, `kernel.rs`, `scroll.rs` |
## Contracts and features
- `FrameView`: `cols()`, `rows()`, `cell(row, col) -> Option<CellView<'_>>`,
  `default_fg()`, `default_bg()`, `palette_color(index)`, `cursor() ->
  CursorView`; default `scroll_offset() -> usize` (`0`), `scrollback_len() ->
  usize` (`0`), `scrollback_cell(row, col) -> Option<CellView<'_>>` (`None`; row
  `0` is the oldest retained history row), `row_wrapped(row) -> bool` (`false`).
  Object-safe and read-only; no kernel type is referenced.
- `CellView<'a>`: `attrs() -> Attrs`, `extent() -> CellExtent` (`Narrow`, `Wide`,
  `Continuation`), `is_wide()`, `is_continuation()`, `is_blank()`, `text() ->
  Option<&'a str>`; constructors `new(attrs, extent, text)`, `blank(attrs)`,
  `continuation(attrs)`. `CursorView`: `position: CellPos`, `style: u8`,
  `color: Rgb8`, `visible: bool`.
- `Renderer`: object-safe trait with `render_frame(&dyn FrameView, Theme,
  &[ImageLayer])` and `render_frame_with_glyphs(&dyn FrameView, Theme, &mut dyn
  GlyphSource, &[ImageLayer])`, both returning `Result<Surface, RenderError>`.
- Feature `kernel` (default) adds `corvnox-kernel`, `KernelView<'a>` over
  `Screen` + `Modes` with `with_scroll_offset(offset)`, `impl FrameView for
  Terminal`, and terminal methods `render`, `render_themed`,
  `render_themed_with_images`, `render_with_glyphs`,
  `render_with_glyphs_and_images`, `render_scrolled`, `render_scrolled_themed`.
## Public API
- `Surface`: `new(width, height, fill) -> Result<Surface, RenderError>` (RGB
  filled with `fill`, alpha `0`), `width()`, `height()`, `pixels()`,
  `as_slice()`, `rgba() -> &[u8]` (straight RGBA, `width * height * 4`),
  `pixel(x, y) -> Option<Rgb8>`, `set_pixel(x, y, color) -> bool` (sets alpha
  `255`), `write_ppm(&mut impl PpmSink)`, `to_ppm()`. Storage is a private
  row-major `Vec<Rgb8>` plus a parallel `Vec<u8>` RGBA buffer.
- `PpmSink`: `write_all(&mut self, bytes) -> Result<(), RenderError>`, implemented
  for `Vec<u8>`; output is `P6\n{width} {height}\n255\n` then RGB rows.
- `CellMetrics`: `DEFAULT`, `new(width, height, padding)` (rejects zero cell
  width/height), getters, `Default`. `RenderOptions`: `prefer_font` (default
  `false`), `box_drawing`, `block_elements`, `braille` (default `true`), `Copy`, `Default`.
- `SoftwareRenderer`: `new(metrics)`, `with_options(metrics, options)`,
  `metrics()`, `options()`, `set_options(options)`; view methods `render_view`,
  `render_view_themed`, `render_frame`, `render_frame_with_glyphs`; terminal
  methods under `kernel` listed above.
- `Theme`: optional `background`, `foreground`, `cursor` overrides with `*_or`
  fallbacks. `GlyphMetrics`, `GlyphBitmap<'a>`, `GlyphSource` keep their
  contract. `ImageLayer`: straight-alpha RGBA8 destination rectangle.
- Re-exports: `AttrFlags`, `Attrs`, `CellPos`, `ColorSpec`, `Rgb8`,
  `RenderOptions`, `UnderlineStyle`. Limits: 16384 px per axis, 64 Mi pixels
  total; checked overflow or limit violations return `RenderError::TooLarge`.
## Rendering rules
1. Dimensions are `2 * padding + cols * cell_width` by `2 * padding + rows *
   cell_height` from `FrameView::cols/rows`, computed with checked arithmetic.
2. Surface starts filled with `theme.background_or(view.default_bg())` at alpha
   `0`. Cell rectangles carry alpha `255` when the background is explicit
   (`ColorSpec::Rgb`/`Indexed` or `REVERSE`-swapped); cursor, selection pixels,
   built-in bitmap glyphs, decorations, and geometric sprites are opaque.
3. Viewport mapping: with `o = min(view.scroll_offset(), view.scrollback_len())`,
   viewport row `r < o` resolves to `scrollback_cell(scrollback_len - o + r,
   col)` and row `r >= o` to active `cell(r - o, col)`. Offset `0` preserves the
   active grid; history uses the same style/palette resolution, wide spans,
   decorations and attributes. The cursor draws only when `o == 0`.
4. Background pass: every viewport cell, including continuations, fills its
   rectangle with resolved background. `ColorSpec::Default` uses `default_fg`/
   `default_bg`; `Indexed(n)` uses `view.palette_color(n)`; `Rgb` is literal.
5. Content pass: skip continuations/blank cells. A single-codepoint cluster in
   an enabled range draws cell-exact geometry unless `prefer_font` is set:
   box drawing `U+2500..=257F`, blocks/shades `U+2580..=259F`, braille
   `U+2800..=28FF`. `prefer_font` prefers the font glyph, falling back to
   sprites when the source declines; option off falls back to `GlyphSource`
   then built-in bitmap; `U+2800` is an empty sprite. Shades `░▒▓` dither in
   global surface coordinates (no seams), box strokes scale per axis
   (horizontal ~2 px, vertical 1 px), braille dots use `div_ceil(2)` height;
   other text uses 5x7 ASCII `0x20..=0x7E` glyphs or replacement box, coverage
   glyphs compose alpha by coverage, wide cells span two cells.
6. Attributes: `REVERSE`, `DIM`, bold double-strike, `HIDDEN`, `STRIKETHROUGH`,
   `OVERLINE`, underline styles (single, double, curly, dotted, dashed).
   `ITALIC` and `BLINK` are ignored.
7. Cursor (visible and effective offset `0`): cell at `position`. Styles 0/1/2
   invert; 3/4 draw a bottom underline; 5/6 draw a left bar; unknown styles act
   as block. Color is `theme.cursor_or(cursor.color)`; blink is ignored.
8. Image layers composite in slice order after backgrounds and before glyphs,
   decorations and cursor, preserving source alpha. Rendering reads only the view.
## Non-goals
No windowing/presentation, GPU/wgpu backend, font files/discovery, shaping,
grapheme-aware glyphs, italic synthesis, blinking, damage-based partial redraw,
or window viewport integration: hosts own scroll offset, input and overlays.
