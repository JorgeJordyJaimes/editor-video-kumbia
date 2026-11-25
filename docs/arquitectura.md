# Arquitectura del repositorio

> Documento normativo. Si el código contradice esto, uno de los dos está mal y hay que decidir cuál.

## 1. Forma general

**Monorepo con workspace de Cargo + app Tauri.** Una sola versión, un solo CI, un solo lugar donde buscar. No hay paquetes publicados ni submódulos: el proyecto es pequeño y la coordinación entre capas es constante, así que separar repositorios costaría más de lo que ahorra.

```
crates/
  kumbia-core/     dominio puro      sin IO, sin píxeles
  kumbia-tags/     tags de audio     único que escribe archivos del usuario
  kumbia-paint/    raster y blit     único que conoce píxeles
  kumbia-render/   fotogramas        orquesta, no dibuja
  kumbia-cli/      consola           prueba el motor sin UI
apps/
  desktop/         Tauri + TS        orquesta, no implementa reglas
```

## 2. Reglas de dependencia

```
kumbia-core  ←── kumbia-tags
     ↑
     ├────────── kumbia-paint  ←── kumbia-render  ←── kumbia-cli
     └──────────────────────────────┘
```

1. **`kumbia-core` no depende de nadie.** Ni de IO, ni de un renderizador, ni del tiempo del sistema. Es lo que permite testear el dominio sin fixtures y reutilizarlo desde el CLI y la UI.
2. **Solo `kumbia-tags` escribe archivos del usuario.** Si otro crate abre un archivo de audio para escritura, es un bug de arquitectura, no de código.
3. **Solo `kumbia-paint` sabe qué es un píxel.** `render` decide *qué* dibujar; `paint` decide *cómo*.
4. **`kumbia-render` no conoce la UI.** No hay callbacks a la interfaz: emite progreso por un canal y la UI decide qué hacer.
5. **La UI no implementa reglas.** Pide, muestra, espera. Toda validación vive en `core`.

**Prohibido:** dependencias circulares, `kumbia-core` importando `serde_json::Value` para lógica de negocio, y cualquier `unsafe` sin justificación escrita al lado.

## 3. Flujo de un render

```
proyecto.json ─┐
plantilla ─────┼─► core: validar + resolver regiones + plan
audio + LRC ───┘            │
                            ▼
                    paint: rasterizar capas (una vez, cacheado)
                            │
                            ▼
                    render: bucle de fotogramas en orden
                            │  rawvideo por stdin
                            ▼
                    FFmpeg: libx264 + audio
                            │
                            ▼
                         salida.mp4
```

Cada flecha es un tipo distinto. Si dos etapas empiezan a compartir una estructura mutable, la frontera se rompió.

## 4. Puntos de extensión

### Agregar una plantilla

1. Crear `templates/<ID>/manifest.json` con regiones y parámetros.
2. Agregar capas en `layers/` y fuentes en `fonts/`, y declararlas en `skin` con rutas relativas.
3. **No se toca código.** `Skin::load` resuelve el paquete; si hace falta código para una plantilla nueva, el contrato está incompleto.

### Agregar un tipo de pieza (rockola, mix)

1. Nueva variante en `PieceKind`.
2. Nuevo plan en `kumbia-render` que reutilice los mismos crates.
3. Nunca un crate nuevo si el anterior sirve: la rockola es el mismo motor con otro plan.

### Agregar un parámetro

1. Declararlo en el manifiesto con su tipo y su valor por defecto.
2. Consumirlo en `render` con un `match` exhaustivo.
3. Regla: **si el parámetro no cambia la identidad, no se agrega.**

## 5. Convenciones

| Tema | Regla |
|---|---|
| Ramas | `main` siempre verde. Ramas cortas `feat/…`, `fix/…`, `spec/…` |
| Commits | Conventional Commits: `feat(render): …`, `fix(core): …`, `docs: …` |
| Versión | Una sola en el workspace. La app la hereda. |
| Errores | `thiserror` en bibliotecas, mensajes en español para el usuario, en inglés para el log técnico |
| Idioma del código | Identificadores en inglés; comentarios y documentación en español |
| Formato | `cargo fmt` obligatorio; `clippy -D warnings` en CI |
| Commits de assets | Audio, video y capturas no entran. Las capas y fuentes de una plantilla **sí**: son parte de su contrato y pesan poco. |

## 6. Estrategia de pruebas

| Nivel | Dónde | Qué prueba |
|---|---|---|
| Unidad | `core` | reglas de timing, reacomodo de ficha, validación de plantilla |
| **Ida y vuelta** | `core` + `tags` | el LRC se guarda **byte a byte** igual. Es la prueba que protege los archivos del usuario |
| Integración | `render` | fotograma dorado: el frame N coincide con el esperado |
| Determinismo | `render` | el mismo proyecto dos veces produce el mismo hash de video |
| Humo | `cli` | `kumbia info proyecto.json` sobre proyectos reales |

Los fixtures de audio y letra **no se versionan** (son del catálogo del usuario). El repo trae un generador de fixtures sintéticos.

## 7. Integración continua

`.github/workflows/ci.yml`: `fmt --check`, `clippy -D warnings`, `test --workspace` en Windows, y validación de JSON de plantillas. Windows porque es el único objetivo: si el CI compila en Linux, da una falsa sensación de seguridad.

## 8. Ausencias deliberadas

- **Sin editor de plantillas en la UI.** Las plantillas son de solo lectura; el colaborador no puede romper la identidad.
- **Sin base de datos.** El proyecto es un JSON y la caché es una carpeta con hash.
- **Sin plugin system.** Un punto de extensión mal diseñado cuesta más que la función que habilita.
- **Sin red.** Nada de telemetría, cuentas ni actualizaciones automáticas.

## 9. Ruta de escalado

| Fase | Qué agrega | Qué NO cambia |
|---|---|---|
| 1 | T1, T3, motor de letra, export 1080p | el modelo de proyecto |
| 2 | Rockola R-A/B/C, pasarela, arco | el motor: es otro plan |
| 3 | Mix multicámara | aparece `video` como fuente, no como excepción |
| 4 | Detección automática de letra | entra como otra fuente de `LyricDoc` |

Si una fase obliga a reescribir `core`, la fase anterior se diseñó mal.
