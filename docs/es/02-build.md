# Compilación y pruebas

## Toolchain y edición

- Toolchain `1.100.0` fijado en `rust-toolchain.toml` (`rustfmt`, `clippy`,
  perfil minimal).
- Edición 2024; MSRV `rust-version = "1.100"`.
- Lints: `unsafe_code = "forbid"`, `clippy::all = "warn"` en `Cargo.toml`;
  `src/lib.rs` además tiene `#![no_std]`, `#![forbid(unsafe_code)]` y
  `#![warn(missing_docs)]`.
- Sin paquetes de crates.io. Dependencias git:
  `corvnox-kernel = { git = "https://github.com/corvnox/kernel" }` y
  `corvnox-types = { git = "https://github.com/corvnox/libs" }`.
- `Cargo.lock` se versiona en la raíz del repositorio y fija las revisiones git.

## Estructura

- `src/` sigue RFMT: carpetas de responsabilidad `surface/`, `font/`, `style/`,
  `software/`; los `mod.rs` son solo cableado; los archivos fuente quedan por
  debajo de 200 líneas.
- `tests/` contiene cinco archivos de integración: `surface_and_ppm.rs`,
  `render_contract.rs`, `render_text.rs`, `render_wide.rs`, `render_cursor.rs`.
- `docs/` contiene documentación bilingüe EN/ES más `docs/README.md`.

## Comandos

Desde la raíz del repositorio:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## CI

`.github/workflows/ci.yml` corre en pushes a `main` y pull requests con permiso
`contents: read` sobre `ubuntu-latest`. Instala Rust 1.100.0 con `rustfmt` y
`clippy`, y ejecuta el chequeo de formato, clippy con `-D warnings` y
`cargo test --workspace`. Las acciones de checkout y toolchain están fijadas por
SHA, espejo del workflow de `libs/`.

`deny.toml` es espejo de `libs/deny.toml`: permite solo `GPL-3.0-or-later`, ignora
crates privados del workspace, niega versiones duplicadas y avisos yanked.

## Pruebas

Las pruebas de integración importan mediante `corvnox_render` (más
`corvnox_kernel` y `corvnox_types` para preparar el estado). Cubren límites de
superficie, cabecera/bytes PPM y errores del sink, validación de métricas,
dimensiones y resize, la guarda de tamaño excesivo, inmutabilidad del terminal,
fondo vacío y OSC 11, píxeles de glifos ASCII con hash de snapshot fijo, colores
SGR/OSC, reverse/hidden/dim/bold/underline/strike, fallback CJK ancho y fondos de
continuación, glifos de reemplazo no ASCII, y visibilidad, posición y estilos de
cursor. Las pruebas usan entrada determinista y no usan reloj, sistema de archivos
ni red.

## Cabeceras de licencia

Cada archivo fuente y de prueba empieza con
`// SPDX-License-Identifier: GPL-3.0-or-later`. `LICENSE` es el texto completo de
GNU GPL v3; `NOTICE` declara la concesión GPL-3.0-or-later. La documentación es
CC-BY-SA-4.0 salvo que se indique otra cosa.
