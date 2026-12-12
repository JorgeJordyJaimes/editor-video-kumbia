# 34 · Rockola (fase 2)

> **R-B implementada** (modelo rockola, renderer, plantilla `RB`, comando `render-rockola` y editor en la ventana, pestaña «Rockola»); R-A/R-C quedan pendientes. Diseño aprobado en [la spec de fase 2](../superpowers/specs/2026-12-11-rockola-fase-2-design.md); medición previa en [55 · Spike rockola 0](../historial/55-spike-rockola-0.md).
> Requisitos: RF-34 a RF-40 en [10](../especificacion/10-requerimientos-funcionales.md). La fase está en [04](../producto/04-fases-y-estado.md).

## Modelo

- **Un solo proyecto**, secuencia de unidades (canción = audio + letra + artwork).
- La música encadena sin pausa.
- Los tres tipos son **layouts de render del mismo proyecto**, para A/B con el mismo audio y orden.
- **Sin banner**: el índice o el panel ya dicen qué suena ([D-P02](../historial/50-decisiones-de-producto.md#d-p02)).
- 10–15 temas; 30–45 min; 16:9; 30 fps obligatorio.
- **T1 es R-A sin índice ni pasarela.** Es el mismo motor con dos presets: agregar la rockola no duplica el layout ni el código de letra.

## Estilo: «modo TV»

Mismo sistema chicha, menos densidad, más escala: pizarra limpia, un acento, letra grande, lectura a 3 m. Regla de densidad: **la letra (o el visual principal) es lo único brillante**; índice y pasarela van atenuados y quietos.

Excepciones vigentes:

1. **El play como gesto de apertura:** anima de pausa a reproducción al inicio y luego queda chico y quieto. No es un control.
2. **Blanco y negro como foco:** en tiras y listas de portadas, todas desaturadas y **solo la del tema sonando a color**, con transición.

## Los tres tipos

### R-A «Tres paneles + pasarela» — con letra

Fusión de las referencias de tornamesa y rejilla.

- **Panel 1:** visual grande — *parámetro*: tornamesa / portada / cara del cantante. Si es tornamesa, el vinilo gira y **la etiqueta central es la portada del disco**.
- **Panel 2:** **letra** (activa + siguiente).
- **Panel 3:** listado con la fila activa encendida.
- **Pie:** **pasarela de portadas** a lo ancho, todas en gris salvo la activa.
- **Progreso:** línea fina debajo del visual del panel 1, con tiempos.
- **Movimiento de la pasarela:** deriva lenta continua + **ease al centro en cada cambio de tema**. Nunca se detiene del todo, pero se asienta en cada canción.

### R-B «Artista + índice» — sin letra (implementada)

- **Fondo:** foto del artista a sangre ocupando todo el cuadro sobre el reproductor. La foto cambia por **épocas** (cues con inicio/fin y texto de etapa, p. ej. «1974–1979» bajo el nombre grande); sin cue manda la foto del artista del segmento y luego su portada.
- **Nombre:** artista del segmento activo, grande sobre la foto; el texto de época va debajo, chico y en blanco, cuando el cue lo tiene. Esta plantilla calca su referencia: fondo liso/foto a sangre, tipografía limpia y acentos blancos, sin el tablero collage chicha.
- **Derecha arriba:** listado de canciones (título, artista chico y duración por fila) con la fila activa encendida.
- **Derecha abajo:** mosaico en cuadrícula con **todos los álbumes únicos** de la rockola, en gris salvo el del tema que suena, a color con borde de acento (si varias canciones son del mismo álbum, su portada permanece encendida). Esta es la decisión del propietario sobre la referencia; sustituye a la portada única que preveía esta sección.
- **Reproductor inferior:** barra como en la referencia, con el progreso de la **canción actual** (tiempos del segmento y línea que se reinicia en cada tema).
- **Transiciones:** fundido cruzado de medios (foto, nombre, época y tema del reproductor) de 600 ms por defecto en cada borde de segmento o de época; el índice y el mosaico cambian justo en el borde.

### R-C «Vinilo + arco» — sin letra

- **Vinilo girando** a la izquierda.
- **Arco** recorriendo el borde: **línea de tiempo de todo el video** (no por tema), con **un rombo por canción**. El tramo entre rombos dura lo que dura el tema. Sobre el rombo activo, etiqueta con el tiempo.
- **Listado** a la derecha; la ficha, arriba del listado.
- **Se descarta la barra recta:** el arco es lo que lo hace distinto.

## Descartado

- **R-D «Carrusel»:** duplica la función de R-B, el desplazamiento horizontal continuo marea en TV y es el más caro de construir. Queda como experimento futuro, no como tipo.
- **Banner permanente:** no cabe en ninguno de los tres; sería repetir información.
- **Espectro de barras:** descartado en rockola ([D-P16](../historial/50-decisiones-de-producto.md#d-p16)).

## Lo que la fase 2 necesita del motor

- Un `PieceKind::Rockola` y un plan que reutilice `core`, `paint` y `render`.
- Índice, pasarela y arco como capas nuevas, con región propia.
- Caché de portadas y de ondas (NFR-05), hoy inexistente.
- Render múltiple para A/B de los tres layouts.
- Medición en EQ-D01/EQ-LAP como referencia (EQ-C01 y NFR-03 descartados el 2026-12-10, D-P18).

## Pendientes de diseño

- **Ficha por tipo:** en R-C va arriba del listado; ¿en R-A va bajo el visual, junto al progreso? (En R-B no hay ficha de tema: manda el índice.)
- **R-A y R-C:** la pasarela de R-A (con su prototipo en TV) y el arco de R-C siguen pendientes; el editor de la ventana ya permite crear/editar el proyecto rockola de R-B. Ver la spec §8 y §11.

## Relacionado

- [10 · Requerimientos](../especificacion/10-requerimientos-funcionales.md) — RF-34 a RF-40.
- [20 · Repositorio](../arquitectura/20-repositorio.md) — por qué es otro plan, no otro motor.
- [04 · Fases](../producto/04-fases-y-estado.md) — cuándo toca.
- [41 · Rendimiento](../operacion/41-rendimiento.md) — el presupuesto que hay que cerrar.
