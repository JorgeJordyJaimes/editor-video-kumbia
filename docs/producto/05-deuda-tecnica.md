# 05 · Deuda técnica y límites conocidos

> Documento de deuda. Reúne **lo que se sabe flojo, roto o sin verificar**, con su impacto y dónde mirar.
> No es una lista de deseos: cada punto tiene evidencia en el código, una medición o una decisión registrada. El detalle de cada corrección histórica está en [51 · Decisiones técnicas](../historial/51-decisiones-tecnicas.md).

## Datos y archivos del usuario

1. **La ficha recorta texto largo a mitad de palabra.** Es el único bloque de texto sin ajuste automático ni elipsis. Un álbum o sello largo se corta seco. *Dónde:* composición de la ficha en `kumbia-render`.
2. **El sidecar acepta `schema: 1` a `4`, con una sola migración (fps <4).** Un archivo de una versión futura se rechaza con error y queda intacto; un corrupto se preserva en `.bak` sin pisar el anterior. Al guardar se escribe siempre el esquema vigente (4).
3. **La escritura de tags es best-effort por formato.** MP3, FLAC y M4A están verificados con ida y vuelta de letra y fines; WAV depende de que `lofty` acepte el campo y el comentario. Si falla, el sidecar sigue siendo la fuente y se avisa.
4. **Los fines manuales no son LRC estándar.** Viajan en un comentario `KUMBIA_EDITOR:`; otras apps solo verán los inicios. Si el tag cambia por fuera, la copia manual no se actualiza: es deliberado. Un final sin inicio no se puede representar en LRC, así que el editor bloquea el guardado y ofrece **Cerrar huecos**.

## Interfaz y determinismo

5. **El ajuste manual del logo se salta la zona segura y el solape con datos.** Es una decisión explícita con la previsualización delante, pero puede tapar la ficha o la letra; no hay aviso ni deshacer. *Dónde:* `editorial_logo_*`, `logo_customized`; `overrides.rs` solo para proyectos viejos.
6. **Ajustes que viven en el sidecar aunque la plantilla activa no los dibuje.** El nivel de ficha se oculta si la plantilla no tiene esa región, pero otros valores (tipografía en chicha, colores por metadato) se guardan y reaparecen al cambiar de familia: es el diseño de perfiles por familia, no un control muerto.
7. **Las fuentes `system:` rompen el determinismo.** El selector permite familias de Windows; dos máquinas pueden tener versiones distintas. Contradice NFR-08. La decisión es documentar la excepción o acotar el selector a las empaquetadas.
8. **`build_title` solo controla el ancho**, no la altura: una plantilla futura con región de título alta puede desbordar.

## Interfaz y operación

9. **La meta de «≤5 acciones» (NFR-12) no está verificada.** El flujo documentado tiene ocho pasos; algunos son opcionales, pero nadie cronometró el caso feliz.
10. **En la mayoría de horizontales no hay control de encuadre de portada.** El recorte es *cover* centrado; las plantillas Gradiente horizontales sí permiten punto focal y zoom.
11. **No hay deshacer** para el ajuste manual del logo.
12. **Sin gestión de plantillas en la UI.** Las 18 viajan compiladas; retocar un SVG exige recompilar.
13. **La previsualización compone cada fotograma al vuelo.** En un equipo lento baja la tasa de refresco. Ya no paga encode/decode PNG (viaja RGBA crudo a un canvas), los anchos de pausa/play se cachean (dos renderers) y existe selector de calidad (Automática/100/75/50, con tope de 960 px al reproducir también en manual), pero no hay modo de zoom 1:1.
14. **Superficie Tauri sobrante:** `opener:default` sin acotar, `withGlobalTauri: true` y un scope de assets amplio para audio y video (`**/*.mp3`, `**/*.mp4`, `**/*.wav`, …). Aceptable para una app local de un solo usuario, pero no es mínima.
15. **`system_check` y `clear_wordmark` son síncronos** (spawn de proceso y disco en el hilo principal); con antivirus se nota.

## Robustez del render

16. **La cancelación se atiende cada 24 fotogramas** (~0,8 s de latencia). Matar el proceso al cancelar acortó la espera final, pero el chequeo sigue granulado.
17. **`panic = "abort"` en release.** La validación en el borde IPC cerró las entradas conocidas y el candado se recupera del envenenamiento, pero un pánico no previsto mata la app entera; no hay red de seguridad.
18. **La onda se normaliza por el pico global.** Un click del ripeo aplana el resto de la silueta al 10–20 %. Es presentación, no corrección.
19. **La caché de líneas está acotada (LRU 128 MiB); la CLI re-analiza la onda por render.** Las capas estáticas y la onda de la sesión se cachean y la ventana pasa la onda al export; la CLI no tiene sesión y la analiza en cada render (barato: ~240 KB de picos en 5 min). Lo que queda abierto es la medición en EQ-C01.
20. **La cancelación y el progreso no tienen una prueba automatizada con un FFmpeg que deje de leer `stdin`.** La corrección se verificó por lectura y con renders reales, incluido el rango que pide más audio del disponible; falta un caso simulado de cuelgue.

## Plantillas y composición

21. **Varias verticales dejan la mitad inferior vacía.** La letra se ancla arriba; bajarla o ampliar su altura es una decisión de composición, no un bug.
22. **El logo de T2 sigue montado sobre el borde superior.** El validador comprueba regiones y zona segura, pero no puede saber dónde está pintado el marco: es una restricción estética.
23. **La imagen elegida se guarda como ruta absoluta.** Si se mueve o borra el archivo, la app avisa y usa la portada del audio, pero el proyecto pierde la selección hasta que se elija otra.

## Medición

24. **EQ-C01 descartado (2026-12-10).** Por decisión del propietario ([D-P18](../historial/50-decisiones-de-producto.md#d-p18)) ya no es equipo objetivo: no se medirá y NFR-03 dejó de ser criterio de aceptación. Las mediciones vigentes son EQ-D01/EQ-LAP.
25. **La rockola de 45 min no existe todavía.** Las cifras de extrapolación en [41 · Rendimiento](../operacion/41-rendimiento.md) son referencia de orden de magnitud, sin presupuesto normativo vigente (NFR-03 descartado, D-P18).

## Relacionado

- [51 · Decisiones técnicas](../historial/51-decisiones-tecnicas.md) — el «antes / ahora / por qué» de lo ya corregido.
- [23 · Integridad y errores](../arquitectura/23-integridad-y-errores.md) — qué garantiza el diseño actual.
- [60 · Guía de auditoría](../auditoria/60-guia-de-auditoria.md) — cómo comprobar cada punto.
