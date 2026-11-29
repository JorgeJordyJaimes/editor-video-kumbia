# 54 · Alternativas evaluadas

> Documento de arquitectura histórica. Responde **qué se comparó antes de escribir el motor, qué se descartó y por qué**. El resultado está en [20 · Repositorio](../arquitectura/20-repositorio.md); la prueba que lo validó, en [53 · Spike 0](53-spike-0.md).

## El problema de elección

La app tenía que producir 81.000 fotogramas de 1080p con tipografía rotulada, contornos, degradados, rotación y composición por capas, en una máquina sin NVENC como techo. La decisión no era «qué editor usar», sino **dónde se compone el fotograma**.

## Los cuatro pipelines

### P1 — FFmpeg puro: filtros + `subtitles` (libass)

El video se arma con un grafo de filtros: fondo PNG en bucle, letra como `.ass`, `overlay`, `drawtext`.

- **A favor:** casi no hay código propio; libass soporta karaoke (`\k`), contorno (`\bord`), sombra, rotación (`\frz`), posición y animación (`\t`).
- **En contra:** **no hay relleno degradado**, no hay línea base irregular, no hay tipografía «rotulada». Justo lo que define el look. Con 900 líneas en una rockola, el grafo se vuelve inmanejable.
- **Veredicto:** sirve para una versión plana de emergencia, no para la identidad.

### P2 — Captura de navegador (DOM/CSS → fotogramas)

Se dibuja la plantilla en HTML/CSS y se capturan fotogramas desde WebView2 o Chromium headless.

- **A favor:** el look chicha es trivial en CSS; reutiliza el stack del usuario.
- **En contra:** **3–8 horas** por 45 minutos. Rompe el presupuesto por un factor de diez.
- **Veredicto:** descartado para exportar. Se usa **solo para previsualizar**, que es lo que hace la app hoy con el motor real.

### P3 — Compositor propio en Rust (`resvg` + `tiny-skia`) → FFmpeg

Las capas se definen en **SVG**; se rasterizan una vez con `resvg`. Un compositor en Rust arma cada fotograma con `tiny-skia` y lo envía a FFmpeg por stdin, que codifica con x264.

- **A favor:** look exacto y completo; determinista; rápido; escala a 81.000 fotogramas; sin navegador; sin C++.
- **En contra:** hay que escribir el compositor y el bucle. Es el costo real del proyecto.
- **Veredicto:** **elegido** y validado por el [spike](53-spike-0.md): 165 fps, 6 ms por fotograma.

### P4 — Híbrido: capas PNG pre-renderizadas + `overlay` de FFmpeg

- **A favor:** muy poco código.
- **En contra:** animar 900 líneas con expresiones de `overlay` es frágil y difícil de depurar.
- **Veredicto:** atajo para un prototipo, no arquitectura final.

## La evaluación de Drift

**Candidato:** [Drift](https://github.com/CutWire-Studios/Drift), editor open source, Qt 6 + FFmpeg, GPL-3.0, ~2.5k estrellas, 223 forks, 1.631 commits, Linux/Windows/macOS/Android.

### Lo que ya resuelve

| Necesidad propia | En Drift |
|---|---|
| Mix de DJ multicámara (RF-41) | multicámara con cambio de ángulo |
| Letra en pantalla (RF-11/12) | 33 packs de títulos, incluido karaoke |
| Detección automática de letra | subtítulos automáticos con Whisper local |
| Recortes del artista (RF-23) | Subject Cutout (SAM 2) y People Cutout (RVM) locales |
| Render y export | FFmpeg, aceleración GPU, MP4/GIF/audio/rango |
| Sin suscripción | cumple por diseño |
| Automatización de rockola | protocolo de agente / MCP documentado |

### Lo que no resuelve

- Integración LRC/tags con KumbiaTag.
- Sistema de plantillas chicha (rotulación, pizarra, collage, stickers).
- Generador de rockola: secuencia, 3 layouts, pasarela, arco.
- Re-layout 16:9 → 9:16 (Drift reencuadra, no recompone).
- Ficha documental.

### Restricciones detectadas

- **C++/Qt:** la tipografía chicha (degradado, rotación por palabra, contorno) es mucho más laboriosa que en HTML/CSS/SVG.
- **Addons firmados con Ed25519 compilado en el binario:** no se puede instalar un pack propio en la versión oficial.
- **GPL-3.0:** uso personal sin obligación; distribuir binarios obliga a publicar el código.
- **Upstream activo:** el fork diverge rápido.

### Las cuatro formas de construir

| Opción | Qué es | Costo | Riesgo |
|---|---|---|---|
| A · Fork del motor | Extender Drift en C++ | alto | alto: C++ + divergencia |
| B · Fork + generador externo | Fork para el NLE; otro programa compone la rockola y lo controla por MCP | medio | medio: dos stacks que no se hablan |
| C · Sin fork | Drift tal cual para el mix; generador propio para letra/rockola | bajo | dos herramientas, dos flujos |
| D · Extender el stack propio | TS/Rust como KumbiaTag: reutilizar tags, LRC y karaoke; añadir el render | medio | el render de 45 min hay que resolverlo |

## La decisión: D, no el fork

1. **Coincidencia de lenguaje.** El 80 % del proyecto es presentación tipográfica. En TS/CSS/SVG eso es directo; en Qt es artesanía.
2. **Reutilización real.** Tags, LRC y karaoke ya existen y funcionan. El fork no reutiliza nada de eso.
3. **El producto no es un NLE.** Es un renderizador de plantillas. Un timeline general resuelve poco y arrastra 1.631 commits de mantenimiento ajeno.
4. **El karaoke de KumbiaTag ya era la primera versión del renderizador de letra.** Pasar de «pintar una pantalla» a «emitir fotogramas» es una distancia corta.

La vía barata para validar el look —generar ASS y quemarlo con libass— se descartó al confirmar que **el degradado y la rotulación son el look** (P1). El [spike](53-spike-0.md) demostró que P3 era viable y que el cuello de botella es la codificación.

## Lo que sobrevive de cada alternativa

- **De P1:** la idea de que FFmpeg codifica y hace el muxing; nunca dibuja la tipografía.
- **De P2:** la previsualización rápida; hoy es el mismo motor a baja resolución, no un navegador.
- **De Drift:** la lista de funciones para fases futuras (multicámara, cutouts, Whisper) y la confirmación de que el camino es FFmpeg.
- **De P4:** la caché de capas rasterizadas dentro del render.

## Relacionado

- [20 · Repositorio](../arquitectura/20-repositorio.md) — la arquitectura resultante.
- [21 · Motor](../arquitectura/21-motor-de-render.md) — cómo se compone un fotograma.
- [53 · Spike 0](53-spike-0.md) — la evidencia.
- [10 · Requerimientos](../especificacion/10-requerimientos-funcionales.md) — RF-41 (mix) y RF-23 (recortes).
