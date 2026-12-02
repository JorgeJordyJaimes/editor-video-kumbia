# 31 · Catálogo de plantillas

> Documento del catálogo. Lista las **14 plantillas** que viajan en el binario, qué las distingue y cómo se eligen.
> El contrato técnico está en [14](../especificacion/14-contrato-de-plantilla.md); el estilo compartido, en [30](30-estilo-chicha.md).

## Composición del catálogo

**9 horizontales (1920×1080) y 5 verticales (1080×1920).** Todas usan el mismo motor; las chicha comparten la pizarra y las familias Gradiente y Editorial tienen su propia identidad.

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

El vertical chicha mantiene **tres diseños**: el player base, la pizarra limpia y el cartel sin portada. La cuarta vertical es la de la familia Gradiente.

| ID | Nombre | Qué la distingue |
|---|---|---|
| `T3` | Vertical 9:16 | Player vertical base: imagen arriba, título, barra y letra abajo. |
| `T3_PIZARRA` | Vertical Pizarra Limpia | Pizarra vertical sin collage y un solo acento. |
| `T3_CARTEL` | Vertical Cartel (sin portada) | Sin `artwork` ni `title`: pizarra y letra grande; ficha centrada. |

### Familia Gradiente

Tres composiciones con la misma identidad: fondo degradado derivado de la foto, foto integrada con bordes fundidos, letra protagonista y metadatos debajo.

| ID | Nombre | Composición |
|---|---|---|
| `LYRICS_H_DER` | Gradiente Horizontal — Foto derecha | Foto a la derecha, letra y metadatos a la izquierda. |
| `LYRICS_H_IZQ` | Gradiente Horizontal — Foto izquierda | Espejo de la anterior: foto a la izquierda, texto a la derecha. |
| `LYRICS_V` | Gradiente Vertical — Foto superior | Foto arriba, letra al centro y metadatos al pie, con zona segura de Shorts. |

Las tres comparten fuente display **Space Grotesk**, letra **Sora** por defecto, paleta `cine`, resaltado con barrido y encuadre manual de la foto. El fondo extrae **dos acentos** de la fotografía y admite colores, dirección e intensidad manuales. La letra se puede ajustar en tamaño, grosor, color, alineación y número de bloques; el encuadre se guarda **por formato**.

La jerarquía tipográfica es fija por rol:

| Rol | Familia | Peso |
|---|---|---|
| Letra | **Sora** | Bold 700 por defecto; SemiBold 600 si el texto es largo |
| Artista y título de la ficha | **Space Grotesk** | Bold 700 |
| Álbum | **Manrope** | SemiBold 600 |
| Sello / año | **Manrope** | Medium 500 |
| Tiempos y controles | **DM Sans** | Medium 500 |

El selector **Tipografía de la letra** ofrece Sora, Space Grotesk, Manrope y DM Sans. Las otras familias siguen siendo válidas para los proyectos viejos, pero no se ofrecen como parte de la identidad nueva. Si se elige otra familia para la letra, el título y los metadatos conservan sus roles.

Cada familia guarda su propio perfil tipográfico en el sidecar: fuente, peso, tamaño, color, alineación y líneas visibles. Cambiar de diseño no reinicia esos valores; **Restaurar tipografía de esta familia** vuelve a los defaults del manifiesto sin tocar las otras familias.

### Familia Editorial

Dos composiciones nuevas con una identidad distinta: superficies planas de color, panel de fotografía, tipografía gruesa, imagen editorial limpia y una fila de metadatos. **No** es una variante de la familia cinematográfica.

| ID | Nombre | Composición |
|---|---|---|
| `EDITORIAL_H` | Editorial - Horizontal | Foto en el panel izquierdo, texto sobre la foto, bloque de color a la derecha con metadatos, imagen editorial limpia, letra central, título y artista sobre el reproductor al pie. |
| `EDITORIAL_V` | Editorial - Vertical | Foto en la banda superior, logo sobre la foto, texto sobre la foto, metadatos compactos, letra central, título/artista y reproductor sobre la zona segura de Shorts. |

Las dos usan `backdrop: editorial`, `ficha_style: editorial`, `progress_style: editorial`, `artwork_style: bleed`, `framing: true` y `note: false`. La vertical no declara región `cover`: no reserva imagen editorial y usa ese alto para la foto, los metadatos y la letra. La letra por defecto es **Montserrat ExtraBold**, sólida y alineada a la izquierda; el acento pinta la letra y la barra. Para la letra se puede elegir además Archivo Black, Sora o League Spartan.

La imagen editorial es un **contenedor limpio**: se carga cualquier imagen, se ajusta a su región conservando la proporción y no lleva aro, máscara circular, vinilo ni fondo impuesto. Su tamaño y su posición horizontal/vertical se ajustan desde el panel. En la vertical, el logo superior también es una imagen limpia, propia o el logo de la plantilla, con tamaño y posición horizontal/vertical ajustables; la horizontal mantiene la fila de metadatos sin logo. En Chicha y Gradiente, el logo propio reemplaza el wordmark de la piel. La posición vertical de la letra tiene un control propio para subirla o bajarla.

#### Sistema de tres colores

| Rol | Uso |
|---|---|
| **Fondo** | Bloque principal de la composición. |
| **Apoyo** | Panel de la foto, separaciones y elementos complementarios. |
| **Acento** | Letra activa, barra de progreso y detalles gráficos. |

Nueve variaciones iniciales; la última reproduce la referencia:

| ID | Nombre | Fondo | Apoyo | Acento |
|---|---|---|---|---|
| `variacion_1` | Verde y rosa | `#0F3B2F` | `#A7DCC5` | `#FF2E8B` |
| `variacion_2` | Crema y azul | `#EAE0CD` | `#3D2318` | `#1F4FFF` |
| `variacion_3` | Azul y amarillo | `#13284A` | `#A8C8EA` | `#FFC61A` |
| `variacion_4` | Agua y limón | `#4D8F8D` | `#FEF0EC` | `#E5E460` |
| `variacion_5` | Grafito y fresa | `#2B2E33` | `#E6D6BC` | `#D93A6E` |
| `variacion_6` | Lima y carmín | `#D6E18D` | `#2F3E4E` | `#D9143F` |
| `variacion_7` | Noche y cobre | `#121037` | `#DAEBF3` | `#D07B47` |
| `variacion_8` | Marino y jade | `#141B3A` | `#D9A21B` | `#3DDC97` |
| `referencia` | Naranja original | `#E9713D` | `#F6F6F6` | `#101010` |

El selector de la ventana muestra las nueve muestras de tres colores. Elegir una variación no mueve la composición: solo cambian los colores. Si se edita un color, la variación pasa a `manual` y el preset original no se altera. La letra usa el acento mientras `lyric_color` sea `auto`; un color de letra manual lo pisa.

#### Tipografía

La familia usa **Montserrat** por defecto, con seis caras reales: Regular 400, Medium 500, SemiBold 600, Bold 700, ExtraBold 800 y Black 900. El selector también ofrece **Archivo Black**, **Sora** y **League Spartan**; la jerarquía de pesos por rol se mantiene fija:

| Rol | Peso |
|---|---|
| Artista | Black 900 |
| Letra | ExtraBold 800 por defecto; el control ofrece los pesos reales de la fuente elegida |
| Título (fila de metadatos) | Bold 700 |
| Metadatos | SemiBold 600 / Medium 500 |
| Tiempos y controles | Medium 500 |

Las caras se cargan en previsualización y exportación; no se simulan con una sola fuente. Cada fuente declara solo los pesos que realmente trae: Archivo Black únicamente Regular 400; Sora llega hasta ExtraBold 800; League Spartan cubre 400–900. Si se elige una fuente para la letra, los roles usan sus caras y, cuando falta un peso, el motor elige la cara real más cercana.

La letra se presenta **recta y uniforme**: sin rotación por carácter ni tamaños de palabra distintos. El estilo sólido no lleva contorno; el barrido de karaoke sigue mostrando el avance. La línea activa aparece en su posición definitiva, sin desplazamiento de entrada.

## Parámetros por familia

| Parámetro | Quién lo declara |
|---|---|
| `ficha` | T1, T1_PIZARRA, T1_POLAROID, T2, T5_SPLIT, T6_ASIMETRICA, T3_CARTEL, LYRICS_*, EDITORIAL_* |
| `lyric_style`, `palette`, `underline` | T1 y la familia Gradiente los declaran; la ventana los ofrece para todas y los inyecta al exportar, así que se aplican en las 14 ([14](../especificacion/14-contrato-de-plantilla.md)) |
| `font` | La familia Gradiente ofrece Sora, Manrope, Space Grotesk y DM Sans; las Editorial, Montserrat, Archivo Black, Sora y League Spartan; el resto usa el fallback Lilita One |
| `font_title`, `font_meta`, `font_ui` | Roles tipográficos de la familia Gradiente: Space Grotesk, Manrope y DM Sans; si faltan, heredan `font` |
| `highlight` | Parámetro de aplicación: `wipe` (barrido) o `full` (completo) |
| `backdrop_palette` | Parámetro de aplicación: `auto`, un preset o `manual`; solo lo usan las Gradiente |
| `backdrop_color`, `backdrop_glow`, `backdrop_intensity`, `backdrop_direction` | Colores libres, presencia y dirección del degradado; solo en las Gradiente |
| `editorial_palette`, `editorial_bg`, `editorial_support`, `editorial_accent` | Variación o tres colores manuales; solo en las Editorial |
| `editorial_show_artist`, `editorial_photo_text`, `editorial_show_cover`, `editorial_cover_scale`, `editorial_show_logo`, `editorial_logo_scale`, `editorial_logo_x`, `editorial_logo_y`, `editorial_lyric_offset`, `editorial_title_scale`, `editorial_artist_scale`, `editorial_timeline_scale`, `editorial_meta_h_*`, `editorial_meta_v_*` | Texto sobre la foto, imagen editorial limpia, logo propio con tamaño/posición, posición de la letra, tamaños del título/artista/línea de tiempo y tamaño de álbum/sello/año por formato; los ajustes de logo, posición de letra y Pista se aplican en todas las familias |
| `lyric_size`, `lyric_weight`, `lyric_color`, `lyric_align`, `lyric_line_height`, `lyric_lines`, `lyric_gap`, `lyric_tracking` | Composición tipográfica de la letra; la ventana los inyecta en las 14 |
| `artwork_focus_x`, `artwork_focus_y`, `artwork_zoom` | Encuadre de portada vertical (y legado de las Gradiente horizontales) |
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
- La familia Gradiente se revisó en preview con la portada embebida y con el fondo violeta manual; el fondo automático depende de la foto.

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
