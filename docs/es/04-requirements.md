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
- Cubrir ASCII imprimible `0x20..=0x7E` con una fuente bitmap compacta
  incorporada; usar un glifo de reemplazo para otros clústeres; extender celdas
  anchas en dos celdas; omitir continuaciones; dejar celdas vacías solo con fondo.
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

- Archivos de integración cubren superficie/PPM, el nuevo contrato `FrameView`
  falso sin kernel (incluida la seguridad para objetos de `Renderer`, temas,
  imágenes y cursor), la suite completa condicionada al kernel, fuentes de glifos,
  capas de imagen y estilos de cursor.
- Próximos pasos: fixtures PPM dorados, pruebas de equivalencia de damage,
  propiedades para límites y escalado, más cobertura de glifos/decoraciones y
  paridad con backend GPU.
