# 55 · Spike rockola 0 — Resultados

> Prueba de la etapa 0 de la fase 2 ([spec de rockola](../superpowers/specs/2026-12-11-rockola-fase-2-design.md), §11). Responde: **¿cuánto cuesta renderizar una rockola completa de 45 min con el motor real, y funciona el cambio de foto/rótulo por timestamp con fundido cruzado?**
> Respuesta: **sí, en 24,7 min en EQ-LAP, sin advertencias.** Equipo de medición: EQ-LAP (`JORDYPORTATIL`, Ryzen 5 7520U). Fecha: 2026-12-11.

## Qué se construyó

`spikes/spike-rockola0` — programa desechable, excluido del workspace y del CI, como el Spike 0. A diferencia de aquel, este usa las APIs públicas del motor real (`renderer_from_look`, `Renderer::compose`):

1. Un maestro sintético de silencio de 2.700 s y dos fotos sólidas (roja/azul), generados con FFmpeg en `%TEMP%\spike-rockola0`.
2. Una letra sintética de **900 cues** (15 segmentos de 3 min × 60 versos), fusionada en un solo documento con tiempos absolutos — el mismo gesto que hará el plan de la rockola al sumar offsets.
3. Dos `Renderer` precargados (foto A con ficha «1974–1979», foto B con «1980–1985») y un bucle propio que compone cada fotograma, cruza ambos con fundido de 600 ms en el borde de los 12:24 y escribe a FFmpeg por stdin (`libx264 medium`, crf 16, igual que el pipeline).

El fundido del spike es de **cuadro completo** por simplicidad del prototipo; la spec (§6) pide fundido solo de la pila de medios en producción.

## Números

| Medición | Valor |
|---|---|
| Salida | 1920×1080 @ 30 fps, 2.700 s |
| Fotogramas | 81.000 |
| Tiempo total | **1.483,7 s (24,7 min)** |
| Velocidad | **54,6 fps** |
| Componer | 1.248,8 s (84 % del total; 15,4 ms/fotograma) |
| Escribir al pipe | 231,9 s (15,6 %; 2,9 ms/fotograma) |
| Resto (flush de x264 y espera) | ~3 s (0,2 %) |
| Preparar los dos renderers | 0,31 s |
| Peso del MP4 | 141,9 MB (colores sólidos: subestima contenido real) |
| Advertencias del renderer | ninguna |

Lecturas:

- **La velocidad no se degrada.** Las lecturas por tramos oscilan entre 53,1 y 54,7 fps del primero al último fotograma: 81.000 fotogramas sin fuga ni crecimiento de memoria que frene el bucle.
- **Componer es el costo, no codificar.** x264 corre en su propio proceso mientras el bucle escribe; al bajar el telón solo quedaban ~3 s de flush. Si hay que acelerar, se ataca `compose` (copia del fondo y rasterizado de la letra por fotograma), no el encoder.
- **Los 900 cues no pesan.** El humo previo de 20 s (7 cues) compuso a 15,9 ms/fotograma; el render completo (900 cues, escaneo lineal de `active_at` por fotograma) a 15,4 ms/fotograma. No hace falta índice ordenado de cues para la v1.
- **El fundido es gratis a esta escala.** Los 18 fotogramas de la ventana componen dos veces y clonan un raster de 8 MB; su costo total queda dentro de la varianza (< 0,5 s).
- **Sincronía al final.** Fotogramas extraídos a los 22:30 y 44:55 muestran el verso que corresponde a ese segundo exacto (tema 8 y tema 15 de la letra sintética), y `ffprobe` declara 81.000 fotogramas y 2.700,000 s. Sin deriva acumulada.

Comparación con el Spike 0 (53): aquel estimó la rockola en ~8,2 min a 165 fps con un dibujo mínimo en `veryfast`. El motor real, con su layout completo, rinde 54,6 fps: unas 3× más lento que la miniatura, y aun así completa una rockola en menos de la mitad de la duración del video.

## Veredicto sobre el fundido

Los fotogramas de verificación (12:23 / 12:24 / 12:25) muestran exactamente lo pedido: foto roja con «1974–1979», mezcla a mitad de ventana, foto azul con «1980–1985». Dos observaciones para producción:

- Al fundir el cuadro completo, la letra se duplica en fantasma durante la ventana. La spec ya lo evita fundiendo **solo la pila de medios** (foto, portada, ficha, rótulo); la letra cambia en el borde con su entrada normal.
- La ficha y el rótulo de época sí se funden como texto (doble exposición breve). A 3 m y 600 ms es el comportamiento buscado; se confirma en la puerta de TV de la etapa 4.

## Lo que este spike NO prueba

1. **Las capas nuevas por fotograma.** Índice, pasarela y arco de R-A/R-B/R-C suman dibujo por fotograma; se miden en sus etapas con el presupuesto de abajo como referencia.
2. **La memoria exacta (RSS).** No se instrumentó; la evidencia es la velocidad plana durante 81.000 fotogramas y dos renderers residentes. La caché de producción (rasters por segmento/cue, al tamaño de su región) se estima en decenas de MB para 15 temas.
3. **EQ-D01.** Se midió en EQ-LAP. El equipo de escritorio debería ser más rápido, pero no se da por probado.
4. **Contenido real.** El audio es silencio y las fotos son colores sólidos: componer y escribir cuestan lo mismo con contenido real (mismos bytes y operaciones), pero x264 puede tardar más con fotos y textura reales. Se re-mide con el maestro real en la etapa 2.

## Consecuencias para el diseño

- **Presupuesto propuesto:** ≤ 40 min en EQ-LAP para una rockola de 45 min ya con las capas de R-A (medido 24,7 min sin ellas; margen ×1,6). Queda como propuesta para el propietario, no como NFR cerrado.
- **Sin índice ordenado de cues** en la v1: el escaneo lineal sobre ~900 cues es despreciable frente al rasterizado (§9 de la spec queda resuelto por medición).
- **Sin reanudación en v1:** el render largo completó estable y el pipeline escribe a temporal con renombre atómico, así que un fallo no destruye un MP4 bueno anterior. Si la etapa 2 renderiza por segmentos, reintentar un segmento será una opción natural; se decide ahí.

## Relacionado

- [Spec de la fase 2](../superpowers/specs/2026-12-11-rockola-fase-2-design.md) — §11, etapa 0.
- [53 · Spike 0](53-spike-0.md) — la prueba que validó el pipeline y dejó esta medición pendiente.
- [41 · Rendimiento](../operacion/41-rendimiento.md) — mediciones y cómo medir.
