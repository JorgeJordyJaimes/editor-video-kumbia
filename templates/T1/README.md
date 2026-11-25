# T1 — Reproductor 16:9

Plantilla de la fase 1 para temas con letra. La piel está empaquetada en esta
carpeta para que se pueda compartir sin dependencias externas.

## Contenido

| Archivo | Uso | Origen / licencia |
|---|---|---|
| `layers/board.svg` | Pizarra, collage, borde, textura y adornos | Producción propia |
| `layers/wordmark.png` | Logo oficial de Kumbia Sound, 1024×983, con alfa | `WEB Kumbia Sound/public/branding/logo-circular.png` |
| `layers/sticker-letra.svg` | Etiqueta rasgada `LETRA` | Producción propia |
| `layers/note.svg` | Nota instrumental doble | Producción propia |
| `fonts/Bungee-Regular.ttf` | Rol display | Google Fonts, SIL OFL 1.1 |
| `fonts/Sniglet-ExtraBold.ttf` | Rol letra | Google Fonts, SIL OFL 1.1 |

Las licencias completas están en `fonts/OFL-Bungee.txt` y `fonts/OFL-Sniglet.txt`.

## Regiones

`artwork`, `ficha`, `lyric`, `progress`, `wordmark`. El render actual usa
`lyric`, `progress` y `wordmark`; las demás se completan en el paso 5.

## Reglas de la piel

- Las rutas del bloque `skin` son relativas a esta carpeta.
- No se usan fuentes del sistema: las dos familias viajan acá.
- El logo no se recolorea ni se estira: se escala con su proporción.
- Si se reemplaza el logo, mantener PNG con alfa y el mismo nombre.
