# Discografía Retrato — diseño

Fecha: 2026-12-05
Familia: Discografía
Plantilla nueva: `DISCOGRAFIA_RETRATO`

## Intención

Agregar una plantilla horizontal a la familia Discografía que reproduzca la
composición de la referencia: un reproductor editorial de dos paneles. A la
izquierda, la portada ocupa todo el panel. A la derecha, sobre fondo negro/gris,
van los metadatos arriba, la letra sincronizada en el espacio que en la
referencia ocupaba el listado de canciones y el reproductor abajo.

No es una reinterpretación libre: se conservan la división 50/50, la jerarquía
del panel derecho y el aire editorial de la referencia.

## Objetivos

- Nueva plantilla `DISCOGRAFIA_RETRATO` en 16:9, 30/60 fps.
- Portada a sangre en el panel izquierdo, con encuadre tipo cover y sin
  deformación, marcos, sombras, máscaras ni ornamentos.
- Panel derecho oscuro con metadatos, letra y reproductor separados por aire y
  líneas sutiles.
- Metadatos leídos del archivo de audio, con la caja original intacta.
- Letra sincronizada con los timestamps existentes y los tres modos que ya
  tienen todas las plantillas: solo la activa, activa y siguiente, anterior +
  activa + siguiente.
- Reproductor con canción actual, tiempo, duración, onda, controles y volumen.
- Reutilizar `LyricDoc`, `display_at`, `line_art`, `waveform`, `cached_icon` y
  `editorial_text_art`. No crear un sistema de sincronización nuevo.

## No objetivos

- No mostrar un listado de canciones, pistas ni numeraciones.
- No agregar un cuarto modo de letra ni una lista completa con scroll: se
  mantienen las tres opciones actuales.
- No hacer una versión vertical en esta iteración. Al cambiar a vertical se usa
  `DISCOGRAFIA_V`, como contraparte de la familia.
- No replicar la tarjeta redondeada ni el fondo azul del mockup.
- No modificar la apariencia de `DISCOGRAFIA_H` ni `DISCOGRAFIA_V`.

## Reglas y restricciones

- **Cada dato aparece una sola vez por cuadro.**
- **La caja de los metadatos se respeta tal cual se escribió.** No hay
  `to_uppercase`, `to_lowercase` ni title case automático.
- Sin viñetas, divisores entre versos, contenedores individuales ni numeración.
- La letra no invade los metadatos ni el reproductor.
- Fondo predominantemente negro y gris oscuro; el acento y el resplandor salen
  de la portada y de la variación editorial de la familia.
- La portada se puede reemplazar desde el editor como en el resto de la familia.
- La plantilla no cambia el contrato de las plantillas existentes: el nuevo
  campo de composición tiene valor clásico por defecto.

## Enfoques considerados

A. **Nuevo campo de composición en el contrato + manifiesto nuevo + rama en el
   renderer.** El campo `layout` vale `classic` por defecto y `split_player`
   para la plantilla nueva. Se reutilizan todos los mecanismos actuales.
   **Elegido.**
B. Nueva familia con su propio renderer. Duplica el motor de letras,
   metadatos y reproductor, y rompe la unidad de Discografía.
C. Reutilizar la composición glossy actual con regiones retorcidas. Es frágil,
   obliga a hacks en el reproductor y puede afectar las plantillas existentes.

## Decisión de datos

- La cabecera visible muestra, en este orden:
  1. **nombre de la canción**, primero y un poco más grande que el resto;
  2. **grupo**;
  3. **álbum** (se omite si repite exactamente el nombre de la canción);
  4. **año**;
  5. **sello** (o `catalog` si falta), siempre al final.
- El reproductor no repite la canción cuando la cabecera está visible: muestra
  tiempos, onda, controles y volumen.
- Si la ficha está oculta, no hay cabecera y el reproductor muestra la canción.
- Si falta `label`, se usa `catalog`. Si faltan ambos, se omite el campo.
- Los separadores solo van entre datos; nunca al principio ni al final.

## Composición

- Lienzo 16:9 a sangre. División vertical 50/50.
- **Izquierda:** portada con encuadre cover base, llenando el panel, o
  encuadre contain si el usuario elige «Contener». Sin zoom, sin punto focal,
  sin animación de respiración y sin marco ni sombra. En contain, las franjas
  muestran un tinte oscuro derivado del degradado, no negro plano.
- **Derecha:** degradado configurable (paleta, color, resplandor, intensidad y
  dirección) como el de la plantilla Gradiente Horizontal, una línea vertical
  sutil en el borde de la imagen y una línea horizontal sutil sobre el
  reproductor. Nunca un negro plano fijo.
- **Logo:** arriba a la derecha del panel derecho, pequeño. La portada queda
  limpia.
- **Header:** primero el nombre de la canción, un poco más grande que los
  metadatos; debajo, la línea `grupo / álbum / año / sello`. El título puede
  ocupar dos líneas. El divisor sigue al header y queda más arriba que antes
  para dejar aire a la letra. Con ficha `full` van título + metadatos; con
  `minimal`, solo el título; con `hidden`, no se dibuja header y el reproductor
  muestra la canción.
- **Letra:** en el espacio central, alineada a la izquierda, sin divisores ni
  contenedores. Usa los tres modos existentes. La línea activa es la más grande
  y clara; el contexto va más pequeño y atenuado.
- **Reproductor:** canción (solo si el título grande es el álbum), tiempo actual
  / duración, onda con la parte reproducida en acento y el resto en gris,
  controles anterior/pausa/siguiente y volumen.

### Jerarquía de color

- Metadatos: gris claro (`#A6A6A6`), pequeños.
- Título grande y línea activa: blanco roto (`#F2F2F2`).
- Canción del reproductor: (`#E8E8E8`).
- Contexto de letra: gris (`#D6D6D6`) atenuado; la activa va a opacidad plena.
- Acento: el de la variación editorial/portada, solo para el resplandor y la
  parte reproducida de la onda.

## Regiones normalizadas

| Región | x | y | w | h |
|---|---:|---:|---:|---:|
| `artwork` | 0.00 | 0.00 | 0.50 | 1.00 |
| `ficha` | 0.55 | 0.055 | 0.32 | 0.14 |
| `lyric` | 0.55 | 0.225 | 0.38 | 0.515 |
| `progress` | 0.55 | 0.78 | 0.38 | 0.17 |
| `logo` | 0.90 | 0.045 | 0.055 | 0.055 |

La ficha termina en `x = 0.87` y el logo empieza en `0.90`: hay un hueco de
0.03 entre el contenido del header y el logo. La prueba de solape cubre
`artwork`, `ficha`, `lyric` y `progress`; además comprueba que el header no
invade la caja del logo.

## Parámetros y valores por defecto

- `family`: `discografia`
- `glossy`: `true`
- `layout`: `split_player`
- `backdrop`: `editorial`
- `panel_gradient`: `true` (muestra los controles de degradado y los usa en el
  panel derecho)
- `artwork_style`: `bleed`
- `artwork_fit`: `cover` (`cover` = cubrir; `contain` = ver la portada completa)
- `backdrop_palette`: `auto` (opciones: auto, violeta, azul, rojo, naranja,
  verde, neutro, manual)
- `backdrop_color`: `auto`
- `backdrop_glow`: `auto`
- `backdrop_intensity`: `0.6`
- `backdrop_direction`: `diagonal`
- `font`: `inter` (la familia sigue ofreciendo Montserrat, Helvetica Neue,
  Inter, Roboto, Source Sans 3 y Manrope).
- `lyric_style`: `solid`
- `palette`: `cine`
- `highlight`: `full` (sin barrido de karaoke; la referencia es texto plano)
- `ficha`: `full`
- `lyric_lines`: `3` (anterior + activa + siguiente; llena el espacio del
  listado con contexto)
- `lyric_size`: `1.0`
- `lyric_weight`: `medium`
- `lyric_align`: `left`
- `lyric_color`: `#F2F2F2` (explícito: con `auto`, la familia Editorial usaría
  el acento para toda la letra)
- `lyric_line_height`: `1.0`
- `lyric_gap`: `1.0`
- `lyric_tracking`: `0`
- `editorial_palette`: `variacion_5` (grafito y fresa, negro/gris con acento
  rojo)
- `editorial_show_artist`: `false` (la portada queda limpia)
- `editorial_show_logo`: `true`
- `editorial_logo_x`: `0.93`
- `editorial_logo_y`: `0.06`
- `editorial_logo_scale`: `0.8`
- `editorial_lyric_offset`: `0`
- `end_screen_*`: los valores por defecto de la familia.

## Manifiesto

El manifiesto nuevo parte de `templates/DISCOGRAFIA_H/manifest.json` y cambia
solo lo necesario. Se fijan explícitamente, sin confiar en defaults que
ensuciarían el cuadro:

- `ficha_style: editorial`, `progress_style: editorial`, `ficha_align: left`,
  `framing: false` (el encuadre de la portada es cover base, sin zoom ni punto
  focal; el control de encuadre no se muestra en Retrato).
- `sticker: false`, `note: false`.
- `skin` copiado de `DISCOGRAFIA_H` (tablero y fuentes de `EDITORIAL_BASE`) y
  `fonts: ["display", "lyric"]`.
- `underline: none` en los parámetros (si no, el look cae en pincel).
- `editorial_show_artist: false` y `editorial_show_cover: false`.
- El resto de los parámetros de la familia se copian para que los controles
  existentes no queden inertes.

## Controles existentes que se respetan

- `editorial_title_scale`: tamaño del nombre de la canción, que va primero y un
  poco más grande que los metadatos.
- `editorial_meta_h_album` (la escala «Álbum»): tamaño del álbum en la línea de
  metadatos.
- `editorial_artist_scale`: tamaño del grupo en la línea de metadatos.
- `editorial_meta_h_label` y `editorial_meta_h_year`: tamaño del sello y del
  año en esa misma línea.
- `editorial_timeline_scale`: tamaño de los tiempos del reproductor.
- `meta_group_x/y`: desplazamiento del header, aplicado con `meta_rect`.
- La línea de metadatos se compone de grupo, álbum, año y sello con sus propias
  escalas, separados por `/`; no se fuerza un tamaño único.
- `editorial_lyric_offset`: sigue activo; en split la letra se acota entre el
  borde inferior del header y el techo del reproductor (`progress.y`). La ficha
  ahora es más baja (`h = 0.14`) y la letra empieza en `y = 0.225`, así que el
  límite superior queda más arriba y hay más espacio para ubicarla.
- La línea activa usa el `lyric_color` fijado por el manifiesto, no el acento
  editorial. El acento queda para el resplandor y la onda.

## Cambios de motor

### Contrato

- Nuevo enum `TemplateLayout` en `kumbia-core::template`:
  - `Classic` (por defecto)
  - `SplitPlayer`
- Nuevo campo `layout: TemplateLayout` en `Template`, con
  `#[serde(default)]` para que los manifiestos viejos sigan siendo válidos.

### Renderer

- Guardar `layout` en `Renderer`.
- En `with_media`:
  - para `SplitPlayer`, construir `split_board` y `split_header`;
  - no aplicar el recorte de la letra que usa la composición glossy clásica.
- En `draw_media`:
  - no dibujar el marco/sombra glossy alrededor de la portada cuando el layout
    sea `split_player`.
- En `compose`:
  - si `layout == SplitPlayer`, dibujar `split_header`, la letra existente con
    la región nueva y `split_player`;
  - no dibujar la cabecera glossy clásica, la barra glossy clásica, la barra de
    progreso genérica ni el sticker.
- Funciones nuevas:
  - `build_split_board(artwork)`: degradado configurable (`GradientStyle`) en
    el panel derecho, tinte oscuro derivado del degradado en el izquierdo,
    divisores sutiles. La portada real se dibuja aparte con `draw_media`.
  - `ArtworkFit` (`Cover`/`Contain`) en `build_artwork`: contain usa
    `min(escala)` y centra la imagen; cover usa `max(escala)`. En Retrato no
    se aplica zoom, foco ni `breathe`.
  - `build_split_header(meta)`: nombre de la canción primero, un poco más
    grande; debajo, `grupo / álbum / año / sello`. La canción solo se repite en
    el reproductor cuando la ficha está oculta.
  - `build_split_title`: tamaño base × 1.7 × `title_scale`; una o dos líneas.
  - `draw_split_header()`: compone lo anterior en su región; el divisor del
    tablero sigue el borde inferior de la ficha.
  - `draw_split_player(t_ms)`: tiempos, onda, controles y volumen; canción solo
    si la cabecera está oculta.
- La letra sigue usando `draw_lyrics`; no se toca su máquina de estados ni sus
  tres modos.

### Catálogo, piel y UI

- Agregar `DISCOGRAFIA_RETRATO` al catálogo de plantillas, en landscape, con
  `DISCOGRAFIA_V` como contraparte.
- Incluir el id en el grupo de piel editorial de `Skin::embedded_for`.
- El selector de plantillas y el cambio de formato no necesitan controles
  nuevos.
- La sección Imagen muestra «Ajuste de portada» (Cubrir / Contener) solo en
  plantillas con `artwork_fit`.
- Los controles de degradado (Fondo, Dirección, Intensidad, Color 1 y Color 2)
  se muestran también en Retrato gracias a `panel_gradient`, aunque su
  `backdrop` siga siendo editorial.
- El tercer modo de letra conserva la etiqueta que ya usan las plantillas
  glossy, tal como pidió el usuario.

## Verificación

- `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` y
  `./scripts/check.ps1`.
- Tests nuevos:
  - el manifiesto es válido y declara el layout `split_player`;
  - el campo `layout` ausente en manifiestos viejos cae en `classic`;
  - el header usa álbum cuando existe y canción cuando falta;
  - el reproductor no repite la canción cuando el título grande ya es la
    canción;
  - las regiones no se solapan y la letra no invade header ni reproductor;
  - los tres modos de letra componen un fotograma sin errores;
  - `DISCOGRAFIA_H` y `DISCOGRAFIA_V` siguen componiendo igual.
- Verificación visual:
  - preview horizontal con dos portadas distintas;
  - export real de 2 segundos con `--release` y fotograma extraído del MP4.

## Lo que queda al builder

- Ajuste fino de tamaños, márgenes, opacidades y densidad de la onda.
- Decidir si más adelante se agrega una versión vertical con otra composición.
