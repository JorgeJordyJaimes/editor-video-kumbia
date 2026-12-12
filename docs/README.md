# Documentación — Lyric Maker

> **Este es el índice.** Cada documento trata **un solo tema**; cada contrato tiene **un único dueño** y los demás lo citan. Si dos páginas se contradicen, manda la que esta tabla marca como canónica.

## Regla de oro

No se duplica un contrato para «tenerlo a mano». Se enlaza:

```md
El parser acepta cinco formatos de marca (ver [12 · Contrato LRC](especificacion/12-contrato-lrc.md)).
```

Así, cuando el contrato cambia, cambia en un solo lugar y las citas siguen siendo verdaderas.

## Mapa

| Área | Documento | Qué responde |
|---|---|---|
| **Producto** | [01 · Qué es](producto/01-que-es.md) | qué es, para quién, objetivos y anti-objetivos |
| | [02 · Interfaz y flujo](producto/02-interfaz-y-flujo.md) | los ocho pasos y cada control de la ventana |
| | [03 · Entorno y equipos](producto/03-entorno-y-equipos.md) | Windows, FFmpeg, máquinas objetivo |
| | [04 · Fases y estado](producto/04-fases-y-estado.md) | qué está hecho, qué falta y qué viene |
| | [05 · Deuda técnica](producto/05-deuda-tecnica.md) | lo que se sabe roto o sin verificar |
| **Especificación** | [10 · Requerimientos funcionales](especificacion/10-requerimientos-funcionales.md) | RF-01 a RF-43 |
| | [11 · Requerimientos no funcionales](especificacion/11-requerimientos-no-funcionales.md) | NFR-01 a NFR-16 y su evidencia |
| | [12 · Contrato LRC](especificacion/12-contrato-lrc.md) | qué se acepta, qué se conserva y cómo se escribe |
| | [13 · Modelo de datos](especificacion/13-modelo-de-datos.md) | sidecar, overrides y reglas de carga |
| | [14 · Contrato de plantilla](especificacion/14-contrato-de-plantilla.md) | manifiesto, regiones, parámetros y validación |
| **Arquitectura** | [20 · Repositorio](arquitectura/20-repositorio.md) | crates, dependencias, convenciones y CI |
| | [21 · Motor de render](arquitectura/21-motor-de-render.md) | tiempo, capas, estilos y tubería a FFmpeg |
| | [22 · Previsualización](arquitectura/22-previsualizacion.md) | WYSIWYG, IPC y reproducción |
| | [23 · Integridad y errores](arquitectura/23-integridad-y-errores.md) | archivos del usuario, bordes y fallos |
| **Identidad** | [30 · Estilo chicha](identidad/30-estilo-chicha.md) | paleta, tipografía y elementos |
| | [31 · Catálogo de plantillas](identidad/31-catalogo-de-plantillas.md) | las 14 variantes (9 + 5) y qué las distingue |
| | [32 · Referencias 16:9](identidad/32-referencias-16x9.md) | de dónde sale cada estructura horizontal |
| | [33 · Referencias 9:16](identidad/33-referencias-9x16.md) | de dónde sale la estructura vertical |
| | [34 · Rockola](identidad/34-rockola.md) | especificación de la fase 2 |
| | [35 · Mapa de familias y panel](identidad/35-mapa-de-familias-y-panel.md) | contexto de uso, familias, tipografía, colores y panel para revisión |
| **Operación** | [40 · Uso](operacion/40-uso.md) | instalar, abrir, exportar, resolver fallos |
| | [41 · Rendimiento](operacion/41-rendimiento.md) | mediciones, presupuesto y cómo medir |
| | [42 · Escribir la letra](operacion/42-escribir-la-letra.md) | largos, cortes y revisión |
| **Historial** | [50 · Decisiones de producto](historial/50-decisiones-de-producto.md) | qué se eligió y por qué |
| | [51 · Decisiones técnicas](historial/51-decisiones-tecnicas.md) | bugs, correcciones y «antes / ahora / por qué» |
| | [52 · Cronología](historial/52-cronologia.md) | qué pasó, en orden |
| | [53 · Spike 0](historial/53-spike-0.md) | la prueba que validó el pipeline |
| | [54 · Alternativas evaluadas](historial/54-alternativas-evaluadas.md) | libass, navegador, Drift y por qué no |
| | [55 · Spike rockola 0](historial/55-spike-rockola-0.md) | etapa 0 de la fase 2: render de 45 min medido y fundido prototipado |
| **Auditoría** | [60 · Guía de auditoría](auditoria/60-guia-de-auditoria.md) | qué revisar y cómo comprobarlo |

## Dueños de cada contrato

| Tema | Único dueño |
|---|---|
| Requerimientos y sus identificadores `RF-*` | [10](especificacion/10-requerimientos-funcionales.md) |
| Requerimientos no funcionales `NFR-*` | [11](especificacion/11-requerimientos-no-funcionales.md) |
| Gramática, lectura y escritura del LRC | [12](especificacion/12-contrato-lrc.md) |
| Formato del sidecar y de `plantillas.json` | [13](especificacion/13-modelo-de-datos.md) |
| Manifiesto de plantilla y validación | [14](especificacion/14-contrato-de-plantilla.md) |
| Paleta, tipografía y elementos visuales | [30](identidad/30-estilo-chicha.md) |
| Lista y estado de las plantillas | [31](identidad/31-catalogo-de-plantillas.md) |
| Mediciones de velocidad | [41](operacion/41-rendimiento.md) |
| Decisiones de producto (`D-P*`) | [50](historial/50-decisiones-de-producto.md) |
| Decisiones técnicas (`D-T*`) | [51](historial/51-decisiones-tecnicas.md) |

## Rutas de lectura

- **Voy a usar la app:** [40 · Uso](operacion/40-uso.md) → [42 · Escribir la letra](operacion/42-escribir-la-letra.md).
- **Voy a auditarla:** [AUDITORIA.md](../AUDITORIA.md) → [01](producto/01-que-es.md) → [02](producto/02-interfaz-y-flujo.md) → [10](especificacion/10-requerimientos-funcionales.md) / [11](especificacion/11-requerimientos-no-funcionales.md) → [13](especificacion/13-modelo-de-datos.md) / [14](especificacion/14-contrato-de-plantilla.md) → [20](arquitectura/20-repositorio.md) / [21](arquitectura/21-motor-de-render.md) / [23](arquitectura/23-integridad-y-errores.md) → [60 · Guía](auditoria/60-guia-de-auditoria.md).
- **Voy a tocar el código:** [20](arquitectura/20-repositorio.md) → [21](arquitectura/21-motor-de-render.md) → [12](especificacion/12-contrato-lrc.md) → [13](especificacion/13-modelo-de-datos.md) → [14](especificacion/14-contrato-de-plantilla.md).
- **Voy a diseñar o retocar una plantilla:** [30](identidad/30-estilo-chicha.md) → [31](identidad/31-catalogo-de-plantillas.md) → [35](identidad/35-mapa-de-familias-y-panel.md) → [32](identidad/32-referencias-16x9.md) / [33](identidad/33-referencias-9x16.md) → [14](especificacion/14-contrato-de-plantilla.md).
- **Quiero saber por qué algo es así:** [50](historial/50-decisiones-de-producto.md) → [51](historial/51-decisiones-tecnicas.md) → [52](historial/52-cronologia.md) → [54](historial/54-alternativas-evaluadas.md).

## Convenciones

| Convención | Significado |
|---|---|
| `RF-xx`, `NFR-xx` | Se definen **solo** en [10](especificacion/10-requerimientos-funcionales.md) y [11](especificacion/11-requerimientos-no-funcionales.md). Otras páginas las citan, no las redefinen. |
| `D-Pxx` | Decisión de producto, en [50](historial/50-decisiones-de-producto.md). |
| `D-Txx` | Decisión técnica, en [51](historial/51-decisiones-tecnicas.md). |
| «Estado» | En requerimientos significa **decisión de producto**, no si está implementado. La implementación se sigue en [04](producto/04-fases-y-estado.md). |
| Fechas | ISO (`2026-11-28`). |
| Enlaces | Relativos y verificables; el documento dueño es la única fuente. |
