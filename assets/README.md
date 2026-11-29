# Assets — set visual chicha

Los assets **no se generan por video**: se producen una vez y se reutilizan. Es lo que hace que la identidad sea estable y el render rápido.

## Dónde vive el set

La copia que usa el motor viaja **dentro de la plantilla**, para que una carpeta
`templates/T1` sea autosuficiente y se pueda compartir sola:

| Archivo | Uso |
|---|---|
| `templates/T1/layers/board.svg` | Pizarra, collage de papeles, borde pintado, textura y adornos. |
| `templates/T1/layers/wordmark.png` | **Logo oficial de Kumbia Sound** con alfa (1024×983). Origen: `WEB Kumbia Sound/public/branding/logo-circular.png`. |
| `templates/T1/layers/sticker-letra.svg` | Etiqueta rasgada `LETRA`. |
| `templates/T1/layers/note.svg` | Nota doble para pasajes instrumentales. |
| `templates/T1/fonts/Bungee-Regular.ttf` | Rol display. Licencia OFL en `OFL-Bungee.txt`. |
| `templates/T1/fonts/Sniglet-ExtraBold.ttf` | Rol letra, redonda y de peso alto. Licencia OFL en `OFL-Sniglet.txt`. |

El manifiesto de T1 declara esas rutas en `skin`; el motor las carga y no tiene
nombres de archivo hardcodeados. `assets/` queda para fuentes de diseño y
exportaciones de marca que no se empaquetan con una plantilla.

Las fuentes se embeben en el binario al compilar y se cargan desde la piel con
`Fonts::from_data`. El render no depende de las fuentes del sistema.

El trazo de pincel bajo la línea activa no es un asset: se genera en
`kumbia-render` al ancho de cada línea y se cachea, para que acompañe al texto
sin estirar un PNG.

## Pendiente

| Archivo | Uso | Formato |
|---|---|---|
| `stickers/banda.svg` | Banda para artista y tema | SVG |
| `adornos/*.svg` | Estrellas, corazones, rayitas como capas sueltas | SVG |
| `collage.svg` | Marco de papeles separado del panel, si se quiere variar el fondo | SVG con alfa |

## Reglas

- **Nunca** usar fuentes del sistema: se empaquetan para que el render sea idéntico en las tres máquinas.
- Los SVG se rasterizan con `resvg`; nada de filtros que no soporte.
- Los recortes de artistas (PNG con alfa) son **por canción**: no van acá, van a la carpeta del proyecto.
- Texto dentro de un SVG: usar `Bungee` o una de las fuentes empaquetadas que carga el motor.

## Paleta de referencia

`#141414` pizarra · `#E8326E` magenta · `#C6F24B` lima · `#00B3A4` teal · `#FF7A29` naranja · `#F5E663` amarillo · `#F4EFE2` crema.

Detalle completo en [`docs/identidad/30-estilo-chicha.md`](../docs/identidad/30-estilo-chicha.md).
