# Assets — set visual chicha

Los assets **no se generan por video**: se producen una vez y se reutilizan. Es lo que hace que la identidad sea estable y el render rápido.

## Necesario para la fase 1

| Archivo | Uso | Formato |
|---|---|---|
| `board.png` | pizarra negra con textura de tiza | PNG 3840×2160 |
| `collage.png` | marco de papeles rotos y fluorescentes | PNG 3840×2160, con alfa |
| `wordmark.png` | logotipo Kumbia Sound | PNG con alfa, 1200 px de ancho |
| `stickers/letra.svg` | etiqueta `LETRA` | SVG |
| `stickers/banda.svg` | banda para artista y tema | SVG |
| `adornos/*.svg` | estrellas, corazones, rayitas | SVG |
| `fonts/display.ttf` | rotulación de cartel | TTF (o arte trazado) |
| `fonts/lyric.ttf` | letra legible a 3 m | TTF |

## Reglas

- **Nunca** usar fuentes del sistema: se empaquetan para que el render sea idéntico en las tres máquinas.
- Los SVG se rasterizan con `resvg`; nada de filtros que no soporte.
- Los recortes de artistas (PNG con alfa) son **por canción**: no van acá, van a la carpeta del proyecto.

## Paleta de referencia

`#141414` pizarra · `#E8326E` magenta · `#C6F24B` lima · `#00B3A4` teal · `#FF7A29` naranja · `#F5E663` amarillo · `#F4EFE2` crema.

Detalle completo en [`docs/estilo-chicha.md`](../docs/estilo-chicha.md).
