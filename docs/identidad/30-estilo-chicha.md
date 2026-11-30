# 30 · Identidad visual — cartel chicha

> **Documento canónico del estilo.** Paleta, tipografía y elementos del canal. Las posiciones y estructuras vienen de [32](../identidad/32-referencias-16x9.md) y [33](../identidad/33-referencias-9x16.md); la lista de plantillas, de [31](31-catalogo-de-plantillas.md).
> Requisitos que lo originan: [RF-19 a RF-23](../especificacion/10-requerimientos-funcionales.md).

## Las cuatro piezas base

Son la **única fuente de estilo y paleta**. Las demás capturas aportan posiciones, no estilo.

| # | Pieza | Composición |
|---|---|---|
| E1 | *Cantando al Amor* | Pizarra negra a sangre, titular a dos líneas inclinadas, stickers `LETRA` / `CIELO GRIS` / `CANTANDO AL AMOR`, barra pintada, controles dibujados. |
| E2 | *Bajo la Luna Sin Parar* | Panel de pizarra con borde lima sobre **collage de papeles rotos**; líneas vecinas en gris manuscrito; `LETRA` como etiqueta rasgada; barra rosa con tiempos. |
| E3 | *Por Ti Lloré* | Titular a la izquierda + **recorte del cantante** (foto sin fondo, borde blanco) dentro de un **marco polaroid blanco girado**; pizarra negra; banda `CIELO GRIS`. |
| E4 | *Cielo Gris* | Igual que E2 pero con el **recorte pegado directo sobre la pizarra** con borde lima; titular en dos colores; `LETRA` en etiqueta pequeña. |

## Paleta base

| Rol | Color | Uso |
|---|---|---|
| Fondo | `#141414` pizarra | panel base |
| Magenta | `#E8326E` | acento principal, stickers |
| Lima | `#C6F24B` | bordes, acentos, barras |
| Teal | `#00B3A4` | contornos, estrellas, detalles |
| Naranja | `#FF7A29` | degradados, segundo acento |
| Amarillo | `#F5E663` | stickers, degradado |
| Crema | `#F4EFE2` | relleno de letra |

## Paletas de la letra

El usuario puede cambiar el degradado de la línea activa sin romper la identidad. Cada paleta define tres colores (`a`, `b`, `c`) y la tinta del contorno:

| ID | Nombre | `a` | `b` | `c` |
|---|---|---|---|---|
| `chicha` | Chicha | `#FFF6E5` | `#F5E663` | `#E8326E` |
| `fuego` | Fuego | `#FFF1C9` | `#FF9F1C` | `#D7263D` |
| `lima` | Lima | `#F2FFD9` | `#C6F24B` | `#00B3A4` |
| `oceano` | Océano | `#E6FBFF` | `#4CC9F0` | `#4361EE` |
| `violeta` | Violeta | `#FFE9F3` | `#F72585` | `#7B2CBF` |
| `dorado` | Dorado | `#FFF8E1` | `#FFC300` | `#B8860B` |
| `cine` | Cine | `#FFFFFF` | `#F3EEFF` | `#A78BFA` |

La paleta **no se deriva de la portada**: es una decisión de identidad ([D-P01](../historial/50-decisiones-de-producto.md#d-p01)).

## Tipografía: dos roles, no uno

Las referencias funcionan porque cada cartel tiene 2–4 palabras. Una línea de letra tiene 8–12; con relleno degradado, contorno y rotación se vuelve ilegible.

- **Rol A — Display (cartel):** rotulada a mano, relleno degradado, contorno grueso, sombra desplazada, rotación por palabra y línea base irregular. Solo para título, artista, stickers y `LETRA`.
- **Rol B — Letra:** misma familia visual pero **sin degradado y sin rotación**; contorno fino y sombra. Solo la **línea activa** recibe el tratamiento completo del Rol A; las vecinas van en Rol B atenuado.

E2 ya valida la regla: las líneas de arriba y abajo están en gris liso, sin efectos.

### Fuentes empaquetadas

- **Display:** Bungee en la familia chicha; **Space Grotesk** en las plantillas Lyrics; Montserrat en la familia Editorial.
- **Letra:** familia redonda de peso alto. Si el proyecto no elige otra, **app y CLI usan Lilita One**; Sniglet sigue empaquetada como fuente de la piel de T1. Las plantillas Lyrics proponen **Sora** y las Editorial **Montserrat ExtraBold**.
- El selector ofrece **19 presets empaquetados** y las familias instaladas de Windows con el prefijo `system:`. Las familias Lyrics y Editorial filtran la lista: Lyrics ofrece Sora, Space Grotesk, Manrope y DM Sans; Editorial solo Montserrat. La chicha conserva el catálogo completo.
- **Montserrat viaja con cinco caras reales** (Medium 500, SemiBold 600, Bold 700, ExtraBold 800 y Black 900), no con una sola cara estirada. El motor elige la cara por `font-weight`; si la familia tiene varias caras usa la más cercana y solo las fuentes de una sola cara aplican el refuerzo `feMorphology`.
- **La familia Cinematic viaja con caras reales**: Sora 500–800, Space Grotesk 500/700, Manrope 500/600 y DM Sans 400/500. Los cuatro archivos se cargan en preview y export.

### Jerarquía de la familia Editorial

| Rol | Peso |
|---|---|
| Nombre del artista | Montserrat Black 900 |
| Letra de la canción | Montserrat ExtraBold 800 (Bold 700 si se elige) |
| Título de la canción en la fila | Montserrat Bold 700 |
| Álbum / sello / año | Montserrat SemiBold 600 / Medium 500 |
| Tiempos y controles | Montserrat Medium 500 |

El control **Grosor** permite Medium, SemiBold, Bold, ExtraBold y Black; el **Espaciado entre caracteres** ajusta el tracking de la letra. La jerarquía no se aplana: los metadatos siguen por debajo de la letra.

### Jerarquía de la familia Cinematic Lyrics

| Rol | Familia | Peso |
|---|---|---|
| Letra de la canción | Sora | Bold 700 por defecto; SemiBold 600 si el texto es largo |
| Artista y título de la ficha | Space Grotesk | Bold 700 |
| Álbum | Manrope | SemiBold 600 |
| Sello / año | Manrope | Medium 500 |
| Tiempos y controles | DM Sans | Medium 500 |

La letra sigue siendo la protagonista; el título y los metadatos usan familias distintas para que la jerarquía se lea sin competir con la foto. El usuario cambia la familia de la letra, el peso, el tamaño, el color, el interlineado, el espaciado y la alineación; los roles de título y metadatos se mantienen.

Las fuentes del sistema son una grieta del determinismo: ver [05 §7](../producto/05-deuda-tecnica.md). La tipografía no es un adorno: es la mitad del look.

## Elementos del sistema

- **Pizarra negra** con textura de tiza y borde pintado a mano (lima, crema o blanco).
- **Collage de papeles** rotos y fluorescentes como marco exterior (E2, E4) o fondo completo.
- **Stickers y etiquetas:** `LETRA`, nombre del artista, título en banda o cinta.
- **Adornos dibujados:** estrellas de cuatro puntas, corazones, rayitas y flechas (teal, lima, rosa).
- **Barra de progreso pintada a mano** con tiempos a los extremos.
- **Foto del artista en recorte** (borde blanco grueso), directa sobre la pizarra (E4) o en polaroid girada (E3).
- **Firma manuscrita** en una esquina.

## Wordmark del canal

- **Kumbia Sound**, logotipo blanco sobre negro: letras redondas, trazo irregular tipo pincel, **baseline arqueada**.
- Encaja sin retoques con el estilo: ya es un rótulo dibujado a mano.
- Necesita **PNG con transparencia** para colocarse sobre collage o pizarra.
- Ubicación por defecto: esquina superior derecha, ajustable a mano y global por plantilla ([D-P07](../historial/50-decisiones-de-producto.md#d-p07)).

## Layout: qué posición viene de dónde

| Familia | Posiciones tomadas de | Vestido |
|---|---|---|
| T1 16:9 «Reproductor» | artwork izq. + letra der. + barra abajo | pizarra para la letra, stickers para la ficha, barra pintada |
| T2 16:9 «Cartel» | titular dominante + foto recortada | idéntico a las referencias |
| T3 9:16 «Vertical» | imagen arriba a sangre + título + barra + letra abajo | pizarra vertical, stickers, foto recortada |

Detalle en [32](../identidad/32-referencias-16x9.md) y [33](../identidad/33-referencias-9x16.md).

## Matriz de variantes

Combinando tres ejes salen todas las variantes sin inventar estilos nuevos:

| Eje | Opciones |
|---|---|
| **Fondo** | pizarra a sangre (E1) · collage de papeles con panel (E2, E4) |
| **Foto** | sin foto (E1, E2) · recorte directo sobre pizarra (E4) · recorte en polaroid girada (E3) |
| **Layout** | T1 reproductor 16:9 · T2 cartel 16:9 · T3 vertical 9:16 |

El eje de layout no cambia el estilo; el de fondo y foto no cambian la estructura.

## Lo que el usuario puede mover sin romper la identidad

- **Letra:** tipografía, tamaño (0.6–1.6), grosor, color, alineación, interlineado, bloques visibles (1–3) y aire. La región manda: el motor acota el tamaño y omite el bloque que no cabe.
- **Fondo cinematográfico:** en las plantillas Lyrics, dos acentos extraídos de la foto; en modo manual, dos colores, dirección e intensidad. La identidad es el degradado oscuro, no un color concreto.
- **Encuadre:** punto focal y zoom de la foto, guardados por formato (16:9 y 9:16 no se pisan).

## Dónde vive hoy

| Elemento | Dónde |
|---|---|
| Pizarra, collage, borde, textura, adornos | `templates/T1/layers/board.svg` y variantes por plantilla |
| Wordmark | `templates/T1/layers/wordmark.png` |
| Etiqueta `LETRA` | `templates/T1/layers/sticker-letra.svg` |
| Nota instrumental | `templates/T1/layers/note.svg` |
| Rol display | `templates/T1/fonts/Bungee-Regular.ttf` |
| Estilos, paletas, subrayado y corte | `crates/kumbia-render/src/renderer.rs` |

Cada plantilla declara su `skin` en el manifiesto; el renderizador no conoce nombres de archivo ([14](../especificacion/14-contrato-de-plantilla.md)).

## Segunda identidad: Editorial Music

La familia **Editorial Music** no es una variante de la pizarra chicha. Usa superficies planas, panel de fotografía, tipografía **Montserrat**, disco de vinilo y una fila de metadatos; sus tres colores (fondo, apoyo y acento) y sus nueve variaciones viven en [31 · Catálogo](31-catalogo-de-plantillas.md#familia-editorial-music). La familia chicha no se toca.

## Relacionado

- [31 · Catálogo](31-catalogo-de-plantillas.md) — qué plantilla usa qué combinación.
- [14 · Contrato de plantilla](../especificacion/14-contrato-de-plantilla.md) — cómo se declara la piel.
- [21 · Motor](../arquitectura/21-motor-de-render.md) — cómo se aplican estilos y paletas.
- [D-P01](../historial/50-decisiones-de-producto.md#d-p01) y [D-P09](../historial/50-decisiones-de-producto.md#d-p09) — paleta fija y nota.
