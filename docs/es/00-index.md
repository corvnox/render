# corvnox-render — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

`corvnox-render` renderiza una vista de cuadro de solo lectura (`FrameView`) sobre
una superficie RGB en memoria con un canal alfa directo paralelo y codifica el
RGB como PPM binario P6. Es `no_std + alloc`, prohíbe `unsafe`
(`#![forbid(unsafe_code)]`) y no tiene dependencias de terceros, sistema
operativo, E/S, ventanas, GPU ni reloj.

El núcleo del renderizador depende solo de `corvnox-types` y del contrato propio
`FrameView`. Con la característica `kernel` (activada por defecto),
`corvnox-kernel` aporta adaptadores para `Terminal` (`Screen` + `Modes`) y los
métodos de conveniencia del terminal. El renderizado nunca muta el estado, toma
locks ni invoca efectos de política.

## Hito actual

- Un crate raíz `corvnox-render` (v0.1.0, edición 2024, MSRV 1.100.0) con `src/`
  en la raíz del repositorio.
- Contrato de solo lectura `FrameView` (`CellView`, `CellExtent`, `CursorView`),
  trait `Renderer` seguro para objetos e implementación en `SoftwareRenderer`.
- `Surface` guarda alfa directo por píxel en un búfer RGBA paralelo expuesto
  como `rgba() -> &[u8]` (`width * height * 4`); `pixels()`/`as_slice()` y PPM
  siguen en RGB. El fondo por defecto tiene alfa `0`; bg explícito/SGR bg,
  reverse, cursor y selección son `255`; los glifos de cobertura usan su alfa
  de cobertura; las imágenes conservan su propio alfa.
- `RenderOptions { prefer_font, box_drawing, block_elements, braille }`
  (`prefer_font = false` y los tres rangos `true` por defecto) más
  `SoftwareRenderer::{with_options, options, set_options}`. Los rangos activos
  dibujan sprites geométricos compactos dimensionados con la celda real para box
  drawing `U+2500..=257F`, block elements/sombras `U+2580..=259F` y braille
  `U+2800..=28FF`; por defecto los sprites ganan a `GlyphSource`/fuente, y
  `prefer_font = true` prefiere el glifo de la fuente y deja los sprites como
  fallback si la fuente no da glifo; desactivar una opción restaura el fallback a
  fuente de glifos/bitmap. Las sombras `░▒▓` hacen dithering en coordenadas
  globales de superficie (sin costuras entre celdas), los trazos box-drawing
  escalan por eje (horizontal ~2 px en celdas altas, vertical 1 px) y los puntos
  braille son casi cuadrados (`div_ceil(2)` de alto).
- `Surface`, píxeles con límites verificados, salida PPM P6, `CellMetrics`,
  resolución de paleta/atributos, fuente ASCII bitmap 5x7 incorporada, glifos de
  reemplazo, `GlyphSource` externo, temas, capas de imagen, decoraciones y
  estilos de cursor.
- La característica `kernel` (por defecto) aporta `KernelView`, `impl FrameView
  for Terminal`, y `render`, `render_themed`, `render_themed_with_images`,
  `render_with_glyphs`, `render_with_glyphs_and_images`.
- `--no-default-features` compila solo con `corvnox-types`; las pruebas renderizan
  una vista falsa sin el kernel.
- Módulos nuevos: `src/options.rs`, `src/software/sprites/`,
  `src/surface/{blend,rows}.rs`; pruebas `tests/alpha_channel.rs` y
  `tests/render_sprites.rs`.
- Pendiente: ventana o backend GPU, crate de motor de texto, shaping y ligaduras,
  descubrimiento de fuentes, redibujado parcial por damage y benchmarks.

## Mapa de documentación

1. [Especificación](01-specification.md) — diseño RFMT, contratos, API pública,
   reglas de renderizado, semántica de alfa, sprites, atributos, cursor, límites.
2. [Compilación](02-build.md) — toolchain, características, fuentes de
   dependencias, comandos, CI, pruebas, cabeceras de licencia.
3. [Uso](03-usage.md) — ejemplos de terminal, vista de cuadro, trait, opciones
   de sprites, salida alfa y PPM.
4. [Requisitos](04-requirements.md) — requisitos, seguridad, compatibilidad,
   pendientes, próximos pasos.

## Dependencias y dirección

| Crate | Fuente | Se usa para |
|---|---|---|
| `corvnox-kernel` (opcional, `kernel`) | `corvnox/kernel` | Adaptador `Terminal`, `Screen`, `Modes`, `Cell`, `CellWidth` |
| `corvnox-types` | `corvnox/libs` | `Rgb8`, `ColorSpec`, `Attrs`, `AttrFlags`, `UnderlineStyle`, `CellPos` |

Dirección: `corvnox-render` -> `corvnox-kernel` (solo con `kernel`) ->
`corvnox-vt` -> `corvnox-text` -> `corvnox-types`; el renderizador siempre depende
directamente de `corvnox-types`. Ninguna capa inferior depende del renderizador.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0` salvo que se indique otra cosa; los fragmentos de
  código heredan `GPL-3.0-or-later`.
