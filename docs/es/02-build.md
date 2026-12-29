# Compilación y pruebas

## Toolchain y edición

- Toolchain `1.100.0` fijado en `rust-toolchain.toml` (`rustfmt`, `clippy`,
  perfil minimal).
- Edición 2024; MSRV `rust-version = "1.100"`.
- Lints: `unsafe_code = "forbid"`, `clippy::all = "warn"` en `Cargo.toml`;
  `src/lib.rs` además tiene `#![no_std]`, `#![forbid(unsafe_code)]` y
  `#![warn(missing_docs)]`.
- Sin paquetes de crates.io. Dependencias git:
  `corvnox-types = { git = "https://github.com/corvnox/libs", package =
  "corvnox-types" }` (siempre) y `corvnox-kernel = { git =
  "https://github.com/corvnox/kernel", package = "corvnox-kernel" }` (opcional,
  tras la característica `kernel` por defecto).
- `Cargo.lock` se versiona en la raíz del repositorio y fija las revisiones git.

## Características

- `default = ["kernel"]`; `kernel = ["dep:corvnox-kernel"]`.
- Con `kernel`: adaptadores del kernel (`KernelView`, `FrameView` para `Terminal`),
  métodos de renderizado de terminal y el ejemplo `bench_glyphs`
  (`required-features = ["kernel"]`).
- Con `--no-default-features`: solo se compila `corvnox-types`; siguen disponibles
  el contrato `FrameView`, el trait `Renderer`, los métodos de vista de
  `SoftwareRenderer` y las pruebas de vista falsa.

## Estructura

- `src/` sigue RFMT: carpetas de responsabilidad `frame/`, `surface/` (con
  `blend.rs`, `rows.rs`), `font/`, `style/`, `software/` (con geometría dinámica
  en `sprites/`), más `options.rs` y `renderer.rs`; los `mod.rs` son solo
  cableado; los archivos fuente quedan por debajo de 200 líneas.
- `tests/` contiene archivos de integración: `surface_and_ppm.rs`,
  `frame_view.rs`, `alpha_channel.rs`, `render_sprites.rs`, `scroll_view.rs` y
  suites condicionadas al kernel (`images.rs`, `render_contract.rs`,
  `render_cursor.rs`, `render_glyph_contract.rs`, `render_glyphs.rs`,
  `render_text.rs`, `render_wide.rs`, `scroll_render.rs`) marcadas con
  `#![cfg(feature = "kernel")]`.
- `docs/` contiene documentación bilingüe EN/ES más `docs/README.md`.

## Comandos

Desde la raíz del repositorio:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo check --no-default-features
cargo test --no-default-features
```

## CI

`.github/workflows/ci.yml` corre en pushes a `main` y pull requests con permiso
`contents: read` sobre `ubuntu-latest`. Instala Rust 1.100.0 con `rustfmt` y
`clippy`, y ejecuta el chequeo de formato, clippy con `-D warnings`, las pruebas
por defecto y el chequeo y las pruebas con `--no-default-features`. Las acciones
de checkout y toolchain están fijadas por SHA, espejo del workflow de `libs/`.

`deny.toml` es espejo de `libs/deny.toml`: permite solo `GPL-3.0-or-later`, ignora
crates privados del workspace, niega versiones duplicadas y avisos yanked.

## Pruebas

Las pruebas de integración importan mediante `corvnox_render` (más `corvnox_kernel`
y `corvnox_types` solo en las suites condicionadas al kernel). Cubren límites de
superficie, cabecera/bytes PPM y errores del sink, validación de métricas, el
contrato `FrameView` falso sin kernel (fondos, paleta, celdas anchas/continuación/
vacías, atributos ocultos, visibilidad/estilo/color del cursor, tema y capas de
imagen, seguridad para objetos de `Renderer`, guarda de tamaño excesivo),
dimensiones y resize, inmutabilidad del terminal, fondo vacío y OSC 11, píxeles de
glifos ASCII con hash de snapshot fijo, colores SGR/OSC, reverse/hidden/dim/bold/
underline/strike, fallback CJK ancho y fondos de continuación, glifos de
reemplazo no ASCII, fuentes de glifos, capas de imagen y visibilidad, posición y
estilos de cursor. `alpha_channel.rs` cubre el almacenamiento empaquetado de
`Surface::rgba()`, fondos por defecto transparentes, píxeles opacos explícitos/
reverse/cursor y glifos con alfa de cobertura. `render_sprites.rs` cubre
defaults/accessors de `RenderOptions`, geometría de box drawing/bloques/braille
dimensionada por celda, conexión en bordes con varios tamaños y fallback a
`GlyphSource`/bitmap al desactivar opciones. Las pruebas usan entrada determinista
y no usan reloj, sistema de archivos ni red.

## Cabeceras de licencia

Cada archivo fuente y de prueba empieza con
`// SPDX-License-Identifier: GPL-3.0-or-later`. `LICENSE` es el texto completo de
GNU GPL v3; `NOTICE` declara la concesión GPL-3.0-or-later. La documentación es
CC-BY-SA-4.0 salvo que se indique otra cosa.
