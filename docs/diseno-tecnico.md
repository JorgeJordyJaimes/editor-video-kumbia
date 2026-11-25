# Diseño técnico — Motor de video para Kumbia Sound

> Versión 0.1 · 2026-11-23 · Basado en `requerimientos.md` (45 RF, 16 NFR) y `estilo-chicha.md`.
> **Estado: propuesta para aprobación.** No se escribe código hasta que esto se apruebe.

---

## 1. Intención

Convertir **canción + letra sincronizada + plantilla** en un video terminado, en pocos pasos, con una identidad visual que no se pueda confundir con otro canal.

El sistema **no es un editor de video**. Es un **renderizador de plantillas con previsualización**. Esa distinción es la que hace el proyecto viable: no hay timeline libre, no hay herramientas de corte, no hay efectos por clip. Hay un documento (el proyecto) y un motor que lo dibuja.

## 2. Objetivos

1. Un tema completo (audio + LRC → MP4 1080p) en **cinco acciones o menos**.
2. Look chicha fiel: rotulación con degradado, contorno, rotación, pizarra, stickers.
3. Rockola de 45 minutos renderizada en **≤30 minutos**.
4. Determinismo: mismo proyecto + misma versión = mismo video.
5. Correr en las tres máquinas, incluida la más débil (Ryzen 5 2600, 12 GB, sin NVENC).

## 3. Anti-objetivos

- **No** habrá timeline multipista libre ni herramientas de corte manual.
- **No** se soportarán códecs de entrada exóticos: audio MP3/FLAC/M4A/WAV, imagen PNG/JPG, video H.264.
- **No** habrá 4K, macOS, Linux, ni proyectos portables entre máquinas.
- **No** se dependerá de ninguna GPU concreta ni de un encoder de fabricante.

## 4. Restricciones duras

| Restricción | Consecuencia |
|---|---|
| Stack actual: TypeScript + Rust (Tauri, WebView2) | El motor va en Rust; la UI y la previsualización en TS |
| Windows 11 x64 en las tres máquinas | Un solo objetivo de compilación |
| Sin NVENC en AMD | Nada de encoders por hardware como camino principal |
| 12 GB de RAM en la máquina del colaborador | Presupuesto de memoria ajustado; sin buffers gigantes |
| 45 min a 1080p30 = 81.000 fotogramas | El pipeline no puede ser "un fotograma por captura de navegador" |

## 5. Enfoques considerados

### P1 — FFmpeg puro: filtros + `subtitles` (libass)

El video se arma con un grafo de filtros: fondo PNG en bucle, letra como `.ass`, `overlay`, `drawtext`.

- **A favor:** casi no hay código propio; libass soporta karaoke (`\k`), contorno (`\bord`), sombra, rotación (`\frz`), posición y animación (`\t`).
- **En contra:** **no hay relleno degradado**, no hay línea base irregular, no hay tipografía "rotulada". Justo lo que define el look. Con 900 líneas en una rockola, el grafo de overlays se vuelve inmanejable.
- **Veredicto:** sirve para una versión "plana" de emergencia, no para la identidad.

### P2 — Captura de navegador (DOM/CSS → fotogramas)

Se dibuja la plantilla en HTML/CSS y se capturan fotogramas desde WebView2 o Chromium headless.

- **A favor:** el look chicha es trivial en CSS; reutiliza el stack del usuario.
- **En contra:** **3–8 horas** por 45 minutos. Rompe el presupuesto por un factor de diez.
- **Veredicto:** descartado para exportar. Se usa **solo para previsualizar**.

### P3 — Compositor propio en Rust (`resvg` + `tiny-skia`) → tubería a FFmpeg

Las capas se definen en **SVG** (degradados, contornos, rotación, texto como trazado). Se rasterizan una vez con `resvg`. Un compositor en Rust arma cada fotograma con `tiny-skia` y lo envía a FFmpeg por stdin, que codifica con x264.

- **A favor:** look exacto y completo; determinista; rápido; escala a 81.000 fotogramas; sin navegador; sin C++.
- **En contra:** hay que escribir el compositor y el bucle de render. Es el costo real del proyecto.
- **Veredicto:** **elegido**.

### P4 — Híbrido: capas PNG pre-renderizadas + `overlay` de FFmpeg

- **A favor:** muy poco código.
- **En contra:** animar 900 líneas con expresiones de `overlay` es frágil y difícil de depurar.
- **Veredicto:** queda como **atajo para el prototipo de la fase 1**, no como arquitectura final.

## 6. Arquitectura

```
┌──────────────────────────── UI (TypeScript / Tauri) ────────────────────────────┐
│  Proyecto · metadatos · elección de plantilla · parámetros · preview · exportar  │
└───────────────┬───────────────────────────────────────────────┬─────────────────┘
                │ comandos                                       │ frames (preview)
┌───────────────▼───────────────────────────────────────────────▼─────────────────┐
│                              Núcleo (Rust)                                       │
│                                                                                  │
│  tags ─── lrc ─── project ─── layout ─── paint ─── render ─── mux               │
│   │        │         │          │         │         │         │                 │
│   │        │         │          │         │         │         └─ FFmpeg (x264)  │
│   │        │         │          │         │         └─ bucle de fotogramas       │
│   │        │         │          │         └─ resvg / tiny-skia / cosmic-text     │
│   │        │         │          └─ regiones de la plantilla                      │
│   │        │         └─ modelo + reglas de negocio                               │
│   │        └─ parser/serializador LRC con parcheo in situ                        │
│   └─ lectura/escritura ID3 · Vorbis · MP4 (reutilizado de KumbiaTag)             │
└──────────────────────────────────────────────────────────────────────────────────┘
```

### Módulos

| Módulo | Responsabilidad | Reutiliza |
|---|---|---|
| `tags` | leer/escribir `USLT`, `LYRICS`, `©lyr`, `SYLT` | KumbiaTag |
| `lrc` | parsear, estructurar y **parchear** el LRC | KumbiaTag |
| `project` | modelo del proyecto, validación, migraciones | nuevo |
| `layout` | resolver regiones de plantilla a coordenadas | nuevo |
| `paint` | SVG → bitmap; texto → trazado; blit con alfa | nuevo |
| `render` | bucle de fotogramas, paralelismo, caché | nuevo |
| `mux` | FFmpeg: sonda, codificación, audio | nuevo |
| `ui` | pantalla de proyecto, preview, exportación | KumbiaTag |

## 7. Modelo de datos

### 7.1 Proyecto (JSON versionado)

```jsonc
{
  "version": 1,
  "kind": "lyric",                 // lyric | short | rockola | mix
  "audio": { "path": "...", "duration_ms": 245000 },
  "lyrics": { "source": "tags", "original": "[00:12.45] ...", "stanzas": [[...]] },
  "meta": { "artist": "Cielo Gris", "year": 1980, "album": "...", "label": "...",
            "catalog": "...", "bpm": 104 },
  "assets": { "artwork": "cover.png", "cutout": null },
  "template": { "id": "T1", "params": { "background": "drift", "ficha": "full" } },
  "render": { "width": 1920, "height": 1080, "fps": 30, "crf": 20 }
}
```

### 7.2 Modelo de letra

- **Estrofas como estructura, no como formato.** `stanzas: Cue[][]`. La línea en blanco del LRC es el separador; se conserva por construcción.
- `Cue { text, start_ms: Option<i64>, kind: Lyric | Instrumental }`. `None` = verso sin tiempo; nunca se activa.
- **La escritura de vuelta es un parcheo**: se reemplazan solo los timestamps en el texto original. No se re-serializa desde cero. Así es imposible perder una línea en blanco, un verso sin corchete o un encabezado `[ar:]`.
- Regla de activación: último `cue` con `start ≤ t + 150 ms`, idéntica a KumbiaTag.

### 7.3 Plantilla

Una plantilla es una **carpeta** con manifiesto, capas y fuentes:

```
T1/
  manifest.json        // id, versión, regiones normalizadas, esquema de parámetros
  layers/board.svg
  layers/stickers/letra.svg
  fonts/display.ttf, fonts/lyric.ttf
```

- Las **regiones** se declaran en coordenadas 0–1 (`artwork`, `lyric`, `index`, `runway`, `progress`, `ficha`, `wordmark`). Por eso 16:9 y 9:16 son el mismo motor con otro mapa.
- Los **parámetros** son un conjunto cerrado y tipado. Lo que no esté en el esquema no se puede cambiar.
- Las plantillas son **de solo lectura**: checksum en el manifiesto, sin editor de plantillas en la UI. El colaborador no puede romper la identidad.

## 8. Pipeline de render

Cinco pasadas, de las cuales solo dos son por fotograma:

```
1. Resolver      proyecto + plantilla → plan de composición (regiones, capas, cues)
2. Rasterizar    SVG → PNG (resvg) · una vez por capa y por línea
3. Precomponer   fondo estático (pizarra + collage + stickers + wordmark) → 1 bitmap
4. Fotogramas    fondo + capa activa + capa siguiente + progreso → rawvideo
5. Codificar     FFmpeg: libx264 + audio
```

- **Semántica de entrada de línea** (RF-12): fundido de 200 ms + desplazamiento de 12 px hacia arriba, calculado por interpolación en la pasada 4. La línea anterior sube y se atenúa.
- **Progreso**: la onda se dibuja una vez desde los picos del audio; el indicador recorre la silueta según `t`. En la rockola, el arco hace lo mismo sobre una trayectoria.
- **Paralelismo**: N hilos producen fotogramas en un anillo de buffers; un escritor los entrega **en orden** a FFmpeg. Nunca se reordena.
- **Salida**: `-f rawvideo -pix_fmt rgba` por stdin → `libx264 -preset veryfast -crf 20 -pix_fmt yuv420p -movflags +faststart`. Audio por defecto `aac 256k`; `copy` disponible si el contenedor lo permite.
- **Determinismo**: fuentes empaquetadas (nunca del sistema), sin aleatoriedad, sin relojes, parámetros fijos. Dos máquinas producen el mismo video.

## 9. Presupuesto de rendimiento

Cálculo para 45 min a 1080p30 = **81.000 fotogramas**:

| Etapa | Coste estimado | Comentario |
|---|---|---|
| Rasterizado de capas | < 10 s | una vez, cacheado por hash |
| Precomposición | < 1 s | un solo bitmap |
| Fotogramas (composición) | 2–6 min | 3 capas, paralelo en 6 núcleos |
| Codificación x264 | 6–12 min | contenido casi estático, CRF 20 |
| **Total EQ-D01** | **10–20 min** | dentro del presupuesto de 30 |
| **Total EQ-C01** (2600, 12 GB) | **25–35 min** | al límite; validar en el spike |

**Riesgo principal:** la tubería de fotogramas. RGBA a 1080p son 8,3 MB por fotograma (250 MB/s a 30 fps). Si satura, se convierte a `yuv420p` en Rust antes de enviar (3,1 MB/fotograma) o se usa memoria compartida.

> **Estado de la validación (2026-11-24).** El presupuesto de esta tabla sigue
> medido en EQ-D01. Las pruebas de la piel chicha se hicieron en la laptop de
> desarrollo (Lenovo 82YU, Ryzen 5 7520U, 13,8 GB), que **no** es EQ-D01 ni
> EQ-C01: sus fps son una cota inferior. Ver [`bitacora.md`](bitacora.md). El
> cierre de NFR-03 exige volver a medir en las máquinas objetivo.

**Caché:** el fondo precompuesto y las capas rasterizadas se guardan en `cache/<hash>/` sobre NVMe. El HDD externo solo guarda originales.

## 10. Previsualización

El mismo `paint`, a media resolución, dibujando **solo** el fotograma del cabezal. Sin audio sincronizado por el renderer: el audio lo maneja la UI.

Esto garantiza la promesa de "lo que ves es lo que exportas": no hay dos motores, hay uno con dos resoluciones.

## 11. Integridad de archivos

- El audio **nunca** se sobrescribe sin confirmación explícita; el LRC se respalda antes de escribir.
- Escritura atómica: archivo temporal → `flush` → renombrar.
- El proyecto guarda el texto original de la letra, no solo la versión estructurada.
- Autoguardado cada 30 s y al salir; recuperación al abrir.

## 12. Riesgos

| Riesgo | Impacto | Mitigación |
|---|---|---|
| El look "rotulado a mano" no se alcanza con fuentes | alto | decidir entre fuente display + transformaciones (80%) o arte SVG trazado para frases fijas |
| Tubería de fotogramas como cuello de botella | medio | conversión a yuv420p o memoria compartida |
| La máquina del colaborador no llega a 30 min | medio | presets de calidad; render por partes |
| 900 líneas en una rockola disparan la memoria de capas | medio | rasterizar por demanda y liberar por ventana de tiempo |
| Divergencia visual entre máquinas | bajo | fuentes empaquetadas + determinismo |

## 13. Decisiones abiertas (necesitan respuesta antes de la fase 1)

1. **La rotulación.** ¿Fuente display con transformaciones por palabra, o trazar a mano el arte de los 4 carteles para los textos fijos (`LETRA`, wordmark, títulos) y usar fuente solo para la letra? **Recomendación:** híbrido — arte trazado para lo fijo, fuente para lo variable.
2. **La fuente de la letra.** Tiene que ser legible a 3 m y no competir con el display. Propuesta: una geométrica redonda con peso alto.
3. **Producción de assets chicha.** Collage, pizarra y stickers son imágenes: ¿se generan una vez y se reutilizan, o se hacen por plantilla? **Recomendación:** set fijo reutilizable.
4. **Alcance de la fase 1.** ¿Un solo tipo de pieza (tema 16:9) con una sola plantilla, o dos?

## 14. Lo que queda para el constructor

- Elegir las dos fuentes y verificar licencia de uso.
- Producir el set de assets chicha (pizarra, collage, stickers, wordmark PNG).
- Escribir el spike de 2 horas: SVG → resvg → tiny-skia → FFmpeg, 1 minuto a 1080p, medir.
- Definir el esquema exacto del manifiesto de plantilla.
