# Raíl instrumental universal — diseño

> **Revisión 2 (2026-12-09):** la capa visual elegida pasó del raíl a un
> **ecualizador vivo**. La mecánica de `Display::Instrumental`, los timestamps,
> el cierre, la compatibilidad y las pruebas se mantienen. Donde este documento
> diga «raíl», léase «ecualizador»: barras que pulsan con el BPM y se llenan con
> el progreso del interludio, con una línea base y un playhead para conservar la
> lectura de duración. Las variantes por familia se aplican a esas barras.

Fecha: 2026-12-09
Estado: propuesto, pendiente de aprobación
Dueño del tema: motor de render (`kumbia-render`) y máquina de estados (`kumbia-core`)

## 1. Intención

Los pasajes instrumentales marcados con `♪` deben tener una representación propia, visible y dinámica en **todas** las plantillas. Hoy algunas familias dejan el área de letra en blanco y otras muestran una nota estática solo si el hueco supera un umbral. El espectador debe ver durante todo el interludio un componente que represente el intervalo y su avance, y que desaparezca justo cuando empieza el siguiente verso.

La referencia visual aportada sirve por su concepto —una línea de tiempo que permanece y avanza—, no para copiar su interfaz.

## 2. Hallazgos del código actual

- `Template.note` es `false` en `EDITORIAL_H/V` y `DISCOGRAFIA_H/V/RETRATO`; además `Skin::embedded_for` deja `note_svg = None` para esas familias. `draw_note` retorna sin dibujar nada.
- `Display::Gap` solo muestra la nota si el hueco supera `note_threshold_ms`: `max(8 s, 2,5 × mediana)`. Un interludio explícito de 5 s también queda invisible.
- `Display::Gap` ya trae `since_ms` y `until_ms`; una marca `♪` ya se guarda como `CueKind::Instrumental`. Los datos necesarios existen y no hay que tocar el editor ni inventar tiempos.
- `draw_note` dibuja un raster de la piel y le aplica un pulso; no representa progreso ni se adapta a familias sin `note.svg`.
- El renderizado de preview y export comparten `Renderer::compose`, así que un componente del motor aparece en ambos sin caminos paralelos.

## 3. Objetivos

- Un componente visual único, dibujado por el motor, que represente un pasaje instrumental durante todo su intervalo.
- Progreso calculado con `since_ms`/`until_ms`; sin tiempos inventados.
- Visible en las 14 plantillas, horizontales y verticales, en preview y export.
- Estilos derivados de la familia, no excepciones por plantilla.
- Mantener el editor de timestamps y el contrato LRC actuales.
- Si no existe el timestamp del siguiente verso, mostrar un modo indeterminado, no una duración falsa.
- Sustituir la línea de letra durante el interludio: la siguiente línea aparece recién cuando empieza.

## 4. No objetivos

- No cambiar la forma de insertar o guardar notas instrumentales.
- No agregar tiempos por palabra ni estimar el inicio del siguiente verso.
- No mostrar el raíl en la intro automática (antes del primer verso) si no hay una marca explícita.
- No duplicar el tiempo transcurrido: la barra global ya lo muestra.
- No convertir el raíl en una línea de letra ni reutilizar `line_art`.

## 5. Anti-objetivos

- Un `match` por `template.id` o un asset nuevo por plantilla.
- Depender de `note.svg` para que el interludio exista.
- Un componente estático que no represente avance.
- Un modo indeterminado que invente una duración o una barra llena.
- Que el componente tape la letra activa o la siguiente línea.

## 6. Enfoques considerados

### A. Raíl de tiempo universal con variantes por familia (elegido)

Una línea de tiempo con relleno progresivo, playhead y rótulo, dibujada por el motor. La familia cambia la piel (trazo, color, tipografía, ornamento), no la lógica. Funciona aunque la plantilla no tenga `note.svg`.

Ventajas: compatible con todo, legible, adaptable, un solo camino de datos.
Costes: definir 3–4 variantes visuales y sus pruebas.

### B. Ecualizador vivo

Barras o puntos que pulsan con el BPM y se llenan. Muy musical, pero menos preciso para leer la duración y más propenso a competir con la letra.

### C. Tarjeta de interludio

Una píldora centrada con icono, rótulo y barra. Clara y fácil de adaptar, pero se siente como un aviso, no como un recorrido temporal.

Decisión: **A**, con el pulso y el ornamento musical como capas opcionales de algunas familias. La tarjeta y el ecualizador quedan descartados como forma principal.

## 7. Contrato de tiempo y estados

Se separa el interludio explícito del hueco automático. En `kumbia-core::timeline`:

```text
Display::Instrumental {
    since_ms: i64,
    until_ms: Option<i64>,
}

Display::Gap {
    since_ms: i64,
    until_ms: i64,
    show_rail: bool,
}
```

Reglas:

1. **El cierre gana sobre un interludio o un hueco, nunca sobre un verso que todavía se canta.** Si `duration_ms > OUTRO_MS` y `t_ms >= duration_ms - OUTRO_MS`, un `Gap`, `Instrumental` o `Tail` se convierte en `Tail { outro: true }`. Si hay un verso activo, se respeta completo y el cierre empieza al terminar. Así `compose` conserva intactas todas sus capas de cierre (pantalla final, sticker, wordmark y progreso) sin cortar la última frase.
2. **Un pasaje explícito es una sola unidad.** Una o más marcas `♪` consecutivas forman un único interludio:
   - `since_ms` = fin efectivo del verso anterior (`cue_end_ms`); si no hay verso anterior, `start_ms` de la primera marca.
   - `until_ms` = inicio de la siguiente `CueKind::Lyric`, **saltando** otras marcas instrumentales. Si no existe, `until_ms = None`.
   - No aplica el umbral de 8 s: una marca explícita siempre se muestra.
   - Si no hay siguiente verso, el raíl queda indeterminado hasta el cierre.
3. **El hueco previo a la marca pertenece al pasaje.** `cue_end_ms` recorta el verso contra la marca con ~500 ms de margen. Ese tramo no es un `Gap` ordinario: cuando el siguiente cue es instrumental y `t_ms >= cue_end`, `display_at` devuelve `Display::Instrumental { since: cue_end, until: siguienteLyric }`. El raíl arranca al terminar el verso, no se reinicia en la marca y nunca muestra la línea posterior antes de tiempo.
4. **Hueco automático sin marca.** Sigue produciendo `Display::Gap`:
   - `show_rail = next_start - end >= note_threshold_ms`.
   - Si `show_rail`, el raíl usa `since = end`, `until = next_start`.
   - Si no, se conserva el comportamiento actual de la línea siguiente.
   - Si el `next` de ese hueco es una marca instrumental, manda la regla 3.
5. **Intro.** El hueco automático antes del primer verso sigue sin raíl (la apertura es de la ficha y la portada). Si el primer cue es una marca explícita, el raíl empieza en `start_ms` de esa marca; el tramo anterior no se pinta.
6. **Cola.** `Display::Tail` sin outro usa el raíl indeterminado desde `since_ms`. El outro conserva la prioridad de la regla 1.
7. **Marcas cortas.** No hay piso de duración: una marca explícita siempre dibuja el raíl. Si el intervalo dura menos de 600 ms, se dibuja estático y completo, sin animación de entrada, para que no parpadee ni deje un hueco en blanco.
8. `Display::shows_note()` se reemplaza por `shows_rail()`; las pruebas actuales se actualizan.

## 8. Componente visual

### 8.1 Geometría común

- Se dibuja dentro de la región `lyric` de la plantilla, sin invadir la ficha, la portada ni la barra de progreso.
- `ancho = lyric.w`, con márgenes internos; `centro_y = lyric.y + lyric.h * 0.52`.
- Composición: rótulo pequeño arriba, raíl debajo, playhead sobre el relleno.
- El rótulo se rasteriza una vez y se cachea; el raíl y el playhead son formas vectoriales por frame.
- Escala tipográfica y grosor derivados de `lyric.h`, con mínimos para vertical.

### 8.2 Progreso

- `progress = clamp((t_ms - since_ms) / (until_ms - since_ms), 0, 1)`.
- Relleno de izquierda a derecha; el playhead acompaña el extremo del relleno.
- Entrada: 250 ms de fade + desplazamiento mínimo.
- Salida: 200 ms de fade antes de `until_ms`; el siguiente verso entra con su anticipación normal.
- Sin `until_ms`: modo indeterminado, un pulso/latido recorre el raíl sin llenarlo; no hay porcentaje ni duración inventada.
- Pulso de BPM opcional y sutil, solo en familias expresivas (chicha/cinematográfica); editorial y discografía priorizan la lectura.

### 8.3 Variantes por familia

Se elige por `Template.family` resuelta, con fallback por `glossy`/`backdrop`:

- **Chicha / musical:** raíl grueso con contorno, relleno en el degradado de la paleta activa, ornamento `note.svg` pequeño si existe, puntos o mini-ecualizador. Rótulo `INTERLUDIO` o `PASAJE INSTRUMENTAL` en la fuente de letra.
- **Lyrics / cinematográfica:** raíl fino con halo suave, playhead luminoso, entrada envolvente, rótulo en versalitas con la fuente de interfaz. Sin nota raster obligatoria.
- **Editorial:** regla fina, relleno en `editorial.accent`, rótulo pequeño en mayúsculas y sin ornamentos. Debe verse limpio y tipográfico.
- **Discografía / glossy:** raíl sobre vidrio oscuro, acento `glossy_accent`, rótulo en versalitas y tres barras discretas; convive con el reproductor sin taparlo.

La familia solo elige una `InstrumentalStyle`; el dibujo, el progreso y los tiempos son los mismos.

### 8.4 Texto y duplicación

- Rótulo corto: «PASAJE INSTRUMENTAL» en editorial/discografía/cinematográfica; «INTERLUDIO» en chicha.
- No se imprime tiempo transcurrido ni total: el relleno y la barra global ya lo representan.
- Si el ancho es muy chico (vertical angosto), se permite solo el icono/raíl, sin rótulo.

## 9. Integración en el renderer

- `Renderer` guarda solo la **familia visual** (`InstrumentalStyle`) resuelta desde `Template.family` al construirse; esa familia no cambia durante la vida del renderer.
- Los **colores, fuentes y acentos no se congelan en `new`**: se leen en el momento de dibujar desde `look`, `editorial`, `lyric_font` y `ui_font`, porque `pipeline.rs` aplica `with_look`, `with_editorial`, `with_lyric_font` y `with_cinematic_fonts` después de `Renderer::new`. Así el raíl usa la paleta y el acento elegidos, no los defaults.
- `draw_lyrics`:
  - `Display::Instrumental { since_ms, until_ms }` llama a `draw_instrumental_rail`.
  - `Display::Gap { show_rail: true, .. }` también llama a `draw_instrumental_rail`.
  - Durante ambos no se dibujan las líneas anterior/siguiente: el raíl ocupa el área.
  - `Display::Gap { show_rail: false, .. }` conserva el comportamiento actual.
  - `Display::Tail` sin outro usa el raíl indeterminado.
- `draw_note` y `draw_outro` se conservan solo para el cierre si la piel tiene nota; el raíl no depende de ellos.
- `Template.note` deja de ser la puerta de visibilidad. Se mantiene como permiso del ornamento `note.svg` para no romper manifiestos; el raíl existe siempre. `Skin.note_svg = None` ya no implica silencio.
- No se agregan parámetros de UI: el estilo se deriva de la familia. Si más adelante se quiere elegir variante, se expone un parámetro de plantilla, no un caso especial.

## 10. Compatibilidad y migración

- No hay migración de sidecar ni de LRC.
- Los proyectos existentes ya tienen marcas `♪`; al abrirlos aparecen con el raíl.
- Los huecos automáticos largos siguen mostrando el raíl; los cortos siguen sin mostrarlo.
- Ninguna plantilla necesita un asset nuevo. `note.svg` sigue siendo opcional.
- El preview y el export usan el mismo `Renderer::compose`.

## 11. Pruebas

En `kumbia-core`:

- Marca `♪` con siguiente verso produce `Display::Instrumental` con `since`/`until` correctos.
- Marca `♪` sin siguiente verso produce `until_ms = None`.
- Marca explícita de 5 s se muestra (no aplica el umbral de 8 s).
- El tramo entre el fin del verso y la marca forma parte del mismo pasaje y usa `since = cue_end`.
- Dos marcas `♪` consecutivas forman un solo pasaje hasta la próxima letra, sin reiniciar el raíl.
- Hueco automático corto sigue con `show_rail = false`; largo con `true`.
- Intro automática sigue sin raíl; intro con marca explícita empieza en la marca.
- Un interludio que cruza los últimos `OUTRO_MS` devuelve `Tail { outro: true }` y no se traga el cierre.
- `Tail` sin outro se dibuja como indeterminado; `outro` conserva prioridad.
- Marca explícita menor de 600 ms se muestra estática, sin hueco en blanco.

En `kumbia-render`:

- Las 14 plantillas componen un frame instrumental sin quedar en blanco.
- Editorial y Discografía lo muestran aunque `note = false` y `note_svg = None`.
- El relleno avanza entre dos instantes del mismo interludio.
- El playhead está dentro del raíl y no invade la ficha/progreso.
- Sin `until_ms` no hay división por cero ni relleno inventado.
- La siguiente línea no aparece durante el interludio; aparece al cruzar `until_ms`.
- En layouts de 3 líneas tampoco se dibuja la línea anterior durante el raíl.
- Los estilos resuelven por familia en todo el catálogo y usan la paleta/acento vivos.

## 12. Decisiones cerradas y margen del builder

Decisiones cerradas en este documento:

- **Contexto anterior:** en layouts de 3 líneas no se dibuja la línea anterior durante el raíl. El raíl es el protagonista y evita competencia visual.
- **Umbral explícito:** no hay piso de duración. Toda marca `♪` se ve; las menores de 600 ms se dibujan estáticas para evitar parpadeo.
- **Marcas consecutivas:** forman un solo pasaje; `until` salta marcas hasta la próxima letra.
- **Hueco previo a la marca:** se fusiona con el pasaje; el raíl arranca al terminar el verso anterior.
- **Outro:** tiene prioridad absoluta sobre cualquier raíl.
- **Pulso:** solo en familias expresivas; editorial/discografía quedan estáticos con relleno. Evita el “wobble” decorativo.

Queda como criterio del builder, sin cambiar la arquitectura:

- Rótulo exacto: «PASAJE INSTRUMENTAL» en familias limpias y «INTERLUDIO» en chicha.
- Medidas, pesos y colores exactos de cada variante.
- Caché del rótulo y orden de dibujo.

## 13. Lo que queda al builder

- Elegir medidas exactas, colores y pesos dentro de cada variante.
- Decidir la caché del rótulo y el orden de dibujo.
- Escribir las pruebas de render con muestras de píxeles o una API de geometría del raíl.
- Ajustar el contrato `Template.note` en la documentación dueña si corresponde.
- Verificar visualmente en 16:9 y 9:16, claro/oscuro, con y sin portada.
