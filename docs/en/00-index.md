# corvnox-render — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

`corvnox-render` renders a read-only `corvnox-kernel` terminal view into an
in-memory RGB pixel surface and encodes it as binary P6 PPM. It is `no_std +
alloc`, forbids `unsafe` (`#![forbid(unsafe_code)]`), and has no third-party, OS,
I/O, window, GPU, or clock dependency.

The renderer reads `terminal.screen()` and `terminal.modes()` only. It never
mutates the screen, takes locks, or invokes policy side effects.

## Current milestone

First software renderer milestone:

- Single root crate `corvnox-render` (v0.1.0, edition 2024, MSRV 1.100.0) with
  `src/` at the repository root.
- Dependencies resolve from git: `corvnox-kernel` (`corvnox/kernel`) and
  `corvnox-types` (`corvnox/libs`).
- Implements `Surface`, bounds-checked pixels, P6 PPM output, `CellMetrics`,
  palette/attribute resolution, a built-in 5x7 bitmap ASCII font, fallback
  glyphs, `SoftwareRenderer`, basic decorations, and cursor styles.
- Covered by 23 integration tests in five files under `tests/`.
- Not yet: window or GPU backend, text-engine crate, shaping/ligatures, font
  discovery, images, selection overlays, damage-based partial redraw, benchmarks.

## Documentation map

1. [Specification](01-specification.md) — RFMT layout, public API, rendering
   rules, attributes, cursor, limits, non-goals.
2. [Build](02-build.md) — toolchain, dependency sources, commands, CI, tests,
   license headers.
3. [Usage](03-usage.md) — rendering and PPM examples.
4. [Requirements](04-requirements.md) — requirements, security, compatibility,
   gaps, next steps.

## Dependencies and direction

| Crate | Source | Used for |
|---|---|---|
| `corvnox-kernel` | `corvnox/kernel` | `Terminal`, `Screen`, `Cell`, `CellWidth`, `Modes` |
| `corvnox-types` | `corvnox/libs` | `Rgb8`, `ColorSpec`, `Attrs`, `AttrFlags`, `UnderlineStyle`, `CellPos` |

Direction: `corvnox-render` -> `corvnox-kernel` -> `corvnox-vt` ->
`corvnox-text` -> `corvnox-types`; the renderer also depends directly on
`corvnox-types`. No lower layer depends on the renderer.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0` unless stated otherwise; code snippets inherit
  `GPL-3.0-or-later`.
