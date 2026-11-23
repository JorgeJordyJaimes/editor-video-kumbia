# Plantillas 9:16 — shorts

> **Actualizado:** el **estilo y la paleta** salen siempre de `docs/estilo-chicha.md`.
> Las referencias de este archivo aportan **posiciones** (imagen arriba, título, barra, letra abajo), no estilo.
> Por eso T3 **sí puede** ser "cartel": la estructura vertical del reproductor, vestida de chicha.

## Referencias recibidas

- **S1 "About You"** — foto de cielo con un **panel de tarjeta** redondeado a la derecha (contorno blanco) que contiene: onda tipo Spotify, portada circular, título/artista, progreso `0:27 / 3:21`, controles, y la letra pequeña alineada arriba. Letra claramente chica (el usuario lo señala).
- **S2 "House of Memories"** (la favorita) — **foto del artista a sangre, arriba y a todo el ancho**, título grande encima, pestaña "Song lyrics", stack de 3 líneas (anterior / activa en negrita / siguiente), progreso `1:42 / 2:44`, controles. Todo dentro de un marco de teléfono flotando sobre textura. Escala de grises.
- **S3 "Perayaan Mati Rasa"** — **mancha de color verde que se mueve** derivada del color de la portada; cabecera con fecha/clima/contador; portada enmarcada tipo polaroid; título y artista; progreso; controles; **dos estrofas completas** de letra; firma al pie.

## Lo que se adopta

- **Composición vertical común: imagen arriba a sangre → título/artista → barra de progreso → letra abajo.**
- **Imagen principal grande y a lo ancho** (S2). Resuelve el "no siempre es la portada": la ranura acepta portada, foto del cantante o del grupo.
- **Color de fondo derivado de la imagen**, como **mancha orgánica en movimiento** (S3). Confirma RF-14 y le suma animación propia.
- **Stack de letra de 3 líneas** (S2) = exactamente la opción B ya decidida.
- **Escala de grises** como parámetro de estilo (S2), opcional.

## Lo que se descarta (y por qué)

| Elemento | Motivo |
|---|---|
| Botones de transporte (play, skip, shuffle, repeat, corazón) | Aparecen en las tres referencias, pero en un video no son funcionales: son una mentira que ocupa el 10% del cuadro y come zona segura. Ya descartados en 16:9. |
| Letra pequeña en la parte baja (S1) | El propio usuario la descarta: ilegible en teléfono. |
| Marco de teléfono dentro del teléfono (S2) | Duplica el marco, reduce todo un 20% y envejece rápido. Se conserva la composición, no el mockup. |
| Cabecera fecha/clima/`page 153 of 365` (S3) | Recurso de diario personal ajeno; no aporta a un canal de música. |
| Watermarks y créditos ajenos (`Part of RUANG EDIT`, `Art Design by...`) | Branding de otros. |
| **"Shorts = T2 (cartel)"** | **Se descarta mi propia apuesta.** Las referencias muestran que el reproductor vertical funciona y es lo que el usuario prefiere. Los shorts son una **tercera familia: T3.** |

## T3 "Player vertical" — esqueleto

```
┌─────────────────────┐
│                     │
│   IMAGEN A SANGRE   │  ~38% alto
│   (portada / foto)  │
│  TÍTULO DEL TEMA    │  encima o debajo de la imagen
│  ARTISTA / AÑO      │
├─────────────────────┤
│  ▁▂▃▅▇▅▃▂▁  01:12   │  barra compacta
├─────────────────────┤
│   letra anterior    │  atenuada
│   LETRA ACTIVA      │  grande
│   letra siguiente   │  atenuada
│                     │
│         [wordmark]  │
└─────────────────────┘
   ↑ zona segura: ~15% inferior y ~10% derecha libres
```

- **La letra NO va al pie.** Las tres referencias la ponen justo donde la interfaz de Shorts la tapa. El bloque sube y deja la franja inferior libre.
- **La letra necesita ≥ 40% de la altura** para ser legible en 9:16; el resto se reparte entre imagen, título y barra.
- **Ficha reducida** en vertical: título + artista + año. Sello/catálogo/BPM no caben; quedan en 16:9 y en la app.

## Sistema de tres familias (síntesis)

Las tres comparten un mismo principio: **un panel de contenido sobre un fondo que respira.**

| Familia | Formato | Panel | Fondo |
|---|---|---|---|
| T1 Reproductor | 16:9 | panel lateral + artwork | artwork duplicado y difuso |
| T2 Cartel | 16:9 / candidato | pizarra negra | collage de papeles |
| T3 Player vertical | 9:16 | tarjeta vertical / imagen a sangre | mancha de color derivada, en movimiento |

Tronco común: stack de letra, barra con progreso y tiempos, wordmark, datos desde tags.

## Pendiente

- ~~Fragmento del tema~~ → **manual**, lo elige el usuario ("la parte pegajosa es conocimiento del género"). El editor debe permitir marcar entrada/salida sobre la onda y ver el resultado en 9:16 al instante.
- ~~Mancha de color obligatoria~~ → **parámetro** on/off, junto a fondo quieto.
- ~~Escala de grises~~ → **descartada**. El canal es color (referencia chicha).
- ~~Stack de 3 líneas vs estrofa completa~~ → **3 líneas**, coherente con opción B.
- **Tiempo en la barra del short:** ¿tiempo absoluto del tema (`1:42 / 4:05`) o tiempo del clip (`0:12 / 0:30`)? Recomendación: absoluto, es coherente con la ficha y ubica al espectador.

## Nota de coherencia

Las referencias de T1 eran casi todas desaturadas/editoriales, pero la identidad del canal es color (chicha). Resolución: **T1 conserva la estructura sobria y toma la paleta del artwork** (RF-14). El blanco y negro no es estilo del canal; si aparece, es porque la portada lo es.
