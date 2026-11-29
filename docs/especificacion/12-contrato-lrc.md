# 12 · Contrato LRC

> **Documento canónico del contrato con KumbiaTag.** Define qué se acepta al leer, qué se conserva al escribir y cómo se decide la línea activa. Ninguna otra página redefine estas reglas.
> Requisitos que lo originan: [RF-05 a RF-10](./10-requerimientos-funcionales.md). Implementación: `crates/kumbia-core/src/lrc.rs` y `lyrics.rs`.

## Por qué es el contrato más delicado

La letra es el único dato del usuario que la app **no puede regenerar**. Si el parser pierde una línea, no hay forma de recuperarla del audio. Por eso hay dos garantías, en este orden:

1. **Lectura tolerante:** todo lo que KumbiaTag produce se entiende.
2. **Escritura sin pérdida:** abrir y guardar sin tocar nada devuelve **exactamente el mismo texto**, byte a byte.

La segunda es la que manda. Re-serializar desde cero cambiaría `[00:12,45]` por `[00:12.45]`, `[00:12]` por `[00:12.00]` y borraría espacios puestos a mano. Por eso se **parchea** el texto original, no se reconstruye.

## Qué se acepta al leer

| Forma | Ejemplo | Resultado |
|---|---|---|
| Minutos:segundos con centésimas | `[00:12.45]` | 12 450 ms |
| Con coma decimal | `[00:12,45]` | 12 450 ms |
| Tres partes sin fracción | `[00:12:45]` | 12 450 ms (mm:ss:cc) |
| Solo minutos:segundos | `[00:12]` | 12 000 ms |
| Horas:minutos:segundos | `[01:00:12.45]` | 3 612 450 ms |
| Varias marcas en una línea | `[00:12.45][00:20.00] Coro` | **dos versos**, uno por marca |
| Línea en blanco | — | corte de estrofa |
| Verso sin corchete | `Sin tiempo` | verso sin tiempo; nunca se activa |
| Instrumental | `[00:14.00] ♪` | `CueKind::Instrumental`; no se canta como texto |
| Encabezados estándar | `[ar:]`, `[ti:]`, `[al:]`, `[au:]`, `[by:]`, `[length:]`, `[offset:]` | se descartan del modelo y se conservan en el original |
| Etiqueta de estrofa | `[Estribillo]`, `[Verse 1: Intro]` | se aparta; no se canta ni se come la línea siguiente |
| BOM UTF-8 | `\u{FEFF}[00:12.45] …` | se salta al extraer marcas; una línea sin cambios se copia con su BOM |

La ambigüedad de `[mm:ss:xx]` frente a `[hh:mm:ss]` se resuelve así: **tres partes sin fracción** son `mm:ss:cc`; **tres partes con fracción** son `hh:mm:ss.ff`.

## Modelo

```rust
Cue { text: String, start_ms: Option<i64>, kind: Lyric | Instrumental }
LyricDoc { stanzas: Vec<Vec<Cue>>, original: String }
```

- `stanzas` es la estructura: la línea en blanco separa, y se conserva por construcción.
- `start_ms: None` significa verso sin tiempo. **Nunca recibe una marca inventada.**
- `original` guarda el texto completo. Es lo que permite el parcheo y la recuperación.

## Regla de activación

La línea activa es el **último verso con marca ≤ `t + 150 ms`**, igual que en KumbiaTag. Los 150 ms existen para que el preview no se sienta atrasado; si la regla difiere entre las dos apps, una miente.

Esta regla se implementa como función pura en `kumbia-core` y se prueba sin audio ni UI.

## Cómo se escribe

`apply_timestamps(original, doc)` recorre el original **en el mismo orden** en que el parser produjo los versos y consume, por línea, tantos cues como marcas tenía:

- Si ningún tiempo cambió y el texto coincide, **copia el prefijo original tal cual** (incluida una marca no canónica).
- Si un tiempo cambió, lo reemplaza por la forma canónica `[MM:SS.cc]`.
- Las líneas en blanco, los encabezados y las etiquetas se copian intactos.
- Editar el **texto** de un verso exige re-serializar, que es otra operación y todavía no existe.

## Casos que antes se perdían (y hoy tienen prueba)

| Caso | Qué pasaba | Qué hace hoy |
|---|---|---|
| BOM UTF-8 | El corchete entraba dentro del texto cantado | Se salta al extraer marcas; la escritura conserva el BOM |
| Multi-marca | Se descartaba la segunda marca: el coro no volvía | Cada marca es un verso; el parcheo consume el grupo completo |
| Encabezado falso `[Verse 1: Intro]` | Se tragaba cualquier `[...:...]` y la línea desaparecía | Lista blanca de encabezados estándar |
| Marca malformada `[12:70.00]` | El corchete se cantaba | Se aparta; nunca se convierte en un tiempo |
| Overflow `[4294967295:00.00]` | Pánico en debug / tiempo envuelto en release | Aritmética acotada con tope absoluto |
| `[offset:]` | — | Se reconoce para no cantarlo, pero **no se aplica** (ver abajo) |

## Decisiones registradas

- **`[offset:]` no se aplica.** Las convenciones de signo varían entre herramientas; aplicarlo sin la referencia de KumbiaTag rompería la regla «misma activación en ambas apps». Si aparece, el LRC viene de afuera y conviene re-sincronizarlo en KumbiaTag. Ver [D-P10](../historial/50-decisiones-de-producto.md#d-p10).
- **La app no escribe el LRC desde la interfaz.** La fase 1 solo lee. El parcheo existe y se prueba porque es la base de cualquier edición futura (RF-14), no porque la UI lo use hoy (ver [D-P15](../historial/50-decisiones-de-producto.md#d-p15)).
- **Los tiempos son por línea, no por palabra.** El karaoke palabra a palabra no forma parte de este contrato.

## Pruebas que lo protegen

- Ida y vuelta byte a byte de cada caso de la tabla anterior.
- Línea en blanco → estrofa; verso sin corchete → `None`; `[ar:]` ignorado.
- Multi-marca: los dos cues quedan alineados con su línea al guardar.
- Marca malformada: el corchete no aparece en el texto cantado.
- Pruebas con los audios reales del catálogo (fuera del repo; ver [20 · Repositorio](../arquitectura/20-repositorio.md)).

## Relacionado

- [10 · Requerimientos funcionales](./10-requerimientos-funcionales.md) — RF-05 a RF-10.
- [13 · Modelo de datos](./13-modelo-de-datos.md) — dónde vive la letra (en el tag, no en el sidecar).
- [21 · Motor de render](../arquitectura/21-motor-de-render.md) — cómo se usa el timing para decidir qué se dibuja.
- [51 · Decisiones técnicas](../historial/51-decisiones-tecnicas.md#d-t06) — la ronda que cerró las cuatro vías de pérdida.
