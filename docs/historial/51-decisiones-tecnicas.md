# 51 · Decisiones técnicas

> Documento de correcciones. Registra **qué estaba mal, qué se hizo y por qué**, para que el motivo sobreviva al diff. Las decisiones de producto están en [50](50-decisiones-de-producto.md); el orden cronológico, en [52](52-cronologia.md).
> Cada entrada tiene un ancla `#d-tNN`.

## Ronda 1 — auditoría de producto (2026-11-28)

<a id="d-t01"></a>
### D-T01 · Mover el logo restablecía estilo, paleta y subrayado

- **Antes:** `currentParams()` enviaba solo cinco de los ocho campos; el backend declara los otros con `#[serde(default)]`, así que al soltar el logo aplicaba `gradient/chicha/brush`, redibujaba y **los escribía en el sidecar**.
- **Ahora:** `currentParams()` devuelve los ocho campos y es la única fábrica de parámetros: autoguardado y arrastre usan el mismo objeto completo.
- **Por qué:** es el clásico «objeto parcial donde el backend espera uno completo». El `default` es correcto para tolerar sidecars viejos; lo incorrecto era llamarlo desde la UI viva.

<a id="d-t02"></a>
### D-T02 · El panel «Revisar letra» moría tras el primer uso

- **Antes:** el cierre añadía una clase CSS `hidden` sin llamar a `dialog.close()`; la apertura llamaba `showModal()` sin quitarla. Cerrar con el botón dejaba el diálogo invisible pero **atrapando el foco**; cerrar con clic en el fondo lo dejaba nativamente abierto y el siguiente `showModal()` lanzaba `InvalidStateError`.
- **Ahora:** un solo mecanismo de cierre, el nativo: `closeLint()` llama a `dialog.close()`. El `<dialog>` cerrado ya está oculto por defecto.
- **Por qué:** mezclar cierre nativo con visibilidad CSS son dos fuentes de verdad para el mismo estado.

<a id="d-t03"></a>
### D-T03 · Exportar usaba parámetros viejos; cerrar perdía la última edición

- **Antes:** el autoguardado tiene 400 ms de retardo y nada forzaba esa escritura pendiente. Exportar dentro de la ventana perdía el último cambio en el MP4; cerrar lo perdía del sidecar.
- **Ahora:** Exportar hace `flushSave()` y la ventana escucha `onCloseRequested` para volcar antes de cerrar (con `core:window:allow-close`).
- **Por qué:** un autoguardado con retardo necesita barreras explícitas en cada acción que dependa del estado guardado y en cada salida.

<a id="d-t04"></a>
### D-T04 · Tubería FFmpeg: cuatro fallos en el spawn

- **Antes:**
  1. `-shortest` hacía salir a FFmpeg con estado 0 tras cortar el video: se devolvía `Ok` con los fotogramas **pedidos** y estadísticas falsas.
  2. `stderr` iba a un pipe que nadie leía hasta el final: con >64 KB de errores, FFmpeg se bloqueaba y el export **colgaba para siempre**.
  3. El MP4 roto solo se borraba al cancelar; si FFmpeg moría solo, quedaba basura.
  4. La ruta de salida iba sin `--`: un archivo `-clip.mp4` se interpretaba como opción.
- **Ahora:** se cuentan los fotogramas **escritos** (`frames_expected`); stderr se drena en un hilo; `remove_partial()` limpia en todo camino de error; `--` antes del destino; al cancelar se hace `kill()`.
- **Por qué:** es el único lugar que puede colgarse para siempre, y con la bandera de exportación tomada, bloqueando toda exportación futura.

<a id="d-t05"></a>
### D-T05 · `fps` sin cota: render de facto infinito

- **Antes:** cualquier `u32` era aceptado; el pipeline solo hacía `fps.max(1)`. Un sidecar con `fps: 4000000000` producía billones de fotogramas.
- **Ahora:** `clamp(1, 240)` en `apply_params`, `export_clip` y `pipeline`; también se acotan `t_ms` y `x`/`y` del logo en el borde IPC.
- **Por qué:** lo que entra desde JS o un archivo editable a mano no es confiable. En release un pánico dentro del lock de exportación aborta el proceso: cada pánico alcanzable por entrada es grave.

<a id="d-t06"></a>
### D-T06 · Parser LRC: cuatro vías de pérdida silenciosa

| Caso | Antes | Ahora |
|---|---|---|
| BOM UTF-8 | El corchete entraba dentro del texto cantado | Se salta al extraer marcas; se conserva al escribir |
| Multi-marca | La segunda marca se descartaba: el coro no volvía | Cada marca es un verso; el parcheo consume el grupo |
| Encabezado falso `[Verse 1: Intro]` | Se tragaba cualquier `[...:...]` | Lista blanca de encabezados estándar |
| Marca malformada `[12:70.00]` | El corchete se cantaba | Se aparta; nunca se convierte en tiempo |
| Overflow | Pánico en debug / tiempo envuelto en release | Aritmética `checked` con tope absoluto |

- **Por qué:** el LRC es el único dato que la app no puede regenerar. Cada caso era una entrada legítima que se degradaba sin síntoma. Todos tienen prueba de ida y vuelta.
- **Decisión asociada:** `[offset:]` no se aplica ([D-P10](50-decisiones-de-producto.md#d-p10)).

<a id="d-t07"></a>
### D-T07 · La nota parpadeaba en huecos realmente cortos

- **Antes:** `show_note` se decidía con el intervalo entre **inicios**. Una frase de 7,6 s con el siguiente verso a 9 s tenía un hueco real de 1,3 s y encendía la nota un instante.
- **Ahora:** se mide el hueco real (`siguiente_inicio − fin_estimado`) con `>=` unificado. El hueco inicial nunca muestra nota, y está fijado por prueba.
- **Por qué:** contradecía la motivación explícita de `NOTE_MIN_GAP_MS`; el test nuevo fallaba contra el código viejo.

<a id="d-t08"></a>
### D-T08 · Sidecar corrupto: silencio y luego destrucción

- **Antes:** un `.kumbia.json` dañado caía a defaults **sin aviso**, y el primer autoguardado lo pisaba. Un `schema` futuro se aceptaba sin transformar.
- **Ahora:** se avisa, se respalda a `.bak` antes de que nada lo pise y se rechazan schemas distintos de 1 con un mensaje legible.
- **Por qué:** «silencioso y destructivo» es la peor combinación para un archivo del usuario. Antes de sobrescribir algo dudoso, respaldar.

<a id="d-t09"></a>
### D-T09 · Detalles de UX de escritorio

| Cambio | Antes |
|---|---|
| Barra espaciadora con `event.repeat` | Mantenerla pulsada alternaba play/pausa ~30 veces/s |
| Flag `scrubbing` | El reproductor reescribía la posición mientras el usuario arrastraba |
| `catch` en promesas (diálogos, `openPath`, `cancel_export`, `listen`) | Fallos invisibles, sin feedback |
| `aria-label` en el botón de play y en los deslizadores | Glifos sin nombre accesible |

## Ronda 2 — deuda de la ronda 1 (2026-11-28)

<a id="d-t10"></a>
### D-T10 · La geometría de plantilla ahora se hace cumplir

- **Antes:** `validate` solo comprobaba que las regiones cupieran. El logo podía vivir encima de la ficha, la letra, el título o la barra; la zona segura no la respetaba nadie; un manifiesto podía declarar `fps: 4000000000`.
- **Ahora:** se rechazan solapes del `wordmark` con `ficha/lyric/title/progress`, se exige dentro de la zona segura y `fps` en `1..=240`. Se corrigió la geometría real de T2, T5_SPLIT, T3 y las verticales que entonces existían (hoy retiradas).
- **Por qué:** «cada dato aparece una sola vez» es la regla número 1; ahora la garantiza el validador, no la buena voluntad del manifiesto. El test del catálogo audita todas las plantillas vigentes.

<a id="d-t11"></a>
### D-T11 · El compositor ya no se calla las capas perdidas

- **Antes:** la cadena de `.ok()?` podía evaporar portada, ficha, título, una estrofa o la onda sin que preview ni export dijeran nada.
- **Ahora:** el renderer acumula hasta 8 degradaciones distintas y las devuelve en `RenderStats.warnings`; la ventana muestra «Listo con avisos» y la CLI `aviso:`.
- **Por qué:** un video «exitoso» sin una estrofa, publicado sin que nadie lo sepa, es peor que un error.

<a id="d-t12"></a>
### D-T12 · Desbordes del stack de letra

- **Antes:** la línea siguiente partida en dos se pintaba aunque no cupiera (en T3 caía sobre el logo); la anterior partida se metía dentro de la activa.
- **Ahora:** ambas se omiten con aviso cuando no caben. Con las regiones corregidas, el caso normal sigue mostrándolas.
- **Por qué:** ningún elemento se dibuja fuera de su región; la marca del canal no vuelve a quedar debajo de la letra.

<a id="d-t13"></a>
### D-T13 · WYSIWYG de verdad entre las puertas

- **Antes:** `kumbia preview` resolvía ficha/estilo/tipografía por su cuenta, mientras `kumbia render` leía el manifiesto. La posición del logo ajustada en la ventana no existía para la CLI: mismo proyecto, dos videos.
- **Ahora:** `manifest_look()` es el único punto de decisión de ficha/portada/estilo/paleta/subrayado/tipografía, y lo usan `render` y `preview`. La posición del logo vive en `kumbia_render::overrides`, compartida.
- **Por qué:** dos formas de resolver lo mismo son dos formas de contradecirse. La A/B entre CLI y ventana solo vale si ambas ven el mismo proyecto.
- **Límite:** la grieta de los parámetros no declarados se cerró en [D-T20](#d-t20); la tipografía por defecto, en [D-T21](#d-t21). Queda la excepción `system:` ([05 §7](../producto/05-deuda-tecnica.md)).

<a id="d-t14"></a>
### D-T14 · La CLI ya no traga errores de tipeo

- **Antes:** `--from 2O` renderizaba desde 0 con éxito; `--fps 25` renderizaba aunque el manifiesto declarara `[30, 60]`; el help mentía sobre los defaults.
- **Ahora:** cada flag numérico valida y explica qué llegó; el fps se valida contra la plantilla; el help dice la verdad; `preview` reporta la causa real.
- **Por qué:** el objetivo de la CLI es la automatización; un clip equivocado con exit 0 es peor que un error.

<a id="d-t15"></a>
### D-T15 · `kumbia-tags`: fin de los datos fabricados

- **Antes:** un frame guardado como binario se formateaba con `Debug` y el filtro de dígitos podía fabricar un BPM o un año desde basura.
- **Ahora:** los frames binarios se descartan; solo se lee texto. El comentario describe la búsqueda real (`ItemKey::Lyrics`).
- **Por qué:** un dato documental fabricado es peor que un dato ausente; el sistema está diseñado para tolerar lo que falta.

<a id="d-t16"></a>
### D-T16 · El candado ya no muere con un pánico

- **Antes:** un pánico dentro del `Mutex` de sesión envenenaba el candado y todos los comandos devolvían `poisoned lock` hasta reiniciar.
- **Ahora:** `lock_session` recupera el dato con `into_inner()`.
- **Por qué:** el pánico ocurre antes de escribir; quedarse sin app entera por precaución era el peor de los dos males.

## Correcciones anteriores (fase 1)

<a id="d-t17"></a>
### D-T17 · El verso anterior se duplicaba con el activo

- **Antes:** `previous_of()` consultaba `active_at(start − 1)`, pero `active_at` suma 150 ms de anticipación y volvía a encontrar el verso que empezaba.
- **Ahora:** retrocede `start − ANTICIPATION_MS − 1`.
- **Por qué:** la anticipación es correcta para la línea activa; usarla sin corregirla para la anterior producía el mismo verso dos veces.

<a id="d-t18"></a>
### D-T18 · El crash de `tiny-skia` en debug

- **Antes:** al abrir un audio, la ventana moría con `0xc0000409` (`STATUS_STACK_BUFFER_OVERRUN`) sin mensaje. `tiny-skia` 0.11 tiene un `debug_assert!(false)` en `scan/hairline_aa.rs` que salta con trazos de menos de un píxel; a 800×450 el borde de 2 px se convierte en 0,83 px.
- **Ahora:** `[profile.dev.package."*"]` con `opt-level = 2` y `debug-assertions = false` para dependencias. Nuestro código conserva sus aserciones.
- **Por qué:** no era nuestro bug, pero bloqueaba el desarrollo. Efecto secundario: la previsualización en debug dejó de ser ~100× más lenta.

<a id="d-t19"></a>
### D-T19 · La documentación tiene un dueño por tema

- **Antes:** once documentos con solapes: dos bitácoras, requerimientos duplicados en los anexos, un `AUDITORIA.md` que mezclaba descripción, checklist e historial, y referencias cruzadas a medias.
- **Ahora:** [un índice](../README.md), un tema por documento y contratos con dueño único. Las páginas se citan por ruta y por ID (`RF-*`, `NFR-*`, `D-P*`, `D-T*`).
- **Por qué:** un documento que repite un contrato se convierte en una segunda fuente de verdad y tarde o temprano miente.

<a id="d-t20"></a>
### D-T20 · Fuera de T1, el export ignoraba estilo, paleta y subrayado

- **Antes:** la ventana aplicaba estilo, paleta y subrayado siempre al preview, pero `export_clip` solo actualizaba las claves que el manifiesto declaraba. Solo T1 las declaraba: en las otras 8, elegir Neón / Fuego / Línea fina cambiaba el preview y el MP4 salía con `gradient/chicha/brush`. Además, preview y export resolvían el look por caminos distintos (`with_look` vs `manifest_look`), que es lo que permitió la divergencia.
- **Ahora:** `apply_ui_params` vuelca ficha, portada, estilo, paleta, subrayado y tipografía en el manifiesto; `build_preview` y `export_clip` pasan por `manifest_look`. Hay prueba con T3 (que no declara esos parámetros) y un preview real con paleta Fuego y estilo Neón.
- **Por qué:** dos mapeos de los mismos parámetros son dos formas de contradecirse. «Lo que ves es lo que exportas» no puede depender de qué claves declaró el manifiesto.

<a id="d-t21"></a>
### D-T21 · La CLI y la app no coincidían en la tipografía por defecto

- **Antes:** `manifest_look` pasaba `None` si el manifiesto no declaraba `font`, y `resolve_lyric_font(None)` caía a **Sniglet**. La ventana inyecta `font` y arranca con **Lilita One**. El mismo proyecto producía dos tipografías según la puerta.
- **Ahora:** el fallback de `manifest_look` es `"lilita_one"`; app y CLI coinciden. `LyricFont::default()` sigue siendo Sniglet como red de seguridad para un identificador inválido, pero no es el camino del producto.
- **Por qué:** el default del producto vive en `manifest_look`, no en el `Default` de la biblioteca. Así la elección es explícita, está en un solo lugar y tiene prueba.

<a id="d-t22"></a>
### D-T22 · El formato vertical se redujo a tres plantillas

- **Antes:** ocho verticales (T3, T3_AMBIENTE, T3_ASIMETRICA, T3_CARTEL, T3_EDITORIAL, T3_PIZARRA, T3_POLAROID, T3_SPLIT) fragmentaban el estilo y el mantenimiento.
- **Ahora:** quedan **T3**, **T3_PIZARRA** y **T3_CARTEL**. Se retiraron las otras cinco carpetas, sus entradas del catálogo y sus pieles embebidas. El catálogo total pasa de 14 a 9.
- **Por qué:** tres diseños cubren el vertical sin obligar a elegir entre variantes que comparten casi todo. Las contrapartes de los horizontales que se quedaron sin par apuntan a T3.

<a id="d-t23"></a>
### D-T23 · El logo se colocaba con la región del formato anterior

- **Antes:** `project.wordmark` se cargaba al abrir la canción y no se actualizaba al cambiar de formato. El botón «Ajustar logo» colocaba el recuadro con la región del horizontal (arriba a la derecha) sobre el vertical.
- **Ahora:** `apply_params` devuelve la región resuelta de la plantilla activa; el autoguardado actualiza `project.wordmark` y el botón espera ese guardado antes de colocar el recuadro. El ajuste manual sigue siendo global por plantilla.
- **Por qué:** la región del logo es parte de la plantilla, no del proyecto de la canción. Leerla del estado viejo era usar coordenadas de otro diseño.

<a id="d-t24"></a>
### D-T24 · La portada dejó de animarse

- **Antes:** el selector ofrecía `still`/`breathe`, el sidecar guardaba `params.artwork` y algunos manifiestos traían `breathe` por defecto.
- **Ahora:** el selector y el campo desaparecieron. Los manifiestos no declaran `artwork` y la portada se dibuja quieta en todas las plantillas. Un sidecar viejo con el campo sigue abriendo: se ignora.
- **Por qué:** era un ajuste que no cambiaba la identidad y añadía una decisión por video. La quietud es el comportamiento único.

<a id="d-t25"></a>
### D-T25 · «Revisar letra» salió de la interfaz

- **Antes:** botón, diálogo nativo, comando Tauri `lint_lyrics`, estilos y lógica en la ventana.
- **Ahora:** se eliminó todo el circuito de la UI. La comprobación sigue en la consola (`kumbia lint`) y en `kumbia_core::lyrics::split_line`, que es la regla que usa el render.
- **Por qué:** el panel duplicaba una herramienta que ya existe en la CLI y añadía superficie de UI. La letra se revisa antes de exportar desde la consola.

<a id="d-t26"></a>
### D-T26 · Barrido de karaoke en la línea activa

- **Antes:** la línea activa aparecía completa de una vez, con un fundido de entrada.
- **Ahora:** se compone una capa atenuada de la línea completa y encima la misma textura recortada por ancho. El progreso va de 0 a 1 entre el inicio y el fin estimado del verso; si el render partió la línea en dos renglones, el avance se reparte por caracteres para respetar el orden de lectura. El subrayado crece con el progreso.
- **Por qué:** KumbiaTag ya usa este enfoque con el mismo LRC de línea; no hacen falta tiempos por palabra. La prueba de `active_line_progress` fija el 0/0,5/1 y el preview de T3 se revisó en PNG.

<a id="d-t27"></a>
### D-T27 · El barrido de dos renglones pintaba ambos a la vez

- **Antes:** el corte entre renglones se decidía comparando la altura del raster con el tamaño de fuente. Al escalar una línea larga, dos renglones podían quedar por debajo de ese umbral y el barrido se aplicaba al bloque completo: se coloreaban los dos a la vez.
- **Ahora:** `row_split` busca el **hueco real de filas vacías** del raster y corta ahí; el renglón superior se completa antes de empezar el inferior. La proporción entre renglones se calcula por caracteres.
- **Por qué:** el hueco es independiente del escalado y del tamaño de fuente. Un umbral de altura no podía distinguir «dos renglones pequeños» de «uno grande».

<a id="d-t28"></a>
### D-T28 · Selector entre barrido y resaltado completo

- **Antes:** el barrido era el único comportamiento; el resaltado completo anterior se perdió.
- **Ahora:** `params.highlight` guarda `wipe` o `full`. La ventana lo inyecta como parámetro de aplicación, `manifest_look` lo resuelve y `Renderer` elige el modo. Por defecto: `wipe`.
- **Por qué:** son dos formas válidas de presentar la misma letra y el usuario quiere elegir por video sin tocar el manifiesto.

<a id="d-t29"></a>
### D-T29 · El logo manual chocaba con el validador de la plantilla

- **Antes:** mover el logo guardaba la posición, pero al reparsear la plantilla `Template::validate` rechazaba el logo por invadir la zona segura. El preview no se actualizaba y el logo quedaba en su sitio.
- **Ahora:** `overrides::apply` marca la plantilla como `manual_wordmark`; la validación se salta solape y zona segura, y `set_wordmark` acota la posición al cuadro según el tamaño real de la región. Durante el arrastre, `preview_wordmark` mueve el logo en el compositor en memoria y devuelve el fotograma; al soltar se guarda. La prueba de overrides verifica que un logo fuera de la zona segura es válido tras el ajuste manual.
- **Por qué:** la regla de zona segura protege los manifiestos; una posición elegida a mano con la previsualización delante es una decisión explícita. Sin el flag, la función que existía desde el principio era inutilizable.

<a id="d-t30"></a>
### D-T30 · Portada propia y encuadre vertical

- **Antes:** la portada salía solo de los tags; sin imagen embebida no había nada. El encuadre era *cover* centrado y no se podía elegir qué parte se veía.
- **Ahora:** `params.artwork_path` permite elegir una imagen; si falta o no se puede leer, se avisa y se usa la del audio. `resolve_artwork` es el único punto de lectura y el export usa la misma imagen que el preview. El encuadre por punto focal y zoom está disponible en vertical y en las plantillas con `framing: true` (las Gradiente horizontales); en el resto de horizontales se usa *cover* centrado.
- **Por qué:** los vinilos digitalizados no siempre traen portada, y una imagen cuadrada en una banda vertical se recorta. El control se expone donde el recorte es un problema real.

<a id="d-t31"></a>
### D-T31 · Familia Gradiente cinematográfica

- **Antes:** nueve plantillas, todas con la identidad chicha de pizarra y collage.
- **Ahora:** tres composiciones nuevas —`LYRICS_H_DER`, `LYRICS_H_IZQ` y `LYRICS_V`— con fondo degradado, foto integrada, letra protagonista y metadatos debajo. Las dos horizontales comparten exactamente la misma piel y solo espejan la foto. El catálogo queda en 12.
- **Cómo se integra:** no hay motor nuevo. Se reutilizan regiones, `display_at`, `active_line_progress`, la ficha y el export. Se añaden `BackdropMode::Gradient`, `ArtworkStyle::Cinematic`, `FichaStyle::Cinematic` y `ProgressStyle::Cinematic`, más `framing` y `backdrop_palette`. La piel compartida vive en `templates/LYRICS_BASE` y las tres variantes solo cambian su mapa de regiones.
- **Fondo:** en `auto` se extrae un color dominante de la foto (muestreo determinista ponderado por saturación) y se construye un degradado lineal + resplandor; los presets manuales cubren el caso de una foto sin color útil.
- **Por qué:** la referencia pide una identidad editorial, no una interfaz web. Las regiones existentes ya permiten esa composición; crear un motor aparte habría duplicado la sincronización y el export.

<a id="d-t32"></a>
### D-T32 · El cierre de la ventana no podía destruirla

- **Antes:** al pulsar la X la ventana no se cerraba nunca y había que matar el proceso. `onCloseRequested` se registraba y, cuando no había escritura pendiente, el manejador volvía sin `preventDefault`; la API de Tauri entonces llama a `destroy()` para cerrar. Esa llamada no estaba en la ACL (`Command plugin:window|destroy not allowed by ACL`), así que la promesa se rechazaba dentro del listener y la ventana quedaba abierta.
- **Ahora:** `capabilities/default.json` concede `core:window:allow-destroy`. El manejador además vacía la escritura pendiente con un tope de 1,5 s y destruye la ventana aunque el guardado falle o tarde, para que el cierre no dependa de un IPC sano.
- **Por qué:** el permiso es la causa raíz, pero cerrar la app no puede quedar a merced de una escritura lenta o de un render bloqueado. Un cierre que a veces funciona es peor que uno que avisa.

<a id="d-t33"></a>
### D-T33 · Fondo adaptativo, tipografía y encuadre por formato

- **Antes:** el fondo de las Gradiente extraía **un** color promedio de la foto y solo ofrecía presets; la letra tenía tamaño, alineación y bloques fijos; el punto focal era uno solo para los dos formatos.
- **Ahora:** el fondo agrupa los píxeles por tono y usa dos acentos (degradado + resplandor), con `backdrop_intensity` y `backdrop_direction`; en modo `manual` se eligen los dos colores. La letra admite `lyric_size`, `lyric_weight`, `lyric_color`, `lyric_align`, `lyric_line_height`, `lyric_lines` y `lyric_gap`. El encuadre horizontal vive en `artwork_h_*` y el vertical en `artwork_focus_*`/`artwork_zoom`.
- **Cómo se integra:** todos son parámetros del manifiesto, como los anteriores. `apply_ui_params` los inserta, `manifest_look` los acota y el `Renderer` los consume; preview, export y CLI pasan por el mismo camino. No hay un motor paralelo.
- **Grosor:** las fuentes empaquetadas traen una sola cara (`font-weight` no cambia nada). Se simula con un filtro `feMorphology` sobre la línea, que engrosa relleno y contorno a la vez. `normal` conserva el peso real de la fuente para no alterar las plantillas viejas.
- **Límites:** el tamaño se acota a la región, el alto de la línea se ajusta a la caja y los bloques siguientes se omiten con aviso si no caben. Subir el tamaño nunca invade la ficha. Las plantillas chicha ignoran `lyric_*` en `manifest_look`: conservan su composición de siempre.
- **Por qué:** la referencia pide que la foto y el fondo sean una sola pieza, y que el texto sea una decisión editorial, no un valor fijo. Guardar el encuadre por formato evita que un primer plano de Shorts arruine el 16:9.

<a id="d-t34"></a>
### D-T34 · El editor de letra sigue el ritmo

- **Antes:** había que pulsar «Preparar líneas» para volcar el texto, y después de «Marcar fin» la selección volvía a la línea terminada, así que el usuario tenía que hacer clic en la siguiente para seguir.
- **Ahora:** el texto del panel izquierdo se convierte en filas solo, con un debounce de 350 ms (900 ms si queda vacío, para no borrar el panel a mitad de un reemplazo) y conservando los tiempos de las líneas cuyo texto no cambió. «Marcar inicio» y «Marcar fin» avanzan a la línea siguiente. Los botones de guardar, exportar y cerrar vacían primero el texto pendiente.
- **Por qué:** el flujo real es marcar y seguir cantando sin volver al ratón. La conversión automática no debe reescribir el textarea ni mover el cursor: solo se refresca el panel derecho.
- **Cómo se integra:** `parse_lyrics_text` sigue siendo el único parser; no se duplicó la lectura de LRC. `saveLyricsNow` espera la conversión pendiente para no escribir líneas viejas.
- **Corrección:** el fin automático ausente se muestra «Fin —»; antes el backend omitía `effective_end_ms` y la lista imprimía `Fin NaN:NaN.NaN`.

<a id="d-t35"></a>
### D-T35 · Segunda familia Editorial

- **Antes:** una sola identidad de letra con foto grande y degradado; una sola imagen por proyecto y el fondo venía de la piel SVG.
- **Ahora:** dos composiciones nuevas —`EDITORIAL_H` y `EDITORIAL_V`— con `BackdropMode::Editorial`, `FichaStyle::Editorial` y `ProgressStyle::Editorial`: panel de foto, bloque de color plano, fila de metadatos, disco con vinilo, artista opcional y letra central. El catálogo queda en 14.
- **Colores:** tres roles (fondo, apoyo, acento) con nueve variaciones y modo manual. La variación no mueve la composición; el preset original no se altera al editar un color. La tinta de los textos se deriva del contraste entre fondo y apoyo, sin un cuarto control.
- **Imágenes:** la foto sigue usando `artwork_path`; el disco usa `badge_path` y cae a la portada embebida si falta. `editorial_show_cover` y `editorial_cover_scale` controlan el disco; `editorial_show_artist` controla `meta.artist`.
- **Cómo se integra:** mismas regiones, `apply_ui_params`, `manifest_look`, `LyricLayout`, encuadre por formato, sidecar y export. El fondo editorial se compone en el renderizador (no en un SVG de piel) y la letra usa el acento como color por defecto. No se duplicó el motor de sincronización.
- **Por qué:** la referencia pide una identidad plana, geométrica y editorial; un SVG fijo no permitiría los tres colores, el disco reemplazable ni la fila de metadatos. La familia cinematográfica no se toca.

<a id="d-t36"></a>
### D-T36 · Montserrat y jerarquía tipográfica editorial

- **Antes:** la familia Editorial usaba Archivo Black, una sola cara; la letra, el artista, los metadatos y los tiempos compartían el mismo peso y no había control de espaciado.
- **Ahora:** Montserrat viaja con **cinco caras reales** (Medium 500, SemiBold 600, Bold 700, ExtraBold 800, Black 900). La jerarquía es fija por rol: artista 900, letra 800 (700 si se elige), título 700, metadatos 600/500 y tiempos 500. El control de grosor ofrece 500–900 y hay un control de espaciado entre caracteres.
- **Cómo se integra:** `FontPreset`/`LyricFont` llevan todas las caras; `Skin::fonts_for` las carga en preview y export. El SVG declara `font-weight` y `fontdb` elige la cara; solo si la familia no tiene ese peso se aplica `feMorphology`. `editorial_text_art` recibe el peso del rol y la fila de metadatos devuelve el peso de cada dato.
- **Por qué:** la referencia necesita una sans geométrica contundente con contraste interno. Simular todos los pesos con una sola fuente aplanaba la jerarquía; empaquetar las caras mantiene el render determinista entre máquinas.

<a id="d-t37"></a>
### D-T37 · Sistema tipográfico de Gradiente cinematográfica

- **Antes:** la familia Gradiente usaba Righteous para la letra y la misma familia para toda la ficha; la lista de fuentes era única para las tres familias y no había jerarquía por rol.
- **Ahora:** la letra usa **Sora** (SemiBold 600/Bold 700), el artista y el título **Space Grotesk Bold**, los metadatos **Manrope Medium/SemiBold** y los tiempos **DM Sans Medium**. Las cuatro familias viajan con caras reales (Sora 500–800; Space Grotesk 500/700; Manrope 500/600; DM Sans 400/500). El selector de Gradiente se filtra a esas cuatro familias; Editorial se queda en Montserrat. Una fuente vieja fuera de la lista se conserva como **(heredada)**.
- **Cómo se integra:** `FontPreset` acepta varias caras; `manifest_look` resuelve `font_title`, `font_meta` y `font_ui` y `Renderer` los usa en la ficha y la barra cinematográficas. `Skin::fonts_for_roles` carga las cuatro familias en preview y export. La composición y las regiones no cambian. El refuerzo faux queda solo para fuentes de una cara: si una familia tiene varias, se elige la cara más cercana al peso pedido.
- **Verificación:** preview `out/lyrics-sora.png`, espejo `out/lyrics-sora-izq.png` y vertical `out/lyrics-sora-v.png`; fotograma exportado `out/lyrics-sora-export.png`; clip de 2 s en `out/lyrics-sora.mp4` (60 fotogramas, 76,9 fps).
- **Por qué:** la referencia pide una identidad moderna, elegante y ligeramente futurista, con la letra como protagonista y una jerarquía clara frente a la foto. Una sola familia para todo aplanaba esa jerarquía; ofrecer las fuentes chicha a Gradiente rompía la identidad.

<a id="d-t38"></a>
### D-T38 · Perfiles tipográficos persistentes por familia

- **Antes:** un solo `Params` guardaba la tipografía activa; cambiar de plantilla aplicaba los defaults de la familia nueva y borraba lo que el usuario había ajustado. Las variantes de una misma familia tampoco conservaban un perfil propio.
- **Ahora:** `params.family_profiles` guarda un perfil por familia (`lyrics`, `editorial`, `chicha`) con `font`, `weight`, `size`, `color`, `align`, `line_height`, `lines`, `gap` y `tracking`. Al cambiar de plantilla se guarda el perfil de la familia anterior y se restaura el de la nueva; cambiar entre variantes conserva el perfil. **Restaurar tipografía de esta familia** devuelve solo el perfil activo a los defaults del manifiesto.
- **Cómo se integra:** el perfil viaja dentro del `Params` que ya se escribe en el sidecar; un sidecar viejo sin el campo abre con `serde(default)`. No hay archivo nuevo ni se toca `plantillas.json`, que sigue siendo solo para la posición global del logo. La composición y los parámetros no tipográficos no cambian.
- **Por qué:** la tipografía es una decisión de familia, no de canción ni de plantilla aislada. Reutilizar el sidecar evita un segundo sistema de preferencias y mantiene el autoguardado, el reset y el export actuales.

<a id="d-t39"></a>
### D-T39 — Inspector en acordeón y filtrado por familia

- **Antes:** el inspector era una columna larga con los grupos Ficha, Portada y Plantilla. Familias, tipografía, color, fondo y controles editoriales convivían en el mismo bloque; el selector de diseño era plano y aparecían controles sin efecto (logo en Editorial, portada en T2/T3_CARTEL, estilo chicha en Gradiente/Editorial).
- **Ahora:** hay siete secciones plegables (Canción, Identidad, Imagen, Letra, Color y fondo, Salida, Avanzado); Canción e Identidad abren por defecto. El diseño se agrupa por familia con `optgroup`; la familia se anuncia con etiqueta y descripción. Estilo, paleta y subrayado se filtran por familia; la portada, el encuadre, el nivel de ficha y el logo se ocultan cuando la plantilla no tiene su región. Los valores fuera de lista se conservan como **(heredado)** con aviso y **Restablecer esta familia** reinicia tipografía y color. Al volver a chicha desde otra familia, estilo, paleta y subrayado vuelven a sus defaults (regla provisional).
- **Cómo se integra:** solo cambian `index.html`, `main.ts`, `styles.css` y dos campos de capacidad en `TemplateOption` (`has_artwork`, `has_wordmark`) derivados de las regiones del manifiesto. La familia se sigue infiriendo con `gradient` y `editorial`; no se toca el motor, el sidecar, el preview ni la exportación.
- **Por qué:** la familia cambia el alcance de cada control; mostrar lo que no aplica obliga al usuario a distinguir controles muertos. El acordeón reduce la carga visual sin agregar pestañas ni estados nuevos, y el filtrado conserva el WYSIWYG de los proyectos viejos. La Fase 2 declarará `family` y las capacidades en el manifiesto; la Fase 3 guardará dos configuraciones por canción.

<a id="d-t40"></a>
### D-T40 — Barras con diferencia respecto al valor por defecto

- **Antes:** las barras del inspector mostraban solo el control nativo, sin número ni referencia. Para ajustar tamaño, interlineado, aire, espaciado, encuadre o intensidad había que adivinar el valor y su distancia al default.
- **Ahora:** cada barra de parámetros muestra una píldora con la **diferencia respecto al valor por defecto** (`0`, `+0.15`, `−1`) y una marca blanca en la pista que señala ese punto de partida. El tooltip y la etiqueta accesible indican el valor actual y el de fábrica. Los defaults salen del perfil de la familia y del manifiesto activo; en encuadre, zoom, intensidad de fondo y disco se usan los valores de fábrica de la ventana. Las barras de transporte (posición y volumen) quedan fuera.
- **Cómo se integra:** la ventana mejora cada `input[type=range]` del inspector en tiempo de ejecución (`enhanceRange`), sin cambiar el HTML ni la semántica de los valores. El valor absoluto sigue siendo el que se guarda en el sidecar y el que lee `currentParams`; solo cambia lo que se muestra. La marca se recoloca al cambiar de plantilla o familia.
- **Por qué:** el número relativo responde a «cuánto me alejé» sin romper el rango absoluto de cada control ni la compatibilidad con proyectos viejos. Mantener el valor absoluto evita migraciones y conserva el WYSIWYG; la marca resuelve la posición del default sin convertir cada barra en una escala distinta.

<a id="d-t41"></a>
### D-T41 — Quitar la portada y respetar el alfa de los PNG

- **Antes:** un `artwork_path` vacío significaba «usar la portada del audio», así que no había forma de dejar la canción sin portada sin cargar otra imagen. Además, un PNG recortado con píxeles transparentes de RGB blanco se veía como un rectángulo blanco opaco: `image` devuelve alfa recto y `tiny-skia` espera alfa premultiplicado. Los estilos `framed` y `polaroid` también pintaban el interior del marco de crema.
- **Ahora:** `params.artwork_none` distingue «oculta la portada» de «usa la del audio». La sección Imagen tiene **Quitar imagen**; el backend resuelve la portada con `resolve_song_artwork` y devuelve `None` cuando está oculta. `Raster::from_image_bytes` y `blurred_cover` premultiplican antes de copiar a `Pixmap`. El marco crema de `framed` y `polaroid` se dibuja solo como borde, no detrás de la foto.
- **Cómo se integra:** `artwork_none` es un campo aditivo con `serde(default)`, así que el sidecar sigue en esquema 3 y los proyectos viejos abren con `false`. No cambia el motor de letra ni el render opaco; solo se corrige el alfa y el relleno del marco. La prueba de render usa un PNG con alfa blanco transparente y comprueba que se vea el apoyo de la plantilla.
- **Por qué:** elegir una imagen equivocada debe poder deshacerse sin cargar otra, y una foto recortada debe conservar su transparencia. Premultiplicar es la conversión correcta entre el alfa recto de los archivos y el alfa premultiplicado del lienzo; pintar solo el borde mantiene el marco en las fotos opacas y deja libre el interior en los recortes.

<a id="d-t42"></a>
### D-T42 — Título y artista junto al reproductor editorial

- **Antes:** la familia Editorial mostraba el título en la fila superior de metadatos y el artista sobre la foto. Faltaba el bloque «ahora suena» de la referencia: título grande y artista pequeño justo encima de la barra de progreso.
- **Ahora:** las plantillas Editorial declaran una región opcional `track`. El renderer dibuja el título de la canción y, debajo, el artista con menor tamaño; ambos se ocultan durante el cierre para no tapar el logo de salida. La fila superior deja de repetir el título. El texto sobre la foto es independiente: `editorial_photo_text` permite escribirlo aunque el artista sea otro; vacío usa `meta.artist` y la casilla `editorial_show_artist` lo oculta.
- **Cómo se integra:** `track` es una región nueva en `EDITORIAL_H` y `EDITORIAL_V`; el título/artista se rasterizan con Montserrat y se dibujan antes del progreso. `editorial_photo_text` viaja en `Params` (aditivo), `apply_ui_params` lo inyecta como texto libre y `EditorialStyle.photo_text` lo recibe en el renderer. La vertical reduce un poco la región de letra y baja el reproductor para dejar aire al bloque.
- **Por qué:** la referencia pone la información de la pista junto al control de reproducción, no en la cabecera; separar el texto de la foto del artista permite poner el cantante aunque el tema sea de un grupo. Mantener el título fuera de la ficha evita repetirlo dos veces en el mismo cuadro.

<a id="d-t43"></a>
### D-T43 — Catálogo tipográfico por familia y pesos reales

- **Antes:** Editorial ofrecía solo Montserrat; Gradiente ofrecía Sora, Space Grotesk, Manrope y DM Sans, pero varias familias tenían solo una parte de sus caras. El selector de grosor era fijo (`normal`…`black`) y no mostraba ni la fuente ni el peso de forma visual.
- **Ahora:** Editorial ofrece Montserrat, Archivo Black, Sora y League Spartan; Gradiente ofrece Sora, Manrope, Space Grotesk y DM Sans. Se incorporaron las caras que faltaban: Montserrat 400, Sora 400, Space Grotesk 400/600, Manrope 400/700/800, DM Sans 600–900 y League Spartan 400–900. Archivo Black conserva su única cara 400. El selector lista solo los pesos reales de la fuente activa, muestra cada nombre en su tipografía y una muestra «Aa Kumbia 123». Al cambiar de fuente, el peso se ajusta al más cercano disponible; al abrir un proyecto viejo, un valor fuera de lista se conserva como heredado.
- **Cómo se integra:** las caras TTF viajan embebidas en el binario para preview y export; `FontPreset.faces` y `FontOption.weights/base_weight` exponen el catálogo real a la ventana. La muestra del selector carga solo la cara Regular de cada familia desde Vite; el fotograma y el MP4 usan todas las caras desde Rust. Los manifiestos Editorial declaran las cuatro fuentes y los Gradiente reordenan las suyas. La identidad por defecto no cambia: Montserrat y Sora siguen siendo las fuentes base.
- **Por qué:** el usuario debe poder elegir una familia y un peso que existan de verdad, sin que el motor invente un grosor. Mantener las caras embebidas evita depender de fuentes instaladas y garantiza que preview y export compongan lo mismo. El peso `normal` y las fuentes heredadas se conservan para no alterar proyectos anteriores.

<a id="d-t44"></a>
### D-T44 — Letra limpia, líneas estrictas y controles de reproducción

- **Antes:** la letra activa llevaba rotaciones por carácter, tamaños de palabra ligeramente distintos y un desplazamiento de entrada; el estilo sólido incluía un contorno. En los huecos, con «Activa y siguiente» se dibujaba la línea anterior en gris. Además, el título/artista/línea de tiempo tenían tamaños fijos, el volumen no mostraba porcentaje y no había Stop.
- **Ahora:** `word_spans` devuelve texto plano; no hay rotación de línea, jitter ni fundido/desplazamiento de entrada. El estilo sólido se pinta sin contorno. En un hueco, `next_after` devuelve la próxima línea y solo se dibuja la anterior cuando la opción es de tres bloques. Editorial añade escalas independientes para título, artista y línea de tiempo (`editorial_title_scale`, `editorial_artist_scale`, `editorial_timeline_scale`). El volumen muestra su porcentaje y el reproductor incorpora Stop, que vuelve a 0:00.
- **Cómo se integra:** los tamaños viajan en `Params` y llegan a `EditorialStyle`; el volumen sigue siendo solo de `Audio` en la webview y el export usa la ruta original, sin filtros de volumen. Stop reutiliza el reloj y el compositor. Los cambios de letra no tocan el LRC ni los tags. La vertical reserva 0.06 de alto para la pista y baja el progreso a 0.835 para que título, artista y barra no se pisen.
- **Por qué:** la legibilidad manda sobre el adorno. La opción de líneas visibles debe ser un contrato estricto, no una sugerencia; separar los tamaños permite ajustar cada plantilla sin arrastrar los demás. Mantener el volumen fuera del render evita exportar un video con audio bajo por un ajuste de edición.

<a id="d-t45"></a>
### D-T45 — Vertical sin espacio de disco y metadatos ajustables por formato

- **Antes:** Editorial Vertical reservaba una región `cover` y una retícula de puntos entre la foto y los metadatos, aunque el disco no siempre se dibujara. Los tres metadatos tenían un tamaño único y no había controles por elemento.
- **Ahora:** la vertical elimina `cover` y la retícula; la foto crece, la fila de metadatos sube y la letra gana altura. El título/artista y la línea de tiempo se mantienen separados al pie. Los metadatos (álbum, sello, año) tienen escala independiente en horizontal y en vertical. `TemplateOption.has_cover` permite ocultar los controles de disco donde no hay región.
- **Cómo se integra:** `EDITORIAL_V` reajusta `artwork`, `ficha` y `lyric` y ya no declara `cover`; `build_editorial_board` dibuja la retícula solo en horizontal. `Params` guarda seis escalas (`editorial_meta_h_*` y `editorial_meta_v_*`); `apply_ui_params` elige las del formato activo y las inyecta como `editorial_meta_album/label/year`; `EditorialStyle.meta_scales` las aplica por elemento. La ventana cambia los tres valores al cambiar de formato y conserva los del otro.
- **Por qué:** el espacio reservado no aportaba información y comprimía la composición. Separar los tamaños por formato respeta que 16:9 y 9:16 tienen áreas y lecturas distintas, sin obligar a reajustar todo al alternar.

<a id="d-t46"></a>
### D-T46 — Pantalla final configurable

- **Antes:** el cierre era el wordmark de la plantilla durante los últimos 8 s, solo si la piel tenía logo. No se podía cambiar el mensaje, la duración ni fundir el audio.
- **Ahora:** una pantalla final común a todas las plantillas y formatos ocupa los últimos segundos configurados. En vertical muestra logo, mensaje y llamada; en horizontal deja dos zonas para las recomendaciones de YouTube. Se controlan duración, transición, fundido de audio, textos, elementos visibles y colores. El fundido forma parte del MP4; el volumen del reproductor sigue siendo solo de escucha.
- **Cómo se integra:** `EndScreenStyle` viaja en `Params` y `ManifestLook`; `Renderer` compone una capa a tamaño de cuadro una sola vez y la funde al final. `render` aplica `afade` sobre el audio del clip y fija el inicio según `to_ms`; la ventana pasa el final del clip a `preview_frame` para que el preview coincida. El logo cae al wordmark canónico de T1 cuando la plantilla no tiene uno.
- **Por qué:** el cierre es una decisión del video, no de una familia; una capa común evita duplicar diseño en 14 manifiestos. Las zonas horizontales son guías visuales: YouTube coloca encima sus elementos interactivos.

<a id="d-t47"></a>
### D-T47 · Cierre de YouTube con animación y cierre independiente de TikTok

- **Antes:** el cierre era una pantalla estática con logo, mensaje y zonas; el final del clip se elegía solo con *Desde* y no se persistía.
- **Ahora:** el cierre de YouTube incorpora la animación original de suscripción de `recursos canal` y usa el logo oficial. En vertical, el clip termina en *Hasta*, se añade 1 segundo y recién entonces empieza el cierre, que suma su duración al MP4. En horizontal se mantiene la superposición sobre el final del clip. *Desde* y *Hasta* se guardan en `params.clip_from`/`clip_to`, y **Marcar final** copia el segundo actual a *Hasta*.
- **TikTok:** `tiktok_end_screen_enabled` activa un cierre vertical independiente, renderizado como composición HyperFrames 1080×1920 con logo, `@Kumbia_Sound` y una invitación a seguir el canal en YouTube. Solo se considera en vertical; no reemplaza ni modifica la configuración de YouTube. El video se superpone con FFmpeg desde el segundo extra y se mantiene hasta completar la duración elegida.
- **Cómo se integra:** los videos del cierre viajan embebidos y se materializan en temporal para FFmpeg; el preview usa los mismos archivos con overlays HTML sincronizados. La composición principal, las plantillas y el export de los videos que no usan cierre no cambian.
- **Por qué:** el cierre de YouTube necesitaba una llamada animada real, y TikTok necesita una pieza distinta que promocione YouTube en lugar de ofrecer un video largo. La regla del segundo extra hace que el corte del Short sea explícito y reproducible.

<a id="d-t48"></a>
### D-T48 · Imagen limpia, logo superior y posición de letra en Editorial

- **Antes:** la imagen editorial se componía como un disco de vinilo circular con aro y portada recortada; la letra tenía una posición fija y no había logo superior.
- **Ahora:** la imagen editorial es un contenedor limpio: se ajusta a su región conservando la proporción, sin aro, máscara, vinilo ni fondo. El logo del canal aparece en la parte superior izquierda, con imagen propia u oficial y tamaño ajustable. La letra de Editorial tiene un desplazamiento vertical configurable (`editorial_lyric_offset`), con -0.06 por defecto para subirla.
- **Cómo se integra:** `EditorialStyle` lleva `show_logo`, `logo_scale` y `lyric_offset`; el renderer ajusta la región de letra antes de componer y dibuja la imagen y el logo con el mismo ajuste de proporción en preview y export. La UI guarda ruta, visibilidad y tamaño en el sidecar. Solo afecta a `EDITORIAL_H` y `EDITORIAL_V`.
- **Por qué:** la imagen debía poder ser una portada, un logotipo o cualquier recurso sin que el motor le impusiera una forma; el logo necesitaba un lugar propio en la retícula superior y la letra debía poder equilibrarse sin editar el manifiesto.

<a id="d-t49"></a>
### D-T49 · El logo sale de la fila de metadatos de Editorial H

- **Antes:** la horizontal colocaba el logo del canal a la izquierda de la fila superior y desplazaba los metadatos a la derecha. El resultado se leía como un icono suelto dentro de la ficha y rompía la simetría original de la cabecera.
- **Ahora:** `EDITORIAL_H` no declara región `logo`; la ficha vuelve a su posición y ancho anteriores. El logo propio se conserva en `EDITORIAL_V`, donde vive sobre la foto. La ventana oculta los controles de logo cuando la plantilla no declara esa región (`TemplateOption.has_logo`).
- **Cómo se integra:** se elimina la región `logo` del manifiesto horizontal, se restaura la geometría de `ficha` y la capacidad `has_logo` filtra el panel. `editorial_logo_path`, `editorial_show_logo` y `editorial_logo_scale` siguen en el sidecar y solo actúan en las plantillas con región.
- **Por qué:** la cabecera de metadatos es una sola fila de lectura continua; un logo intercalado la parte y compite con el primer dato. La vertical sí tiene un lugar natural para la marca sobre la foto, sin tocar la ficha.

<a id="d-t50"></a>
### D-T50 · Retirar interlineado, aire entre bloques y espaciado de letra

- **Antes:** la sección Letra ofrecía tres deslizadores más: Interlineado, Aire entre bloques y Espaciado entre caracteres. Cada familia los guardaba en su perfil tipográfico y el sidecar conservaba valores distintos por proyecto.
- **Ahora:** los tres controles desaparecen. Los proyectos existentes vuelven al valor declarado por el manifiesto de la plantilla; los nuevos nacen con ese mismo valor. El perfil tipográfico por familia queda en fuente, peso, tamaño, color, alineación y líneas visibles.
- **Cómo se integra:** se retiran los campos del perfil en Rust y TypeScript, los tres `input` del panel, sus entradas en las barras de diferencia y los listeners. `Params` conserva `lyric_line_height`, `lyric_gap` y `lyric_tracking` para no romper el contrato del renderer; la ventana los envía siempre con el default del manifiesto y al abrir se restablecen también en las instantáneas por formato.
- **Por qué:** tres ajustes con efecto sutil competían por atención con los controles que sí cambian la composición. El renderer sigue necesitando los valores, pero ya no son una decisión del usuario.

<a id="d-t51"></a>
### D-T51 · Composición y salida independientes por formato

- **Antes:** `Params` era una sola configuración plana. Cambiar de horizontal a vertical elegía la plantilla contraparte, pero reutilizaba tamaños, colores, posición de letra, cierre, recorte y fps; la letra aparecía donde estaba en el otro formato. Solo los metadatos y el encuadre tenían campos separados.
- **Ahora:** cada canción guarda `format_profiles` con una instantánea por formato. La instantánea contiene `params` y `fps`; al cambiar de formato se guarda la saliente y se carga la entrante. Son independientes la ficha, el estilo y la paleta de letra, el fondo, los ajustes editoriales, la posición de letra, los tamaños de pista y metadatos, el cierre y el recorte. Son compartidos la canción, la letra, los metadatos, el perfil tipográfico por familia y las rutas de imagen/logo elegidas.
- **Cómo se integra:** `ProjectFile` y `ProjectView` llevan `format_profiles`; `apply_params` lo recibe y lo persiste. Al abrir, si falta la instantánea del otro formato, se crea desde `default_params_for` de su plantilla contraparte y se copian los campos compartidos. La ventana captura la configuración visible al cambiar de formato y la carga con `fillParams`, sin reabrir el audio.
- **Por qué:** horizontal y vertical son dos piezas distintas del mismo tema. Reutilizar una sola configuración obligaba a rehacer la composición en cada cambio y hacía que un ajuste pensado para 16:9 rompiera el 9:16. Separar composición y salida conserva ambos trabajos sin duplicar canción ni letra.

<a id="d-t52"></a>
### D-T52 · Canal alfa y ciclo completo del WebM de suscripción

- **Antes:** `pipeline.rs` pasaba `subscribe.webm` sin `-c:v libvpx-vp9`, por lo que el decodificador nativo de FFmpeg descartaba `alpha_mode=1` y volvía negro el lienzo y las máscaras cinéticas; además `trim=start=0.600:end=2.600` + `tpad=stop_mode=clone` cortaba la entrada (`0.00–0.60 s`) y congelaba el cierre a mitad de la transición de salida (`2.60 s`), mientras `crop=1030:170:440:790` cercenaba el cursor inferior. El preview web replicaba `2.6` y `0.6`.
- **Ahora:** el input WebM declara `-c:v libvpx-vp9` antes de `-i`, usa `crop=1040:240:440:790` para incluir el recorrido completo del cursor y reproduce sin recortes de principio a fin (`3.34 s`, arrancando tras el fundido de `0.40 s` cuando la duración alcanza), desapareciendo con `eof_action=pass` y dejando visible el cierre estático. El preview en `apps/desktop/src/main.ts` usa la misma ventana temporal y geometría.
- **Por qué:** la animación original de YouTube incluye transición de entrada, clic de suscripción y barrido de salida sobre canal transparente; recortarla y decodificarla sin alfa rompía tanto el fondo del cierre como la salida de la tarjeta.

<a id="d-t53"></a>
### D-T53 · El logo editorial se mueve en horizontal y vertical

- **Antes:** el logo de Editorial V se centraba siempre en su región; tamaño sí, posición no. La única forma de moverlo era editar el manifiesto.
- **Ahora:** el logo tiene dos controles, **Posición horizontal** y **Posición vertical**, en fracción del cuadro. Los valores por defecto coinciden con el centro de la región (`0.11`, `0.08`), así que la composición no cambia hasta que el usuario la mueve. El render lo mantiene dentro del cuadro.
- **Cómo se integra:** `editorial_logo_x` y `editorial_logo_y` viajan en `Params` y en el perfil de formato; `EditorialStyle` los recibe y `build_editorial_logo` posiciona el centro absoluto. El manifiesto vertical declara los defaults y el panel los muestra solo cuando hay región `logo`.
- **Por qué:** la marca es parte de la composición y necesita ajustarse al rostro, al texto o a los metadatos sin tocar el manifiesto ni duplicar plantillas.

<a id="d-t54"></a>
### D-T54 · Horizontal completo, exportación con ETA y aviso sonoro

- **Antes:** la barra inferior mostraba **Desde** y **Hasta** en todos los formatos, aunque el horizontal se publica entero. La barra de exportación avanzaba, pero el porcentaje solo aparecía en el texto de estado y no había tiempo restante ni aviso al terminar.
- **Ahora:** en horizontal los campos de recorte y las marcas desaparecen; el export siempre usa `0` y la duración completa. La barra muestra el porcentaje en un indicador propio, calcula el tiempo restante a partir del ritmo real de fotogramas y reproduce una campana breve al completar. El aviso vive en el flujo común de exportación, así que cubre todas las plantillas y formatos actuales y futuros.
- **Cómo se integra:** `syncFormatUi` oculta el bloque `clip-fields` y `currentParams` fuerza `clip_from = 0`, `clip_to = null` en horizontal; el export resuelve el rango completo antes de invocar. El evento `export-progress` alimenta barra, porcentaje y ETA; un `AudioContext` creado al pulsar **Exportar** emite dos tonos al terminar.
- **Por qué:** el recorte es una decisión del Short, no del video largo. El ETA y el sonido reducen la incertidumbre de una espera que puede durar minutos, sin depender de la plantilla.

<a id="d-t55"></a>
### D-T55 · La imagen editorial se mueve en horizontal y vertical

- **Antes:** la imagen editorial solo cambiaba de tamaño; siempre se centraba en su región `cover`, así que no había forma de acomodarla sobre el bloque de color.
- **Ahora:** la sección **Imagen editorial** tiene **Posición horizontal** y **Posición vertical** además del tamaño. Los valores por defecto coinciden con el centro de la región (`0.4375`, `0.2475`) y el render mantiene la imagen dentro del cuadro.
- **Cómo se integra:** `editorial_cover_x` y `editorial_cover_y` viajan en `Params` y en el perfil de formato. `EditorialStyle` los recibe, `build_editorial_badge` calcula el centro absoluto y `compose` dibuja en el rectángulo resuelto. El manifiesto horizontal declara los defaults y el panel muestra los controles solo cuando hay región `cover`.
- **Por qué:** la imagen es un objeto de composición, no un adorno fijo. Poder moverla permite equilibrarla con el logo, la letra y los metadatos sin duplicar plantillas ni editar el manifiesto.

<a id="d-t56"></a>
### D-T56 · Cierre horizontal con el logo a la derecha, como YouTube

- **Antes:** el cierre horizontal ponía el logo arriba a la izquierda, el mensaje debajo y las dos zonas a la derecha. La composición quedaba espejada respecto de la guía de YouTube, donde el contenido principal va a la izquierda y la marca y las recomendaciones a la derecha.
- **Ahora:** en horizontal el mensaje y la llamada ocupan la esquina superior izquierda; el logo va arriba a la derecha; las zonas **Video recomendado** y **Lista de reproducción** se apilan a la derecha, debajo del logo. El cierre vertical no cambia.
- **Cómo se integra:** `build_end_screen` usa una rama horizontal propia para la posición del logo, el inicio del texto y la altura de las zonas. La capa final sigue siendo común a todas las plantillas: no hay cambios por familia ni por manifiesto.
- **Por qué:** el cierre horizontal es una pieza única para todos los videos largos. Alinear marca, mensaje y zonas con la guía de YouTube deja el espacio de las recomendaciones donde el espectador ya lo espera y evita una composición espejada.

<a id="d-t57"></a>
### D-T57 · Cierre horizontal solo con logo grande y animación de suscripción

- **Antes:** el cierre horizontal repartía mensaje, llamada, logo y dos zonas de recomendación. La pantalla quedaba cargada y la animación de suscripción aparecía como una tarjeta pequeña abajo a la izquierda.
- **Ahora:** el cierre horizontal muestra solo el logo del canal grande y centrado, y la animación de suscripción centrada debajo. No dibuja mensaje, llamada ni zonas. La misma composición sirve para todas las plantillas horizontales; el cierre vertical y el de TikTok no cambian.
- **Cómo se integra:** `build_end_screen` devuelve la capa horizontal en cuanto dibuja el logo. El overlay del WebM se centra en `build_subscribe_filter` y en el preview (`card_x = (ancho - tarjeta) / 2`, `card_y = alto * 0.65`). El panel oculta mensaje, llamada y zonas cuando el formato es horizontal.
- **Por qué:** el cierre largo debe ser una tarjeta de marca simple: logo y llamada animada. Las zonas de recomendación competían con la animación y obligaban a mantener una retícula que YouTube ya resuelve con sus propios elementos.

<a id="d-t58"></a>
### D-T58 · Familias con un solo nombre y personalización transversal

- **Antes:** la familia degradada se llamaba Lyrics y la plana Editorial Music. La posición de letra, el logo propio y la Pista vivían solo en Editorial; en Chicha y Gradiente el logo era el wordmark fijo de la piel y la ficha no se podía escalar por rol. El color manual de la letra teñía también las líneas de contexto.
- **Ahora:** las familias se llaman **Chicha**, **Gradiente** y **Editorial**. La posición vertical de la letra y el logo propio con tamaño y posición funcionan en las tres, en horizontal y vertical. **Pista** escala título, artista, tiempos y metadatos en todas: en Editorial usa sus capas y en Chicha/Gradiente las filas de la ficha y los tiempos. El color manual solo pinta la línea activa; anterior y siguiente quedan en gris.
- **Cómo se integra:** los identificadores internos (`lyrics`, `editorial`, `LYRICS_*`) se conservan para no romper sidecars ni manifiestos. El logo propio reemplaza el wordmark de la piel cuando existe; si no, la plantilla conserva el suyo. Las escalas de Pista se aplican a las filas de la ficha y a `clock_size`; la UI muestra Pista y posición de letra en todas las familias.
- **Por qué:** una familia es una identidad, pero las herramientas de composición deben ser las mismas. Tener que cambiar de familia para mover la letra o subir un logo obligaba a duplicar plantillas y rompía la regla de que cada formato se personaliza por igual.

<a id="d-t59"></a>
### D-T59 · Catálogo Chicha recortado a las plantillas visibles

- **Antes:** el selector ofrecía las seis horizontales chicha: T1 (Reproductor 16:9), T1_PIZARRA, T1_POLAROID, T2, T5_SPLIT (Clementine) y T6_ASIMETRICA (Obscura). La base horizontal era T1.
- **Ahora:** se ofrecen **seis horizontales visibles** en total: T1_PIZARRA, T1_POLAROID, T2, LYRICS_H_DER, LYRICS_H_IZQ y EDITORIAL_H. T1, T5_SPLIT y T6_ASIMETRICA dejan de aparecer en el selector, pero siguen embebidas para abrir proyectos viejos. La base horizontal por defecto pasa a ser **T1_POLAROID**. Las tres verticales chicha se mantienen.
- **Cómo se integra:** `TemplateOption.hidden` marca las tres; el selector las filtra salvo que el proyecto abierto ya use una, para poder mostrarla y conservar el sidecar. `embedded_template` sigue resolviendo las 14. `Params::default`, los fallbacks y la CLI usan T1_POLAROID como horizontal base.
- **Por qué:** el catálogo debe mostrar solo las composiciones que se quieren mantener, sin romper canciones ya guardadas ni obligar a migrar sus sidecars.

<a id="d-t60"></a>
### D-T60 · Calibración por finales y «Cerrar huecos»

- **Antes:** el editor de letra exigía marcar el inicio de cada línea para poder marcar su final; el botón grande de final avanzaba y el pequeño también. No había forma de trabajar solo con finales ni de derivar inicios en cadena.
- **Ahora:** el botón grande **Marcar final** funciona sin inicio y avanza; los botones pequeños **Inicio** y **Final** de cada fila marcan sin avanzar. **Cerrar huecos** calcula un plan puro, lo muestra en una vista previa y solo lo aplica al confirmar. El plan deriva inicios en cadena, estira huecos de hasta 1 s y deja intactos los mayores. Si queda un final sin inicio, el guardado se bloquea y avisa.
- **Cómo se integra:** `close_gaps` vive en Rust, recibe `Vec<EditorLine>` y devuelve `GapPlan` sin mutar la entrada; la ventana lo pide con el comando `plan_close_gaps`. La vista previa lista cambios, huecos grandes y líneas sin resolver; aplicar guarda una instantánea para que **Deshacer** revierta todo en un paso. `apply_manual_lyrics`, `write_audio_tags` y `export_lrc` rechazan finales huérfanos.
- **Por qué:** marcar el final es más natural que anticipar el inicio, y una cadena de finales produce inicios coherentes sin congelar el karaoke. El guardado protegido evita que el LRC pierda un final que el sidecar no puede representar.

<a id="d-t61"></a>
### D-T61 · Nota instrumental desde un separador

- **Antes:** una línea en blanco se mostraba como «separador / línea vacía» y solo se podía borrar. Para forzar la nota instrumental en una pausa había que escribir `♪` a mano en el panel de texto.
- **Ahora:** cada separador tiene un botón **♪ Nota**. La misma fila pasa a ser `♪` y conserva su condición de separador: es nota y frontera de estrofa a la vez, sin agregar ni quitar líneas. Queda lista para marcar su inicio o final y participa de **Cerrar huecos**. La nota se dibuja con el mismo motor que ya interpreta `♪` como pasaje instrumental; el LRC la serializa como `[MM:SS.cc] ♪` seguida del salto de estrofa.
- **Cómo se integra:** la conversión vive en `insertNoteAt`; la fila conserva `blank: true` con texto `♪` y el modelo la reconoce como contenido (`line_is_content`/`isNoteLine`). El texto del panel izquierdo se actualiza, la ida y vuelta por LRC conserva la nota separadora, el cambio entra en la instantánea de deshacer y el guardado sigue las mismas reglas de la calibración por finales.
- **Por qué:** el separador es el lugar natural para una pausa, pero antes obligaba a salir del editor. El botón conserva la estructura de estrofas y evita escribir marcadores a mano.

<a id="d-t62"></a>
### D-T62 · Borrar todos los tiempos y ancla obligatoria

- **Antes:** el editor podía escribir la letra y los tiempos en el audio, pero no había forma de quitar los tiempos de un archivo que llegaba sincronizado. **Cerrar huecos** podía empezar con una primera línea sin inicio y el plan le inventaba un `0` o derivaba la cadena sin un ancla real.
- **Ahora:** **Borrar tiempos…** pide confirmación, respalda el audio si hay que tocarlo y quita todos los tiempos de la letra activa: si es manual, del sidecar; si es del tag, del tag. Cuando el audio tiene marcas de tiempo, también limpia el LRC estándar y el comentario `KUMBIA_EDITOR:`; el texto, los encabezados y las líneas en blanco se conservan. **Cerrar huecos** solo se activa si la primera línea de contenido tiene inicio y final manuales; el backend rechaza el plan si falta el ancla y ya no inventa un inicio en `0`.
- **Cómo se integra:** `kumbia_core::lrc::strip_timestamps` hace la limpieza textual; `FileStore::clear_editor_timestamps` respalda y escribe los tags; el comando `clear_lyrics_timestamps` limpia la copia activa y, si existe, el audio. `anchor_gap_error` comparte la regla entre el comando `plan_close_gaps` y la interfaz.
- **Por qué:** borrar los tiempos permite volver a sincronizar un audio sin perder la letra, y el ancla obligatoria evita cadenas que empiezan en un tiempo inventado. La letra que no está activa se conserva, así que cambiar de fuente sigue disponible.
- **Límite:** el botón limpia la letra activa y la letra estándar del audio; no reescribe formatos sincronizados que otras herramientas hayan dejado en el archivo.

<a id="d-t63"></a>
### D-T63 · La barra del editor de letra sigue al audio

- **Antes:** el reloj del editor actualizaba el texto del tiempo cada 100 ms, pero la barra `lyrics-scrub` solo se movía al abrir el editor o al arrastrarla. El bucle de reproducción actualizaba la barra principal y no la del editor, así que el tiempo avanzaba y la barra quedaba congelada.
- **Ahora:** el bucle de reproducción y el reloj del editor actualizan la barra del editor con el mismo tiempo del audio; al arrastrarla no se pisa el cursor. Si el audio no puede sonar, el reloj de respaldo también se reancla al buscar desde el editor.
- **Cómo se integra:** `startPlayback` escribe `el.lyricsScrub.value` mientras no se esté arrastrando, y el intervalo de `openLyricsEditor` mantiene barra y tiempo sincronizados. `seekEditor` actualiza `clockBaseMs`/`clockStart` cuando la reproducción está activa.
- **Por qué:** el editor reutiliza el mismo reproductor, pero su barra es un control distinto; actualizar solo el texto ocultaba el avance real.

<a id="d-t64"></a>
### D-T64 · Guardado explícito y cierre sin bloqueo

- **Antes:** cada marca y cada edición del editor se guardaban solas con un debounce, y **Cerrar** intentaba guardar antes de salir. Con un final sin inicio, el guardado se bloqueaba y la ventana no se cerraba; además, los cambios aparecían al reabrir aunque no se hubiera pulsado **Guardar**.
- **Ahora:** las ediciones del editor son provisionales y solo **Guardar** las persiste. Al cerrar con cambios, aparece un diálogo con **Cancelar**, **Descartar cambios** y **Guardar y cerrar**; descartar recarga `lyrics_state` y vuelve a la última versión guardada. El bloqueo por finales huérfanos queda en las operaciones de guardado, exportación y escritura del audio, no en el cierre.
- **Cómo se integra:** `markLyricsDirty` sustituye al autoguardado; `saveLyricsNow` queda reservado a **Guardar**, exportar, escribir en el audio y cambiar de fuente. El diálogo `lyrics-unsaved-modal` reutiliza el estilo de los modales y atrapa el foco como el de **Cerrar huecos**.
- **Por qué:** probar divisiones y marcas no debe alterar el sidecar ni dejar una ventana imposible de cerrar. **Cerrar huecos** solo debe impedir su propia aplicación, no la salida del editor.

<a id="d-t65"></a>
### D-T65 · Posición vertical de la letra hasta ±0.4

- **Antes:** el control **Posición vertical de la letra** y los tres clamps del motor (`apply_ui_params`, pipeline y renderer) limitaban el desplazamiento a `-0.2..0.2`.
- **Ahora:** el rango es `-0.4..0.4` en la interfaz y en los tres puntos de validación, para poder subir o bajar la letra el doble sin tocar la composición de la plantilla.
- **Cómo se integra:** el valor sigue siendo una fracción del alto del lienzo; el render lo suma a la posición de la plantilla y recorta el resultado dentro del cuadro para que la letra no salga de pantalla.
- **Por qué:** en la horizontal editorial, ±0.2 no alcanzaba para apartar la letra de la foto y de la ficha.

<a id="d-t66"></a>
### D-T66 · Tamaño del logo hasta +0.4

- **Antes:** **Tamaño del logo** iba de `0.5` a `1.2`, así que el indicador de diferencia llegaba como máximo a `+0.2`. Los clamps del backend, el pipeline y el renderer repetían ese tope.
- **Ahora:** el rango es `0.5..1.4`: el indicador llega a **`+0.4`** y el logo puede crecer el doble respecto al límite anterior. El mínimo visible sigue en `−0.5`.
- **Cómo se integra:** el valor se guarda como factor de escala; la interfaz, `apply_ui_params`, `editorial_from_params` y el render comparten el mismo tope de `1.4`.
- **Por qué:** el máximo anterior se quedaba corto para logos con mucho aire interno o para composiciones donde el logo debe ganar presencia.

<a id="d-t67"></a>
### D-T67 · Exportación con más bitrate y mejor detalle

- **Antes:** todas las exportaciones usaban `libx264 -preset veryfast -crf 20`. El archivo era válido y 1080p, pero en un televisor FHD el logo y los bordes finos mostraban pixelación.
- **Ahora:** la exportación usa `-preset medium -crf 16` en horizontal y vertical, con la misma resolución. El CRF más bajo sube el bitrate y conserva detalles pequeños; `medium` aprovecha mejor ese bitrate que `veryfast`.
- **Cómo se integra:** `EXPORT_CRF` vive en `kumbia-core` y lo usan la app y la CLI; el preset se fija una sola vez en la tubería de FFmpeg. La vista previa no cambia: solo la exportación pasa por x264.
- **Por qué:** el problema se veía en reproducción real, no en la resolución. Subir píxeles no hacía falta; bajar CRF y mejorar el preset sí.
- **Costo:** el MP4 pesa más y la exportación tarda algo más; no cambia el audio, los FPS ni la resolución.

<a id="d-t68"></a>
### D-T68 · Posición en bloque de la pista

- **Antes:** título, artista, álbum, sello, año y línea de tiempo tenían tamaños independientes, pero no una posición compartida. Mover el conjunto obligaba a tocar cada capa o la plantilla.
- **Ahora:** **Pista** tiene **Posición horizontal del grupo** y **Posición vertical del grupo**, de `-0.5` a `0.5`. Mueven en bloque las regiones de ficha, título y pista, y el artista sobre la foto; la letra, la portada, el logo, la línea de tiempo y los tamaños no se tocan. Funciona en todas las plantillas y guarda un ajuste por formato.
- **Cómo se integra:** `meta_group_x/y` viaja en `Params`; `apply_ui_params` lo inyecta en el manifiesto; `manifest_look` lo expone y `Renderer::with_meta_offset` desplaza las regiones antes de rasterizarlas. El rectángulo del artista editorial pasa por el mismo desplazamiento; la región de `progress` se queda quieta.
- **Por qué:** el grupo de pista comparte composición, pero no siempre el mismo espacio libre que la letra o la portada. La línea de tiempo es el punto de referencia: solo cambia de tamaño.

<a id="d-t69"></a>
### D-T69 · Texto sobre la foto en todas las plantillas

- **Antes:** solo Editorial tenía **Mostrar texto sobre la foto** y **Texto sobre la foto**. En Gradiente, Chicha y el resto no había forma de poner un texto propio junto a la portada.
- **Ahora:** el campo aparece en todas las plantillas con región `artwork`. Editorial conserva su comportamiento (`editorial_show_artist`); las demás usan `photo_text_enabled`, apagado por defecto, con el mismo `editorial_photo_text` y el artista como respaldo. El texto se coloca junto al borde de la foto, por encima en horizontal y al pie del panel en vertical, y dos controles (`photo_text_offset_x/y`, de -1 a 1) lo mueven por todo el panel de la foto.
- **Cómo se integra:** `photo_text_enabled` viaja en `Params`; `apply_ui_params` lo publica como booleano; `manifest_look` lo pasa a `EditorialStyle`; `with_media` construye el texto para cualquier plantilla con portada y `build_editorial_artist` elige un color claro fuera de Editorial.
- **Por qué:** el texto sobre la foto es parte de la identidad de la canción, no una exclusiva de una familia. Al estar apagado por defecto, ninguna plantilla cambia hasta que el usuario lo active.

### D-T70 · Contrato de familias: la identidad declarada en datos

- **Antes:** la «familia» era una convención repartida en cinco lugares: el `backdrop` del manifiesto como bandera, IDs hardcodeados en `skin.rs::embedded_for`, los booleanos `gradient`/`editorial` de `TemplateOption`, ~15 switches en la ventana (`FamilyKey`, `familyOf`, `FAMILY_INFO`, `familyChoices`, optgroups) y las tres claves fijas de `FamilyTypeProfiles` en el sidecar. Agregar una familia exigía tocarlos todos; ampliar una, reeditar seis manifiestos sin olvidar ninguna regla.
- **Ahora:** cada familia es un archivo de datos (`templates/familias/<id>.json`) con identidad (rótulo, descripción, nota) y menús (fuentes, estilos, paletas, subrayados), embebido en el binario y expuesto por `list_families`. Los manifiestos declaran `"family"`; sin el campo se deriva por `backdrop` (compatibilidad). La ventana renderiza optgroups, desplegables e insignia desde los datos, sin una familia escrita en su código. El perfil por familia del sidecar pasa a mapa abierto y guarda tipografía y aspecto (estilo, paleta, subrayado, fondo): cruzar de familia restaura lo de la destino, cambiar de variante dentro de la familia conserva lo del usuario, y la regla provisional de reset al volver a Chicha muere. La fábrica de un select sin default de manifiesto es el primer ítem del menú (coincide con los tres fallbacks históricos).
- **Por qué:** el usuario planea agregar familias y ampliar las existentes; el riesgo era romper la ventana o los proyectos viejos en cada intento. Con el contrato, agregar una familia es crear su archivo y apuntar plantillas; la validación (familia existe, defaults ∈ menú, fuentes ⊆ familia) falla en las pruebas antes de llegar al usuario. Sin bump de esquema: los sidecars viejos abren tal cual y los campos nuevos del perfil se siembran desde `params` al abrir.
- **Diseño y decisiones:** [spec del contrato de familias](../superpowers/specs/2026-12-03-contrato-familias-design.md); contrato canónico en [14 · Contrato de plantilla](../especificacion/14-contrato-de-plantilla.md#familia).

### D-T71 · El logo precargado se personaliza como uno propio

- **Antes:** los controles de tamaño y posición solo se activaban al subir un logo. El wordmark de la plantilla se componía con `build_wordmark`, que ignoraba `editorial_logo_*`; el arrastre guardaba una posición global por plantilla en `plantillas.json`.
- **Ahora:** el wordmark de fábrica y el logo oficial pasan por `build_editorial_logo`, con `logo_customized` por canción y formato. Los deslizadores y el arrastre escriben el mismo dato en el proyecto; el recuadro usa el rectángulo real del logo. `plantillas.json` queda como lectura de compatibilidad y deja de escribirse.
- **Por qué:** es la misma marca y no tiene sentido exigir un archivo para ajustarla. El marcador evita mover los proyectos viejos: sin `logo_customized` se usan los centros calibrados del manifiesto. Los logos se escalan con `Raster::resized` (bicúbico), no con el vecino más cercano de `draw_centered`.

### D-T72 · Calidad de previsualización elegible

- **Antes:** el ancho se adaptaba a la pantalla y bajaba a 960 px al reproducir; no había control para pedir más detalle.
- **Ahora:** **Salida → Calidad de previsualización** ofrece Automática, 100 %, 75 % y 50 %. Se guarda en `localStorage` y solo cambia el fotograma en pausa; al reproducir se conserva el tope de 960 px.
- **Por qué:** leer detalles en pausa no debe competir con la fluidez del play. Renderizar más píxeles no agranda la imagen en pantalla; para eso haría falta un zoom, que sigue pendiente.

### D-T73 · Escritura de tags atómica, sidecar que no se pisa solo y guardado serializado

- **Antes:** «Guardar en el audio…» copiaba el respaldo y reescribía el archivo en sitio con lofty (`save_to_path` abre el mismo archivo en lectura/escritura): un fallo a mitad podía dejar el audio truncado y el respaldo anterior ya pisado. El doc del módulo afirmaba que la escritura «todavía no está implementada». Un sidecar de versión futura o corrupto degradaba a defaults editables —primero se pisaba el vivo al autoguardar— y el aviso afirmaba una copia `.bak` cuyo resultado se ignoraba. En la ventana, un guardado en vuelo fijaba `saving = null` antes de disparar, así que cerrar o exportar no lo esperaban y dos guardados solapados podían revertir `project.*`.
- **Ahora:** los tags se editan sobre una copia temporal, se releen y se verifican (letra y JSON de tiempos) antes del rename; el `.kumbia-bak` solo se reemplaza tras el éxito y la UI puede restaurar desde él («Restaurar respaldo…»). La exportación escribe a un temporal hermano y renombra al terminar bien: cancelar ya no destruye un MP4 previo en el destino. El sidecar de schema mayor se rechaza intacto; el corrupto se preserva en un `.bak` que nunca pisa uno anterior y el aviso refleja la copia real. El guardado de parámetros se serializa en una sola cadena con coalescencia —el patrón que ya usaba la letra— y `flushSave`/cierre esperan lo en vuelo, incluida la letra. Las resoluciones de familia/exportación quedan serializadas por la marca `writing_audio` bajo el lock de sesión. Ayuda compartida: `kumbia_render::atomic_write` (temporal único + `fsync` + rename).
- **Por qué:** el audio es el activo irremplazable (rips de vinilo digitalizados) y el sidecar es el proyecto entre máquinas; ambos fallos eran silenciosos en operación normal, sin necesidad de un corte de energía. Verificar por relectura convierte «escribió algo» en «escribió esto» antes de tocar el original, del mismo modo que el tmp+rename del sidecar ya garantizaba «o entero o anterior».

### D-T74 · Preview en RGBA crudo y medición por tramos antes que paralelizar

- **Antes:** cada fotograma de preview pagaba compose + encode PNG (copia, desmultiplicar y deflate en `tiny-skia`) + decode en el WebView; la calidad manual ignoraba el tope de reproducción y pedía 1920 px también en play; cada transición play/pausa reconstruía el renderer entero (fuentes y portada incluidas). La doc 41 atribuía el ritmo del export a x264 sin medir compose, pipe y encode por separado.
- **Ahora:** los fotogramas viajan como RGBA recto con cabecera de dimensiones a un `<canvas>` (`putImageData`, ajuste `contain` por JS); el recto se copia tal cual si el alfa es siempre 255 y se des-multiplica solo si hay transparencia real. La sesión cachea dos renderers (ancho de pausa y de reproducción) invalidados ante cualquier cambio de parámetros/letra. Con calidad manual manda el tope de 960 px al reproducir. El pipeline acumula `compose_ms`/`write_ms` y la CLI los imprime. Con esa medición (EQ-LAP, T1_POLAROID 1080p30: componer 85 % del tiempo), se probó un productor en hilo aparte y midió peor (2,3 s frente a 1,9 s: x264 ya paraleliza y clonar cada raster compite por cores); el bucle serial se mantiene con datos a favor. Ganancias asociadas medidas en el mismo render: mediana de intervalos precomputada por documento, corte del barrido cacheado junto a la línea, portada decodificada una sola vez para todas las capas, caché de líneas acotada con LRU (128 MiB), dedup de caras de fuentes por rol y resolución de fuentes cacheada por id (95,5 fps tras los cambios).
- **Por qué:** el PNG era un codec completo por lado en el camino caliente de la previsualización, y la decisión de paralelizar el render (D-P12) descansaba en una atribución sin medir que resultó falsa en la laptop de desarrollo. Medir primero convirtió dos decisiones («quitar el PNG», «no paralelizar») en hechos verificables por equipo.

### D-T75 · Capacidades desde los datos y partición de los módulos grandes

- **Antes:** las capacidades de plantilla vivían en tres sitios que podían divergir en silencio: las opciones hardcodeadas en `apply_ui_params` (superset de estilos/paletas/subrayados), los booleanos `gradient`/`editorial` derivados del `backdrop` del manifiesto (Discografía —familia propia— heredaba `editorial` por esa vía), y los menús de `templates/familias/*.json`. La cadena `ManifestLook → Renderer` estaba triplicada (pipeline, ventana y CLI) y ya había divergido (insignia/logo distintos en la CLI). Tres archivos concentraban casi todo: `renderer/mod.rs` (6.025 líneas), el `lib.rs` de la app (4.233) y `main.ts` (4.470).
- **Ahora:** `gradient`/`editorial` se derivan de la familia declarada en un único punto del catálogo; `apply_ui_params` toma estilos/paletas/subrayados de la familia y las variaciones editoriales de `editorial_palettes()` (los supersets quedan solo como respaldo si una familia no existe); `Template::validate` rechaza defaults fuera de opciones/rango declarados. Existe un único constructor `renderer_from_look` usado por pipeline, ventana y CLI, con las diferencias legítimas como parámetros. Partición mecánica con la suite como red: `lib.rs` pierde los módulos de editor de letra puro y de aplicación de parámetros (3.091 líneas); el renderer separa fondo/cabecera glossy y de Retrato en `boards_glossy.rs`/`boards_split.rs`; `main.ts` extrae los helpers puros de texto/tiempo del editor a `lyrics-text.ts` con tests.
- **Por qué:** cada alta de familia o parámetro tocaba 12–18 sitios y tres fallos típicos eran silenciosos (paleta que cae al fallback, plantilla con piel equivocada, preview que miente sobre el export). Una sola derivación por capacidad y un solo cableado de construcción eliminan esa clase de deriva; la partición baja el radio de explosión de cualquier cambio futuro sin tocar comportamiento, verificada por la suite completa tras cada extracción.

## Verificación de la ronda

- `cargo test --workspace`: **149 pruebas** en verde, incluidas ida y vuelta de BOM, multi-marca, marca malformada, etiquetas, overflow, parpadeo de la nota, intro, sidecar corrupto, validación de geometría, paridad tipográfica, progreso del barrido, hueco entre renglones, recorte de la capa pintada, movimiento del logo, color dominante, dos acentos, normalización de colores, independencia del filtro de grosor, encuadre por formato, nueve variaciones editoriales, fila de metadatos sin artista, contraste de tinta, los pesos reales de Montserrat/Sora, los assets del cierre, la selección del cierre TikTok, el reemplazo del wordmark por un logo propio, el color manual solo en la línea activa, el borrado de marcas de tiempo con ida y vuelta por tags, el CRF de exportación, el desplazamiento en bloque de la pista y el texto sobre la foto en Gradiente.
- `cargo test` de la app: **47 pruebas**, incluida la paridad de look/resaltado, la prioridad de la portada elegida, el encuadre por formato, el paso de tipografía/fondo al look, la resolución de las variaciones editoriales (preset y manual), la ida y vuelta de los perfiles tipográficos por familia, la caída del logo editorial al oficial, la independencia de la composición por formato, la posición del logo y de la imagen editorial, doce pruebas de `close_gaps` y finales huérfanos, el ancla obligatoria de la primera línea, la conversión de `♪` en cue instrumental, tres pruebas de la nota separadora (frontera de estrofa, ida y vuelta por LRC y participación en el cierre), dos pruebas de borrado de tiempos sin mutar la entrada y el grupo de pista en todas las plantillas.
- **Perfiles por formato:** las pruebas comprueban que horizontal y vertical conservan su propia posición de letra y su plantilla, que la portada elegida se comparte y que el interlineado, el aire y el espaciado vuelven al default del manifiesto al abrir.
- `cargo clippy -D warnings`, `cargo fmt --check`, `tsc` y `vite build` limpios.
- **Checklist manual del editor:** reproducir con el editor abierto y comprobar que la barra del editor avanza con el audio y que se puede arrastrar sin saltos; editar una línea, cerrar sin guardar y comprobar que reaparece la versión anterior; cerrar con cambios y probar **Guardar y cerrar**, **Descartar cambios** y **Cancelar**; comprobar que un final sin inicio bloquea **Guardar** pero no **Cerrar**; marcar un final sin inicio, comprobar que el botón grande avanza y que el pequeño no; comprobar que **Cerrar huecos** sigue desactivado hasta que la primera línea tenga inicio y final; abrir **Cerrar huecos**, cancelar sin cambios, aplicar y deshacer en un solo paso; intentar guardar con un final huérfano y comprobar el bloqueo; borrar los tiempos de un audio y confirmar que el texto y el respaldo quedan.
- **Editor de letra:** verificado con WebView2/CDP sobre una copia del audio: tres líneas escritas en el panel izquierdo aparecen solas en el derecho, «Marcar inicio» y «Marcar fin» avanzan, una cuarta línea escrita después también aparece, el textarea no se reescribe y el sidecar queda guardado.
- **Renders reales:** exportación de calidad verificada con 150 fotogramas de `fixtures/03 Los obreros.mp3` a 1920×1080 y 5 s (`out/calidad-test.mp4`); rango normal (180/180 fotogramas, 6,000 s verificados con `ffprobe`); rango que pide más audio del disponible (93 escritos de 900, MP4 válido de 3,04 s en vez de «éxito falso»); previews de T3 en tres momentos del verso para comprobar el barrido, el modo completo y el encuadre de portada; **LYRICS_H_DER y LYRICS_V** exportados a 90/90 fotogramas y 3,000 s; **Gradiente personalizado** (bold, color, alineación izquierda, fondo manual horizontal) exportado a 60/60 fotogramas y 2,000 s; **EDITORIAL_H y EDITORIAL_V** exportados a 60/60 fotogramas y 2,000 s (94,7 y 98,9 fps). La app cambió a la variación 3, ocultó artista y disco, reemplazó la insignia y la restauró, con el preview y el sidecar actualizados. Previews de Montserrat: `out/editorial-h-montserrat.png` y `out/editorial-v-montserrat.png`.

## Relacionado

- [50 · Decisiones de producto](50-decisiones-de-producto.md)
- [05 · Deuda](../producto/05-deuda-tecnica.md) — lo que sigue abierto.
- [52 · Cronología](52-cronologia.md) — el orden de los hechos.
- [23 · Integridad](../arquitectura/23-integridad-y-errores.md) — las garantías que estas correcciones protegen.
