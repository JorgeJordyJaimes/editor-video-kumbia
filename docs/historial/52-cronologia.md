# 52 · Cronología

> Registro cronológico de lo construido y medido. **No sustituye a la especificación**: dice qué pasó y cuándo; el porqué de cada decisión está en [50](50-decisiones-de-producto.md) y [51](51-decisiones-tecnicas.md).
> Las mediciones viven en [41 · Rendimiento](../operacion/41-rendimiento.md); el estado actual, en [04 · Fases](../producto/04-fases-y-estado.md).

## 2026-11-24 — Entorno y primer render

- Repositorio clonado; `cargo test --workspace`: 52 pruebas en verde.
- `fmt` y `clippy -D warnings` limpios.
- Primer render de punta a punta con un MP3 sintético: 8 s, 1080p30, H.264 + AAC.
- Todavía no hay app Tauri: solo motor y CLI.

## 2026-11-24 — Bug: el verso anterior se duplicaba

- `previous_of()` no retrocedía más allá de la anticipación de 150 ms y encontraba el verso que empezaba.
- Corrección y prueba `el_anterior_no_duplica_el_activo` ([D-T17](51-decisiones-tecnicas.md#d-t17)).

## 2026-11-24 — Paso 4: piel chicha

- `templates/T1`: pizarra, collage, borde pintado, textura, sticker `LETRA`, nota y **logo oficial** con alfa.
- Manifiesto con `skin`; `Skin::load` resuelve rutas relativas. El renderizador deja de conocer nombres de archivo.
- Bungee (display) y Sniglet (letra), ambas OFL, cargadas desde la piel.
- Línea activa con degradado, contorno, sombra, baseline irregular, rotación por glifo y pincel.
- **Rendimiento EQ-LAP:** 35,5 fps con fondo compuesto con alfa → 86,9–96,5 fps al copiarlo con `Raster::copy_from`. El fondo opaco se copia con `memcpy`.
- 62 pruebas; legibilidad objetiva: 124 px de emé (11,5 % de la altura).

## 2026-11-25 — Paso 2.5: ventana mínima

- Tauri 2 + TypeScript. Ventana «Editor de Video Kumbia»: elegir audio, resumen de letra, exportar y abrir el MP4.
- Comandos `load_audio` y `render_clip`; la UI no implementa reglas.
- T1 embebida en el binario; el `RenderJob` gana el campo `skin`.
- Arranque real comprobado; 139 fps en un clip de 8 s.

## 2026-11-25 — Paso 5: layout T1

- Portada desde el tag (`APIC`), recorte *cover* y borde crema; ficha documental que omite lo ausente.
- `waveform::analyze`: FFmpeg decodifica a 200 Hz y reduce a 220 picos. La onda se dibuja una vez, no por fotograma.
- Barra con tramo escuchado en lima y tiempos a los extremos.
- **Decisiones:** se descarta la deriva del fondo ([D-P05](50-decisiones-de-producto.md#d-p05)); la portada respira; la ficha tiene tres niveles; los tiempos pasan dentro de la barra.
- 68 pruebas; 110 fps con audio real.

## 2026-11-25 — Paso 6: proyecto, previsualización y exportación

- `Renderer` posee su `LyricDoc`; `RenderJob` acepta cancelación y progreso.
- Preview a 800×450 sobre el cabezal; inspector de ficha y parámetros; autoguardado en `<audio>.kumbia.json` con 400 ms.
- Exportación con progreso real cada 24 fotogramas, cancelación y borrado del archivo a medias.
- Preview a 800×450: **473 fps** en EQ-D01.

## 2026-11-25 — Crash de `tiny-skia` en debug

- La ventana moría con `0xc0000409` al cargar un audio. Era un `debug_assert!(false)` de `tiny-skia` con trazos sub-píxel.
- Se añadió `kumbia preview` para reproducir el camino sin UI y se corrigió con `[profile.dev.package."*"]` ([D-T18](51-decisiones-tecnicas.md#d-t18)).

## 2026-11-25 — Paso 7: formato vertical

- Piel propia de T3 (1080×1920), regiones de zona segura de Shorts, título y artista.
- El logo se ajusta a su región; el sticker `LETRA` se omite en vertical.
- Selector de formato en la ventana; exportación a 1080×1920.
- Vertical a **95 fps**; preview 450×800 a **275 fps**.

## 2026-11-26 — Paso 8: instalador y cierre de fase

- Instalador NSIS: **2,90 MB**; el `.exe` de release arranca y responde.
- `system_check` consulta FFmpeg al arrancar y bloquea exportar si falta.
- `docs/operacion/40-uso.md` con flujo, requisitos, tiempos y limitaciones.
- **Medición EQ-D01:** 16:9 111–140 fps; 9:16 95 fps; preview 473 fps. Falta EQ-C01.

## 2026-11-26 — Correcciones de uso

1. Reproducción con el audio como reloj y barra espaciadora.
2. Maximizar ya no recorta la previsualización.
3. «Desde / Hasta» con valores reales, no un clip de 10 s por defecto.
4. Fuera BPM y nº de catálogo de la ficha y del inspector.
5. Jerarquía de ficha: artista en lima, título en crema, álbum atenuado, sello · año en gris.
6. Previsualización a la resolución real de pantalla (hasta 1600 px), no 800 fijos.

## 2026-11-26 — Precisión de la nota y fluidez

- La duración del verso combina mediana y largo del texto (~170 ms/carácter), recortada 500 ms antes del siguiente.
- La barra espaciadora ya no se ignora por el foco en el deslizador.
- Buscar en la pista ya no detiene la reproducción.
- Los fotogramas viajan como bytes crudos (`tauri::ipc::Response`), no base64; al reproducir se baja a 960 px.

## 2026-11-27 — Regla de escritura y comando `lint`

- Se publica la regla de 24 caracteres en 16:9 y 18–20 en 9:16.
- `kumbia lint <audio|.lrc> [--max N]` lista las líneas largas y propone el corte.
- La lógica vive en `kumbia_core::lyrics::split_line`: la usan el comando y el render.
- Medición de fixtures: Recuerdos 9/29, Los obreros 8/30, Perdón amor 5/28 líneas largas.

## 2026-11-28 — Ajustes de plantillas

- Logo unificado en la esquina (`x 0.895 · y 0.065`) en T1, T1_PIZARRA, T1_POLAROID y T5_SPLIT.
- T5_SPLIT: contenido centrado en el panel derecho.
- Se eliminan T1_AMBIENTE y T7_EDITORIAL; el catálogo pasa de 16 a 14.
- `KUMBIA_DEBUG=1` imprime la región resuelta del logo.

## 2026-11-28 — Volumen y logo movible

- Deslizador de volumen y botón de silencio.
- «Ajustar logo…»: recuadro arrastrable, guardado global por plantilla en `%APPDATA%`.
- Se corrige el logo de T1, que quedaba sobre el borde superior.

## 2026-11-28 — Auditoría de las plantillas

- El CLI ignoraba el formato del manifiesto y deformaba las verticales; ahora manda `format`.
- T3 deja de mostrar el sticker `LETRA`.
- Siete verticales pasan de `x 0.08 · w 0.84` a `x 0.10 · w 0.80`.
- Queda pendiente la composición vertical (mitad inferior vacía) y el logo de T2 sobre el borde.

## 2026-11-28 — Ronda 1 de correcciones

- Ocho frentes: parámetros completos, diálogo nativo, volcado al exportar/cerrar, cuatro fallos de FFmpeg, cota de fps, cuatro pérdidas de LRC, nota real y respaldo del sidecar.
- Detalle completo en [51 · Ronda 1](51-decisiones-tecnicas.md#d-t01).
- 94 pruebas en verde.

## 2026-11-28 — Ronda 2 de correcciones

- Geometría de plantilla validada; compositor con avisos de degradación; desbordes del stack; un solo punto de decisión visual; CLI estricta; tags sin datos fabricados; candado recuperable.
- Detalle completo en [51 · Ronda 2](51-decisiones-tecnicas.md#d-t10).
- 99 pruebas en verde; renders reales de las plantillas corregidas.

## 2026-11-28 — El look elegido llega al MP4

- Fuera de T1, el export ignoraba estilo, paleta y subrayado: el preview los aplicaba y el manifiesto no los declaraba.
- `apply_ui_params` vuelca ahora todas las elecciones de la ventana; preview y export pasan por `manifest_look`.
- Prueba nueva con T3 y preview real con Neón/Fuego/Línea fina. Detalle en [D-T20](51-decisiones-tecnicas.md#d-t20).

## 2026-11-28 — Documentación atomizada

- Este árbol: un tema por documento, índice en [docs/README.md](../README.md), contratos con dueño único y citas por ruta e ID.
- Se consolidaron las dos bitácoras de `AUDITORIA.md` en [50](50-decisiones-de-producto.md) / [51](51-decisiones-tecnicas.md) y esta cronología.
- `AUDITORIA.md` queda como puerta de entrada para un auditor externo.

## 2026-11-29 — La tipografía por defecto coincide entre app y CLI

- `manifest_look` caía a Sniglet si el manifiesto no declaraba `font`; la ventana arrancaba con Lilita One.
- El fallback es ahora `lilita_one` en `manifest_look`, el único punto de decisión del producto. Prueba nueva en `pipeline.rs`.
- Detalle en [D-T21](51-decisiones-tecnicas.md#d-t21).

## 2026-11-29 — Vertical de tres, logo por formato y karaoke

- El formato vertical queda en **T3, T3_PIZARRA y T3_CARTEL**; se retiran cinco diseños y el catálogo baja a 9 ([D-T22](51-decisiones-tecnicas.md#d-t22)).
- `apply_params` devuelve la región del logo de la plantilla activa; el recuadro ya no usa la posición del horizontal ([D-T23](51-decisiones-tecnicas.md#d-t23)).
- Se elimina el selector de portada y la animación `breathe` de los manifiestos ([D-T24](51-decisiones-tecnicas.md#d-t24)).
- Se elimina «Revisar letra» de la interfaz; queda `kumbia lint` en consola ([D-T25](51-decisiones-tecnicas.md#d-t25)).
- La línea activa se pinta con barrido de karaoke por caracteres, en orden de lectura si hay dos renglones ([D-T26](51-decisiones-tecnicas.md#d-t26)).
- Nuevo botón **«Usar este segundo»** en vertical para fijar el inicio del clip. 102 pruebas de workspace y 5 de app.

## 2026-11-29 — Dos renglones, resaltado, logo y portada propia

- El barrido corta por el hueco real entre renglones: el superior se completa antes de empezar el inferior ([D-T27](51-decisiones-tecnicas.md#d-t27)).
- Selector **Resaltado**: barrido progresivo o completo, guardado por proyecto ([D-T28](51-decisiones-tecnicas.md#d-t28)).
- El logo manual ya se guarda aunque salga de la zona segura; se acota al cuadro y se salta la validación de manifiesto ([D-T29](51-decisiones-tecnicas.md#d-t29)).
- Portada propia desde archivo, con vuelta a la del audio; en vertical, encuadre y zoom manuales ([D-T30](51-decisiones-tecnicas.md#d-t30)).
- 105 pruebas de workspace y 6 de app.

## 2026-11-29 — Familia Gradiente cinematográfica

- Tres plantillas nuevas: **Gradiente Horizontal — Foto derecha**, **Foto izquierda** y **Gradiente Vertical — Foto superior**; el catálogo queda en 12.
- Fondo degradado generado desde el color dominante de la foto, con presets manuales.
- Foto a sangre con bordes fundidos, ficha y barra cinematográficas, y encuadre manual también en las horizontales.
- Se reutilizan regiones, sincronización, ficha y export; la piel compartida vive en `templates/LYRICS_BASE`.
- Detalle en [D-T31](51-decisiones-tecnicas.md#d-t31). 107 pruebas de workspace y 6 de app.

## 2026-11-29 — La X no cerraba la ventana

- `onCloseRequested` terminaba llamando a `destroy()`, pero la ACL no concedía `core:window:allow-destroy`: cada intento de cierre se rechazaba y el proceso había que matarlo ([D-T32](51-decisiones-tecnicas.md#d-t32)).
- Se concede el permiso y el manejador vuelca la escritura pendiente con un tope de 1,5 s antes de destruir.
- Verificado con WebView2 y CDP: cierre sin canción, con canción abierta y con autoguardado pendiente; los tres terminan el proceso.

## 2026-11-29 — Fondo, letra y encuadre a medida

- El fondo de las Gradiente extrae **dos acentos** de la foto y admite colores, dirección e intensidad manuales.
- La letra gana tamaño, grosor, color, alineación, interlineado, cantidad de bloques y aire; el tamaño se acota a la región ([D-T33](51-decisiones-tecnicas.md#d-t33)).
- El encuadre de la portada se guarda **por formato**: `artwork_h_*` para 16:9 y `artwork_focus_*`/`artwork_zoom` para 9:16.
- El grosor se simula con `feMorphology` porque las fuentes empaquetadas tienen una sola cara.
- Previews: `out/peso2-semibold.png`, `out/peso3-bold.png`, `out/lyrics-h-custom.png`, `out/lyrics-v-custom.png`, `out/gap-0.6.png`, `out/gap-1.8.png`. 111 pruebas de workspace y 9 de app.

## 2026-11-29 — Volver a los valores por defecto

- Nuevo botón **Restablecer valores…** en la barra superior, con confirmación nativa.
- `reset_project` devuelve estilo, ficha, tipografía, colores, fondo, portada, encuadre, fps y logo de la plantilla actual a los valores de su manifiesto; la ficha vuelve a los tags del audio.
- Conserva canción, letra, formato y diseño. Borra solo la posición manual del logo de la plantilla actual.
- 111 pruebas de workspace y 11 de app.

## 2026-11-29 — Letra manual y editor de tiempos

- Nuevo botón **Letra…** y editor modal para audios sin letra: pegar/cargar texto, preparar líneas, reproducir y **Marcar línea** con el reloj de audio.
- Edición completa: deshacer la última marca, ajustar ±50 ms, borrar/insertar líneas, exportar e importar `.lrc`.
- El sidecar pasa a **esquema 2** con `manual_lyrics` y `lyrics_source`; los sidecars v1 siguen abriendo.
- Se puede alternar entre la letra del tag y la manual sin borrar ninguna; en esa versión el audio y sus tags no se tocan (la escritura explícita llegó después).
- Exportar se habilita cuando hay al menos una línea con tiempo. 111 pruebas de workspace y 16 de app.
- Verificado con la app real: abrir un MP3 sin letra, guardar tres líneas, reabrir y exportar un clip de 2 s.

## 2026-11-29 — Editor de letra completo: fines, transporte y tags

- Cada línea tiene **inicio y fin**. El fin manual es opcional; si falta, se calcula como el inicio siguiente menos 40 ms. El barrido termina en ese fin.
- El editor incorpora **línea de tiempo y volumen**, y permite dividir/unir líneas además de editar y borrar.
- El sidecar sube a **esquema 3** con `manual_lines`; los fines manuales se conservan y los automáticos se recalculan.
- **Guardar en el audio…** escribe el LRC estándar y un comentario `KUMBIA_EDITOR:` con el JSON de líneas, previa confirmación y copia `.kumbia-bak`. Ida y vuelta verificada en MP3, FLAC y M4A; WAV queda por validar.
- 114 pruebas de workspace y 17 de app.

## 2026-11-30 — El editor de letra sigue la letra

- El texto del panel izquierdo se convierte en líneas del panel derecho mientras se escribe o pega; no reescribe el textarea ni mueve el cursor.
- «Marcar inicio» y «Marcar fin» avanzan a la línea siguiente; el fin ya no devuelve la selección a la línea terminada ([D-T34](51-decisiones-tecnicas.md#d-t34)).
- Se corrige el «Fin NaN:NaN.NaN» de las líneas sin fin calculado.
- Verificado con WebView2/CDP sobre una copia del audio: tres líneas escritas, dos marcas con avance, cuarta línea añadida y sidecar guardado.

## 2026-11-30 — Familia Editorial

- Dos plantillas nuevas: **Editorial — Horizontal** y **Editorial — Vertical**; el catálogo queda en 14 (9 + 5).
- Tres colores planos (fondo, apoyo, acento) con **nueve variaciones**, incluida la naranja de la referencia; modo manual que no altera el preset ([D-T35](51-decisiones-tecnicas.md#d-t35)).
- Panel de foto, fila de metadatos sin repetir el artista, disco con vinilo reemplazable, artista opcional y reproductor al pie. La franja `NEXT` de la referencia no existe.
- Encuadre independiente por formato y respeto de la zona segura de Shorts en la vertical.
- Previews y exportaciones: `out/editorial-h.png`, `out/editorial-v.png`, `out/editorial_h_v3.png`, `out/editorial_h_manual.png`; 60/60 fotogramas y 2,000 s por formato. 118 pruebas de workspace y 19 de app.

## 2026-11-30 — Montserrat y jerarquía tipográfica

- La familia Editorial pasa a **Montserrat** con cinco caras reales (500, 600, 700, 800, 900), empaquetadas para preview y export ([D-T36](51-decisiones-tecnicas.md#d-t36)).
- Jerarquía por rol: artista Black, letra ExtraBold (o Bold), título Bold, metadatos SemiBold/Medium y tiempos Medium.
- El control de grosor llega hasta Black y se añade **espaciado entre caracteres**; la letra por defecto usa tracking negativo editorial.
- Previews: `out/editorial-h-montserrat.png` y `out/editorial-v-montserrat.png`. 119 pruebas de workspace y 19 de app.

## 2026-11-30 - Sistema tipográfico de Gradiente cinematográfica

- La familia Gradiente pasa a **Sora** para la letra, **Space Grotesk** para artista/título, **Manrope** para metadatos y **DM Sans** para tiempos y controles ([D-T37](51-decisiones-tecnicas.md#d-t37)).
- Las cuatro familias viajan con caras reales (Sora 500–800; Space Grotesk 500/700; Manrope 500/600; DM Sans 400/500) en preview y export.
- El selector de fuentes se filtra por familia: Gradiente ofrece las cuatro; Editorial se queda en Montserrat; una fuente vieja se conserva como **heredada**.
- La composición, las regiones y el resto de la identidad no cambian. Previews: `out/lyrics-sora.png`, `out/lyrics-sora-izq.png`, `out/lyrics-sora-v.png` y `out/lyrics-sora-export.png`; 124 pruebas de workspace y 19 de app.

## 2026-11-30 - Perfiles tipográficos por familia

- Cada familia guarda su propio perfil tipográfico en `params.family_profiles` del sidecar: Gradiente, Editorial y Chicha dejan de compartir fuente, peso, tamaño, color, alineación, interlineado, líneas, aire y espaciado ([D-T38](51-decisiones-tecnicas.md#d-t38)).
- Cambiar de plantilla guarda el perfil de la familia anterior y restaura el de la nueva; cambiar entre variantes de una misma familia conserva el perfil.
- **Restaurar tipografía de esta familia** devuelve solo el perfil activo a los defaults del manifiesto. Un sidecar viejo sin el campo sigue abriendo; no hay archivo nuevo de preferencias.
- Pruebas nuevas de ida y vuelta del perfil y de compatibilidad con sidecars viejos.

## 2026-11-30 - Inspector en acordeón y filtrado por familia

- El panel derecho pasa a **siete secciones plegables**; Canción e Identidad abren por defecto ([D-T39](51-decisiones-tecnicas.md#d-t39)).
- Canción reúne metadatos y nivel de ficha; Identidad muestra formato, familia y diseño agrupado con `optgroup`; Imagen reúne portada, encuadre, disco e insignia; Letra, Color y fondo, Salida y Avanzado completan el orden.
- Se ocultan los controles sin efecto: logo sin región `wordmark`, portada y encuadre sin región `artwork`, controles chicha en Gradiente/Editorial. `TemplateOption` expone `has_artwork` y `has_wordmark`.
- Estilo, paleta y subrayado se filtran por familia; un valor viejo se conserva como **(heredado)** con aviso. **Restablecer esta familia** reinicia tipografía y color.
- Al volver a chicha desde otra familia, estilo, paleta y subrayado se restablecen a `gradient`, `chicha` y `brush`.
- 124 pruebas de workspace y 21 de app; `fmt`, `clippy`, `tsc` y `vite build` limpios. Panel verificado en WebView2 con un catálogo simulado: grupos, filtros, avisos y regreso a chicha.

## 2026-11-30 - Barras con valor relativo al default

- Cada barra del inspector muestra una píldora con la **diferencia respecto al valor por defecto** (`0` en el default, `+0.15`, `−1`) y una marca blanca en la pista con ese punto de partida ([D-T40](51-decisiones-tecnicas.md#d-t40)).
- Los defaults de tipografía salen del manifiesto y del perfil de la familia activa; encuadre, zoom, intensidad y disco usan el valor de fábrica de la ventana.
- El valor absoluto sigue siendo el que se guarda en el sidecar; la mejora es solo de lectura y no cambia el render. Las barras de transporte quedan fuera.
- Verificado en WebView2: `0` al abrir, `+0.15`, `+0.1`, `−0.2` y `−1` al mover, y marca de default recolocada según el rango.

## 2026-11-30 - Quitar portada y PNG con transparencia

- La sección Imagen incorpora **Quitar imagen**: deja la canción sin portada aunque el audio traiga una. `params.artwork_none` guarda la decisión y **Usar la del audio** la revierte ([D-T41](51-decisiones-tecnicas.md#d-t41)).
- Se corrige el fondo blanco de los PNG recortados: la app convierte el alfa recto de `image` al alfa premultiplicado de `tiny-skia` antes de componer.
- Los marcos `framed` y `polaroid` se pintan solo como borde; el interior queda libre para la transparencia. Las fotos opacas se ven igual.
- El sidecar sigue en esquema 3; `artwork_none` es aditivo y los proyectos viejos abren con `false`. 125 pruebas de workspace y 21 de app.

## 2026-11-30 - Título y artista junto al reproductor editorial

- Las plantillas Editorial incorporan la región `track`: título de la canción y artista debajo, justo antes de la barra de progreso, como en la referencia ([D-T42](51-decisiones-tecnicas.md#d-t42)).
- La fila superior deja de repetir el título; el bloque se oculta en el cierre para no tapar el logo de salida.
- El texto sobre la foto es editable y opcional: `editorial_photo_text` permite escribir otro nombre; vacío usa el artista. La casilla «Mostrar texto sobre la foto» lo oculta.
- La vertical ajusta la letra y baja el reproductor para dejar sitio al nuevo bloque. Previews: `out/editorial-track-h5.png`, `out/editorial-track-h30.png` y `out/editorial-track-v5.png`.

## 2026-11-30 - Catálogo tipográfico por familia

- Editorial amplía su selector a **Montserrat, Archivo Black, Sora y League Spartan**; Gradiente mantiene **Sora, Manrope, Space Grotesk y DM Sans** y ahora ofrece todas sus caras reales ([D-T43](51-decisiones-tecnicas.md#d-t43)).
- Se incorporan Montserrat 400, Sora 400, Space Grotesk 400/600, Manrope 400/700/800, DM Sans 600–900 y League Spartan 400–900. Archivo Black conserva su única cara 400.
- El selector de grosor se filtra por los pesos reales de la fuente; al cambiar de fuente se elige el peso más cercano disponible. Los valores viejos quedan como **(heredado)**.
- La interfaz muestra cada nombre en su tipografía y una muestra «Aa Kumbia 123». El render y la exportación siguen usando las caras embebidas en Rust.
- Previews: `out/font-league.png` y `out/font-manrope.png`. 130 pruebas de workspace y 21 de app.

## 2026-11-30 - Letra limpia, líneas estrictas y controles de reproducción

- La letra activa se dibuja recta y uniforme: se eliminan las rotaciones por carácter, los tamaños por palabra y el desplazamiento de entrada. El estilo sólido ya no lleva contorno ([D-T44](51-decisiones-tecnicas.md#d-t44)).
- Con «Activa y siguiente», los huecos muestran la próxima línea, no la anterior. La línea anterior solo aparece con tres bloques visibles.
- Editorial añade tres tamaños independientes en **Pista**: título, artista y línea de tiempo.
- El volumen muestra su porcentaje (solo previsualización; el export usa el audio original) y el reproductor incorpora **Stop**, que vuelve a 0:00.
- Previews: `out/clean-lyrics.png`, `out/lines-3.9d.png`, `out/lines-4.1d.png`. La vertical separa letra, pista y progreso (`out/editorial-v-fix.png`). 133 pruebas de workspace y 21 de app.

## 2026-11-30 - Vertical sin disco y metadatos ajustables

- Editorial Vertical elimina la región `cover` y la retícula de puntos: la foto gana alto, los metadatos suben y la letra dispone de más espacio; título/artista y línea de tiempo quedan separados al pie ([D-T45](51-decisiones-tecnicas.md#d-t45)).
- Álbum, sello y año tienen tamaño independiente en horizontal y en vertical. Cada formato guarda sus tres valores y no pisa los del otro.
- Los controles de disco/insignia se ocultan en la vertical porque no hay región `cover`; `TemplateOption.has_cover` expone esa capacidad.
- Preview: `out/editorial-v-sin-logo.png`. 133 pruebas de workspace y 21 de app.

## 2026-11-30 - Pantalla final configurable

- Nueva sección **Cierre**, disponible en todas las plantillas y formatos: activación, duración, transición, fundido de audio, mensaje, llamada, logo, elementos y colores ([D-T46](51-decisiones-tecnicas.md#d-t46)).
- En vertical muestra logo y mensaje promocional; en horizontal deja dos zonas visuales para las recomendaciones de YouTube.
- El fundido de audio se aplica al MP4 con `afade`; el volumen del reproductor no se exporta. El preview recibe el final del clip para mostrar el cierre en el mismo punto que la exportación.
- Previews: `out/end-h2.png` (horizontal) y `out/end-h.png` (vertical). Clip de prueba con fundido: `out/end-h2.mp4`. 135 pruebas de workspace y 21 de app.

## 2026-12-01 - Cierres YouTube/TikTok y final del Short

- El cierre de YouTube usa el logo oficial y la animación original de suscripción; el video se superpone en el espacio libre.
- **Marcar final** guarda el segundo actual en *Hasta*; *Desde* y *Hasta* se persisten en el sidecar y se recuperan al abrir.
- En vertical, el cierre empieza 1 segundo después de *Hasta* y su duración se suma al total exportado. En horizontal se mantiene la superposición actual.
- Nuevo cierre vertical de TikTok, independiente y opcional, renderizado con HyperFrames: logo, `@Kumbia_Sound` y llamada a seguir el canal en YouTube ([D-T47](51-decisiones-tecnicas.md#d-t47)).
- Preview y export comparten los mismos videos de cierre; el MP4 de prueba vertical dio 9,000 s para 2 s de clip + 1 s + 6 s de cierre.

## 2026-12-01 - Editorial: imagen limpia, logo y posición de letra

- La imagen editorial deja de ser un disco con vinilo: se muestra tal como se carga, conservando su proporción y sin máscaras ni marcos.
- El logo del canal se suma a la parte superior izquierda de la vertical, con imagen propia u oficial y tamaño ajustable.
- La horizontal no lleva logo en la fila superior: los metadatos conservan su ancho y su posición originales ([D-T49](51-decisiones-tecnicas.md#d-t49)).
- La letra de Editorial se puede subir o bajar con un control persistente; el valor por defecto la sube respecto de la posición anterior.
- Solo cambian `EDITORIAL_H` y `EDITORIAL_V`; preview y export usan el mismo compositor ([D-T48](51-decisiones-tecnicas.md#d-t48)).

## 2026-12-01 - Letra simplificada y configuración por formato

- La sección **Letra** retira Interlineado, Aire entre bloques y Espaciado entre caracteres. Los proyectos existentes vuelven al valor del manifiesto ([D-T50](51-decisiones-tecnicas.md#d-t50)).
- Horizontal y vertical guardan su propia composición y salida: ficha, colores, fondo, posición de letra, tamaños, cierre, recorte y fps. Cambiar de formato ya no copia esos valores ([D-T51](51-decisiones-tecnicas.md#d-t51)).
- Canción, letra, metadatos, tipografía e imágenes elegidas siguen siendo compartidos; cada formato conserva además su plantilla.

## 2026-12-01 - Logo móvil, horizontal completo y exportación con aviso

- El logo de Editorial V se puede mover en horizontal y vertical con dos controles; sus valores por defecto mantienen la posición actual ([D-T53](51-decisiones-tecnicas.md#d-t53)).
- La imagen editorial de la horizontal también gana **Posición horizontal** y **Posición vertical**, además del tamaño ([D-T55](51-decisiones-tecnicas.md#d-t55)).
- En 16:9 desaparecen **Desde** y **Hasta**: el video se exporta completo. En 9:16 se mantienen para elegir el extracto.
- La barra de exportación muestra porcentaje, tiempo restante estimado y emite una campana al terminar; el aviso es común a todas las plantillas y formatos ([D-T54](51-decisiones-tecnicas.md#d-t54)).

## 2026-12-01 - Animación completa y transparencia en el cierre de YouTube

- `pipeline.rs` decodifica el WebM de suscripción con `-c:v libvpx-vp9` para preservar su canal alfa, amplía el recorte a `1040x240` (`y=790..1030`) para no cortar el cursor inferior y reproduce los `3,34 s` completos con `eof_action=pass` ([D-T52](51-decisiones-tecnicas.md#d-t52)).
- El preview de escritorio alinea su geometría, retraso tras el fundido (`0,40 s`) y duración completa para ocultar el overlay al terminar la animación.

## 2026-12-01 - Cierre horizontal minimal

- El cierre horizontal deja solo el logo del canal grande y centrado, con la animación de suscripción centrada debajo ([D-T57](51-decisiones-tecnicas.md#d-t57)).
- Mensaje, llamada y zonas dejan de dibujarse en horizontal; el cierre vertical y el de TikTok conservan su composición.
- La misma pantalla se aplica a todas las plantillas horizontales.

## 2026-12-02 - Familias renombradas y personalización transversal

- La segunda familia pasa a llamarse **Gradiente** y la tercera **Editorial**; Chicha conserva su nombre. Los identificadores internos no cambian ([D-T58](51-decisiones-tecnicas.md#d-t58)).
- Posición de letra, logo propio con tamaño/posición y **Pista** funcionan en las tres familias, en horizontal y vertical. En Chicha y Gradiente, Pista escala las filas de la ficha y los tiempos.
- El color manual de letra solo pinta la línea activa; la anterior y la siguiente quedan en gris en todas las familias.
- El catálogo Chicha se recorta a las mejores: T1, T5_SPLIT y T6_ASIMETRICA se ocultan del selector pero siguen embebidas para proyectos viejos; T1_POLAROID queda como base horizontal ([D-T59](51-decisiones-tecnicas.md#d-t59)).

## 2026-12-02 - Calibración por finales y «Cerrar huecos»

- El editor permite marcar el final sin inicio con el botón grande **Marcar final**, que avanza a la siguiente línea; los botones pequeños **Inicio** y **Final** de cada fila marcan sin avanzar ([D-T60](51-decisiones-tecnicas.md#d-t60)).
- **Cerrar huecos** deriva inicios desde los finales, estira huecos de hasta 1 s y respeta los mayores, con vista previa y un solo paso de deshacer.
- **Cerrar huecos** solo se activa si la primera línea de la letra tiene inicio y final manuales; sin ese ancla no se calcula el plan.
- El guardado, «Guardar en el audio» y la exportación LRC se bloquean si queda un final sin inicio.
- Cada fila separadora tiene un botón **♪ Nota** que convierte esa misma fila en marcador instrumental; sigue siendo frontera de estrofa y no agrega líneas ([D-T61](51-decisiones-tecnicas.md#d-t61)).
- **Borrar tiempos…** quita los tiempos de la letra activa y, si existen, del audio; conserva el texto y respalda antes ([D-T62](51-decisiones-tecnicas.md#d-t62)).
- La barra del editor de letra avanza con el audio y el tiempo, y se puede arrastrar sin que el reloj la pise ([D-T63](51-decisiones-tecnicas.md#d-t63)).
- La letra del editor queda provisional hasta pulsar **Guardar**; al cerrar con cambios se puede guardar, descartar o cancelar, y el bloqueo por finales huérfanos ya no impide cerrar ([D-T64](51-decisiones-tecnicas.md#d-t64)).
- **Posición vertical de la letra** amplía su rango a ±0.4 en la interfaz y en el motor ([D-T65](51-decisiones-tecnicas.md#d-t65)).
- **Tamaño del logo** amplía su máximo de `+0.2` a `+0.4` en la interfaz y en el motor ([D-T66](51-decisiones-tecnicas.md#d-t66)).
- La exportación sube de calidad sin cambiar resolución: `libx264` pasa a `preset medium` y `CRF 16` en horizontal y vertical ([D-T67](51-decisiones-tecnicas.md#d-t67)).
- **Pista** estrena posición horizontal y vertical del grupo de ficha y pista, compartida por todas las plantillas y guardada por formato; la línea de tiempo conserva su posición ([D-T68](51-decisiones-tecnicas.md#d-t68)).
- **Texto sobre la foto** deja de ser exclusivo de Editorial y aparece en todas las plantillas con portada, con posición horizontal y vertical, apagado por defecto ([D-T69](51-decisiones-tecnicas.md#d-t69)).

## 2026-12-03 - Inspector en pestañas por fase

- El panel derecho pasa de acordeón de nueve secciones a **cuatro pestañas** alineadas con el flujo: **Canción · Diseño · Letra · Salida**. Diseño reúne Identidad, Imagen, Pista y Color y fondo; Salida reúne fps, Cierre y Avanzado. Los grupos siguen siendo plegables y abren por defecto.
- El botón **Letra…** del topbar se muda a la pestaña Letra como **Editar y sincronizar…**; el modal, su flujo y sus garantías no cambian.
- Cada pestaña enciende un **punto ●** cuando algún control aplicable difiere del valor de fábrica: barras contra su default, selects contra los `default_*` de la plantilla activa, casillas y colores contra su fábrica. Los controles sin efecto en la plantilla activa no cuentan.
- Flechas ←/→ recorren las pestañas (roving tabindex) y la activa se recuerda durante la sesión. El inspector pasa de 330 a 360 px y el scroll queda dentro del panel activo.
- Sin cambios de motor, sidecar, preview ni exportación. Diseño y decisiones: [spec del inspector con pestañas](../superpowers/specs/2026-12-03-inspector-pestanas-diseno.md). `tsc` y `vite build` limpios; pestañas, teclado y punto verificados por DOM en navegador.

## 2026-12-03 - Pulo de las pestañas: guía, teclado y punto de medios

- Los mensajes del flujo sin letra dejan de apuntar al botón viejo «Letra…» y nombran **Editar y sincronizar…** en la pestaña Letra; lo mismo en los documentos de uso y de errores.
- La barra espaciadora **activa la pestaña enfocada** con una canción cargada (antes disparaba reproducción); Enter ya funcionaba.
- El punto ● gana fábrica en estilo, paleta y subrayado para plantillas sin default (T2, T3…), con el mismo fallback que «Restablecer esta familia», y en dirección del fondo (`diagonal`) y transición del cierre (`fade`). Elegir imagen, insignia o logo propios o **Quitar imagen** enciende el punto de Diseño cuando su grupo está visible.
- Accesibilidad: `aria-controls` en las pestañas y `tabindex` en los paneles; `.tabpanel` endurecido con `:not(.hidden)` para no depender del `!important` de `.hidden`. §5.11 del doc 35 pasa a su lugar tras las dos §5.10.
- Sin cambios de motor ni de sidecar. `tsc`/`vite build`, `fmt`, `clippy -D warnings` y las 149 pruebas del workspace en verde; teclado y punto con canción confirmados a mano.

## 2026-12-03 - Contrato de familias: identidad y menús en datos

- Cada familia pasa a ser **un archivo** (`templates/familias/<id>.json`): identidad (rótulo, descripción, nota de tipografía) y menús (fuentes, estilos, paletas, subrayados), embebido en el binario. Los 14 manifiestos declaran `"family"`; sin el campo se deriva por `backdrop` como antes ([D-T70](51-decisiones-tecnicas.md#d-t70)).
- La ventana consume `list_families` y ya no tiene familias en su código: optgroups, desplegables filtrados e insignia salen de los datos. Los tres menús vacíos ocultan el bloque de color (el caso Editorial).
- **Perfiles de aspecto por familia**: el sidecar pasa de tres claves fijas a mapa abierto; el perfil guarda tipografía y aspecto (estilo, paleta, subrayado y fondo). Cruzar de familia restaura lo de la destino, cambiar de variante conserva lo del usuario y muere la regla provisional de reset al volver a Chicha. Al abrir, `params` manda y el perfil se siembra desde él.
- Validación que blinda la ampliación: familia con archivo, defaults de plantilla dentro del menú, fuentes de plantilla dentro de la familia, catálogo completo resoluble. La fábrica de un select sin default es el primer ítem del menú (los tres fallbacks históricos, ahora derivados).
- Prueba de «no se rompe»: una familia falsa con menú ampliado y una plantilla apuntada aparece en la ventana sin tocar `main.ts`; descartada antes del commit.
- Contrato canónico en [14 · Contrato de plantilla](../especificacion/14-contrato-de-plantilla.md#familia); modelo en [13](../especificacion/13-modelo-de-datos.md); diseño en [spec](../superpowers/specs/2026-12-03-contrato-familias-design.md). 160 pruebas de workspace + 51 de la app en verde; `fmt`, `clippy`, `tsc` y `vite build` limpios.

## 2026-12-03 - Logo precargado y calidad de previsualización

- El logo que ya trae la app —wordmark de la plantilla o logo oficial— se ajusta con los mismos controles que uno propio: tamaño y posición por canción y formato. `logo_customized` distingue fábrica de ajuste; los centros de los manifiestos se recalibraron y `plantillas.json` queda como compatibilidad ([D-T71](51-decisiones-tecnicas.md#d-t71)).
- El arrastre usa el rectángulo real del logo y escribe `editorial_logo_x/y` en el proyecto; ya no guarda un ajuste global por plantilla. Reset vuelve a los defaults del manifiesto.
- El logo oficial y el propio se reducen con filtro bicúbico; se corrigió el vecino más cercano de `draw_centered` que los pixelaba.
- **Calidad de previsualización:** Automática, 100 %, 75 % o 50 % en Salida. Es una preferencia local (`localStorage`) y solo cambia la pausa; al reproducir se mantiene el tope de 960 px ([D-T72](51-decisiones-tecnicas.md#d-t72)).
- Verificación: `cargo test --workspace`, pruebas de la app, `cargo fmt --check`, `clippy -D warnings`, `tsc` y `vite build`.

## 2026-12-10 - Auditoría integral: integridad de escritura y contratos con paridad (fases 0-1)

- La auditoría completa (arquitectura, rendimiento, persistencia/seguridad, frontend) deja de ser solo diagnóstico: se implementan sus fases 0 y 1. Escritura de tags atómica con verificación por relectura, respaldo que solo rota tras el éxito y restauración desde `.kumbia-bak` en la UI; guardado de parámetros serializado (cerrar/exportar ya no pierden el último ajuste); sidecar de versión futura rechazado intacto y corrupto preservado sin pisar respaldos (detalle y por qué en [D-T73](51-decisiones-tecnicas.md#d-t73)).
- Serialización escritura/exportación por la marca `writing_audio` bajo el lock de sesión; exportación a temporal hermano con rename al éxito. Escritura atómica compartida (`atomic_write`) en sidecar, overrides, `.lrc` exportado y temporales de cierre (ahora con hash de contenido, no solo longitud).
- Cotas defensivas al leer inputs ajenos: sidecar ≤16 MiB, imágenes ≤32 MiB y decodificación acotada en dimensiones/píxeles en `kumbia-paint`. Superficie Tauri mínima: sin `withGlobalTauri`, opener acotado a abrir rutas, fuera `mp4` del scope de assets.
- Frontend: Espacio ya no roba la activación de botones; el editor de letra atrapa el Tab, bloquea el fondo con `inert` y devuelve el foco; estados con `role="status"`. Nuevos tests de paridad de contratos (ids TS↔HTML, campos `Params` Rust↔TS, cobertura de `currentParams`/fills y divergencia conocida de campos compartidos) para que la clase del bug histórico sea un rojo de CI.
- Limpieza de superficie muerta: fuera `checksum` y `fonts` del manifiesto (nunca leídos; serde ignora las claves viejas) y el `write` muerto del trait de tags, que habría dejado inconsistente el JSON de tiempos.
- Correcciones documentales por deriva verificada contra el código: 18 plantillas (no 14), esquema vigente 4 (no 3), el escritor de tags existe y es atómico, hay caché de líneas sin límite (no «sin caché»), y la calidad manual de preview manda también al reproducir (la decisión D-T72 quedó registrada; el comportamiento vigente es el que describen [22](../arquitectura/22-previsualizacion.md) y la nota de la propia UI).
- Queda para fases siguientes, sin tocar en esta ronda: preview sin PNG por fotograma, LRU de la caché de líneas, fuente única de capacidades/`Params` generado y partición de los módulos grandes. Sin cambios de comportamiento visual ni del resultado de los videos, salvo la ruta temporal de exportación.
- Verificación: `./scripts/check.ps1` completo en verde (fmt, clippy `-D warnings`, tests de workspace y app, tests de frontend y build).

## 2026-12-10 - Auditoría integral: preview sin PNG, medición por tramos y contratos desde los datos (fases 2-3)

- La auditoría sigue con sus fases 2 y 3. **Preview:** fotogramas RGBA crudos a un canvas (sin encode PNG en el backend ni decode en el WebView), dos renderers cacheados por ancho (pausa/play) y tope de 960 px al reproducir también con calidad manual ([D-T74](51-decisiones-tecnicas.md#d-t74)).
- **Rendimiento medido:** el export separa compose/pipe/encode (`compose_ms`/`write_ms`; CLI lo imprime). En EQ-LAP/T1_POLAROID manda componer (85 %), no x264; un solape productor/consumidor probado midió peor (2,3 s vs 1,9 s) y se descartó conservando la medición. Antes, la suite de tags ni se ejecutaba en esta máquina (fixture con otro nombre): al hacerla real aparecieron dos defectos —el temporal sin extensión rompía lofty y el respaldo `.kumbia-bak` no se podía verificar por nombre— y quedaron corregidos con tests vivos.
- **Cache/acotamiento:** LRU de 128 MiB en la caché de líneas del renderer, corte del barrido y mediana de intervalos precomputados, portada decodificada una vez para todas las capas, caras de fuentes deduplicadas por rol y resolución cacheada por id, onda de la sesión reutilizada en el export de la ventana.
- **Estructural:** capacidades derivadas de la familia declarada (ya no del `backdrop`), opciones inyectadas desde `templates/familias/` y `editorial_palettes()`, validación de parámetros declarados en `Template::validate`, constructor único `renderer_from_look` para pipeline/ventana/CLI ([D-T75](51-decisiones-tecnicas.md#d-t75)).
- **Partición mecánica:** `lib.rs` de la app de ~4.460 a ~3.090 líneas (nuevos `lyrics_editor` y `params_apply`); renderer con `boards_glossy`/`boards_split` separados; `main.ts` con `lyrics-text.ts` extraído y testeado. Sin cambios de comportamiento visual ni del resultado de los videos.
- Verificación: `./scripts/check.ps1` completo en verde tras cada extracción; render real medido antes/después (93 → 95,5 fps) con verificación de duración por ffprobe.

## 2026-12-10 - EQ-C01 y NFR-03 descartados por completo

- Por decisión del propietario, EQ-C01 deja de ser equipo objetivo y NFR-03 deja de ser requisito vigente: no se medirá ese equipo ni se persigue cerrar ese presupuesto. Se retiran de pendientes en [11](../especificacion/11-requerimientos-no-funcionales.md) (NFR-03 y NFR-14 marcados como descartados), [03](../producto/03-entorno-y-equipos.md) (sin techo en EQ-C01), [04](../producto/04-fases-y-estado.md) (aceptación solo en EQ-L01), [05](../producto/05-deuda-tecnica.md) §24-25, [41](../operacion/41-rendimiento.md), [34](../identidad/34-rockola.md), la guía de auditoría y la puerta `AUDITORIA.md`. Detalle y por qué en [D-P18](50-decisiones-de-producto.md#d-p18).
- Con esto, la medición en EQ-C01 deja de ser partida abierta: el presupuesto de rendimiento vigente es el que miden EQ-D01/EQ-LAP en 41, sin carácter normativo de aceptación.

## 2026-12-11 — Rockola fase 2: spec, spike y plantilla R-B por CLI

- Spec y plan de la fase 2 en `docs/superpowers/` (audio maestro único pegado en Audition, segmentos con inicio/fin manuales, letra local + offset, cues de foto por época independientes de las canciones).
- Etapa 0 (spike) ejecutada: render completo de 45 min en EQ-LAP en 24,7 min (54,6 fps) y fundido prototipado; detalle en [55](55-spike-rockola-0.md).
- Implementada la plantilla **RB** (sin letra) sobre la referencia del propietario: foto del artista por épocas con texto de etapa, índice con fila activa, mosaico de álbumes únicos (gris salvo el activo) y reproductor inferior con progreso por canción. Modelo `RockolaProject` en `kumbia-core`, programación por segmentos/cues en el renderer, `render_rockola` en el pipeline y comando `render-rockola` en la CLI. Verificado con fotogramas reales en los bordes de tema y de época.
- Pendiente: editor del proyecto rockola en la ventana y las plantillas R-A/R-C.

## 2026-12-11 — Editor de rockola en la ventana

- Quinta pestaña «Rockola»: crear desde el audio maestro o abrir un `.kumbia-rockola.json`, editar segmentos (tiempos, ficha, portada, foto y letra local) y épocas (foto + texto), guardar con escritura atómica y exportar con el progreso y la cancelación existentes.
- Comandos Tauri nuevos (`load_rockola_project`, `new_rockola_project`, `save_rockola_project`, `rockola_preview_frame`, `export_rockola`) sobre una sesión rockola separada de la de canción; la previsualización compone fotogramas RB reales al scrubear/reproducir el maestro.
- Pendiente: R-A/R-C y la revisión visual en televisor.

## Relacionado

- [41 · Rendimiento](../operacion/41-rendimiento.md) — las cifras con su equipo.
- [04 · Fases](../producto/04-fases-y-estado.md) — el estado, no el relato.
- [50](50-decisiones-de-producto.md) / [51](51-decisiones-tecnicas.md) — el porqué.
- [53 · Spike 0](53-spike-0.md) — la prueba que abrió el camino.
