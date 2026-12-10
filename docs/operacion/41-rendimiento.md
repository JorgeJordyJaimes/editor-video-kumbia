# 41 · Rendimiento

> Documento de mediciones. Responde **cuánto tarda, en qué equipo y qué se puede concluir**.
> El presupuesto histórico era NFR-03 en [11](../especificacion/11-requerimientos-no-funcionales.md), **descartado el 2026-12-10** ([D-P18](../historial/50-decisiones-de-producto.md#d-p18)): hoy este documento es la referencia de cifras vigente sin carácter normativo de aceptación. La prueba que validó el pipeline está en [53 · Spike 0](../historial/53-spike-0.md).

## Regla de lectura

**No se comparan fps entre equipos.** Cada cifra vale para la máquina donde se tomó. Un número de la laptop de desarrollo es una **cota inferior**, no una validación de NFR-03.

| Equipo | CPU | RAM | Papel |
|---|---|---|---|
| **EQ-D01** | Ryzen 5 5600X | 32 GB | referencia de escritorio |
| **EQ-L01** | Ryzen 5 7520U | ~13,8 GB | laptop: previsualiza y renderiza piezas cortas |
| **EQ-C01** | Ryzen 5 2600 | 12 GB | **descartado el 2026-12-10 (D-P18)**; no es equipo objetivo ni se mide |
| **EQ-LAP** | Ryzen 5 7520U (Lenovo 82YU) | ~13,8 GB | equipo de desarrollo; cota inferior |

## Spike 0 — EQ-D01

Prueba desechable: SVG con degradado, contorno, sombra y rotación; resvg una vez; tiny-skia por fotograma; rawvideo a FFmpeg.

| Medición | Valor |
|---|---|
| Salida | 1920×1080 @ 30 fps, 60 s |
| Fotogramas | 1.800 |
| Tiempo total | **10,9 s** |
| Velocidad | **165,5 fps** |
| Coste por fotograma | **6,04 ms** |
| Peso | 1,2 MB por minuto |

Extrapolación: un tema de 4 min a 30 fps ≈ 45 s; a 60 fps ≈ 90 s; una rockola de 45 min (81.000 fotogramas) ≈ 8,2 min, con margen ×2 ≈ 16 min. Detalle en [53](../historial/53-spike-0.md).

## Fase 1 — mediciones reales

### EQ-D01 (Ryzen 5 5600X, RTX 3070)

| Escenario | FPS | Extrapolación 45 min |
|---|---|---|
| 16:9 1080p, piel final | 111–140 | ~10–12 min |
| 9:16 1080×1920 | 95 | ~14 min |
| Preview 800×450 | 473 | — |
| Clips cortos de control (3–5 s) | 93–125 | — |

Los clips cortos incluyen el arranque de FFmpeg; para comparar, usar clips de 30 s o más.

### EQ-LAP (Lenovo 82YU, Ryzen 5 7520U)

| Cambio | Clip | FPS |
|---|---|---|
| Sin piel, fondo plano | 8 s | 52,5 |
| Piel v1, fondo compuesto con alfa | 8 s | 35,5 |
| Piel v1 + copia directa del fondo (`Raster::copy_from`) | 8–30 s | 86,9–96,5 |
| Paso 4 final, logo oficial | 30 s | 105,4 |
| Paso 2.5, ventana mínima | 8 s | 139 |
| Vertical 9:16 | — | 95 |
| Preview vertical 450×800 | — | 275 |

Lectura: el fondo opaco se copia con `memcpy`, no se compone con alfa. Fue la mejora de rendimiento más grande del proyecto.

## El cuello de botella

Se atribuye a la **codificación**, no a la composición: una vez que el fondo se copia y las capas se cachean, el bucle de dibujo sobra y x264 marcaría el ritmo. Matiz de la auditoría: esa atribución no está instrumentada (compose, espera del pipe y encode no se miden por separado) y el bucle incluye trabajo por fotograma además de blits (línea temporal, barrido, progreso), así que «x264 manda» es una hipótesis razonable, no una medición. Si algún día hace falta más velocidad, primero se instrumenta cada tramo; después se ataca el que pese.

**Medición por tramos (2026-12-10, EQ-LAP, T1_POLAROID 1080p30, 6 s):** el pipeline ahora acumula `compose_ms` y `write_ms` separados y la CLI los imprime. De 1,9 s totales: **componer ~1,62 s (85 %), pipe ~0,17 s, encode/espera ~0,14 s** — en esta ruta manda componer, no x264. Se probó un productor en hilo aparte con canal acotado y midió peor (2,3 s): x264 ya paraleliza el encode y el hilo extra compite por cores, además de clonar cada raster (~8 MB). El bucle queda serial ([D-P12](../historial/50-decisiones-de-producto.md#d-p12) se mantiene, ahora con datos). Tras precomputar la mediana de intervalos, cachear el corte del barrido en la propia línea, decodificar la portada una sola vez para todas las capas y acotar la caché de líneas con LRU (128 MiB), la misma medición da 95,5 fps (componer 1,59 s). La onda de la sesión se reutiliza en la exportación de la ventana; la CLI la sigue analizando por render.

- RGBA a 1080p son ~8,3 MB por fotograma (~250 MB/s a 30 fps); la tubería por stdin lo soporta.
- **No se paralelizó** el render (medido, ver arriba): un hilo rinde por encima del presupuesto en los equipos medidos y añadir un anillo de buffers sería complejidad sin problema que resolver ([D-P12](../historial/50-decisiones-de-producto.md#d-p12)).

## Cómo se mide hoy

```powershell
cargo run --release -p kumbia-cli -- render "fixtures/cancion.mp3" --from 30 --seconds 30 --out out/medicion.mp4
ffprobe -v error -show_entries format=duration -of csv=p=0 out/medicion.mp4
```

El CLI imprime «listo: N fotogramas en X s (Y fps)». Reglas:

1. **Siempre `--release`.** En debug, `resvg` y `tiny-skia` son ~100× más lentos.
2. Usar un clip de **30 s o más**; los de 3 s miden el arranque de FFmpeg.
3. Anotar equipo, resolución, plantilla y versión del commit.
4. Comparar solo contra otra medición del mismo equipo.

## Lo que no se puede concluir

- **NFR-03 fue descartado el 2026-12-10 (D-P18)** y ya no se persigue su cierre; la rockola no existe y EQ-C01 no es equipo objetivo.
- Las cifras de 45 min son extrapolaciones de un render de 1080p, no de una secuencia de 15 temas con portadas, índice y pasarela.
- La memoria no se midió (NFR-07); el pico con portadas grandes y caché de líneas no está instrumentado.

## Relacionado

- [11 · No funcionales](../especificacion/11-requerimientos-no-funcionales.md) — el presupuesto.
- [53 · Spike 0](../historial/53-spike-0.md) — la prueba original.
- [05 · Deuda](../producto/05-deuda-tecnica.md) - lo que sigue abierto.
- [40 · Uso](40-uso.md) — tiempos en lenguaje llano.
