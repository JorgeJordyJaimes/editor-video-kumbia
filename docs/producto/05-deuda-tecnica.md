# 05 · Deuda técnica y límites conocidos

> Documento de deuda. Reúne **lo que se sabe flojo, roto o sin verificar**, con su impacto y dónde mirar.
> No es una lista de deseos: cada punto tiene evidencia en el código, una medición o una decisión registrada. El detalle de cada corrección histórica está en [51 · Decisiones técnicas](../historial/51-decisiones-tecnicas.md).

## Datos y archivos del usuario

1. **La ficha recorta texto largo a mitad de palabra.** Es el único bloque de texto sin ajuste automático ni elipsis. Un álbum o sello largo se corta seco. *Dónde:* composición de la ficha en `kumbia-render`.
2. **El sidecar solo entiende `schema: 1`.** Un archivo de una versión futura se rechaza con aviso y copia `.bak`; no hay migración. Es correcto hoy, pero la primera migración habrá que escribirla.
3. **No hay escritura de tags.** La capa `kumbia-tags` sabe leer; el escritor no está implementado ni expuesto. Cualquier función de «exportar el timing editado» (RF-14) queda para otra fase.
4. **El proyecto no guarda la letra.** Es deliberado: el LRC vive en el tag. Si el tag cambia por fuera, el proyecto no lo detecta.

## WYSIWYG entre puertas

5. **Estilo, paleta y subrayado solo se exportan en plantillas que los declaran.** La ventana aplica esos tres parámetros siempre a la previsualización, pero `export_clip` solo pisa el manifiesto si la plantilla declara la clave. Solo **T1** las declara; en **T1_PIZARRA, T1_POLAROID, T2, T5, T6 y las ocho verticales**, elegir «Neón / Fuego / Línea fina» cambia el preview y **el MP4 sale con el valor por defecto**. Reproducción: abrir una canción con T3, elegir Neón, exportar. *Confirmado por lectura de `export_clip` + `manifest_look`; no corregido en esta pasada.*
6. **La tipografía de la CLI y la de la app no coinciden por defecto.** La app inyecta `font` como parámetro de aplicación y arranca con **Lilita One**; la CLI resuelve `font` desde el manifiesto y, si no existe, cae a **Sniglet**. Mismo proyecto, dos tipografías según la puerta. *Dónde:* `export_clip` vs `manifest_look`.
7. **Las fuentes `system:` rompen el determinismo.** El selector permite familias de Windows; dos máquinas pueden tener versiones distintas. Contradice NFR-08. La decisión es documentar la excepción o acotar el selector a las empaquetadas.
8. **`build_title` solo controla el ancho**, no la altura: una plantilla futura con región de título alta puede desbordar.

## Interfaz y operación

9. **La meta de «≤5 acciones» (NFR-12) no está verificada.** El flujo documentado tiene ocho pasos; algunos son opcionales, pero nadie cronometró el caso feliz.
10. **Mover o escalar la portada a mano no existe.** El logo sí. El sistema de posiciones guarda un solo elemento por plantilla; generalizarlo exige migrar `plantillas.json`.
11. **No hay deshacer** para el ajuste manual del logo.
12. **Sin gestión de plantillas en la UI.** Las 14 viajan compiladas; retocar un SVG exige recompilar.
13. **La previsualización compone cada fotograma al vuelo.** En un equipo lento baja la tasa de refresco; no hay control de calidad más allá del ancho adaptativo.
14. **Superficie Tauri sobrante:** `opener:default` sin acotar, `withGlobalTauri: true` y un scope de assets amplio para audio y video (`**/*.mp3`, `**/*.mp4`, `**/*.wav`, …). Aceptable para una app local de un solo usuario, pero no es mínima.
15. **`system_check` y `set_wordmark` son síncronos** (spawn de proceso y disco en el hilo principal); con antivirus se nota.

## Robustez del render

16. **La cancelación se atiende cada 24 fotogramas** (~0,8 s de latencia). Matar el proceso al cancelar acortó la espera final, pero el chequeo sigue granulado.
17. **`panic = "abort"` en release.** La validación en el borde IPC cerró las entradas conocidas y el candado se recupera del envenenamiento, pero un pánico no previsto mata la app entera; no hay red de seguridad.
18. **La onda se normaliza por el pico global.** Un click del ripeo aplana el resto de la silueta al 10–20 %. Es presentación, no corrección.
19. **No hay caché de capas ni de onda.** NFR-05 pedía caché local; hoy la onda se analiza por render y las capas se rasterizan en memoria. Con clips cortos no duele; con rockolas habrá que implementarla.
20. **La cancelación y el progreso no tienen una prueba automatizada con un FFmpeg que deje de leer `stdin`.** La corrección se verificó por lectura y con renders reales, incluido el rango que pide más audio del disponible; falta un caso simulado de cuelgue.

## Plantillas y composición

21. **Varias verticales dejan la mitad inferior vacía.** La letra se ancla arriba; bajarla o ampliar su altura es una decisión de composición, no un bug.
22. **El logo de T2 sigue montado sobre el borde superior.** El validador comprueba regiones y zona segura, pero no puede saber dónde está pintado el marco: es una restricción estética.
23. **El encuadre de la portada es automático** (*cover*). Una portada cuadrada en una banda ancha se recorta sin control de punto focal.

## Medición

24. **EQ-C01 sin medir.** Es la única máquina que define el presupuesto de NFR-03 y no tiene un solo dato.
25. **NFR-03 se extrapola, no se mide.** La rockola de 45 min no existe todavía; las cifras salen de multiplicar un render de 1080p por 81.000 fotogramas (ver [41 · Rendimiento](../operacion/41-rendimiento.md)).

## Relacionado

- [51 · Decisiones técnicas](../historial/51-decisiones-tecnicas.md) — el «antes / ahora / por qué» de lo ya corregido.
- [23 · Integridad y errores](../arquitectura/23-integridad-y-errores.md) — qué garantiza el diseño actual.
- [60 · Guía de auditoría](../auditoria/60-guia-de-auditoria.md) — cómo comprobar cada punto.
