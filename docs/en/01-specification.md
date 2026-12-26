# corvnox-render specification

## Responsibilities

Convert a read-only kernel screen view into a software-rendered RGB surface. The
crate is `#![no_std]`, uses `alloc`, forbids `unsafe`, and performs no window,
GPU, OS, filesystem, font-discovery, or terminal-state mutation.

## Module layout (RFMT)

`src/lib.rs` is entry wiring only; `mod.rs` files declare children and curate
re-exports.

| Path | Responsibility |
|---|---|
| `src/error.rs` | `RenderError` (`TooLarge`, `InvalidMetrics`, `WriteFailed`) |
| `src/metrics.rs` | `CellMetrics`: `cell_width`, `cell_height`, `padding`; default 8x16, padding 0 |
| `src/surface/` | `Surface`, checked pixels, `PpmSink`, P6 PPM writer |
| `src/font/` | 8x8 `Glyph`, 5x7 ASCII table, replacement glyph, text selection, external `GlyphSource` contract |
| `src/style/` | Palette resolution and cell attribute mapping |
| `src/software/` | `SoftwareRenderer`, backgrounds, content, coverage compositing, decorations, cursor, raster |

## Public API

- `Surface`: `new(width, height, fill) -> Result<Surface, RenderError>`;
  `width()`, `height()`, `pixels()`, `as_slice()`, `pixel(x, y) ->
  Option<Rgb8>`, `set_pixel(x, y, color) -> bool`, `write_ppm(&mut impl
  PpmSink) -> Result<(), RenderError>`, `to_ppm() -> Result<Vec<u8>,
  RenderError>`. Pixels are a private `Vec<Rgb8>` in row-major order with
  `len == width * height`.
- `PpmSink`: `write_all(&mut self, bytes) -> Result<(), RenderError>`,
  implemented for `Vec<u8>`. Binary header is `P6\n{width} {height}\n255\n`
  followed by row-major RGB bytes.
- `CellMetrics`: `DEFAULT`, `new(width, height, padding)` (rejects zero cell
  width or height), getters, and `Default`.
- `SoftwareRenderer`: `new(metrics)`, `metrics()`, `render(&Terminal) ->
  Result<Surface, RenderError>`, `render_themed(&Terminal, Theme)`,
  `render_with_glyphs(&Terminal, Theme, &mut impl GlyphSource)`.
- `GlyphMetrics`: `cell_width`, `cell_height`, `ascent`, `baseline`; `new`,
  `with_baseline`.
- `GlyphBitmap<'a>`: `width`, `height`, `left`, `top`, `advance`, `coverage`;
  `new`, `is_empty`, `coverage_at`.
- `GlyphSource`: `metrics()` and `glyph_for(cluster) -> Option<GlyphBitmap<'_>>`.
- `RenderError`, `Rgb8` (re-export of `corvnox_types::Rgb8`).
- Limits: `MAX_SURFACE_DIMENSION = 16384` per axis, `MAX_SURFACE_PIXELS = 64 *
  1024 * 1024` (64 Mi pixels). Checked dimension overflow and limit violations
  return `RenderError::TooLarge`.

## Rendering rules

1. Dimensions are `2 * padding + cols * cell_width` by `2 * padding + rows *
   cell_height`, computed with checked arithmetic.
2. The surface starts filled with `screen.default_bg()`.
3. Background pass: every cell, including wide continuations, fills its rectangle
   with the resolved background. `ColorSpec::Default` uses
   `default_fg`/`default_bg`; `Indexed(n)` uses `screen.palette_color(n)`; `Rgb`
   is literal.
4. Content pass: continuation and blank cells are skipped. For other cells,
   `screen.text_at(pos)` selects a glyph. A single printable ASCII scalar
   (`0x20..=0x7E`) uses the built-in 5x7 glyph, scaled nearest-neighbor to the
   cell; any other cluster (combining marks, CJK, emoji, controls, empty text)
   uses the replacement box glyph. Wide cells draw across two cells, clipped to
   the remaining columns.
5. Attributes: `REVERSE` swaps resolved fg/bg; `DIM` averages fg toward bg per
   channel; bold draws a one-pixel right double-strike; `HIDDEN` skips glyph and
   decorations; `STRIKETHROUGH` and `OVERLINE` draw one-pixel rows; underline
   draws near the bottom in `underline_color` (or effective fg): single solid,
   double two rows, curly zigzag, dotted alternating pixels, dashed two-on/
   two-off. `ITALIC` and `BLINK` are ignored (upright, static).
6. Cursor overlay (when `modes.cursor_visible()`): cell at `screen.cursor()`.
   Styles 0/1/2 invert every pixel of the cell; 3/4 draw a bottom underline (2
   px, or 1 px for height 1); 5/6 draw a left bar (2 px, or 1 px if cell width <
   4); unknown styles behave as block. Underline and bar cursors use
   `screen.cursor_color()`; blink is ignored.
7. Rendering reads `terminal.screen()` and `terminal.modes()` only.
8. `render_with_glyphs` uses source cell metrics plus renderer padding, queries
   `glyph_for` with each cell cluster, composites coverage at
   `(cell_x + left + gx, cell_y + baseline + top + gy)` clipped to the cell
   span, applies bold as a max-coverage one-pixel double-strike, and falls back
   to the built-in bitmap glyph when the source returns `None`.

## Non-goals

No windowing or presentation, GPU or wgpu backend, font files or discovery,
shaping, grapheme-aware glyphs, italic/underline-font synthesis, blinking,
animated cursor, damage-based partial redraw, selection, or image layers.
