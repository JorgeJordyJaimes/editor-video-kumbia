# 33 · Referencias 9:16

> Documento de diseño. Registra **qué se tomó y qué se descartó** de las referencias verticales. Aporta posiciones, no estilo: el estilo sale de [30](30-estilo-chicha.md).
> El resultado actual está en [31 · Catálogo](31-catalogo-de-plantillas.md): la familia T3.

## Referencias recibidas

- **S1 «About You»** — foto de cielo con un **panel de tarjeta** redondeado a la derecha (contorno blanco): onda tipo Spotify, portada circular, título/artista, progreso `0:27 / 3:21`, controles y letra pequeña alineada arriba. La letra es claramente chica; el propio usuario lo señala.
- **S2 «House of Memories»** (la favorita) — **foto del artista a sangre, arriba y a todo el ancho**, título grande encima, pestaña «Song lyrics», stack de tres líneas (anterior / activa en negrita / siguiente), progreso `1:42 / 2:44`, controles. Todo dentro de un marco de teléfono flotando sobre textura. Escala de grises.
- **S3 «Perayaan Mati Rasa»** — **mancha de color verde que se mueve** derivada de la portada; cabecera con fecha/clima/contador; portada enmarcada tipo polaroid; título y artista; progreso; controles; **dos estrofas completas**; firma al pie.

## Lo que se adopta

- **Composición vertical común: imagen arriba a sangre → título/artista → barra de progreso → letra abajo.**
- **Imagen principal grande y a lo ancho** (S2). La ranura acepta portada, foto del cantante o del grupo.
- **Stack de letra de tres líneas** (S2): exactamente la opción ya decidida para 16:9.
- La **mancha de color** como recurso opcional: se adoptó la idea, pero **no está implementada**; hoy el fondo es pizarra.

## Lo que se descarta (y por qué)

| Elemento | Motivo |
|---|---|
| Botones de transporte (play, skip, shuffle, repeat, corazón) | No son funcionales en un video: ocupan el 10 % del cuadro y comen zona segura |
| Letra pequeña en la parte baja (S1) | El usuario la descarta: ilegible en teléfono |
| Marco de teléfono dentro del teléfono (S2) | Duplica el marco, reduce todo un 20 % y envejece rápido |
| Cabecera fecha/clima/`page 153 of 365` (S3) | Recurso de diario personal ajeno; no aporta a un canal de música |
| Watermarks y créditos ajenos | Branding de otros |
| **«Shorts = T2 cartel»** | Se descarta la apuesta inicial: el reproductor vertical funciona y es lo que el usuario prefiere ([D-P03](../historial/50-decisiones-de-producto.md#d-p03)) |
| Escala de grises como estilo (S2) | El canal es color; el blanco y negro queda como foco en listas, no como estilo general ([D-P11](../historial/50-decisiones-de-producto.md#d-p11)) |

## T3 «Player vertical» — esqueleto

```
┌─────────────────────┐
│                     │
│   IMAGEN A SANGRE   │  ~38 % alto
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
   ↑ zona segura: ~15 % inferior y ~10 % derecha libres
```

- **La letra NO va al pie.** Las tres referencias la ponen justo donde la interfaz de Shorts la tapa; el bloque sube y deja la franja inferior libre.
- **El diseño pedía ≥40 % de la altura para la letra.** Varias plantillas actuales quedan en 25–30 % (`lyric.h`), y por eso la composición vertical sigue en revisión ([05 §21](../producto/05-deuda-tecnica.md)).
- **Ficha reducida** en vertical: título + artista + año. Sello, catálogo y BPM no caben; quedan en horizontal y en la app.

## Cómo se resolvió cada duda

| Duda inicial | Resolución |
|---|---|
| Fragmento del tema | **Manual**: lo elige el usuario. La parte pegajosa es conocimiento del género; el editor permite marcar entrada y salida y ver el resultado al instante |
| Mancha de color obligatoria | **Parámetro on/off**, junto a fondo quieto |
| Escala de grises | **Descartada** como estilo; el canal es color |
| Stack de 3 líneas vs. estrofa completa | **3 líneas**, coherente con RF-11 |
| Tiempo en la barra: absoluto o del clip | **Absoluto** (`1:42 / 4:05`): ubica al espectador y es coherente con la ficha |
| ¿La barra se mantiene en vertical? | **Sí, compacta**, respetando la zona segura |

## Las tres familias (síntesis)

Las tres comparten un principio: **un panel de contenido sobre un fondo que respira**.

| Familia | Formato | Panel | Fondo |
|---|---|---|---|
| T1 Reproductor | 16:9 | panel lateral + artwork | pizarra o collage |
| T2 Cartel | 16:9 | pizarra negra | collage de papeles |
| T3 Player vertical | 9:16 | tarjeta vertical / imagen a sangre | pizarra o portada ambiental |

Tronco común: stack de letra, barra con progreso y tiempos, wordmark, datos desde tags.

## Lo que quedó pendiente en el diseño

- La composición vertical deja la mitad inferior vacía en varias plantillas: es criterio de composición, no un bug ([05 §21](../producto/05-deuda-tecnica.md)).
- En horizontal el encuadre de la portada es automático; en vertical hay punto focal y zoom manuales.

## Relacionado

- [30 · Estilo](30-estilo-chicha.md) — la identidad.
- [31 · Catálogo](31-catalogo-de-plantillas.md) — las tres verticales.
- [32 · Referencias 16:9](32-referencias-16x9.md) — el equivalente horizontal.
- [D-P03](../historial/50-decisiones-de-producto.md#d-p03) — por qué T3 es player y no cartel.
