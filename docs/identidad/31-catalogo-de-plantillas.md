# 31 · Catálogo de plantillas

> Documento del catálogo. Lista las **12 plantillas** que viajan en el binario, qué las distingue y cómo se eligen.
> El contrato técnico está en [14](../especificacion/14-contrato-de-plantilla.md); el estilo compartido, en [30](30-estilo-chicha.md).

## Composición del catálogo

**8 horizontales (1920×1080) y 4 verticales (1080×1920).** Todas usan el mismo motor y la misma identidad; cambian la geometría y el vestido.

### Horizontales

| ID | Nombre | Qué la distingue |
|---|---|---|
| `T1` | Reproductor 16:9 | Portada a la izquierda, ficha debajo, letra a la derecha, barra al pie. Declara el juego completo de parámetros de estilo. |
| `T1_PIZARRA` | Chicha Pizarra Limpia | La misma composición sin collage: pizarra limpia y un solo acento. |
| `T1_POLAROID` | Chicha Polaroid | La portada va en una tarjeta polaroid con cinta. |
| `T2` | Cartel Tipográfico (sin portada) | Sin `artwork`: la tipografía es el video; ficha centrada como stickers. |
| `T5_SPLIT` | Pantalla Dividida (Clementine) | Arte a sangre a la izquierda; panel derecho con ficha, letra y barra centradas. |
| `T6_ASIMETRICA` | Panel + Portada Grande (Obscura) | Panel claro lateral con tipografía grande y portada que ocupa el resto. |

### Verticales

El vertical chicha mantiene **tres diseños**: el player base, la pizarra limpia y el cartel sin portada. La cuarta vertical es la de la familia Lyrics.

| ID | Nombre | Qué la distingue |
|---|---|---|
| `T3` | Vertical 9:16 | Player vertical base: imagen arriba, título, barra y letra abajo. |
| `T3_PIZARRA` | Vertical Pizarra Limpia | Pizarra vertical sin collage y un solo acento. |
| `T3_CARTEL` | Vertical Cartel (sin portada) | Sin `artwork` ni `title`: pizarra y letra grande; ficha centrada. |

### Familia Lyrics cinematográfica

Tres composiciones con la misma identidad: fondo degradado derivado de la foto, foto integrada con bordes fundidos, letra protagonista y metadatos debajo.

| ID | Nombre | Composición |
|---|---|---|
| `LYRICS_H_DER` | Lyrics Horizontal — Foto derecha | Foto a la derecha, letra y metadatos a la izquierda. |
| `LYRICS_H_IZQ` | Lyrics Horizontal — Foto izquierda | Espejo de la anterior: foto a la izquierda, texto a la derecha. |
| `LYRICS_V` | Lyrics Vertical — Foto superior | Foto arriba, letra al centro y metadatos al pie, con zona segura de Shorts. |

Las tres comparten fuente display Archivo Black, letra Righteous por defecto, paleta `cine`, resaltado con barrido y encuadre manual de la foto. El fondo extrae **dos acentos** de la fotografía y admite colores, dirección e intensidad manuales. La letra se puede ajustar en tamaño, grosor, color, alineación, interlineado, número de bloques y aire; el encuadre se guarda **por formato**.

## Parámetros por familia

| Parámetro | Quién lo declara |
|---|---|
| `ficha` | T1, T1_PIZARRA, T1_POLAROID, T2, T5_SPLIT, T6_ASIMETRICA, T3_CARTEL, LYRICS_* |
| `lyric_style`, `palette`, `underline` | T1 y las Lyrics los declaran; la ventana los ofrece para todas y los inyecta al exportar, así que se aplican en las 12 ([14](../especificacion/14-contrato-de-plantilla.md)) |
| `font` | Las Lyrics declaran `righteous`; el resto usa el fallback Lilita One |
| `highlight` | Parámetro de aplicación: `wipe` (barrido) o `full` (completo) |
| `backdrop_palette` | Parámetro de aplicación: `auto`, un preset o `manual`; solo lo usan las Lyrics |
| `backdrop_color`, `backdrop_glow`, `backdrop_intensity`, `backdrop_direction` | Colores libres, presencia y dirección del degradado; solo en las Lyrics |
| `lyric_size`, `lyric_weight`, `lyric_color`, `lyric_align`, `lyric_line_height`, `lyric_lines`, `lyric_gap` | Composición tipográfica de la letra; la ventana los inyecta en las 12 |
| `artwork_focus_x`, `artwork_focus_y`, `artwork_zoom` | Encuadre de portada vertical (y legado de las Lyrics horizontales) |
| `artwork_h_focus_x`, `artwork_h_focus_y`, `artwork_h_zoom` | Encuadre de portada horizontal, independiente del vertical |
| `fps` | Global: 30/60, limitado por `format.fps` |

La animación de portada (`still`/`breathe`) se retiró: la portada se dibuja quieta en todas las plantillas.

## Zonas seguras

- **Horizontales:** 6 % inferior (overscan de TV).
- **Verticales:** 15 % inferior y 10 % derecha (botones de Shorts).
- **Ninguna vertical lleva sticker `LETRA`**: choca con la barra y no aporta.
- El logo debe caber entero dentro de la zona segura **en el manifiesto**; el validador lo hace cumplir. El ajuste manual posterior se salta ese chequeo y se acota al cuadro: es una decisión explícita del usuario ([14](../especificacion/14-contrato-de-plantilla.md)).

## Cómo se elige

1. El inspector filtra por **formato** (`16:9` o `9:16`).
2. El valor por defecto es `T1` en horizontal y `T3` en vertical.
3. Cambiar de plantilla o de formato guarda la elección en el sidecar (`params.template`) y reconstruye la previsualización.
4. Si el id guardado no existe, se cae a `T1`/`T3` según el formato.
5. La misma canción puede tener una plantilla horizontal y otra vertical; el formato decide cuál se ve.

## Estado de la auditoría

Todas se renderizaron y se revisaron en contacto (2026-11-28). Correcciones aplicadas:

- El logo quedó dentro del marco en T1, T1_PIZARRA, T1_POLAROID, T5_SPLIT y las verticales.
- T3 dejó de mostrar el sticker `LETRA` que tapaba el tiempo transcurrido.
- Las tres verticales usan `x 0.10 · w 0.80` para no tocar el borde de la pizarra.
- T2 estrechó la ficha para dejar libre la columna del logo; T5_SPLIT terminó su ficha antes de esa columna.
- El validador rechaza solapes del logo con ficha, letra, título o barra, y lo exige dentro de la zona segura.
- La familia Lyrics se revisó en preview con la portada embebida y con el fondo violeta manual; el fondo automático depende de la foto.

**Pendiente de criterio, no de código:**

- T3 y T3_PIZARRA dejan la mitad inferior vacía porque la letra se ancla arriba. Bajarla o ampliar su altura es una decisión de composición.
- El logo de T2 sigue montado sobre el borde superior: el validador no puede saber dónde está pintado el marco. Se corrige con «Ajustar logo».
- El encuadre de la portada es automático (*cover*) en horizontal; en vertical hay punto focal y zoom manuales.

Ver [05 · Deuda](../producto/05-deuda-tecnica.md) y [52 · Cronología](../historial/52-cronologia.md).

## Agregar una plantilla

Copiar una carpeta, ajustar `manifest.json` (formato, regiones, piel), validar con el test del catálogo y recompilar. No se toca código. Contrato en [14](../especificacion/14-contrato-de-plantilla.md).

## Relacionado

- [30 · Estilo](30-estilo-chicha.md) — la identidad que comparten.
- [32 · Referencias 16:9](32-referencias-16x9.md) — de dónde salen T1, T2, T5 y T6.
- [33 · Referencias 9:16](33-referencias-9x16.md) — de dónde sale la familia T3.
- [34 · Rockola](34-rockola.md) — la familia que falta.
