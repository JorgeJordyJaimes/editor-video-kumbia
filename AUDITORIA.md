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

---

## 15. Bitácora de mejoras — 2026-11-28

> Registro de la ronda de correcciones posterior a la auditoría (§13). Para cada
> cambio: **cómo estaba antes**, **cómo quedó** y **por qué**. El propósito de esta
> sección es que el «por qué» sobreviva al diff: sin esto, en seis meses un
> refactor puede deshacer una decisión que costó un bug real.

### 15.1 Mover el logo restablecía estilo, paleta y subrayado — 🔴

- **Antes:** `currentParams()` (frontend) enviaba solo cinco de los ocho campos de
  `Params`; el backend declara `lyric_style`, `palette` y `underline` con
  `#[serde(default = ...)]`, así que al soltar el logo la app aplicaba
  `gradient/chicha/brush`, redibujaba con esos valores y **los escribía en el
  sidecar**. Quien eligió Neón/Fuego/Línea fina y luego ajustó el logo, perdió
  sus tres elecciones al cerrar.
- **Ahora:** `currentParams()` devuelve los ocho campos y es la única fábrica de
  parámetros: el autoguardado y el arrastre del logo usan el mismo objeto
  completo. Un comentario en la función explica por qué nunca debe volver a ser
  parcial.
- **Por qué:** es el clásico «objeto parcial donde el backend espera uno
  completo». El `#[serde(default)]` es correcto para tolerar sidecars viejos;
  lo incorrecto era llamarlo desde la UI viva.

### 15.2 El panel «Revisar letra» moría tras el primer uso — 🔴

- **Antes:** el cierre añadía una clase CSS `hidden` (`display:none !important`)
  sin llamar a `dialog.close()`, y la apertura llamaba `showModal()` sin quitar
  la clase. Cerrar con el botón dejaba el diálogo invisible pero **atrapando el
  foco**; cerrar con clic en el fondo lo dejaba nativamente abierto y el
  siguiente `showModal()` lanzaba `InvalidStateError`. Una función entera muerta
  a partir del primer uso.
- **Ahora:** un solo mecanismo de cierre, el nativo: `closeLint()` llama a
  `dialog.close()` y la clase `hidden` quedó fuera del ciclo del panel (un
  `<dialog>` cerrado ya está oculto por defecto).
- **Por qué:** mezclar cierre nativo con visibilidad CSS son dos fuentes de
  verdad para el mismo estado. Con `closedby="any"` el navegador ya cierra por
  Escape y clic en el fondo; el JS solo tiene que no contradecirlo.

### 15.3 Exportar usaba parámetros viejos; cerrar perdía la última edición — 🔴

- **Antes:** el autoguardado tiene 400 ms de retardo y nada forzaba esa escritura
  pendiente: exportar dentro de la ventana perdía el último cambio en el MP4 sin
  aviso, y cerrar la ventana lo perdía del sidecar.
- **Ahora:** el botón Exportar hace `flushSave()` (guarda ya mismo si hay un
  timer pendiente) y la ventana escucha `onCloseRequested`: si hay escritura
  pendiente, la vuelca antes de cerrar (se añadió `core:window:allow-close` a la
  capability para poder cerrar programáticamente tras el flush).
- **Por qué:** un autoguardado con retardo necesita puntos de barrera
  explícitos en cada acción que dependa del estado guardado (exportar) y en
  cada salida del programa (cerrar).

### 15.4 Tubería FFmpeg: cuatro fallos en el spawn — 🔴

Verificado en render real (§15.9).

- **Antes (cuatro problemas en `pipeline.rs`):**
  1. `-shortest` + stdin roto → FFmpeg sale con estado 0 tras cortar el video
     al largo del audio: se devolvía `Ok` con `frames` = los **pedidos** y
     estadísticas falsas (un MP4 de 3 s reportado como éxito de 30 s).
  2. stderr enchufado a un pipe que nadie leía hasta después del bucle: si
     FFmpeg escribía >64 KB de errores, se bloqueaba, dejaba de leer stdin y el
     export **colgaba para siempre**, con Cancelar atendiendo solo cada 24
     fotogramas entre escrituras — ni cancelar lo rescataba.
  3. El MP4 a medias se borraba solo al cancelar: si FFmpeg moría por su cuenta
     (disco lleno, destino no escribible), el archivo roto quedaba en la carpeta
     del usuario.
  4. La ruta de salida iba como último argumento sin `--`: un nombre legal como
     `-clip.mp4` se interpretaba como opción y la exportación fallaba críptica.
- **Ahora:**
  1. Se cuentan los fotogramas **escritos**; `ClipSummary` lleva
     `frames_expected` y la UI avisa «el audio termina antes» en vez de
     mentir con el total.
  2. stderr se drena en un hilo dedicado (y su texto alimenta el mensaje de
     error real de FFmpeg).
  3. `remove_partial()` (con reintentos, por antivirus/explorador de Windows)
     limpia el destino en **todo** camino de error.
  4. `--` antes del destino.
  5. Bonus: al cancelar se hace `child.kill()` — antes se esperaba el flush
     completo de x264 con la UI en «Cancelando…».
- **Por qué:** es el único lugar de la app que puede colgarse para siempre, y
  colgarse del peor modo: con la bandera de exportación tomada, bloqueando
  toda exportación futura con «ya hay una exportación en curso».

### 15.5 `fps` sin cota: render de facto infinito — 🔴

- **Antes:** cualquier `u32` llegado por IPC o del sidecar era aceptado; el
  pipeline solo hacía `fps.max(1)`. Un sidecar editado a mano con
  `fps: 4000000000` producía un bucle de billones de fotogramas, solo
  escapable con Cancelar.
- **Ahora:** `clamp(1, 240)` en los tres niveles que lo reciben:
  `apply_params` (lo que se guarda), `export_clip` (lo que se renderiza) y
  `pipeline.rs` (defensa final). También `t_ms` (IPC) y `x`/`y` del logo se
  acotan a su rango válido en el borde de entrada.
- **Por qué:** la regla general que estos tres casos fijan es que **el borde IPC
  valida**: lo que entra desde JS o de un archivo editable a mano no es
  confiable. En release un pánico dentro del lock del hilo de exportación
  aborta el proceso entero, así que cada pánico alcanzable por entrada es un
  bug grave.

### 15.6 Parser LRC: cuatro vías de pérdida silenciosa — 🟠

Todas con test nuevo en `lrc.rs`, incluida la ida y vuelta byte a byte de cada
caso (la garantía más importante del módulo sigue intacta).

| Caso | Antes | Ahora |
|---|---|---|
| **BOM UTF-8** | `U+FEFF` no es espacio según Rust: la primera marca no se veía y el corchete entraba **dentro del texto cantado**. | El BOM se salta al extraer marcas y al reconocer encabezados; la escritura conserva el archivo byte a byte, BOM incluido. |
| **Multi-marca** `[00:12.45][00:20.00] Coro` | La segunda marca se descartaba en silencio: esa vuelta del coro no existía en el modelo. | Cada marca es un verso; el parcheo consume por línea tantos cues como marcas tenía, para no desalinear el resto del documento. |
| **Encabezados falsos** `[Verse 1: Intro]` | `is_tag_line` tragaba cualquier `[...:...]`: la línea desaparecía del modelo sin registro. | Lista blanca de encabezados estándar (`ar, ti, al, au, by, length, offset`); lo demás se trata como letra o etiqueta. |
| **Marca malformada** `[12:70.00] texto` | El corchete crudo quedaba dentro del verso y **se cantaba**. | El corchete se aparta del texto (nunca se convierte en tiempo); una etiqueta a secas (`[Estribillo]`) ya no se canta ni se come el cue de la línea siguiente. |
| **Overflow** `[4294967295:00.00]` | Desbordaba `u32`: pánico en debug, tiempo envuelto aceptado en release. | Aritmética `checked` con tope absoluto; la basura se rechaza. |

- **Por qué:** el LRC es el único dato del usuario que esta app no puede
  regenerar. Cada caso de la tabla era una entrada legítima que se degradaba sin
  ningún síntoma — exactamente lo contrario de la garantía «nunca se pierde
  nada» del módulo.
- **Decisión registrada sobre `[offset:]`:** es un encabezado estándar que
  desplaza todos los tiempos, pero las convenciones de signo varían entre
  herramientas. Aplicarlo **sin la referencia de KumbiaTag** rompería la regla
  de oro «misma activación en ambas apps» (RF-10). Se reconoce (para no
  cantarlo) pero **no se aplica**; si aparece, el LRC viene de afuera y hay que
  re-sincronizarlo en KumbiaTag. Revisar si algún día KumbiaTag define su
  propia convención.

### 15.7 La nota musical parpadeaba en huecos realmente cortos — 🟠

- **Antes:** `show_note` se decidía con el intervalo entre **inicios** de verso
  (`next_start - start > threshold`). Una frase larga (≈7,6 s cantados) con el
  siguiente verso a 9 s tenía un hueco real de 1,3 s… y encendía la nota un
  instante para apagarla al vuelo — el parpadeo que la propia constante
  `NOTE_MIN_GAP_MS` dice querer evitar.
- **Ahora:** se mide el hueco real (`next_start - end >= threshold`), con `>=`
  unificado con la rama instrumental.
- **Por qué:** contradecía la motivación explícita del código; el test nuevo
  (`la_nota_no_parpadea_en_un_hueco_realmente_corto`) fallaba contra el código
  viejo.
- **Decisión registrada sobre la intro:** el hueco inicial nunca muestra la nota
  (`show_note: false`). Es una decisión de diseño, no un descuido: antes del
  primer verso la pantalla es de la ficha y la portada. Ahora está documentada
  en el código y **fijada por prueba** (`el_hueco_inicial_no_muestra_la_nota`),
  para que nadie la «arregle» por accidente.

### 15.8 Sidecar corrupto: silencio y luego destrucción — 🟠

- **Antes:** un `.kumbia.json` dañado caía a defaults **sin aviso**, y el primer
  autoguardado (400 ms después de cualquier cambio) lo pisaba, destruyendo lo
  poco recuperable. Un sidecar con `schema` de una versión futura se aceptaba
  sin transformar nada.
- **Ahora:** `load_project` avisa (la barra de estado muestra qué pasó y dónde
  quedó la copia), **respalda el archivo dañado a `.kumbia.json.bak` antes de
  que nada lo pise** y rechaza schemas distintos de 1 con un mensaje legible.
- **Por qué:** mismo principio que el contrato de tags (NFR-11): antes de
  sobreescribir algo dudoso, respaldar. «Silencioso y destructivo» es la peor
  combinación posible para un archivo del usuario.

### 15.9 Detalles de UX de escritorio — 🔵

Todos arreglos de pocas líneas, ninguno cosmético:

| Cambio | Antes |
|---|---|
| Barra espaciadora con `event.repeat` | Mantenerla pulsada alternaba play/pause ~30 veces/s con el audio entrecortado. |
| Flag `scrubbing` en el deslizador | El reproductor reescribía la posición mientras el usuario arrastraba: el pulso peleaba con el cursor. |
| Promesas con `catch` (diálogos, `openPath`, `cancel_export`, `listen` de progreso) | Un fallo del plugin-dialog o del canal de eventos era una rejection invisible sin feedback. |
| `aria-label` en el botón ▶ | El botón más usado de la app era un glifo sin nombre accesible. |

### 15.10 Verificación de esta ronda

- `cargo test --workspace`: **94 pruebas** en verde (antes: 83); todas las
  nuevas son de los casos límite que la auditoría marcó como no probados
  (BOM, multi-marca, marca malformada, etiquetas, overflow, parpadeo de la
  nota, intro, sidecar corrupto con respaldo).
- `cargo clippy -D warnings` y `cargo fmt --check` limpios en el workspace y en
  la app; `tsc` + `vite build` limpios.
- **Render real (regla de §AGENTS: tocar el render exige mirar el resultado):**
  - Rango normal (`Los obreros`, 10 s → 6 s de clip): 180/180 fotogramas,
    ffprobe informa 6,000 s, 1920×1080, h264+aac.
  - Rango que pide más de lo que hay (`--from 215 --seconds 30` con el audio
    terminando en 217,86 s): **93 fotogramas escritos de 900 pedidos**, el MP4
    es válido con 3,04 s — antes este caso reportaba «900 fotogramas, éxito»
    con estadísticas falsas.

### 15.11 Deuda que queda tras la ronda 2

Lo que sigue vivo, en orden de valor:

1. **La ficha recorta texto largo a mitad de palabra** en vez de encogerlo o
   elipsarlo: es el único bloque de texto sin ajuste automático.
2. **Fuentes `system:`** frente a NFR-08 (mismo proyecto ≠ mismo video entre
   máquinas): documentar la excepción o acotar el selector a las empaquetadas.
3. **`build_title` solo controla el ancho**, no la altura: desborde latente
   para una plantilla futura con región de título alta.
4. **Normalización de la onda por pico global**: un click del ripeo aplana el
   resto de la onda al 10–20 %. Presentación, no corrección.
5. **Superficie Tauri sobrante**: `opener:default` sin acotar,
   `withGlobalTauri: true`, `**/*.mp4` en el scope de assets.
6. **`system_check` y `set_wordmark` siguen síncronos** (spawn de proceso y
   disco en el hilo principal; notable con antivirus).
7. **La cancelación se atiende cada 24 fotogramas** (~0,8 s de latencia);
   matar el proceso ya la acortó al final, pero el chequeo sigue granulado.
8. **EQ-C01 sin medir**: la única máquina que define el presupuesto (NFR-03)
   sigue sin un solo dato.
9. **Estrategia de pánico en release** (`panic = "abort"`): la validación en
   el borde IPC cerró las entradas conocidas y el candado ya se recupera del
   envenenamiento, pero no hay red de seguridad general (`catch_unwind` no
   aplica con abort; cambiar la política de pánico es decisión de diseño).

**No recomendado y no hecho** (ya decidido con razón): paralelizar el render
(medido, sobra holgura), deriva del fondo (descartada), rockola/mix/Whisper
(fases 2–4), escritura de tags (diseñada, pendiente de fase).

### 15.12 Bitácora de la ronda 2 — 2026-11-28

> Segunda tanda, sobre la deuda de §15.11. Mismo formato: antes / ahora / por qué.

#### Plantillas: la geometría ahora se hace cumplir

- **Antes:** `Template::validate` solo comprobaba que las regiones cupieran en
  el cuadro. El logo podía vivir **encima** de la ficha, la letra, el título o
  la barra; la zona segura declarada por la propia plantilla no la respetaba
  nadie; un manifiesto podía declarar `fps: 4000000000`. El test del catálogo
  validaba las 14 con esas reglas laxas y pasaba.
- **Ahora:** el validador rechaza solapes de `wordmark` con
  ficha/letra/título/barra, exige el logo dentro de la zona segura y las tasas
  dentro de 1..=240. Corrige también la geometría real:
  - **T2:** la ficha se estrechó (`w 0.62` centrada) para dejar la columna del
    logo libre — el cartel sigue centrado y el logo en su esquina.
  - **T5_SPLIT:** la ficha del panel derecho termina en `x 0.875`, antes de la
    columna del logo.
  - **T3_ASIMETRICA:** la franja de portada se acorta (`w 0.76`) y el logo
    baja a `x 0.80–0.89`: entero dentro de la zona que los botones de Shorts
    no tapan (antes llegaba hasta `x 0.962`).
  - **T3, T3_EDITORIAL, T3_SPLIT:** el logo arrancaba 5 milipuntos dentro de
    la banda de letra — justo el lugar donde la línea «siguiente» partida en
    dos se pintaba encima. Baja a `y 0.79`, limpio y dentro de la zona segura.
- **Por qué:** «cada dato aparece una sola vez por cuadro» es la regla nº 1
  del proyecto; hoy la geometrica la garantiza, no la buena voluntad del
  manifiesto. Que el test del catálogo audite las 14 con las reglas nuevas
  significa que **ninguna plantilla futura puede reincidir sin romper CI**.
- **Decisión registrada sobre `checksum`:** queda reservado para la fase 2
  (plantillas compartibles en carpetas). Mientras las plantillas viajan
  compiladas en el binario, el binario es la fuente de integridad y un
  checksum declarado a mano no protege nada.

#### El compositor ya no se calla las capas perdidas

- **Antes:** la cadena de `.ok()?` en `renderer.rs` podía evaporar la portada,
  la ficha, el título, una estrofa entera o la onda de la barra sin que ni la
  preview ni el export dijeran nada. El contrato «lo que ves es lo que sale»
  descansaba en que nada fallara nunca.
- **Ahora:** el renderer acumula degradaciones (máx. 8, sin repetir):
  portada sin decodificar, ficha/título/nota/etiqueta sin rasterizar, línea
  de letra sin dibujar, fondo ambiental caído, tiempos de barra perdidos, onda
  sin analizar. La exportación las devuelve en `RenderStats.warnings`; la
  ventana muestra «Listo con avisos: …» y la CLI imprime `aviso: …`.
- **Por qué:** un video «exitoso» pero sin una estrofa, publicado sin que
  nadie sepa, es peor que un error. Reportar la degradación le devuelve al
  usuario la decisión de arreglar la causa.

#### Desbordes del stack de letra

- **Antes:** la línea «siguiente» partida en dos renglones se pintaba aunque
  no cupiera — en T3 caía ~81 px sobre el logo del canal; la «anterior» partida
  se metía unos 20 px dentro de la activa.
- **Ahora:** ambas se omiten (con aviso) cuando no caben en su lugar. Con las
  regiones corregidas arriba, el caso normal sigue mostrándolas.
- **Por qué:** ningún elemento se dibuja fuera de su región; la marca del canal
  no vuelve a quedar debajo de la letra.

#### WYSIWYG de verdad entre las puertas

- **Antes:** `kumbia preview` resolvía ficha/estilo/tipografía por su cuenta
  (Lilita One fija, ficha completa, portada con respiración siempre) mientras
  `kumbia render` leía los `param_default` del manifiesto. Ya divergían sin
  tocar nada: el comando creado justamente para auditar plantillas mostraba
  otra cosa. Y la posición del logo ajustada a mano en la ventana (vive en
  `%APPDATA%`) no existía para la CLI: mismo proyecto, dos videos distintos
  según la puerta (rompía NFR-08).
- **Ahora:** `manifest_look()` es el único punto de decisión de
  ficha/portada/estilo/paleta/subrayado/tipografía, y lo usan `render` y
  `preview`. La posición del logo vive en `kumbia_render::overrides`, leída
  por la ventana **y** la CLI. El test de ese módulo usa una carpeta aislada:
  el `plantillas.json` real del usuario no se toca ni por accidente.
- **Por qué:** dos formas de resolver lo mismo son dos formas de contradecirse.
  La A/B entre CLI y ventana solo vale si ambas ven el mismo proyecto.

#### La CLI ya no traga errores de tipeo ni contratos rotos

- **Antes:** `--from 2O` (o en vez de cero) renderizaba desde 0 **con éxito**;
  `--fps 25` renderizaba aunque el manifiesto declarara `[30, 60]`; el help
  mentía sobre los defaults de `--width/--height`.
- **Ahora:** cada flag numérico valida y explica qué llegó; el fps se valida
  contra lo que la plantilla declara; el help dice la verdad; `preview`
  reporta la causa real cuando una plantilla no se puede leer.
- **Por qué:** el objetivo declarado de la CLI es la automatización; una
  automatización que produce un clip equivocado con exit 0 es peor que un
  error.

#### kumbia-tags: fin de los datos fabricados

- **Antes:** un frame guardado como **binario** se formateaba con `Debug` y el
  filtro de dígitos podía fabricar un BPM (el byte `104` → "104") o un año
  desde basura de un tag malformado — un número falso que gobierna el latido
  de la nota. El comentario del módulo describía además una búsqueda "por
  nombre que contenga lyric" que no era la implementada.
- **Ahora:** los frames binarios se descarten; solo se lee texto. El
  comentario describe la búsqueda real (por `ItemKey::Lyrics` exacto).
- **Por qué:** un dato documental fabricado es peor que un dato ausente: el
  sistema entero está diseñado para tolerar lo que falta.

#### El candado ya no muere con un pánico

- **Antes:** un pánico dentro del `Mutex` de sesión envenenaba el candado y
  todos los comandos posteriores devolvían `poisoned lock` hasta reiniciar.
- **Ahora:** `lock_session` recupera el dato con `into_inner()`: el estado
  quedó consistente hasta el instante del pánico y la app sigue viva.
- **Por qué:** el envenenamiento protege contra *leer* estado inconsistente,
  pero aquí el pánico ocurre antes de escribir; quedarse sin app entera por
  precaución era el peor de los dos males.

#### Documentación alineada con el código

- `diseno-tecnico.md`: el audio real es `aac 192k`, no 256k.
- `uso.md`: ya no dice «solo dos plantillas» (son 14), y documenta volumen,
  «Ajustar logo…» y los parámetros de estilo/paleta/subrayado.

#### Verificación de la ronda 2

- `cargo test --workspace`: **99 pruebas** en verde (94 tras la ronda 1);
  nuevas: solapes de logo, zona segura, fps imposible en manifiesto,
  ida y vuelta del archivo de overrides.
- `clippy -D warnings`, `fmt --check`, `tsc` + `vite build` limpios.
- **Renders reales de las plantillas corregidas** (T2, T5_SPLIT y
  T3_ASIMETRICA + preview de la vertical): 120/120 fotogramas cada uno;
  ffprobe confirma 1920×1080 y 1080×1920 según formato, 4,000 s, y sin
  avisos del compositor.
- **Caminos de error del CLI:** `--from 2O` → «espera un número y llegó «2O»»
  con exit 1; `--fps 25` → «la plantilla T1 no soporta 25 fps (declara
  [30, 60])»; `--fps 60` renderiza normal.
