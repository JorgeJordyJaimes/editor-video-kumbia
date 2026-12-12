# Rockola (fase 2) — plan de implementación

> Spec: [2026-12-11-rockola-fase-2-design.md](../specs/2026-12-11-rockola-fase-2-design.md).
> Etapa 0 (spike) ejecutada y medida: [55 · Spike rockola 0](../../historial/55-spike-rockola-0.md).
> Aprobado por el propietario el 2026-12-11, incluido el fundido cruzado de medios (decisión 12) y el presupuesto propuesto por el spike.

## Orden de esta entrega

La spec (§11) ponía la UI (etapa 3) antes que las plantillas (etapa 4). El
propietario pidió priorizar la plantilla sin letra (R-B) que tiene de
referencia, así que esta entrega es un corte vertical por CLI:

1. **Modelo** (`kumbia-core`): `RockolaProject` con segmentos y cues de foto,
   validación y fusión de letra con offset. Sin tocar el sidecar por canción.
2. **Render** (`kumbia-render`): programación por segmentos/cues en el
   `Renderer` (caché por región, selección por `t`, fundido de medios en los
   bordes) y `render_rockola` en el pipeline con el mismo grafo FFmpeg de un
   audio, con rango `--from`/`--seconds` para extractos A/B.
3. **Plantilla `RB`** (sin letra): manifiesto `layout: rockola_rb`, regiones
   nuevas (`artist_photo`, `name`, `era`, `index`, `mosaic`, `player`),
   fondo fijo; lista con fila activa, mosaico de álbumes únicos en gris salvo
   el activo y barra de reproductor con progreso de la canción actual.
4. **CLI** (`kumbia-cli`): `render-rockola <proyecto.kumbia-rockola.json>`.
5. **Verificación:** pruebas de core y de renderer (bordes de segmento/cue,
   fallback de foto, huecos), fotograma real de un proyecto de prueba
   generado, y `scripts/check.ps1` en verde.

## Fuera de esta entrega

- Editor visual de segmentos/cues en la ventana (siguiente etapa; el archivo
  de proyecto se puede escribir a mano o generar).
- R-A (tres paneles + pasarela) y R-C (vinilo + arco), con su puerta de TV.
- Concatenación de audio en la app, fundidos de cuadro completo y fondos
  derivados de la foto por cue.

## Decisiones de implementación

- `TemplateLayout` gana la variante `RockolaRb`; la validación deja de exigir
  región `lyric` solo para ese layout (es la plantilla sin letra).
- La letra se guarda por segmento con tiempos locales y se fusiona en un
  `LyricDoc` absoluto al construir el plan; ningún archivo se reescribe.
- Activo por tiempo, nunca por estado de UI: segmento = último con
  `start <= t`; durante un hueco manda el anterior sin letra activa. Cue de
  foto = el que contiene `t`; en hueco, el anterior; sin cue, foto de artista
  del segmento y luego su portada.
- El fundido cruza solo la pila de medios (foto de fondo), centrado en el
  borde, 600 ms por defecto vía parámetro `rockola_fade_ms` de la plantilla.
- Cachés al tamaño de región: etapa de foto por cue y por segmento (fallback),
  textos de lista/nombre/época y tiles del mosaico (color y gris por álbum).
