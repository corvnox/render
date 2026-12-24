# Using corvnox-render

English | [Español](../es/03-usage.md)

Add `corvnox-render` and its dependencies:

```toml
[dependencies]
corvnox-render = { git = "https://github.com/corvnox/render" }
corvnox-kernel = { git = "https://github.com/corvnox/kernel" }
corvnox-types = { git = "https://github.com/corvnox/libs", package = "corvnox-types" }
```

## Render a terminal to PPM

```rust
use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, SoftwareRenderer};

fn main() {
    let mut terminal = Terminal::new(TerminalConfig::new(40, 4));
    terminal.feed(b"\x1b[?25l"); // hide cursor for a clean frame
    terminal.feed_str("hello, corvnox\r\n");
    terminal.feed(b"\x1b[1;38;2;10;200;30;48;5;236msoftware\x1b[0m");

    let renderer = SoftwareRenderer::new(CellMetrics::default());
    let surface = renderer.render(&terminal).expect("render");

    // Default metrics: 8x16 cells, no padding -> 320x64 pixels.
    assert_eq!((surface.width(), surface.height()), (320, 64));
    assert_eq!(surface.pixel(0, 0), Some(terminal.screen().default_bg()));

    let ppm = surface.to_ppm().expect("encode ppm");
    std::fs::write("frame.ppm", ppm).expect("write ppm");
}
```

The library is `no_std` and writes no files; the host owns `std::fs`. Use
`write_ppm` with a custom `PpmSink` to stream rows elsewhere.

## Custom metrics and padding

```rust
use corvnox_render::{CellMetrics, RenderError, SoftwareRenderer};

fn render_custom(
    terminal: &corvnox_kernel::Terminal,
) -> Result<corvnox_render::Surface, RenderError> {
    let metrics = CellMetrics::new(6, 12, 4)?; // 6x12 cells, 4 px padding
    SoftwareRenderer::new(metrics).render(terminal)
    // width = 4*2 + cols*6, height = 4*2 + rows*12
}
```

`CellMetrics::new` returns `RenderError::InvalidMetrics` for zero cell width or
height. Oversized output returns `RenderError::TooLarge`:

```rust
use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, RenderError, SoftwareRenderer};

let terminal = Terminal::new(TerminalConfig::new(4096, 2048));
let renderer = SoftwareRenderer::new(CellMetrics::default());
assert_eq!(renderer.render(&terminal), Err(RenderError::TooLarge));
```

## Surface and PPM byte access

```rust
use corvnox_render::{Rgb8, Surface};

let mut surface = Surface::new(2, 1, Rgb8::new(0, 0, 0)).unwrap();
assert!(surface.set_pixel(0, 0, Rgb8::new(255, 0, 0)));
assert!(!surface.set_pixel(2, 0, Rgb8::new(0, 255, 0))); // out of bounds
assert_eq!(surface.pixel(0, 0), Some(Rgb8::new(255, 0, 0)));
assert_eq!(surface.as_slice().len(), 2);

let ppm = surface.to_ppm().unwrap();
assert_eq!(&ppm[..11], b"P6\n2 1\n255\n");
assert_eq!(&ppm[11..], &[255, 0, 0, 0, 0, 0]);
```

## Behavioral notes

- Colors resolve from the kernel palette at render time, including OSC 4 palette
  changes and OSC 10/11 default fg/bg.
- Rendering is read-only and deterministic: the same terminal state produces the
  same pixels. Blink and italic are ignored; cursor blink is static.
- Non-ASCII clusters use a replacement box glyph; wide cells draw across two
  cells. ASCII uses the built-in 5x7 bitmap font.
