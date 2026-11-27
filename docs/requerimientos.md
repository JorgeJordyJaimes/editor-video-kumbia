# Requerimientos — Editor de video "Kumbia Sound"

> **Documento maestro.** Consolida las decisiones del cuestionario.
> Estado: **bloque funcional cerrado** (con 2 llamadas pendientes de validar). Bloque no funcional: **sin empezar**.
> Anexos: `estilo-chicha.md` (identidad), `plantillas-16x9.md`, `plantillas-9x16.md`, `plantillas-rockola.md`.

## 1. Contexto

- Herramienta **personal**. Un usuario principal; ocasionalmente un colaborador.
- Canal: **Kumbia Sound** (YouTube). Cumbia / chicha; **~80% del material viene de vinilos**.
- Salidas:
  1. Tema con letra, 16:9, 3–5 min.
  2. Short / reel, 9:16, fragmento de ~30–60 s.
  3. Rockola, 16:9, 30–45 min, 10–15 temas.
  4. Mix de DJ, 16:9, multicámara, sin letra.
- Restricción de fondo: **sin suscripciones**. Todo el procesamiento es local.
- Dolor de origen: las herramientas actuales no tienen letra sincronizada ni visual de audio, y están pensadas para piezas cortas.

## 2. Principios de diseño

1. **Una sola identidad visual: cartel chicha.** Paleta y rotulación fijas; lo que cambia es la densidad y el layout.
2. **Cada dato aparece una sola vez por cuadro.**
3. **La letra es lo único brillante.** Todo lo demás (índice, pasarela, ficha) va atenuado.
4. **Diseñar para el contexto de uso:** 9:16 a 30 cm; 16:9 corto a 1 m; rockola a 3 m en TV.
5. **Plantilla = valores fijos + pocos parámetros.** Si un parámetro no cambia la identidad, no se expone.

## 3. Requerimientos funcionales

### 3.1 Proyecto y formatos

| ID | Requerimiento | Estado |
|---|---|---|
| RF-01 | Proyecto por pieza, con 4 tipos: tema con letra, short, rockola, mix de DJ. | confirmado |
| RF-02 | Presets 16:9 y 9:16 desde el mismo proyecto, sin rearmar. | confirmado |
| RF-03 | Selección manual de fragmento: marcar entrada/salida sobre la onda y ver el 9:16 al instante, sin render. | confirmado |
| RF-04 | Una rockola = **un proyecto** con **3 layouts de render** (R-A, R-B, R-C), para A/B con el mismo audio y orden. | confirmado |

### 3.2 Letra sincronizada

| ID | Requerimiento | Estado |
|---|---|---|
| RF-05 | Modelo interno único de timing, con 3 entradas: importar de tags, editar a mano, detectar automáticamente (última). | confirmado |
| RF-06 | Contrato LRC con KumbiaTag: texto como fuente de verdad; `SYLT` solo copia. | confirmado |
| RF-07 | Escritura en el campo estándar (`USLT` / `LYRICS` / `©lyr`); nunca borrar líneas en blanco ni inventar timestamps. | confirmado |
| RF-08 | Lectura tolerante: `[mm:ss.xx]`, `[mm:ss,xx]`, `[mm:ss:xx]`, `[mm:ss]`, `[hh:mm:ss.xx]`. | confirmado |
| RF-09 | Línea en blanco = corte de estrofa; verso sin corchete = sin tiempo (`time: -1`, nunca se activa). | confirmado |
| RF-10 | Regla de activación idéntica a KumbiaTag: última marca ≤ t + 150 ms, para que el preview no mienta. | confirmado |
| RF-11 | Stack de letra: **activa + siguiente atenuada** (~50%). Sin bloque de 5. | confirmado |
| RF-12 | Entrada de línea: **fundido + desplazamiento ~200 ms**; la anterior sube y se atenúa. Fijo, no parámetro. | confirmado |
| RF-13 | **Dos roles tipográficos**: display (título, artista, stickers) y letra (sin degradado ni rotación). Solo la línea activa lleva el tratamiento completo. | confirmado |
| RF-14 | Exportar el timing editado de vuelta al archivo / app de metadatos, sin pérdida. | confirmado |

### 3.3 Ficha y marca

| ID | Requerimiento | Estado |
|---|---|---|
| RF-15 | Ficha: artista, título, álbum/LP, sello, año. **Fuera:** contador de estrofas, timestamps, nº de catálogo y BPM visible (el BPM del tag sigue gobernando el latido de la nota). | confirmado |
| RF-16 | Ficha leída de los tags, con **edición manual** de respaldo. | confirmado |
| RF-17 | **Tolerancia a datos faltantes**: el campo ausente se omite y el layout se reacomoda. Nunca "Año: —". | confirmado |
| RF-18 | **Wordmark Kumbia Sound** en todos los videos, posición fija. Requiere PNG con transparencia. | confirmado |

### 3.4 Identidad visual y plantillas

| ID | Requerimiento | Estado |
|---|---|---|
| RF-19 | Paleta chicha fija: pizarra, magenta, lima, teal, naranja, amarillo, crema. | confirmado |
| RF-20 | Pizarra con textura de tiza + borde pintado; collage de papeles como marco alternativo. | confirmado |
| RF-21 | Stickers y etiquetas para la ficha (`LETRA`, artista, tema). | confirmado |
| RF-22 | Adornos dibujados (estrellas, corazones, rayitas) como capas reutilizables. | confirmado |
| RF-23 | Ranura de imagen variable: portada, cantante o grupo; acepta **PNG con alfa** (recorte) y variante polaroid. | confirmado |
| RF-24 | **Familias:** T1 (16:9 reproductor), T2 (16:9 cartel), T3 (9:16 vertical), R-A/B/C (rockola). | confirmado |
| RF-25 | Parámetros curados: fondo (quieto/deriva), nivel de ficha, formato, wordmark on/off, pasarela on/off. | propuesto |
| RF-26 | Regla de selección: 9:16 → T3; 16:9 → T1; override manual por canción; rockola → una plantilla para todos por defecto. | confirmado |
| RF-27 | **Blanco y negro como foco**: tiras/listas de portadas desaturadas salvo la del tema sonando, con transición. | confirmado |
| RF-28 | **Play como gesto de apertura**: pausa → reproducción al inicio, luego chico y quieto. No es control. | confirmado |

### 3.5 Barra, tiempos y audio visual

| ID | Requerimiento | Estado |
|---|---|---|
| RF-29 | Barra inferior permanente en 16:9/9:16: onda + indicador de progreso + `actual / total` + título. Sin controles. | confirmado |
| RF-30 | Onda **animada**: la silueta completa del tema se recorre con el indicador, contador corriendo. | confirmado |
| RF-31 | **Espectro de barras**: opcional en formatos cortos, **descartado en rockola**. | confirmado |
| RF-32 | Progreso **anclado al visual principal**: bajo el panel 1 en R-A, bajo el artista en R-B, arco en R-C. | propuesto |
| RF-33 | Zona segura TV ~6% inferior; zona segura Shorts ~15% inferior y ~10% derecha. | confirmado |
| RF-42 | **Pasajes sin letra**, deducidos de los datos (nunca escritos al LRC): hueco normal → nada; hueco de 8–25 s → **nota que late al BPM**; cola final → nota, y en los últimos 8 s **wordmark grande al centro**. | confirmado |
| RF-43 | **Las decisiones de presentación no contaminan el archivo.** El LRC dice qué se canta y cuándo; el render decide qué se dibuja en los silencios. | principio |

### 3.6 Rockola

| ID | Requerimiento | Estado |
|---|---|---|
| RF-34 | Video continuo, secuencia de unidades, 10–15 temas. | confirmado |
| RF-35 | **Sin banner** en ningún tipo: el índice o el panel ya informan. | confirmado |
| RF-36 | R-A: 3 paneles (visual / letra / índice) + **pasarela** de portadas al pie. | confirmado |
| RF-37 | Pasarela: deriva lenta continua + ease al centro en cada cambio de tema. | confirmado |
| RF-38 | R-B: artista a la izquierda + índice arriba + portada del tema sonando abajo. | confirmado |
| RF-39 | R-C: vinilo girando + **arco de duración total** con un rombo por tema y etiqueta de tiempo en el activo. | confirmado |
| RF-40 | Índice: fila activa encendida; títulos en una línea con elipsis; sin scroll; 15 como techo. | confirmado |

### 3.7 Mix de DJ

| ID | Requerimiento | Estado |
|---|---|---|
| RF-41 | Dos ángulos sincronizados al audio continuo, cambio de ángulo sobre el timeline, onda simple. Sin letra. Edición básica. | confirmado |

## 4. Hallazgos de la consolidación

| # | Contradicción detectada | Resolución |
|---|---|---|
| 1 | **Paleta derivada del artwork** (idea de la etapa T1) vs **paleta chicha fija**. | Gana la paleta fija. La extracción de color **sale del alcance**; queda solo como opción de la mancha de color en shorts. |
| 2 | **R-A y T1** terminaron siendo el mismo layout (arte + letra + barra). | Un solo motor con dos presets: T1 = R-A sin índice ni pasarela. Reduce trabajo, no lo duplica. |
| 3 | **Banner permanente** (preferencia explícita) vs **"cada dato una vez"**. | El banner muere. La necesidad —saber qué suena— la cubren el índice y los paneles. |
| 4 | **Blanco y negro**: descartado como estilo, pedido como recurso. | Excepción acotada: desaturar lo inactivo, colorear lo activo. |
| 5 | **"Subtitular los videos"** (dolor inicial) vs **letra en pantalla**. | No se requiere exportar SRT/ASS: es render de letra, no subtitulado. SRT queda como extra opcional. |
| 6 | **Espectro**: pedido al inicio, descartado después en rockola. | Vivo como parámetro en formatos cortos; fuera de rockola. |
| 7 | **T3 "cartel"** vs **T3 "player vertical"**. | T3 es player vertical vestido de chicha; la estructura sale de los shorts de referencia. |

## 5. Stack y estrategia de construcción

**Stack actual del usuario:** KumbiaTag está hecho en **TypeScript 80,4% + Rust 17,8% + CSS 1,5%** (perfil compatible con Tauri). Ya tiene lectura/escritura de tags, parser LRC y un motor de karaoke funcionando.

**Candidato evaluado: [Drift](https://github.com/CutWire-Studios/Drift)** — editor open source, Qt 6 + FFmpeg, GPL-3.0, ~2.5k estrellas, 223 forks, 1.631 commits, Linux/Windows/macOS/Android.

### Lo que ya resuelve (mapea a requerimientos propios)

| Necesidad | En Drift |
|---|---|
| Mix de DJ multicámara (RF-41) | multicámara con cambio de ángulo |
| Letra en pantalla (RF-11/12) | 33 packs de títulos, incluido **karaoke** |
| Detección automática de letra (RF-03c) | subtítulos automáticos con **Whisper local** |
| Recortes del artista (RF-23) | **Subject Cutout (SAM 2)** y **People Cutout (RVM)** locales |
| Render y export | FFmpeg, aceleración GPU, MP4/GIF/audio/rango |
| Sin suscripción | cumple por diseño |
| Automatización de la rockola | **protocolo de agente / MCP** documentado |

### Lo que no resuelve (y hay que construir)

- Integración LRC / tags con KumbiaTag (lectura, escritura, ida y vuelta).
- Sistema de plantillas chicha (rotulación, pizarra, collage, stickers).
- Generador de rockola: secuencia de unidades + 3 layouts + pasarela + arco.
- Re-layout 16:9 → 9:16 (Drift reencuadra, no recompone).
- Ficha documental.

### Restricciones detectadas

- **C++/Qt**: la tipografía chicha (degradado, rotación por palabra, contorno) es mucho más laboriosa en un compositor Qt que en HTML/CSS.
- **Addons firmados con Ed25519 compilado en el binario**: no se puede instalar un pack propio en la versión oficial. En un fork se controla la clave.
- **GPL-3.0**: uso personal sin obligación; **distribuir binarios obliga a publicar el código**.
- **Upstream activo**: 1.631 commits y releases frecuentes; el fork diverge rápido.

### Tres formas de construir

| Opción | Qué es | Costo | Riesgo |
|---|---|---|---|
| **A. Fork del motor** | Extender Drift en C++ | alto | alto: C++ + divergencia |
| **B. Fork + generador externo** | Fork para el NLE; un programa aparte compone la rockola y la controla por MCP | medio | medio: dos stacks que no se hablan |
| **C. Sin fork** | Drift tal cual para el mix; generador propio para letra/rockola | bajo | dos herramientas, dos flujos |
| **D. Extender el stack propio** | TS/Rust como KumbiaTag: reutilizar tags + LRC + karaoke y añadir el render | medio | el render de 45 min hay que resolverlo |

**Recomendación revisada a la luz del stack: D, no el fork.**

Razones:
1. **Coincidencia de lenguaje.** El 80% del proyecto es presentación tipográfica. En TS/CSS/SVG eso es directo; en Qt es artesanía.
2. **Reutilización real.** Tags, LRC y karaoke ya existen y funcionan. El fork no reutiliza nada de eso.
3. **El producto no es un NLE.** Es un **renderizador de plantillas**: canción + letra + plantilla → video. Un timeline general (lo que Drift aporta) resuelve poco de eso y arrastra 1.631 commits de mantenimiento ajeno.
4. **El karaoke de KumbiaTag ya es la primera versión del renderizador de letra.** Pasar de "pintar una pantalla" a "emitir fotogramas" es una distancia corta.

**Vía barata para validar el look:** generar subtítulos **ASS** (que soportan karaoke `\k`, contorno `\bord`, sombra, rotación `\frz`, posicionamiento y animación `\t`) desde el LRC existente, y quemarlos con **FFmpeg/libass** sobre capas PNG (pizarra, stickers, collage). Renderiza a velocidad casi nativa, sin navegador y sin C++.

### Reutilizable de KumbiaTag (verificado en su karaoke)

| Ya existe | Falta |
|---|---|
| Timing LRC y regla de línea activa | Tipografía display chicha |
| Stack activa + vecinas atenuadas (opción B) | Contorno grueso y relleno degradado |
| Tamaño y opacidad por jerarquía | Rotación por palabra y línea base irregular |
| Fondo de gradiente animado | Pizarra, collage, papel rasgado |
| Transición suave entre líneas | Stickers, adornos, ficha, wordmark |
| Lectura y escritura de tags | Pasarela, arco, índice, barra de progreso |
| — | Exportación a video |

**Lectura:** el motor lógico (lo caro de programar) está hecho. Falta la **capa tipográfica y de composición**, que es diseño + CSS/canvas, no ingeniería pesada. Eso reduce el proyecto de "editor" a **"motor de plantillas + exportador"**.

**Tensión registrada:** el karaoke actual es sobrio (fondo oscuro, una sola tipografía, sin contornos). La identidad elegida es ruidosa (collage, stickers, rotulación). No son la misma familia visual: la app aporta el **motor**, no la **piel**.

**Spike recomendado (2 h):** tomar un coro de 30 s, escribir a mano un `.ass` con una línea en karaoke + contorno + rotación, quemarlo sobre un PNG de pizarra con FFmpeg y medir el tiempo de render de 1 minuto de video a 1080p. Criterio de éxito: **el look se acerca lo suficiente y el render de 45 min entra en un tiempo aceptable.**

## 6. Requerimientos no funcionales

### 6.1 Equipos objetivo

| | **EQ-D01** escritorio | **EQ-L01** laptop | **EQ-C01** colaborador |
|---|---|---|---|
| CPU | Ryzen 5 5600X (6C/12T) | Ryzen 5 7520U (4C/8T, 15 W) | Ryzen 5 2600 (6C/12T Zen+) |
| GPU | RTX 3070 8 GB | Radeon 610M (2 CU) | RX 6500XT 4 GB |
| RAM | 32 GB DDR4 | 16 GB LPDDR5 (~13,8 GB útiles) | 12 GB DDR4 |
| Pantalla | 2560×1440 @ 100% | 1920×1080 @ 125% → **1536×864 lógicos** | — |
| SO | Windows 11 Pro x64 | Windows 11 Pro x64 | Windows (asumido) |

**El techo de hardware es EQ-C01**: es la máquina más débil de las tres y la que define el presupuesto real de memoria y CPU.

- **Biblioteca (DSK-01):** HDD externo 2.5" **5400 RPM por USB 3.0**, 1 TB.

### 6.2 Requerimientos

| ID | Requerimiento | Nota |
|---|---|---|
| NFR-01 | **Solo Windows 11 x64.** Sin macOS ni Linux. | reduce superficie de pruebas a la mitad |
| NFR-02 | **Dos perfiles de equipo:** EQ-D01 renderiza todo; EQ-L01 previsualiza y renderiza piezas cortas. | el mismo proyecto, distinto techo |
| NFR-03 | **Render de 45 min a 1080p30 en ≤30 min** en EQ-D01. **Confirmado como tolerable.** | objetivo a validar en el spike |
| NFR-13 | **Exportación fija a 1080p** (16:9) y 1080×1920 (9:16). Sin 4K. | decisión del usuario |
| NFR-13b | **FPS por familia:** 30 fps en rockola (obligatorio); **60 fps opcional** en short y en tema de 3–5 min. 60 duplica fotogramas y solo cabe en piezas cortas. | decisión del usuario |
| NFR-14 | Debe funcionar en el **equipo del colaborador**: Ryzen 5 2600, RX 6500XT, 12 GB RAM. | el pipeline no puede depender de NVENC |
| NFR-15 | **Sin portabilidad de proyecto.** El intercambio es audio + assets → MP4 terminado. | el colaborador arma desde cero |
| NFR-16 | **Plantillas bloqueadas y compartibles** en una carpeta: el colaborador produce on-brand sin criterio de diseño. | protege la identidad del canal |
| NFR-04 | Previsualización a **≥30 fps a 1080p** en ambos equipos, degradando resolución si hace falta. | nunca bloquear la interfaz |
| NFR-05 | **Caché local obligatoria:** waveforms, miniaturas y proxies van a NVMe; el HDD 5400 RPM es solo archivo. | el HDD no sirve para lectura aleatoria de video |
| NFR-06 | La UI debe ser usable en **1536×864 lógicos** (laptop al 125%). | tamaño mínimo de ventana |
| NFR-07 | Consumo de RAM **≤8 GB** en escritorio y **≤6 GB** en laptop. | 13,8 GB útiles en la laptop |
| NFR-08 | **Determinismo:** mismo proyecto + misma versión = mismo video. | imprescindible para A/B válido |
| NFR-09 | **Autoguardado y recuperación** tras cierre inesperado. | Drift lo declara; hay que igualarlo |
| NFR-10 | Escalar a **15 canciones / 45 min** por proyecto y a un catálogo de miles de temas. | |
| NFR-11 | **Integridad de archivos:** nunca escribir tags sin confirmación; escritura atómica; respaldo del LRC previo. | el audio original es irrecuperable si se corrompe |
| NFR-12 | Usabilidad: de "canción + LRC" a video exportado en **≤5 acciones** para el caso feliz. | la razón de ser del proyecto |

### 6.3 El hallazgo que manda sobre el hardware

El tiempo de render lo decide **la arquitectura, no la máquina**.

| Enfoque | 45 min a 1080p30 (estimación) |
|---|---|
| FFmpeg + libass (texto nativo) | **10–30 min** |
| Captura de fotogramas desde navegador | **3–8 h** |
| Composición GPU fotograma a fotograma | **1–3 h** (depende del pipeline) |

La RTX 3070 no salva un pipeline mal elegido, y el Ryzen 5 5600X es de sobra para el pipeline correcto. **Decisión derivada: renderizar texto con libass/FFmpeg y componer capas PNG, no capturar un navegador.**

## 7. Riesgos

- **Cuatro motores distintos** (letra, secuencia, multicámara, tipografía). Fases sugeridas: v1 tema + short, v2 rockola, v3 mix.
- **Rotulación a mano**: automatizable al ~80%; el trazo humano se pierde si se aplica en crudo.
- **Recortes de artista**: requieren PNG con alfa por canción; es trabajo manual recurrente.
- **Render de 45 minutos**: es el punto donde el rendimiento deja de ser una molestia y se vuelve un requisito de arquitectura.
