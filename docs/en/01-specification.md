# corvnox-render specification

English | [Español](../es/01-specification.md)
## Responsibilities
Convert a read-only frame view into a software-rendered RGB surface. The crate
is `#![no_std]`, uses `alloc`, forbids `unsafe`, and performs no window, GPU,
OS, filesystem, font-discovery, or terminal-state mutation.

## Module layout (RFMT)
`src/lib.rs` is entry wiring only; `mod.rs` files declare children and curate
re-exports.

| Path | Responsibility |
|---|---|
| `src/error.rs` | `RenderError` (`TooLarge`, `InvalidMetrics`, `WriteFailed`) |
| `src/metrics.rs` | `CellMetrics`: `cell_width`, `cell_height`, `padding`; default 8x16, padding 0 |
| `src/frame/` | `FrameView`, `CellView`, `CellExtent`, `CursorView`; `scroll.rs` viewport mapping; `kernel.rs` kernel adapter |
| `src/renderer.rs` | Backend-neutral object-safe `Renderer` trait |
| `src/surface/` | `Surface`, checked pixels, `PpmSink`, P6 PPM writer |
| `src/font/` | 8x8 `Glyph`, 5x7 ASCII table, replacement glyph, selection, `GlyphSource` contract |
| `src/style/` | Palette and cell attribute resolution over `FrameView` |
| `src/software/` | `SoftwareRenderer`, pipeline, backgrounds, content, coverage, decorations, cursor, raster, images, `kernel.rs` terminal methods, `scroll.rs` scrolled terminal methods |

## Contracts and features
- `FrameView`: `cols()`, `rows()`, `cell(row, col) -> Option<CellView<'_>>`,
  `default_fg()`, `default_bg()`, `palette_color(index)`, `cursor() ->
  CursorView`. Default scrollback methods: `scroll_offset() -> usize` (`0`),
  `scrollback_len() -> usize` (`0`), `scrollback_cell(row, col) ->
  Option<CellView<'_>>` (`None`; row `0` is the oldest retained history row),
  `row_wrapped(row) -> bool` (`false`; viewport row). Object-safe and
  read-only; no kernel type is referenced.
- `CellView<'a>`: `attrs() -> Attrs`, `extent() -> CellExtent` (`Narrow`, `Wide`,
  `Continuation`), `is_wide()`, `is_continuation()`, `is_blank()`, `text() ->
  Option<&'a str>`; constructors `new(attrs, extent, text)`, `blank(attrs)`,
  `continuation(attrs)`.
- `CursorView`: `position: CellPos`, `style: u8`, `color: Rgb8`, `visible: bool`.
- `Renderer`: object-safe trait with `render_frame(&dyn FrameView, Theme,
  &[ImageLayer])` and `render_frame_with_glyphs(&dyn FrameView, Theme, &mut dyn
  GlyphSource, &[ImageLayer])`, both returning `Result<Surface, RenderError>`.
  `SoftwareRenderer` implements it.
- Feature `kernel` (default) adds `corvnox-kernel`, `KernelView<'a>` over `Screen`
  + `Modes` with `with_scroll_offset(offset)` (clamped to history; alt screen
  stays `0`), `impl FrameView for Terminal` (offset `0`), and terminal-facing
  `SoftwareRenderer` methods `render`, `render_themed`,
  `render_themed_with_images`, `render_with_glyphs`,
  `render_with_glyphs_and_images`, `render_scrolled`, `render_scrolled_themed`.
  Without `kernel`, only `corvnox-types` is required.

## Public API
- `Surface`: `new(width, height, fill) -> Result<Surface, RenderError>`,
  `width()`, `height()`, `pixels()`, `as_slice()`, `pixel(x, y) ->
  Option<Rgb8>`, `set_pixel(x, y, color) -> bool`, `write_ppm(&mut impl
  PpmSink) -> Result<(), RenderError>`, `to_ppm() -> Result<Vec<u8>,
  RenderError>`. Pixels are a private row-major `Vec<Rgb8>`.
- `PpmSink`: `write_all(&mut self, bytes) -> Result<(), RenderError>`, implemented
  for `Vec<u8>`; output is `P6\n{width} {height}\n255\n` then RGB rows.
- `CellMetrics`: `DEFAULT`, `new(width, height, padding)` (rejects zero cell
  width/height), getters, `Default`.
- `SoftwareRenderer`: `new(metrics)`, `metrics()`; view methods `render_view`,
  `render_view_themed`, `render_frame`, `render_frame_with_glyphs`; terminal
  methods under `kernel` listed above, where `render_scrolled(terminal, offset)`
  and `render_scrolled_themed(terminal, offset, theme)` wrap `KernelView`.
- `Theme`: optional `background`, `foreground`, `cursor` overrides with `*_or`
  fallbacks. `GlyphMetrics`, `GlyphBitmap<'a>`, `GlyphSource` keep their contract.
  `ImageLayer`: straight-alpha RGBA8 destination rectangle.
- Re-exports: `AttrFlags`, `Attrs`, `CellPos`, `ColorSpec`, `Rgb8`,
  `UnderlineStyle`. Limits: 16384 px per axis, 64 Mi pixels total; checked
  overflow or limit violations return `RenderError::TooLarge`.

## Rendering rules
1. Dimensions are `2 * padding + cols * cell_width` by `2 * padding + rows *
   cell_height` from `FrameView::cols/rows`, computed with checked arithmetic.
2. The surface starts filled with `theme.background_or(view.default_bg())`.
3. Viewport mapping: with `o = min(view.scroll_offset(), view.scrollback_len())`,
   viewport row `r < o` resolves to `scrollback_cell(scrollback_len - o + r,
   col)` and row `r >= o` to active `cell(r - o, col)`. Offset `0` preserves the
   active grid exactly; history cells use the same style/palette resolution,
   wide spans, decorations, and attributes. The cursor is drawn only when
   `o == 0` and is hidden whenever the effective offset is positive.
4. Background pass: every viewport cell, including continuations, fills its
   rectangle with resolved background. `ColorSpec::Default` uses `default_fg`/
   `default_bg`; `Indexed(n)` uses `view.palette_color(n)`; `Rgb` is literal.
5. Content pass: continuation and blank cells are skipped. Other cells use
   `CellView::text()`; single printable ASCII (`0x20..=0x7E`) uses the built-in
   5x7 glyph; other clusters use the replacement box. Wide cells draw across two
   cells, clipped to remaining columns.
6. Attributes: `REVERSE`, `DIM`, bold double-strike, `HIDDEN`, `STRIKETHROUGH`,
   `OVERLINE`, underline styles (single, double, curly, dotted, dashed). `ITALIC`
   and `BLINK` are ignored.
7. Cursor (visible and effective scroll offset `0`): cell at `position`. Styles
   0/1/2 invert; 3/4 draw a bottom underline; 5/6 draw a left bar; unknown styles
   act as block. Color is `theme.cursor_or(cursor.color)`; blink is ignored.
8. Image layers composite in slice order after backgrounds and before glyphs,
   decorations, and cursor. Rendering reads only the frame view.

## Non-goals
No windowing/presentation, GPU/wgpu backend, font files/discovery, shaping, grapheme-aware
glyphs, italic synthesis, blinking, animated cursor, damage-based partial redraw, selection
overlays, or window viewport/wheel/scrollbar integration: hosts own scroll offset, input
handling and overlays; the renderer only draws the scrolled view.
