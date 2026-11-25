# Identidad visual — "Cartel chicha"

> **Estas cuatro referencias son la ÚNICA fuente de estilo y paleta del canal.**
> Las demás capturas (Oddisee, Clementine, Obscura, S1/S2/S3, Is Love Enough) aportan **posiciones**, no estilo.

## Las cuatro piezas base

| # | Pieza | Composición |
|---|---|---|
| E1 | *Cantando al Amor* | Pizarra negra a sangre, titular a dos líneas inclinadas, stickers `LETRA` / `CIELO GRIS` / `CANTANDO AL AMOR`, barra pintada, controles dibujados. |
| E2 | *Bajo la Luna Sin Parar* | Panel de pizarra con borde lima sobre **collage de papeles rotos**; líneas vecinas en gris manuscrito; `LETRA` como etiqueta rasgada; barra rosa con tiempos. |
| E3 | *Por Ti Lloré* | Titular a la izquierda + **recorte del cantante** (foto sin fondo, borde blanco) dentro de un **marco polaroid blanco girado**; pizarra negra; banda `CIELO GRIS`. |
| E4 | *Cielo Gris* | Igual que E2 pero con el **recorte pegado directo sobre la pizarra** con borde lima; titular en dos colores; `LETRA` en etiqueta pequeña. |

## Paleta

| Rol | Color | Uso |
|---|---|---|
| Fondo | `#141414` pizarra | panel base |
| Magenta | `#E8326E` | acento principal, stickers |
| Lima | `#C6F24B` | bordes, acentos, barras |
| Teal | `#00B3A4` | contornos, estrellas, detalles |
| Naranja | `#FF7A29` | degradados, segundo acento |
| Amarillo | `#F5E663` | stickers, degradado |
| Crema | `#F4EFE2` | relleno de letra |

## Tipografía — **dos roles, no uno**

Esto es la regla crítica: las referencias funcionan porque **cada cartel tiene 2–4 palabras**. Una línea de letra tiene 8–12, y con relleno degradado, contorno y rotación se vuelve ilegible.

- **Rol A — Display (cartel):** rotulada a mano, relleno degradado, contorno grueso, sombra desplazada, rotación por palabra, línea base irregular. Solo para: título del tema, artista, stickers, `LETRA`.
- **Rol B — Letra:** misma familia visual pero **sin degradado y sin rotación**; contorno fino y sombra. Solo la **línea activa** recibe el tratamiento completo del Rol A; las vecinas van en Rol B atenuado.

Esto ya está en E2: las líneas de arriba y abajo están en gris liso, sin efectos. La referencia valida la regla.

## Elementos del sistema

- **Pizarra negra** con textura de tiza y borde pintado a mano (lima, crema o blanco).
- **Collage de papeles** rotos y fluorescentes como marco exterior (E2, E4) o fondo completo.
- **Stickers / etiquetas**: `LETRA`, nombre del artista, título en banda o cinta.
- **Adornos dibujados**: estrellas de 4 puntas, corazones, rayitas, flechas (teal, lima, rosa).
- **Barra de progreso pintada a mano** con tiempos a los extremos (E1, E2).
- **Foto del artista en recorte** (borde blanco grueso) — directa sobre la pizarra (E4) o en polaroid girada (E3).
- **Firma manuscrita** en esquina.

## Layout: qué posición viene de dónde

| Familia | Posiciones tomadas de | Vestido |
|---|---|---|
| T1 16:9 "Reproductor" | artwork izq. + letra der. + barra abajo (Oddisee/Clementine) | pizarra para la letra, stickers para la ficha, barra pintada |
| T2 16:9 "Cartel" | titular dominante + foto recortada (E1–E4) | idéntico a las referencias |
| T3 9:16 "Vertical" | imagen arriba a sangre + título + barra + letra abajo (S2) | pizarra vertical, stickers, foto recortada |

## Wordmark del canal

- **Kumbia Sound**, logotipo blanco sobre negro: letras redondas, trazo irregular tipo pincel, **baseline arqueada** (la palabra sube y baja formando curva).
- Encaja sin retoques con el estilo chicha: ya es un rótulo dibujado a mano.
- Necesita **PNG con transparencia** para poder colocarlo sobre collage o pizarra en blanco y en negro.
- Ubicación: esquina superior izquierda (posición que validó la firma manuscrita de E1) o centro superior en T2.

## Matriz de variantes (mismo estilo, sin diseñar de cero)

Combinando tres ejes salen todas las variantes que necesitas, sin inventar estilos nuevos:

| Eje | Opciones |
|---|---|
| **Fondo** | pizarra a sangre (E1) · collage de papeles con panel (E2, E4) |
| **Foto** | sin foto (E1, E2) · recorte directo sobre pizarra (E4) · recorte en polaroid girada (E3) |
| **Layout** | T1 reproductor 16:9 · T2 cartel 16:9 · T3 vertical 9:16 |

2 × 3 × 3 = 18 combinaciones con una sola identidad. El eje de layout no cambia el estilo; el de fondo y foto no cambian la estructura.

## Implementación actual (2026-11-24)

| Elemento | Dónde vive | Estado |
|---|---|---|
| Pizarra, collage, borde, textura, adornos | `templates/T1/layers/board.svg` | Base; afinar contra referencias |
| Wordmark de esquina y cierre | `templates/T1/layers/wordmark.png` | **Logo oficial** con alfa |
| Etiqueta `LETRA` | `templates/T1/layers/sticker-letra.svg` | Base |
| Nota instrumental | `templates/T1/layers/note.svg` | Base, doble con desplazamiento |
| Rol display | `templates/T1/fonts/Bungee-Regular.ttf` (OFL) | Empaquetada |
| Rol letra | `templates/T1/fonts/Sniglet-ExtraBold.ttf` (OFL) | Empaquetada |
| Degradado, contorno, sombra, baseline irregular | `crates/kumbia-render/src/renderer.rs` | Activo |
| Trazo de pincel bajo la línea activa | generado en `renderer.rs` | Activo; aprobación visual pendiente |

El título, el artista y la ficha todavía no se dibujan: dependen del layout del
paso 5. La selección de assets ya vive en el `skin` del manifiesto de la
plantilla; el renderizador no conoce nombres de archivo.

## Requisitos derivados

- **RF-21** El sistema necesita **dos estilos tipográficos** (display / letra) con la misma familia.
- **RF-22** La ranura de imagen acepta **PNG con transparencia** (recorte del artista) y foto dentro de marco polaroid como variante.
- **RF-23** Paleta fija de plantilla (no derivada del artwork) + acentos con textura de tiza/papel.
- **RF-24** Elementos decorativos (estrellas, corazones, rayitas) como capas reutilizables.
- **RF-25** El wordmark del canal = firma manuscrita (verificar si es "Caligrafía el Amor").
