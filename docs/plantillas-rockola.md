# Rockola — 30 a 45 minutos

> **Estado:** estructura cerrada en **3 tipos**. Pendiente un solo detalle (progreso de R-B) y la colocación de la ficha.
> Fijado: video **continuo**, **estilo chicha más limpio** (modo TV), **10–15 temas**, **zona segura TV ~6%**, **sin espectro de barras**, **sin banner**.

## El banner quedó descartado

Nació como idea para layouts simples. Con los tres tipos definidos **no cabe en ninguno**: en los tres hay ya un índice o un panel que dice qué suena. Meterlo sería repetir información.

- Donde hacía falta un dato, se resuelve con **texto suelto**, no con un módulo gráfico.
- Regla que sobrevive: **cada dato aparece una sola vez por cuadro.**
- La zona segura de TV (~6% inferior) sigue vigente: es del cuadro, no del banner.

## Modelo

- Un solo proyecto, secuencia de unidades (canción = audio + letra + artwork).
- La música encadena sin pausa.
- Los tres tipos son **layouts de render del mismo proyecto** → A/B con el mismo audio y orden.

## Estilo: "modo TV"

Mismo sistema chicha, menos densidad, más escala: pizarra limpia, un acento, letra grande, lectura a 3 m. Regla de densidad: **la letra (o el visual principal) es lo único brillante**; índice y pasarela van atenuados y quietos.

## Excepciones vigentes

1. **El play como gesto de apertura**: anima de pausa a reproducción al inicio y luego queda chico y quieto. No es control.
2. **Blanco y negro como foco**: en tiras y listas de portadas, todas desaturadas y **solo la del tema sonando a color**, con transición animada.

## Los 3 tipos

### R-A "Tres paneles + pasarela" — **con letra**

Fusión de K1 (tornamesa) + K6 (rejilla).

- **Panel 1:** visual grande — *parámetro*: tornamesa / portada / cara del cantante. Si es tornamesa, el vinilo gira y **la etiqueta central es la portada del disco**.
- **Panel 2:** **letra** (línea activa + siguiente, opción B).
- **Panel 3:** listado con la fila activa encendida.
- **Pie:** **pasarela de portadas** a lo ancho, todas en gris salvo la activa.
- **Progreso:** **línea fina debajo del visual del panel 1**, con tiempos.
- **Movimiento de la pasarela:** deriva lenta continua + **ease al centro en cada cambio de tema**. Nunca se detiene del todo, pero se asienta en cada canción.

### R-B "Artista + índice" — sin letra

- **Izquierda:** foto del artista a sangre, nombre sobrepuesto, formato cuadrado como las portadas de 16:9.
- **Derecha arriba:** listado que se enciende.
- **Derecha abajo:** portada del álbum del tema sonando.
- **Progreso:** *por definir* (ver pendientes).

### R-C "Vinilo + arco" — sin letra

- **Vinilo girando** a la izquierda.
- **Arco** recorriendo el borde: **línea de tiempo de todo el video** (no por tema), con **un rombo por canción**. El tramo entre rombos dura lo que dura el tema. Sobre el rombo activo, etiqueta con el tiempo.
- **Listado** a la derecha; la información restante (ficha) **arriba del listado**.
- **Se descarta la barra recta**: el arco es lo que lo hace distinto.

### Descartado

- **R-D "Carrusel" (K3):** duplica la función de R-B, el desplazamiento horizontal continuo marea en TV y es el más caro de construir. Queda como experimento futuro, no como tipo.
- **K5 (Neymar):** su tarjeta "now playing" era un banner encubierto. Se toma la vibra de color pleno, no la estructura.

## Pendientes

- **Progreso en R-B:** es el único tipo sin línea de tiempo definida. Candidatos: bajo la foto del artista / bajo la portada del tema / bajo el listado.
- **Ficha por tipo:** en R-C va arriba del listado. ¿En R-A va bajo el visual (junto al progreso) y en R-B arriba del listado?
