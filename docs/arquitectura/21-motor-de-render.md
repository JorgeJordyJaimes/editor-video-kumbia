# 21 · Motor de render

> Documento del motor. Responde **cómo se decide qué se dibuja en cada instante y cómo se convierte en un MP4**.
> El contrato de letra está en [12](../especificacion/12-contrato-lrc.md); la identidad, en [30](../identidad/30-estilo-chicha.md); las mediciones, en [41](../operacion/41-rendimiento.md).

## Máquina de estados temporales

Una función pura (`kumbia_core::timeline`) decide, para cada instante, en cuál de estos estados está el video:

| Estado | Cuándo | Qué se dibuja |
|---|---|---|
| **Activo** | `t` cae dentro de la duración estimada del verso | Línea activa con tratamiento completo; anterior y siguiente atenuadas |
| **Hueco** | el verso terminó y falta el siguiente | Nada, o la **nota** si el hueco es largo |
| **Cola** | ya no hay más versos | Nota hasta los últimos 8 s; después, **cierre** con wordmark grande |
| **Idle** | no hay letra sincronizada | Solo fondo, ficha y portada |

### Cómo se estima la duración de un verso

El LRC no guarda el fin de cada línea. Se combinan dos señales:

- la **mediana de los intervalos** entre inicios, que representa el ritmo;
- el **largo del texto**: `max(800 ms, caracteres × 170 ms)`.

Se toma el mayor de los dos y se recorta **500 ms antes del verso siguiente**. La nota debe entrar **después** de que la frase termina, nunca antes. Si el intervalo es menor de 900 ms, el verso dura hasta el siguiente.

### Cuándo entra la nota

- Umbral: `max(8 s, 2,5 × mediana de intervalos)`.
- Se mide el **hueco real** (`siguiente_inicio − fin_estimado`), no el intervalo entre inicios. Medir entre inicios hacía parpadear la nota en frases largas (ver [D-T07](../historial/51-decisiones-tecnicas.md#d-t07)).
- La **intro no muestra nota**: antes del primer verso la pantalla es de la ficha y la portada. Está fijado por prueba.
- Una marca instrumental explícita (`♪`) nunca se dibuja como texto: entra en la misma lógica de hueco.

### Cierre

Los últimos **8 s** del tema son el cierre: la última línea se desvanece y aparece el wordmark grande al centro. El logo de esquina y el sticker `LETRA` se apagan: cada dato, una vez.

## Capas de un fotograma

`Renderer::compose(t)` compone siempre en el mismo orden:

1. **Fondo** compuesto una sola vez (pizarra, collage, marco) y copiado con `memcpy`.
2. **Portada** con su marco (*framed*, *bleed* o *polaroid*), ficha y título. En vertical, la portada se encuadra con un punto focal y zoom; en horizontal, el recorte es *cover* centrado.
3. **Letra:** anterior atenuada, activa con tratamiento, siguiente atenuada; o nota/cierre según el estado.
4. **Barra de progreso** con onda y tiempos.
5. **Sticker `LETRA`** (solo horizontal) y **logo de esquina** (salvo en el cierre).

La portada se dibuja **quieta**. El zoom lento (`still`/`breathe`) se retiró con el selector de la interfaz; no hay animación de portada en ninguna plantilla.

### Fondo y foto cinematográficos

Las plantillas **Gradiente** usan `backdrop: gradient`:

- El fondo se genera con un degradado lineal oscuro y un resplandor radial. En `auto`, extrae **dos acentos** de la portada agrupando los píxeles por tono y ponderando por saturación; el acento primario tiñe el degradado y el secundario el resplandor. También hay presets manuales (`violeta`, `azul`, `rojo`, `naranja`, `verde`, `neutro`) y el modo `manual` con dos colores libres.
- `backdrop_intensity` regula la presencia del degradado (0.15–1; 0.6 es el valor neutro) y `backdrop_direction` la dirección de la luz (`diagonal`, `vertical`, `horizontal`, `diagonal_inv`). Los colores manuales solo aplican en modo `manual`: elegir un preset después no deja el fondo pegado a los colores anteriores.
- La foto usa `artwork_style: cinematic`: se recorta a su región y se funde el borde que da al texto (izquierda o derecha) y el pie, para que no parezca un rectángulo pegado.
- `ficha_style: cinematic` dibuja los metadatos en blanco/gris, debajo de la letra.
- `progress_style: cinematic` sustituye la onda por una línea fina con tiempos discretos.
- `framing: true` habilita el punto focal y el zoom en horizontal; en vertical ya estaban disponibles. El encuadre se guarda **por formato**: `artwork_focus_*`/`artwork_zoom` para 9:16 y `artwork_h_*` para 16:9.
- La letra se compone con `lyric_size` (0.6–1.6), `lyric_weight` (`normal`/`semibold`/`bold`), `lyric_color`, `lyric_align` (`left`/`center`/`right`), `lyric_line_height`, `lyric_lines` (1–3 bloques) y `lyric_gap`. El tamaño se acota a la región y el alto de la línea se ajusta a la caja, así que subirlo no invade la ficha. El grosor se simula con `feMorphology` porque las fuentes empaquetadas traen una sola cara.

### Fondo editorial

La familia **Editorial** usa `backdrop: editorial`. El fondo no sale de un SVG de pizarra: lo compone el renderizador con tres colores planos (`editorial_bg`, `editorial_support`, `editorial_accent`).

- **Panel de foto:** el color de apoyo ocupa el lateral izquierdo (16:9) o la banda superior (9:16). La foto se dibuja a sangre dentro de su región, sin máscara; el panel queda como margen de color.
- **Bloque principal:** el color de fondo ocupa el resto. Una línea fina de acento separa los dos bloques.
- **Detalles:** retícula de puntos, aro del vinilo detrás de la portada y un cuadrado de acento discreto. Ninguno depende de datos de la canción.
- **Disco:** `cover` es la región de la portada; se compone con un vinilo oscuro, un aro de apoyo, un aro de acento y la imagen elegida encima. `editorial_cover_scale` cambia su tamaño; `editorial_show_cover` lo oculta. Si no hay imagen, no se reserva un marco vacío.
- **Artista:** `meta.artist` se dibuja sobre el panel (arriba en 16:9, al pie del panel en 9:16). `editorial_show_artist` lo oculta. Es el único lugar del cuadro donde aparece el artista.
- **Metadatos:** `ficha_style: editorial` convierte título, álbum, sello y año en una fila horizontal repartida; el artista no se repite. La ficha `minimal` deja título y año; `hidden` no dibuja la fila.
- **Reproductor:** `progress_style: editorial` dibuja un glifo de pausa, los tiempos y una línea con el tramo escuchado en acento. Va al pie, lejos de la letra.
- **Tinta:** el texto sobre el fondo y sobre el panel se deriva del contraste entre fondo y apoyo (oscuro o claro), sin un cuarto control de color.
- **Letra:** en esta familia va recta; en estilo sólido no lleva contorno. El acento pinta la línea activa; `lyric_color: auto` toma el acento.
- **Sin ruido:** `note: false`, `sticker: false` y sin región `wordmark`; el cierre no dibuja nota ni logo.

## Tipografía y estilos

- **Dos roles:** display (títulos, stickers) y letra (legible). La misma familia, distinto tratamiento.
- **Pesos reales:** las familias editoriales y cinematográficas viajan con sus caras reales (Montserrat 400–900, Sora 400–800, Space Grotesk 400–700, Manrope 400–800, DM Sans 400–900, League Spartan 400–900 y Archivo Black 400). El SVG declara `font-weight` y `fontdb` elige la cara; si la familia elegida no tiene ese peso, se usa la cara más cercana. En la familia Editorial los roles usan 900 (artista), 800/700 (letra), 700 (título), 600/500 (metadatos) y 500 (tiempos).
- **Presentación limpia:** la letra activa se dibuja recta y uniforme, sin rotación por carácter ni tamaños de palabra distintos. El estilo sólido no lleva contorno; el barrido sigue marcando el avance. En los huecos, «Líneas visibles» decide si se muestra la próxima o la anterior.
- **Espaciado:** `lyric_tracking` ajusta `letter-spacing` en la línea de letra; `lyric_line_height` y `lyric_gap` completan el ritmo vertical.
- **Estilos de la activa:**
  - `gradient`: relleno degradado, contorno y sombra de color.
  - `solid`: color plano.
  - `neon`: halo y relleno claro.
  - `shadow`: sombra dura tipo imprenta.
- **Paletas:** chicha, fuego, lima, océano, violeta, dorado, cine. Afectan degradado, sombra, contorno, subrayado y título vertical.
- **Subrayado:** pincelada dibujada, línea fina o ninguno.
- **Entrada:** la línea activa aparece en su posición definitiva, sin fundido ni desplazamiento vertical.

### Barrido de karaoke

La línea activa se compone en dos capas con la **misma textura**:

1. La línea completa, atenuada al 20 %, que muestra lo que falta cantar.
2. La misma línea recortada por ancho según `active_line_progress`, que se pinta a plena opacidad.

El progreso va de 0 a 1 entre el inicio del verso y su fin estimado (el mismo que usa la máquina de estados). No hay tiempos por palabra en el LRC: el recorte avanza por **ancho del texto** y, si el render partió la línea en dos renglones, el avance se reparte por **caracteres** para respetar el orden de lectura: primero arriba, después abajo. El corte entre renglones se busca en el hueco real de filas vacías del raster, no por una altura fija, para que el escalado no lo confunda.

El parámetro `highlight` elige entre `wipe` (barrido) y `full` (toda la línea cambia a la vez).

El subrayado crece con el progreso; deja de aparecer de golpe al entrar.

### Ajuste y corte de línea

Si una línea no entra en su región, se escala. Si para entrar tendría que encogerse **más de un 22 %** (`scale < 0,78`), se parte en dos renglones con `kumbia_core::lyrics::split_line`, la misma regla que usa `kumbia lint`.

La letra sigue viviendo en el archivo sin partir: el corte es una decisión de render, no del LRC.

## Tubería a FFmpeg

```
plan → Renderer (1920×1080 o 1080×1920)
     → compose(t) por fotograma
     → rawvideo RGBA por stdin
     → libx264 -preset medium -crf 16 -pix_fmt yuv420p
     → AAC 192k + faststart
     → out.mp4
```

- **Una sola pasada de composición por fotograma.** Las capas estáticas y las líneas se cachean en memoria.
- **Calidad:** `-crf 16` y `-preset medium` para conservar logos, texto pequeño y degradados en un televisor FHD. El audio no cambia.
- **Progreso:** se emite cada 24 fotogramas.
- **Cancelación:** cada 24 fotogramas; al cancelar se mata FFmpeg y se borra el archivo a medias.
- **Audio que termina antes:** se cuentan los **fotogramas escritos** y se comparan con los pedidos; la UI avisa en vez de reportar un éxito falso.
- **stderr** se drena en un hilo aparte para que FFmpeg nunca se bloquee por un pipe lleno.

El detalle de los caminos de error está en [23 · Integridad](23-integridad-y-errores.md).

## Determinismo

- Fuentes **empaquetadas** (nunca del sistema, salvo que el usuario elija `system:`; ver [05 §7](../producto/05-deuda-tecnica.md)).
- Sin aleatoriedad: las irregularidades de la línea activa se derivan del texto.
- Sin reloj: todo se calcula desde `t_ms`.
- Parámetros y plantilla fijos.

Mismo proyecto + misma versión = mismo video. Es la base de NFR-08 y de cualquier A/B.

## Lo que el motor no hace

- No reproduce video: la previsualización compone fotogramas a pedido.
- No paraleliza: un hilo basta para el presupuesto medido ([D-P12](../historial/50-decisiones-de-producto.md#d-p12)).
- No escribe en el audio ni en el LRC: la escritura de tags es una acción explícita de la app, no del motor.
- No inventa tiempos ni líneas; usa los inicios/fines que recibe.

## Relacionado

- [12 · Contrato LRC](../especificacion/12-contrato-lrc.md) — de dónde salen los cues.
- [14 · Contrato de plantilla](../especificacion/14-contrato-de-plantilla.md) — de dónde salen las regiones.
- [22 · Previsualización](22-previsualizacion.md) — el mismo motor a otra resolución.
- [41 · Rendimiento](../operacion/41-rendimiento.md) — cuánto tarda.
