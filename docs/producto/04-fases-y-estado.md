# 04 · Fases y estado

> Documento de estado. Responde **qué está hecho, qué falta y qué viene**.
> El relato cronológico está en [52 · Cronología](../historial/52-cronologia.md); lo que se sabe roto, en [05 · Deuda técnica](05-deuda-tecnica.md).

## Alcance de la fase 1

**Dos familias de pieza, un mismo modelo de contenido:**

- **Tema 16:9** (T1 y sus variantes).
- **Short 9:16** (T3 y sus variantes).

No entran en la fase 1: rockola, mix multicámara, detección automática de letra, escritura de tags ni 4K. Ver [54 · Alternativas evaluadas](../historial/54-alternativas-evaluadas.md) para el alcance decidido y [10 · Requerimientos](../especificacion/10-requerimientos-funcionales.md) para el detalle.

La **letra manual** (RF-44) se incorporó después del cierre de la fase: resuelve audios sin tag y se guarda en el sidecar, sin escribir en el audio.

## Pasos de la fase 1

| Paso | Entregable | Estado |
|---|---|---|
| 0 · Spike | pipeline SVG → resvg → tiny-skia → FFmpeg medido | ✅ hecho ([53 · Spike 0](../historial/53-spike-0.md)) |
| 1 · Núcleo | proyecto, LRC con parcheo, tags, activación | ✅ hecho |
| 2 · Un fotograma | MP4 de 10 s con una línea | ✅ hecho |
| 2.5 · Visor mínimo | ventana Tauri que abre audio y exporta | ✅ hecho |
| 3 · Motor de letra | activa + vecinas, huecos, cola, nota | ✅ hecho |
| 4 · Piel chicha | pizarra, collage, tipografía, logo | ✅ hecho |
| 5 · Layout T1 | ficha, portada, onda, barra | ✅ hecho |
| 6 · Proyecto y preview | autoguardado, reproducción, exportación | ✅ hecho |
| 7 · T3 vertical | regiones 9:16, título, zona segura | ✅ hecho |
| 8 · Cierre | instalador NSIS, errores, guía | ✅ hecho en código |
| 8 · Aceptación | probar en EQ-L01 | ⏳ **pendiente** |

El criterio de cierre de la fase —**dos videos publicables, renderizados en EQ-D01/EQ-L01, con el mismo resultado visual**— todavía no se cumple: falta la aceptación humana y la prueba en EQ-L01. (EQ-C01 se descartó como equipo objetivo el 2026-12-10, [D-P18](../historial/50-decisiones-de-producto.md#d-p18).)

## Lo que queda abierto en la fase 1

1. **Aprobación visual en televisor.** La legibilidad ya se midió (124 px de emé en la línea activa); falta la mirada a 3 m.
2. **Instalar y probar en EQ-L01.** Requiere acceso a esa máquina.
3. **Decisión de composición vertical:** varias plantillas 9:16 dejan la mitad inferior vacía porque la letra se ancla arriba. Es criterio de diseño, no código (ver [05 · Deuda](05-deuda-tecnica.md)).

## Después de la fase 1

| Fase | Qué agrega | Qué no cambia |
|---|---|---|
| 2 | Rockola: **R-B implementada por CLI** (modelo, renderer, plantilla y `render-rockola`; spike medido en [55](../historial/55-spike-rockola-0.md)). Pendiente: editor en la ventana, R-A/R-C, pasarela y arco | el motor: es otro plan ([34 · Rockola](../identidad/34-rockola.md)) |
| 3 | Mix multicámara | aparece `video` como fuente, no como excepción |
| 4 | Detección automática de letra | entra como otra fuente de `LyricDoc` |

Si una fase obliga a reescribir `core`, la fase anterior se diseñó mal (ver [20 · Repositorio](../arquitectura/20-repositorio.md)).

## Esfuerzo estimado de la fase 1

| Tramo | Días de trabajo enfocado |
|---|---|
| Pasos 0–3 (motor sin estilo) | 9–12 |
| Paso 2.5 (visor mínimo) | 1–2 |
| Paso 4 (piel chicha) | 5–8 |
| Pasos 5–8 (layout, UI, vertical, cierre) | 16–21 |
| **Total** | **31–43** |

Es una estimación de orden de magnitud, no un compromiso. La incógnita es la piel: el resto es ingeniería previsible; el diseño no obedece al reloj.

## Relacionado

- [52 · Cronología](../historial/52-cronologia.md) — qué se hizo cada día.
- [05 · Deuda técnica](05-deuda-tecnica.md) — lo que queda flojo.
- [41 · Rendimiento](../operacion/41-rendimiento.md) — evidencia de las mediciones.
- [11 · No funcionales](../especificacion/11-requerimientos-no-funcionales.md) — qué falta certificar.
