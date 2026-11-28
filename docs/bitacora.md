# Bitácora de desarrollo — Kumbia Studio

> Registro cronológico de decisiones, mediciones y verificaciones. No sustituye la
> especificación: `docs/diseno-tecnico.md` dice cómo debe funcionar; esto dice qué
> se hizo y qué se midió.

## Equipo de desarrollo actual — EQ-LAP

Las mediciones de esta bitácora se tomaron en la **laptop de desarrollo**, no en
las máquinas objetivo del proyecto:

| Dato | Valor |
|---|---|
| Equipo | Lenovo 82YU |
| CPU | AMD Ryzen 5 7520U — 4 núcleos / 8 hilos |
| RAM | 13,8 GB útiles |
| GPU | AMD Radeon 610M (2 GB) |
| Sistema | Windows 11 Pro, build 26300 |
| Almacenamiento | SSD, ~376 GB libres |

**Regla de lectura:** cualquier fps medido en EQ-LAP es una referencia de
desarrollo o una cota inferior, **no** una validación de NFR-03. El presupuesto de
30 minutos para una rockola se cierra en EQ-D01 y EQ-C01, como dice
`docs/diseno-tecnico.md`. Si una cifra de la laptop baja, no se concluye que el
pipeline empeoró: se compara contra otra medición en la misma laptop.

## Herramientas instaladas

| Herramienta | Versión / estado |
|---|---|
| Rust | 1.100 stable, target MSVC, con rustfmt y clippy |
| Visual Studio Build Tools 2022 | Instalado para el linker `link.exe` (faltaba) |
| FFmpeg | 9.1 full build — en el PATH de usuario |
| Node / npm | 26.13 / 11.20 — todavía no se usan: la app Tauri no existe |

---

## 2026-11-24 — Preparación del entorno

- Repositorio clonado en `C:\Users\CACTU\Downloads\Proyectos\editor-video-kumbia`.
- `cargo test --workspace`: 52 pruebas, todas pasan.
- `cargo fmt --check` y `cargo clippy -D warnings`: limpios.
- Primer render de punta a punta con un MP3 sintético: 8 s, 1080p30, H.264 + AAC.
- No hay dependencias de Node que instalar: `apps/desktop` todavía no se scaffoldea.

## 2026-11-24 — Bug: el verso anterior se duplicaba

- **Síntoma:** con una línea activa, arriba aparecía la misma línea en vez de la
  anterior.
- **Causa:** `previous_of()` consultaba `active_at(start - 1)`, pero `active_at`
  suma 150 ms de anticipación y volvía a encontrar el verso que empezaba.
- **Corrección:** retroceder `start - ANTICIPATION_MS - 1`.
- **Prueba:** `el_anterior_no_duplica_el_activo`.

## 2026-11-24 — Paso 4 cerrado: piel chicha

**Assets empaquetados**

- `templates/T1/layers/board.svg`: pizarra, collage de papeles rotos, borde
  pintado, textura de tiza y adornos; se adapta al tamaño de salida.
- `templates/T1/layers/wordmark.png`: **logo oficial de Kumbia Sound** con alfa,
  tomado de `WEB Kumbia Sound/public/branding/logo-circular.png`.
- `templates/T1/layers/sticker-letra.svg`: etiqueta rasgada `LETRA`.
- `templates/T1/layers/note.svg`: nota doble con desplazamiento de impresión.
- `templates/T1/fonts/`: Bungee y Sniglet ExtraBold con sus licencias OFL.

**Plantilla dueña de su piel**

- El manifiesto de T1 declara `skin` con capas y fuentes.
- `Skin::load` resuelve las rutas relativas a la carpeta de la plantilla.
- `renderer.rs` ya no contiene nombres de archivo ni assets embebidos: una
  plantilla nueva se agrega copiando su carpeta.
- T3, sin `skin` propio, usa el set de T1 como respaldo provisional hasta el
  paso 7.

**Tipografía y composición**

- Bungee (display) y Sniglet ExtraBold (letra), ambas OFL, cargadas desde la piel
  con `Fonts::from_data`; nunca del sistema.
- Línea activa: degradado, contorno, sombra magenta, baseline y tamaño
  irregulares por palabra, rotación por glifo y trazo de pincel.
- Vecinas: planas, con contorno fino.
- Logo oficial en la esquina y en el cierre; `LETRA` se apaga durante el cierre.

**Rendimiento en EQ-LAP**

| Versión | Clip | FPS | Extrapolación 45 min (81.000 fotogramas) |
|---|---|---|---|
| Piel v1, fondo compuesto con alfa | 8 s | 35,5 | ~38 min |
| Piel v1 + `Raster::copy_from` | 8 s | 86,9–96,5 | ~14–16 min |
| Paso 4 final, logo oficial | 30 s | 105,4 | ~12,8 min |

La mejora viene de copiar el fondo opaco con `memcpy` en vez de componerlo con
alfa cada fotograma. En la laptop, el presupuesto de 30 min se cumple con
holgura; **falta confirmarlo en EQ-D01/EQ-C01**.

**Verificación**

- 62 pruebas pasan (core 36, paint 10, render 14, tags 2).
- `cargo fmt` y `cargo clippy -D warnings` limpios.
- Render revisado en tres momentos: línea activa con vecinas, hueco instrumental
  con nota y cierre con el logo.
- Legibilidad objetiva: 124 px de emé en la línea activa (11,5 % de la altura).
  En un TV de 55" a 3 m supera el 5 % recomendado para subtítulos.

## 2026-11-25 — Paso 2.5 integrado: ventana mínima

- `apps/desktop`: Tauri 2 + TypeScript. Ventana **Editor de Video Kumbia** con
  elegir audio, resumen de la letra (título, artista, duración, BPM, estrofas,
  versos, sincronizados, última marca), exportar clip y abrir el MP4.
- Comandos `load_audio` y `render_clip`; la UI no implementa reglas.
- La plantilla T1 viaja embebida en el binario; la piel se carga con
  `Skin::embedded()` hasta que exista gestión de plantillas (paso 6).
- **Rebase sobre el paso 4**: el `RenderJob` ganó el campo `skin`, así que la
  ventana se ajustó al contrato nuevo. Verificado con `cargo check`.
- Arranque real comprobado: la ventana levanta con el título correcto y responde.
- Render con la piel nueva en esta máquina: **139 fps** para un clip de 8 s
  (240 fotogramas en 1,7 s). Coherente con la mejora por `Raster::copy_from`
  reportada desde EQ-LAP.

## Estado del paso 4

✅ Cerrado en código, assets y verificación automática. Lo que queda es
aceptación humana y material externo, no implementación:

1. **Aprobación visual en televisor.** La comprobación de tamaño ya pasa; falta
   la mirada a 3 m.
2. **Capturas E1–E4.** `referencias/` sigue sin las imágenes; el ajuste se hizo
   contra las descripciones de `estilo-chicha.md`.
3. **Piel vertical de T3.** Es alcance del paso 7; el set actual es 16:9 y no se
   estira.

---

## 2026-11-25 — Paso 5 cerrado: layout T1 completo

**Medios del usuario dentro del video**

- Portada leída del tag embebido (`APIC`) y encuadrada a la región con recorte
  tipo *cover* y borde crema. Decodificación con `image` (PNG + JPEG).
- Ficha documental rasterizada una vez: álbum, sello · catálogo, año · BPM.
  Se arma omitiendo lo que no existe y **nunca deja rótulos vacíos**.

**Barra con onda real**

- `waveform::analyze`: FFmpeg decodifica a 200 Hz mono y se reduce a un pico por
  columna. Una sola vez por render, no por fotograma.
- La onda se dibuja en 220 columnas: tramo escuchado en lima, resto en gris.
- Tiempos `actual / total` a los extremos, en la tipografía de la piel.

**Verificación**

- Render de 8 s con audio real: **111,8 fps** (240 fotogramas en 2,1 s).
  Extrapolación a rockola de 45 min: ~12 min.
- Ficha y portada revisadas en fotograma: *Grupo Celeste — Sentimientos*,
  Infopesa · INF-208304, 1982 · 107 BPM.
- 63 pruebas: core 36, paint 10, render 15, tags 2.

## Estado del paso 5

✅ Cerrado. Pendiente de decisión de producto, no de código:

1. **Fondo con deriva** (`background: drift`): el parámetro existe en el
   manifiesto pero el motor todavía no lo mueve.
2. **Nivel de ficha** (`full / minimal / hidden`): hoy siempre se dibuja completa.
3. **Aprobación visual** en televisor, igual que el paso 4.

## 2026-11-25 — Cierre del paso 5: decisiones tomadas

- **La deriva del fondo no se implementa.** El parámetro desaparece: mover la
  pizarra revela el borde del collage, obliga a recomponer el fondo por
  fotograma y contradice la regla de que el movimiento debe *performar*. El
  cuadro no está muerto — la letra late, la nota respira y la onda avanza.
- **La portada respira en su lugar** (`artwork: breathe`): zoom de 1,0 a 1,05 a
  lo largo del tema, dentro de su región para no invadir el borde.
- **Ficha en tres niveles**: `full` (artista, álbum, sello · catálogo,
  año · BPM), `minimal` (artista, año · BPM) y `hidden`. El artista entra en
  lima como primera fila: era el único dato que no aparecía en pantalla.
- **Tiempos dentro de la barra**, a los costados de la onda. Antes iban encima y
  se pisaban con la cuarta fila de la ficha.
- Zona segura de TV declarada en el manifiesto (`bottom: 0.06`).

Verificado en fotograma con audio real: 110 fps, 68 pruebas en verde.

## Estado final del paso 5

✅ Cerrado por completo. Solo queda la **aprobación visual en televisor**, que
es una mirada humana, no una tarea de código.

---

## 2026-11-25 — Paso 6 cerrado: proyecto, previsualización y exportación

**Motor**

- `Renderer` pasa a **poseer** su `LyricDoc`: ya no arrastra un tiempo de vida y
  se puede guardar dentro del estado de la ventana.
- `RenderJob` acepta **cancelación** (`AtomicBool`) y **progreso**
  (`Fn(hechos, total)`). Al cancelar, el archivo a medias se borra.
- El CLI gana `--width`, `--height` y `--fps`, que es lo que permitió validar el
  render a 800×450 —la resolución de la previsualización— sin abrir la ventana.

**Ventana**

- Previsualización a 800×450 sobre el cabezal, con barra de desplazamiento.
- Inspector de ficha editable (título, artista, álbum, año, BPM, sello, catálogo)
  y parámetros de plantilla (ficha, portada, fps).
- **Autoguardado** en `<audio>.kumbia.json`, con 400 ms de retardo. El audio y sus
  etiquetas no se tocan: lo dice la propia interfaz.
- Exportación con barra de progreso real (eventos cada 24 fotogramas), botón de
  cancelar y apertura del resultado.

**Verificación**

- Render de previsualización a 800×450: **473 fps**, la ficha reacomoda a cuatro
  filas sin desbordar la región.
- La ventana levanta y responde (`Editor de Video Kumbia`).
- 68 pruebas en verde, clippy limpio.

## Estado del paso 6

✅ Cerrado. Lo que queda es reproducción continua (hoy se previsualiza moviendo
el cabezal, no reproduciendo), y eso es una decisión de producto: exige o
codificar un video de preview o enviar fotogramas a 15–30 fps por IPC.

---

## 2026-11-25 — Bug: la ventana se cerraba al cargar una canción

**Síntoma:** al abrir un audio, el proceso moría con `0xc0000409`
(`STATUS_STACK_BUFFER_OVERRUN`) sin mensaje.

**Causa:** no era nuestra. `tiny-skia` 0.11 tiene un `debug_assert!(false)` en
`scan/hairline_aa.rs` que salta cuando un trazo de menos de un píxel genera un
tramo horizontal degenerado. A la resolución de previsualización (800×450, escala
0,417) el borde interior de la pizarra —2 px— se convierte en 0,83 px y entra por
esa ruta. En release la aserción no existe, y por eso el motor nunca falló: solo
caía la ventana en desarrollo.

**Diagnóstico:** se agregó `kumbia preview <audio> --t <seg>`, que compone un
fotograma con la piel embebida y lo guarda en PNG, replicando el camino de la
ventana sin UI. En release pasaba; en debug reproducía el fallo en el paso [6].

**Corrección:** `[profile.dev.package."*"]` con `opt-level = 2` y
`debug-assertions = false`. Las dependencias no traen aserciones de depuración;
nuestro código conserva las suyas. Efecto secundario bienvenido: la
previsualización en desarrollo deja de ser cien veces más lenta.

**Verificación:** `kumbia preview` en debug compone y escribe el PNG (264 KB).

---

## 2026-11-25 — Paso 7 cerrado: formato vertical

- **Piel propia de T3:** pizarra vertical 1080×1920 con collage en los bordes,
  marco lima y adornos. Reutiliza logo, sticker, nota y fuentes de T1 por ruta
  relativa (`../T1/...`), sin duplicar binarios.
- **Título y artista:** el formato vertical muestra el nombre del tema, algo que
  hasta ahora no aparecía en pantalla. `Meta` gana el campo `title`.
- **Regiones ajustadas a la zona segura de Shorts** (derecha 10 %, abajo 15 %).
- **El sticker `LETRA` se omite en vertical:** chocaba con la barra y no aporta.
- **El logo se ajusta a su región.** Antes se dimensionaba con la altura del
  cuadro y desbordaba cualquier plantilla con un hueco chico.
- **Selector de formato en la ventana:** 16:9 (T1) o 9:16 (T3), con
  previsualización a 450×800 y exportación a 1080×1920.

**Verificación:** vertical a 1080×1920 en **95 fps**; previsualización a 450×800
en **275 fps**. 69 pruebas en verde.

## Estado del paso 7

✅ Cerrado. Queda el **paso 8**: instalador, manejo de errores y prueba en las
tres máquinas.

---

## 2026-11-26 — Paso 8: instalador y cierre de la fase 1

**Instalador**

- `npm run tauri build -- --bundles nsis` → **2,90 MB**.
- Ruta: `apps/desktop/src-tauri/target/release/bundle/nsis/Editor de Video Kumbia_0.1.0_x64-setup.exe`
  (copia en `out/` para que no se pierda con un `cargo clean`).
- El `.exe` de release arranca y responde.

**Manejo de errores**

- `system_check` consulta FFmpeg al arrancar; si falta, la ventana muestra un
  aviso con el comando de instalación y bloquea exportar.
- Sin letra, sin portada, sidecar corrupto y destino no escribible ya estaban
  cubiertos; ahora todos dicen qué pasó y qué hacer.

**Documentación**

- `docs/uso.md`: flujo, requisitos, tabla de tiempos, síntomas y limitaciones.

**Medición en EQ-D01** (Ryzen 5 5600X, RTX 3070, 32 GB)

| Clip | FPS | Extrapolación 45 min |
|---|---|---|
| 16:9 1080p | 111–140 | ~10–12 min |
| 9:16 1080×1920 | 95 | ~14 min |
| Preview 800×450 | 473 | — |

Con esto, EQ-D01 y EQ-LAP quedan medidos y dentro del presupuesto. **Falta
EQ-C01**, que es la máquina más débil y la única sin medir.

## 2026-11-26 — Ronda de correcciones de uso (seis puntos)

1. **Reproducción.** Botón de play (y la barra espaciadora). El audio del archivo
   es el reloj: la previsualización avanza con `audio.currentTime`, pidiendo
   fotogramas sin acumular peticiones. Requirió habilitar el protocolo de assets
   (`protocol-asset` + `convertFileSrc`).
2. **Maximizar ya no recorta.** El marco dejó de tener proporción fija: ocupa el
   espacio disponible y la imagen se contiene dentro (`max-width`/`max-height`).
   Antes, al achicarse la ventana, el `aspect-ratio` empujaba la imagen fuera del
   marco.
3. **Rango de exportación honesto.** «Desde / Hasta» con `0` y la duración real
   como valores iniciales; se acabó el clip de 10 s por defecto que nadie pidió.
4. **Fuera BPM y número de catálogo** de la ficha y del inspector: no aportaban y
   ensuciaban la jerarquía.
5. **Jerarquía de la ficha.** Artista en lima, título en crema y grueso, álbum
   atenuado, sello · año en gris bajo. Los tres datos que identifican la canción
   mandan sobre el resto.
6. **Previsualización nítida.** El fotograma se compone al ancho real en pantalla
   (`clientWidth × dpr`, hasta 1600) en vez de 800 fijos. Al maximizar se
   recompone a más resolución. Antes se estiraba un PNG chico y se veía borroso.

**Verificación:** 69 pruebas en verde, clippy limpio, la ventana levanta. La
ficha nueva se revisó en fotograma: `GRUPO CELESTE / LOS OBREROS / SENTIMIENTOS /
Infopesa · 1982`.

## 2026-11-26 — Ronda 2: precisión de la nota y fluidez

1. **La nota salía mientras se cantaba.** La duración de un verso se estimaba
   solo con la mediana de intervalos, que subestima las frases largas. Ahora se
   combina con el largo del texto (≈170 ms por carácter) y se recorta medio
   segundo antes del verso siguiente: la nota entra **después**, nunca antes.
2. **La barra espaciadora no pausaba.** El foco quedaba en la barra de tiempo
   (un `input` de tipo `range`) y el manejador ignoraba todos los `input`. Ahora
   solo se ignora mientras se escribe en un campo de texto o número.
3. **Buscar en la pista detenía la reproducción.** El `input` del deslizador
   llamaba a `stopPlayback`. Ahora salta el audio y sigue sonando.
4. **La animación se veía tosca.** Dos causas: los fotogramas viajaban como
   base64 (un tercio más de peso y una decodificación por fotograma) y se
   componían a 1600 px también durante la reproducción. Ahora viajan como bytes
   crudos (`tauri::ipc::Response`) y al reproducir se baja a 960 px; al pausar
   vuelve la resolución completa. Además hay un reloj de respaldo para que la
   animación avance aunque el audio no pueda decodificarse.

**Verificación:** 70 pruebas en verde, clippy limpio, la ventana levanta desde la
raíz con `npm run dev`.

## 2026-11-27 — Regla de escritura de la letra y comando `lint`

**Por qué:** entre el 20 % y el 30 % de los versos de las tres canciones de
prueba pasan de 28 caracteres. El motor los encoge para que entren, y pierden
impacto.

**Regla publicada** en `docs/uso.md`: hasta 24 caracteres por línea en 16:9 y
18–20 en 9:16; una línea por respiración; cortar después de un signo, antes de
una conjunción o en el espacio más cercano al centro; ninguna mitad por debajo
del 30 %.

**`kumbia lint <audio|.lrc> [--max N]`** lista las líneas que pasan el límite y
propone el corte. La lógica de corte vive en `kumbia_core::lyrics::split_line`,
así que el comando y un futuro corte automático en el renderizador usarán la
misma regla.

**Medición de los fixtures:** Recuerdos 9/29 líneas largas, Los obreros 8/30,
Perdón amor 5/28. Con `--max 24` suben al 45 % de Los obreros: la regla es más
estricta que lo que se venía escribiendo.

## 2026-11-28 — Ajustes de plantillas

**Logo en la esquina.** En `T1_PIZARRA`, `T1_POLAROID` y `T5_SPLIT` el logo
quedaba montado sobre el borde superior y en `T1_POLAROID` se salía del cuadro.
Se unificó el ancla a `x 0.895 · y 0.065 · w 0.06 · h 0.095`: el logo queda
dentro del marco, con margen uniforme. Se añadió un diagnóstico opcional
(`KUMBIA_DEBUG=1`) que imprime la región resuelta y el tamaño del arte, porque
el disco del logo es casi del mismo negro que la pizarra y a ojo no se distingue
dónde termina.

**Centrado en `T5_SPLIT`.** El contenido estaba entre 0.51 y 0.94 mientras el
panel va de 0.49 a 0.97: quedaba corrido. Ficha, letra y barra pasan a
`0.50 · w 0.465`, centradas en el panel.

**Plantillas eliminadas:** `T1_AMBIENTE` (*Chicha Portada Difuminada*) y
`T7_EDITORIAL` (*Banda + Portada Lateral — Starboy*). Se quitaron también del
catálogo y de las pieles embebidas; el test del catálogo pasó de 16 a 14.

## 2026-11-28 — Control de volumen y logo movible

**Volumen.** Faltaba por completo: no había forma de escuchar la previsualización
a un nivel razonable. Se añadió un deslizador y un botón de silencio en el
transporte, que actúan sobre el elemento de audio.

**Logo movible a mano.** El ajuste por manifiesto no alcanzaba: cada plantilla
tiene su borde a una altura distinta y a ojo es difícil acertar, sobre todo
porque el disco del logo es casi del mismo negro que la pizarra.

- Botón **«Ajustar logo…»**: aparece un recuadro punteado sobre el logo.
- Se arrastra con el ratón y al soltar se guarda.
- El ajuste es **global por plantilla**: se aplica a todas las canciones que usen
  ese diseño, no solo a la abierta.
- Se guarda en `%APPDATA%\EditorVideoKumbia\plantillas.json`, fuera del proyecto
  y del binario, que siguen intactos.
- Al moverlo se reconstruye la previsualización en el acto.

También se corrigió el logo de **Reproductor 16:9**, que quedaba montado sobre el
borde superior.

## 2026-11-28 — Auditoría de las 14 plantillas

Se renderizaron todas y se revisaron en contacto. Hallazgos y correcciones:

1. **El CLI ignoraba el formato de la plantilla.** `kumbia render` usaba siempre
   1920×1080 salvo que se pasaran `--width/--height`, así que las verticales
   salían deformadas —y la auditoría, inválida—. Ahora, si no se piden medidas,
   manda `format` del manifiesto.
2. **`T3` mostraba el sticker `LETRA`** mientras el resto de las verticales ya lo
   tenía apagado. Unificado: en vertical no hay sticker; además tapaba el tiempo
   transcurrido.
3. **Márgenes de la letra en vertical.** Siete plantillas usaban `x 0.08 · w 0.84`
   y el texto llegaba a tocar el borde de la pizarra. Pasan a `x 0.10 · w 0.80`.

**Pendiente de criterio, no de código:** varias verticales dejan la mitad inferior
vacía porque la letra se ancla arriba. Se puede bajar el bloque o ampliar su
altura, pero es una decisión de composición.

## Estado de la fase 1✅ Código, assets, instalador y documentación. Queda lo que requiere manos y
máquinas:

1. **Aprobación visual en televisor.**
2. **Instalar y probar en EQ-L01 y EQ-C01.**
3. **Medir el render en EQ-C01** para cerrar NFR-03.
