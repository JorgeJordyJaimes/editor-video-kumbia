# Lyric Maker

Motor de video con plantillas para el canal **Kumbia Sound**: temas con letra en 16:9, shorts verticales y —más adelante— rockolas largas.

No es un editor de video. Es un **renderizador de plantillas**: canción + letra sincronizada + plantilla → video terminado, en pocos pasos y siempre con la misma identidad visual.

## Estado

**Fase 1 cerrada en código:**

- Núcleo LRC/tags con parcheo sin pérdida.
- Motor de letra (activa + vecinas, huecos, nota, cierre).
- Piel chicha y una segunda identidad **Editorial Music**: **14 plantillas: 9 horizontales y 5 verticales**, incluidas las tres Lyrics cinematográficas y las dos Editorial.
- **Montserrat** con cinco pesos reales (500–900) para la jerarquía editorial, disponible en preview y export.
- App Tauri con reproducción, ajuste de logo, revisión de letra y exportación MP4.
- Instalador NSIS de 10,74 MB que descarga FFmpeg aparte.

**Pendiente de aceptación:** aprobación visual en televisor, prueba en EQ-L01/EQ-C01 y medición de EQ-C01. Ver [fases y estado](docs/producto/04-fases-y-estado.md).

## Documentación

Toda la documentación está atomizada: un tema por documento, contratos con dueño único y citas entre páginas.

- **[Índice de documentación](docs/README.md)** — mapa completo y rutas de lectura.
- [Qué es la app](docs/producto/01-que-es.md) · [Interfaz y flujo](docs/producto/02-interfaz-y-flujo.md) · [Fases](docs/producto/04-fases-y-estado.md)
- [Requerimientos](docs/especificacion/10-requerimientos-funcionales.md) · [Contrato LRC](docs/especificacion/12-contrato-lrc.md) · [Modelo de datos](docs/especificacion/13-modelo-de-datos.md) · [Plantillas](docs/especificacion/14-contrato-de-plantilla.md)
- [Arquitectura](docs/arquitectura/20-repositorio.md) · [Motor de render](docs/arquitectura/21-motor-de-render.md) · [Integridad](docs/arquitectura/23-integridad-y-errores.md)
- [Estilo chicha](docs/identidad/30-estilo-chicha.md) · [Catálogo](docs/identidad/31-catalogo-de-plantillas.md)
- [Guía de uso](docs/operacion/40-uso.md) · [Rendimiento](docs/operacion/41-rendimiento.md) · [Escribir la letra](docs/operacion/42-escribir-la-letra.md)
- [Decisiones](docs/historial/50-decisiones-de-producto.md) · [Cronología](docs/historial/52-cronologia.md)
- **[Entrada para auditoría](AUDITORIA.md)**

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
  kumbia-tags/     lectura de tags de audio
  kumbia-paint/    SVG → raster, texto, composición de capas
  kumbia-render/   bucle de fotogramas, overrides, tubería a FFmpeg
  kumbia-cli/      consola: info, lyrics, lint, preview, check, render
apps/
  desktop/         app Tauri (TypeScript + Rust)
templates/         14 plantillas con manifiesto, capas y fuentes
assets/            fuentes de diseño
docs/              documentación atomizada
referencias/       capturas de referencia (no versionadas)
```

## Requisitos

- Windows 11 x64 (único objetivo soportado)
- FFmpeg: lo descarga el instalador o la app; también se acepta en el `PATH`
- Rust 1.80+ y Node 20+ para desarrollo

## Primeros pasos

**Con el instalador** (uso normal): ejecuta `Lyric Maker_0.1.1_x64-setup.exe` y abre la aplicación desde el menú Inicio.

**Desde el código**, en la raíz del repositorio:

```powershell
npm run app:install     # solo la primera vez
npm run dev             # abre la aplicación (puerto 1430)
```

Para generar un instalador nuevo:

```powershell
npm run installer
```

```powershell
# El motor, por consola
cargo test --workspace
cargo run -p kumbia-cli -- help

# Lee la letra del tag y comprueba que la ida y vuelta no pierde nada
cargo run -p kumbia-cli -- lyrics "fixtures/cancion.mp3"

# Compone un clip de 8 segundos desde el segundo 26 (siempre con --release)
cargo run --release -p kumbia-cli -- render "fixtures/cancion.mp3" --from 26 --seconds 8
```

## Licencia

Propietario. Repositorio privado, uso personal.
