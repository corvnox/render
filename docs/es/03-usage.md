# Uso de corvnox-render
[English](../en/03-usage.md) | Español
Añade `corvnox-render` y, para la característica `kernel` por defecto, `corvnox-kernel` y `corvnox-types`:
```toml
[dependencies]
corvnox-render = { git = "https://github.com/corvnox/render" }
corvnox-kernel = { git = "https://github.com/corvnox/kernel" }
corvnox-types = { git = "https://github.com/corvnox/libs", package = "corvnox-types" }
```
Para compilaciones sin kernel usa `default-features = false` e implementa
`FrameView`.
## Renderizar un terminal a PPM (característica `kernel`)
```rust
use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, SoftwareRenderer};
let mut terminal = Terminal::new(TerminalConfig::new(40, 4));
terminal.feed(b"\x1b[?25l");
terminal.feed_str("hola, corvnox\r\n");
terminal.feed(b"\x1b[1;38;2;10;200;30;48;5;236msoftware\x1b[0m");
let renderer = SoftwareRenderer::new(CellMetrics::default());
let surface = renderer.render(&terminal).expect("render"); // 320x64
let ppm = surface.to_ppm().expect("encode ppm");
```
`render_themed`, `render_themed_with_images`, `render_with_glyphs` y
`render_with_glyphs_and_images` aceptan `&Terminal` bajo `kernel`. La librería sigue siendo
`no_std`; el anfitrión posee `std::fs` y el streaming opcional con `PpmSink`.
## Renderizar una vista propia o mediante el trait `Renderer`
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
`SoftwareRenderer` expone además `render_view_themed`, `render_frame(view, theme, images)` y
`render_frame_with_glyphs(view, theme, &mut source, images)`. `CellExtent` distingue celdas
`Narrow`, `Wide` y `Continuation`; las anchas ocupan dos columnas.
## Opciones de sprites y salida alfa
```rust
use corvnox_render::{CellMetrics, RenderOptions, SoftwareRenderer};
let mut renderer = SoftwareRenderer::with_options(
    CellMetrics::default(),
    RenderOptions {
        prefer_font: false,   // false: sprites primero; true: glifo de fuente
        box_drawing: true,    // geometría U+2500..=257F
        block_elements: true, // geometría U+2580..=259F
        braille: false,       // U+2800..=28FF vuelve a fuente de glifos/bitmap
    },
);
let mut options = renderer.options(); options.braille = true;
renderer.set_options(options);
let surface = renderer.render(&terminal).expect("render");
assert_eq!(surface.rgba().len(), surface.pixels().len() * 4); // RGBA directo
let _alpha = surface.rgba()[3]; // 0 para el fondo transparente por defecto
```
Los sprites usan el tamaño real de celda y ganan a `GlyphSource`/fuente por
defecto; `prefer_font = true` prefiere el glifo de la fuente (sprites como
fallback). Sombras `░▒▓` con dithering global sin costuras, trazos de caja por
eje (horizontal ~2 px, vertical 1 px) y braille con `div_ceil(2)` de alto.
`pixels()`/`as_slice()` y PPM siguen en RGB; fondos explícitos, reverse, cursor,
selección y bitmap son alfa `255`; cobertura e imágenes conservan su alfa (fondo por defecto `0`).
## Métricas y errores personalizados
```rust
use corvnox_render::{CellMetrics, RenderError, SoftwareRenderer};
fn render_custom(view: &impl corvnox_render::FrameView) -> Result<corvnox_render::Surface, RenderError> {
    let metrics = CellMetrics::new(6, 12, 4)?; // ancho = 8 + cols*6, alto = 8 + rows*12
    SoftwareRenderer::new(metrics).render_view(view)
}
```
`CellMetrics::new` devuelve `RenderError::InvalidMetrics` con dimensiones de celda
cero; la salida demasiado grande devuelve `RenderError::TooLarge`. `Surface`
expone `pixel`/`set_pixel` con límites, `pixels`, `rgba`, `as_slice`, `to_ppm` y
`write_ppm`.
## Notas de comportamiento
- Los colores se resuelven desde la paleta/valores por defecto de la vista al
  renderizar; `Theme` sobrescribe fondo, primer plano y cursor si se indica.
- El renderizado es de solo lectura y determinista; itálica y parpadeo se ignoran.
- Los clústeres no ASCII no gestionados como sprites usan la caja de reemplazo.
- Las capas de imagen se dibujan sobre los fondos y bajo glifos, decoraciones y
  cursor.
