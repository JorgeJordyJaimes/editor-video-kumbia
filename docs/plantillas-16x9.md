# Plantillas 16:9 — banco de referencias

> **Actualizado:** el **estilo y la paleta** salen siempre de `docs/estilo-chicha.md` (4 piezas base).
> Este archivo y `plantillas-9x16.md` aportan **posiciones y estructuras**, no estilo.

> Piezas de 3–5 minutos, video con letra. Cada referencia se registra con lo que se adopta, lo que se descarta y cómo se adapta al caso.

## Lectura general

Las referencias no son "estilos" distintos: son **interfaces de reproductor**. Portada + metadatos + una columna de contenido + una barra inferior de reproducción. La idea que las unifica y que resuelve el proyecto:

> **El video se ve como un reproductor de álbum, y la lista de temas se sustituye por la letra.**

Eso conecta con la dirección documental de KumbiaTag y le da al canal una identidad que no es "neón genérico".

## R1 — ODDISEE, *People Hear What They See*

**Se adopta**
- Portada cuadrada grande a la izquierda y **la misma portada duplicada, ampliada y desenfocada** como fondo ambiental. Genera color y textura sin meter un loop de video.
- Fondo oscuro, marco fino alrededor de la portada.
- Título del tema sobre la barra inferior (no arriba).

**Se descarta**
- Título del álbum duplicado en la parte superior.
- Botones de play, anterior/siguiente y volumen (no aplican en un video).
- Barra de progreso lisa, sin onda: se reemplaza por la de R2.

**Se adapta**
- La lista de temas de la derecha pasa a ser **la columna de letra**.

## R2 — Benjamin Clementine, *#42*

**Se adopta**
- **Barra de reproducción con onda de audio + tiempo transcurrido + duración total.** Es el elemento más querido por el usuario; reemplaza cualquier barra lisa.
- Cabecera con `ARTISTA / AÑO` en versalitas pequeñas.
- Título del tema grande, en dos líneas, con el número de pista (`01–`).
- **Gradiente de fondo derivado del color de la portada** (rojo/azul), no un color fijo.
- Panel derecho oscuro como zona de contenido; ahí va la letra.

**Se descarta**
- Botones de play, volumen y "back".
- Segunda columna de texto fantasma a la derecha (`02– FLY...`): ruido.

## R3 — Obscura's Somnia

**Se adopta**
- **Asimetría deliberada:** panel claro lateral con tipografía grande, arte ocupando el resto. Se sale de la rejilla centrada.
- Titular en dos pesos, muy grande, alineado a la izquierda del panel claro.
- Riel lateral angosto con elementos mínimos.

**Se descarta / en duda**
- Barra de transporte minimalista (aceptable, pero inferior a R2).
- Letra cruzando el límite del panel y "pisando" el arte: transgresor, el usuario no lo quiere. **Regla: la letra vive dentro de su panel, nunca encima del artwork.**

## R4 — Oasis, edición japonesa (obi)

**Solo contexto.** La banda vertical con información recuerda la franja lateral japonesa; se usa como referencia cultural del recurso, no como diseño. **No se adopta.**

## R5 — *Is Love Enough?* (portada + vinilo saliendo)

**Se adopta**
- Bloque de texto bajo la imagen, buen aire, jerarquía tipográfica.

**Se descarta**
- **Portada con vinilo asomando:** muy visto, el usuario no lo quiere.
- En 16:9 el texto bajo la imagen deja el cuadro muy vacío. El texto inferior funciona en cuadrado/vertical, no en horizontal.

## Esqueleto propuesto — Plantilla T1 "Reproductor"

```
┌───────────────────────────────────────────────────────────┐
│                                                            │
│   ┌──────────────┐        ARTISTA / AÑO                    │
│   │              │                                          │
│   │   ARTWORK    │        01 — TÍTULO DEL TEMA             │
│   │   (cuadrada) │                                          │
│   └──────────────┘        ─────────────────────────────     │
│                            letra activa (color pleno)       │
│   [misma imagen,           siguiente (atenuada)             │
│    ampliada y                                               │
│    desenfocada                                              │
│    de fondo]              ─────────────────────────────     │
│                                                            │
│   ▁▂▃▅▇▅▃▂▁▂▃▅▇  01 — TÍTULO        01:12 / 04:05          │
└───────────────────────────────────────────────────────────┘
```

- Un solo motor, tres variantes de color/layout: **T1a** (panel derecho oscuro, R2), **T1b** (fondo ambiental difuso, R1), **T1c** (panel claro asimétrico, R3).

## Requisitos derivados

- **RF-14** Extracción de color dominante del artwork → fondo, gradiente y color de acento.
- **RF-15** Duplicado de artwork con desenfoque y escala ampliada como fondo ambiental.
- **RF-16** Barra inferior de reproducción: onda de audio + tiempo transcurrido + duración total + título del tema. **Sin controles de transporte.**
- **RF-16b** La barra es **permanente** durante todo el tema (del inicio al final).
- **RF-16c** Onda **animada**: la onda completa del tema se dibuja y un indicador de progreso la recorre sincronizado al audio, con el contador corriendo. No es una onda estática.
- **RF-19** **Ficha permanente** (LP/álbum, año, cantante/grupo, sello, catálogo, BPM) visible de principio a fin, con ubicación fija y armónica que no compita con la letra.
- **RF-20** **Wordmark del canal** fijo, en todos los videos, en posición constante de la plantilla.
- **RF-17** La letra ocupa la columna de contenido y nunca se superpone al artwork.
- **RF-18** La letra debe soportar líneas largas: ancho máximo de columna y reglas de salto.

## Pendiente

- ¿La barra inferior es permanente o aparece solo al inicio/cierre?
- Dónde entra la ficha completa (sello, catálogo, BPM) sin recargar la cabecera.
- Movimiento: entrada de línea, deriva del fondo, animación de la onda.
- Ubicación del wordmark del canal.
- Re-layout para 9:16 (no es un recorte de T1).

---

# Familia T2 — Cartel chicha (collage tipográfico)

Referencias: dos carteles con estética de **cartel chicha limeño / collage de calle**. Sin artwork, sin interfaz: la tipografía es el video.

## Qué la define

- Fondo de **collage de papeles rotos y fluorescentes** (magenta, verde lima, naranja, amarillo).
- **Panel central negro** tipo pizarra, con marco pintado a mano.
- Letra **rotulada a mano**: relleno en degradado, contorno grueso, sombra de extrusión, rotación leve, palabras que no comparten línea base.
- Líneas vecinas arriba/abajo en gris manuscrito → es el **mismo stack de letra (opción B)** de T1, en otro idioma visual.
- **Ficha como stickers recortados**: `LETRA`, `CIELO GRIS` (artista), `CANTANDO AL AMOR` (tema).
- Barra de progreso **pintada a mano** con tiempos `01:24 / 03:45`.
- Controles de transporte dibujados (play, pausa, skip): decorativos, no funcionales.

## Lo que aporta

1. **Elimina la dependencia del artwork.** No hay portada, ni foto del cantante, ni vinilo. Resuelve el problema de que la imagen principal cambia o falta.
2. **Identidad cultural real.** Es el lenguaje del cartel chicha; no se confunde con el neón genérico de CapCut.
3. **Escala a 9:16 casi sin cambios.** Letra gigante de dos líneas es el formato natural del short; T1 no lo es.
4. **La ficha se resuelve como sticker**, sin bloque de texto ni cabecera.

## Costo / límite

- El rotulado a mano no es plantilla por defecto: se automatiza con fuente display + relleno degradado + contorno + rotación por palabra, y se acerca al 80%, no al 100%. El trazo humano se pierde si se aplica en crudo.
- El collage de fondo exige un pequeño set de fondos reutilizables.
- No hay color extraído del artwork (RF-14 no aplica); la paleta es de plantilla.

## Rol propuesto

- **T1 "Reproductor"** → piezas de 3–5 min y rockola (necesita ficha y artwork).
- **T2 "Cartel"** → shorts y temas de vibe callejera/fiestera.
- **Tronco común** a ambas: stack de letra (activa + siguiente), barra de progreso con tiempos, wordmark.

## Movimiento y parámetros (decidido)

- **Entrada de letra (fija en ambas familias):** fundido corto + desplazamiento leve hacia arriba (~200 ms); la línea anterior sube y se atenúa. **Opción B.** No se expone como parámetro: es parte de la identidad.
- **Fondo vivo/quieto:** es **parámetro de la plantilla**, no una decisión por video.
  - T1: default *deriva lenta* (zoom/desplazamiento imperceptible); alternativa *quieto*.
  - T2: default *quieto*; alternativa *papel con movimiento sutil*.
- **Regla:** plantilla = valores fijos + **pocos parámetros curados**. Si un parámetro no cambia la identidad, no se expone.

### Parámetros propuestos (set curado)

1. Fondo: quieto / deriva lenta / (T2) papel animado.
2. Color: automático desde artwork (T1) / paleta fija de plantilla.
3. Espectro: off / abajo-izquierda / abajo-centro / abajo-derecha.
4. Ficha: completa / mínima / solo stickers (T2).
5. Formato: 16:9 / 9:16.
6. Wordmark: on/off, esquina.

## Regla de selección de plantilla

- 9:16 → T2 por defecto. 16:9 → T1 por defecto.
- Override manual por canción.
- Rockola: una sola plantilla para todos los temas por defecto; override por tema permitido.

---

# Shorts (9:16) — pendiente

- T2 vertical se deriva del cartel: letra gigante en 2 líneas, stack activa + siguiente, collage de fondo.
- T1 vertical **no existe**: requiere rediseño (artwork arriba, ficha reducida, barra reubicada) o se descarta en vertical.
- Decisiones abiertas:
  - Fragmento del tema (coro / estribillo / inicio) y quién lo elige.
  - Zonas seguras de YouTube Shorts: guardar ~10% derecha y ~15% inferior libres de texto y barra.
  - ¿La barra de progreso se mantiene en vertical? ¿Compacta o se omite?
  - ¿La foto del artista entra en T2? (ver opciones abajo)
- **Foto del artista en T2:** el collage no tiene artwork por diseño. Opciones: (a) recorte del artista pegado como sticker, (b) foto enmarcada en papel rasgado, (c) sin foto, solo nombre. Requiere recorte de sujeto si se elige (a).
