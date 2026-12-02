# 20 · Repositorio y arquitectura

> Documento normativo. Si el código contradice esto, uno de los dos está mal y hay que decidir cuál.
> El pipeline concreto está en [21 · Motor de render](21-motor-de-render.md); los contratos de datos, en [12](../especificacion/12-contrato-lrc.md), [13](../especificacion/13-modelo-de-datos.md) y [14](../especificacion/14-contrato-de-plantilla.md).

## Forma general

**Monorepo con workspace de Cargo + app Tauri 2.** Una sola versión, un solo CI, un solo lugar donde buscar. No hay paquetes publicados ni submódulos: el proyecto es pequeño y la coordinación entre capas es constante, así que separar repositorios costaría más de lo que ahorra.

```
crates/
  kumbia-core/     dominio puro: proyecto, letra, timing, plantillas (sin IO)
  kumbia-tags/     lectura de tags de audio (único que puede tocar archivos del usuario)
  kumbia-paint/    SVG → raster, fuentes, composición de capas
  kumbia-render/   bucle de fotogramas, overrides, tubería a FFmpeg
  kumbia-cli/      consola: info, lyrics, lint, preview, check, render
apps/
  desktop/         Tauri (Rust + TS): orquesta, no implementa reglas
templates/         14 plantillas (11 visibles y 3 ocultas), cada una con manifiesto, capas y fuentes
assets/            fuentes de diseño
docs/              esta documentación
```

## Reglas de dependencia

```
kumbia-core  ←── kumbia-tags
     ↑
     ├────────── kumbia-paint  ←── kumbia-render  ←── kumbia-cli
     └──────────────────────────────┘
```

1. **`kumbia-core` no depende de nadie.** Ni de IO, ni de un renderizador, ni del tiempo del sistema. Es lo que permite testear el dominio sin fixtures y reutilizarlo desde la CLI y la UI.
2. **Solo `kumbia-tags` puede escribir archivos del usuario.** Hoy ni siquiera lo hace: el escritor no está implementado (ver [23](23-integridad-y-errores.md)). Si otro crate abre un audio para escritura, es un bug de arquitectura.
3. **Solo `kumbia-paint` sabe qué es un píxel.** `render` decide *qué* dibujar; `paint` decide *cómo*.
4. **`kumbia-render` no conoce la UI.** Emite progreso por un canal y la UI decide qué hacer.
5. **La UI no implementa reglas.** Pide, muestra, espera. Toda validación vive en `core` o en el borde IPC.

**Prohibido:** dependencias circulares, `kumbia-core` importando `serde_json::Value` para lógica de negocio, y cualquier `unsafe` sin justificación escrita al lado.

## Flujo de un render

```
sidecar + plantilla + audio/LRC
        │
        ▼
core: validar, resolver regiones, plan de composición
        │
        ▼
paint: rasterizar capas (una vez, cacheadas en memoria)
        │
        ▼
render: bucle de fotogramas en orden
        │  rawvideo RGBA por stdin
        ▼
FFmpeg: libx264 + AAC
        │
        ▼
    salida.mp4
```

Cada flecha es un tipo distinto. Si dos etapas empiezan a compartir una estructura mutable, la frontera se rompió.

## Puntos de extensión

### Agregar una plantilla

1. Crear `templates/<ID>/manifest.json` con formato, regiones y parámetros.
2. Agregar capas y fuentes, declaradas en `skin` con rutas relativas.
3. **No se toca código.** `Skin::load` resuelve el paquete. Como las plantillas viajan compiladas, hace falta recompilar para verlas.

Contrato completo en [14](../especificacion/14-contrato-de-plantilla.md).

### Agregar un tipo de pieza (rockola, mix)

1. Nueva variante en `PieceKind`.
2. Nuevo plan en `kumbia-render` que reutilice los mismos crates.
3. Nunca un crate nuevo si el anterior sirve: la rockola es el mismo motor con otro plan.

### Agregar un parámetro

1. Declararlo en el manifiesto con su tipo y su valor por defecto.
2. Consumirlo en `render` con un `match` exhaustivo.
3. Regla: **si el parámetro no cambia la identidad, no se agrega.**

## Convenciones

| Tema | Regla |
|---|---|
| Ramas | `main` siempre verde; ramas cortas `feat/…`, `fix/…`, `docs/…` |
| Commits | Conventional Commits: `feat(render): …`, `fix(core): …`, `docs: …` |
| Versión | Una sola en el workspace; la app la hereda |
| Errores | `thiserror` en bibliotecas; mensajes en español para el usuario, inglés para el log técnico |
| Idioma | Identificadores en inglés; comentarios y documentación en español |
| Formato | `cargo fmt` obligatorio; `clippy -D warnings` en CI |
| Assets | Audio, video y capturas no entran; las capas y fuentes de una plantilla **sí** (son su contrato y pesan poco) |
| Documentación | Un tema por documento; los contratos se citan, no se copian (ver [índice](../README.md)) |

## Estrategia de pruebas

| Nivel | Dónde | Qué prueba |
|---|---|---|
| Unidad | `core` | timing, reacomodo de ficha, validación de plantilla |
| **Ida y vuelta** | `core` + `tags` | el LRC se guarda **byte a byte** igual; protege los archivos del usuario |
| Integración | `render` | fotograma dorado y misma salida para el mismo proyecto |
| Determinismo | `render` | dos renders del mismo proyecto coinciden |
| Humo | `cli` | comandos sobre proyectos y plantillas reales |
| Catálogo | `core`/`render` | las 14 plantillas validan geometría y piel |

Los fixtures de audio y letra **no se versionan** (son del catálogo del usuario); el repo trae un generador de fixtures sintéticos. El estado de la suite se anota en [52 · Cronología](../historial/52-cronologia.md).

## Integración continua

`.github/workflows/ci.yml`, en Windows:

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo fmt`, `clippy` y `test` de `apps/desktop/src-tauri`
- `npm ci` + `npm run build` de la app
- validación JSON de todos los manifiestos

Windows porque es el único objetivo: si la CI compilara en Linux, daría una falsa sensación de seguridad.

## Ausencias deliberadas

- **Sin editor de plantillas en la UI.** Las plantillas son de solo lectura; el colaborador no puede romper la identidad.
- **Sin base de datos.** El proyecto es un JSON y la caché —cuando exista— será una carpeta.
- **Sin plugin system.** Un punto de extensión mal diseñado cuesta más que la función que habilita.
- **Sin red.** Nada de telemetría, cuentas ni actualizaciones automáticas.
- **Sin paralelismo en el render.** Medido: sobra holgura (ver [D-P12](../historial/50-decisiones-de-producto.md#d-p12)).

## Ruta de escalado

| Fase | Qué agrega | Qué NO cambia |
|---|---|---|
| 1 | T1, T3, motor de letra, export 1080p | el modelo de proyecto |
| 2 | Rockola R-A/B/C, pasarela, arco | el motor: es otro plan |
| 3 | Mix multicámara | aparece `video` como fuente, no como excepción |
| 4 | Detección automática de letra | entra como otra fuente de `LyricDoc` |

Si una fase obliga a reescribir `core`, la fase anterior se diseñó mal.

## Relacionado

- [21 · Motor de render](21-motor-de-render.md) — qué hace cada etapa.
- [23 · Integridad](23-integridad-y-errores.md) — las garantías que el diseño protege.
- [54 · Alternativas](../historial/54-alternativas-evaluadas.md) — por qué este stack y no libass, navegador o Drift.
