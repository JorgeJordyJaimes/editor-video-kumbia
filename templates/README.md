# Plantillas

Una plantilla es **un manifiesto y un set de capas**, no código. El motor la lee y obedece.

## Estructura

```
T1/
  manifest.json      ← contrato: regiones, parámetros, formato, fuentes
  layers/
    board.svg        pizarra con textura
    collage.svg      marco de papeles (opcional)
    stickers/*.svg   LETRA, banda de artista, adornos
  fonts/
    display.ttf      rotulación de cartel (títulos, stickers)
    lyric.ttf        letra legible a 3 m
```

## Reglas

1. **Regiones normalizadas (0–1).** Nunca píxeles. Por eso T1 (16:9) y T3 (9:16) comparten motor.
2. **`lyric` es obligatoria.** Sin región de letra no hay plantilla válida.
3. **Parámetros cerrados.** Solo lo declarado en `params` se puede cambiar por video. Todo lo demás es identidad.
4. **Solo lectura.** `checksum` permite detectar ediciones: el colaborador no puede desviarse del estilo del canal.
5. **Fuentes empaquetadas.** Nunca del sistema: si la máquina del colaborador tiene otra versión de la fuente, el video cambia.

## Zonas seguras

| Contexto | Valor |
|---|---|
| Televisor | `bottom: 0.06` — el overscan recorta |
| Shorts | `bottom: 0.15`, `right: 0.10` — la interfaz de YouTube tapa |

## Plantillas de la fase 1

| ID | Formato | Regiones |
|---|---|---|
| **T1** | 1920×1080 | artwork, ficha, lyric, progress, wordmark |
| **T3** | 1080×1920 | artwork, title, progress, lyric, wordmark |

## Pendiente

- `T2` (cartel 16:9) — fase 2.
- `RA`, `RB`, `RC` (rockola) — fase 2.
