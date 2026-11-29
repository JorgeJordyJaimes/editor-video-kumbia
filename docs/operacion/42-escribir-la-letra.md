# 42 · Escribir la letra

> Documento de la letra como texto. Responde **cuántos caracteres caben, cómo se parte una línea y cómo revisarla**.
> El contrato del archivo está en [12 · Contrato LRC](../especificacion/12-contrato-lrc.md); la decisión de render, en [21 · Motor](../arquitectura/21-motor-de-render.md).

## La regla

**Una línea, una respiración.** Si no la puedes cantar de un aire, son dos líneas.

El motor ajusta el tamaño para que la línea entre. Más caracteres = letra más chica. La columna mide la mitad del cuadro en horizontal y algo menos en vertical.

| Caracteres | Resultado |
|---|---|
| hasta 24 | tamaño completo, máximo impacto |
| 25–30 | ~15 % más chica, todavía bien |
| 31–40 | hasta 40 % más chica |
| más de 40 | parece subtítulo de noticiero |

En **9:16** sé más estricto: **18–20 caracteres**. La letra compite con la portada y el cuadro es más angosto.

## Qué pasa si la línea no entra

1. El renderer la escala para que quepa.
2. Si para entrar tendría que encogerse **más de un 22 %** (`scale < 0,78`), la parte en **dos renglones** con `split_line`.
3. Los dos renglones llevan el mismo tratamiento y un tamaño casi igual (96 % del original), así que la letra se mantiene grande.
4. El archivo **no se modifica**: el corte es una decisión de render.

Aun así, escribirla ya cortada en KumbiaTag es mejor: cada línea partida lleva su propio tiempo, la sincronización es más fina y el panel «Revisar letra» queda vacío.

## Cómo se parte

Por orden:

1. **Después de un signo** (`, . ? ! … ; :`), si deja las dos mitades equilibradas.
2. **Antes de una conjunción o preposición** (`que`, `y`, `pero`, `para`, `con`, `sin`, `de`, `en`, `a`, `por`).
3. **En el espacio más cercano al centro.**

Restricciones:

- Ninguna mitad por debajo del **30 %** del texto (mínimo 5 caracteres).
- Nunca separar un artículo de su sustantivo, una preposición de su objeto ni un nombre propio.
- La línea debe tener al menos 14 caracteres para que valga la pena partirla.

## Revisar antes de exportar

### En la ventana

**«Revisar letra…»** lista las líneas que pasan del límite —26 caracteres en 16:9, 20 en 9:16— con el corte que aplicará el video y el minuto en que empiezan. Al tocar una fila, el cabezal salta a ese instante y el panel se cierra.

### En la consola

```powershell
cargo run -p kumbia-cli -- lint "fixtures/cancion.mp3" --max 24
```

El comando y el panel usan la misma función (`kumbia_core::lyrics::split_line`), así que el corte que ves es el corte que sale.

## Medición sobre el catálogo

Con los tres audios de prueba (2026-11-27):

| Canción | Líneas largas |
|---|---|
| Recuerdos | 9 de 29 |
| Los obreros | 8 de 30 |
| Perdón amor | 5 de 28 |

Con `--max 24` sube al ~45 % en Los obreros: la regla es más estricta que lo que se venía escribiendo. Es una guía de legibilidad, no una prohibición: el render parte solo lo que no entra.

## Lo que la app no hace

- No edita tiempos ni texto del LRC.
- No inserta `♪` en los silencios: el render decide qué dibujar ([RF-43](../especificacion/10-requerimientos-funcionales.md)).
- No detecta letra automáticamente (fase 4).
- No exporta SRT/ASS.

## Relacionado

- [12 · Contrato LRC](../especificacion/12-contrato-lrc.md) — qué se conserva al leer y escribir.
- [21 · Motor](../arquitectura/21-motor-de-render.md) — el corte automático y el 22 %.
- [40 · Uso](40-uso.md) — el resto del flujo.
- [22 · Previsualización](../arquitectura/22-previsualizacion.md) — el panel «Revisar letra».
