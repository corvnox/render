# Uso de corvnox-render

[English](../en/03-usage.md) | Español

Añade `corvnox-render` y sus dependencias:

```toml
[dependencies]
corvnox-render = { git = "https://github.com/corvnox/render" }
corvnox-kernel = { git = "https://github.com/corvnox/kernel" }
corvnox-types = { git = "https://github.com/corvnox/libs", package = "corvnox-types" }
```

## Renderizar un terminal a PPM

```rust
use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, SoftwareRenderer};

fn main() {
    let mut terminal = Terminal::new(TerminalConfig::new(40, 4));
    terminal.feed(b"\x1b[?25l"); // oculta el cursor para un cuadro limpio
    terminal.feed_str("hola, corvnox\r\n");
    terminal.feed(b"\x1b[1;38;2;10;200;30;48;5;236msoftware\x1b[0m");

    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let surface = renderer.render(&terminal).expect("render");

    // Métricas por defecto: celdas 8x16, sin padding -> 320x64 píxeles.
    assert_eq!((surface.width(), surface.height()), (320, 64));
    assert_eq!(surface.pixel(0, 0), Some(terminal.screen().default_bg()));

    let ppm = surface.to_ppm().expect("encode ppm");
    std::fs::write("frame.ppm", ppm).expect("write ppm");
}
```

La librería es `no_std` y no escribe archivos; el anfitrión posee `std::fs`. Usa
`write_ppm` con un `PpmSink` propio para transmitir filas a otro destino.

## Métricas y padding personalizados

```rust
use corvnox_render::{CellMetrics, RenderError, SoftwareRenderer};

fn render_custom(
    terminal: &corvnox_kernel::Terminal,
) -> Result<corvnox_render::Surface, RenderError> {
    let metrics = CellMetrics::new(6, 12, 4)?; // celdas 6x12, padding 4 px
    SoftwareRenderer::new(metrics).render(terminal)
    // width = 4*2 + cols*6, height = 4*2 + rows*12
}
```

`CellMetrics::new` devuelve `RenderError::InvalidMetrics` con ancho o alto de
celda cero. La salida demasiado grande devuelve `RenderError::TooLarge`:

```rust
use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, RenderError, SoftwareRenderer};

let terminal = Terminal::new(TerminalConfig::new(4096, 2048));
let renderer = SoftwareRenderer::new(CellMetrics::default());
assert_eq!(renderer.render(&terminal), Err(RenderError::TooLarge));
```

## Acceso a superficie y bytes PPM

```rust
use corvnox_render::{Rgb8, Surface};

let mut surface = Surface::new(2, 1, Rgb8::new(0, 0, 0)).unwrap();
assert!(surface.set_pixel(0, 0, Rgb8::new(255, 0, 0)));
assert!(!surface.set_pixel(2, 0, Rgb8::new(0, 255, 0))); // fuera de límites
assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(255, 0, 0)));
assert_eq!(surface.as_slice().len(), 2);

let ppm = surface.to_ppm().unwrap();
assert_eq!(&ppm[..11], b"P6\n2 1\n255\n");
assert_eq!(&ppm[11..], &[255, 0, 0, 0, 0, 0]);
```

## Notas de comportamiento

- Los colores se resuelven desde la paleta del kernel al renderizar, incluidos
  cambios de paleta OSC 4 y colores por defecto fg/bg OSC 10/11.
- El renderizado es de solo lectura y determinista; el mismo estado produce los
  mismos píxeles. Itálica y parpadeo se ignoran; el parpadeo del cursor es
  estático.
- Los clústeres no ASCII usan un glifo de caja de reemplazo; las celdas anchas
  dibujan en dos celdas. ASCII usa la fuente bitmap 5x7 incorporada.
