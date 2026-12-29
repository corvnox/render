# Especificación de corvnox-render

[English](../en/01-specification.md) | Español
## Responsabilidades
Convertir una vista de cuadro de solo lectura en una superficie RGB renderizada
por software. El crate es `#![no_std]`, usa `alloc`, prohíbe `unsafe` y no
realiza ventanas, GPU, sistema operativo, sistema de archivos, descubrimiento de
fuentes ni mutación del estado del terminal.

## Diseño de módulos (RFMT)
`src/lib.rs` es solo cableado de entrada; los archivos `mod.rs` declaran hijos y
curan reexportaciones.

| Ruta | Responsabilidad |
|---|---|
| `src/error.rs` | `RenderError` (`TooLarge`, `InvalidMetrics`, `WriteFailed`) |
| `src/metrics.rs` | `CellMetrics`: `cell_width`, `cell_height`, `padding`; por defecto 8x16, padding 0 |
| `src/frame/` | `FrameView`, `CellView`, `CellExtent`, `CursorView`; `scroll.rs` mapeo de viewport; adaptador `kernel.rs` |
| `src/renderer.rs` | Trait `Renderer` neutral del backend y seguro para objetos |
| `src/surface/` | `Surface`, píxeles verificados, `PpmSink`, escritor PPM P6 |
| `src/font/` | `Glyph` 8x8, tabla ASCII 5x7, glifo de reemplazo, selección, contrato `GlyphSource` |
| `src/style/` | Resolución de paleta y atributos sobre `FrameView` |
| `src/software/` | `SoftwareRenderer`, pipeline, fondos, contenido, cobertura, decoraciones, cursor, raster, imágenes, métodos de terminal en `kernel.rs`, métodos con scroll en `scroll.rs` |

## Contratos y características
- `FrameView`: `cols()`, `rows()`, `cell(row, col) -> Option<CellView<'_>>`,
  `default_fg()`, `default_bg()`, `palette_color(index)`, `cursor() ->
  CursorView`. Métodos de scrollback por defecto: `scroll_offset() -> usize`
  (`0`), `scrollback_len() -> usize` (`0`), `scrollback_cell(row, col) ->
  Option<CellView<'_>>` (`None`; fila `0` = fila histórica más antigua
  retenida), `row_wrapped(row) -> bool` (`false`; fila de viewport). Seguro para
  objetos y de solo lectura; no menciona tipos del kernel.
- `CellView<'a>`: `attrs() -> Attrs`, `extent() -> CellExtent` (`Narrow`, `Wide`,
  `Continuation`), `is_wide()`, `is_continuation()`, `is_blank()`, `text() ->
  Option<&'a str>`; constructores `new(attrs, extent, text)`, `blank(attrs)`,
  `continuation(attrs)`.
- `CursorView`: `position: CellPos`, `style: u8`, `color: Rgb8`, `visible: bool`.
- `Renderer`: trait seguro para objetos con `render_frame(&dyn FrameView, Theme,
  &[ImageLayer])` y `render_frame_with_glyphs(&dyn FrameView, Theme, &mut dyn
  GlyphSource, &[ImageLayer])`, ambos devuelven `Result<Surface, RenderError>`.
  `SoftwareRenderer` lo implementa.
- La característica `kernel` (por defecto) añade `corvnox-kernel`, `KernelView<'a>` sobre
  `Screen` + `Modes` con `with_scroll_offset(offset)` (acotado al historial; pantalla alt
  queda en `0`), `impl FrameView for Terminal` (offset `0`) y métodos de terminal de
  `SoftwareRenderer`: `render`, `render_themed`, `render_themed_with_images`,
  `render_with_glyphs`, `render_with_glyphs_and_images`, `render_scrolled`,
  `render_scrolled_themed`. Sin `kernel` solo se requiere `corvnox-types`.

## API pública
- `Surface`: `new(width, height, fill) -> Result<Surface, RenderError>`,
  `width()`, `height()`, `pixels()`, `as_slice()`, `pixel(x, y) ->
  Option<Rgb8>`, `set_pixel(x, y, color) -> bool`, `write_ppm(&mut impl
  PpmSink) -> Result<(), RenderError>`, `to_ppm() -> Result<Vec<u8>,
  RenderError>`. Los píxeles son un `Vec<Rgb8>` privado en orden de filas.
- `PpmSink`: `write_all(&mut self, bytes) -> Result<(), RenderError>`, implementado
  para `Vec<u8>`; la salida es `P6\n{width} {height}\n255\n` y filas RGB.
- `CellMetrics`: `DEFAULT`, `new(width, height, padding)` (rechaza ancho o alto de
  celda cero), getters y `Default`.
- `SoftwareRenderer`: `new(metrics)`, `metrics()`; métodos de vista `render_view`,
  `render_view_themed`, `render_frame`, `render_frame_with_glyphs`; métodos de
  terminal bajo `kernel` listados arriba, donde `render_scrolled(terminal, offset)`
  y `render_scrolled_themed(terminal, offset, theme)` envuelven `KernelView`.
- `Theme`: sobrescrituras opcionales `background`, `foreground`, `cursor` con
  retornos `*_or`. `GlyphMetrics`, `GlyphBitmap<'a>`, `GlyphSource` mantienen su
  contrato. `ImageLayer`: rectángulo destino RGBA8 con alfa directo.
- Reexportaciones: `AttrFlags`, `Attrs`, `CellPos`, `ColorSpec`, `Rgb8`,
  `UnderlineStyle`. Límites: 16384 px por eje, 64 Mi píxeles totales; el
  desbordamiento o violación devuelve `RenderError::TooLarge`.

## Reglas de renderizado
1. Las dimensiones son `2 * padding + cols * cell_width` por `2 * padding + rows *
   cell_height` desde `FrameView::cols/rows`, con aritmética verificada.
2. La superficie se llena inicialmente con `theme.background_or(view.default_bg())`.
3. Mapeo de viewport: con `o = min(view.scroll_offset(), view.scrollback_len())`, la fila de
   viewport `r < o` resuelve a `scrollback_cell(scrollback_len - o + r, col)` y `r >= o` a la
   activa `cell(r - o, col)`. Offset `0` conserva la grilla activa exactamente; celdas históricas
   usan la misma resolución de estilo/paleta, tramos anchos, decoraciones y atributos. El cursor
   se dibuja solo con `o == 0` y se oculta con offset efectivo positivo.
4. Pasada de fondo: cada celda de viewport, incluidas continuaciones, llena su
   rectángulo con el fondo resuelto. `ColorSpec::Default` usa `default_fg`/
   `default_bg`; `Indexed(n)` usa `view.palette_color(n)`; `Rgb` es literal.
5. Pasada de contenido: se omiten continuaciones y celdas vacías. El resto usa
   `CellView::text()`; ASCII imprimible aislado (`0x20..=0x7E`) usa el glifo 5x7
   incorporado; otros clústeres usan la caja de reemplazo. Las celdas anchas
   dibujan en dos celdas, recortadas a las columnas restantes.
6. Atributos: `REVERSE`, `DIM`, doble trazo en negrita, `HIDDEN`, `STRIKETHROUGH`,
   `OVERLINE`, estilos de subrayado (simple, doble, ondulado, punteado,
   discontinuo). `ITALIC` y `BLINK` se ignoran.
7. Cursor (visible y con offset efectivo de scroll `0`): celda en `position`.
   Estilos 0/1/2 invierten; 3/4 dibujan subrayado inferior; 5/6 dibujan barra
   izquierda; desconocidos actúan como bloque. Color: `theme.cursor_or(cursor.color)`;
   el parpadeo se ignora.
8. Las capas de imagen se componen en orden tras los fondos y antes de glifos,
   decoraciones y cursor. El renderizado lee solo la vista de cuadro.

## No-objetivos
Sin ventanas ni presentación, backend GPU/wgpu, archivos o descubrimiento de fuentes, shaping,
glifos con conciencia de grafemas, síntesis de itálica, parpadeo, cursor animado, redibujado
parcial por damage, superposiciones de selección ni integración de viewport/rueda/barra de
scroll de ventana: los hosts poseen offset, entrada y superposiciones; el renderer dibuja la vista.
