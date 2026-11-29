# 53 · Spike 0 — Resultados

> Prueba histórica del paso 0. Responde **¿puede este pipeline acercarse al look chicha, y a qué velocidad exporta?**
> Respuesta: **sí, con margen.** Las cifras son de EQ-D01 y no validan NFR-03; el presupuesto se cierra en [41 · Rendimiento](../operacion/41-rendimiento.md).

## Qué se construyó

`spikes/spike0-pipeline` — programa desechable, excluido del workspace y del CI.

1. Un SVG con el tratamiento de cartel: degradado de cuatro paradas, contorno grueso, sombra desplazada y rotación de −4°.
2. Rasterizado **una sola vez** con `resvg`.
3. Composición por fotograma con `tiny-skia`: fondo, marco lima, capa de texto con desplazamiento de entrada y barra de progreso.
4. Tubería RGBA a FFmpeg por stdin, `libx264 veryfast crf 20` y audio AAC.

Es la arquitectura elegida en miniatura (ver [54 · Alternativas](54-alternativas-evaluadas.md)).

## Números

| Medición | Valor |
|---|---|
| Salida | 1920×1080 @ 30 fps, 60 s |
| Fotogramas | 1.800 |
| Tiempo total | **10,9 s** |
| Velocidad | **165,5 fps** |
| Coste por fotograma | **6,04 ms** |
| Rasterizado de la capa | 21 ms (402 ms la primera vez, por carga de fuentes) |
| Peso | 1,2 MB por minuto |

### Extrapolación

| Escenario | Fotogramas | Tiempo estimado |
|---|---|---|
| Tema de 4 min @ 30 fps | 7.200 | ~45 s |
| Tema de 4 min @ 60 fps | 14.400 | ~90 s |
| Rockola de 45 min @ 30 fps | 81.000 | **~8,2 min** |
| Rockola con margen ×2 | — | ~16 min |

Presupuesto aprobado: **≤30 min**. Se cumple con holgura incluso duplicando por capas adicionales.

## Veredicto sobre el look

**Lo que el pipeline demuestra que puede hacer:**

- Relleno en degradado real, no color plano.
- Contorno grueso por fuera del relleno (`paint-order: stroke` funciona en `resvg`).
- Sombra dura desplazada.
- Rotación del bloque de texto.
- Marco pintado y superposición de capas.

**Lo que falta y no depende del pipeline:**

- La letra **rotulada a mano**: viene de la fuente o del arte trazado, no del motor.
- Textura de tiza, collage y stickers: son assets, no código.
- Ajuste fino de proporciones: grosor de contorno, desplazamiento de sombra, interletraje.

**Conclusión:** el pipeline no es el límite. El límite es el diseño de la tipografía y los assets, que es exactamente donde debe estar.

## Lo que este spike NO prueba

1. **La rockola completa.** 900 líneas, pasarela con 15 portadas y arco: más capas por fotograma, mismo orden de magnitud, pero hay que medirlo en la fase 2.
2. **Memoria.** Un solo proyecto a la vez; no se probó el caché de capas.
3. **La máquina del colaborador.** La extrapolación a 16 min es una estimación, no una medición en el Ryzen 5 2600.
4. **Determinismo entre máquinas.** Faltaba empaquetar fuentes para garantizarlo; hoy está resuelto por defecto, con la excepción `system:` ([D-P17](50-decisiones-de-producto.md#d-p17)).

## Consecuencias para el diseño

- Se confirma el enfoque **P3** (compositor propio → FFmpeg) frente a libass y a la captura de navegador.
- Las fuentes se cargan **una vez** al inicio: la primera carga costó 402 ms, las siguientes 21 ms.
- El rasterizado de capas es despreciable frente al bucle: la caché del diseño es correcta.
- El cuello de botella es la **codificación**, no la composición. Si hace falta más velocidad, se ataca el encoder, no el dibujo.

## Mediciones posteriores en la laptop (EQ-LAP)

No son parte del spike ni validan NFR-03. Sirven para detectar regresiones mientras se desarrolla fuera de EQ-D01. Tabla completa en [41](../operacion/41-rendimiento.md#eq-lap-lenovo-82yu-ryzen-5-7520u).

| Fecha | Cambio | Clip | FPS |
|---|---|---|---|
| 2026-11-24 | Sin piel, fondo plano | 8 s | 52,5 |
| 2026-11-24 | Piel v1, fondo con alfa | 8 s | 35,5 |
| 2026-11-24 | Piel v1 + copia directa del fondo | 8–30 s | 86,9–96,5 |
| 2026-11-24 | Paso 4 final con logo oficial | 30 s | 105,4 |

Lectura: el fondo opaco debe copiarse con `memcpy` (`Raster::copy_from`), no componerse con alfa.

## Relacionado

- [54 · Alternativas](54-alternativas-evaluadas.md) — qué se comparó y por qué se eligió P3.
- [41 · Rendimiento](../operacion/41-rendimiento.md) — el resto de las mediciones.
- [04 · Fases](../producto/04-fases-y-estado.md) — dónde encaja el paso 0.
