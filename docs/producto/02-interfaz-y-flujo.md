# 02 · Interfaz y flujo

> Documento de producto. Describe **qué ve y qué hace el usuario**: el flujo de ocho pasos y el inventario de controles.
> La guía práctica del día a día está en [40 · Uso](../operacion/40-uso.md); las reglas de letra, en [42 · Escribir la letra](../operacion/42-escribir-la-letra.md).

## El flujo normal

1. **Elegir canción…** — diálogo nativo (MP3/FLAC/M4A/WAV). Se lee el audio, su portada y su letra. La app informa cuántos versos encontró y cuántos están sincronizados. Si no hay letra, se puede crear desde **Letra…**.
2. **Previsualizar y recorrer** — el fotograma real se compone en el cabezal. Play (o la barra espaciadora) reproduce el audio y el video avanza con él; el deslizador permite saltar a cualquier instante.
3. **Revisar la ficha** — artista, título, álbum, sello y año. Se leen de los tags y se pueden corregir a mano. Lo que falta se omite; no hay rótulos vacíos.
4. **Elegir formato** — `16:9` para el canal, `9:16` para shorts.
5. **Ajustar parámetros** — diseño (plantilla), nivel de ficha, tipografía, estilo de letra, resaltado, paleta, fondo, subrayado y 30/60 fps; encuadre y zoom de la portada cuando la plantilla lo permite.
6. **Elegir el fragmento** — *Desde* y *Hasta* (por defecto, el tema completo). En vertical, **«Usar este segundo»** toma el instante actual del reproductor como inicio.
7. **Exportar…** — diálogo de guardado; barra de progreso real y botón de cancelar.
8. **Abrir video** — abre el MP4 con el reproductor del sistema.

El flujo mínimo no exige tocar nada más: abrir, elegir plantilla y exportar. Los pasos 3 a 6 son ajustes opcionales. Si un ajuste se descontrola, **Restablecer valores…** vuelve todo al inicio con una confirmación previa.

## Zonas de la ventana

La ventana se divide en cuatro zonas fijas. La altura se gestiona con `flex`; **el marco de la previsualización nunca recorta** (la imagen se contiene con `max-width`/`max-height`).

### Barra superior

| Control | Comportamiento |
|---|---|
| Título de la app | — |
| Nombre del archivo cargado | texto truncado con elipsis |
| **Letra…** | abre el editor de letra y sincronización: pegar/cargar, marcar líneas mientras suena, ajustar tiempos y elegir entre letra del tag y manual |
| **Restablecer valores…** | pide confirmación; devuelve estilo, tipografía, colores, fondo, ficha, portada, encuadre, fps y logo de esta plantilla a sus valores de fábrica. Conserva canción, letra, formato y diseño; la ficha vuelve a los tags |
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
| **Portada** | Estado, **Elegir imagen…**, **Usar la del audio**; Encuadre horizontal, Encuadre vertical, Zoom y **Centrar** cuando la plantilla lo permite | la imagen elegida reemplaza a la del tag; el encuadre manual aplica en vertical y en las Lyrics horizontales, y es independiente por formato |
| **Plantilla** | Ficha (`full`/`minimal`/`hidden`), Formato (`16:9`/`9:16`), Diseño (12 plantillas filtradas por formato), Tipografía, Grosor (`normal`/`semibold`/`bold`), Tamaño, Color de letra, Alineación (`left`/`center`/`right`), Interlineado, Líneas visibles (1–3), Aire, Estilo de letra (`gradient`/`solid`/`neon`/`shadow`), Resaltado (`wipe`/`full`), Paleta (7), Fondo (`auto`/presets/`manual`), Dirección del fondo, Intensidad, Color 1 y Color 2, Subrayado (`brush`/`thin`/`none`), fps (30/60) | cambiar de plantilla o formato reconstruye la previsualización; Fondo solo aplica a las Lyrics |
| **Acciones** | **Ajustar logo…** | el recuadro usa la región de la plantilla activa, también en vertical |
| Nota | explica dónde se guarda el proyecto y que el audio no se toca | — |

### Barra inferior de exportación

| Control | Comportamiento |
|---|---|
| Desde / Hasta (s) | valores iniciales `0` y la duración real |
| **Usar este segundo** | visible en vertical; copia el instante actual del reproductor a *Desde* |
| **Exportar…** | diálogo de guardado → render con progreso |
| **Cancelar** | solo visible mientras renderiza; borra el archivo a medias |
| **Abrir video** | solo tras exportar; abre el MP4 con el reproductor del sistema |
| Barra de progreso | avanza con eventos del motor cada 24 fotogramas |
| Estado | mensajes de una línea, con color según resultado |

### Editor de letra y sincronización

Se abre con **Letra…** y no bloquea el audio: la canción puede seguir sonando.

| Zona | Control | Comportamiento |
|---|---|---|
| Texto | área de letra | una línea por verso; la línea en blanco separa estrofas |
| Texto | **Preparar líneas** | parsea LRC o texto plano y conserva los tiempos de las líneas con el mismo texto |
| Texto | **Cargar .lrc…** / **Exportar .lrc…** | lee o escribe un archivo de letra |
| Texto | **Usar letra del audio** / **Usar letra manual** | cambia la fuente sin borrar la otra |
| Tiempos | **▶ / ❚❚** y tiempo | reproduce la canción y muestra el reloj |
| Tiempos | **Marcar línea** | asigna el segundo actual a la línea seleccionada y avanza |
| Tiempos | **Deshacer** | quita la última marca |
| Lista | ▶ / −50 / +50 / ✕ | ir al tiempo, ajustar 50 ms o borrar la línea |
| Lista | clic en una fila | selecciona la línea para marcarla o ajustarla |
| Lista | **＋ Añadir línea** | inserta una línea después de la seleccionada |
| Pie | **Guardar** | autoguarda además con cada marca; escribe el sidecar |

La letra manual va al `.kumbia.json`; **nunca** se escribe en el audio. Si hay letra en el tag y manual, la app recuerda cuál está activa.

### Revisión de líneas largas

La ventana ya no tiene panel de revisión. La misma comprobación vive en la consola:

```powershell
cargo run -p kumbia-cli -- lint "fixtures/cancion.mp3" --max 24
```

El renderizador sigue partiendo solo las líneas que no entran, con la misma regla ([42 · Escribir la letra](../operacion/42-escribir-la-letra.md)).

## Estados y mensajes

| Situación | Qué ve el usuario |
|---|---|
| Archivo sin letra | aviso; se abre el editor con **Letra…**; sin líneas con tiempo no se puede exportar |
| FFmpeg ausente | aviso al arrancar con el comando de instalación; exportar bloqueado |
| Sidecar corrupto o de versión futura | aviso en la barra de estado, con la ruta de la copia `.bak` |
| Render con capas degradadas | «Listo con avisos: …» (ver [23 · Integridad](../arquitectura/23-integridad-y-errores.md)) |
| Exportación en curso | barra de progreso, botón Cancelar, resto de la UI utilizable |
| Audio termina antes que el rango pedido | se exporta lo disponible y se avisa; no se reporta un éxito falso |

## Qué NO tiene la interfaz

- Gestión de plantillas: las 12 viajan dentro del binario y son de solo lectura.
- Escritura en los tags del audio: la letra manual vive en el sidecar y no se guarda en el MP3/FLAC/M4A.
- Deshacer paso a paso: **Restablecer valores…** es un reinicio total, no hay historial de cambios.
- Mover o escalar la portada a mano **en las horizontales chicha** (las Lyrics horizontales sí lo permiten; ver [05 · Deuda](../producto/05-deuda-tecnica.md)).
- Reproducción de video pregrabado: la previsualización compone cada fotograma al vuelo.

## Relacionado

- [01 · Qué es](01-que-es.md) — el producto.
- [40 · Uso](../operacion/40-uso.md) — cómo se hace cada tarea.
- [13 · Modelo de datos](../especificacion/13-modelo-de-datos.md) — qué se guarda al cambiar algo.
- [22 · Previsualización](../arquitectura/22-previsualizacion.md) — por qué la imagen se ve nítida y cómo avanza.
