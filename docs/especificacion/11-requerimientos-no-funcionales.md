# 11 · Requerimientos no funcionales

> **Documento canónico de los `NFR-*`.** La columna **Evidencia** dice qué se midió, qué se verificó por diseño y qué sigue sin comprobar. No es una certificación: es el estado de la última revisión (2026-11-28).
> Las mediciones crudas están en [41 · Rendimiento](../operacion/41-rendimiento.md); la deuda abierta, en [05 · Deuda](../producto/05-deuda-tecnica.md).

## Equipos

Los tres equipos objetivo —EQ-D01, EQ-L01 y EQ-C01— están definidos en [03 · Entorno y equipos](../producto/03-entorno-y-equipos.md). **EQ-C01 es el techo de hardware** y la única máquina sin medir.

## Tabla

| ID | Requerimiento | Evidencia |
|---|---|---|
| NFR-01 | **Solo Windows 11 x64.** Sin macOS ni Linux. | Verificado: un único target; la CI corre en Windows. |
| NFR-02 | **Dos perfiles de equipo:** EQ-D01 renderiza todo; EQ-L01 previsualiza y renderiza piezas cortas. | Parcial: EQ-D01 y EQ-LAP medidos; EQ-C01 pendiente. |
| NFR-03 | **Render de 45 min a 1080p30 en ≤30 min** en EQ-D01. | **Sin cerrar.** La rockola no existe; se extrapola de 111–140 fps. EQ-C01 sin medir. |
| NFR-04 | Previsualización a **≥30 fps**, degradando resolución si hace falta. | Cumple: 473 fps a 800×450 en EQ-D01; en reproducción baja a 960 px de ancho. |
| NFR-05 | **Caché local obligatoria** para ondas, miniaturas y proxies en NVMe. | **No implementado.** La onda se analiza por render; no hay carpeta de caché. |
| NFR-06 | La UI debe ser usable en **1536×864 lógicos**. | Sin verificación formal; es el tamaño de la laptop al 125 %. |
| NFR-07 | RAM **≤8 GB** en escritorio y **≤6 GB** en laptop. | Sin medir. |
| NFR-08 | **Determinismo:** mismo proyecto + misma versión = mismo video. | Parcial: fuentes empaquetadas y sin azar, pero el selector `system:` permite fuentes de Windows ([05 §7](../producto/05-deuda-tecnica.md)). |
| NFR-09 | **Autoguardado y recuperación** tras cierre inesperado. | Cumple el autoguardado (400 ms) y el volcado al cerrar; no se probó un kill del proceso. |
| NFR-10 | Escalar a **15 canciones / 45 min** y a un catálogo de miles de temas. | Fase 2: la rockola no está implementada. |
| NFR-11 | **Integridad de archivos:** nunca escribir tags sin confirmación; escritura atómica; respaldo del LRC previo. | Cumple: sidecar con tmp + rename; el escritor de tags es atómico (temporal verificado + rename, rotación del `.bak` solo tras el éxito) y la UI puede restaurar desde el respaldo. |
| NFR-12 | De «canción + LRC» a video exportado en **≤5 acciones**. | **Sin verificar.** El flujo documentado tiene ocho pasos, varios opcionales; nadie cronometró el caso feliz. |
| NFR-13 | Exportación fija a **1080p** (16:9) y **1080×1920** (9:16). Sin 4K. | Cumple: `export_spec` fija esas dos resoluciones. |
| NFR-13b | **FPS por familia:** 30 en rockola; 60 opcional en short y tema corto. | Cumple: selector 30/60; la rockola no existe. |
| NFR-14 | Debe funcionar en **EQ-C01** (Ryzen 5 2600, 12 GB). | Pendiente de instalar y medir. |
| NFR-15 | **Sin portabilidad de proyecto.** El intercambio es audio + assets → MP4. | Cumple por diseño: el sidecar es local y no se exporta. |
| NFR-16 | **Plantillas bloqueadas y compartibles** en una carpeta. | Parcial: validadas y de solo lectura, pero compiladas en el binario; compartirlas como carpeta es fase 2. |

## Las tres que importan para el presupuesto

1. **NFR-03** no se puede cerrar con una extrapolación. Falta la rockola real y EQ-C01.
2. **NFR-08** tiene una grieta conocida y acotada: las fuentes del sistema. Mientras el usuario elija una empaquetada, el video es determinista.
3. **NFR-11** es la garantía que protege lo irrecuperable: el audio original. Hoy se cumple porque **nada del flujo escribe en él** (ver [23 · Integridad](../arquitectura/23-integridad-y-errores.md)).

## Relacionado

- [10 · Funcionales](10-requerimientos-funcionales.md) — el bloque funcional.
- [41 · Rendimiento](../operacion/41-rendimiento.md) — números y equipos.
- [05 · Deuda](../producto/05-deuda-tecnica.md) — lo que falta y su impacto.
- [60 · Guía de auditoría](../auditoria/60-guia-de-auditoria.md) — cómo comprobar cada fila.
