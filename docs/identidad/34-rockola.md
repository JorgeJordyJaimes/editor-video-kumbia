# 34 · Rockola (fase 2)

> Documento de especificación futura. **No está implementada.** Define el alcance de la fase 2 para que el motor y el modelo de datos no se diseñen en contra.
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

### R-B «Artista + índice» — sin letra

- **Izquierda:** foto del artista a sangre, nombre sobrepuesto, formato cuadrado como las portadas de 16:9.
- **Derecha arriba:** listado que se enciende.
- **Derecha abajo:** portada del álbum del tema sonando.
- **Progreso:** por definir; candidatos: bajo la foto, bajo la portada o bajo el listado.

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

- **Progreso en R-B:** es el único tipo sin línea de tiempo definida.
- **Ficha por tipo:** en R-C va arriba del listado; ¿en R-A va bajo el visual, junto al progreso, y en R-B arriba del listado?

## Relacionado

- [10 · Requerimientos](../especificacion/10-requerimientos-funcionales.md) — RF-34 a RF-40.
- [20 · Repositorio](../arquitectura/20-repositorio.md) — por qué es otro plan, no otro motor.
- [04 · Fases](../producto/04-fases-y-estado.md) — cuándo toca.
- [41 · Rendimiento](../operacion/41-rendimiento.md) — el presupuesto que hay que cerrar.
