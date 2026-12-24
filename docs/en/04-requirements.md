# corvnox-render — requirements

## Functional

- Convert a read-only `corvnox_kernel::Terminal` view (screen and modes) into an
  RGB `Surface` without mutating the terminal.
- Compute dimensions as `padding*2 + cols*cell_width` by `padding*2 +
  rows*cell_height` with checked arithmetic, enforcing 16384 pixels per axis and
  64 Mi pixels total (`RenderError::TooLarge` on violation or overflow).
- Fill with `screen.default_bg()`; resolve per-cell fg/bg from
  `ColorSpec::Default`, `Indexed(n)` via `screen.palette_color(n)`, and `Rgb`.
- Cover printable ASCII `0x20..=0x7E` with a built-in compact bitmap font; use a
  replacement glyph for other clusters; span wide cells across two cells; skip
  continuation cells; keep blank cells background-only.
- Apply reverse, dim (50% fg/bg blend), bold (one-pixel double-strike), hidden
  (skip glyph/decorations), underline styles, strikethrough, and overline. Ignore
  italic and blink.
- Draw the cursor when `modes.cursor_visible()`: block inversion for styles
  0/1/2, bottom underline for 3/4, left bar for 5/6.
- Provide `Surface` bounds-checked pixel access, `write_ppm`, and `to_ppm` for
  binary P6 output.

## Non-functional

- `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, no third-party
  dependencies.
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
- No images, sixel/kitty/iTerm2 compositing, selection overlays, grapheme-aware
  shaping, OSC 66 sizing, or color emoji.
- No damage-aware incremental redraw, scroll blitting, or benchmarks.

## Testing and next steps

- Five integration files cover surface/PPM, render contract (dimensions, resize,
  too-large, no mutation), text/attributes/colors, wide/non-ASCII fallback, and
  cursor visibility/position/styles (23 tests total).
- Next: golden PPM fixtures, damage-equivalence tests, property tests for bounds
  and scaling, more glyph/decoration coverage, and the contract traits/display-list
  split planned for the full target tree.
