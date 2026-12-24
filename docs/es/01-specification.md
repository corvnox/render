# Especificación de corvnox-render

## Responsabilidades

Convertir una vista de pantalla del kernel de solo lectura en una superficie RGB
renderizada por software. El crate es `#![no_std]`, usa `alloc`, prohíbe `unsafe`
y no realiza ventanas, GPU, sistema operativo, sistema de archivos,
descubrimiento de fuentes ni mutación del estado del terminal.

## Diseño de módulos (RFMT)

`src/lib.rs` es solo cableado de entrada; los archivos `mod.rs` declaran hijos y
curan reexportaciones.

| Ruta | Responsabilidad |
|---|---|
| `src/error.rs` | `RenderError` (`TooLarge`, `InvalidMetrics`, `WriteFailed`) |
| `src/metrics.rs` | `CellMetrics`: `cell_width`, `cell_height`, `padding`; por defecto 8x16, padding 0 |
| `src/surface/` | `Surface`, píxeles verificados, `PpmSink`, escritor PPM P6 |
| `src/font/` | `Glyph` 8x8, tabla ASCII 5x7, glifo de reemplazo, selección de texto |
| `src/style/` | Resolución de paleta y mapeo de atributos de celda |
| `src/software/` | `SoftwareRenderer`, fondos, contenido, decoraciones, cursor, raster |

## API pública

- `Surface`: `new(width, height, fill) -> Result<Surface, RenderError>`;
  `width()`, `height()`, `pixels()`, `as_slice()`, `pixel(x, y) ->
  Option<Rgb8>`, `set_pixel(x, y, color) -> bool`, `write_ppm(&mut impl
  PpmSink) -> Result<(), RenderError>`, `to_ppm() -> Result<Vec<u8>,
  RenderError>`. Los píxeles son un `Vec<Rgb8>` privado en orden de filas con
  `len == width * height`.
- `PpmSink`: `write_all(&mut self, bytes) -> Result<(), RenderError>`,
  implementado para `Vec<u8>`. La cabecera binaria es
  `P6\n{width} {height}\n255\n` seguida de bytes RGB en orden de filas.
- `CellMetrics`: `DEFAULT`, `new(width, height, padding)` (rechaza ancho o alto
  de celda cero), getters y `Default`.
- `SoftwareRenderer`: `new(metrics)`, `metrics()`, `render(&Terminal) ->
  Result<Surface, RenderError>`.
- `RenderError`, `Rgb8` (reexportación de `corvnox_types::Rgb8`).
- Límites: `MAX_SURFACE_DIMENSION = 16384` por eje, `MAX_SURFACE_PIXELS = 64 *
  1024 * 1024` (64 Mi píxeles). El desbordamiento de dimensiones verificadas y
  las violaciones de límite devuelven `RenderError::TooLarge`.

## Reglas de renderizado

1. Las dimensiones son `2 * padding + cols * cell_width` por `2 * padding + rows
   * cell_height`, calculadas con aritmética verificada.
2. La superficie se llena inicialmente con `screen.default_bg()`.
3. Pasada de fondo: cada celda, incluidas las continuaciones anchas, llena su
   rectángulo con el fondo resuelto. `ColorSpec::Default` usa
   `default_fg`/`default_bg`; `Indexed(n)` usa `screen.palette_color(n)`; `Rgb`
   es literal.
4. Pasada de contenido: se omiten celdas de continuación y vacías. Para el resto,
   `screen.text_at(pos)` selecciona un glifo. Un escalar ASCII imprimible aislado
   (`0x20..=0x7E`) usa el glifo 5x7 incorporado, escalado por vecino más cercano;
   cualquier otro clúster (combinantes, CJK, emoji, controles, texto vacío) usa
   el glifo de caja de reemplazo. Las celdas anchas dibujan en dos celdas,
   recortadas a las columnas restantes.
5. Atributos: `REVERSE` intercambia fg/bg resueltos; `DIM` promedia fg hacia bg
   por canal; negrita dibuja doble trazo de un píxel a la derecha; `HIDDEN` omite
   glifo y decoraciones; `STRIKETHROUGH` y `OVERLINE` dibujan filas de un píxel;
   el subrayado se dibuja cerca del borde inferior en `underline_color` (o fg
   efectivo): simple sólido, doble dos filas, ondulado en zigzag, punteado
   alternando píxeles, discontinuo dos activos/dos apagados. `ITALIC` y `BLINK`
   se ignoran (vertical, estático).
6. Superposición de cursor (cuando `modes.cursor_visible()`): celda en
   `screen.cursor()`. Estilos 0/1/2 invierten cada píxel de la celda; 3/4 dibujan
   subrayado inferior (2 px, o 1 px si altura 1); 5/6 dibujan barra izquierda (2
   px, o 1 px si ancho de celda < 4); estilos desconocidos se comportan como
   bloque. Los cursores de subrayado y barra usan `screen.cursor_color()`; el
   parpadeo se ignora.
7. El renderizado lee solo `terminal.screen()` y `terminal.modes()`.

## No-objetivos

Sin ventanas ni presentación, backend GPU/wgpu, archivos o descubrimiento de
fuentes, shaping, glifos con conciencia de grafemas, síntesis de itálica o
subrayado, parpadeo, cursor animado, redibujado parcial por damage, selección ni
capas de imágenes.
