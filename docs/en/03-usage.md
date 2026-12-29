# Using corvnox-render
English | [Español](../es/03-usage.md)
Add `corvnox-render` and, for the default `kernel` feature, `corvnox-kernel` and
`corvnox-types`:
```toml
[dependencies]
corvnox-render = { git = "https://github.com/corvnox/render" }
corvnox-kernel = { git = "https://github.com/corvnox/kernel" }
corvnox-types = { git = "https://github.com/corvnox/libs", package = "corvnox-types" }
```
For kernel-free builds use `default-features = false` and implement `FrameView`.
## Render a terminal to PPM (`kernel` feature)
```rust
use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, SoftwareRenderer};

let mut terminal = Terminal::new(TerminalConfig::new(40, 4));
terminal.feed(b"\x1b[?25l");
terminal.feed_str("hello, corvnox\r\n");
terminal.feed(b"\x1b[1;38;2;10;200;30;48;5;236msoftware\x1b[0m");
let renderer = SoftwareRenderer::new(CellMetrics::default());
let surface = renderer.render(&terminal).expect("render"); // 320x64
let ppm = surface.to_ppm().expect("encode ppm");
```
`render_themed`, `render_themed_with_images`, `render_with_glyphs`, and
`render_with_glyphs_and_images` accept `&Terminal` under `kernel`. The library
stays `no_std`; the host owns `std::fs` and optional `PpmSink` streaming.
## Render a custom view or through the `Renderer` trait
```rust
use corvnox_render::{
    Attrs, CellExtent, CellMetrics, CellPos, CellView, CursorView, FrameView, Renderer, Rgb8,
    SoftwareRenderer, Theme,
};
struct Snapshot;
impl FrameView for Snapshot {
    fn cols(&self) -> usize { 2 }
    fn rows(&self) -> usize { 1 }
    fn cell(&self, row: usize, col: usize) -> Option<CellView<'_>> {
        if row != 0 || col >= 2 { return None; }
        let text = if col == 0 { "A" } else { "B" };
        Some(CellView::new(Attrs::default(), CellExtent::Narrow, Some(text)))
    }
    fn default_fg(&self) -> Rgb8 { Rgb8::new(220, 220, 220) }
    fn default_bg(&self) -> Rgb8 { Rgb8::new(16, 18, 24) }
    fn palette_color(&self, _index: u8) -> Rgb8 { Rgb8::default() }
    fn cursor(&self) -> CursorView {
        CursorView::new(CellPos::new(0, 0), 0, Rgb8::new(255, 255, 255), false)
    }
}
let renderer = SoftwareRenderer::new(CellMetrics::default());
let surface = renderer.render_view(&Snapshot).expect("render view");
let backend: &dyn Renderer = &renderer;
let frame = backend.render_frame(&Snapshot, Theme::default(), &[]).expect("trait");
assert_eq!(surface, frame);
```
`SoftwareRenderer` also exposes `render_view_themed`, `render_frame(view, theme,
images)`, and `render_frame_with_glyphs(view, theme, &mut source, images)`.
`CellExtent` distinguishes `Narrow`, `Wide`, and `Continuation`; wide cells span
two columns.
## Sprite options and alpha output
```rust
use corvnox_render::{CellMetrics, RenderOptions, SoftwareRenderer};
let mut renderer = SoftwareRenderer::with_options(
    CellMetrics::default(),
    RenderOptions {
        prefer_font: false,   // false: sprites first; true: font glyph first
        box_drawing: true,    // U+2500..=257F geometry
        block_elements: true, // U+2580..=259F geometry
        braille: false,       // U+2800..=28FF fall back to glyph source/bitmap
    },
);
let mut options = renderer.options(); options.braille = true;
renderer.set_options(options);
let surface = renderer.render(&terminal).expect("render");
assert_eq!(surface.rgba().len(), surface.pixels().len() * 4); // straight RGBA
let _alpha = surface.rgba()[3]; // 0 for the default transparent background
```
Sprites use real cell size and win over `GlyphSource`/font by default;
`prefer_font = true` prefers the font glyph with sprites as fallback. Shades
`░▒▓` dither globally (no seams), box strokes scale per axis (horizontal ~2 px,
vertical 1 px), braille dots use `div_ceil(2)` height. `pixels()`/`as_slice()`
and PPM stay RGB; explicit backgrounds, reverse, cursor, selection and bitmap
glyphs are alpha `255`; coverage glyphs/images keep their alpha (background `0`).
## Custom metrics and errors
```rust
use corvnox_render::{CellMetrics, RenderError, SoftwareRenderer};
fn render_custom(view: &impl corvnox_render::FrameView) -> Result<corvnox_render::Surface, RenderError> {
    let metrics = CellMetrics::new(6, 12, 4)?; // width = 8 + cols*6, height = 8 + rows*12
    SoftwareRenderer::new(metrics).render_view(view)
}
```
`CellMetrics::new` returns `RenderError::InvalidMetrics` for zero cell dimensions;
oversized output returns `RenderError::TooLarge`. `Surface` exposes bounds-checked
`pixel`/`set_pixel`, `pixels`, `rgba`, `as_slice`, `to_ppm`, and `write_ppm`.
## Behavioral notes
- Colors resolve from the view palette/defaults at render time; `Theme` overrides
  background, foreground, and cursor when set.
- Rendering is read-only and deterministic; italic and blink are ignored.
- Non-ASCII clusters not handled as sprites use the replacement box glyph.
- Image layers draw over backgrounds and beneath glyphs, decorations, and cursor.
