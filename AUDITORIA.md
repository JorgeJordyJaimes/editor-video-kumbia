# Editor de Video Kumbia — descripción para auditoría

> Documento de contexto para que un modelo auditor entienda **qué es la aplicación, qué pretende y cómo está construida**, sin tener que reconstruirlo leyendo el código.
> Versión del documento: 2026-11-28. Si algo aquí contradice al código, el código manda: este texto es un mapa, no la fuente de verdad.

---

## 1. Qué es

Una **aplicación de escritorio para Windows** que convierte una canción con su letra sincronizada en un video terminado, con una identidad visual fija (estética de **cartel chicha**: papel, tiza, rotulación dibujada a mano).

**No es un editor de video.** No hay timeline libre, ni tijeras, ni efectos por clip, ni capas manuales. Es un **renderizador de plantillas**: el usuario elige canción, plantilla y unos pocos parámetros, y el motor dibuja el video.

- **Usuario:** una sola persona (el dueño del canal **Kumbia Sound**). Ocasionalmente un colaborador que arma videos desde cero en su propia máquina.
- **Salidas:** videos 16:9 (3–5 min) para YouTube y 9:16 (30–60 s) para shorts. Una fase posterior contempla rockolas de 30–45 min y mixes de DJ multicámara, **no implementadas todavía**.
- **Restricción de origen:** sin suscripciones. Todo el procesamiento es local; no hay cuentas, telemetría ni servicios en la nube.

## 2. Qué pretende (objetivos)

1. Convertir **audio + letra sincronizada + plantilla** en un MP4 publicable en pocos pasos.
2. Que la identidad visual del canal no dependa del criterio de quien edita: las plantillas son de solo lectura.
3. Soportar piezas largas (hasta 45 min) sin que el rendimiento se vuelva un problema.
4. Reproducir el resultado de forma determinista: mismo proyecto + misma versión = mismo video.

**Anti-objetivos:** ser un editor generalista, soportar 4K, funcionar en macOS/Linux, escribir en los archivos de audio del usuario, o depender de una GPU concreta.

## 3. Flujo de uso

1. **Elegir canción…** → diálogo nativo; se lee el audio y su letra.
2. La app muestra el **fotograma real** en el cabezal y permite recorrer el tema con un deslizador o reproducirlo con audio.
3. **Revisar la letra** (opcional) → panel con las líneas que se verán chicas y el corte sugerido; al tocar una, el cabezal salta ahí.
4. **Ajustar la ficha** (artista, título, álbum, sello, año) — se lee de los tags y se puede corregir a mano.
5. **Elegir plantilla** (14 disponibles, filtradas por formato) y parámetros: ficha, portada, formato, tipografía, estilo de letra, paleta, subrayado, fps.
6. **Ajustar el logo** (opcional) → recuadro arrastrable sobre la previsualización; se guarda por plantilla.
7. **Elegir el fragmento** con *Desde* / *Hasta* (por defecto: todo el tema).
8. **Exportar…** → elegir destino; barra de progreso real, cancelable; al terminar, botón para abrir el video.

## 4. Inventario de la interfaz

La ventana se divide en cuatro zonas fijas. Altura total gestionada con `flex`; **el marco de la previsualización nunca recorta** (la imagen se contiene con `max-width/max-height`).

### 4.1 Barra superior
| Control | Comportamiento |
|---|---|
| Título de la app | — |
| Nombre del archivo cargado | texto truncado con elipsis |
| **Elegir canción…** | diálogo nativo, filtros MP3/FLAC/M4A/WAV |

### 4.2 Escenario (columna izquierda)
| Control | Comportamiento |
|---|---|
| Imagen de previsualización | PNG compuesto por el motor, ajustado al ancho real de pantalla (hasta 1600 px) |
| Recuadro punteado del logo | visible solo en modo «Ajustar logo»; arrastrable |
| **▶ / ❚❚** | reproduce o pausa. También la barra espaciadora |
| Deslizador de posición | 0 → duración real; buscar **no** interrumpe la reproducción |
| Tiempos | transcurrido / total |
| **🔊 + deslizador de volumen** | volumen del audio de previsualización |

### 4.3 Inspector (columna derecha, desplazable)
| Grupo | Controles | Notas |
|---|---|---|
| **Ficha** | Artista, Título, Álbum, Sello, Año | se guardan por canción, con 400 ms de retardo |
| **Plantilla** | Ficha (`full/minimal/hidden`), Portada (`still/breathe`), Formato (`16:9/9:16`), Diseño (plantilla), Tipografía, Estilo de letra (`gradient/solid/neon/shadow`), Paleta (6), Subrayado (`brush/thin/none`), fps (30/60) | Cambiar de plantilla o formato reconstruye la previsualización |
| **Acciones** | **Revisar letra…**, **Ajustar logo…** | — |
| Nota | explica dónde se guarda el proyecto y que el audio no se toca | — |

### 4.4 Barra inferior de exportación
| Control | Comportamiento |
|---|---|
| Desde / Hasta (s) | valores iniciales `0` y la duración real |
| **Exportar…** | diálogo de guardado → render con progreso |
| **Cancelar** | solo visible mientras renderiza; borra el archivo a medias |
| **Abrir video** | solo tras exportar; abre el MP4 con el reproductor del sistema |
| Barra de progreso | avanza con eventos del motor cada 24 fotogramas |
| Estado | mensajes de una línea, con color según resultado |

### 4.5 Panel «Revisar letra» (`<dialog>` nativo)
Lista de líneas que superan el límite (26 caracteres en 16:9, 20 en 9:16) con su corte sugerido en dos renglones y el minuto en que empiezan. Clic en una fila → el cabezal salta a ese instante y el panel se cierra. Se cierra con Escape, con el botón o haciendo clic fuera (`closedby="any"`).

## 5. Arquitectura

Monorepo con **workspace de Cargo** y una app **Tauri 2 + TypeScript**.

```
crates/
  kumbia-core/     dominio puro: proyecto, letra, máquina de estados, plantillas
  kumbia-tags/     lectura y escritura de tags de audio (única capa que toca archivos del usuario)
  kumbia-paint/    SVG → raster, fuentes, composición de capas
  kumbia-render/   plan de render, compositor de fotogramas, tubería a FFmpeg
  kumbia-cli/      consola: info, lyrics, lint, preview, check, render
apps/desktop/      app Tauri (Rust + TS)
templates/         14 plantillas, cada una con manifiesto y capas
docs/              especificación
```

**Reglas de dependencia:** `core` no depende de nadie; solo `tags` escribe archivos del usuario; solo `paint` conoce píxeles; `render` no conoce la interfaz; la UI no implementa reglas.

### Flujo de un fotograma (previsualización)
```
slider/reloj → invoke("preview_frame", {t, width})
  → Renderer::compose(t)        // copia el fondo compuesto y dibuja capas
  → PNG en memoria
  → IPC binario → Blob → <img>
```
La previsualización se compone al ancho real de pantalla; **al reproducir baja a 960 px** para mantener fluidez y vuelve a resolución completa al pausar.

### Flujo de exportación
```
invoke("export_clip", {fromS, seconds, out})
  → spawn_blocking (no bloquea la UI)
  → Renderer::new (1920×1080 o 1080×1920)
  → waveform::analyze (FFmpeg decodifica a 200 Hz, 220 picos)
  → bucle: compose(t) → stdin de FFmpeg (rawvideo RGBA)
  → libx264 veryfast CRF 20 + AAC 192k + faststart
  → eventos "export-progress" cada 24 fotogramas; cancelación borra el archivo
```

## 6. Modelo de datos

### 6.1 Proyecto por canción — `<audio>.kumbia.json`
```jsonc
{
  "schema": 1,
  "meta": { "title": "...", "artist": "...", "album": "...", "year": 1982,
            "label": "...", "catalog": null, "bpm": null },
  "params": { "ficha": "full", "artwork": "breathe", "format": "landscape",
              "template": "T1", "font": "lilita_one", "lyric_style": "gradient",
              "palette": "chicha", "underline": "brush" },
  "fps": 30
}
```
Si el archivo no existe o está corrupto, se cae a los metadatos del audio. **Nunca se escribe en el audio.**

### 6.2 Ajustes globales de plantilla — `%APPDATA%\EditorVideoKumbia\plantillas.json`
```json
{ "T1": { "x": 0.895, "y": 0.065 } }
```
Posición manual del logo, por plantilla. Sobrevive a actualizaciones de la app.

### 6.3 Contrato de letra (LRC)
La letra vive en el tag estándar del audio (`USLT` en MP3, `LYRICS` en FLAC, `©lyr` en MP4), como texto LRC. Reglas que la app **respeta al leer y al escribir**:

- `[MM:SS.cc]` al escribir; lectura tolerante (`mm:ss.xx`, `mm:ss,xx`, `mm:ss:xx`, `mm:ss`, `hh:mm:ss.xx`).
- **Línea en blanco = corte de estrofa** (dato, no formato).
- **Verso sin corchete = sin tiempo**; nunca recibe una marca inventada.
- Los encabezados `[ar:]`, `[ti:]`, `[al:]` se ignoran.
- La escritura de vuelta es **parcheo in situ**: lo que no cambió se copia byte a byte.
- Timing **por línea**, no por palabra.
- Verso activo = último con marca ≤ `t + 150 ms` (misma regla que la app de tags del usuario, para que las dos coincidan).

## 7. Plantillas

Cada plantilla es **una carpeta**, no código:

```
T1/
  manifest.json     regiones, parámetros, formato, piel declarada
  layers/board.svg  pizarra + collage + marco
  layers/wordmark.png
  fonts/*.ttf
```

### 7.1 Regiones
Rectángulos en coordenadas **0–1** (`artwork`, `ficha`, `lyric`, `progress`, `wordmark`, `title`, `index`, `runway` según la plantilla). Eso permite que 16:9 y 9:16 compartan motor.

### 7.2 Parámetros
Conjunto **cerrado y tipado**: `artwork`, `ficha`, `lyric_style`, `palette`, `underline`, `format`, `template`, `font`, `fps`. Si un ajuste no está declarado, no existe.

### 7.3 Catálogo actual (14)
| ID | Nombre | Formato |
|---|---|---|
| T1 | Reproductor 16:9 | 1920×1080 |
| T1_PIZARRA | Chicha Pizarra Limpia | 1920×1080 |
| T1_POLAROID | Chicha Polaroid | 1920×1080 |
| T2 | Cartel Tipográfico (sin portada) | 1920×1080 |
| T5_SPLIT | Pantalla Dividida (Clementine) | 1920×1080 |
| T6_ASIMETRICA | Panel + Portada Grande (Obscura) | 1920×1080 |
| T3 | Vertical 9:16 | 1080×1920 |
| T3_AMBIENTE | Vertical Portada Difuminada | 1080×1920 |
| T3_ASIMETRICA | Vertical Franja + Tarjeta (Obscura) | 1080×1920 |
| T3_CARTEL | Vertical Cartel (sin portada) | 1080×1920 |
| T3_EDITORIAL | Vertical Banda + Portada (Starboy) | 1080×1920 |
| T3_PIZARRA | Vertical Pizarra Limpia | 1080×1920 |
| T3_POLAROID | Vertical Polaroid | 1080×1920 |
| T3_SPLIT | Vertical Dividida (Clementine) | 1080×1920 |

Las plantillas van **compiladas dentro del binario** (`include_str!`); el catálogo se expone a la UI por el comando `list_templates`.

## 8. Motor de render

### 8.1 Estados temporales
Una máquina pura (`kumbia_core::timeline`) decide, para cada instante:

- **Activo:** hay un verso cantándose.
- **Hueco:** la música sigue y no hay verso. Si supera `máx(8 s, 2,5 × mediana de intervalos)` entra la **nota**.
- **Cola:** terminó la letra. Los últimos 8 s son el **cierre** (logo grande).

La duración de un verso se estima con la mediana de intervalos **y el largo del texto** (~170 ms por carácter), recortada medio segundo antes del verso siguiente: la nota debe entrar después, nunca antes.

### 8.2 Capas de un fotograma
1. Fondo compuesto una sola vez (pizarra, collage, marco).
2. Portada (recorte tipo *cover*), ficha y título.
3. Letra: vecina superior atenuada, **activa** con tratamiento completo, siguiente atenuada.
4. Nota (si hay hueco) o cierre (logo grande).
5. Barra de progreso con onda y tiempos.
6. Sticker `LETRA` (solo en horizontal) y logo de esquina.

### 8.3 Tipografía y estilos
- **Dos roles:** display (títulos, stickers) y letra (legible). La misma familia, distinto tratamiento.
- **Estilos de la activa:** `gradient` (relleno degradado + contorno + sombra de color), `solid` (color plano), `neon` (halo + relleno claro), `shadow` (sombra dura tipo imprenta).
- **Paletas:** chicha, fuego, lima, océano, violeta, dorado. Afectan degradado, sombra, contorno, subrayado y el título vertical.
- **Subrayado:** pincelada dibujada, línea fina o ninguno.
- **Ajuste automático:** si la línea no entra, se escala; si para entrar tendría que encogerse más de un 22 %, **se parte en dos renglones** con la misma regla del `lint`.
- **Entrada:** fundido + desplazamiento vertical de ~200 ms.

### 8.4 Detalles de identidad
- Cada dato aparece **una sola vez** por cuadro.
- La ficha **omite** los campos ausentes y se reacomoda: nunca deja "Año: —".
- El logo se ajusta a su región (no puede desbordar el cuadro).

## 9. Garantías e invariantes

1. **El audio y sus etiquetas no se tocan.** La app solo lee. El escritor de tags está declarado en `kumbia-tags` pero **no implementado** y **no expuesto** en la interfaz: nada del flujo actual escribe en el archivo de música.
2. **Las decisiones de presentación no contaminan el archivo.** Un hueco instrumental no inserta `♪` en el LRC: el render decide qué dibujar.
3. **Determinismo:** fuentes empaquetadas (nunca del sistema), sin aleatoriedad, sin reloj. Mismo proyecto + misma versión = mismo video.
4. **Tolerancia a datos faltantes** en ficha, portada, BPM y letra.
5. **Nunca se pierde la letra:** el proyecto guarda el texto original y la escritura es parcheo.

## 10. Requisitos y entorno

- Windows 11 x64. FFmpeg en el `PATH` (la app lo comprueba al arrancar y avisa si falta).
- Rust 1.80+, Node 20+ para desarrollo.
- Puerto de desarrollo **1430** (KumbiaTag usa 1420, así conviven).
- Comandos: `npm run dev` (abre la app), `npm run installer`, `npm run app:install`.

## 11. Rendimiento medido

| Escenario | Equipo | Resultado |
|---|---|---|
| 16:9 1080p | Ryzen 5 5600X / RTX 3070 | 111–140 fps (~10–12 min por 45 min) |
| 9:16 1080×1920 | ídem | 95 fps (~14 min por 45 min) |
| Previsualización 800×450 | ídem | ~473 fps |
| 16:9 1080p | Ryzen 5 7520U (laptop) | ~105 fps |

El cuello de botella es la codificación, no la composición. El render es de un solo hilo; no se implementó paralelismo porque el presupuesto de 30 min se cumple con holgura.

## 12. Limitaciones conocidas y deuda técnica

1. **La previsualización compone cada fotograma al vuelo** (unos 30 por segundo); no hay un video pregrabado, así que en un equipo lento la tasa de refresco baja. No hay control de calidad de previsualización más allá del ancho adaptativo.
2. **Mover la portada a mano no existe todavía**; sí el logo. El sistema de posiciones guarda un solo elemento por plantilla.
3. **Recorte de portada en vertical:** una portada cuadrada en una banda ancha se recorta; no hay control de encuadre.
4. **Rockolas y mix de DJ** no están implementados (fase 2/3).
5. **Detección automática de letra** (Whisper/alineación) no está; solo importación y edición manual.
6. **La app no escribe el LRC**: el corte de líneas se resuelve en el render, no en el archivo.
7. **Plantillas compiladas en el binario:** retocar un SVG exige recompilar.
8. **Sin deshacer** en el ajuste manual del logo.

## 13. Qué conviene auditar

Sugerencias para el auditor, en orden de impacto:

1. **Integridad de archivos del usuario:** ¿algún camino escribe en el audio? ¿La escritura de tags es atómica? ¿El parcheo del LRC preserva bytes?
2. **Determinismo:** ¿hay fuentes del sistema, aleatoriedad, tiempo del sistema o rutas absolutas que cambien el resultado entre máquinas?
3. **Corrección temporal:** la estimación de fin de verso, los umbrales de hueco y cola, y la anticipación de 150 ms.
4. **Desbordes de layout:** regiones que se salgan del cuadro, textos que pisen bordes, datos duplicados.
5. **Errores no controlados:** archivos corruptos, sidecar inválido, FFmpeg ausente, destino no escribible, cancelación a mitad de render.
6. **Seguridad:** la app usa el protocolo de assets con alcance `**`; ¿es aceptable para una app local de un solo usuario?
7. **Accesibilidad y UX de escritorio:** foco, etiquetas, atajos, comportamiento al maximizar.
8. **Escalabilidad del modelo de plantillas:** ¿el manifiesto soporta las fases 2 y 3 sin romper contratos?

## 14. Dónde mirar

| Documento | Contenido |
|---|---|
| `docs/requerimientos.md` | 45 funcionales, 16 no funcionales, prioridades |
| `docs/diseno-tecnico.md` | pipeline, modelo de datos, determinismo |
| `docs/arquitectura.md` | estructura del repo y reglas de dependencia |
| `docs/estilo-chicha.md` | paleta, tipografía, elementos visuales |
| `docs/plan-implementacion.md` | fases y criterios de cierre |
| `docs/bitacora.md` | decisiones, bugs y mediciones por fecha |
| `docs/uso.md` | guía de uso diario |
