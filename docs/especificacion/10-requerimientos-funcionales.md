# 10 · Requerimientos funcionales

> **Documento canónico de los `RF-*`.** Ninguna otra página define requerimientos funcionales: los cita.
> La columna **Estado** es la decisión de producto (`confirmado`, `propuesto`, `principio`), **no** si está implementado. La implementación se sigue en [04 · Fases y estado](../producto/04-fases-y-estado.md).
> La columna **Fase** indica cuándo toca construirlo (1 = actual, 2 = rockola, 3 = mix, 4 = detección automática).

## 1. Proyecto y formatos

| ID | Requerimiento | Fase | Estado |
|---|---|---|---|
| RF-01 | Proyecto por pieza, con cuatro tipos: tema con letra, short, rockola y mix de DJ. | 1–3 | confirmado |
| RF-02 | Presets 16:9 y 9:16 desde el mismo proyecto, sin rearmarlo. | 1 | confirmado |
| RF-03 | Selección manual de fragmento para 9:16: marcar entrada y salida y ver el Short al instante, sin render. En 16:9 el video se exporta completo y los campos no se muestran. | 1 | confirmado |
| RF-04 | Una rockola es **un proyecto** con **tres layouts de render** (R-A, R-B, R-C), para A/B con el mismo audio y orden. | 2 | confirmado |

> RF-03 se implementó con los campos numéricos *Desde* / *Hasta*, no marcando sobre la onda. La previsualización responde al instante; el gesto sobre la onda sigue pendiente.

## 2. Letra sincronizada

| ID | Requerimiento | Fase | Estado |
|---|---|---|---|
| RF-05 | Modelo interno único de timing, con tres entradas: importar de tags, editar a mano y detectar automáticamente (esta última). | 1 / 4 | confirmado |
| RF-06 | Contrato LRC con KumbiaTag: el texto es la fuente de verdad; `SYLT` solo copia. | 1 | confirmado |
| RF-07 | Escritura en el campo estándar (`USLT` / `LYRICS` / `©lyr`); nunca borrar líneas en blanco ni inventar timestamps. | 1 / 4 | confirmado |
| RF-08 | Lectura tolerante: `[mm:ss.xx]`, `[mm:ss,xx]`, `[mm:ss:xx]`, `[mm:ss]`, `[hh:mm:ss.xx]`. | 1 | confirmado |
| RF-09 | Línea en blanco = corte de estrofa; verso sin corchete = sin tiempo (nunca se activa). | 1 | confirmado |
| RF-10 | Regla de activación idéntica a KumbiaTag: última marca ≤ `t + 150 ms`, para que el preview no mienta. | 1 | confirmado |
| RF-11 | Stack de letra: **activa + siguiente atenuada** (~50 %). Sin bloque de cinco líneas. | 1 | confirmado |
| RF-12 | Entrada de línea: **fundido + desplazamiento ~200 ms**; la anterior sube y se atenúa. Fijo, no parámetro. | 1 | confirmado |
| RF-13 | **Dos roles tipográficos**: display (título, artista, stickers) y letra (sin degradado ni rotación). Solo la línea activa lleva el tratamiento completo. | 1 | confirmado |
| RF-14 | Exportar el timing editado de vuelta al archivo o a la app de metadatos, sin pérdida. | 4 | confirmado |
| RF-44 | **Editor de letra manual:** si el audio no trae tag, pegar o cargar la letra, que se convierte en líneas por renglón mientras se escribe; marcar inicios o finales mientras suena, con botón grande de final que avanza y botones de fila que no avanzan; **Cerrar huecos** deriva inicios desde los finales con vista previa y un solo paso de deshacer, pero exige que la primera línea tenga inicio y final marcados; reproducir/pausar, retroceder, controlar volumen, dividir/unir/organizar líneas, ajustar/deshacer tiempos, cambiar entre letra del tag y manual, y exportar el LRC. Los cambios quedan provisionales hasta pulsar **Guardar**; cerrar con cambios pregunta si guardarlos o descartarlos. El guardado se bloquea si queda un final sin inicio. Se guarda en el sidecar. | 1 | confirmado |
| RF-45 | **Fin por línea:** cada verso puede tener fin manual; si falta, se calcula como el inicio siguiente menos un margen corto. El barrido termina en ese fin y no sigue coloreando durante una pausa instrumental. | 1 | confirmado |
| RF-46 | **Metadatos en el audio:** guardar LRC estándar y el JSON de tiempos (incluidos fines) en los tags del archivo, con confirmación y copia de respaldo; también borrar todos los tiempos de la letra activa y, si los tiene, del audio, conservando el texto y los encabezados, con confirmación y respaldo. Si el formato no lo admite, se informa y el sidecar sigue siendo la fuente. | 1 | confirmado |
| RF-47 | **Familia Editorial:** dos composiciones (16:9 y 9:16) con panel de foto, tres colores (fondo, apoyo y acento), nueve variaciones, artista opcional, disco reemplazable, metadatos en fila, letra central y reproductor al pie. Reutiliza el motor, la sincronización y los controles de foto; el encuadre es independiente por formato. | 1 | confirmado |

> RF-05 y RF-07 describen la capacidad completa del sistema. La app **importa y lee** tags, crea una letra manual en el sidecar y, desde RF-46, puede escribirla en el audio solo con confirmación explícita y respaldo. El detalle está en [12 · Contrato LRC](../especificacion/12-contrato-lrc.md).

## 3. Ficha y marca

| ID | Requerimiento | Fase | Estado |
|---|---|---|---|
| RF-15 | Ficha: artista, título, álbum/LP, sello y año. **Fuera:** contador de estrofas, timestamps, nº de catálogo y BPM visible (el BPM del tag sigue gobernando el latido de la nota). | 1 | confirmado |
| RF-16 | Ficha leída de los tags, con **edición manual** de respaldo. | 1 | confirmado |
| RF-17 | **Tolerancia a datos faltantes:** el campo ausente se omite y el layout se reacomoda. Nunca «Año: —». | 1 | confirmado |
| RF-18 | **Wordmark Kumbia Sound** en todos los videos, con posición ajustable. Requiere PNG con transparencia. | 1 | confirmado |

## 4. Identidad visual y plantillas

| ID | Requerimiento | Fase | Estado |
|---|---|---|---|
| RF-19 | Paleta chicha fija: pizarra, magenta, lima, teal, naranja, amarillo y crema. | 1 | confirmado |
| RF-20 | Pizarra con textura de tiza y borde pintado; collage de papeles como marco alternativo. | 1 | confirmado |
| RF-21 | Stickers y etiquetas para la ficha (`LETRA`, artista, tema). | 1 | confirmado |
| RF-22 | Adornos dibujados (estrellas, corazones, rayitas) como capas reutilizables. | 1 | confirmado |
| RF-23 | Ranura de imagen variable: portada, cantante o grupo; acepta **PNG con alfa** (recorte) y variante polaroid. | 1 | confirmado |
| RF-24 | **Familias:** T1 (16:9 reproductor), T2 (16:9 cartel), T3 (9:16 vertical) y R-A/B/C (rockola). | 1–2 | confirmado |
| RF-25 | Parámetros curados: ficha, formato, tipografía (familia, tamaño, grosor, color, alineación y bloques), estilo de letra, resaltado, paleta, fondo (automático, presets o manual con dirección e intensidad), fondo editorial (tres colores y nueve variaciones), subrayado, texto sobre la foto con posición horizontal/vertical en todas las plantillas con portada y posición en bloque de ficha y pista (título, artista y metadatos; la línea de tiempo solo cambia de tamaño); encuadre y zoom de portada por formato donde la plantilla lo permite. La composición y la salida (ficha, colores, posición de letra, tamaños, cierre, recorte y fps) se guardan por formato; canción, letra, metadatos, tipografía y archivos elegidos son compartidos. | 1 | confirmado |
| RF-26 | Regla de selección: 9:16 → T3; 16:9 → T1; override manual por canción; rockola → una plantilla para todos por defecto. | 1–2 | confirmado |
| RF-27 | **Blanco y negro como foco:** tiras y listas de portadas desaturadas salvo la del tema sonando, con transición. | 2 | confirmado |
| RF-28 | **Play como gesto de apertura:** pausa → reproducción al inicio, luego chico y quieto. No es un control. | 2 | confirmado |

> La lista de parámetros creció respecto del borrador original: ver [14 · Contrato de plantilla](../especificacion/14-contrato-de-plantilla.md) y [31 · Catálogo](../identidad/31-catalogo-de-plantillas.md).

## 5. Barra, tiempos y audio visual

| ID | Requerimiento | Fase | Estado |
|---|---|---|---|
| RF-29 | Barra inferior permanente en 16:9 y 9:16: onda, indicador de progreso, `actual / total` y título. Sin controles. | 1 | confirmado |
| RF-30 | Onda **animada**: la silueta completa del tema se recorre con el indicador y el contador corre. | 1 | confirmado |
| RF-31 | **Espectro de barras:** opcional en formatos cortos, **descartado en rockola**. | 1 | confirmado |
| RF-32 | Progreso **anclado al visual principal**: bajo el panel 1 en R-A, bajo el artista en R-B, arco en R-C. | 2 | propuesto |
| RF-33 | Zona segura de TV ~6 % inferior; zona segura de Shorts ~15 % inferior y ~10 % derecha. | 1 | confirmado |
| RF-42 | **Pasajes sin letra**, deducidos de los datos (nunca escritos al LRC): hueco normal → nada; hueco largo → **nota que late al BPM**; cola final → nota y, en los últimos 8 s, **wordmark grande al centro**. | 1 | confirmado |
| RF-43 | **Las decisiones de presentación no contaminan el archivo.** El LRC dice qué se canta y cuándo; el render decide qué se dibuja en los silencios. | 1 | principio |

La definición exacta de «hueco largo», la duración estimada de un verso y el orden de capas están en [21 · Motor de render](../arquitectura/21-motor-de-render.md).

> RF-31 está confirmado como opción, pero **el espectro no está implementado** en la fase 1: la barra con onda es la única visualización de audio.

## 6. Rockola

| ID | Requerimiento | Fase | Estado |
|---|---|---|---|
| RF-34 | Video continuo, secuencia de unidades, 10–15 temas. | 2 | confirmado |
| RF-35 | **Sin banner** en ningún tipo: el índice o el panel ya informan. | 2 | confirmado |
| RF-36 | R-A: tres paneles (visual / letra / índice) + **pasarela** de portadas al pie. | 2 | confirmado |
| RF-37 | Pasarela: deriva lenta continua + ease al centro en cada cambio de tema. | 2 | confirmado |
| RF-38 | R-B: foto del artista a sangre + nombre sobrepuesto + índice arriba + mosaico de álbumes únicos abajo a la derecha (gris salvo el activo) + reproductor inferior con progreso de la canción actual. | 2 | confirmado |
| RF-39 | R-C: vinilo girando + **arco de duración total** con un rombo por tema y etiqueta de tiempo en el activo. | 2 | confirmado |
| RF-40 | Índice: fila activa encendida; títulos en una línea con elipsis; sin scroll; 15 como techo. | 2 | confirmado |
| RF-45 | **Cues de foto por época:** imagen del cantante y texto de etapa con inicio/fin propios sobre el audio maestro, independientes de los límites de las canciones; con fundido cruzado de medios en cada borde (segmento o época). | 2 | confirmado |

## 7. Mix de DJ

| ID | Requerimiento | Fase | Estado |
|---|---|---|---|
| RF-41 | Dos ángulos sincronizados al audio continuo, cambio de ángulo sobre el timeline, onda simple. Sin letra. Edición básica. | 3 | confirmado |

## Fuera de alcance (decidido)

| Idea descartada | Por qué | Decisión |
|---|---|---|
| Paleta derivada del color de la portada | La identidad es fija; el color del artwork no manda | [D-P01](../historial/50-decisiones-de-producto.md#d-p01) |
| Banner permanente | Repetiría lo que ya dice el índice o el panel | [D-P02](../historial/50-decisiones-de-producto.md#d-p02) |
| Exportar SRT/ASS | Es render de letra, no subtitulado | [D-P02](../historial/50-decisiones-de-producto.md#d-p02) |
| Espectro en rockola | Ruido a 3 m; la letra o el visual ya son el foco | [D-P16](../historial/50-decisiones-de-producto.md#d-p16) |
| Shorts como cartel (T2) | Las referencias muestran que el reproductor vertical funciona | [D-P03](../historial/50-decisiones-de-producto.md#d-p03) |
| Blanco y negro como estilo | El canal es color; se usa solo como foco en listas | [D-P11](../historial/50-decisiones-de-producto.md#d-p11) |

## Cómo se conectan las referencias visuales

Las capturas de [32](../identidad/32-referencias-16x9.md) y [33](../identidad/33-referencias-9x16.md) **no crean requerimientos nuevos**. Sus reglas se resuelven con los RF de esta página y se detallan en la identidad:

- barra con onda y tiempos → RF-29 y RF-30;
- stack activa + siguiente y entrada → RF-11 y RF-12;
- dos roles tipográficos → RF-13;
- wordmark → RF-18;
- letra dentro de su panel, nunca sobre el artwork → [D-P04](../historial/50-decisiones-de-producto.md#d-p04);
- zonas seguras → RF-33.

## Relacionado

- [11 · No funcionales](11-requerimientos-no-funcionales.md) — el otro bloque normativo.
- [12 · Contrato LRC](12-contrato-lrc.md) — el detalle de RF-05 a RF-10.
- [30 · Estilo](../identidad/30-estilo-chicha.md) — el detalle de RF-19 a RF-23.
- [50 · Decisiones de producto](../historial/50-decisiones-de-producto.md) — por qué se descartó lo descartado.
