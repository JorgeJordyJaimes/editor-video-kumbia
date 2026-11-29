# Cómo se usa

> Guía breve para el uso diario. La especificación completa vive en `docs/`.

## Qué es

Una aplicación de escritorio que convierte **una canción con su letra sincronizada** en un video terminado, con la identidad visual del canal. Abres el audio, ajustas la ficha, eliges formato y exportas.

**No es un editor de video.** No hay timeline libre, ni cortes manuales, ni efectos por clip. Hay plantillas: la canción entra por un lado y el video sale por el otro.

## Requisitos

| Cosa | Detalle |
|---|---|
| Sistema | Windows 11 de 64 bits |
| FFmpeg | **En el PATH**. La app lo detecta al arrancar y avisa si falta |
| Audio | MP3, FLAC, M4A o WAV **con la letra en el tag** |
| Letra | Sincronizada en formato LRC, como la escribe KumbiaTag |

Si falta FFmpeg, se puede abrir y previsualizar igual, pero no exportar. Se instala con `winget install Gyan.FFmpeg` y hay que reiniciar la aplicación.

## Cómo se arranca

Con el instalador, desde el menú Inicio. Desde el código, **en la raíz del repositorio**:

```powershell
npm run dev
```

Si lo ejecutas dentro de `apps/desktop` también funciona, pero **desde la raíz del repositorio no hay `package.json` para la app**: los atajos están en el `package.json` de la raíz y apuntan a `apps/desktop`.

## El flujo normal

1. **Elegir canción…** — abre el diálogo y lee el archivo.
   La app muestra cuántos versos encontró y cuántos están sincronizados. Si el archivo no tiene letra, lo dice y no deja exportar.
2. **Previsualizar y recorrer** — el botón de play (o la barra espaciadora) reproduce el audio sincronizado con el video, y el deslizador bajo el cuadro permite saltar a cualquier instante al instante.
3. **Revisar la ficha** — artista, título, álbum, sello y año. Lo que falte simplemente no se dibuja; no hay huecos ni rótulos vacíos.
4. **Elegir formato** — `16:9` para el canal, `9:16` para shorts.
5. **Ajustar parámetros** — diseño (14 plantillas, filtradas por formato), nivel de ficha, si la portada respira, tipografía, estilo de letra, paleta, subrayado y 30 o 60 fps.
6. **Elegir el fragmento** — *Desde* y *Hasta* (por defecto abarca todo el tema). Para un short, marca un fragmento de unos 30 segundos desde el coro.
7. **Exportar…** — eliges dónde guardar. La barra muestra el avance real y hay botón de cancelar.
8. **Abrir video** — reproduce el resultado con el reproductor del sistema.

También hay dos ajustes de detalle: el **volumen** se controla junto al deslizador de posición, y **«Ajustar logo…»** permite arrastrar el logo del canal sobre la previsualización. Ese ajuste es global para la plantilla: queda guardado para todas las canciones que la usen.

## Qué se guarda y qué no

- Los cambios de ficha y parámetros se guardan solos en **`<audio>.kumbia.json`**, al lado del archivo de música.
- **El audio y sus etiquetas nunca se tocan.** La app solo lee de ellos.
- Si borras el `.kumbia.json`, la próxima apertura vuelve a leer todo de los tags.

## Cómo escribir la letra

El motor ajusta el tamaño de la letra para que entre, así que **más caracteres = letra más chica**. La columna mide la mitad del cuadro y el tamaño se reduce de forma proporcional.

| Caracteres | Resultado |
|---|---|
| hasta 24 | tamaño completo, máximo impacto |
| 25–30 | ~15 % más chica, todavía bien |
| 31–40 | hasta 40 % más chica |
| más de 40 | parece subtítulo de noticiero |

**Regla: una línea, una respiración.** Si no la puedes cantar de un aire, son dos líneas.

Al partir, en este orden:

1. **Después de un signo** (`, . ? ! …`), si deja las dos mitades equilibradas.
2. **Antes de una conjunción o preposición** (`que`, `y`, `pero`, `para`, `con`, `sin`, `de`, `en`, `a`, `por`).
3. **En el espacio más cercano al centro.**

Nunca separes un artículo de su sustantivo, una preposición de su objeto, ni un nombre propio. Apunta a que ninguna mitad pase del 60 % del total.

En **9:16** sé más estricto: 18–20 caracteres. La letra compite con la portada y el cuadro es más angosto.

### Revisar antes de exportar

En la ventana: **botón «Revisar letra»**. Lista las líneas que pasan del límite con el corte que va a aplicar el video, y al tocar una salta a ese momento para verlo.

**No hay nada que activar.** El renderizador parte solo las líneas que, para entrar, tendrían que encogerse más de un 22 %. Se dibujan en dos renglones con el mismo tratamiento y el tamaño se mantiene grande. Tu archivo no se modifica.

Aun así, escribirlas ya cortadas en KumbiaTag es mejor: cada línea partida lleva su propio tiempo, así que la sincronización es más fina y el panel queda vacío.

```powershell
cargo run -p kumbia-cli -- lint "fixtures/cancion.mp3" --max 24
```

La misma revisión, desde la consola.

## Formatos de salida

| Formato | Resolución | Uso |
|---|---|---|
| Horizontal | 1920×1080 | videos del canal |
| Vertical | 1080×1920 | shorts y reels |

30 fps por defecto. 60 fps duplica los fotogramas: sirve para piezas cortas, no para videos largos.

## Cuánto tarda

En el equipo de escritorio (Ryzen 5 5600X):

| Pieza | Tiempo aproximado |
|---|---|
| Tema de 4 minutos a 1080p | ~40 segundos |
| Rockola de 45 minutos | ~12 minutos |
| Short de 30 segundos | ~10 segundos |

La previsualización es instantánea porque se compone a media resolución.

## Cuando algo sale mal

| Síntoma | Qué hacer |
|---|---|
| «Ese archivo no tiene letra» | El tag no tiene LRC. Sincronízalo en KumbiaTag y vuelve a abrirlo |
| «No encuentro ffmpeg» | Instálalo y reinicia la app |
| La exportación no avanza | Cancela y revisa que el destino no esté abierto en otro programa |
| La previsualización se ve vacía | Mueve el cabezal: al abrir se coloca antes de la primera línea |
| La letra se ve chica en un tema largo | Es la línea; el ajuste automático reduce el tamaño para que entre |

## Limitaciones conocidas

- **Sin gestión de plantillas en la interfaz.** Las 14 plantillas (7 en 16:9 y 7 en 9:16) viajan dentro del programa; retocarlas exige recompilar.
- **Sin detección automática de letra.** Si el tag no tiene LRC, no hay video.
- **La app no escribe el LRC ni ningún tag del audio.** El corte de líneas largas se resuelve al renderizar, no en el archivo.
