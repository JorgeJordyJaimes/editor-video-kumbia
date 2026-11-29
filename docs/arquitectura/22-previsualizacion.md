# 22 · Previsualización y WYSIWYG

> Documento de la previsualización. Responde **cómo se ve el fotograma antes de exportar y por qué debería ser el mismo que sale**.
> La composición está en [21 · Motor](21-motor-de-render.md); la ventana, en [02 · Interfaz](../producto/02-interfaz-y-flujo.md).

## La promesa

**Lo que ves es lo que exportas.** No hay dos motores: hay uno con dos resoluciones. La previsualización usa el mismo `Renderer`, las mismas regiones, las mismas fuentes y el mismo `Look`; solo cambia el tamaño del lienzo.

## Flujo de un fotograma

```
reloj de audio o deslizador
        │  t (ms)
        ▼
invoke("preview_frame", { t, width })
        │
        ▼
Renderer::compose(t)  →  PNG/bytes en memoria
        │
        ▼
IPC binario  →  Blob  →  <img>
```

- La previsualización se compone al **ancho real en pantalla** (`clientWidth × dpr`, hasta 1600 px), no a un tamaño fijo. Al maximizar, se recompone a más resolución.
- **Al reproducir baja a 960 px** de ancho para mantener la fluidez; al pausar vuelve a resolución completa.
- Los fotogramas viajan como **bytes crudos** (`tauri::ipc::Response`), no como base64: menos peso y ninguna decodificación por fotograma.

## Reproducción

- **El audio es el reloj.** La UI pide el fotograma de `audio.currentTime` y no acumula peticiones.
- Hay un **reloj de respaldo** para que la animación avance aunque el audio no pueda decodificarse.
- La barra espaciadora alterna play/pausa; se ignora el autorepeat y no se dispara mientras se escribe en un campo.
- Arrastrar el deslizador para buscar **no detiene** la reproducción: salta el audio y sigue sonando.

## Un solo punto de decisión

`manifest_look(template)` resuelve ficha, portada, estilo, paleta, subrayado y tipografía desde el manifiesto. La ventana vuelca primero las elecciones del usuario con `apply_ui_params`, y **el preview y el export usan ese mismo camino**. La CLI, sin ventana, resuelve solo desde el manifiesto. Si cada puerta resolviera por su cuenta, el preview mostraría una cosa y el video saldría con otra.

La posición manual del logo vive en `kumbia_render::overrides` y la leen **la ventana y la CLI**. Es la misma razón: la misma canción no puede producir dos videos según la puerta (NFR-08).

> **Estado:** estilo, paleta, subrayado y tipografía ya se resuelven igual en app y CLI: `apply_ui_params` vuelca la elección de la ventana y el fallback de `manifest_look` es Lilita One ([D-T20](../historial/51-decisiones-tecnicas.md#d-t20), [D-T21](../historial/51-decisiones-tecnicas.md#d-t21)). Queda la excepción `system:` ([05 §7](../producto/05-deuda-tecnica.md)).

## Panel «Revisar letra»

- Es un `<dialog>` nativo abierto con `showModal()`: la página de atrás queda inerte, el foco se atrapa y se devuelve al cerrar.
- Se cierra con Escape, con el botón (`command="close"`) y con clic fuera (`closedby="any"`); el fondo es `::backdrop`.
- Cada fila salta el cabezal al instante en que empieza la línea y cierra el panel.
- La lista y el corte usan `kumbia_core::lyrics::split_line`: la misma regla que el render ([42 · Escribir la letra](../operacion/42-escribir-la-letra.md)).

## Por qué no hay video pregrabado

Codificar un preview y reproducirlo obligaría a esperar, a mantener dos archivos y a decidir cuándo re-codificar tras cada cambio. Componer el fotograma del cabezal es inmediato y siempre refleja el estado actual. El costo es que en un equipo lento la tasa de refresco baja; es deuda conocida, no un motor distinto.

## Relacionado

- [02 · Interfaz](../producto/02-interfaz-y-flujo.md) — qué controles disparan la previsualización.
- [21 · Motor](21-motor-de-render.md) — qué se dibuja.
- [05 · Deuda](../producto/05-deuda-tecnica.md) — las dos grietas del WYSIWYG.
- [51 · Decisiones](../historial/51-decisiones-tecnicas.md#d-t13) — por qué la posición del logo es compartida.
