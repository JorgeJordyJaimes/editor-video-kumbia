# Editor de Video Kumbia — entrada para auditoría

> **Este archivo es la puerta, no el contenido.** La descripción completa está atomizada en [`docs/`](docs/README.md): cada documento trata un tema y los contratos tienen un único dueño.
> Versión del mapa: 2026-11-28. Si algo aquí contradice al código, manda el código; si contradice a un documento canónico, manda el documento canónico.

## Qué es, en treinta segundos

Aplicación de escritorio para **Windows 11 x64** que convierte **una canción con su letra sincronizada (LRC del tag o letra manual creada en la app)** en un video terminado, con la identidad visual del canal **Kumbia Sound** (estética de cartel chicha). No es un editor de video: es un **renderizador de plantillas**. El usuario elige canción, plantilla y unos pocos parámetros; el motor compone cada fotograma y lo entrega a FFmpeg.

- **Salidas:** tema 16:9 (3–5 min) y short 9:16 (30–60 s). Rockola y mix son fases 2 y 3.
- **Restricción:** sin suscripciones, sin red, procesamiento local.
- **Regla de oro:** el audio y sus tags **no se tocan automáticamente**. La letra manual vive en el sidecar; solo **Guardar en el audio…**, con confirmación y copia `.kumbia-bak`, escribe LRC y tiempos en el tag.

## Estado

**Fase 1 cerrada en código:** núcleo LRC/tags, motor de letra, piel chicha, 18 plantillas en catálogo (11 horizontales y 7 verticales; 15 visibles), app con reproducción y exportación, instalador NSIS de 2,90 MB.

**Pendiente de aceptación:** aprobación visual en televisor y prueba en EQ-L01. (EQ-C01 y NFR-03 se descartaron el 2026-12-10, [D-P18](docs/historial/50-decisiones-de-producto.md#d-p18).) Ver [04 · Fases](docs/producto/04-fases-y-estado.md).

## Lectura recomendada

1. [01 · Qué es](docs/producto/01-que-es.md) — producto, objetivos y anti-objetivos.
2. [02 · Interfaz y flujo](docs/producto/02-interfaz-y-flujo.md) — los ocho pasos y cada control.
3. [10 · Requerimientos funcionales](docs/especificacion/10-requerimientos-funcionales.md) y [11 · No funcionales](docs/especificacion/11-requerimientos-no-funcionales.md) — qué se prometió y qué se verificó.
4. [13 · Modelo de datos](docs/especificacion/13-modelo-de-datos.md) y [14 · Contrato de plantilla](docs/especificacion/14-contrato-de-plantilla.md) — qué se persiste.
5. [20 · Repositorio](docs/arquitectura/20-repositorio.md), [21 · Motor](docs/arquitectura/21-motor-de-render.md) y [23 · Integridad](docs/arquitectura/23-integridad-y-errores.md) — cómo está construido y qué garantiza.
6. [60 · Guía de auditoría](docs/auditoria/60-guia-de-auditoria.md) — **el checklist con comandos**, frente por frente.
7. [05 · Deuda técnica](docs/producto/05-deuda-tecnica.md) — lo que ya se sabe flojo, para no redescubrirlo.

## Documentos canónicos

| Tema | Documento |
|---|---|
| Requerimientos `RF-*` | [docs/especificacion/10-requerimientos-funcionales.md](docs/especificacion/10-requerimientos-funcionales.md) |
| Requerimientos `NFR-*` | [docs/especificacion/11-requerimientos-no-funcionales.md](docs/especificacion/11-requerimientos-no-funcionales.md) |
| Contrato LRC | [docs/especificacion/12-contrato-lrc.md](docs/especificacion/12-contrato-lrc.md) |
| Sidecar y overrides | [docs/especificacion/13-modelo-de-datos.md](docs/especificacion/13-modelo-de-datos.md) |
| Manifiesto de plantilla | [docs/especificacion/14-contrato-de-plantilla.md](docs/especificacion/14-contrato-de-plantilla.md) |
| Estilo y paleta | [docs/identidad/30-estilo-chicha.md](docs/identidad/30-estilo-chicha.md) |
| Catálogo de plantillas | [docs/identidad/31-catalogo-de-plantillas.md](docs/identidad/31-catalogo-de-plantillas.md) |
| Mediciones | [docs/operacion/41-rendimiento.md](docs/operacion/41-rendimiento.md) |
| Decisiones | [docs/historial/50-decisiones-de-producto.md](docs/historial/50-decisiones-de-producto.md) y [51](docs/historial/51-decisiones-tecnicas.md) |

## Los ocho frentes

Están desarrollados, con preguntas y comandos, en [60 · Guía](docs/auditoria/60-guia-de-auditoria.md):

1. **Integridad de archivos del usuario** — ¿algún camino escribe en el audio? ¿El LRC se conserva byte a byte?
2. **Determinismo** — fuentes, azar, reloj, rutas; dos renders iguales.
3. **Corrección temporal** — línea activa, duración estimada, nota, cierre.
4. **Layout y plantillas** — regiones, solapes, zona segura, datos duplicados.
5. **Errores no controlados** — sidecar corrupto, `fps` imposible, destino no escribible, cancelación.
6. **Seguridad y superficie Tauri** — capabilities, scope de assets, validación en el borde.
7. **Accesibilidad y UX** — teclado, foco, etiquetas, maximizar.
8. **Escalabilidad** — rockola de 45 min, caché, memoria, modelo de datos.

## Verificación rápida

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo run -p kumbia-cli -- lyrics "fixtures/cancion.mp3"
cargo run --release -p kumbia-cli -- render "fixtures/cancion.mp3" --from 30 --seconds 10 --out out/audit.mp4
ffprobe -v error -show_entries format=duration -of csv=p=0 out/audit.mp4
```

## Lo que ya se sabe (no es un hallazgo nuevo)

El look —estilo, paleta, subrayado y resaltado— ya se exporta en las 18 plantillas, y la tipografía por defecto coincide entre app y CLI ([D-T20](docs/historial/51-decisiones-tecnicas.md#d-t20), [D-T21](docs/historial/51-decisiones-tecnicas.md#d-t21)). Lo que sigue abierto:

- **EQ-C01 y NFR-03 descartados (2026-12-10, D-P18)**; las cifras vigentes son EQ-D01/EQ-LAP. [41](docs/operacion/41-rendimiento.md).
- **Caché de líneas acotada (LRU 128 MiB)**; NFR-05 sigue sin carpeta de caché en disco y **sin paralelismo** (decisión medida). [05 §19](docs/producto/05-deuda-tecnica.md).
- **En las horizontales chicha el encuadre de portada es automático**; las Lyrics permiten punto focal y zoom. [05 §10](docs/producto/05-deuda-tecnica.md).

## Regla para el auditor

No confíes en la documentación: **verifícala**. Este árbol describe la intención y el estado declarado. La sección de deuda existe porque el código y el papel no siempre coinciden; si encuentras una contradicción que no está ahí, es un hallazgo.
