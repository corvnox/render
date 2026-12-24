# corvnox-render — requisitos

## Funcionales

- Convertir una vista de solo lectura de `corvnox_kernel::Terminal` (pantalla y
  modos) en una `Surface` RGB sin mutar el terminal.
- Calcular dimensiones como `padding*2 + cols*cell_width` por `padding*2 +
  rows*cell_height` con aritmética verificada, aplicando 16384 píxeles por eje y
  64 Mi píxeles totales (`RenderError::TooLarge` ante violación o desbordamiento).
- Llenar con `screen.default_bg()`; resolver fg/bg por celda desde
  `ColorSpec::Default`, `Indexed(n)` mediante `screen.palette_color(n)` y `Rgb`.
- Cubrir ASCII imprimible `0x20..=0x7E` con una fuente bitmap compacta
  incorporada; usar un glifo de reemplazo para otros clústeres; extender celdas
  anchas en dos celdas; omitir continuaciones; dejar celdas vacías solo con fondo.
- Aplicar reverse, dim (mezcla fg/bg al 50%), negrita (doble trazo de un píxel),
  hidden (omite glifo/decoraciones), estilos de subrayado, tachado y línea
  superior. Ignorar itálica y parpadeo.
- Dibujar el cursor cuando `modes.cursor_visible()`: inversión de bloque para
  estilos 0/1/2, subrayado inferior para 3/4, barra izquierda para 5/6.
- Ofrecer acceso a píxeles con límites verificados en `Surface`, `write_ppm` y
  `to_ppm` para salida binaria P6.

## No funcionales

- `#![no_std]` con `alloc`, `#![forbid(unsafe_code)]`, sin dependencias de
  terceros.
- Salida determinista; sin relojes, aleatoriedad, entorno, sistema de archivos ni
  red en la librería.
- Diseño RFMT bajo `src/` con carpetas de responsabilidad, `mod.rs` de solo
  cableado y archivos fuente por debajo de 200 líneas.
- Documentación bilingüe EN/ES de como máximo 100 líneas cada una con enlaces
  relativos válidos.
- GPL-3.0-or-later con cabecera SPDX en cada archivo fuente/prueba; documentación
  CC-BY-SA-4.0.

## Seguridad

- La salida no confiable del terminal no puede provocar pánico en el
  renderizador: sin `unwrap`/`expect`/pánicos por índices ni aritmética sin
  verificar en la librería; los píxeles tienen límites verificados y cada cálculo
  de dimensión es verificado.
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
  de fuentes ni cadenas de fallback; lo no ASCII usa un glifo de caja de
  reemplazo.
- Sin imágenes, composición sixel/kitty/iTerm2, superposiciones de selección,
  glifos con conciencia de grafemas, tamaño OSC 66 ni emoji de color.
- Sin redibujado incremental por damage, blit de scroll ni benchmarks.

## Pruebas y próximos pasos

- Cinco archivos de integración cubren superficie/PPM, contrato de render
  (dimensiones, resize, tamaño excesivo, sin mutación), texto/atributos/colores,
  fallback ancho/no ASCII, y visibilidad/posición/estilos de cursor (23 pruebas en
  total).
- Próximos pasos: fixtures PPM dorados, pruebas de equivalencia de damage,
  propiedades para límites y escalado, más cobertura de glifos/decoraciones, y la
  separación en traits de contrato/display-list prevista para el árbol completo.
