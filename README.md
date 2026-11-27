# Editor de Video Kumbia

Motor de video con plantillas para el canal **Kumbia Sound**: temas con letra en 16:9, shorts verticales y rockolas largas.

No es un editor de video. Es un **renderizador de plantillas**: canción + letra sincronizada + plantilla → video terminado, en pocos pasos y siempre con la misma identidad visual.

## Estado

**Fase 1 — pasos 0 a 8 cerrados en código:** núcleo LRC/tags, motor de letra, piel chicha, plantillas T1 (16:9) y T3 (9:16), app de escritorio con reproducción continua, exportación MP4 e instalador NSIS. Ver [plan de implementación](docs/plan-implementacion.md).

| Documento | Qué contiene |
|---|---|
| [docs/uso.md](docs/uso.md) | **Guía de uso diario** |
| [docs/requerimientos.md](docs/requerimientos.md) | 45 funcionales + 16 no funcionales, prioridades y hallazgos |
| [docs/diseno-tecnico.md](docs/diseno-tecnico.md) | Pipeline de render, modelo de datos, determinismo |
| [docs/plan-implementacion.md](docs/plan-implementacion.md) | Nueve pasos verificables y criterios de cierre |
| [docs/estilo-chicha.md](docs/estilo-chicha.md) | Identidad visual: paleta, tipografía, elementos |
| [docs/arquitectura.md](docs/arquitectura.md) | Estructura del repositorio y reglas de dependencia |
| [docs/bitacora.md](docs/bitacora.md) | Qué se hizo, en qué equipo se midió y qué queda abierto |

## Arquitectura en una línea

Un **núcleo de datos** puro, una **capa de pintura** que rasteriza SVG, un **motor de fotogramas** que compone y entrega a FFmpeg, y una **UI** que solo orquesta. Sin dependencias circulares, sin IO en el núcleo.

```
kumbia-core ← kumbia-paint ← kumbia-render ← apps/desktop
      ↑
kumbia-tags
```

## Estructura

```
crates/
  kumbia-core/     modelo de proyecto, letra, timing, plantillas (sin IO)
  kumbia-tags/     lectura/escritura de tags de audio
  kumbia-paint/    SVG → raster, texto, composición de capas
  kumbia-render/   bucle de fotogramas, tubería a FFmpeg
  kumbia-cli/      binario de consola para pruebas y spikes
apps/
  desktop/         app Tauri (TypeScript + Rust) — Fase 1 completa, funcionando
templates/         contratos de plantilla (T1, T3)
assets/            fuentes de diseño (la piel empaquetada vive en templates/<ID>)
docs/              especificación
referencias/       capturas de referencia (no versionadas)
```

## Requisitos

- Rust 1.80+
- Node 20+
- FFmpeg en el `PATH`
- Windows 11 x64 (único objetivo soportado)

## Primeros pasos

**Con el instalador** (uso normal): ejecuta `Editor de Video Kumbia_0.1.0_x64-setup.exe` y abre la aplicación desde el menú Inicio. Requiere FFmpeg en el PATH.

**Desde el código**, en la raíz del repositorio:

```powershell
npm run app:install     # solo la primera vez
npm run dev             # abre la aplicación
```

Para generar un instalador nuevo:

```powershell
npm run installer
```

```powershell
# El motor, por consola
cargo test --workspace
cargo run -p kumbia-cli -- help

# Lee la letra del tag de un MP3 y comprueba que la ida y vuelta no pierde nada
cargo run -p kumbia-cli -- lyrics "fixtures/cancion.mp3"

# Compone un clip de 8 segundos desde el segundo 26, con la letra del tag
cargo run --release -p kumbia-cli -- render "fixtures/cancion.mp3" --from 26 --seconds 8
```

## Licencia

Propietario. Repositorio privado, uso personal.
