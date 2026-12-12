# 13 · Modelo de datos

> **Documento canónico de lo que se persiste.** Define el sidecar por canción y las reglas de carga y guardado. El manifiesto de plantilla tiene su propio contrato en [14](./14-contrato-de-plantilla.md).
> Implementación: `apps/desktop/src-tauri/src/lib.rs` y `crates/kumbia-render/src/overrides.rs`.

## Tres planos distintos

| Plano | Dónde vive | Quién escribe | Qué contiene |
|---|---|---|---|
| **Audio y tags** | El archivo de música | **Nadie en esta app** | Letra LRC, metadatos, portada |
| **Proyecto de la canción** | `<audio>.kumbia.json`, al lado del audio | La app (autoguardado) | Ficha corregida, parámetros, perfiles tipográficos por familia y letra manual |
| **Compatibilidad** | `%APPDATA%\EditorVideoKumbia\plantillas.json` | Solo lectura | Posiciones de logo guardadas por versiones anteriores |

La letra **del tag no se copia al sidecar**: su fuente de verdad sigue siendo el audio. La letra **manual** sí vive en el sidecar, porque no tiene otro hogar y el audio nunca se reescribe.

## Sidecar por canción

### Ejemplo

```json
{
  "schema": 4,
  "meta": {
    "title": "Los obreros",
    "artist": "Grupo Celeste",
    "album": "Sentimientos",
    "year": 1982,
    "label": "Infopesa",
    "catalog": null,
    "bpm": 107
  },
  "params": {
    "ficha": "full",
    "format": "landscape",
    "template": "T1",
    "font": "lilita_one",
    "lyric_style": "gradient",
    "palette": "chicha",
    "underline": "brush",
    "highlight": "wipe",
    "backdrop_palette": "auto",
    "backdrop_color": "auto",
    "backdrop_glow": "auto",
    "backdrop_intensity": 0.6,
    "backdrop_direction": "diagonal",
    "badge_path": null,
    "editorial_logo_path": null,
    "editorial_show_logo": true,
    "editorial_logo_scale": 1.0,
    "editorial_logo_x": 0.11,
    "editorial_logo_y": 0.08,
    "logo_customized": false,
    "editorial_lyric_offset": -0.06,
    "editorial_palette": "referencia",
    "editorial_bg": "auto",
    "editorial_support": "auto",
    "editorial_accent": "auto",
    "editorial_show_artist": true,
    "editorial_photo_text": "",
    "editorial_show_cover": true,
    "editorial_cover_scale": 1.0,
    "editorial_cover_x": 0.4375,
    "editorial_cover_y": 0.2475,
    "editorial_title_scale": 1.0,
    "editorial_artist_scale": 1.0,
    "editorial_timeline_scale": 1.0,
    "editorial_meta_h_album": 1.0,
    "editorial_meta_h_label": 1.0,
    "editorial_meta_h_year": 1.0,
    "editorial_meta_v_album": 1.0,
    "editorial_meta_v_label": 1.0,
    "editorial_meta_v_year": 1.0,
    "end_screen_enabled": false,
    "end_screen_duration": 6.0,
    "tiktok_end_screen_enabled": false,
    "tiktok_end_screen_duration": 6.0,
    "end_screen_show_subscribe_video": true,
    "end_screen_message": "Mira el video completo con letra en el canal",
    "end_screen_cta": "Suscríbete para más",
    "end_screen_show_logo": true,
    "end_screen_show_message": true,
    "end_screen_show_cta": true,
    "end_screen_show_zones": true,
    "end_screen_audio_fade": true,
    "end_screen_transition": "fade",
    "end_screen_bg": "#101010",
    "end_screen_text": "#F4EFE2",
    "end_screen_accent": "#C6F24B",
    "end_screen_video_label": "Video recomendado",
    "end_screen_playlist_label": "Lista de reproducción",
    "lyric_size": 1.0,
    "lyric_weight": "normal",
    "lyric_color": "auto",
    "lyric_align": "center",
    "lyric_line_height": 1.0,
    "lyric_lines": 3,
    "lyric_gap": 1.0,
    "lyric_tracking": -1.0,
    "artwork_path": null,
    "artwork_none": false,
    "artwork_focus_x": 0.5,
    "artwork_focus_y": 0.5,
    "artwork_zoom": 1.0,
    "artwork_h_focus_x": null,
    "artwork_h_focus_y": null,
    "artwork_h_zoom": null,
    "family_profiles": {
      "lyrics": {
        "font": "sora",
        "weight": "bold",
        "size": 1.0,
        "color": "auto",
        "align": "center",
        "lines": 3,
        "lyric_style": "solid",
        "palette": "cine",
        "underline": "none",
        "backdrop_palette": "auto",
        "backdrop_color": "#1b0b33",
        "backdrop_glow": "#7c3aed",
        "backdrop_intensity": 0.6,
        "backdrop_direction": "diagonal"
      },
      "editorial": {
        "font": "montserrat",
        "weight": "extrabold",
        "size": 1.15,
        "color": "auto",
        "align": "left",
        "lines": 1
      }
    },
    "clip_from": 30.0,
    "clip_to": 70.0
  },
  "fps": 30,
  "manual_lyrics": "[00:01.00] Los obreros\n[00:05.20] vuelven al solar\n",
  "manual_lines": [
    { "text": "Los obreros", "start_ms": 1000, "end_ms": null, "blank": false },
    { "text": "vuelven al solar", "start_ms": 5200, "end_ms": 8000, "blank": false }
  ],
  "lyrics_source": "manual"
}
```

`format_profiles` no se repite en el ejemplo para no duplicar el objeto: cada entrada tiene la forma `{ "params": { … }, "fps": 30 }` y guarda la instantánea de un formato.

### Campos

El `params` superior es la instantánea del formato activo. `format_profiles` guarda la instantánea de cada formato (`landscape` y `vertical`), con su propio `params` y `fps`; al cambiar de formato se intercambian sin copiar valores.

| Campo | Tipo | Notas |
|---|---|---|
| `schema` | entero | Se aceptan `1` a `4`. Uno mayor se rechaza con error y el archivo queda intacto (sin sesión editable que luego lo pise). |
| `meta.title` | texto o `null` | El dato principal del formato vertical. |
| `meta.artist` | texto o `null` | |
| `meta.album` | texto o `null` | |
| `meta.year` | entero o `null` | |
| `meta.label` | texto o `null` | Sello. |
| `meta.catalog` | texto o `null` | Nº de catálogo; no se dibuja en la ficha (RF-15). |
| `meta.bpm` | entero o `null` | Gobierna el latido de la nota si el tag no lo trae. |
| `params.ficha` | `full` / `minimal` / `hidden` | Nivel de ficha. |
| `params.format` | `landscape` / `vertical` | 16:9 o 9:16. |
| `params.template` | id o `null` | Si falta, se resuelve por formato: `T3` si vertical, `T1` si horizontal. |
| `params.font` | id | `lilita_one`, `sora`, `space_grotesk`, `manrope`, `dmsans`, `montserrat`, …, o `system:<Familia>`. En Gradiente la lista se filtra a las cuatro familias cinematográficas; en Editorial, a Montserrat. |
| `params.lyric_style` | `gradient` / `solid` / `neon` / `shadow` | |
| `params.palette` | `chicha` / `fuego` / `lima` / `oceano` / `violeta` / `dorado` / `cine` | |
| `params.underline` | `brush` / `thin` / `none` | |
| `params.highlight` | `wipe` / `full` | Barrido progresivo o resaltado completo. |
| `params.backdrop_palette` | `auto` / `violeta` / `azul` / `rojo` / `naranja` / `verde` / `neutro` / `manual` | Fondo de las plantillas Gradiente. `manual` usa los colores escritos a mano. |
| `params.backdrop_color` | color o `auto` | Color primario del degradado; solo aplica en `manual`. |
| `params.backdrop_glow` | color o `auto` | Color del resplandor; solo aplica en `manual`. |
| `params.backdrop_intensity` | número 0.15–1 | Presencia del degradado; 0.6 es el valor de siempre. |
| `params.backdrop_direction` | `diagonal` / `vertical` / `horizontal` / `diagonal_inv` | Dirección del degradado. |
| `params.badge_path` | ruta o `null` | Imagen editorial limpia; `null` usa la portada del audio. |
| `params.editorial_logo_path` | ruta o `null` | Logo propio del canal; `null` usa el wordmark de la plantilla o el logo oficial. |
| `params.editorial_show_logo` | booleano | Dibuja el logo en las plantillas con región `logo` o `wordmark`. |
| `params.editorial_logo_scale` | número 0.5-1.4 | Tamaño del logo. |
| `params.editorial_logo_x` | número 0-1 | Centro horizontal del logo, en fracción del ancho. |
| `params.editorial_logo_y` | número 0-1 | Centro vertical del logo, en fracción del alto. |
| `params.logo_customized` | booleano | `false` usa la posición calibrada del manifiesto; `true` usa los tres valores anteriores. Un sidecar viejo abre en `false`. |
| `params.editorial_lyric_offset` | número -0.4-0.4 | Desplazamiento vertical de la letra, en fracción del alto. |
| `params.editorial_palette` | id de variación o `manual` | Fondo, apoyo y acento de la familia Editorial. |
| `params.editorial_bg` | color o `auto` | Fondo manual; solo en `manual`. |
| `params.editorial_support` | color o `auto` | Apoyo manual; solo en `manual`. |
| `params.editorial_accent` | color o `auto` | Acento manual; solo en `manual`. |
| `params.editorial_show_artist` | booleano | Dibuja el texto sobre el panel de la foto. |
| `params.editorial_photo_text` | texto | Texto propio sobre la foto; vacío usa `meta.artist`. |
| `params.photo_text_enabled` | booleano | Muestra el texto sobre la foto en plantillas que no son Editorial; por defecto está apagado. |
| `params.photo_text_offset_x` | número -1-1 | Desplazamiento horizontal del texto sobre la foto, en fracción del ancho del panel. |
| `params.photo_text_offset_y` | número -1-1 | Desplazamiento vertical del texto sobre la foto, en fracción del alto del panel. |
| `params.editorial_show_cover` | booleano | Dibuja la imagen editorial. |
| `params.editorial_cover_scale` | número 0.6-1.4 | Tamaño de la imagen editorial; no cambia su proporción. |
| `params.editorial_cover_x` | número 0-1 | Centro horizontal de la imagen editorial, en fracción del ancho. |
| `params.editorial_cover_y` | número 0-1 | Centro vertical de la imagen editorial, en fracción del alto. |
| `params.editorial_title_scale` | número 0.6-1.6 | Multiplicador del título; en Editorial su capa propia, en las demás la fila de título de la ficha. |
| `params.editorial_artist_scale` | número 0.6-1.6 | Multiplicador del artista; en Editorial su capa propia, en las demás la fila de artista de la ficha. |
| `params.editorial_timeline_scale` | número 0.6-1.6 | Multiplicador de los tiempos y la línea de tiempo en todas las familias. |
| `params.editorial_meta_h_album` | número 0.6-1.6 | Tamaño del álbum en la fila de metadatos horizontal. |
| `params.editorial_meta_h_label` | número 0.6-1.6 | Tamaño del sello en la fila horizontal. |
| `params.editorial_meta_h_year` | número 0.6-1.6 | Tamaño del año en la fila horizontal. |
| `params.editorial_meta_v_album` | número 0.6-1.6 | Tamaño del álbum en la fila vertical. |
| `params.editorial_meta_v_label` | número 0.6-1.6 | Tamaño del sello en la fila vertical. |
| `params.editorial_meta_v_year` | número 0.6-1.6 | Tamaño del año en la fila vertical. |
| `params.meta_group_x` | número -0.5-0.5 | Desplazamiento horizontal de la ficha y la pista; no mueve la línea de tiempo. |
| `params.meta_group_y` | número -0.5-0.5 | Desplazamiento vertical de la ficha y la pista; no mueve la línea de tiempo. |
| `params.end_screen_enabled` | booleano | Incluye la pantalla final en el video. |
| `params.end_screen_duration` | número 2-20 | Segundos que permanece visible. |
| `params.tiktok_end_screen_enabled` | booleano | Activa el cierre exclusivo de TikTok; solo se usa en vertical. |
| `params.tiktok_end_screen_duration` | número 2-20 | Segundos del cierre de TikTok. |
| `params.end_screen_show_subscribe_video` | booleano | Incluye la animación original de suscripción en el cierre de YouTube. |
| `params.end_screen_message` | texto | Invitación principal del cierre; solo se dibuja en vertical. |
| `params.end_screen_cta` | texto | Llamada a la acción secundaria; solo se dibuja en vertical. |
| `params.end_screen_show_logo` | booleano | Dibuja el logo del canal. En horizontal es el elemento central. |
| `params.end_screen_show_message` | booleano | Dibuja el mensaje; solo en vertical. |
| `params.end_screen_show_cta` | booleano | Dibuja la llamada; solo en vertical. |
| `params.end_screen_show_zones` | booleano | Campo heredado; el cierre horizontal ya no dibuja zonas. |
| `params.end_screen_audio_fade` | booleano | Funde el audio durante el cierre. |
| `params.end_screen_transition` | `fade` / `cut` | Entrada visual del cierre. |
| `params.end_screen_bg` | color | Fondo del cierre. |
| `params.end_screen_text` | color | Color del mensaje; solo vertical. |
| `params.end_screen_accent` | color | Acento y llamada; solo vertical. |
| `params.end_screen_video_label` | texto | Rótulo de la zona de video. |
| `params.end_screen_playlist_label` | texto | Rótulo de la zona de lista. |
| `params.lyric_size` | número 0.6–1.6 | Multiplicador del tamaño de letra. |
| `params.lyric_weight` | `normal` / `regular` / `medium` / `semibold` / `bold` / `extrabold` / `black` | Grosor. El selector ofrece solo los pesos reales de la fuente elegida; `normal` se conserva como valor heredado. En Gradiente el default es `bold`. |
| `params.lyric_color` | color o `auto` | Color manual de la línea activa; `auto` usa la paleta del estilo o el acento editorial. Las líneas anterior y siguiente se dibujan en gris. |
| `params.lyric_align` | `left` / `center` / `right` | Alineación dentro de la región de letra. |
| `params.lyric_line_height` | número 0.8–1.4 | Interlineado de una línea partida en dos renglones; sin control, usa el default del manifiesto. |
| `params.lyric_lines` | entero 1–3 | Bloques visibles: activa; activa y siguiente; o anterior, activa y siguiente. |
| `params.lyric_gap` | número 0.5–2 | Aire entre los bloques de letra; sin control, usa el default del manifiesto. |
| `params.lyric_tracking` | número -6–6 | Espaciado entre caracteres, en píxeles del tamaño de salida; sin control, usa el default del manifiesto. |
| `params.family_profiles` | mapa abierto | Perfiles por familia, keyed por su identificador (`lyrics`, `editorial`, `chicha`, o la que venga). Cada perfil guarda `font`, `weight`, `size`, `color`, `align`, `lines` y, si el usuario los tocó, el aspecto: `lyric_style`, `palette`, `underline` y el bloque `backdrop_*`. Si falta, se deriva de los parámetros actuales al abrir. |
| `params.clip_from` | número o `null` | Segundo de inicio del fragmento; solo se usa en vertical. En horizontal el export empieza en 0. |
| `params.clip_to` | número o `null` | Segundo final del fragmento; solo se usa en vertical. En horizontal el export usa la duración completa. |
| `params.artwork_path` | ruta o `null` | Imagen elegida a mano; `null` usa la del audio. |
| `params.artwork_none` | booleano | `true` oculta la portada aunque el audio traiga una. Se guarda con `false` por defecto; los sidecars viejos siguen abriendo. |
| `params.artwork_focus_x` | número 0-1 | Punto focal horizontal del **vertical**. |
| `params.artwork_focus_y` | número 0–1 | Punto focal vertical del **vertical**. |
| `params.artwork_zoom` | número 1–3 | Zoom del encuadre vertical; 1 = cubrir. |
| `params.artwork_h_focus_x` | número o `null` | Punto focal horizontal del **horizontal**; `null` hereda el legado. |
| `params.artwork_h_focus_y` | número o `null` | Punto focal vertical del **horizontal**. |
| `params.artwork_h_zoom` | número o `null` | Zoom del encuadre horizontal. |
| `fps` | entero | Se acota a `1..=240` en el borde IPC. |
| `format_profiles` | objeto | Una instantánea por formato (`landscape`, `vertical`), cada una con su `params` y `fps`. Ver *Perfiles por formato*. |
| `manual_lyrics` | texto LRC o `null` | Letra creada/corregida en la app; los inicios en LRC. |
| `manual_lines` | lista de líneas o `null` | Texto, inicio, fin manual y separadores. Es lo que conserva los fines. |
| `lyrics_source` | `tag` / `manual` | Cuál de las dos letras se usa. Si la elegida no existe, cae a la otra. |

`effective_end_ms` no se guarda: se calcula al mostrar. Los fines manuales sí (`end_ms`).

El editor admite un `end_ms` sin `start_ms` mientras se calibra, pero el guardado se bloquea mientras quede alguno: el LRC no puede representar un final sin inicio. La ventana ofrece **Cerrar huecos** para derivar los inicios antes de guardar. El sidecar `manual_lines` conserva el fin; el LRC solo escribe la marca de inicio. Una línea `blank` con texto `♪` representa a la vez una nota instrumental y una frontera de estrofa; es contenido para los tiempos y para **Cerrar huecos**, y se serializa como `[MM:SS.cc] ♪` seguida del salto de estrofa.
El JSON completo de líneas también se escribe, si el formato lo permite, en el
comentario `KUMBIA_EDITOR:` del audio; el LRC estándar guarda solo los inicios.

Los valores desconocidos no rompen: `Look::from_ids` cae a `gradient/chicha/brush`, `FichaLevel::parse` cae a `full` y la plantilla desconocida cae a `T1`/`T3` según el formato.

Un sidecar viejo con `"artwork": "breathe"` sigue abriendo: el campo se ignora y la portada se dibuja quieta.

### Perfiles tipográficos por familia

Cada canción guarda un perfil por familia en `params.family_profiles`, un mapa abierto keyed por el identificador de la familia ([14 · Contrato de plantilla](14-contrato-de-plantilla.md#familia)): las tres actuales y las que se agreguen. El perfil contiene la tipografía (fuente, peso, tamaño, color, alineación, líneas visibles) **y el aspecto** (estilo, paleta, subrayado y bloque de fondo). El interlineado, el aire y el espaciado se retiraron de la interfaz y vuelven al valor del manifiesto.

- Al abrir una canción, manda el snapshot del formato (`params`): es lo que renderiza y no puede cambiar el primer render. El perfil de la familia activa se aplica; si no existe o le faltan los campos de aspecto, se siembran desde `params` y se guardan en el siguiente autoguardado.
- Al cambiar de familia se guarda el perfil de la anterior (con aspecto) y se restaura el de la nueva, o los defaults de su manifiesto si no existe. Cambiar entre variantes de la misma familia conserva el ajuste del usuario; solo la ficha y el resaltado vuelven del manifiesto al saltar a Gradiente o Editorial, como siempre.
- **Restaurar tipografía de esta familia** borra solo el perfil activo y vuelve a los defaults del manifiesto; los otros perfiles no se tocan.
- Un sidecar sin `family_profiles` sigue abriendo: `serde` aplica el mapa vacío. Los perfiles viejos sin campos de aspecto abren con `None` en ellos y se siembran desde `params`. No hay migración de esquema.
- Los perfiles viven en el sidecar: cada canción puede tener su propia configuración por familia. El logo también vive en el proyecto, por formato.

### Perfiles por formato

`format_profiles` guarda una instantánea de composición y salida por formato. El `params` superior es la instantánea del formato activo; la otra se conserva para cuando se vuelve a él.

- **Independientes por formato:** ficha, estilo de letra, paleta, subrayado, resaltado, fondo (paleta, colores, intensidad y dirección), ajustes editoriales (incluida la posición y el tamaño de la imagen y del logo), posición de letra, tamaños de título/artista/línea de tiempo, cierre de YouTube, cierre de TikTok, `clip_from`, `clip_to` y `fps`.
- **Compartidos:** canción, letra, metadatos, perfil tipográfico por familia, portada elegida, imagen editorial, logo elegido y sus rutas.
- Al cambiar de formato se guarda la instantánea saliente y se carga la entrante; no se copian tamaños, colores, posición, cierre ni recorte.
- Si la instantánea del otro formato no existe —por ejemplo, en un sidecar viejo— se crea desde los valores del manifiesto de su plantilla contraparte. No hay migración de esquema.
- Los tamaños de metadatos y el encuadre siguen teniendo sus propios campos `editorial_meta_h_*`/`editorial_meta_v_*` y `artwork_*`/`artwork_h_*`; cada instantánea conserva ambos juegos.

### Fragmento y cierre

`params.clip_from` y `params.clip_to` guardan las marcas del fragmento vertical. La ventana las carga al abrir y las actualiza con **Usar este segundo** y **Marcar final**. En horizontal no se muestran y el export usa el tema completo.

- **Horizontal:** el cierre se superpone a los últimos `end_screen_duration` segundos del clip. La duración total no cambia.
- **Vertical:** el clip termina en `clip_to`; se añade **1 segundo** de video y audio, y después el cierre. La duración total es `(clip_to - clip_from) + 1 + duración del cierre`.
- El cierre vertical de YouTube usa el logo oficial y la animación original de suscripción. El cierre de TikTok usa la composición vertical renderizada con HyperFrames (`@Kumbia_Sound` + invitación a YouTube).
- `tiktok_end_screen_enabled` solo se aplica en vertical. En horizontal se ignora y se usa el cierre de YouTube. Las dos configuraciones son independientes.
- Un sidecar sin los campos nuevos sigue abriendo con `serde(default)`. No hay migración de esquema.

La imagen elegida se guarda como **ruta absoluta**. Si el archivo se movió o borró, la app avisa y usa la portada del audio; no rompe la sesión.

### Reglas de carga

| Situación | Comportamiento |
|---|---|
| El sidecar no existe | Se usan los metadatos del audio y los valores por defecto. Sin aviso: es el caso normal la primera vez. |
| JSON inválido | Se preserva en un `.bak` junto al audio (sin pisar uno previo; el aviso dice la ruta real o que no se pudo copiar), se avisa en la barra de estado y se usan los tags. |
| `schema` mayor que `4` | Error legible al abrir; el archivo no se toca. |
| `schema` 1 a 3 | Se aceptan (con la migración de fps anterior a 4); los campos nuevos quedan en `null`/`tag`. Al guardar se escribe esquema 4. |
| Campos faltantes | `serde` aplica los valores por defecto; un sidecar viejo sigue abriendo. |
| Audio sin letra | Se abre igual. Se puede crear una letra manual; sin líneas con tiempo, exportar queda bloqueado. |
| Fuente elegida sin contenido | Cae a la otra fuente disponible; si no hay ninguna, queda vacía. |

### Reglas de guardado

- **Autoguardado con 400 ms de retardo** desde el frontend, tras cualquier cambio de ficha o parámetro.
- **Escritura atómica:** archivo temporal → `rename` sobre el destino. Un corte a mitad no deja un JSON a medias.
- **Barreras explícitas:** exportar hace `flushSave()` antes de leer los parámetros, y cerrar la ventana vuelca la escritura pendiente. Sin esto se perdía el último cambio (ver [D-T03](../historial/51-decisiones-tecnicas.md#d-t03)).
- **Nunca se escribe en el audio de forma automática.** Solo el botón **Guardar en el audio…**, con confirmación, escribe LRC y el comentario de tiempos; antes copia `<audio>.kumbia-bak`.
- La letra manual se guarda en el sidecar con el resto del proyecto; cada marca del editor se autoguarda.
- Los perfiles tipográficos por familia se autoguardan con el proyecto; no hay un archivo de preferencias aparte.
- Las instantáneas de composición y salida por formato (`format_profiles`) se autoguardan con el proyecto; cambiar de formato no crea un sidecar adicional.
- Si el contenedor no admite los campos, la escritura falla con mensaje y el sidecar sigue siendo la fuente.

## Posición del logo

El logo —precargado o propio— se ajusta en el proyecto. `editorial_logo_scale`,
`editorial_logo_x` y `editorial_logo_y` viven en `params` y en el perfil de cada
formato, y `logo_customized` dice si el usuario los tocó.

- `logo_customized = false`: se usan los defaults calibrados del manifiesto.
  Un sidecar anterior al ajuste abre así y conserva la posición de fábrica.
- `logo_customized = true`: mandan los tres valores del proyecto.
- El arrastre de «Ajustar logo» escribe esos mismos valores; ya no crea un
  ajuste distinto por plantilla.
- `%APPDATA%\EditorVideoKumbia\plantillas.json` se conserva **solo como lectura
  de compatibilidad** para proyectos viejos y para la CLI. La ventana deja de
  escribirlo; al restablecer el logo, borra la entrada de esa plantilla.
- La CLI que renderiza desde una plantilla no lee el sidecar de la canción: sigue
  usando el override global. El export de la ventana sí usa la posición por
  canción y formato. Es una diferencia conocida de la puerta CLI.

## Proyecto rockola

Archivo independiente del sidecar por canción, junto al audio maestro:
`<maestro>.kumbia-rockola.json` (esquema propio, `ROCKOLA_SCHEMA` en `kumbia-core`). No referencia los
sidecars individuales: cada segmento lleva sus datos de exhibición. Estructura:

- `audio`: ruta del maestro ya pegado fuera de la app y su duración medida. La app nunca reescribe este archivo.
- `template` / `render`: plantilla del proyecto (una para toda la rockola) y
  formato de exportación (30 fps obligatorio).
- `segments[]`: `start_ms`, `end_ms`, `meta` (la misma ficha del sidecar),
  `artwork_path`, `artist_photo_path` y `lyric_lines` con tiempos **locales**.
- `photo_cues[]`: foto de época con `start_ms`, `end_ms`, `image_path` y
  `caption` opcional; independiente de los segmentos.

Reglas: 1–15 segmentos ordenados y sin solapes dentro del audio; los cues de
letra caen dentro de su segmento; los cues de foto no se solapan entre sí
(huecos permitidos). Al construir el plan, la letra se fusiona con offset en
un solo documento absoluto; lo guardado nunca se reescribe. Los sidecars por
canción no cambian ni se migran.

## Lo que no se guarda

- La letra **del tag** (vive en el audio; la manual sí se guarda en el sidecar).
- El video exportado (va donde el usuario elija).
- Los cambios de plantilla (son de solo lectura).
- El historial de deshacer.

## Relacionado

- [12 · Contrato LRC](./12-contrato-lrc.md) — el contenido que no se copia al sidecar.
- [14 · Contrato de plantilla](./14-contrato-de-plantilla.md) — los parámetros que el sidecar elige.
- [23 · Integridad y errores](../arquitectura/23-integridad-y-errores.md) — respaldos, bordes y validación.
