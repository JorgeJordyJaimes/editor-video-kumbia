# Plantillas

Una plantilla es **un manifiesto y un set de capas**, no código. El motor la lee y obedece.

## Estructura

```
T1/
  manifest.json          ← contrato: regiones, parámetros, formato, skin
  layers/
    board.svg            pizarra + collage + borde + textura
    wordmark.png         logo oficial con alfa
    sticker-letra.svg    etiqueta LETRA
    note.svg             nota instrumental
  fonts/
    Bungee-Regular.ttf   rol display
    Sniglet-ExtraBold.ttf rol letra
    OFL-*.txt            licencias
```

El manifiesto declara las capas en `skin`; las rutas son relativas a la carpeta
de la plantilla. Si una plantilla no declara `skin`, el motor usa el set
embebido de T1.

## Reglas

1. **Regiones normalizadas (0–1).** Nunca píxeles. Por eso T1 (16:9) y T3 (9:16) comparten motor.
2. **`lyric` es obligatoria.** Sin región de letra no hay plantilla válida.
3. **Parámetros cerrados.** Solo lo declarado en `params` se puede cambiar por video. Todo lo demás es identidad.
4. **Solo lectura.** `checksum` permite detectar ediciones: el colaborador no puede desviarse del estilo del canal.
5. **Fuentes empaquetadas.** Nunca del sistema: si la máquina del colaborador tiene otra versión de la fuente, el video cambia.
6. **Piel autosuficiente.** Una plantilla compartida debe incluir `layers/` y `fonts/`; no se permiten rutas fuera de su carpeta.

## Zonas seguras

| Contexto | Valor |
|---|---|
| Televisor | `bottom: 0.06` — el overscan recorta |
| Shorts | `bottom: 0.15`, `right: 0.10` — la interfaz de YouTube tapa |

## Plantillas de la fase 1

| ID | Formato | Regiones |
|---|---|---|
| **T1** | 1920×1080 | artwork, ficha, lyric, progress, wordmark |
| **T1_PIZARRA** | 1920×1080 | artwork, ficha, lyric, progress, wordmark |
| **T1_POLAROID** | 1920×1080 | artwork, ficha, lyric, progress, wordmark |
| **T2** | 1920×1080 | ficha, lyric, progress, wordmark |
| **T5_SPLIT** | 1920×1080 | artwork, ficha, lyric, progress, wordmark |
| **T6_ASIMETRICA** | 1920×1080 | artwork, ficha, lyric, progress, wordmark |
| **T3** | 1080×1920 | artwork, title, progress, lyric, wordmark |
| **T3_PIZARRA** | 1080×1920 | artwork, title, progress, lyric, wordmark |
| **T3_CARTEL** | 1080×1920 | ficha, progress, lyric, wordmark |
| **LYRICS_H_DER** | 1920×1080 | artwork, lyric, ficha, progress, wordmark |
| **LYRICS_H_IZQ** | 1920×1080 | artwork, lyric, ficha, progress, wordmark |
| **LYRICS_V** | 1080×1920 | artwork, lyric, ficha, progress, wordmark |
| **EDITORIAL_H** | 1920×1080 | artwork, cover, ficha, lyric, progress |
| **EDITORIAL_V** | 1080×1920 | artwork, cover, ficha, lyric, progress |

La familia Lyrics comparte piel en `templates/LYRICS_BASE` (board, nota, Sora, Space Grotesk, Manrope y DM Sans); sus manifiestos solo cambian las regiones y el formato. El fondo se declara con `backdrop_*` y la letra con `lyric_*`; el encuadre horizontal y el vertical viajan en `artwork_h_*` y `artwork_focus_*`.

La familia **Editorial Music** comparte `templates/EDITORIAL_BASE` (board mínimo, Sniglet para controles y Montserrat en cinco pesos) y no usa nota ni wordmark. Sus colores y el disco viven en `editorial_*`; el fondo se dibuja en el renderizador, no en un SVG.

## Familias

Cada familia se declara en `templates/familias/<id>.json`: identidad (rótulo, descripción, nota de tipografía) y menús (fuentes, estilos, paletas, subrayados) que la ventana renderiza vía `list_families`. Los manifiestos apuntan con el campo `"family"`; sin él se deriva de `backdrop`. El contrato completo, con las reglas de validación y cómo agregar o ampliar una familia, está en [14 · Contrato de plantilla](../docs/especificacion/14-contrato-de-plantilla.md).

## Pendiente

- `RA`, `RB`, `RC` (rockola) — fase 2.
