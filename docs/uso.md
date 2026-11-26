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
2. **Mover el cabezal** — la barra bajo la previsualización recorre todo el tema y el fotograma se actualiza al instante.
3. **Revisar la ficha** — título, artista, álbum, año, BPM, sello y catálogo. Lo que falte simplemente no se dibuja; no hay huecos ni rótulos vacíos.
4. **Elegir formato** — `16:9` para el canal, `9:16` para shorts.
5. **Ajustar parámetros** — nivel de ficha, si la portada respira, 30 o 60 fps.
6. **Elegir el fragmento** — *Desde* y *Duración*. Para un short, unos 30 segundos desde el coro.
7. **Exportar…** — eliges dónde guardar. La barra muestra el avance real y hay botón de cancelar.
8. **Abrir video** — reproduce el resultado con el reproductor del sistema.

## Qué se guarda y qué no

- Los cambios de ficha y parámetros se guardan solos en **`<audio>.kumbia.json`**, al lado del archivo de música.
- **El audio y sus etiquetas nunca se tocan.** La app solo lee de ellos.
- Si borras el `.kumbia.json`, la próxima apertura vuelve a leer todo de los tags.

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

- **No reproduce solo.** Se previsualiza moviendo el cabezal, no hay botón de play continuo.
- **Solo dos plantillas.** `T1` horizontal y `T3` vertical. `T2` (cartel) y las rockolas son fase 2.
- **Sin detección automática de letra.** Si el tag no tiene LRC, no hay video.
- **Sin gestión de plantillas en la interfaz.** Las plantillas viajan dentro del programa.
