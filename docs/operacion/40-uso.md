# 40 · Uso diario

> Guía práctica. Para el producto y la descripción de cada control, ver [02 · Interfaz](../producto/02-interfaz-y-flujo.md). Para escribir la letra, [42 · Escribir la letra](42-escribir-la-letra.md).

## Requisitos

| Cosa | Detalle |
|---|---|
| Sistema | Windows 11 de 64 bits |
| FFmpeg | **lo descarga el instalador o la app**. Si ya está en el `PATH`, también se usa |
| Audio | MP3, FLAC, M4A o WAV, **con letra en el tag o sin ella** |
| Letra | LRC sincronizado, como lo escribe KumbiaTag, o una letra manual creada en la app |

Si falta FFmpeg se puede abrir y previsualizar, pero no exportar. La app muestra un botón **Instalar FFmpeg** que lo descarga a los datos del usuario, sin permisos de administrador.

## Cómo se arranca

**Con el instalador:** ejecutar `Lyric Maker_0.1.1_x64-setup.exe` y abrir la app desde el menú Inicio.

**Desde el código**, en la raíz del repositorio:

```powershell
npm run dev
```

Los atajos están en el `package.json` de la raíz y apuntan a `apps/desktop`. El servidor de desarrollo usa el puerto **1430** (KumbiaTag usa 1420).

Para generar un instalador nuevo:

```powershell
npm run installer
```

## El flujo normal

1. **Elegir canción…** — la app muestra cuántos versos encontró y cuántos están sincronizados. Si no hay letra, lo dice y ofrece crearla con **Editar y sincronizar…**, en la pestaña **Letra** del inspector.
2. **Reproducir o recorrer** - play o barra espaciadora; el deslizador salta a cualquier instante sin cortar el audio. **Stop** detiene y vuelve a 0:00; la pausa conserva el segundo.
3. **Revisar la ficha** — artista, título, álbum, sello y año. Lo que falte no se dibuja.
4. **Elegir formato** — `16:9` para el canal, `9:16` para shorts.
5. **Ajustar parámetros** - diseño, ficha, tipografía, grosor, tamaño, color, alineación y líneas visibles de la letra; estilo, resaltado, paleta, fondo (dirección, intensidad y colores), subrayado, cierre, recorte y fps; encuadre y zoom de la portada cuando la plantilla lo permite. **Pista** ajusta el título, el artista, la línea de tiempo y los metadatos en todas las familias. La composición y la salida se guardan por formato: cambiar de horizontal a vertical no copia tamaños, colores, posición, cierre ni recorte.
6. **Elegir el fragmento (solo vertical)** - *Desde* y *Hasta*; por defecto, todo el tema. En horizontal el video se exporta completo. En vertical, **«Usar este segundo»** copia el instante actual del reproductor a *Desde* y **«Marcar final»** lo copia a *Hasta*.
7. **Exportar…** — elegir destino. La barra muestra el avance real y hay botón de cancelar.
8. **Abrir video** — reproduce el resultado con el reproductor del sistema.

Detalles que no están en el flujo principal:

- **Volumen:** deslizador junto a la posición, porcentaje visible y botón de silencio. Solo afecta a la escucha y la previsualización; el MP4 exportado usa el volumen original del archivo.
- **Calidad de previsualización:** en **Salida**, elegir Automática, 100 %, 75 % o 50 %. Afecta al fotograma en pausa; al reproducir se conserva la resolución fluida. La preferencia se guarda en esta máquina, no en el proyecto.
- **Ajustar logo:** arrastrar el logo sobre la previsualización. El recuadro usa el rectángulo real del logo, también en vertical. El ajuste es **por canción y formato**, igual que los deslizadores de tamaño y posición; el logo precargado y el propio comparten los mismos controles.
- **Volver a los valores por defecto:** el botón **Restablecer valores…** de la barra superior pide confirmación y devuelve estilo, tipografía, colores, fondo, ficha, portada, encuadre, fps y la posición del logo del formato activo a sus valores de fábrica. Conserva la canción, la letra, el formato y el diseño elegido; la otra orientación mantiene su propia configuración. Después del reinicio, la canción queda guardada con esos valores.
- **Usar este segundo / Marcar final:** visibles en vertical; copian el instante actual del reproductor al inicio o al final del clip. Las dos marcas se guardan en el proyecto y se recuperan al reabrir.
- **Portada:** «Elegir imagen…» reemplaza la del audio; «Usar la del audio» vuelve a la original y «Quitar imagen» deja la canción sin portada. Un PNG recortado conserva su transparencia. El encuadre horizontal, vertical y el zoom aparecen cuando la plantilla lo permite: en vertical y en las Gradiente horizontales. **El encuadre es independiente por formato:** el 16:9 y el 9:16 guardan su propio punto focal y zoom.
- **Resaltado:** «Barrido progresivo» (por defecto) o «Completo» para que toda la línea cambie a la vez.
- **Letra:** fuente de la familia, grosor, tamaño, color manual o de la paleta, alineación y cuántos bloques se ven (1-3). El color manual pinta solo la línea activa; la anterior y la siguiente quedan en gris. El selector muestra cada familia con su propia tipografía y una muestra «Aa Kumbia 123»; el grosor solo ofrece los pesos reales de la fuente elegida. El tamaño se acota a la región para no invadir la foto ni la ficha. Estos controles solo se activan en las plantillas Gradiente y Editorial; las chicha conservan su composición. En Gradiente se elige entre Sora, Manrope, Space Grotesk y DM Sans; en Editorial, entre Montserrat, Archivo Black, Sora y League Spartan. Cada familia guarda su propio perfil tipográfico en el proyecto: cambiar de plantilla no reinicia esos ajustes. **Restaurar tipografía de esta familia** vuelve a los valores del manifiesto sin tocar los de las otras familias.
- **Pista:** controles independientes para el tamaño del título, del artista, de la línea de tiempo y de los tres metadatos (álbum, sello, año). En Editorial mueve sus capas propias; en Chicha y Gradiente escala las filas de la ficha y los tiempos. Los tamaños se guardan por formato: vertical y horizontal no se pisan.
- **Cierre:** activa una pantalla final en cualquier plantilla y formato. Define duración (2-20 s), transición (fundido o corte), fundido de audio, mensaje, llamada y qué elementos se ven. En horizontal la pantalla final deja solo el **logo grande centrado** y la **animación de suscripción** debajo; no dibuja mensaje, llamada ni zonas. El cierre se superpone al final del clip. En vertical, el clip termina en *Hasta*, se añade **1 segundo** y después empieza el cierre; la duración del cierre se suma al video y allí sí se usan mensaje, llamada y logo. La animación original de suscripción se puede incluir en el cierre de YouTube. **Cierre de TikTok** es independiente, solo vertical y opcional: si está activo, usa la composición con `@Kumbia_Sound` y la invitación a seguir el canal en YouTube.
- **Fondo:** «Automático» extrae los colores de la foto; también hay presets. En «Manual» eliges los dos colores, la dirección y la intensidad. Solo aplica a las plantillas Gradiente.
- **Editorial:** nueve muestras de tres colores. Al elegir una cambian Fondo, Apoyo y Acento sin mover la composición; si editas un color, la variación pasa a «Manual» y el preset original no se altera. La **imagen editorial** es un contenedor limpio: admite cualquier imagen, conserva su proporción y no aplica disco, vinilo, máscara circular ni marco. En la vertical, el logo se puede reemplazar por otra imagen y tiene tamaño y posición ajustables; la horizontal deja la fila de metadatos como estaba, sin logo. La **posición vertical de la letra** se ajusta con un deslizador. En horizontal también puedes ocultar el nombre del artista o la imagen; la vertical no usa imagen editorial. La tipografía por defecto sigue siendo **Montserrat** con jerarquía de pesos: artista Black, letra ExtraBold, título Bold, metadatos SemiBold/Medium y controles Medium. Para la letra también puedes elegir Archivo Black, Sora o League Spartan.
- **Texto sobre la foto (Editorial):** el campo de la sección Canción reemplaza el nombre sobre el panel; si se deja vacío, usa el artista. La casilla «Mostrar texto sobre la foto» lo oculta y el título/artista de la canción aparecen junto al reproductor.
- **Imagen editorial:** «Elegir imagen…» reemplaza la imagen; «Usar la del audio» vuelve a la embebida. La imagen se muestra limpia, conservando su proporción, sin disco, vinilo, máscara ni marco; su tamaño y su posición horizontal/vertical se ajustan con deslizadores. Si no hay imagen, el espacio queda vacío. Solo aplica a la familia Editorial y a las plantillas con región `cover`.
- **Logo de la plantilla:** en cualquier familia con logo o wordmark, «Elegir logo…» reemplaza el logo de la piel; «Usar el de la plantilla» lo restaura. El logo propio conserva su proporción y tiene controles de tamaño, posición horizontal y posición vertical. Esos mismos controles funcionan con el logo precargado, sin necesidad de subir un archivo. En las familias que solo tenían wordmark, el logo subido ocupa ese lugar; si está oculto, no se dibuja.
- **Desde/Hasta:** solo aparecen en vertical. En horizontal el video siempre se exporta completo, de principio a fin, y las marcas se ignoran.
- **Exportar:** la barra muestra el porcentaje, se llena con el avance real y calcula el tiempo restante aproximado. Al terminar emite una campana breve; el aviso suena en cualquier plantilla o formato.

## Si el audio no tiene letra

1. Abrir la canción: la app avisa que el archivo no tiene letra.
2. Abrir la pestaña **Letra** del inspector y pulsar **Editar y sincronizar…**.
3. Pegar la letra (una línea por verso, línea en blanco entre estrofas) o cargar un `.lrc`. Las filas del panel derecho se crean **solas** mientras escribes o pegas, leyendo renglón por renglón.
4. **Preparar líneas** ya no hace falta para empezar: vuelve a leer el texto y conserva los tiempos de las líneas con el mismo texto.
5. Pulsar **▶** y, cuando empiece cada verso, **Marcar inicio**. La marca usa el segundo actual y **avanza a la línea siguiente**. También puedes trabajar solo con finales: pulsa **Marcar final** al terminar cada línea, tenga o no inicio, y la selección avanza. El botón pequeño **Inicio** de una fila marca su inicio sin avanzar; el botón **Final** de una fila marca su final sin avanzar. En una fila **separador / línea vacía**, pulsa **♪ Nota** para convertir esa misma fila en un marcador instrumental; la fila sigue actuando como frontera de estrofa y no se agrega ni se quita ninguna línea.
6. Si marcaste finales sin inicio, pulsa **Cerrar huecos**: se abre una vista previa con los inicios que se derivarán, los finales que se estirarán, los huecos grandes que se respetan y las líneas que seguirán sin inicio. Antes debes marcar el **inicio y el final de la primera línea**: sin ese ancla, el botón no se activa. **Cancelar** no cambia nada; **Aplicar cierre** entra como un solo paso de deshacer.
7. Corregir lo que haga falta: **Deshacer**, **−50 / +50 ms**, clic en una fila para volver a marcarla, **÷** para dividir, **∪** para unir, borrar o añadir líneas. La línea de tiempo y el volumen están dentro del editor.
8. **Guardar** es lo único que persiste los cambios de la letra. Si cierras con cambios pendientes, la app pregunta si quieres **Guardar y cerrar**, **Descartar cambios** o **Cancelar**; descartar recupera la última versión guardada. Si queda alguna línea con final pero sin inicio, el guardado se bloquea y avisa; usa **Cerrar huecos** o marca su inicio, pero eso no impide cerrar la ventana. **Guardar en el audio…** escribe LRC y fines en los tags, con confirmación y respaldo. **Borrar tiempos…** quita todos los tiempos de la letra activa y, si los tiene, del audio; conserva el texto y los encabezados, y pide confirmación. Exportar se habilita cuando hay al menos una línea con tiempo.

Si el audio ya trae letra, **Editar y sincronizar…** abre esa letra para revisarla. Al guardar se crea una copia manual; el tag original no se toca hasta pulsar **Guardar en el audio…**. **Usar letra del audio** vuelve a la original y **Usar letra manual** regresa a la copia.

**Exportar .lrc…** guarda la letra activa como archivo para llevarla a KumbiaTag. Los fines manuales viajan en el JSON de tiempos del sidecar y del comentario del audio; el LRC estándar conserva los inicios.

## Qué se guarda y qué no

- La ficha, los parámetros, los **perfiles tipográficos por familia** y la **letra manual** se guardan solos en **`<audio>.kumbia.json`**, al lado del archivo de música.
- **El audio no se toca automáticamente.** Solo **Guardar en el audio…** escribe la letra y los tiempos en los tags, con confirmación y copia `<audio>.kumbia-bak`.
- Si borras el `.kumbia.json`, la próxima apertura vuelve a leer todo de los tags. Si usaste **Guardar en el audio…**, la letra y los fines también se recuperan del propio archivo.
- El tamaño y la posición del logo se guardan en el proyecto, por canción y formato. `%APPDATA%\EditorVideoKumbia\plantillas.json` solo se lee para abrir proyectos viejos; **Restablecer valores…** y el reset del logo borran esa entrada de compatibilidad.

Detalle en [13 · Modelo de datos](../especificacion/13-modelo-de-datos.md).

## Formatos de salida

| Formato | Resolución | Uso |
|---|---|---|
| Horizontal | 1920×1080 | videos del canal |
| Vertical | 1080×1920 | shorts y reels |

30 fps por defecto; 60 fps duplica los fotogramas y sirve para piezas cortas, no para videos largos.

Hay **11 plantillas visibles: 6 horizontales y 5 verticales**. Las tres de la familia **Gradiente** (Horizontal Foto derecha, Horizontal Foto izquierda y Vertical Foto superior) usan fondo degradado, foto integrada, letra protagonista y metadatos debajo. La familia **Editorial** (Horizontal y Vertical) usa superficies planas de tres colores, panel de foto, metadatos en fila y letra central; la horizontal conserva imagen editorial, la vertical no reserva región de imagen y lleva el logo sobre la foto. Chicha conserva tres horizontales visibles (Pizarra, Polaroid y Cartel) y sus tres verticales; `T1`, `T5_SPLIT` y `T6_ASIMETRICA` solo se conservan para proyectos viejos. Cambiar de formato filtra el selector y conserva la plantilla y la composición de cada orientación; la elección se guarda por canción.

La línea activa se pinta con un **barrido de karaoke** de izquierda a derecha. Se puede cambiar a **resaltado completo** desde el selector «Resaltado». La letra se dibuja recta y uniforme, sin rotaciones ni tamaños por palabra; el estilo sólido no lleva contorno. «Líneas visibles» manda: con **Activa y siguiente** solo se ven la actual y la próxima; durante un hueco se muestra la próxima, no la anterior.

## Cuánto tarda

En el equipo de escritorio (Ryzen 5 5600X):

| Pieza | Tiempo aproximado |
|---|---|
| Tema de 4 minutos a 1080p | ~50–65 segundos |
| Short de 30 segundos | ~10 segundos |
| Rockola de 45 minutos | ~12 minutos (extrapolado; la rockola no existe todavía) |

La previsualización es instantánea porque se compone a la resolución de pantalla. Las cifras completas y sus equipos están en [41 · Rendimiento](41-rendimiento.md).

## Desde la consola

```powershell
cargo run -p kumbia-cli -- help
cargo run -p kumbia-cli -- lyrics "fixtures/cancion.mp3"
cargo run -p kumbia-cli -- preview "fixtures/cancion.mp3" --t 42
cargo run -p kumbia-cli -- lint "fixtures/cancion.mp3" --max 24
cargo run --release -p kumbia-cli -- render "fixtures/cancion.mp3" --from 26 --seconds 8
```

`render` y `preview` siempre con `--release`: en debug el motor es ~100× más lento.

## Cuando algo sale mal

| Síntoma | Qué hacer |
|---|---|
| «Este audio no tiene letra» | El tag no tiene LRC. Usa **Editar y sincronizar…**, en la pestaña **Letra** del inspector, para escribirla y sincronizarla en la app |
| «No encuentro ffmpeg» | Pulsa **Instalar FFmpeg** en el aviso de la app |
| La exportación no avanza | Cancela y revisa que el destino no esté abierto en otro programa |
| La previsualización se ve vacía | Mueve el cabezal: al abrir se coloca antes de la primera línea |
| La letra se ve chica | Es la línea: el ajuste automático reduce el tamaño para que entre (ver [42](42-escribir-la-letra.md)) |
| «Listo con avisos: …» | Alguna capa no se pudo dibujar; el aviso dice cuál. El video existe, pero conviene revisar la causa |
| El sidecar avisa de una copia `.bak` | El proyecto guardado estaba dañado o era de otra versión; se usaron los tags |

## Limitaciones conocidas

- **Sin gestión de plantillas en la interfaz.** Las 14 viajan dentro del programa; retocarlas exige recompilar.
- **Sin detección automática de letra.** Si el tag no tiene LRC, hay que escribir la letra manualmente o no habrá video.
- **La escritura en el audio es explícita y según formato.** La letra manual vive en el sidecar; **Guardar en el audio…** intenta el LRC estándar y el comentario de tiempos, y avisa si el contenedor no lo permite. El corte de líneas largas se resuelve al renderizar.
- **En horizontal la portada se recorta automáticamente**, salvo en las Gradiente horizontales, que permiten encuadre manual.
- **T3 y T3_PIZARRA pueden dejar la mitad inferior vacía**; es composición de la plantilla.

La lista completa está en [05 · Deuda técnica](../producto/05-deuda-tecnica.md).

## Relacionado

- [02 · Interfaz](../producto/02-interfaz-y-flujo.md) — cada control.
- [42 · Escribir la letra](42-escribir-la-letra.md) — largos y cortes.
- [41 · Rendimiento](41-rendimiento.md) — tiempos y equipos.
- [13 · Modelo de datos](../especificacion/13-modelo-de-datos.md) — qué se guarda.
