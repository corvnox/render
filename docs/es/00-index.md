# corvnox-render — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

`corvnox-render` renderiza una vista de solo lectura de `corvnox-kernel` sobre
una superficie RGB en memoria y la codifica como PPM binario P6. Es `no_std +
alloc`, prohíbe `unsafe` (`#![forbid(unsafe_code)]`) y no tiene dependencias de
terceros, sistema operativo, E/S, ventanas, GPU ni reloj.

El renderizador lee solo `terminal.screen()` y `terminal.modes()`. Nunca muta la
pantalla, toma locks ni invoca efectos secundarios de política.

## Hito actual

Primer hito del renderizador por software:

- Un crate raíz `corvnox-render` (v0.1.0, edición 2024, MSRV 1.100.0) con `src/`
  en la raíz del repositorio.
- Dependencias git: `corvnox-kernel` (`corvnox/kernel`) y `corvnox-types`
  (`corvnox/libs`).
- Implementa `Surface`, píxeles con límites verificados, salida PPM P6,
  `CellMetrics`, resolución de paleta/atributos, una fuente ASCII 5x7
  incorporada, glifos de reemplazo, `SoftwareRenderer`, decoraciones básicas y
  estilos de cursor.
- Cubierto por 23 pruebas de integración en cinco archivos bajo `tests/`.
- Pendiente: ventana o backend GPU, crate de motor de texto, shaping y ligaduras,
  descubrimiento de fuentes, imágenes, superposiciones de selección, redibujado
  parcial por damage y benchmarks.

## Mapa de documentación

1. [Especificación](01-specification.md) — diseño RFMT, API pública, reglas de
   renderizado, atributos, cursor, límites, no-objetivos.
2. [Compilación](02-build.md) — toolchain, fuentes de dependencias, comandos, CI,
   pruebas, cabeceras de licencia.
3. [Uso](03-usage.md) — ejemplos de renderizado y PPM.
4. [Requisitos](04-requirements.md) — requisitos, seguridad, compatibilidad,
   pendientes, próximos pasos.

## Dependencias y dirección

| Crate | Fuente | Se usa para |
|---|---|---|
| `corvnox-kernel` | `corvnox/kernel` | `Terminal`, `Screen`, `Cell`, `CellWidth`, `Modes` |
| `corvnox-types` | `corvnox/libs` | `Rgb8`, `ColorSpec`, `Attrs`, `AttrFlags`, `UnderlineStyle`, `CellPos` |

Dirección: `corvnox-render` -> `corvnox-kernel` -> `corvnox-vt` ->
`corvnox-text` -> `corvnox-types`; el renderizador también depende directamente
de `corvnox-types`. Ninguna capa inferior depende del renderizador.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0` salvo que se indique otra cosa; los fragmentos de
  código heredan `GPL-3.0-or-later`.
