# 32 · Referencias 16:9

> Documento de diseño. Registra **qué se tomó y qué se descartó** de las referencias horizontales. Aporta posiciones y estructuras, **no estilo**: el estilo sale de [30](30-estilo-chicha.md).
> El resultado actual está en [31 · Catálogo](31-catalogo-de-plantillas.md): T1, T2, T5_SPLIT y T6_ASIMETRICA.

## Lectura general

Las referencias no son estilos distintos: son **interfaces de reproductor**. Portada + metadatos + una columna de contenido + una barra inferior. La idea que las unifica:

> **El video se ve como un reproductor de álbum, y la lista de temas se sustituye por la letra.**

Eso conecta con la dirección documental de KumbiaTag y le da al canal una identidad que no es «neón genérico».

## R1 — ODDISEE, *People Hear What They See*

**Se adopta**

- Portada cuadrada grande a la izquierda y **la misma portada duplicada, ampliada y desenfocada** como fondo ambiental.
- Fondo oscuro, marco fino alrededor de la portada.
- Título del tema sobre la barra inferior, no arriba.

**Se descarta**

- Título del álbum duplicado en la parte superior.
- Botones de play, anterior/siguiente y volumen: en un video no aplican.
- Barra de progreso lisa, sin onda.

**Se adapta**

- La lista de temas de la derecha pasa a ser **la columna de letra**.

## R2 — Benjamin Clementine, *#42*

**Se adopta**

- **Barra de reproducción con onda de audio, tiempo transcurrido y duración total.** Es el elemento más querido por el usuario.
- Cabecera con `ARTISTA / AÑO` en versalitas pequeñas.
- Título del tema grande, en dos líneas, con número de pista.
- Panel derecho oscuro como zona de contenido; ahí va la letra.

**Se descarta**

- Botones de play, volumen y «back».
- Segunda columna de texto fantasma a la derecha: ruido.

## R3 — Obscura's Somnia

**Se adopta**

- **Asimetría deliberada:** panel claro lateral con tipografía grande y arte ocupando el resto.
- Titular en dos pesos, muy grande, alineado a la izquierda del panel claro.
- Riel lateral angosto con elementos mínimos.

**Se descarta / en duda**

- Barra de transporte minimalista: aceptable, pero inferior a R2.
- Letra cruzando el límite del panel y «pisando» el arte. **Regla: la letra vive dentro de su panel, nunca encima del artwork** ([D-P04](../historial/50-decisiones-de-producto.md#d-p04)).

## R4 — Oasis, edición japonesa (obi)

**Solo contexto.** La banda vertical con información recuerda la franja lateral japonesa; se usa como referencia cultural, no como diseño. **No se adopta.**

## R5 — *Is Love Enough?* (portada + vinilo saliendo)

**Se adopta**

- Bloque de texto bajo la imagen, con aire y jerarquía tipográfica.

**Se descarta**

- **Portada con vinilo asomando:** muy visto, el usuario no lo quiere.
- En 16:9 el texto bajo la imagen deja el cuadro muy vacío. Funciona en cuadrado o vertical, no en horizontal.

## Esqueleto que se materializó en T1

```
┌───────────────────────────────────────────────────────────┐
│                                                            │
│   ┌──────────────┐        ARTISTA / AÑO                    │
│   │              │                                          │
│   │   PORTADA    │        01 — TÍTULO DEL TEMA             │
│   │   (cuadrada) │                                          │
│   └──────────────┘        ─────────────────────────────     │
│                            letra activa (color pleno)       │
│   [fondo / collage]        siguiente (atenuada)             │
│                                                            │
│   ▁▂▃▅▇▅▃▂▁▂▃▅▇  01 — TÍTULO        01:12 / 04:05          │
└───────────────────────────────────────────────────────────┘
```

De este esqueleto salieron:

- **T1**: la versión base, con pizarra y collage.
- **T6_ASIMETRICA**: la variante de R3, panel claro y portada grande.
- **T5_SPLIT**: el panel dividido de Clementine, con arte a sangre.
- **T1_PIZARRA** y **T1_POLAROID**: el mismo esqueleto con otro vestido.

No se expusieron tres variantes de color como parámetro: el layout no se negocia por video. Lo que cambia entre plantillas es la estructura y el vestido, no un ajuste de color.

## Familia T2 — Cartel tipográfico

Referencias: dos carteles con estética de **cartel chicha limeño / collage de calle**. Sin artwork, sin interfaz: la tipografía es el video.

**Qué la define**

- Fondo de **collage de papeles rotos y fluorescentes**.
- **Panel central negro** tipo pizarra, con marco pintado a mano.
- Letra **rotulada a mano**: degradado, contorno grueso, sombra de extrusión, rotación leve, palabras sin línea base común.
- Líneas vecinas arriba/abajo en gris manuscrito: el mismo stack de letra, en otro idioma visual.
- **Ficha como stickers recortados**.
- Barra de progreso pintada a mano con tiempos.
- Controles dibujados: decorativos, no funcionales.

**Lo que aporta**

1. Elimina la dependencia del artwork: si no hay portada, hay video.
2. Identidad cultural real, no neón genérico.
3. Escala a 9:16 casi sin cambios.
4. La ficha se resuelve como sticker, sin bloque de texto.

**Costo / límite**

- El rotulado a mano se automatiza con fuente display + degradado + contorno + rotación: se acerca al 80 %, no al 100 %.
- Exige un set de fondos reutilizables.
- No hay color extraído del artwork: la paleta es de plantilla ([D-P01](../historial/50-decisiones-de-producto.md#d-p01)).

## Reglas que sobrevivieron

| Regla | Dónde se cumple hoy |
|---|---|
| Barra inferior permanente con onda y tiempos, sin controles | RF-29 y RF-30; [21](../arquitectura/21-motor-de-render.md) |
| La letra nunca se superpone al artwork | [D-P04](../historial/50-decisiones-de-producto.md#d-p04) |
| Ficha permanente y tolerante a datos faltantes | RF-15 a RF-17 |
| Wordmark fijo en todos los videos | RF-18 |
| Stack activa + siguiente | RF-11 y RF-12 |
| Plantilla = valores fijos + pocos parámetros | [14](../especificacion/14-contrato-de-plantilla.md) |

## Lo que quedó descartado

- Extracción de color de la portada (D-P01).
- Fondo ambiental obligatorio: se retiró con las plantillas ambientales; el contrato `ambient_artwork` queda reservado, sin uso actual.
- Controles de transporte dibujados.
- La variante «texto bajo la imagen» en 16:9 (R5).

## Relacionado

- [30 · Estilo](30-estilo-chicha.md) — la paleta y la tipografía.
- [31 · Catálogo](31-catalogo-de-plantillas.md) — las plantillas resultantes.
- [33 · Referencias 9:16](33-referencias-9x16.md) — el equivalente vertical.
