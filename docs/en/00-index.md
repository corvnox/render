# corvnox-render — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

`corvnox-render` renders a read-only frame view (`FrameView`) into an in-memory
RGB pixel surface with a parallel straight-alpha channel and encodes RGB as
binary P6 PPM. It is `no_std + alloc`, forbids `unsafe`
(`#![forbid(unsafe_code)]`), and has no third-party, OS, I/O, window, GPU, or
clock dependency.

The renderer core depends only on `corvnox-types` and the crate's own
`FrameView` contract. With the default `kernel` feature, `corvnox-kernel` adds
adapters for `Terminal` (`Screen` + `Modes`) and terminal-facing convenience
methods. Rendering never mutates state, takes locks, or invokes policy effects.

## Current milestone

- Single root crate `corvnox-render` (v0.1.0, edition 2024, MSRV 1.100.0) with
  `src/` at the repository root.
- Read-only `FrameView` contract (`CellView`, `CellExtent`, `CursorView`),
  object-safe `Renderer` trait, and `SoftwareRenderer` implementing it.
- `Surface` stores straight alpha per pixel in a parallel RGBA buffer exposed as
  `rgba() -> &[u8]` (`width * height * 4`); `pixels()`/`as_slice()` and PPM
  remain RGB. Default background alpha is `0`; explicit cell backgrounds/SGR
  bg, reverse, cursor, and selection are `255`; coverage glyphs use coverage
  alpha; images keep their own alpha.
- `RenderOptions { prefer_font, box_drawing, block_elements, braille }`
  (`prefer_font = false`, the three range toggles `true` by default) plus
  `SoftwareRenderer::{with_options, options, set_options}`. Enabled ranges draw
  compact geometric sprites sized from the real cell dimensions for box drawing
  `U+2500..=257F`, block elements/shades `U+2580..=259F`, and braille
  `U+2800..=28FF`; by default sprites win over `GlyphSource`/font, while
  `prefer_font = true` prefers the font glyph and keeps sprites as fallback when
  the source declines; disabling an option restores the glyph-source/bitmap
  fallback. Shades `░▒▓` dither in global surface coordinates (no cell seams),
  box-drawing strokes scale per axis (horizontal ~2 px on tall cells, vertical
  1 px), and braille dots are near-square (`div_ceil(2)` height).
- `Surface`, bounds-checked pixels, P6 PPM output, `CellMetrics`, palette and
  attribute resolution, a built-in 5x7 bitmap ASCII font, fallback glyphs,
  external `GlyphSource`, theme overrides, image layers, decorations, and cursor
  styles.
- `kernel` feature (default) supplies `KernelView`, `impl FrameView for
  Terminal`, and `render`, `render_themed`, `render_themed_with_images`,
  `render_with_glyphs`, `render_with_glyphs_and_images`.
- `--no-default-features` compiles with only `corvnox-types`; tests render a fake
  view without the kernel.
- New modules: `src/options.rs`, `src/software/sprites/`,
  `src/surface/{blend,rows}.rs`; tests `tests/alpha_channel.rs` and
  `tests/render_sprites.rs`.
- Not yet: window or GPU backend, text-engine crate, shaping/ligatures, font
  discovery, damage-based partial redraw, benchmarks.

## Documentation map

1. [Specification](01-specification.md) — RFMT layout, contracts, public API,
   rendering rules, alpha semantics, sprites, attributes, cursor, limits.
2. [Build](02-build.md) — toolchain, features, dependency sources, commands, CI,
   tests, license headers.
3. [Usage](03-usage.md) — terminal, frame view, renderer trait, sprite options,
   alpha output, and PPM examples.
4. [Requirements](04-requirements.md) — requirements, security, compatibility,
   gaps, next steps.

## Dependencies and direction

| Crate | Source | Used for |
|---|---|---|
| `corvnox-kernel` (optional, `kernel`) | `corvnox/kernel` | `Terminal`, `Screen`, `Modes`, `Cell`, `CellWidth` adapter |
| `corvnox-types` | `corvnox/libs` | `Rgb8`, `ColorSpec`, `Attrs`, `AttrFlags`, `UnderlineStyle`, `CellPos` |

Direction: `corvnox-render` -> `corvnox-kernel` (only with `kernel`) ->
`corvnox-vt` -> `corvnox-text` -> `corvnox-types`; the renderer always depends
directly on `corvnox-types`. No lower layer depends on the renderer.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0` unless stated otherwise; code snippets inherit
  `GPL-3.0-or-later`.
