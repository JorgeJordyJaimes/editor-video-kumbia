# 23 · Integridad, bordes y errores

> Documento de garantías. Responde **qué se protege, dónde se valida y cómo falla la app cuando algo sale mal**.
> Los invariantes de producto están en [01 §Principios](../producto/01-que-es.md); las correcciones históricas, en [51](../historial/51-decisiones-tecnicas.md).

## Los archivos del usuario

### El audio no se toca

- La app **lee** tags y portada. La escritura existe solo en **Guardar en el audio…**, con confirmación explícita.
- `kumbia-tags::FileStore::write_editor_tags` copia el original a `<audio>.kumbia-bak` antes de escribir el LRC estándar y el comentario de tiempos. Si el formato no admite los campos, devuelve error y no se presenta como éxito.
- Si otro crate abriera un audio para escritura fuera de `kumbia-tags`, sería un bug de arquitectura ([20](20-repositorio.md)).

### El sidecar se respalda antes de pisarse

- JSON inválido o `schema` desconocido → copia a `<audio>.kumbia.bak`, aviso en la barra de estado y carga desde los tags.
- La escritura es **atómica**: temporal → `rename`. Un corte no deja un JSON a medias.
- El autoguardado tiene 400 ms de retardo; exportar y cerrar hacen `flushSave()` para no perder el último cambio ([D-T03](../historial/51-decisiones-tecnicas.md#d-t03)).
- Cerrar con una escritura pendiente la vuelca antes de destruir la ventana, pero **el cierre no espera indefinidamente**: a los 1,5 s se destruye igual. El cierre depende de `core:window:allow-destroy`, porque la API de Tauri destruye la ventana después de `onCloseRequested` ([D-T32](../historial/51-decisiones-tecnicas.md#d-t32)).

### La letra no se regenera

- El LRC **del tag** conserva el texto original y se parchea in situ ([12](../especificacion/12-contrato-lrc.md)).
- Abrir y guardar sin cambios devuelve el mismo archivo, byte a byte.
- La app no inserta `♪` ni tiempos en el archivo: los silencios los decide el render (RF-43).
- La **letra manual** es otra cosa: vive en el sidecar, se serializa a LRC canónico desde el editor y no reemplaza el tag hasta que se ordena **Guardar en el audio…**. Se autoguarda con el proyecto y se puede exportar a `.lrc` (RF-44/46).
- Los fines manuales viajan en el JSON del sidecar y en el comentario `KUMBIA_EDITOR:` del audio; el LRC estándar solo conserva los inicios.

## El borde IPC

Todo lo que llega desde JS o desde un sidecar editable a mano se valida:

| Entrada | Regla |
|---|---|
| `fps` | `clamp(1, 240)` en `apply_params`, `export_clip` y `pipeline` |
| `t_ms` de la previsualización | acotado al rango del tema |
| `x`, `y` del logo | acotados al cuadro |
| `from_s`, `seconds` | finitos, `from_s >= 0`, `seconds` en `(0, 3600]` |
| plantilla | id resuelto; si no existe, cae a `T1`/`T3` según formato |
| color/estilo/paleta | valores desconocidos caen a los por defecto |

Un `fps` disparatado producía un bucle de billones de fotogramas; hoy está cerrado en los tres niveles ([D-T05](../historial/51-decisiones-tecnicas.md#d-t05)).

## La tubería FFmpeg

Cuatro fallos que ya no pueden repetirse:

1. **Éxito falso por `-shortest`.** Se cuentan los fotogramas **escritos**; `ClipSummary` lleva `frames_expected` y la UI avisa si el audio terminó antes.
2. **Cuelgue por stderr.** Se drena en un hilo dedicado; su texto alimenta el mensaje de error real.
3. **MP4 roto en la carpeta.** `remove_partial()` (con reintentos por antivirus/explorador) limpia el destino en **todo** camino de error, no solo al cancelar.
4. **Ruta interpretada como opción.** `--` antes del destino: un archivo llamado `-clip.mp4` ya no se confunde con un flag.

Al cancelar se hace `child.kill()`; antes se esperaba el flush completo de x264 con la UI en «Cancelando…».

## Degradaciones visibles

El compositor ya no se calla una capa perdida:

- Acumula hasta **8 avisos distintos**: portada sin decodificar, ficha/título/nota/etiqueta sin rasterizar, línea sin dibujar, fondo ambiental caído, tiempos de barra perdidos, onda sin analizar.
- `RenderStats.warnings` los devuelve; la ventana muestra «Listo con avisos: …» y la CLI imprime `aviso: …`.
- Si una línea vecina no cabe en su lugar, se omite con aviso en vez de pintarse sobre el logo o sobre la activa.

Un video «exitoso» pero sin una estrofa, publicado sin que nadie lo sepa, es peor que un error.

## Fallos de la app

| Situación | Comportamiento |
|---|---|
| FFmpeg ausente | `system_check` lo detecta al arrancar; aviso con el comando de instalación; exportar bloqueado |
| Sin letra | se abre y previsualiza; se puede crear una letra manual con **Editar y sincronizar…**, en la pestaña **Letra** del inspector; sin líneas con tiempo, exportar queda bloqueado |
| Destino no escribible | error legible; el archivo a medias se borra |
| Exportación en curso | una sola a la vez; el resto de la UI sigue usable |
| Pánico dentro del `Mutex` de sesión | `lock_session` recupera el dato; la app sigue viva |
| Pánico no previsto en release | `panic = "abort"` mata la app. Es deuda conocida ([05 §17](../producto/05-deuda-tecnica.md)) |

## Invariantes que un auditor debería intentar romper

1. Abrir un audio con un LRC raro (BOM, multi-marca, corchete malformado) y comprobar la ida y vuelta byte a byte.
2. Editar el sidecar a mano con `fps: 4000000000` y exportar.
3. Pedir un rango que empieza antes y termina después del audio.
4. Elegir un destino en una carpeta de solo lectura o un nombre que empiece por `-`.
5. Mover el logo, cerrar la app y volver a abrir.
6. Corromper el `.kumbia.json` y verificar el `.bak` y el aviso.
7. Renderizar con una fuente `system:` en dos máquinas.

El detalle de cada prueba está en [60 · Guía de auditoría](../auditoria/60-guia-de-auditoria.md).

## Relacionado

- [12 · Contrato LRC](../especificacion/12-contrato-lrc.md)
- [13 · Modelo de datos](../especificacion/13-modelo-de-datos.md)
- [51 · Decisiones técnicas](../historial/51-decisiones-tecnicas.md)
- [05 · Deuda](../producto/05-deuda-tecnica.md)
