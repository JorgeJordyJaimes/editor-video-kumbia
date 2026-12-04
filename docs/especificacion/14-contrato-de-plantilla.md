# 14 · Contrato de plantilla

> **Documento canónico del manifiesto.** Define qué es una plantilla, qué puede declarar, qué se valida y qué no se puede tocar. La lista concreta de las 14 está en [31 · Catálogo](../identidad/31-catalogo-de-plantillas.md); el estilo de la familia chicha, en [30 · Estilo chicha](../identidad/30-estilo-chicha.md).
> Implementación: `crates/kumbia-core/src/template.rs`, `kumbia-render/src/skin.rs`, `kumbia-render/src/families.rs`, `templates/*/manifest.json`, `templates/familias/*.json`.

## Qué es una plantilla

Una **carpeta**, no código:

```
T1/
  manifest.json        id, formato, regiones, parámetros, piel
  layers/board.svg     pizarra + collage + marco
  layers/wordmark.png
  layers/sticker-letra.svg
  layers/note.svg
  fonts/display.ttf
  fonts/lyric.ttf
```

Las rutas de `skin` son **relativas a la carpeta del manifiesto**. Una plantilla vertical puede reutilizar los assets de T1 con `../T1/...` sin duplicar binarios.

## Manifiesto

### Campos

| Campo | Tipo | Obligatorio | Qué hace |
|---|---|---|---|
| `schema` | entero | sí | Versión del contrato. Si es mayor que la soportada, se rechaza. |
| `id` | texto | sí | Identificador único (`T1`, `T3_PIZARRA`, …). |
| `name` | texto | sí | Nombre visible en el selector. |
| `version` | texto | sí | Versión de la plantilla. |
| `checksum` | texto | no | **Reservado para fase 2.** Vacío mientras las plantillas viajen en el binario (ver [D-P11](../historial/50-decisiones-de-producto.md#d-p11)). |
| `family` | texto | no | Familia declarada: identificador de `templates/familias/<id>.json`. Sin ella, se deriva de `backdrop` (`gradient`→`lyrics`, `editorial`→`editorial`, resto→`chicha`). |
| `format.width`, `format.height` | enteros | sí | Resolución nativa (1920×1080 o 1080×1920). |
| `format.fps` | enteros | sí | Tasas admitidas, en orden de preferencia. Se valida `1..=240`. |
| `regions` | mapa nombre → región | sí | Rectángulos normalizados 0–1. |
| `params` | mapa nombre → especificación | no | Parámetros que el usuario puede cambiar. |
| `safe_area` | `{top,right,bottom,left}` | no | Margen que ninguna interfaz externa debe tapar. |
| `fonts` | lista de roles | no | `display`, `lyric`. |
| `skin` | `{board,wordmark,sticker,note,fonts}` | no | Assets de la piel. Sin `skin`, se usa el set embebido de T1. |
| `backdrop` | `solid` / `ambient_artwork` / `gradient` / `editorial` | no | Fondo sólido, portada ampliada, degradado desde la foto o superficies planas editoriales. |
| `artwork_style` | `framed` / `bleed` / `polaroid` / `cinematic` | no | Cómo se enmarca la portada dentro de su región. |
| `ficha_style` | `chicha` / `cinematic` / `editorial` | no | Estilo de la ficha documental. |
| `progress_style` | `chicha` / `cinematic` / `editorial` | no | Barra con onda, línea fina o reproductor con acento. |
| `framing` | booleano | no | Permite encuadre manual de la portada también en horizontal. |
| `ficha_align` | `left` / `center` / `right` | no | Alineación de las filas de la ficha. |
| `sticker` | booleano | no | Dibuja la etiqueta `LETRA` sobre la región de letra (por defecto `true`). |
| `note` | booleano | no | Dibuja la nota instrumental en los silencios (por defecto `true`). |

### Regiones

Coordenadas normalizadas: `(0,0)` arriba a la izquierda, `(1,1)` abajo a la derecha. Permiten que 16:9 y 9:16 compartan motor.

| Región | Uso |
|---|---|
| `artwork` | Portada, foto o recorte. |
| `title` | Título del tema (vertical). |
| `ficha` | Artista, álbum, sello, año. |
| `lyric` | **Obligatoria.** Línea activa y vecinas. |
| `track` | Título y artista de la canción junto a la barra editorial. |
| `progress` | Onda y tiempos. |
| `cover` | Disco/portada de la familia Editorial. |
| `wordmark` | Logo del canal. |
| `index`, `runway` | Reservadas para la rockola (fase 2). |

Si una región no está declarada, esa capa no se dibuja. T2 y T3_CARTEL, por ejemplo, no tienen `artwork` por diseño. Si falta `cover`, la ventana oculta los controles del disco y no se dibuja la insignia; es el caso de `EDITORIAL_V`.

### Parámetros

Un parámetro es un valor **tipado y cerrado**:

```json
"palette": {
  "kind": { "type": "choice", "options": ["chicha", "fuego", "lima", "oceano", "violeta", "dorado"] },
  "default": "chicha",
  "label": "Paleta"
}
```

Tipos admitidos: `bool`, `choice` (lista cerrada) y `number` (rango). Si un ajuste no está en el esquema, no existe para esa plantilla.

## Familia

La familia es **un archivo de datos con dueño único**: `templates/familias/<id>.json`, embebido en el binario y expuesto a la ventana por `list_families`. Las plantillas la referencian con el campo `family` del manifiesto. La identidad (rótulo, descripción, nota de tipografía) y los menús (estilos, paletas, subrayados, fuentes) que la ventana renderiza salen de acá; **ninguna familia vive escrita en el código de la ventana**.

```json
{
  "schema": 1,
  "id": "chicha",
  "label": "Chicha",
  "desc": "pizarra y collage del canal",
  "font_note": "El título y la ficha usan la piel de la plantilla; …",
  "fonts": [],
  "lyric_styles": ["gradient", "solid", "neon", "shadow"],
  "palettes": ["chicha", "fuego", "lima", "oceano", "violeta", "dorado", "cine"],
  "underlines": ["brush", "thin", "none"]
}
```

- `fonts` vacío = catálogo completo. Las plantillas de la familia no pueden ofrecer una fuente fuera de la lista.
- Los tres menús vacíos = la familia no usa el sistema de color de letra y la ventana oculta ese bloque (el caso Editorial).
- La fábrica de estilo/paleta/subrayado cuando el manifiesto no declara default es el **primer ítem del menú**; una prueba fija que coincide con los fallbacks históricos.
- Se valida: `schema` actual, id único, rótulo/descripción/nota no vacíos, menús vacíos o llenos en bloque, defaults de las plantillas dentro del menú de su familia, y toda plantilla del catálogo resuelve a una familia con archivo.
- El perfil por familia del sidecar guarda tipografía **y aspecto** (estilo, paleta, subrayado y bloque de fondo); ver [13 · Modelo de datos](13-modelo-de-datos.md).

**Agregar una familia** = crear su archivo, sumarlo a la lista embebida de `families.rs` (una línea, como una entrada de `CATALOG`) y apuntar las plantillas con `"family"`. Cero cambios en la ventana. **Ampliar una** = editar su archivo; la validación avisa si algún manifiesto queda desalineado.

La ventana expone un conjunto curado -ficha, formato, tipografía, grosor, tamaño, color, alineación, líneas visibles, estilo, paleta, fondo editorial, texto sobre la foto editorial, subrayado, resaltado y fps- y **vuelca esas elecciones al manifiesto antes de renderizar** (`apply_ui_params`). El interlineado, el aire entre bloques y el espaciado entre caracteres ya no se editan: se envían con el valor del manifiesto. Añade el encuadre y el zoom de la portada en vertical y en las plantillas con `framing`; horizontal y vertical guardan su propio encuadre. La ficha se ignora si la plantilla no tiene la región; estilo, paleta, fondo, subrayado, resaltado y tipografía se aplican siempre. El manifiesto declara los valores iniciales, no una lista que limite a la ventana. La CLI resuelve desde el manifiesto con el mismo fallback (Lilita One) que la app.

La familia Gradiente declara además `font_title`, `font_meta` y `font_ui` para los roles de título/artista, metadatos y tiempos; si faltan, heredan `font`. La ventana filtra las fuentes empaquetadas con las opciones del parámetro `font` del manifiesto: Gradiente ofrece Sora, Manrope, Space Grotesk y DM Sans; Editorial, Montserrat, Archivo Black, Sora y League Spartan. El selector de grosor se filtra por las caras reales de la fuente elegida. Una fuente o un peso guardado fuera de la lista se conserva como **(heredado)** para no romper proyectos viejos.

La pantalla final no se declara en cada manifiesto: es una capa común que la ventana inyecta como parámetros globales (`end_screen_*` y `tiktok_end_screen_*`) y el motor compone para cualquier plantilla. Los manifiestos solo aportan la identidad del video principal. En horizontal la capa muestra solo el logo grande centrado y la animación de suscripción debajo; mensaje, llamada y zonas no se dibujan. En vertical el cierre se añade después de un segundo extra y usa logo, mensaje y llamada; en horizontal se superpone al final del clip. El cierre de TikTok solo se considera en vertical y no reemplaza la configuración de YouTube.

## Validación

`Template::validate` rechaza:

1. `schema` mayor que el soportado.
2. `id` vacío.
3. Formato con ancho/alto cero o `fps` vacío.
4. Cualquier `fps` fuera de `1..=240` (un manifiesto que prometa más miente).
5. Una región con área no positiva o que se salga del cuadro.
6. Falta de la región `lyric`.
7. **Solape del `wordmark`** con `ficha`, `lyric`, `title`, `track` o `progress`: la marca no puede tapar datos.
8. **`wordmark` fuera de la zona segura** declarada por la propia plantilla.

Estas reglas corren en el test del catálogo: las 14 plantillas se validan en CI, así que ninguna futura puede reincidir sin romper el build.

El **ajuste del logo** vive en el proyecto, por canción y formato: escala y centro salen de `editorial_logo_*`, con `logo_customized` como distinción entre fábrica y ajuste. El recuadro de arrastre usa el rectángulo real del logo. La validación de solape y zona segura se aplica al manifiesto; el ajuste explícito del usuario se acota al cuadro y es una decisión con la previsualización delante.

## Zonas seguras

| Formato | Margen |
|---|---|
| TV / horizontal | 6 % inferior |
| Shorts / vertical | 15 % inferior y 10 % derecha |

Están declaradas en el manifiesto (`safe_area`) y se usan para validar el logo. La composición de la letra y la barra las respeta por geometría, no por casualidad.

## Agregar una plantilla

1. Crear `templates/<ID>/manifest.json` con formato, regiones y parámetros.
2. Agregar capas en `layers/` y fuentes en `fonts/`; declararlas en `skin` con rutas relativas.
3. **No se toca código.** `Skin::load` resuelve el paquete.
4. Como las plantillas viajan **compiladas** con `include_str!`, retocar una exige recompilar. Compartirlas como carpeta es fase 2.

Si hace falta código para una plantilla nueva, el contrato está incompleto (ver [20 · Repositorio](../arquitectura/20-repositorio.md)).

## Relacionado

- [13 · Modelo de datos](./13-modelo-de-datos.md) — los parámetros que el sidecar guarda.
- [30 · Estilo chicha](../identidad/30-estilo-chicha.md) — la identidad que toda plantilla comparte.
- [31 · Catálogo](../identidad/31-catalogo-de-plantillas.md) — las 14 y sus diferencias.
- [32](../identidad/32-referencias-16x9.md) / [33](../identidad/33-referencias-9x16.md) — de dónde sale cada geometría.
