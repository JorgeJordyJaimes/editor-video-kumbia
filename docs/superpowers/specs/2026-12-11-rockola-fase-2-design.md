# Rockola (fase 2) — diseño

> **Estado:** aprobado por el propietario el 2026-12-11 (incluido el fundido de la decisión 12). La primera entrega implementa modelo + renderer + plantilla R-B por CLI, y el editor en la ventana (pestaña «Rockola»: segmentos, épocas, letra por segmento, guardar y exportar) quedó implementado en su primera versión.
> Las decisiones de las secciones 3 y 9 se tomaron en sesión con el propietario
> el 2026-12-11. Los valores por defecto de la sección 10 quedan marcados para
> revisión; no se implementa nada hasta aprobar este documento.

Fecha: 2026-12-11
Dueño del tema: modelo de proyecto (`kumbia-core`), motor de render (`kumbia-render`, `kumbia-paint`) y ventana (`apps/desktop`)
Referencias: [34 · Rockola](../../identidad/34-rockola.md) (dueño visual), RF-34 a RF-40 en [10](../../especificacion/10-requerimientos-funcionales.md), [13 · Modelo de datos](../../especificacion/13-modelo-de-datos.md), [14 · Contrato de plantilla](../../especificacion/14-contrato-de-plantilla.md), [04 · Fases](../../producto/04-fases-y-estado.md)

## 1. Intención

Construir la salida 3 («rockola»): un video horizontal de 30–45 minutos con
10–15 canciones encadenadas, pensado para verse en un televisor a 3 m («modo
TV», ver 34). Hasta hoy `PieceKind::Rockola` existe en el enum (`crates/kumbia-core/src/project.rs:17`) y el contrato de plantilla reserva las regiones `index` y `runway` (ver 14), pero no hay modelo de proyecto, plan de render ni UI para este formato.

Dos necesidades del propietario moldean este diseño:

1. **Una foto por época del cantante**, con su propio inicio/fin en el audio y
   un texto que la acompañe (p. ej. «1974–1979»). Las épocas no coinciden
   necesariamente con los límites de las canciones.
2. **El audio grande lo pega el propietario fuera de la app** (Adobe Audition).
   La app importa ese maestro y permite escribir la letra de todos los temas
   que contiene, marcando timestamps como en los videos actuales.

## 2. Hallazgos del código actual

- `Project` guarda **un** audio, **una** letra, **una** ficha y **una** portada (`crates/kumbia-core/src/project.rs:117-133`). No hay secuencia de unidades.
- El fotograma se compone como función del instante: `Renderer::compose(t_ms)` (`crates/kumbia-render/src/renderer/mod.rs:1463`), y `LyricDoc::active_at(t_ms)` ya resuelve «qué verso está activo» por tiempo (`crates/kumbia-core/src/lyrics.rs:97`). El patrón «cue activo según `t`» existe y es reutilizable.
- La portada y la ficha se construyen **una sola vez** al abrir el proyecto (`with_media`, `renderer/mod.rs:610-752`) y `draw_media` dibuja esos rasters precacheados en cada fotograma (línea 1701). No hay selección por tiempo de imagen ni de ficha.
- Ya existe dibujo de texto asociado a la foto: `build_editorial_artist` (línea 2862) rasteriza un texto junto a la región de la foto. Un rótulo de época es el mismo patrón con otro string por cue.
- El pipeline exporta **un solo archivo de audio** como única entrada de audio (`crates/kumbia-render/src/pipeline.rs:603-607`) y `RenderPlan::from_project` deriva la cantidad de fotogramas de `audio.duration_ms` (`crates/kumbia-render/src/lib.rs:66-76`). Un maestro de 45 min entra en ese camino sin cambios: 81.000 fotogramas a 30 fps.
- El parser LRC acepta minutos sin tope práctico (`parse_timestamp`, `crates/kumbia-core/src/lrc.rs:292-324`), así que timestamps absolutos de hasta 45+ min son válidos.
- El editor de letra manual ya funciona sobre un documento con «usar este segundo» (`apply_manual_lyrics` en la app). Hoy opera sobre el proyecto completo; en rockola debe operar por segmento.
- Algunas familias construyen el **fondo desde la portada** (gradiente/ambiental, `with_media` líneas 631-649). Si la imagen cambia por época, esos fondos quedan fuera de esta fase salvo precaché por cue.

## 3. Decisiones cerradas (sesión 2026-12-11)

1. **Audio maestro único (v1).** El propietario pega los 10–15 temas en Adobe Audition y exporta un solo archivo. La app **no** concatena, recorta ni funde audio. Concatenar dentro de la app queda fuera de alcance, revisable en una fase posterior.
2. **Proyecto rockola autónomo.** Archivo propio junto al audio maestro (ver §10.3), con su propia lista de segmentos. No referencia los sidecars individuales de cada canción: ficha, imágenes y letra se ingresan en este proyecto. Los proyectos individuales no se tocan.
3. **Una plantilla por proyecto.** Se elige con letra (familia R-A) o sin letra (R-B/R-C) para toda la rockola. Parámetros globales del proyecto; por tema solo cambian identidad y tiempos (ficha, imágenes, letra, inicio/fin).
4. **Letra local + offset.** Cada segmento guarda su letra con tiempos locales (su tema empieza en 0). Al construir el plan se fusiona en un solo `LyricDoc` absoluto sumando el inicio del segmento. Ningún archivo de letra se reescribe: el offset es decisión de presentación (regla 2 de `AGENTS.md`). Con plantilla con letra, la letra sincronizada es **obligatoria en todos los segmentos** (preflight los lista antes de renderizar). Con plantilla sin letra no se dibuja, pero se conserva como referencia.
5. **Segmentos con inicio y fin manuales.** Cada tema declara `start_ms` y `end_ms` sobre el maestro. Se valida orden creciente, sin solapes y dentro de la duración del audio.
6. **Dos programaciones independientes en la misma línea de tiempo:**
   - **Segmentos de canción:** ficha del tema, portada, letra, índice, pasarela y arco.
   - **Cues de foto por época:** imagen del cantante + texto de etapa (p. ej. «1974–1979»), cada uno con su inicio/fin. Una época puede abarcar varios temas.
7. **Foto de artista por unidad, con fallback.** Cada segmento puede tener foto de artista; si falta, se usa su portada. Cadena de fallback del visual de artista: cue de foto activo → foto del artista de la unidad → portada de la unidad.
8. **Encuadre automático de la plantilla.** En rockola se ignora el foco/zoom guardado por tema en proyectos individuales. Nada de eso se copia al proyecto rockola.
9. **Visual del panel 1 (R-A) por proyecto:** tornamesa, portada o cara del cantante. Si es «cara», usa la cadena de fallback de la decisión 7.
10. **Construcción incremental y A/B por extracto.** Primero se valida el render largo real (spike en `--release`), luego segmentos sobre el layout actual, después las plantillas R-A/R-B; R-C queda como experimento con decisión go/no-go tras ver la pasarela en TV real (ver §11). La comparación A/B se hace con un extracto que cruce un cambio de tema, no con tres renders completos.
11. **Sin presupuesto de render todavía.** NFR-03 fue descartado (D-P18); se mide en el spike y con esos datos se propone presupuesto. La reanudación de renders largos se decide con esa medición.
12. **Fundido cruzado de medios en los bordes.** Al cruzar un inicio de segmento o de cue de foto hay fundido cruzado de la pila de medios (foto, portada, ficha y rótulo de época), centrado en el borde marcado: la ventana dura 600 ms por defecto, parametrizable por plantilla entre 0 y 1,5 s; 0 reproduce el corte seco. La letra, el índice y la pasarela cambian justo en el borde, sin fundir el cuadro completo. La operación ya existe: `Raster::draw` acepta opacidad (`crates/kumbia-paint/src/lib.rs:358`).

## 4. No objetivos

- No pegar, recortar ni nivelar audio dentro de la app; no leer marcadores de Audition.
- No modificar los sidecars ni los audios de los temas individuales, ni escribir tags (regla 1 de `AGENTS.md`).
- No mezclar plantillas con y sin letra dentro de un mismo proyecto.
- No fundir el cuadro completo entre temas: letra, índice y pasarela cambian en el borde; el fundido aplica solo a la pila de medios (decisión 12).
- No construir fondos derivados de la foto programada (gradiente/ambiental por cue) en esta fase.
- No progreso en R-B: sigue pendiente de diseño en 34 (§Pendientes de diseño); esta spec no lo inventa.
- Sin banner permanente, sin espectro de barras, sin R-D «carrusel» (34, D-P02, D-P16).

## 5. Modelo de datos propuesto

Archivo nuevo e independiente del sidecar por canción (schema propio, p. ej. `schema: 1`), junto al audio maestro: `<maestro>.kumbia-rockola.json`. Los sidecars existentes (`schema` actual) no cambian; abrir un archivo rockola en el flujo de canción se rechaza con error claro.

```json
{
  "schema": 1,
  "kind": "rockola",
  "audio": { "path": "ruta/al/maestro.mp3", "duration_ms": 2700000 },
  "template": { "id": "RA", "params": { } },
  "render": { "width": 1920, "height": 1080, "fps": 30, "crf": 16 },
  "segments": [
    {
      "start_ms": 0,
      "end_ms": 224000,
      "meta": { "title": "…", "artist": "…", "album": null, "year": 1975, "label": null, "catalog": null, "bpm": null },
      "artwork_path": "carpeta/portada.jpg",
      "artist_photo_path": null,
      "lyrics": [ { "text": "…", "start_ms": 12000, "end_ms": null, "kind": "lyric", "blank": false } ]
    }
  ],
  "photo_cues": [
    { "start_ms": 0, "end_ms": 744000, "image_path": "carpeta/1974.jpg", "caption": "1974–1979" }
  ]
}
```

- `meta` reutiliza el tipo `Meta` de `kumbia-core` (mismos campos opcionales).
- `lyrics` reutiliza la representación de líneas del editor actual, con tiempos **locales** al segmento (`0 ≤ start < end` del segmento para los cues sincronizados). La representación exacta en disco (líneas serializadas vs texto LRC local) es margen del builder; el requisito es que lo guardado sea local y el offset se aplique solo al construir el plan.
- `photo_cues` puede estar vacío: sin cues manda la cadena de fallback de la decisión 7.
- Rutas de imagen: relativas a la carpeta del proyecto rockola cuando el archivo vive ahí; absolutas en caso contrario (margen del builder, pero se resuelven y se validan al abrir).

### Validación (al abrir y antes de exportar)

- Segmentos ordenados por `start_ms`, sin solapes, `end_ms > start_ms`, dentro de `[0, audio.duration_ms]`.
- Cues de foto ordenados y sin solapes (huecos permitidos, ver §10.1).
- Todo cue de letra sincronizado dentro de su segmento; con plantilla con letra, todo segmento debe tener al menos un cue sincronizado.
- Todo archivo referenciado (imágenes de segmentos y de cues) existe; si falta, el preflight lo reporta **antes** de un render de 45 min, no a mitad.
- `kind == Rockola` exige fps 30 (34: 30 fps obligatorio en rockola).

## 6. Plan de render y motor

Sin motor nuevo: otro plan sobre el mismo proyecto, como pide 20/34.

- `RenderPlan` se construye desde el proyecto rockola igual que hoy: duración = maestro, fotogramas = duración × 30 fps. El pipeline (un solo input de audio, escritura en orden) no cambia.
- Al construir el plan:
  - Se fusiona la letra: un `LyricDoc` absoluto con cada cue desplazado por el `start_ms` de su segmento. Las estrofas se conservan separadas por segmento (la línea en blanco entre temas ya es la frontera natural).
  - Se precachean, por segmento, la portada encuadrada a su región y la ficha rasterizada desde su `meta`; y por cue de foto, la imagen encuadrada y su rótulo de época. Cada raster es de tamaño de región (mismo criterio que `build_artwork_from` hoy), en `Arc` compartido.
- `compose(t_ms)` elige segmento activo y cue de foto activo con la misma regla semántica que `active_at` (último `start <= t < fin`), y dibuja desde las cachés. Preview y export comparten este camino (WYSIWYG intacto).
- La letra activa se resuelve sobre el documento fusionado sin tocar `timeline.rs`. Nota de rendimiento: `active_at` recorre todos los cues; con ~900 líneas y 81.000 fotogramas se mide en el spike (§11) y solo si pesa se añade un índice ordenado al construir el plan.
- **Transición en los bordes** (decisión 12): dentro de la ventana de fundido, `draw_media` dibuja la capa saliente con opacidad `1−p` y la entrante con `p`, tanto para la foto/rótulo al cruzar un cue como para portada/ficha al cruzar un segmento. El marco de la región es geometría fija y se dibuja una sola vez. El zoom suave («breathe») se desactiva dentro de la ventana o compone cada capa en el búfer temporal por turno; es margen del builder (§9). Fuera de la ventana se dibuja una sola capa, como hoy.
- Los fondos de las plantillas rockola son fijos (pizarra), no derivados de la foto programada (§4).

## 7. Capas nuevas por plantilla

- **Índice** (RF-40 revisado): lista de segmentos; fila activa encendida; título en una línea con elipsis; sin scroll; 15 como techo. Se dibuja atenuado salvo la fila activa (regla de densidad de 34).
- **Pasarela** (R-A, RF-36/RF-37): tira de portadas al pie, todas en gris salvo la activa a color con transición (excepción B/N de 34). Movimiento: deriva + ease al centro, **previa verificación en TV real** (§11); si marea, la deriva se retira y queda solo el ease.
- **Arco** (R-C, RF-39): línea de tiempo total con un rombo por segmento (posiciones desde los `start_ms`; el último rombo usa el `end_ms` del último segmento) y etiqueta de tiempo en el activo. Solo si el go/no-go de §11 lo aprueba.
- **Rótulo de época:** texto del cue de foto activo, dibujado con el patrón de texto-sobre-foto existente. Es un dato distinto de la ficha del tema: la plantilla no repite el artista en ambos sitios (cada dato una vez por cuadro). Si la plantilla no tiene región para el rótulo, el cue se dibuja sin texto.

Las regiones `index` y `runway` ya están reservadas en el contrato de plantilla (14); `arc` requeriría reservar la suya al aprobar R-C.

## 8. Interfaz

La ventana actual abre «una canción» (audio + sidecar). La rockola abre un **proyecto rockola** (maestro + archivo `.kumbia-rockola.json`). Reutiliza preview, scrub, play/pausa y exportación existentes (un solo audio largo).

- **Tabla de segmentos:** agregar/quitar, inicio/fin editables (con «usar este segundo actual» para ambos bordes), orden fijado por el inicio. Al seleccionar un segmento: ficha editable, selector de portada, selector de foto de artista y editor de letra.
- **Editor de letra por segmento:** reproduce el maestro; al escribir una línea, el timestamp se guarda **local** (segundo actual − `start_ms` del segmento). Cambiar el inicio del segmento desplaza la ventana de edición, no reescribe tiempos guardados.
- **Tabla de cues de foto:** agregar/quitar, imagen, texto de etapa e inicio/fin (también con «usar este segundo»). Sin cues, el proyecto usa el fallback por unidad.
- **Panel de plantilla:** el existente, con alcance global (una plantilla y unos params para todo el proyecto). Los controles de encuadre de portada no aplican en rockola (decisión 8) y deben ocultarse/deshabilitarse ahí.
- **Preflight de exportación:** lista segmentos sin letra sincronizada (si la plantilla es con letra), archivos de imagen faltantes y solapes; no arranca el render con errores.
- Salto rápido entre segmentos en la preview («ir al tema») como mejora de usabilidad; su forma exacta es margen del builder.

## 9. Decisiones cerradas y margen del builder

Cerradas en §3. Queda como criterio del builder, sin cambiar la arquitectura:

- Representación exacta de la letra por segmento en disco (líneas serializadas o LRC local).
- Resolución de rutas de imagen y mensajes de error del preflight.
- Medidas tipográficas del rótulo de época por plantilla y su región exacta (junto a la foto o en la ficha).
- Si el spike lo justifica, índice ordenado de cues para `active_at`.
- Forma del salto entre segmentos en la preview.

## 10. Valores por defecto adoptados

1. **Huecos entre segmentos permitidos** (sin solapes). Durante un hueco se mantiene el visual de la unidad anterior, sin letra activa y con su progreso completo; la unidad activa cambia en el `start_ms` de la siguiente.
2. **Archivo del proyecto junto al audio maestro**: `<maestro>.kumbia-rockola.json`, en el mismo espíritu que el sidecar por canción vive junto a su audio (13).
3. **Huecos entre cues de foto:** se mantiene el cue anterior; antes del primer cue manda el fallback por unidad (decisión 7).

## 11. Etapas y puertas de verificación

| Etapa | Entrega | Puerta |
|---|---|---|
| 0 · Spike | Render en `--release` de un maestro real (~45 min) con letra fusionada y dos fotos que cambian por timestamp, sin UI nueva | Tiempo medido en EQ-D01/EQ-LAP; fotogramas reales mirados antes/después del cambio de foto |
| 1 · Modelo | Tipos `Segment`/`PhotoCue`, validación, fusión de letra con offset, pruebas de borde (`start−1`, `start`, `end`) | `cargo test` en verde; proyectos viejos abren igual |
| 2 · Render por segmentos | Preview y export cortando por segmento con el layout actual tipo T1 (sin índice/pasarela) | Fotograma real en un cambio de tema |
| 3 · UI | Tablas de segmentos y cues, editor de letra por segmento, preflight | Flujo completo: Audition → proyecto → exportar extracto |
| 4 · R-A/R-B | Plantillas `RA`/`RB`, índice, pasarela; prototipo de pasarela mirado en TV a 3 m | Aprobación visual en televisor |
| 5 · R-C | Arco y vinilo | Go/no-go tras la etapa 4 |

> **Etapa 0 ejecutada el 2026-12-11:** render completo de 45 min medido en EQ-LAP en 24,7 min (54,6 fps; componer = 84 % del tiempo), 900 cues sin costo apreciable y fundido de fotos/rótulos verificado en fotogramas del borde. Detalle y decisiones que salen de ahí (propuesta de presupuesto ≤ 40 min, sin índice de cues, sin reanudación en v1) en [55 · Spike rockola 0](../../historial/55-spike-rockola-0.md).

## 12. Pruebas

En `kumbia-core`:

- Fusión de letra: cues locales de dos segmentos producen tiempos absolutos correctos y ningún cue cruza su segmento.
- Validación: solapes, fuera de rango, segmento sin letra con plantilla con letra, cue de foto solapado, fps ≠ 30 en rockola.
- Segmento activo y cue activo en los bordes exactos (`start−1`, `start`, `end−1`, `end`).

En `kumbia-render`:

- Un fotograma en `t = 12:23.9` muestra la foto anterior y en `t = 12:24.0` la siguiente, con su rótulo de época.
- A mitad de la ventana de fundido, los píxeles de la foto son la mezcla de ambas capas; antes y después de la ventana se dibuja una sola. Con duración 0 el comportamiento es el corte seco.
- Hueco entre segmentos: sin letra activa y con la ficha/visual anterior.
- Ficha y portada cambian al cruzar el inicio de un segmento; la letra activa es la del segmento correcto.
- Sin cues de foto: manda el fallback (foto del artista de la unidad, luego portada).

En la app:

- Roundtrip guardar/abrir del proyecto rockola; un sidecar de canción no se ve afectado.
- Preflight reporta segmento sin letra e imagen faltante sin arrancar el render.

## 13. Documentos dueños a actualizar al aprobar/cerrar

No se tocan hasta la aprobación (y según `AGENTS.md`, solo a pedido expreso):

- [34](../../identidad/34-rockola.md): el modelo «audio maestro pegado fuera» y los cues de foto por época pasan a ser parte del alcance; se retiran los pendientes que esta spec resuelve.
- [10](../../especificacion/10-requerimientos-funcionales.md): RF-34 a RF-40 se alinean; cues de foto por época como RF nuevo o extensión de RF-38.
- [13](../../especificacion/13-modelo-de-datos.md): tercer plano, el proyecto rockola y su archivo.
- [14](../../especificacion/14-contrato-de-plantilla.md): regiones `index`/`runway` dejan de estar reservadas; región del rótulo de época si la plantilla lo declara.
- [04](../../producto/04-fases-y-estado.md): la fase 2 se divide en las etapas de §11.
- [41](../../operacion/41-rendimiento.md): medición real del spike, con presupuesto propuesto si el propietario lo fija.
