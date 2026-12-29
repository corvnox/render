# corvnox-render — requisitos

## Funcionales

- Renderizar una `FrameView` de solo lectura (contrato de cuadro) en una
  `Surface` RGB sin mutar el estado origen.
- `FrameView` expone `cols`, `rows`, `cell(row, col) -> Option<CellView<'_>>`
  (extensión, vacío, atributos, texto), `default_fg`, `default_bg`,
  `palette_color` y `cursor` (posición, estilo, color, visible).
- Ofrecer un trait `Renderer` neutral del backend y seguro para objetos que toma
  `&dyn FrameView` más tema y capas de imagen (y `GlyphSource` opcional) y
  devuelve `Surface`; `SoftwareRenderer` lo implementa.
- Calcular dimensiones como `padding*2 + cols*cell_width` por `padding*2 +
  rows*cell_height` con aritmética verificada, aplicando 16384 píxeles por eje y
  64 Mi píxeles totales (`RenderError::TooLarge` ante violación o desbordamiento).
- Llenar con `theme.background_or(view.default_bg())`; resolver fg/bg por celda
  desde `ColorSpec::Default`, `Indexed(n)` mediante `view.palette_color(n)` y
  `Rgb`.
- Mantener alfa directo por píxel: fondo por defecto alfa `0`, fondos explícitos
  de celda/SGR bg, reverse, cursor, selección y glifos bitmap `255`, glifos de
  cobertura compuestos según cobertura e imágenes con su alfa de origen. Exponer
  `Surface::rgba() -> &[u8]` (`width * height * 4`) mientras
  `pixels()`/`as_slice()` y PPM siguen en RGB.
- Cubrir ASCII imprimible `0x20..=0x7E` con fuente bitmap compacta; reemplazo
  para otros clústeres; celdas anchas en dos, continuaciones omitidas, vacías con fondo.
- `RenderOptions { prefer_font, box_drawing, block_elements, braille }`: por
  defecto `prefer_font = false` y los tres rangos `true`, con
  `SoftwareRenderer::{with_options, options, set_options}`. Los rangos activos
  dibujan sprites compactos por celda antes que `GlyphSource`/fuente
  (`prefer_font = true` prefiere el glifo de la fuente y deja sprites como
  fallback) para box `U+2500..=257F`, blocks/sombras `U+2580..=259F` y braille
  `U+2800..=28FF`; opción apagada cae a fuente/bitmap. Sombras `░▒▓` con
  dithering global sin costuras, caja por eje (horizontal ~2 px, vertical 1 px) y braille con `div_ceil(2)` de alto.
- Aplicar reverse, dim (mezcla fg/bg al 50%), negrita (doble trazo de un píxel),
  hidden (omite glifo/decoraciones), estilos de subrayado, tachado y línea
  superior. Ignorar itálica y parpadeo.
- Dibujar el cursor cuando `CursorView::visible`: inversión de bloque para estilos
  0/1/2, subrayado inferior para 3/4, barra izquierda para 5/6.
- Componer rebanadas de `ImageLayer` tras los fondos y bajo glifos, decoraciones y
  cursor. Ofrecer acceso verificado a píxeles en `Surface`, `write_ppm` y
  `to_ppm` para salida binaria P6.
- Mantener compatibles las APIs públicas `Theme`, `CellMetrics`, `GlyphSource`,
  `GlyphBitmap`, `GlyphMetrics` y `Surface`. Bajo la característica `kernel` por
  defecto mantener `render`, `render_themed`, `render_themed_with_images`,
  `render_with_glyphs` y `render_with_glyphs_and_images` sobre `&Terminal`.

## No funcionales

- `#![no_std]` con `alloc`, `#![forbid(unsafe_code)]`, sin dependencias de
  terceros. La característica opcional por defecto `kernel` añade
  `corvnox-kernel`; sin ella solo se requiere `corvnox-types`.
- Salida determinista; sin relojes, aleatoriedad, entorno, sistema de archivos ni
  red en la librería.
- Diseño RFMT bajo `src/` con carpetas de responsabilidad, `mod.rs` de solo
  cableado y archivos fuente por debajo de 200 líneas.
- Documentación bilingüe EN/ES de como máximo 100 líneas cada una con enlaces
  relativos válidos.
- GPL-3.0-or-later con cabecera SPDX en cada archivo fuente/prueba; documentación
  CC-BY-SA-4.0.

## Seguridad

- La salida no confiable del terminal no puede provocar pánico en el renderizador:
  sin `unwrap`/`expect`/pánicos por índices ni aritmética sin verificar en la
  librería; los píxeles tienen límites verificados y cada cálculo de dimensión es
  verificado.
- La asignación está acotada antes de crear el `Vec` por los límites de
  superficie; la fuente incorporada es datos estáticos sin archivos externos ni
  descubrimiento.
- El renderizado no tiene efectos secundarios ni toma locks; los eventos de
  política permanecen en el kernel/anfitrión.
- Los sinks PPM reciben búferes de fila acotados; los fallos del sink se exponen
  como `RenderError::WriteFailed`.

## Compatibilidad

- Edición 2024, toolchain fijado 1.100.0, MSRV declarado 1.100.
- Librería `no_std + alloc`; las aplicaciones anfitrionas añaden `std` para
  salida a archivo.
- API pública pre-1.0 (`0.1.0`); puede haber cambios incompatibles antes de 1.0.

## Intencionalmente no implementado todavía

- Sin ventanas, backend GPU/wgpu, gestión de dispositivo/atlas ni presentación.
- Sin crate de motor de texto, shaping, ligaduras, síntesis de itálica, archivos
  de fuentes ni cadenas de fallback; lo no ASCII usa un glifo de caja de reemplazo.
- Sin composición sixel/kitty/iTerm2, superposiciones de selección, glifos con
  conciencia de grafemas, tamaño OSC 66 ni emoji de color.
- Sin redibujado incremental por damage, blit de scroll ni benchmarks.

## Pruebas y próximos pasos

- Archivos de integración cubren superficie/PPM, el contrato `FrameView` falso
  sin kernel (incluida la seguridad para objetos de `Renderer`, temas, imágenes
  y cursor), la suite completa condicionada al kernel, fuentes de glifos, capas
  de imagen, estilos de cursor, semántica de alfa directo (`alpha_channel.rs`) y
  geometría, opciones y fallbacks de sprites (`render_sprites.rs`).
- Próximos pasos: fixtures PPM dorados, pruebas de equivalencia de damage,
  propiedades para límites y escalado, más cobertura de glifos/decoraciones y
  paridad con backend GPU.
