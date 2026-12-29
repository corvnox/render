# Especificación de corvnox-render
[English](../en/01-specification.md) | Español
## Responsabilidades
Convertir una vista de cuadro de solo lectura en una superficie RGB renderizada
por software más un canal alfa directo paralelo. El crate es `#![no_std]`, usa
`alloc`, prohíbe `unsafe` y no hace ventanas, GPU, SO, archivos, fuentes ni muta el terminal.
## Diseño de módulos (RFMT)
`src/lib.rs` es solo cableado de entrada; los archivos `mod.rs` declaran hijos y
curan reexportaciones.
| Ruta | Responsabilidad |
|---|---|
| `src/error.rs` | `RenderError` (`TooLarge`, `InvalidMetrics`, `WriteFailed`) |
| `src/metrics.rs` | `CellMetrics`: `cell_width`, `cell_height`, `padding`; por defecto 8x16, padding 0 |
| `src/options.rs` | `RenderOptions`: `prefer_font` (`false` por defecto), `box_drawing`, `block_elements`, `braille` (`true` por defecto) |
| `src/frame/` | `FrameView`, `CellView`, `CellExtent`, `CursorView`; `scroll.rs` mapeo de viewport; adaptador `kernel.rs` |
| `src/renderer.rs` | Trait `Renderer` neutral del backend y seguro para objetos |
| `src/surface/` | `Surface` RGB + RGBA directo paralelo, `pixels.rs`, `blend.rs`, `rows.rs`, `PpmSink`, PPM P6 |
| `src/font/` | `Glyph` 8x8, tabla ASCII 5x7, glifo de reemplazo, selección, contrato `GlyphSource` |
| `src/style/` | Resolución de paleta y atributos sobre `FrameView` |
| `src/software/` | `SoftwareRenderer`, pipeline, fondos, contenido, cobertura, decoraciones, cursor, raster, imágenes, geometría `sprites/`, `kernel.rs`, `scroll.rs` |
## Contratos y características
- `FrameView`: `cols()`, `rows()`, `cell(row, col) -> Option<CellView<'_>>`,
  `default_fg()`, `default_bg()`, `palette_color(index)`, `cursor() ->
  CursorView`; por defecto `scroll_offset() -> usize` (`0`), `scrollback_len() ->
  usize` (`0`), `scrollback_cell(row, col) -> Option<CellView<'_>>` (`None`; fila
  `0` = fila histórica más antigua retenida), `row_wrapped(row) -> bool`
  (`false`). Seguro para objetos y de solo lectura; no menciona tipos del kernel.
- `CellView<'a>`: `attrs() -> Attrs`, `extent() -> CellExtent` (`Narrow`, `Wide`,
  `Continuation`), `is_wide()`, `is_continuation()`, `is_blank()`, `text() ->
  Option<&'a str>`; constructores `new(attrs, extent, text)`, `blank(attrs)`,
  `continuation(attrs)`. `CursorView`: `position: CellPos`, `style: u8`,
  `color: Rgb8`, `visible: bool`.
- `Renderer`: trait seguro para objetos con `render_frame(&dyn FrameView, Theme,
  &[ImageLayer])` y `render_frame_with_glyphs(&dyn FrameView, Theme, &mut dyn
  GlyphSource, &[ImageLayer])`, ambos devuelven `Result<Surface, RenderError>`.
- La característica `kernel` (por defecto) añade `corvnox-kernel`,
  `KernelView<'a>` sobre `Screen` + `Modes` con `with_scroll_offset(offset)`,
  `impl FrameView for Terminal` y métodos de terminal de `SoftwareRenderer`:
  `render`, `render_themed`, `render_themed_with_images`, `render_with_glyphs`,
  `render_with_glyphs_and_images`, `render_scrolled`, `render_scrolled_themed`.
## API pública
- `Surface`: `new(width, height, fill) -> Result<Surface, RenderError>` (RGB
  lleno con `fill`, alfa `0`), `width()`, `height()`, `pixels()`, `as_slice()`,
  `rgba() -> &[u8]` (RGBA directo, `width * height * 4`), `pixel(x, y) ->
  Option<Rgb8>`, `set_pixel(x, y, color) -> bool` (fija alfa `255`),
  `write_ppm(&mut impl PpmSink)`, `to_ppm()`. El almacenamiento es un
  `Vec<Rgb8>` privado en orden de filas más un búfer `Vec<u8>` RGBA paralelo.
- `PpmSink`: `write_all(&mut self, bytes) -> Result<(), RenderError>`, implementado
  para `Vec<u8>`; la salida es `P6\n{width} {height}\n255\n` y filas RGB.
- `CellMetrics`: `DEFAULT`, `new(width, height, padding)` (rechaza ancho o alto de
  celda cero), getters y `Default`. `RenderOptions`: `prefer_font` (`false`),
  `box_drawing`, `block_elements`, `braille` (`true`), `Copy`, `Default`.
- `SoftwareRenderer`: `new(metrics)`, `with_options(metrics, options)`,
  `metrics()`, `options()`, `set_options(options)`; métodos de vista `render_view`,
  `render_view_themed`, `render_frame`, `render_frame_with_glyphs`; métodos de
  terminal bajo `kernel` listados arriba.
- `Theme`: sobrescrituras opcionales `background`, `foreground`, `cursor` con
  retornos `*_or`. `GlyphMetrics`, `GlyphBitmap<'a>`, `GlyphSource` mantienen su
  contrato. `ImageLayer`: rectángulo destino RGBA8 con alfa directo.
- Reexportaciones: `AttrFlags`, `Attrs`, `CellPos`, `ColorSpec`, `Rgb8`,
  `RenderOptions`, `UnderlineStyle`. Límites: 16384 px por eje, 64 Mi píxeles
  totales; desbordamiento o violación devuelve `RenderError::TooLarge`.
## Reglas de renderizado
1. Las dimensiones son `2 * padding + cols * cell_width` por `2 * padding + rows *
   cell_height` desde `FrameView::cols/rows`, con aritmética verificada.
2. La superficie se llena inicialmente con `theme.background_or(view.default_bg())`
   con alfa `0`. Las celdas llevan alfa `255` cuando el fondo es explícito
   (`ColorSpec::Rgb`/`Indexed` o intercambiado por `REVERSE`); cursor, píxeles de
   selección, glifos bitmap incorporados, decoraciones y sprites geométricos son
   opacos.
3. Mapeo de viewport: con `o = min(view.scroll_offset(), view.scrollback_len())`,
   la fila `r < o` resuelve a `scrollback_cell(scrollback_len - o + r, col)` y
   `r >= o` a la activa `cell(r - o, col)`. Offset `0` conserva la grilla activa;
   el historial usa la misma resolución de estilo/paleta, tramos anchos,
   decoraciones y atributos. El cursor se dibuja solo con `o == 0`.
4. Pasada de fondo: cada celda de viewport, incluidas continuaciones, llena su
   rectángulo con el fondo resuelto. `ColorSpec::Default` usa `default_fg`/
   `default_bg`; `Indexed(n)` usa `view.palette_color(n)`; `Rgb` es literal.
5. Pasada de contenido: se omiten continuaciones y celdas vacías. Un clúster de
   un punto de código en un rango activo dibuja geometría exacta salvo con
   `prefer_font` (glifo de la fuente primero, sprites si no da glifo): box
   drawing `U+2500..=257F`, bloques/sombras `U+2580..=259F`, braille
   `U+2800..=28FF`. Con la opción apagada vuelve a `GlyphSource` y al bitmap;
   `U+2800` es sprite vacío. Sombras `░▒▓` con dithering global sin costuras,
   trazos de caja escalados por eje (horizontal ~2 px, vertical 1 px), puntos
   braille con `div_ceil(2)` de alto; el resto usa glifos 5x7 `0x20..=0x7E` o
   caja de reemplazo, cobertura compone alfa y celdas anchas ocupan dos.
6. Atributos: `REVERSE`, `DIM`, doble trazo en negrita, `HIDDEN`, `STRIKETHROUGH`,
   `OVERLINE`, estilos de subrayado (simple, doble, ondulado, punteado,
   discontinuo). `ITALIC` y `BLINK` se ignoran.
7. Cursor (visible y con offset efectivo `0`): celda en `position`. Estilos 0/1/2
   invierten; 3/4 dibujan subrayado inferior; 5/6 dibujan barra izquierda;
   desconocidos actúan como bloque. Color: `theme.cursor_or(cursor.color)`;
   parpadeo ignorado.
8. Las capas de imagen se componen en orden tras los fondos y antes de glifos,
   decoraciones y cursor, conservando su alfa. El renderizado lee solo la vista.
## No-objetivos
Sin ventanas/presentación, backend GPU/wgpu, archivos o descubrimiento de fuentes, shaping,
glifos con conciencia de grafemas, síntesis de itálica, parpadeo, redibujado parcial por
damage ni viewport: los hosts poseen offset, entrada y overlays.
