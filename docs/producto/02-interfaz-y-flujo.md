# 02 · Interfaz y flujo

> Documento de producto. Describe **qué ve y qué hace el usuario**: el flujo de ocho pasos y el inventario de controles.
> La guía práctica del día a día está en [40 · Uso](../operacion/40-uso.md); las reglas de letra, en [42 · Escribir la letra](../operacion/42-escribir-la-letra.md).

## El flujo normal

1. **Elegir canción…** — diálogo nativo (MP3/FLAC/M4A/WAV). Se lee el audio, su portada y su letra. La app informa cuántos versos encontró y cuántos están sincronizados. Si no hay letra, se puede crear desde **Editar y sincronizar…**, en la pestaña **Letra** del inspector.
2. **Previsualizar y recorrer** — el fotograma real se compone en el cabezal. Play (o la barra espaciadora) reproduce el audio y el video avanza con él; el deslizador permite saltar a cualquier instante.
3. **Revisar la ficha** — artista, título, álbum, sello y año. Se leen de los tags y se pueden corregir a mano. Lo que falta se omite; no hay rótulos vacíos.
4. **Elegir formato** — `16:9` para el canal, `9:16` para shorts.
5. **Ajustar parámetros** — diseño (plantilla), nivel de ficha, tipografía, estilo de letra, resaltado, paleta, fondo, subrayado y 30/60 fps; encuadre y zoom de la portada cuando la plantilla lo permite.
6. **Elegir el fragmento (solo vertical)** - *Desde* y *Hasta* (por defecto, el tema completo). En horizontal el video se exporta entero. En vertical, **«Usar este segundo»** toma el instante actual como inicio y **«Marcar final»** como final.
7. **Exportar…** — diálogo de guardado; barra con porcentaje y tiempo restante, botón de cancelar y campana al terminar.
8. **Abrir video** — abre el MP4 con el reproductor del sistema.

El flujo mínimo no exige tocar nada más: abrir, elegir plantilla y exportar. Los pasos 3 a 6 son ajustes opcionales. Si un ajuste se descontrola, **Restablecer valores…** vuelve todo al inicio con una confirmación previa.

## Zonas de la ventana

La ventana se divide en cuatro zonas fijas. La altura se gestiona con `flex`; **el marco de la previsualización nunca recorta** (la imagen se contiene con `max-width`/`max-height`).

### Barra superior

| Control | Comportamiento |
|---|---|
| Título de la app | — |
| Nombre del archivo cargado | texto truncado con elipsis |
| **Restablecer valores…** | pide confirmación; devuelve estilo, tipografía, colores, fondo, ficha, portada, encuadre, fps y logo del formato activo a sus valores de fábrica. Conserva canción, letra, formato y diseño; la otra orientación mantiene su propia configuración |
| **Elegir canción…** | diálogo nativo, filtros MP3/FLAC/M4A/WAV |

### Escenario (columna izquierda)

| Control | Comportamiento |
|---|---|
| Imagen de previsualización | PNG compuesto por el motor, ajustado al ancho real de pantalla (hasta 1600 px) o al porcentaje elegido en Salida (100/75/50 %) |
| Recuadro punteado del logo | visible solo en modo «Ajustar logo»; arrastrable con el ratón |
| **▶ / ❚❚** | reproduce o pausa. También la barra espaciadora (sin autorepeat) |
| **■ Stop** | detiene la reproducción y vuelve al inicio (0:00); la pausa conserva el segundo |
| Deslizador de posición | 0 → duración real; buscar **no** interrumpe la reproducción |
| Tiempos | transcurrido / total |
| **🔊 + deslizador de volumen** | volumen del audio de previsualización con su porcentaje visible; el botón silencia. **No afecta al audio exportado**: el MP4 usa el archivo original |

### Inspector (columna derecha, pestañas por fase)

El inspector se organiza en **cuatro pestañas** alineadas con el flujo: **Canción · Diseño · Letra · Salida**. La barra queda fija arriba y el panel activo desplaza debajo. Dentro de cada pestaña, los grupos siguen siendo secciones plegables, abiertas por defecto. Las flechas ←/→ recorren las pestañas y la activa se recuerda durante la sesión (no se persiste).

| Pestaña | Grupos |
|---|---|
| **Canción** | Canción (metadatos, nivel de ficha, texto sobre la foto) |
| **Diseño** | Identidad · Imagen · Pista · Color y fondo |
| **Letra** | Botón **Editar y sincronizar…** (abre el editor de letra) + grupo Letra (tipografía, color, resaltado) |
| **Salida** | Salida (fps) · Cierre · Avanzado |

Cada pestaña muestra un **punto ●** cuando algo aplicable de su fase difiere del valor por defecto —un control, o un medio elegido (imagen, insignia o logo propios)—; los controles deshabilitados u ocultos para la plantilla activa no encienden el punto.

| Sección | Controles | Notas |
|---|---|---|
| **Canción** (abierta) | Artista, Título, Álbum, Sello, Año, Nivel de ficha (`full`/`minimal`/`hidden`), **Mostrar texto sobre la foto**, **Texto sobre la foto**, **Posición horizontal del texto** y **Posición vertical del texto** | se guardan por canción, con 400 ms de retardo; el nivel de ficha solo aparece si la plantilla tiene región `ficha`. El texto sobre la foto está disponible en todas las plantillas con portada: en Editorial usa el artista o el texto propio; en las demás se activa con su propia casilla y el mismo texto. Las posiciones permiten moverlo por el panel de la foto y se guardan por formato. |
| **Identidad** (abierta) | Formato (`16:9`/`9:16`), etiqueta de familia con una línea descriptiva, Diseño (11 plantillas visibles agrupadas por familia; tres chicha quedan ocultas por compatibilidad) | cambiar de formato carga la configuración de esa orientación: conserva su plantilla y su composición; no copia tamaños, colores, posición, cierre ni recorte del otro formato |
| **Imagen** (plegada) | Portada: estado, **Elegir imagen…**, **Usar la del audio**, **Quitar imagen**, encuadre y zoom; en Editorial, cuando la plantilla tiene región `cover`: Mostrar imagen, Tamaño de la imagen, posición horizontal/vertical e imagen editorial limpia. En las plantillas con logo o wordmark: logotipo, **Elegir logo…**, **Usar el de la plantilla/canal**, Tamaño del logo y posición horizontal/vertical | la sección se oculta si la plantilla no tiene región de imagen ni logo; el encuadre es independiente por formato. **Quitar imagen** deja la canción sin portada, incluso si el audio trae una. Un PNG recortado conserva su transparencia. El logo y la imagen editorial no llevan máscaras ni marcos. |
| **Letra** (plegada) | Tipografía, Grosor (`regular`…`black`), Tamaño, Alineación, Líneas visibles, Color de letra, Resaltado, **Restaurar tipografía de esta familia**, **Posición vertical de la letra** | en chicha los controles de composición quedan visibles con una nota; la fuente sí cambia el rótulo. La tipografía se filtra por familia: Gradiente ofrece Sora, Manrope, Space Grotesk y DM Sans; Editorial, Montserrat, Archivo Black, Sora y League Spartan. El selector muestra cada nombre en su tipografía y una muestra «Aa Kumbia 123»; el grosor solo lista los pesos reales de la fuente. El color manual se aplica solo a la línea activa; anterior y siguiente quedan en gris. El interlineado, el aire y el espaciado se retiraron: usan el valor del manifiesto. |
| **Pista** (plegada) | **Posición horizontal del grupo**, **Posición vertical del grupo**, Tamaño del título, del artista, de la línea de tiempo y de los metadatos (álbum, sello, año) | disponible en todas las familias. Las dos posiciones mueven en bloque ficha, título y pista, sin tocar la letra ni la línea de tiempo; los tamaños siguen siendo independientes. Cada ajuste se guarda por formato. |
| **Color y fondo** (plegada) | Chicha: Estilo (`gradient`/`solid`/`neon`/`shadow`), Paleta (7) y Subrayado (`brush`/`thin`/`none`). Gradiente: Estilo (`solid`/`gradient`), Paleta (`cine`/`violeta`/`oceano`), Subrayado (`none`/`thin`) y Fondo degradado (`auto`/presets/`manual`). Editorial: nueve muestras y Fondo/Apoyo/Acento | un solo sistema de color por familia; el botón automático dice «Usar la paleta» o «Usar el acento». Se guarda por formato. |
| **Salida** (plegada) | fps (30/60) | — |
| **Cierre** (plegada) | Interruptor YouTube, duración (2-20 s), transición (fundido/corte), fundido de audio, mensaje, llamada, logo, animación de suscripción y colores. Bloque TikTok independiente: interruptor, duración y aviso de que solo aplica en vertical | pantalla final disponible en todas las plantillas y formatos; la configuración se guarda por formato. En horizontal solo se ven el logo grande centrado y la animación de suscripción debajo; mensaje, llamada y zonas quedan para el cierre vertical. En horizontal el cierre se superpone al final del clip; en vertical se añade 1 s después de *Hasta* y luego el cierre. El cierre de TikTok usa `@Kumbia_Sound` y sustituye al de YouTube solo en vertical cuando está activo. El fundido de audio del cierre sí forma parte del MP4; el volumen del reproductor no. |
| **Avanzado** (plegada) | **Ajustar logo…** (solo con región `wordmark`), **Restablecer esta familia** | el reset de familia cubre tipografía y color; «Restablecer valores…» del topbar sigue siendo el reset global |
| Nota | explica dónde se guarda el proyecto y que el audio no se toca | — |

Un valor guardado fuera de la lista de su familia se conserva como **(heredado)** con un aviso discreto; el render no cambia y **Restablecer esta familia** lo corrige. Al volver a chicha desde otra familia, estilo, paleta y subrayado se restablecen a los defaults de chicha (regla provisional hasta la Fase 3).

Todas las barras de parámetros muestran su **diferencia respecto al valor por defecto** (`0` en el punto de fábrica, `+0.15` o `−2` al moverlo). La marca blanca sobre la pista señala ese punto de partida; el tooltip indica el valor actual y el de fábrica. Las barras de transporte (posición y volumen) no usan este criterio.

La letra se dibuja **recta y uniforme**: sin rotación por carácter ni tamaños de palabra distintos. El estilo sólido no lleva contorno. «Líneas visibles» manda: con **Activa y siguiente** solo se ven la línea actual y la próxima; durante un hueco se muestra la próxima, nunca la anterior.

### Barra inferior de exportación

| Control | Comportamiento |
|---|---|
| Desde / Hasta (s) | solo visibles en vertical; en horizontal el video se exporta completo y las marcas se ignoran |
| **Usar este segundo** | visible en vertical; copia el instante actual del reproductor a *Desde* |
| **Marcar final** | visible en vertical; copia el instante actual a *Hasta* y lo persiste |
| **Exportar…** | diálogo de guardado → render con progreso, porcentaje y tiempo restante estimado |
| **Cancelar** | solo visible mientras renderiza; borra el archivo a medias |
| **Abrir video** | solo tras exportar; abre el MP4 con el reproductor del sistema |
| Barra de progreso | avanza con eventos del motor cada 24 fotogramas; el porcentaje y el tiempo restante se muestran al lado |
| Aviso sonoro | campana breve al terminar una exportación correcta, común a todas las plantillas y formatos |
| Estado | mensajes de una línea, con color según resultado |

### Editor de letra y sincronización

Se abre con **Editar y sincronizar…**, en la pestaña **Letra** del inspector, y no bloquea el audio: la canción puede seguir sonando.

| Zona | Control | Comportamiento |
|---|---|---|
| Texto | área de letra | una línea por verso; la línea en blanco separa estrofas. Las líneas se crean solas al escribir o pegar |
| Texto | **Preparar líneas** | vuelve a leer el texto y conserva los tiempos de las líneas con el mismo texto |
| Texto | **Cargar .lrc…** / **Exportar .lrc…** | lee o escribe un archivo de letra |
| Texto | **Usar letra del audio** / **Usar letra manual** | cambia la fuente sin borrar la otra |
| Tiempos | **▶ / ❚❚**, tiempo, línea de tiempo y volumen | reproduce, pausa, salta a cualquier segundo y ajusta el volumen sin salir del editor |
| Tiempos | **Marcar inicio** | asigna el segundo actual al inicio de la línea seleccionada y avanza |
| Tiempos | **Marcar final** | asigna el final de la línea seleccionada, tenga o no inicio, y avanza a la siguiente; no exige inicio previo |
| Tiempos | **Deshacer** | quita la última marca o deshace el último cierre de huecos |
| Lista | `Inicio` / `Fin` | muestra ambos tiempos; el fin automático va en cursiva y el manual en teal |
| Lista | ▶ / −50 / +50 / **Inicio** / **Final** / **Auto** | ir al inicio, ajustar 50 ms, marcar el inicio o el final de esa fila sin avanzar, o volver al fin automático |
| Lista | **Cerrar huecos** | abre la vista previa que deriva inicios desde los finales y estira huecos cortos; solo se activa si la primera línea tiene inicio y final; aplicar es un solo paso de deshacer |
| Lista | **÷** / **∪** | dividir la línea en dos o unirla con la siguiente |
| Lista | clic en una fila | selecciona la línea para marcarla o ajustarla |
| Lista | **＋ Añadir línea** | inserta una línea después de la seleccionada |
| Lista | **♪ Nota** | en una fila separadora, convierte esa misma fila en un marcador instrumental que sigue actuando como frontera de estrofa; no agrega líneas |
| Pie | **Guardar en el audio…** | escribe LRC y los fines en los tags, con confirmación y respaldo `.kumbia-bak`; se bloquea si hay finales sin inicio |
| Pie | **Borrar tiempos…** | quita todos los tiempos de la letra activa y, si los tiene, del audio; conserva el texto y pide confirmación; si toca el audio, respalda antes con `.kumbia-bak` |
| Pie | **Guardar** | guarda la letra en el sidecar y se bloquea si hay finales sin inicio; es lo único que persiste los cambios provisionales |
| Cerrar | **Cerrar** | si hay cambios pendientes pregunta **Guardar y cerrar**, **Descartar cambios** o **Cancelar**; descartar recupera la última versión guardada |

La letra manual va al `.kumbia.json`; el audio solo se escribe si se pulsa **Guardar en el audio…** o **Borrar tiempos…** y se confirma. Mientras el editor está abierto, las marcas y ediciones son provisionales: solo **Guardar** las persiste. Si hay letra en el tag y manual, la app recuerda cuál está activa. El fin manual es opcional; sin él, el barrido termina en el inicio siguiente menos 40 ms.

### Revisión de líneas largas

La ventana ya no tiene panel de revisión. La misma comprobación vive en la consola:

```powershell
cargo run -p kumbia-cli -- lint "fixtures/cancion.mp3" --max 24
```

El renderizador sigue partiendo solo las líneas que no entran, con la misma regla ([42 · Escribir la letra](../operacion/42-escribir-la-letra.md)).

## Estados y mensajes

| Situación | Qué ve el usuario |
|---|---|
| Archivo sin letra | aviso; se abre el editor con **Editar y sincronizar…**; sin líneas con tiempo no se puede exportar |
| FFmpeg ausente | aviso al arrancar con el comando de instalación; exportar bloqueado |
| Sidecar corrupto o de versión futura | aviso en la barra de estado, con la ruta de la copia `.bak` |
| Render con capas degradadas | «Listo con avisos: …» (ver [23 · Integridad](../arquitectura/23-integridad-y-errores.md)) |
| Exportación en curso | barra de progreso, botón Cancelar, resto de la UI utilizable |
| Audio termina antes que el rango pedido | se exporta lo disponible y se avisa; no se reporta un éxito falso |

## Qué NO tiene la interfaz

- Gestión de plantillas: las 14 viajan dentro del binario y son de solo lectura.
- Edición de los tags del audio fuera de **Guardar en el audio…**: el flujo normal es el sidecar; la escritura al audio es explícita y con respaldo.
- Deshacer paso a paso: **Restablecer valores…** es un reinicio total, no hay historial de cambios.
- Mover o escalar la portada a mano **en las horizontales chicha** (las Gradiente horizontales sí lo permiten; ver [05 · Deuda](../producto/05-deuda-tecnica.md)).
- Reproducción de video pregrabado: la previsualización compone cada fotograma al vuelo.

## Relacionado

- [01 · Qué es](01-que-es.md) — el producto.
- [40 · Uso](../operacion/40-uso.md) — cómo se hace cada tarea.
- [13 · Modelo de datos](../especificacion/13-modelo-de-datos.md) — qué se guarda al cambiar algo.
- [22 · Previsualización](../arquitectura/22-previsualizacion.md) — por qué la imagen se ve nítida y cómo avanza.
