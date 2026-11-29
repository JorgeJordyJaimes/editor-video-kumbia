# 13 · Modelo de datos

> **Documento canónico de lo que se persiste.** Define el sidecar por canción, el archivo global de posiciones y las reglas de carga y guardado. El manifiesto de plantilla tiene su propio contrato en [14](./14-contrato-de-plantilla.md).
> Implementación: `apps/desktop/src-tauri/src/lib.rs` y `crates/kumbia-render/src/overrides.rs`.

## Tres planos distintos

| Plano | Dónde vive | Quién escribe | Qué contiene |
|---|---|---|---|
| **Audio y tags** | El archivo de música | **Nadie en esta app** | Letra LRC, metadatos, portada |
| **Proyecto de la canción** | `<audio>.kumbia.json`, al lado del audio | La app (autoguardado) | Ficha corregida y parámetros elegidos |
| **Ajustes globales** | `%APPDATA%\EditorVideoKumbia\plantillas.json` | La app (al soltar el logo) | Posición del logo por plantilla |

La letra **no se copia al sidecar**: su fuente de verdad es el tag. El sidecar guarda decisiones de presentación, no contenido.

## Sidecar por canción

### Ejemplo

```json
{
  "schema": 1,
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
    "lyric_size": 1.0,
    "lyric_weight": "normal",
    "lyric_color": "auto",
    "lyric_align": "center",
    "lyric_line_height": 1.0,
    "lyric_lines": 3,
    "lyric_gap": 1.0,
    "artwork_path": null,
    "artwork_focus_x": 0.5,
    "artwork_focus_y": 0.5,
    "artwork_zoom": 1.0,
    "artwork_h_focus_x": null,
    "artwork_h_focus_y": null,
    "artwork_h_zoom": null
  },
  "fps": 30
}
```

### Campos

| Campo | Tipo | Notas |
|---|---|---|
| `schema` | entero | Hoy solo se acepta `1`. Otro valor → se respalda y se avisa. |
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
| `params.font` | id | `lilita_one`, `shrikhand`, …, o `system:<Familia>`. |
| `params.lyric_style` | `gradient` / `solid` / `neon` / `shadow` | |
| `params.palette` | `chicha` / `fuego` / `lima` / `oceano` / `violeta` / `dorado` / `cine` | |
| `params.underline` | `brush` / `thin` / `none` | |
| `params.highlight` | `wipe` / `full` | Barrido progresivo o resaltado completo. |
| `params.backdrop_palette` | `auto` / `violeta` / `azul` / `rojo` / `naranja` / `verde` / `neutro` / `manual` | Fondo de las plantillas Lyrics. `manual` usa los colores escritos a mano. |
| `params.backdrop_color` | color o `auto` | Color primario del degradado; solo aplica en `manual`. |
| `params.backdrop_glow` | color o `auto` | Color del resplandor; solo aplica en `manual`. |
| `params.backdrop_intensity` | número 0.15–1 | Presencia del degradado; 0.6 es el valor de siempre. |
| `params.backdrop_direction` | `diagonal` / `vertical` / `horizontal` / `diagonal_inv` | Dirección del degradado. |
| `params.lyric_size` | número 0.6–1.6 | Multiplicador del tamaño de letra. |
| `params.lyric_weight` | `normal` / `semibold` / `bold` | Grosor; se simula con dilatación cuando la fuente trae una sola cara. |
| `params.lyric_color` | color o `auto` | Color manual de la letra; `auto` usa la paleta del estilo. |
| `params.lyric_align` | `left` / `center` / `right` | Alineación dentro de la región de letra. |
| `params.lyric_line_height` | número 0.8–1.4 | Interlineado de una línea partida en dos renglones. |
| `params.lyric_lines` | entero 1–3 | Bloques visibles: activa; activa y siguiente; o anterior, activa y siguiente. |
| `params.lyric_gap` | número 0.5–2 | Aire entre los bloques de letra. |
| `params.artwork_path` | ruta o `null` | Imagen elegida a mano; `null` usa la del audio. |
| `params.artwork_focus_x` | número 0–1 | Punto focal horizontal del **vertical**. |
| `params.artwork_focus_y` | número 0–1 | Punto focal vertical del **vertical**. |
| `params.artwork_zoom` | número 1–3 | Zoom del encuadre vertical; 1 = cubrir. |
| `params.artwork_h_focus_x` | número o `null` | Punto focal horizontal del **horizontal**; `null` hereda el legado. |
| `params.artwork_h_focus_y` | número o `null` | Punto focal vertical del **horizontal**. |
| `params.artwork_h_zoom` | número o `null` | Zoom del encuadre horizontal. |
| `fps` | entero | Se acota a `1..=240` en el borde IPC. |

Los valores desconocidos no rompen: `Look::from_ids` cae a `gradient/chicha/brush`, `FichaLevel::parse` cae a `full` y la plantilla desconocida cae a `T1`/`T3` según el formato.

Un sidecar viejo con `"artwork": "breathe"` sigue abriendo: el campo se ignora y la portada se dibuja quieta.

La imagen elegida se guarda como **ruta absoluta**. Si el archivo se movió o borró, la app avisa y usa la portada del audio; no rompe la sesión.

### Reglas de carga

| Situación | Comportamiento |
|---|---|
| El sidecar no existe | Se usan los metadatos del audio y los valores por defecto. Sin aviso: es el caso normal la primera vez. |
| JSON inválido | Se copia a `<audio>.kumbia.bak`, se avisa en la barra de estado y se usan los tags. |
| `schema` distinto de `1` | Igual: copia `.bak`, aviso y tags. No se intenta migrar. |
| Campos faltantes | `serde` aplica los valores por defecto; un sidecar viejo sigue abriendo. |
| Audio sin letra | Se abre igual; exportar queda bloqueado. |

### Reglas de guardado

- **Autoguardado con 400 ms de retardo** desde el frontend, tras cualquier cambio de ficha o parámetro.
- **Escritura atómica:** archivo temporal → `rename` sobre el destino. Un corte a mitad no deja un JSON a medias.
- **Barreras explícitas:** exportar hace `flushSave()` antes de leer los parámetros, y cerrar la ventana vuelca la escritura pendiente. Sin esto se perdía el último cambio (ver [D-T03](../historial/51-decisiones-tecnicas.md#d-t03)).
- **Nunca se escribe en el audio** ni en sus tags.

## Ajustes globales: posición del logo

```json
{
  "T1": { "x": 0.895, "y": 0.065 },
  "T3": { "x": 0.42, "y": 0.05 }
}
```

- Ruta: `%APPDATA%\EditorVideoKumbia\plantillas.json`. Si `%APPDATA%` no existe, cae a `%TEMP%` para no romper el arranque.
- Es **global por plantilla**, no por canción: mover el logo de T1 lo mueve en todas las canciones que usen T1.
- Solo guarda la esquina superior izquierda de la región; el tamaño lo sigue decidiendo el manifiesto.
- Lo leen **la ventana y la CLI** desde `kumbia_render::overrides`, para que la misma canción no produzca dos videos según la puerta (NFR-08). Ver [D-T13](../historial/51-decisiones-tecnicas.md#d-t13).
- Los tests usan una carpeta aislada: el archivo real del usuario no se toca ni por accidente.

## Lo que no se guarda

- La letra (vive en el tag).
- El video exportado (va donde el usuario elija).
- Los cambios de plantilla (son de solo lectura).
- El historial de deshacer.
- La posición del logo (vive en `plantillas.json`, no en el proyecto).

## Relacionado

- [12 · Contrato LRC](./12-contrato-lrc.md) — el contenido que no se copia al sidecar.
- [14 · Contrato de plantilla](./14-contrato-de-plantilla.md) — los parámetros que el sidecar elige.
- [23 · Integridad y errores](../arquitectura/23-integridad-y-errores.md) — respaldos, bordes y validación.
