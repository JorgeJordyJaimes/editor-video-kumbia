# 02 · Interfaz y flujo

> Documento de producto. Describe **qué ve y qué hace el usuario**: el flujo de ocho pasos y el inventario de controles.
> La guía práctica del día a día está en [40 · Uso](../operacion/40-uso.md); las reglas de letra, en [42 · Escribir la letra](../operacion/42-escribir-la-letra.md).

## El flujo normal

1. **Elegir canción…** — diálogo nativo (MP3/FLAC/M4A/WAV). Se lee el audio, su portada y su letra. La app informa cuántos versos encontró y cuántos están sincronizados.
2. **Previsualizar y recorrer** — el fotograma real se compone en el cabezal. Play (o la barra espaciadora) reproduce el audio y el video avanza con él; el deslizador permite saltar a cualquier instante.
3. **Revisar la ficha** — artista, título, álbum, sello y año. Se leen de los tags y se pueden corregir a mano. Lo que falta se omite; no hay rótulos vacíos.
4. **Elegir formato** — `16:9` para el canal, `9:16` para shorts.
5. **Ajustar parámetros** — diseño (plantilla), nivel de ficha, si la portada respira, tipografía, estilo de letra, paleta, subrayado y 30/60 fps.
6. **Elegir el fragmento** — *Desde* y *Hasta* (por defecto, el tema completo). El short se marca con números de segundo.
7. **Exportar…** — diálogo de guardado; barra de progreso real y botón de cancelar.
8. **Abrir video** — abre el MP4 con el reproductor del sistema.

El flujo mínimo no exige tocar nada más: abrir, elegir plantilla y exportar. Los pasos 3 a 6 son ajustes opcionales.

## Zonas de la ventana

La ventana se divide en cuatro zonas fijas. La altura se gestiona con `flex`; **el marco de la previsualización nunca recorta** (la imagen se contiene con `max-width`/`max-height`).

### Barra superior

| Control | Comportamiento |
|---|---|
| Título de la app | — |
| Nombre del archivo cargado | texto truncado con elipsis |
| **Elegir canción…** | diálogo nativo, filtros MP3/FLAC/M4A/WAV |

### Escenario (columna izquierda)

| Control | Comportamiento |
|---|---|
| Imagen de previsualización | PNG compuesto por el motor, ajustado al ancho real de pantalla (hasta 1600 px) |
| Recuadro punteado del logo | visible solo en modo «Ajustar logo»; arrastrable con el ratón |
| **▶ / ❚❚** | reproduce o pausa. También la barra espaciadora (sin autorepeat) |
| Deslizador de posición | 0 → duración real; buscar **no** interrumpe la reproducción |
| Tiempos | transcurrido / total |
| **🔊 + deslizador de volumen** | volumen del audio de previsualización; el botón silencia |

### Inspector (columna derecha, desplazable)

| Grupo | Controles | Notas |
|---|---|---|
| **Ficha** | Artista, Título, Álbum, Sello, Año | se guardan por canción, con 400 ms de retardo |
| **Plantilla** | Ficha (`full`/`minimal`/`hidden`), Portada (`still`/`breathe`), Formato (`16:9`/`9:16`), Diseño (plantilla del formato), Tipografía, Estilo de letra (`gradient`/`solid`/`neon`/`shadow`), Paleta (6), Subrayado (`brush`/`thin`/`none`), fps (30/60) | cambiar de plantilla o formato reconstruye la previsualización |
| **Acciones** | **Revisar letra…**, **Ajustar logo…** | — |
| Nota | explica dónde se guarda el proyecto y que el audio no se toca | — |

### Barra inferior de exportación

| Control | Comportamiento |
|---|---|
| Desde / Hasta (s) | valores iniciales `0` y la duración real |
| **Exportar…** | diálogo de guardado → render con progreso |
| **Cancelar** | solo visible mientras renderiza; borra el archivo a medias |
| **Abrir video** | solo tras exportar; abre el MP4 con el reproductor del sistema |
| Barra de progreso | avanza con eventos del motor cada 24 fotogramas |
| Estado | mensajes de una línea, con color según resultado |

### Panel «Revisar letra» (`<dialog>` nativo)

Lista las líneas que superan el límite (26 caracteres por defecto en 16:9; 20 en 9:16) con su corte sugerido en dos renglones y el minuto en que empiezan. Al tocar una fila, el cabezal salta a ese instante y el panel se cierra.

- Se abre como modal (`showModal()`), así que el navegador inactiva la página de atrás, atrapa el foco y lo devuelve al cerrar.
- Se cierra con **Escape**, con el botón **Cerrar** (`command="close"`) y haciendo **clic fuera** (`closedby="any"`).
- El fondo oscuro es `::backdrop`, no un `div` que imita un modal.

## Estados y mensajes

| Situación | Qué ve el usuario |
|---|---|
| Archivo sin letra | aviso; no se puede exportar |
| FFmpeg ausente | aviso al arrancar con el comando de instalación; exportar bloqueado |
| Sidecar corrupto o de versión futura | aviso en la barra de estado, con la ruta de la copia `.bak` |
| Render con capas degradadas | «Listo con avisos: …» (ver [23 · Integridad](../arquitectura/23-integridad-y-errores.md)) |
| Exportación en curso | barra de progreso, botón Cancelar, resto de la UI utilizable |
| Audio termina antes que el rango pedido | se exporta lo disponible y se avisa; no se reporta un éxito falso |

## Qué NO tiene la interfaz

- Gestión de plantillas: las 14 viajan dentro del binario y son de solo lectura.
- Edición de tiempos de la letra: el LRC se edita en KumbiaTag.
- Deshacer el movimiento del logo.
- Mover o escalar la portada a mano (pospuesto; ver [05 · Deuda](../producto/05-deuda-tecnica.md)).
- Reproducción de video pregrabado: la previsualización compone cada fotograma al vuelo.

## Relacionado

- [01 · Qué es](01-que-es.md) — el producto.
- [40 · Uso](../operacion/40-uso.md) — cómo se hace cada tarea.
- [13 · Modelo de datos](../especificacion/13-modelo-de-datos.md) — qué se guarda al cambiar algo.
- [22 · Previsualización](../arquitectura/22-previsualizacion.md) — por qué la imagen se ve nítida y cómo avanza.
