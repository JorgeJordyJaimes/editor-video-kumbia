# 35 · Mapa de familias, tipografía y panel

> **Documento de revisión, no contrato canónico.** Fecha: 2026-12-03. Estado del código: tras [D-T69](../historial/51-decisiones-tecnicas.md#d-t69).
> El objetivo es que otra IA pueda revisar el diseño y proponer un **orden** para el panel derecho **con el contexto real de uso de la app**.
> La sección 0 explica qué es la app, para quién trabaja, qué salidas produce y qué garantías no se pueden romper; el resto describe el estado actual.
> Este documento **no cambia** el comportamiento: describe lo que hay, lo que se hereda y lo que hoy se mezcla.
> Los contratos dueños siguen siendo [13 · Modelo de datos](../especificacion/13-modelo-de-datos.md), [14 · Contrato de plantilla](../especificacion/14-contrato-de-plantilla.md), [30 · Estilo chicha](30-estilo-chicha.md) y [31 · Catálogo](31-catalogo-de-plantillas.md).

---

## 0. La app, su uso y su finalidad

Esta sección existe porque el panel no se ordena en el vacío: se ordena para **un flujo de trabajo concreto**, con un usuario, unas salidas y unas restricciones que no se pueden romper. Sin este contexto, cualquier propuesta de orden corre el riesgo de resolver la simetría del formulario y empeorar el trabajo real.

### 0.1 En una línea

Una aplicación de escritorio para **Windows 11 x64** que convierte **una canción con su letra sincronizada** en un video terminado, con la identidad visual del canal **Kumbia Sound**, en pocos pasos y **sin servicios en la nube**. Entra un audio con su LRC —o con una letra manual creada en la app— y salen fotogramas y un MP4. El usuario elige canción, plantilla y unos pocos parámetros; el motor dibuja el resto ([01 · Qué es](../producto/01-que-es.md)).

### 0.2 Qué es y qué no es

| Es | No es |
|---|---|
| Un **renderizador de plantillas**: la estructura la decide el manifiesto. | Un editor de video con timeline libre, tijeras, capas o efectos por clip. |
| Un **motor determinista**: mismo proyecto + misma versión = mismo video. | Un editor de letras completo: importa LRC o permite escribir una letra manual; **nunca inventa tiempos**. |
| Una **herramienta personal** de un solo usuario principal, con un colaborador ocasional. | Una app de catálogo o biblioteca de miles de temas: trabaja **de una canción a la vez**. |
| Un programa **local**, sin cuentas, telemetría ni suscripciones. | Un producto multiplataforma o 4K: solo Windows 11 x64 y 1080p. |
| Un programa que **lee** el audio y escribe solo el sidecar. | Un programa que escribe en los tags sin una orden explícita y un respaldo `.kumbia-bak`. |

**Consecuencia para el panel:** cada control que se agrega no es una preferencia estética; es una decisión que el usuario tendrá que tomar (o ignorar) en **cada canción**. La app no busca un editor libre, sino que la identidad visual no dependa del criterio de quien edita. Ese es el objetivo de producto que hoy entra en tensión con las tres familias.

### 0.3 Para quién y para qué salidas

| | |
|---|---|
| **Usuario** | Dueño del canal **Kumbia Sound**; cumbia y chicha; ~80 % del material son vinilos digitalizados. |
| **Colaborador** | Ocasional, en su propia máquina; arma videos desde cero y no conoce el sistema de memoria. |
| **Salida 1** | Tema con letra, **16:9**, 3–5 min, para YouTube. |
| **Salida 2** | **Short / reel**, 9:16, fragmento de 30–60 s elegido a mano. |
| **Salida 3** | **Rockola**, 16:9, 30–45 min, 10–15 temas. Fase 2, no implementada. |
| **Salida 4** | **Mix de DJ**, 16:9, multicámara, sin letra. Fase 3, no implementada. |

La fase 1 construyó **tema 16:9 y short 9:16**; lo demás espera ([04 · Fases](../producto/04-fases-y-estado.md), [D-P13](../historial/50-decisiones-de-producto.md#d-p13)). Por eso el catálogo tiene **6 horizontales visibles y 5 verticales**; otras tres horizontales chicha quedan embebidas para proyectos viejos.

[31 · Catálogo](31-catalogo-de-plantillas.md) dice que «la misma canción puede tener una plantilla horizontal y otra vertical». El modelo ya lo permite: `Params` describe el formato activo y `format_profiles` guarda una instantánea de composición y salida por formato, incluida su plantilla. Volver a 16:9 recupera la plantilla horizontal anterior y sus ajustes.

**Consecuencia para el panel:** la familia sigue siendo una propiedad de la plantilla activa, pero cada formato conserva la suya. Un tema puede publicarse en chicha 16:9 y en Editorial 9:16 sin que el cambio de formato arrastre tamaños, colores, posición de letra, cierre ni recorte. La canción, la letra, los metadatos, la tipografía y los archivos de imagen/logo son compartidos.

### 0.4 El flujo real de trabajo

El flujo documentado tiene ocho pasos ([02 · Interfaz y flujo](../producto/02-interfaz-y-flujo.md), [40 · Uso](../operacion/40-uso.md)):

1. **Elegir canción…** — se leen audio, portada y letra; la app informa versos y sincronización.
2. **Previsualizar y recorrer** — play, barra espaciadora y deslizador; el fotograma se compone al vuelo.
3. **Revisar la ficha** — artista, título, álbum, sello y año; lo que falta se omite.
4. **Elegir formato** — `16:9` para el canal, `9:16` para shorts.
5. **Ajustar parámetros** — diseño, ficha, tipografía, estilo, paleta, fondo, subrayado, fps; encuadre y zoom cuando la plantilla lo permite.
6. **Elegir el fragmento** — solo en vertical: *Desde* y *Hasta*, con **«Usar este segundo»** y **«Marcar final»**. En horizontal el video se exporta completo.
7. **Exportar…** — diálogo de guardado, barra con porcentaje y tiempo restante, cancelar y campana al terminar.
8. **Abrir video** — abre el MP4 con el reproductor del sistema.

El **flujo mínimo no exige tocar nada más**: abrir, elegir plantilla y exportar. Los pasos 3 a 6 son ajustes opcionales. El objetivo de producto es que la identidad visual ya venga resuelta; el panel está para **corregir**, no para **diseñar desde cero**.

**Dónde entra el panel en ese flujo:**

| Paso | Qué hace el usuario | Qué debería encontrar en el panel |
|---|---|---|
| 3 · Ficha | Corregir metadatos leídos de los tags. | Contenido, cerca de la vista previa; nada de aspecto. |
| 4 · Formato | Decidir 16:9 o 9:16. | Una decisión de salida, no un parámetro de estilo escondido entre colores. |
| 5 · Ajustar | Elegir familia/diseño y retocar lo que la plantilla permite. | Primero identidad y composición; después, aspecto; al final, salida. |
| 6 · Fragmento | Marcar desde/hasta. | Fuera del inspector, al pie, como hoy. |
| 7 · Exportar | Elegir destino y esperar. | Fuera del inspector; no compite con el diseño. |

**Tensión actual:** el objetivo decía «pocos parámetros» y el inspector ya tiene más de cuarenta controles, muchos de los cuales no aplican a la plantilla activa. Un colaborador ocasional no puede distinguir cuáles son de la familia, cuáles del formato y cuáles se heredaron de la canción anterior.

### 0.5 Principios de producto que deberían ordenar el panel

Estos principios vienen de [01 · Qué es](../producto/01-que-es.md) y explican casi todas las decisiones de [50 · Decisiones de producto](../historial/50-decisiones-de-producto.md):

1. **Una sola identidad visual: cartel chicha.** Lo que cambia entre videos es la densidad y el layout, no el estilo.
2. **Cada dato aparece una sola vez por cuadro.** Ni el título ni el artista se repiten en dos rincones.
3. **La letra es lo único brillante.** Ficha, índice y pasarela van atenuados y quietos.
4. **Diseñar para el contexto de uso:** 9:16 a 30 cm; 16:9 corto a 1 m; rockola a 3 m en televisor.
5. **Plantilla = valores fijos + pocos parámetros.** Si un parámetro no cambia la identidad, no se expone.
6. **La presentación no contamina el archivo.** El LRC dice qué se canta y cuándo; el render decide qué se dibuja en los silencios.

**El principio 1 ya no describe el catálogo.** Nació con la identidad chicha; hoy conviven tres familias con identidades incompatibles. Eso no es un detalle: el panel sigue ofreciendo los parámetros de la primera familia a las otras dos, como si la identidad siguiera siendo una sola. La revisión tiene que decidir si el principio se **reemplaza** por «tres identidades, cada una con sus reglas» o si las familias Gradiente/Editorial son **variantes de presentación** de una misma marca. Hoy el código no declara esa respuesta.

Los principios 2, 3, 4 y 6 siguen vigentes y acotan el orden:

- El panel no debe permitir duplicar un dato que la plantilla ya dibuja (por ejemplo, el artista en la ficha y otra vez en un rótulo).
- La letra manda; los controles de color y tipografía no deberían competir visualmente con los de contenido.
- El mismo panel se usa para un short que se mira a 30 cm y un tema que se mira a 1 m; las decisiones de tamaño no son las mismas.
- Ningún control del panel debe escribir en el audio ni en el LRC: solo en el sidecar.

### 0.6 Por qué hay tres familias

| Familia | Origen | Qué problema resolvía |
|---|---|---|
| **Chicha** | Identidad original del canal. | Pizarra, collage y tipografía rotulada para el material de vinilo. |
| **Gradiente** | Referencia externa que pedía una identidad editorial, no una interfaz web ([D-T31](../historial/51-decisiones-tecnicas.md#d-t31)). | Foto integrada, fondo degradado y letra protagonista, reutilizando el mismo motor. |
| **Editorial** | Referencia que pedía superficies planas, tres colores, disco reemplazable y fila de metadatos ([D-T35](../historial/51-decisiones-tecnicas.md#d-t35)). | Una identidad geométrica distinta, sin tocar la familia cinematográfica. |

Las tres se integraron **sin un motor nuevo**: mismas regiones, `apply_ui_params`, `manifest_look`, `LyricLayout`, sidecar y export. Esa decisión es la causa directa del problema que documenta este archivo: **el motor es compartido, pero la pertenencia de las opciones no se declaró en ninguna parte**. La familia se infiere en la ventana con dos booleanos (`gradient`, `editorial`), no con un contrato.

### 0.7 Lo que el panel no puede romper

Cualquier reordenamiento o filtrado debe conservar estas garantías, porque son el producto:

| Garantía | Qué significa para el panel |
|---|---|
| **WYSIWYG** | Preview y export usan el mismo `Renderer` y el mismo `manifest_look`; un control nuevo no puede tener un camino paralelo. |
| **Determinismo** | Fuentes empaquetadas; `system:` es una excepción documentada. Filtrar fuentes no puede depender de lo instalado en la máquina. |
| **Autoguardado** | Ficha, parámetros y letra manual viven en `<audio>.kumbia.json`; el panel no debe exigir «Guardar» para lo que hoy se guarda solo. |
| **Audio intacto** | Ningún control del inspector escribe en el audio; solo **Guardar en el audio…** lo hace, con confirmación y respaldo. |
| **Un proyecto por canción** | Un solo `Params`; el formato elige plantilla. Hay perfiles tipográficos por familia, pero no presets de estilo ni historial de cambios. |
| **Reset explícito** | **Restablecer valores…** conserva canción, letra, formato y diseño; devuelve el resto a fábrica y borra el logo manual de la plantilla actual. |
| **Rendimiento** | El preview compone cada fotograma al vuelo; agregar controles no puede agregar renders innecesarios. |
| **Accesibilidad del flujo** | El caso feliz debe seguir siendo abrir → elegir plantilla → exportar. |

### 0.8 Resumen del estado actual

El sistema tiene **11 plantillas visibles** repartidas en **tres familias** y tres horizontales chicha ocultas que solo se conservan por compatibilidad:

| Familia | Plantillas | Identidad |
|---|---|---|
| **Chicha** | 9 (6 horizontales, 3 verticales) | Pizarra, collage, tipografía rotulada, stickers, nota y logo. |
| **Gradiente** | 3 (2 horizontales, 1 vertical) | Foto grande, degradado derivado de la foto, letra protagonista, ficha compacta. |
| **Editorial** | 2 (1 horizontal, 1 vertical) | Superficies planas de tres colores, panel de foto, Montserrat/Archivo Black/Sora/League Spartan, disco, metadatos en fila, letra central. |

El panel derecho es **una sola columna larga** con grupos `Ficha`, `Portada` y `Plantilla`; dentro de `Plantilla` conviven estructura, contenido, tipografía, color y opciones de las tres familias.

**Ya resuelto para tipografía:** cada familia tiene su lista de fuentes, sus roles y un perfil persistente en el sidecar. Cambiar de plantilla o de variante ya no reinicia fuente, peso, tamaño, color, alineación ni líneas visibles.

**Lo que sigue mezclado:**

- El selector de estilo de letra ofrece los 4 estilos chicha a todas.
- El selector de paleta ofrece las 7 paletas chicha a todas.
- El selector de subrayado ofrece los 3 subrayados chicha a todas.
- Una Editorial puede terminar con estilo neón y subrayado de pincel, aunque su identidad pida Montserrat sólida sin subrayado; una fuente chicha solo entra como **(heredada)**.
- El botón **Ajustar logo** aparece en Editorial, que no tiene región de logo.
- La **ficha de nivel** está dentro de `Plantilla`, no junto a los metadatos.
- La **insignia del disco** está dentro del bloque Editorial, separada de `Portada`.
- Hay **tres sistemas de color** con nombres que se pisan: `Paleta`, `Fondo` y `Editorial`.

### 0.9 Lo que la revisión debería decidir

1. Si la **familia** es la primera elección y el diseño la segunda.
2. Qué capacidades faltan declarar además de las fuentes: estilos, paletas, subrayados, pesos y medios.
3. Qué pasa con el **resto del look** al cambiar de familia: la tipografía ya se conserva por familia; estilo, paleta y fondo todavía no.
4. Dónde viven los controles de **contenido** (ficha, letra) frente a los de **aspecto** (tipografía, color, medios) y los de **salida** (fps, clip, exportar).
5. Cómo se evita que una opción **no tipográfica** de una familia aparezca en otra.
6. Si la familia es **del proyecto** o **de cada plantilla/formato**, dado que hoy el modelo guarda una sola plantilla activa y el catálogo promete dos configuraciones por canción.
7. Cómo se mantiene el caso feliz de **abrir → elegir plantilla → exportar** sin obligar a recorrer cuarenta controles.
8. Qué debe entender un **colaborador ocasional** en los primeros treinta segundos, sin conocer las familias.

### 0.10 Cómo saber si el orden propuesto sirve

La propuesta debería resolverse con estos tres recorridos, sin híbridos ni controles muertos:

| Recorrido | Situación real | Resultado esperado |
|---|---|---|
| **Tema del canal** | Abrir un tema, revisar ficha, elegir 16:9, quedarse con chicha, exportar completo. | La familia, el diseño y la ficha están a la vista; no hay que tocar tipografía ni color. |
| **Short del mismo tema** | Cambiar a 9:16, elegir una vertical, marcar el fragmento con «Usar este segundo», exportar. | El cambio de formato no arrastra valores de la otra orientación; la familia vertical es explícita. |
| **Prueba de identidad** | Probar Gradiente o Editorial en la misma canción y volver a chicha. | Cada familia recupera su perfil tipográfico; el estilo, la paleta y el subrayado siguen las reglas del manifiesto y no se mezclan silenciosamente. |

Y estas comprobaciones de panel:

- Ningún control visible carece de efecto en la plantilla activa.
- Ningún control de una familia aparece en otra con otro nombre.
- El usuario puede decir en qué familia está sin leer el nombre del diseño.
- Cambiar de familia no destruye el trabajo de la otra: si vuelve, lo recupera.

---

## 1. Cómo está construido el sistema

### 1.1 Capas

| Capa | Qué hace | Archivos |
|---|---|---|
| **Contrato de plantilla** | Manifiesto: formato, regiones, parámetros, piel, estilos de fondo/ficha/barra. | `templates/*/manifest.json`, `crates/kumbia-core/src/template.rs` |
| **Catálogo** | Lista las 11 plantillas visibles, su formato y su contraparte; conserva tres ocultas para proyectos viejos. | `crates/kumbia-render/src/templates.rs` |
| **Piel** | Carga board, wordmark, sticker, nota y fuentes de cada familia. | `crates/kumbia-render/src/skin.rs` |
| **Tipografía** | Catálogo de fuentes empaquetadas, caras y pesos; resolución del peso real. | `crates/kumbia-render/src/fonts.rs` |
| **Look** | Resuelve estilo, paleta, subrayado, resaltado, fuente y layout de letra desde el manifiesto. | `crates/kumbia-render/src/pipeline.rs` |
| **Renderer** | Compone fondo, medios, letra, ficha, barra y logo. | `crates/kumbia-render/src/renderer.rs` |
| **Ventana** | Panel derecho, controles, valores por defecto, guardado y preview. | `apps/desktop/index.html`, `apps/desktop/src/main.ts` |
| **Perfiles por familia** | Guarda y restaura la tipografía de Gradiente, Editorial y Chicha. | `apps/desktop/src/main.ts`, `apps/desktop/src-tauri/src/lib.rs` |
| **Backend de la app** | `Params`, sidecar, preview/export, reset, imágenes. | `apps/desktop/src-tauri/src/lib.rs` |
| **CLI** | Preview y render sin ventana, con la misma resolución de look. | `crates/kumbia-cli/src/main.rs` |

### 1.2 Regla de oro actual

`Params` (ventana) → se inyectan en el manifiesto (`apply_ui_params`) → `manifest_look` resuelve → `Renderer`.

Preview, export y CLI usan el mismo `Renderer` y el mismo `manifest_look`; por eso lo que se ve es lo que sale. La contrapartida es que **la ventana inyecta todos sus parámetros en todas las plantillas**, aunque la plantilla no los declare. El manifiesto declara valores iniciales, no una lista que limite a la ventana.

### 1.3 Lo que sí está separado

| Concepto | Dónde vive | Se aplica a |
|---|---|---|
| Fondo sólido chicha | Piel SVG (`board.svg`) | Chicha |
| Fondo degradado | Generado por el renderer desde la foto o presets | Gradiente |
| Fondo editorial | Generado por el renderer con tres colores | Editorial |
| Ficha chicha | Renderer, filas apiladas | Chicha |
| Ficha cinematográfica | Renderer, filas compactas | Gradiente |
| Ficha editorial | Renderer, fila horizontal | Editorial |
| Barra chicha | Onda | Chicha |
| Barra cinematográfica | Línea fina | Gradiente |
| Barra editorial | Glifo de pausa + tiempos + línea de acento | Editorial |
| Foto / portada | `artwork_path` | Todas las que tienen región `artwork` |
| Disco / insignia | `badge_path` | Editorial |
| Perfil tipográfico | `Params.family_profiles` en el sidecar | Gradiente, Editorial y Chicha, por separado |

---

## 2. Catálogo actual de plantillas

### 2.1 Tabla completa

| ID | Nombre del manifiesto | Formato | Familia | Subfamilia | Contraparte |
|---|---|---|---|---|---|
| `T1` | Reproductor 16:9 *(oculta)* | 1920×1080 | Chicha | Player collage | `T3` |
| `T1_PIZARRA` | Chicha Pizarra Limpia | 1920×1080 | Chicha | Pizarra limpia | `T3_PIZARRA` |
| `T1_POLAROID` | Chicha Polaroid | 1920×1080 | Chicha | Polaroid | `T3` |
| `T2` | Cartel Tipográfico (sin portada) | 1920×1080 | Chicha | Cartel sin foto | `T3_CARTEL` |
| `T5_SPLIT` | Pantalla Dividida (Clementine) *(oculta)* | 1920×1080 | Chicha | Split | `T3` |
| `T6_ASIMETRICA` | Panel + Portada Grande (Obscura) *(oculta)* | 1920×1080 | Chicha | Asimétrica | `T3` |
| `T3` | Vertical 9:16 | 1080×1920 | Chicha | Player vertical | `T1` |
| `T3_PIZARRA` | Vertical Pizarra Limpia | 1080×1920 | Chicha | Pizarra limpia | `T1_PIZARRA` |
| `T3_CARTEL` | Vertical Cartel (sin portada) | 1080×1920 | Chicha | Cartel sin foto | `T2` |
| `LYRICS_H_DER` | Gradiente Horizontal — Foto derecha | 1920×1080 | Gradiente | Foto + texto izquierdo | `LYRICS_V` |
| `LYRICS_H_IZQ` | Gradiente Horizontal — Foto izquierda | 1920×1080 | Gradiente | Espejo | `LYRICS_V` |
| `LYRICS_V` | Gradiente Vertical — Foto superior | 1080×1920 | Gradiente | Foto superior | `LYRICS_H_DER` |
| `EDITORIAL_H` | Editorial — Horizontal | 1920×1080 | Editorial | Panel izquierdo | `EDITORIAL_V` |
| `EDITORIAL_V` | Editorial — Vertical | 1080×1920 | Editorial | Banda superior | `EDITORIAL_H` |

**Orden del catálogo:** `T1, T1_PIZARRA, T1_POLAROID, T2, T5_SPLIT, T6_ASIMETRICA, T3, T3_PIZARRA, T3_CARTEL, LYRICS_H_DER, LYRICS_H_IZQ, LYRICS_V, EDITORIAL_H, EDITORIAL_V`.

En el selector de la ventana se filtran por formato:

- **Horizontal visible (6):** T1_PIZARRA, T1_POLAROID, T2, LYRICS_H_DER, LYRICS_H_IZQ, EDITORIAL_H.
- **Horizontal oculto (3, solo compatibilidad):** T1, T5_SPLIT, T6_ASIMETRICA.
- **Vertical (5):** T3, T3_PIZARRA, T3_CARTEL, LYRICS_V, EDITORIAL_V.

El selector es un `<select>` plano: **no hay optgroups ni una elección previa de familia**. El nombre visible es el `name` del manifiesto; la familia no aparece como dato.

### 2.2 Chicha: lenguaje visual

- Pizarra negra, collage de papeles, borde pintado, textura, stickers.
- Tipografía display Bungee; letra de piel Sniglet; selector global de letra por defecto Lilita One (app/CLI).
- Estilos de letra: degradado, color plano, neón, sombra dura.
- Paletas: chicha, fuego, lima, océano, violeta, dorado.
- Subrayado: pincelada, línea fina, ninguno.
- Foto: enmarcada, polaroid o a sangre según la plantilla; en horizontal el encuadre es automático; en vertical hay punto focal y zoom.
- Ficha apilada; barra con onda; nota instrumental; logo de esquina.
- Sin control de fondo: el fondo es la pizarra de la piel.

**Cuándo se elige:** es la identidad base del canal y la opción por defecto para el tema 16:9 y el short. Sirve cuando la portada del vinilo y el collage son parte del atractivo, cuando se quiere densidad visual y cuando no se quiere decidir tipografía ni color: la plantilla ya trae el lenguaje del canal.

**Subfamilias visuales:**

| Subfamilia | Plantillas | Rasgo |
|---|---|---|
| Player collage | T1, T1_POLAROID, T5_SPLIT, T6_ASIMETRICA | Foto y letra conviven con collage/polaroid/bleed. |
| Pizarra limpia | T1_PIZARRA, T3_PIZARRA | Sin collage; pizarra y un acento. |
| Cartel sin foto | T2, T3_CARTEL | Sin `artwork`; tipografía y ficha mandan. |
| Player vertical | T3 | Foto arriba, título, barra y letra. |

### 2.3 Gradiente: lenguaje visual

- Fondo degradado generado desde la foto (dos acentos) o presets; intensidad y dirección.
- Foto a sangre en su región, con máscara que funde el borde que da al texto y el pie.
- Letra protagonista, ficha compacta debajo, barra fina con tiempos; sin sticker.
- Fuente display **Space Grotesk**; letra **Sora Bold** por defecto; título Space Grotesk Bold; metadatos Manrope Medium/SemiBold; tiempos DM Sans Medium. El look por defecto sigue siendo sólido, paleta `cine`, sin subrayado y con barrido.
- Jerarquía fija por rol: la letra manda; el título y los metadatos usan familias distintas para no competir con la foto.
- El selector de la letra ofrece Sora, Space Grotesk, Manrope y DM Sans; las demás fuentes quedan como opción heredada para proyectos viejos.
- Encuadre manual por formato (horizontal y vertical).
- Nota instrumental y logo de esquina.

**Cuándo se elige:** cuando la foto y la letra deben ser la pieza principal, sin collage ni pizarra; cuando se busca un tono más cinematográfico y la portada se integra al fondo. Es una alternativa de identidad para el canal, no la opción por defecto.

### 2.4 Editorial: lenguaje visual

- Dos bloques planos: panel de foto (color de apoyo) y bloque principal (color de fondo), con línea de acento.
- Retícula de puntos y cuadrado de acento; sin textura ni collage.
- Foto a sangre en su región; texto editable encima del panel (propio o el artista); metadatos en fila; letra central con posición vertical ajustable; título y artista sobre la barra editorial al pie.
- Imagen editorial limpia, sin vinilo, máscara circular ni marco; conserva la proporción y se puede mover en horizontal/vertical. En la vertical, logo del canal en la parte superior izquierda, reemplazable, con tamaño y posición horizontal/vertical propios; la horizontal mantiene la fila de metadatos sin logo. En Chicha y Gradiente, el logo propio reemplaza el wordmark de la piel.
- Montserrat con cinco caras; jerarquía por rol (artista Black, letra ExtraBold/Bold, título Bold, metadatos SemiBold/Medium, tiempos Medium).
- Sin nota, sin sticker, sin logo de esquina en el sentido de la familia chicha.
- Encuadre manual por formato.

**Cuándo se elige:** cuando se quiere una pieza plana, geométrica y de aire editorial, con la imagen y los metadatos en fila; cuando la identidad del canal debe parecer una ficha de álbum o una revista, no un cartel. Es la familia más restrictiva en tipografía y color, y por eso la que más sufre cuando el panel le ofrece opciones chicha.

### 2.5 Matriz comparativa

| Rasgo | Chicha | Gradiente | Editorial |
|---|---|---|---|
| Fondo | Pizarra SVG sólida | Degradado desde foto o preset | Tres colores planos |
| Foto | Enmarcada / polaroid / bleed | Cinemática a sangre | Panel a sangre |
| Ficha | Apilada | Compacta | Fila horizontal |
| Barra | Onda | Línea fina | Reproductor con acento |
| Nota instrumental | Sí | Sí | No |
| Sticker `LETRA` | T1, T1_PIZARRA, T1_POLAROID | No | No |
| Logo de esquina | Sí | Sí | No |
| Disco / insignia | No | No | Sí |
| Encuadre manual | Solo vertical | Horizontal y vertical | Horizontal y vertical |
| Fuente por defecto | Lilita One (app/CLI); piel Bungee + Sniglet | Sora | Montserrat |
| Estilo por defecto | Degradado (T1) / heredado | Sólido | Sólido |
| Paleta por defecto | Chicha (T1) / heredada | Cine | Cine (la letra usa acento) |
| Subrayado por defecto | Pincelada (T1) / heredado | Ninguno | Ninguno |
| Resaltado | Barrido | Barrido | Barrido |
| Formatos | 16:9 y 9:16 | 16:9 y 9:16 | 16:9 y 9:16 |

### 2.6 Regiones por plantilla

Coordenadas normalizadas `(x, y, w, h)`. La región `lyric` es obligatoria; si una región no existe, esa capa no se dibuja.

#### Chicha horizontal

| Plantilla | artwork | ficha | lyric | progress | wordmark | title |
|---|---|---|---|---|---|---|
| T1 | 0.06, 0.16, 0.30, 0.5333 | 0.06, 0.72, 0.30, 0.14 | 0.42, 0.20, 0.50, 0.60 | 0.06, 0.862, 0.88, 0.045 | 0.795, 0.065, 0.16, 0.115 | — |
| T1_PIZARRA | 0.055, 0.14, 0.31, 0.551 | 0.055, 0.715, 0.31, 0.135 | 0.41, 0.19, 0.53, 0.61 | 0.055, 0.865, 0.89, 0.045 | 0.895, 0.065, 0.06, 0.095 | — |
| T1_POLAROID | 0.065, 0.14, 0.29, 0.515 | 0.065, 0.725, 0.29, 0.13 | 0.42, 0.20, 0.50, 0.60 | 0.06, 0.865, 0.88, 0.045 | 0.895, 0.065, 0.06, 0.095 | — |
| T2 | — | 0.19, 0.09, 0.62, 0.16 | 0.08, 0.28, 0.84, 0.54 | 0.08, 0.855, 0.84, 0.048 | 0.81, 0.04, 0.14, 0.11 | — |
| T5_SPLIT | 0.03, 0.05, 0.455, 0.90 | 0.50, 0.075, 0.375, 0.155 | 0.50, 0.27, 0.465, 0.54 | 0.50, 0.85, 0.465, 0.05 | 0.895, 0.065, 0.06, 0.095 | — |
| T6_ASIMETRICA | 0.435, 0.075, 0.455, 0.85 | 0.055, 0.085, 0.35, 0.16 | 0.055, 0.275, 0.35, 0.53 | 0.055, 0.845, 0.35, 0.05 | 0.902, 0.07, 0.066, 0.10 | — |

#### Chicha vertical

| Plantilla | artwork | ficha | lyric | progress | wordmark | title |
|---|---|---|---|---|---|---|
| T3 | 0.08, 0.105, 0.84, 0.24 | — | 0.10, 0.49, 0.80, 0.29 | 0.08, 0.445, 0.84, 0.022 | 0.66, 0.79, 0.22, 0.06 | 0.08, 0.36, 0.84, 0.07 |
| T3_PIZARRA | 0.08, 0.07, 0.84, 0.27 | — | 0.10, 0.49, 0.80, 0.29 | 0.08, 0.445, 0.84, 0.024 | 0.66, 0.78, 0.22, 0.058 | 0.08, 0.36, 0.84, 0.07 |
| T3_CARTEL | — | 0.08, 0.125, 0.84, 0.13 | 0.10, 0.33, 0.80, 0.43 | 0.08, 0.275, 0.84, 0.026 | 0.66, 0.78, 0.22, 0.058 | — |

#### Gradiente

| Plantilla | artwork | lyric | ficha | progress | wordmark |
|---|---|---|---|---|---|
| LYRICS_H_DER | 0.48, 0, 0.52, 1 | 0.06, 0.13, 0.38, 0.46 | 0.06, 0.63, 0.38, 0.15 | 0.06, 0.86, 0.38, 0.035 | 0.06, 0.04, 0.09, 0.06 |
| LYRICS_H_IZQ | 0, 0, 0.52, 1 | 0.56, 0.13, 0.38, 0.46 | 0.56, 0.63, 0.38, 0.15 | 0.56, 0.86, 0.38, 0.035 | 0.85, 0.04, 0.09, 0.06 |
| LYRICS_V | 0, 0, 1, 0.5 | 0.08, 0.53, 0.80, 0.20 | 0.08, 0.74, 0.80, 0.08 | 0.08, 0.825, 0.80, 0.02 | 0.06, 0.03, 0.09, 0.045 |

#### Editorial

| Plantilla | artwork | cover | ficha | lyric | progress | wordmark |
|---|---|---|---|---|---|---|
| EDITORIAL_H | 0.035, 0.10, 0.27, 0.80 | 0.385, 0.155, 0.105, 0.185 | 0.40, 0.065, 0.55, 0.035 | 0.40, 0.35, 0.55, 0.42 | 0.40, 0.88, 0.55, 0.035 | — |
| EDITORIAL_V | 0.04, 0.04, 0.92, 0.34 | 0.70, 0.415, 0.22, 0.105 | 0.06, 0.555, 0.88, 0.028 | 0.06, 0.60, 0.88, 0.17 | 0.06, 0.80, 0.88, 0.03 | — |

**Zonas seguras declaradas:**

| Familia / plantilla | top | right | bottom | left |
|---|---|---|---|---|
| Chicha horizontal, Gradiente horizontal, Editorial horizontal | 0–0.03 | 0 | 0.06 | 0–0.03 |
| Chicha vertical | 0 | 0.10 | 0.15 | 0 |
| Gradiente vertical | 0 | 0.10 | 0.15 | 0 |
| Editorial vertical | 0.04 | 0.10 | 0.15 | 0.06 |

La zona segura del manifiesto se usa para validar el logo; las demás regiones se colocan por diseño. En la práctica las verticales respetan el 15 % inferior y el 10 % derecho.

### 2.7 Valores declarados por cada manifiesto

Esta tabla es clave para entender la falta de uniformidad: **solo los parámetros declarados tienen un valor inicial en el manifiesto**. Los demás llegan desde `Params` y desde lo que el usuario tenía seleccionado.

| Plantilla | Parámetros declarados |
|---|---|
| T1 | `ficha=full`, `lyric_style=gradient`, `palette=chicha`, `underline=brush` |
| T1_PIZARRA | `ficha=full` |
| T1_POLAROID | `ficha=full` |
| T2 | `ficha=full` |
| T5_SPLIT | `ficha=full` |
| T6_ASIMETRICA | `ficha=full` |
| T3 | **ninguno** |
| T3_PIZARRA | **ninguno** |
| T3_CARTEL | `ficha=full` |
| LYRICS_H_DER / H_IZQ / V | `ficha=full`, `font=sora`, `font_title=space_grotesk`, `font_meta=manrope`, `font_ui=dmsans`, `lyric_style=solid`, `palette=cine`, `underline=none`, `highlight=wipe`, `backdrop_*`, `lyric_*` (tamaño 1, peso bold, color auto, centro, 3 líneas) |
| EDITORIAL_H | `ficha=full`, `font=montserrat`, `lyric_style=solid`, `palette=cine`, `underline=none`, `highlight=wipe`, `lyric_size=1.15`, `lyric_weight=extrabold`, `lyric_color=auto`, `lyric_align=left`, `lyric_line_height=1`, `lyric_lines=1`, `lyric_gap=1`, `lyric_tracking=−2`, `editorial_palette=referencia`, `editorial_show_artist=true`, `editorial_show_cover=true`, `editorial_cover_scale=1` |
| EDITORIAL_V | Igual que H, con `lyric_size=1`, `lyric_lines=2` |

**Lectura:** solo T1 y las familias Gradiente/Editorial declaran tipografía propia en el manifiesto; las demás chicha no. La ventana ya no reutiliza lo último que hubiera de otra familia: al seleccionar una plantilla restaura el perfil de su familia (`family_profiles`) o, si no existe, los defaults del manifiesto. Por eso T1_PIZARRA no hereda Montserrat de una Editorial.

### 2.8 Cómo se aplican los valores por defecto

| Momento | Chicha | Gradiente | Editorial |
|---|---|---|---|
| **Abrir un proyecto guardado** | Carga el sidecar; si no hay, `Params` + manifiesto. Aplica el perfil de Chicha o lo deriva de los parámetros. | Igual, con su perfil de Gradiente. | Igual, con su perfil de Editorial. |
| **Elegir plantilla manualmente** | Restaura el perfil de Chicha o sus defaults. | Restaura el perfil de Gradiente o sus defaults. Aplica estilo, paleta, subrayado, ficha, resaltado y backdrop del manifiesto. | Restaura el perfil de Editorial o sus defaults. Aplica el bloque común + colores, mostrar artista/disco y tamaño del disco. |
| **Cambiar de formato** | Se elige la contraparte; el perfil de la familia se conserva. | Se elige la contraparte; el perfil de la familia se conserva. | Se elige la contraparte; el perfil de la familia se conserva. |
| **Restablecer valores** | `default_params_for` usa el manifiesto y, para lo no declarado, `Params::default` (Lilita, degradado, chicha, pincel). Deja los perfiles vacíos. | Manifiesto Gradiente; deja los perfiles vacíos. | Manifiesto Editorial + `Params` para lo no declarado; deja los perfiles vacíos. |
| **Restaurar tipografía de esta familia** | No se ofrece. | Vuelve al perfil por defecto de Gradiente sin tocar los otros. | Vuelve al perfil por defecto de Editorial sin tocar los otros. |

**Consecuencia:** la tipografía ya no se reinicia al cambiar de plantilla ni de variante. Lo que sigue siendo asimétrico es el resto del look: elegir una Gradiente o una Editorial aplica estilo, paleta, subrayado y fondo; elegir una chicha conserva el panel. Los perfiles familiares solo cubren tipografía, no estilo ni color.

---

## 3. Sistema tipográfico

### 3.1 Roles actuales

| Rol | Chicha | Gradiente | Editorial |
|---|---|---|---|
| Display / títulos | Bungee (piel) | Space Grotesk (rol) | Sniglet (piel; solo recursos) |
| Letra | Sniglet (piel) / Lilita One (app y CLI) | Sora (rol; Bold por defecto) | Montserrat |
| Ficha | Sniglet fijo (chicha) | Space Grotesk + Manrope + DM Sans por rol | fuente de letra seleccionada + pesos por rol |
| Tiempos | Sniglet | DM Sans Medium | Montserrat Medium |
| Firma / wordmark | PNG | PNG | — |

Matiz importante: el **selector de tipografía** cambia la familia de la letra, no la fuente display de la piel. En chicha, la ficha y el título de T3 siguen en Sniglet/Bungee; en Gradiente, el título y el artista usan Space Grotesk, los metadatos Manrope y los tiempos DM Sans, aunque la letra cambie a otra familia; en Editorial, el artista, la fila de metadatos y los tiempos usan la fuente elegida con pesos por rol. La misma elección no tiene el mismo alcance en las tres familias.

### 3.2 Fuentes empaquetadas

| id | Etiqueta | Familia | Caras / pesos | Uso actual |
|---|---|---|---|---|
| `sora` | Sora — geométrica cinematográfica | Sora | 400, 500, 600, 700, 800 | Default Gradiente; letra y opción Editorial. |
| `space_grotesk` | Space Grotesk — display moderna | Space Grotesk | 400, 500, 600, 700 | Título y artista de Gradiente; opción de letra. |
| `manrope` | Manrope — metadatos legibles | Manrope | 400, 500, 600, 700, 800 | Metadatos de Gradiente; opción de letra. |
| `dmsans` | DM Sans — interfaz y detalle | DM Sans | 400, 500, 600, 700, 800, 900 | Tiempos y controles de Gradiente; opción de letra. |
| `montserrat` | Montserrat — geométrica editorial | Montserrat | 400, 500, 600, 700, 800, 900 | Default Editorial; letra y roles. |
| `league_spartan` | League Spartan — geométrica compacta | League Spartan | 400, 500, 600, 700, 800, 900 | Opción de letra Editorial. |
| `lilita_one` | Lilita One — cartel con fuerza | Lilita One | 400 | Default app/CLI para letra. |
| `shrikhand` | Shrikhand — chicha retro | Shrikhand | 400 | Chicha. |
| `chicle` | Chicle — condensada latina | Chicle | 400 | Chicha. |
| `titan_one` | Titan One — cartel grueso | Titan One | 400 | Chicha. |
| `luckiest_guy` | Luckiest Guy — afiche callejero | Luckiest Guy | 400 | Chicha. |
| `bangers` | Bangers — rótulo expresivo | Bangers | 400 | Chicha. |
| `knewave` | Knewave — pincel rotulado | Knewave | 400 | Chicha. |
| `permanent_marker` | Permanent Marker — marcador | Permanent Marker | 400 | Chicha. |
| `paytone_one` | Paytone One — redonda firme | Paytone One | 400 | Chicha. |
| `righteous` | Righteous — geométrica retro | Righteous | 400 | Heredada; ya no es default Gradiente. |
| `archivo_black` | Archivo Black — display sólida | Archivo Black | 400 | Opción de letra Editorial; una sola cara. |
| `anton` | Anton — condensada alta | Anton | 400 | Elección. |
| `bungee` | Bungee — display cuadrada | Bungee | 400 | Display chicha; elección. |
| `sniglet` | Sniglet — redonda original | Sniglet | 800 | Piel chicha; elección. |

Además, la ventana lista las **familias instaladas de Windows** con el prefijo `system:` solo en la familia chicha; en Gradiente y Editorial la lista está cerrada para conservar la identidad.

**Estado actual:** Gradiente filtra a Sora, Manrope, Space Grotesk y DM Sans; Editorial filtra a Montserrat, Archivo Black, Sora y League Spartan; la chicha conserva el catálogo completo. El selector de grosor ofrece solo los pesos reales de la fuente elegida. Una fuente o un peso guardado fuera de la lista se muestra como **(heredado)** para no romper proyectos viejos.

### 3.3 Cómo se resuelve el peso

- La fuente se resuelve a una familia y a una lista de **caras**.
- Montserrat trae seis caras reales (400–900); Sora cinco (400–800); Space Grotesk cuatro (400–700); Manrope cinco (400–800); DM Sans seis (400–900); League Spartan seis (400–900); Archivo Black una (400); el resto de las fuentes chicha trae una.
- El SVG declara `font-weight`; `fontdb` elige la cara más cercana.
- Si la familia **no tiene** el peso pedido, el renderer usa la cara más cercana cuando hay varias; solo las fuentes de una cara aplican el refuerzo `feMorphology` (faux bold).
- La ventana ofrece `regular`, `medium`, `semibold`, `bold`, `extrabold` y `black`, filtrados por los pesos reales de la fuente. `normal` se conserva como valor heredado para proyectos viejos.
- `normal` conserva el peso intrínseco de la fuente; en Montserrat es 500 (Medium) y en Sora es 600 (SemiBold). Sora no tiene 900: `black` se resuelve con ExtraBold 800.

**Matiz actual:** el refuerzo faux se aplica a la letra, no a los textos de rol de Editorial (`editorial_text_art`). Si se elige una fuente chicha de una sola cara en Editorial, el artista 900, el título 700 y los metadatos 600/500 se resuelven con la misma cara o la más cercana, sin refuerzo. La jerarquía puede colapsar.

### 3.4 Jerarquía Editorial

| Rol | Peso | Dónde |
|---|---|---|
| Artista | 900 Black | Sobre el panel de foto |
| Letra | 800 ExtraBold (o 700 Bold) | Centro |
| Título | 700 Bold | Primer ítem de la fila de metadatos |
| Álbum | 600 SemiBold | Fila de metadatos |
| Sello / año | 500 Medium | Fila de metadatos |
| Tiempos / controles | 500 Medium | Barra inferior |

La jerarquía es **fija por rol**; el usuario solo cambia el peso de la letra. El tamaño de la letra se ajusta; el artista, el título y los metadatos conservan su peso.

### 3.5 Jerarquía Gradiente

| Rol | Familia | Peso | Dónde |
|---|---|---|---|
| Letra | Sora | 700 Bold por defecto; 600 SemiBold si se elige | Región de letra |
| Artista | Space Grotesk | 700 Bold | Ficha compacta |
| Título | Space Grotesk | 700 Bold | Ficha compacta |
| Álbum | Manrope | 600 SemiBold | Ficha compacta |
| Sello / año | Manrope | 500 Medium | Ficha compacta |
| Tiempos / controles | DM Sans | 500 Medium | Barra cinematográfica |

La letra es la protagonista; el título no compite con ella porque usa una familia distinta. El usuario cambia la familia de la letra, el peso, el tamaño, el color y la alineación; los otros roles se mantienen para conservar la jerarquía.

### 3.6 Preguntas tipográficas para la revisión

1. ¿La fuente elegida debe afectar a **toda** la familia o solo a la letra? En Gradiente afecta a la letra; en Editorial afecta a todos los roles.
2. Si afecta a toda, ¿qué pasa con las fuentes de una sola cara y la jerarquía Editorial?
3. ¿El filtro por familia debe mantenerse cerrado o permitir fuentes heredadas? Hoy las heredadas se conservan para no romper proyectos viejos.
4. ¿Montserrat debe seguir siendo la única permitida en Editorial o una recomendación?
5. ¿El usuario debe poder cambiar los pesos de artista/título/metadatos, o solo el de la letra?
6. ¿La ficha chicha debe seguir en Sniglet fijo o seguir la fuente elegida?
7. ¿El título de T3 debe seguir en Bungee o seguir la fuente elegida?
8. El selector cambia de nombre según la familia (**de la letra** en Gradiente, **de la familia** en Editorial); ¿debe haber un control aparte para la display de cada familia?

---

## 4. Sistemas de color

Hay **tres** conceptos distintos que la interfaz trata como “color”:

### 4.1 Paleta de letra (7)

Afecta al `Look` de la letra: degradado, relleno, sombra, contorno, subrayado y título vertical de T3.

| id | Nombre | a | b | c | ink |
|---|---|---|---|---|---|
| `chicha` | Chicha | `#FFF6E5` | `#F5E663` | `#E8326E` | `#08211F` |
| `fuego` | Fuego | `#FFF1C9` | `#FF9F1C` | `#D7263D` | `#2B0A0A` |
| `lima` | Lima | `#F2FFD9` | `#C6F24B` | `#00B3A4` | `#06211C` |
| `oceano` | Océano | `#E6FBFF` | `#4CC9F0` | `#4361EE` | `#06122E` |
| `violeta` | Violeta | `#FFE9F3` | `#F72585` | `#7B2CBF` | `#1B0A2A` |
| `dorado` | Dorado | `#FFF8E1` | `#FFC300` | `#B8860B` | `#2A1F00` |
| `cine` | Cine | `#FFFFFF` | `#F3EEFF` | `#A78BFA` | `#07060D` |

Uso por estilo:

- `gradient`: `a → b → c` en el relleno, `c` en la sombra, `ink` en el contorno.
- `solid`: `b` en el relleno; sin contorno.
- `neon`: `b` en el halo, `a` en el relleno, `c` en el borde.
- `shadow`: `ink` en la sombra, `b` en el relleno, `ink` en el contorno.
- `underline=thin`: `c`.
- Título de T3: `a/b/c` + `ink`.

### 4.2 Fondo degradado (solo Gradiente)

| id | Nombre | Color superior | Resplandor |
|---|---|---|---|
| `auto` | Automático (foto) | Extraído de la foto | Extraído de la foto |
| `violeta` | Violeta | `#2A0E4F` | `#8B5CF6` |
| `azul` | Azul | `#0B1D3A` | `#3B82F6` |
| `rojo` | Rojo | `#2A0A12` | `#E11D48` |
| `naranja` | Naranja | `#2A1206` | `#F97316` |
| `verde` | Verde | `#06201B` | `#10B981` |
| `neutro` | Neutro | `#15151C` | `#6B7280` |
| `manual` | Manual | Color 1 | Color 2 |

Además: intensidad (0.15–1), dirección (`diagonal`, `vertical`, `horizontal`, `diagonal_inv`) y dos colores manuales. En `auto` se extraen dos acentos por tono de la foto; el primario tiñe el degradado y el secundario el resplandor.

### 4.3 Colores Editorial (9 + manual)

| id | Nombre | Fondo | Apoyo | Acento |
|---|---|---|---|---|
| `variacion_1` | Verde y rosa | `#0F3B2F` | `#A7DCC5` | `#FF2E8B` |
| `variacion_2` | Crema y azul | `#EAE0CD` | `#3D2318` | `#1F4FFF` |
| `variacion_3` | Azul y amarillo | `#13284A` | `#A8C8EA` | `#FFC61A` |
| `variacion_4` | Agua y limón | `#4D8F8D` | `#FEF0EC` | `#E5E460` |
| `variacion_5` | Grafito y fresa | `#2B2E33` | `#E6D6BC` | `#D93A6E` |
| `variacion_6` | Lima y carmín | `#D6E18D` | `#2F3E4E` | `#D9143F` |
| `variacion_7` | Noche y cobre | `#121037` | `#DAEBF3` | `#D07B47` |
| `variacion_8` | Marino y jade | `#141B3A` | `#D9A21B` | `#3DDC97` |
| `referencia` | Naranja original | `#E9713D` | `#F6F6F6` | `#101010` |

- El fondo ocupa el bloque principal; el apoyo, el panel de la foto y elementos secundarios; el acento, la letra activa y la barra.
- El “ink” de los textos se deriva del contraste fondo/apoyo.
- La letra usa el acento cuando `lyric_color=auto`; un color manual lo pisa.
- Editar un color cambia la variación a `manual`; el preset no se altera.

### 4.4 Color manual de la letra

`lyric_color` puede ser `auto` o un color. La ventana muestra un `<input type=color>` y el botón **“Usar el color de la paleta”**.

- En Gradiente, `auto` usa la paleta del estilo (por defecto `cine`).
- En Editorial, `auto` usa el acento.
- En chicha, el control está deshabilitado; el color lo decide la paleta del `Look`.
- El botón dice “paleta” incluso en Editorial, donde el color automático es el **acento**. Es una etiqueta engañosa.

### 4.5 Cruces actuales

| Combinación | Resultado actual | Problema |
|---|---|---|
| Editorial + `estilo=neón` | Usa el acento y el `Look` para halo/borde; si hay subrayado fino, sigue la paleta `cine` | Mezcla el sistema Editorial con el chicha. |
| Editorial + `paleta=chicha` | El relleno sigue el acento; el subrayado fino usa `chicha`; el neón usa el acento | La paleta no es la del sistema Editorial. |
| Editorial + `subrayado=pincelada` | Trazo fijo magenta/naranja de la piel chicha, no la paleta ni el acento | Elemento ajeno a la identidad. |
| Editorial + `font=bangers` | Solo si el proyecto viejo la guardó como heredada; artista/metadatos/tiempos en Bangers, pesos simulados o colapsados | Rompe la jerarquía Montserrat; ya no se ofrece en la lista. |
| Gradiente + `font=montserrat` | Solo si el proyecto viejo la guardó como heredada; la letra sale en Montserrat y los roles siguen en Space Grotesk/Manrope/DM Sans | Se conserva por compatibilidad, pero ya no se ofrece. |
| Chicha + `font=montserrat` | Letra en Montserrat; ficha/título siguen Bungee/Sniglet | Híbrido; el selector no explica el alcance. |
| Chicha después de Editorial | Conserva Montserrat, sólido, `cine`, sin subrayado | La chicha no aplica sus defaults. |
| Editorial después de Chicha | Se aplican Montserrat, sólido, `cine`, sin subrayado y defaults de letra | La Editorial sí resetea. |

### 4.6 Preguntas de color

1. ¿La familia Editorial debe ocultar `Paleta`, `Estilo` y `Subrayado`?
2. ¿El botón de color automático debe decir “Usar el acento” en Editorial y “Usar la paleta” en las otras?
3. ¿La paleta de letra y el fondo degradado son dos sistemas distintos y deben seguir visibles juntos en Gradiente?
4. ¿El acento Editorial debe ser el único color de la letra, o el color manual puede romperlo?
5. ¿La ficha chicha debe seguir con colores fijos o tomar la paleta?
6. ¿Los estilos `neón`/`sombra`/`degradado` son solo chicha? ¿Gradiente/Editorial deben permitir solo `solid`?
7. ¿El subrayado es solo chicha? ¿Debe ocultarse en Gradiente/Editorial?

---

## 5. Panel derecho actual

### 5.1 Mapa de la ventana (estado previo a la Fase 1)

```
┌ topbar: Letra…  Restablecer valores…  Elegir canción… ┐
├ stage (izquierda)                ├ inspector (derecha) ┤
│ preview + logo handle            │ Ficha                │
│ play / tiempo / scrub / volumen  │ Portada              │
│                                  │ Plantilla            │
│                                  │   (tipografía, color,│
│                                  │    fondo, editorial) │
│                                  │ nota de autoguardado │
│                                  │ Ajustar logo…        │
├ barra de exportación: Desde / Hasta (vertical) / Exportar… ┤
```

El inspector es **una sola columna con scroll**; no hay pestañas, acordeón ni grupos plegables. (La Fase 1, descrita en 5.10, ya lo convirtió en acordeón; las pestañas por fase de 5.11 lo reemplazaron el 2026-12-03.)

### 5.2 Orden exacto de los controles

1. **Ficha** (encabezado `h2`)
   1. Artista — `m-artist`
   2. Título — `m-title`
   3. Álbum — `m-album`
   4. Sello — `m-label` / Año — `m-year`
2. **Portada** (`h2`)
   1. Estado — `artwork-status`
   2. **Elegir imagen…** — `pick-artwork`
   3. **Usar la del audio** — `reset-artwork`
   4. Bloque `artwork-framing` (oculto si no aplica)
      1. Encuadre horizontal — `p-artwork-x`
      2. Encuadre vertical — `p-artwork-y`
      3. Zoom — `p-artwork-zoom`
      4. **Centrar** — `reset-framing`
3. **Plantilla** (`h2`)
   1. Ficha (`full`/`minimal`/`hidden`) — `p-ficha`
   2. Formato (`landscape`/`vertical`) — `p-format`
   3. Diseño (plantilla) — `p-template`
   4. Tipografía de la letra — `p-font`
   5. Grosor de letra (`normal`/`medium`/`semibold`/`bold`/`extrabold`/`black`) — `p-lyric-weight`
   6. Tamaño (0.6–1.6) — `p-lyric-size`
   7. Color de letra — `p-lyric-color`
   8. **Usar el color de la paleta** — `lyric-color-auto`
   9. Alineación (`left`/`center`/`right`) — `p-lyric-align`
   10. Líneas visibles (`1`/`2`/`3`) — `p-lyric-lines`
   11. **Restaurar tipografía de esta familia** — `reset-family-type` (solo Gradiente/Editorial)
   12. Estilo de letra (`gradient`/`solid`/`neon`/`shadow`) — `p-style`
   13. Resaltado (`wipe`/`full`) — `p-highlight`
   14. Paleta (7) — `p-palette`
   15. Bloque `backdrop-controls` (oculto si no es Gradiente)
       1. Fondo (`auto`/7 presets/`manual`) — `p-backdrop`
       2. Dirección del fondo — `p-backdrop-direction`
       3. Intensidad del fondo — `p-backdrop-intensity`
       4. Color 1 / Color 2 — `p-backdrop-color` / `p-backdrop-glow`
   16. Bloque `editorial-controls` (oculto si no es Editorial)
       1. Encabezado **Editorial**
       2. Nueve muestras — `editorial-palettes`
       3. Fondo / Apoyo / Acento — `p-editorial-bg` / `p-editorial-support` / `p-editorial-accent`
       4. Mostrar nombre del artista — `p-editorial-artist`
       5. Mostrar imagen — `p-editorial-cover`
       6. Tamaño de la imagen — `p-editorial-cover-scale`
       7. Encabezado **Imagen editorial**
       8. Estado — `badge-status`
       9. **Elegir imagen…** — `pick-badge`
       10. **Usar la del audio** — `reset-badge`
   17. Subrayado (`brush`/`thin`/`none`) — `p-underline`
   18. Fotogramas por segundo (`30`/`60`) — `p-fps`
   19. Nota de autoguardado (`.kumbia.json`)
   20. **Ajustar logo…** — `logo-adjust`
4. **Barra de exportación** (fuera del inspector, al pie)
   - Desde (`from`), Hasta (`to`) y **Usar este segundo** (solo vertical), **Exportar…**, **Cancelar**, **Abrir video**, barra de progreso con porcentaje y tiempo restante.

### 5.3 Catálogo de controles y su alcance

| Control | Tipo | Opciones / rango | Default de `Params` | Familias donde tiene efecto | Notas |
|---|---|---|---|---|---|
| `p-ficha` | select | full/minimal/hidden | full | Chicha, Gradiente, Editorial | Deshabilitado si la plantilla no tiene región `ficha` (T3, T3_PIZARRA). |
| `p-format` | select | landscape/vertical | landscape | Todas | Filtra el diseño y carga la instantánea de composición y salida de ese formato. |
| `p-template` | select | 11 plantillas visibles filtradas | T1_POLAROID/T3 | Todas | Plano, sin familia. |
| `p-font` | select | 19 empaquetadas filtradas por familia + `system:` solo en chicha | lilita_one | Todas | Afecta la letra; en Gradiente el título, metadatos y tiempos tienen roles propios. |
| `p-lyric-weight` | select | normal/medium/semibold/bold/extrabold/black | normal | Gradiente, Editorial | En chicha está deshabilitado; el valor vive en el perfil de su familia. |
| `p-lyric-size` | range | 0.6–1.6 | 1.0 | Gradiente, Editorial | En chicha deshabilitado. |
| `p-lyric-color` | color | `#rrggbb` + auto | auto | Gradiente, Editorial | En chicha deshabilitado. |
| `lyric-color-auto` | button | — | — | Gradiente, Editorial | “Usar el color de la paleta”; en Editorial el auto es el acento. |
| `p-lyric-align` | select | left/center/right | center | Gradiente, Editorial | En chicha deshabilitado. |
| `p-lyric-lines` | select | 1/2/3 | 3 | Gradiente, Editorial | 1 activa; 2 + siguiente; 3 + anterior. |
| `reset-family-type` | button | — | — | Gradiente, Editorial | Restaura solo el perfil tipográfico de la familia activa; no toca las otras. |
| `p-style` | select | gradient/solid/neon/shadow | gradient | Todas | Estilos de la familia chicha. |
| `p-highlight` | select | wipe/full | wipe | Todas | Genérico. |
| `p-palette` | select | 7 paletas | chicha | Todas | Paleta de letra chicha; en Editorial el acento manda en el relleno. |
| `p-backdrop` | select | auto/7 presets/manual | auto | Gradiente | Bloque oculto fuera de Gradiente. |
| `p-backdrop-direction` | select | 4 direcciones | diagonal | Gradiente | — |
| `p-backdrop-intensity` | range | 0.15–1 | 0.6 | Gradiente | — |
| `p-backdrop-color` / `p-backdrop-glow` | color | `#rrggbb` | `auto` (inputs `#1b0b33` / `#7c3aed`) | Gradiente (manual) | Solo se usan si `p-backdrop=manual`. |
| `p-editorial-*` | color / bool / range | 9 presets + 3 colores; flags; 0.6–1.4 | referencia; colores auto; true/true/1 | Editorial | Bloque oculto fuera de Editorial. |
| `pick-badge` / `reset-badge` | button | — | null | Editorial | Segunda imagen; fallback a la portada embebida. |
| `p-underline` | select | brush/thin/none | brush | Todas | Subrayado chicha; en Editorial el fino usa la paleta, no el acento. |
| `p-fps` | select | 30/60 | 30 | Todas | Salida. |
| `p-preview-quality` | select | auto/100/75/50 | auto | Todas | Preferencia local; solo afecta a la pausa. |
| `logo-adjust` | button | — | — | Toda plantilla con logo | Mueve el logo precargado o el propio. El recuadro usa el rectángulo real. |
| `pick-artwork` / `reset-artwork` | button | — | null | Chicha con artwork, Gradiente, Editorial | Visible en T2/T3_CARTEL, que no tienen región `artwork`. |
| `p-artwork-x/y/zoom` | range | 0–1 / 0–3 | 0.5/0.5/1 | Vertical y plantillas con `framing` | En horizontal chicha no se muestra. |
| `from` / `to` / export | inputs/buttons | — | 0 / duración | Todas | Fuera del inspector. |

### 5.4 Matriz de visibilidad y habilitación

| Control | Chicha | Gradiente | Editorial | Observación |
|---|---|---|---|---|
| Ficha metadatos | Sí | Sí | Sí | Contenido. |
| Portada (foto) | Sí | Sí | Sí | T2/T3_CARTEL no tienen región: no tiene efecto. |
| Encuadre | Solo vertical | Sí | Sí | En T3_CARTEL (sin foto) también aparece. |
| Nivel de ficha | Si hay región | Sí | Sí | T3/T3_PIZARRA deshabilitado. |
| Formato | Sí | Sí | Sí | — |
| Diseño | Sí | Sí | Sí | Plano. |
| Tipografía de la letra | Sí | Sí | Sí | Chicha: catálogo completo; Gradiente: cuatro familias; Editorial: Montserrat. |
| Grosor | No | Sí | Sí | Cada familia conserva el suyo en su perfil. |
| Tamaño / color / alineación / líneas | No | Sí | Sí | Cada familia conserva los suyos; cambiar de plantilla no los reinicia. |
| Restaurar tipografía | No | Sí | Sí | Solo el perfil de la familia activa. |
| Estilo | Sí | Sí | Sí | Los 4 estilos chicha. |
| Resaltado | Sí | Sí | Sí | Genérico. |
| Paleta | Sí | Sí | Sí | Las 7 paletas chicha. |
| Fondo degradado | No | Sí | No | Oculto. |
| Editorial | No | No | Sí | Oculto. |
| Insignia | No | No | Sí | Oculto. |
| Subrayado | Sí | Sí | Sí | Los 3 chicha. |
| fps | Sí | Sí | Sí | — |
| Ajustar logo | Sí | Sí | Sí | Editorial H no tiene logo; Editorial V sí. |

### 5.5 Estado de los valores al cambiar de familia

Ejemplo real con perfiles por familia:

1. Abrir una canción y elegir **EDITORIAL_H**.
   - Se aplica el perfil de Editorial (o sus defaults): Montserrat, ExtraBold, izquierda, 1 línea, tracking −2.
2. Cambiar a **T1**.
   - Se guarda el perfil de Editorial y se restaura el de Chicha (Lilita One y sus valores), no Montserrat.
3. Cambiar a **LYRICS_H_DER**.
   - Se restaura el perfil de Gradiente: Sora Bold, 3 líneas, tracking −1; el título pasa a Space Grotesk y los metadatos a Manrope.
4. Cambiar de **16:9** a **9:16**.
   - Se elige la contraparte y se conserva el perfil de la misma familia. Cambiar de variante no reinicia la tipografía.
5. Volver a **EDITORIAL_H**.
   - Se recupera el perfil de Editorial tal como estaba, sin arrastrar los cambios de Gradiente.

### 5.6 Flujos actuales

- **Perfil tipográfico:** cada familia guarda en el sidecar su propio `font`, `weight`, `size`, `color`, `align` y `lines`. Al cambiar de plantilla se restaura el perfil de la familia nueva; entre variantes de la misma familia se conserva. **Restaurar tipografía de esta familia** borra solo el perfil activo.
- **Autoguardado:** 400 ms para selects/ficha; 150 ms para sliders. Guarda el sidecar junto al audio.
- **Preview:** cada cambio reconstruye el `Renderer` y pide un fotograma; los sliders se ven casi en vivo.
- **Reset:** pide confirmación; reinicia el proyecto al manifiesto y a `Params::default`; conserva canción, letra, formato y diseño; borra solo el logo manual de la plantilla actual. Los perfiles familiares vuelven a estar vacíos; el reset selectivo es **Restaurar tipografía de esta familia**.
- **Ficha:** `p-ficha` cambia el nivel; en Editorial `full` = título/álbum/sello/año, `minimal` = título/año, `hidden` = nada.
- **Foto:** `pick-artwork` reemplaza; `reset-artwork` vuelve a la embebida; el encuadre se guarda por formato.
- **Disco:** `pick-badge` reemplaza; `reset-badge` vuelve a la embebida; si no hay ninguna, no se dibuja.
- **Logo:** tamaño y posición se ajustan por canción y formato. El recuadro usa el rectángulo real del logo; el logo precargado y el propio comparten los mismos controles. `plantillas.json` queda solo como compatibilidad.

### 5.7 Problemas detectados

Severidad orientativa: **A** = rompe la identidad o confunde; **B** = orden/visibilidad; **C** = detalle.

| ID | Sev. | Problema | Efecto |
|---|---|---|---|
| P-01 | B | El selector de fuentes ya se filtra en Gradiente (Sora, Space Grotesk, Manrope, DM Sans) y Editorial (Montserrat), pero la chicha conserva el catálogo completo y las fuentes heredadas siguen visibles. | La identidad nueva está protegida; la chicha y los proyectos viejos mantienen su libertad. |
| P-02 | A | Los 4 estilos chicha están disponibles en Gradiente y Editorial. | Editorial puede quedar en neón/sombra; Gradiente puede perder su estilo sólido. |
| P-03 | A | Las 7 paletas chicha están disponibles en todas. | En Editorial la paleta no es su sistema de color; el subrayado fino usa `cine` y no el acento. |
| P-04 | A | Los 3 subrayados chicha están disponibles en todas. | Editorial puede mostrar pincelada con paleta chicha. |
| P-05 | — | Resuelto: cada familia tiene perfil propio en el sidecar; seleccionar Chicha restaura su perfil o sus defaults. | La chicha ya no hereda Montserrat de una Editorial. |
| P-06 | B | Cambiar de formato no aplica defaults **no tipográficos** de la contraparte. | Ficha, estilo o fondo pueden heredar valores de la otra orientación; la tipografía sí se conserva por familia. |
| P-07 | B | El selector de diseño es plano y no muestra familia. | No se percibe Chicha/Gradiente/Editorial; los nombres no bastan. |
| P-08 | B | “Paleta”, “Fondo” y “Editorial” son tres sistemas de color con nombres ambiguos. | El usuario no sabe qué controla la letra, el fondo o el acento. |
| P-09 | B | `lyric-color-auto` dice “paleta” también en Editorial, donde el auto es el acento. | Etiqueta incorrecta. |
| P-10 | - | Resuelto: `Ajustar logo` funciona con el logo oficial de Editorial V y con el wordmark de las demás. | El recuadro usa el rectángulo real del logo. |
| P-11 | B | `Portada` visible en T2/T3_CARTEL (sin `artwork`). | Elegir imagen no cambia nada. |
| P-12 | B | `Encuadre` visible en T3_CARTEL (sin `artwork`). | Sliders sin efecto. |
| P-13 | B | `Ficha` (nivel) está dentro de `Plantilla`, lejos de los metadatos. | Se busca en el lugar equivocado. |
| P-14 | B | La `Insignia` está dentro del bloque Editorial, lejos de `Portada`. | Dos flujos de imagen separados. |
| P-15 | C | El bloque Editorial queda **después** de Estilo/Paleta y **antes** de Subrayado. | El color de la familia aparece después de controles que no le pertenecen. |
| P-16 | C | El selector se llama **Tipografía de la letra** en Gradiente y **Tipografía de la familia** en Editorial, pero no enumera qué roles usa cada familia. | El usuario puede no saber que el título y los metadatos tienen familias propias en Gradiente. |
| P-17 | — | Resuelto: hay perfiles por familia en el sidecar y **Restaurar tipografía de esta familia**; el panel aún no muestra un resumen de qué rol usa cada familia. | El usuario puede restaurar solo la familia activa sin tocar las demás. |
| P-18 | C | El `layout` de letra se ignora en chicha, pero el perfil de chicha conserva esos valores. | Al volver a una familia con layout, se recupera su perfil; no hay estados compartidos. |
| P-19 | C | El `logo` se guarda por plantilla, pero el botón no cambia con la familia. | En Editorial no hay logo; en otras sí. |
| P-20 | C | La ficha chicha usa Sniglet fijo; la ficha Gradiente usa Space Grotesk/Manrope/DM Sans y la Editorial la fuente elegida. | La misma opción “Tipografía de la letra” no tiene el mismo alcance. |

### 5.8 Lo que hoy **no** existe

> Estado previo al contrato de familias (2026-12-03). Lo que esta sección
> describía como ausente pasó a existir: ver [14 · Contrato de plantilla](../especificacion/14-contrato-de-plantilla.md#familia)
> y la [§5.11](#511-pestañas-por-fase-2026-12-03).

- ~~No hay un campo `family` en el manifiesto ni en `TemplateOption`~~: desde el contrato, `family` vive en el manifiesto y en `TemplateOption`, y la familia se declara en `templates/familias/<id>.json`.
- Hay listas de **fuentes permitidas** por familia desde el manifiesto (`fonts` en `TemplateOption`), pero no de estilos/paletas/subrayados.
- ~~No hay listas de **estilos/paletas/subrayados permitidos** por familia~~: ahora son los menús del archivo de familia.
- Hay **perfiles tipográficos por familia**, pero no presets de estilo/paleta ni historial de cambios. Los perfiles ahora guardan también el aspecto; los presets y el historial siguen sin existir.
- Hay **reset por familia para tipografía**; no hay reset por grupo para medios, color o salida.
- ~~No hay **optgroups** en el selector de diseño~~: los grupos se renderizan desde `list_families`.
- No hay **control de visibilidad del logo** por región.
- No hay una **vista previa de la muestra de color** en el selector de paleta de letra; el Editorial sí tiene muestras.

### 5.9 Preguntas para ordenar el panel

1. ¿La primera decisión debe ser **familia** y la segunda **diseño**, o al revés?
2. ¿El formato debe ir antes o después de la familia/diseño?
3. ¿Qué grupos debe tener el panel?
   - Contenido (ficha, letra, nivel de ficha).
   - Composición (familia, diseño, formato).
   - Medios (foto, encuadre, insignia, visibilidad).
   - Tipografía (fuente, tamaño, peso, color, alineación, líneas).
   - Color/estilo (por familia: chicha / Gradiente / Editorial).
   - Movimiento (resaltado).
   - Salida (fps, clip, exportar).
   - Avanzado (logo, reset).
4. ¿La familia debe **ocultar** las opciones que no le pertenecen o solo deshabilitarlas?
5. Ya resuelto para tipografía: cada familia restaura su perfil. Queda decidir si el cambio de familia también debe restaurar estilo, paleta y color, o conservarlos.
6. Ya hay perfiles tipográficos por familia; queda decidir si también debe haber presets de estilo o de plantilla.
7. Ya hay reset global y **Restaurar tipografía de esta familia**; queda decidir si faltan resets por grupo (medios, color, salida).
8. Hoy la tipografía es un selector de familia con roles fijos para título y metadatos; queda decidir si esos roles se editan por separado.
9. ¿El `Color de letra` debe ser independiente del `Acento` Editorial?
10. ¿La `Ficha` debe fusionarse con los metadatos y la fila Editorial?
11. ¿La `Insignia` debe ir con `Portada`?
12. ¿El logo debe ocultarse cuando no hay región?
13. ¿La `Portada` debe ocultarse cuando no hay `artwork`?
14. Los proyectos viejos conservan la fuente guardada como **(heredada)**; queda decidir si una migración debe cambiarla por la fuente nueva de la familia.
15. ¿Cómo se conserva el caso feliz **abrir → elegir plantilla → exportar** si el panel se agrupa en más secciones?
16. ¿La familia es del **proyecto** o de **cada plantilla/formato**? Si una canción tiene 16:9 y 9:16 con familias distintas, ¿qué muestra el panel?
17. ¿La configuración de 16:9 y 9:16 se guarda por separado, o el formato solo cambia la plantilla y comparte el resto?
18. ¿Un colaborador ocasional puede saber dónde empezar sin conocer las tres familias?

### 5.10 Fase 1 implementada (2026-11-30)

La propuesta de orden del panel se aplicó en su **Fase 1**: reordenar y filtrar con lo que ya existía. No cambia el motor, el sidecar, el preview ni la exportación. Las secciones 5.2–5.7 describen el estado **anterior** y quedan como referencia de la revisión.

- Inspector en **acordeón de una columna**; abren por defecto **Canción** e **Identidad**.
- Orden: Canción · Identidad · Imagen · Letra · Pista · Color y fondo · Salida · Cierre · Avanzado.
- **Canción** reúne metadatos, nivel de ficha y, en Editorial, el texto sobre la foto y su visibilidad.
- **Identidad** muestra formato, una línea con la familia y su descripción, y el diseño con `optgroup` por familia.
- **Imagen** reúne portada, encuadre y zoom, y en Editorial el disco y la insignia cuando la plantilla tiene región `cover`. Se oculta si la plantilla no tiene región `artwork`; **Quitar imagen** deja la canción sin portada.
- **Letra** reúne tipografía, color de letra y resaltado; en chicha los controles de composición quedan visibles con una nota. La etiqueta de fuente enumera los roles de cada familia. El selector muestra cada nombre en su tipografía, una muestra «Aa Kumbia 123» y solo los pesos reales de la fuente activa.
- **Pista** ajusta por separado el título, el artista, la línea de tiempo y los tres metadatos (álbum, sello, año) en todas las familias. En Editorial usa sus capas propias; en Chicha y Gradiente escala las filas de la ficha y los tiempos. Los tamaños se guardan por formato.
- **Cierre** es una pantalla final común a todas las plantillas: duración, transición, fundido de audio, logo y, en horizontal, solo el logo grande centrado con la animación de suscripción debajo; el mensaje, la llamada y las zonas quedan para el cierre vertical.
- **Color y fondo** muestra un solo sistema: estilo, paleta y subrayado en chicha y Gradiente; fondo degradado solo en Gradiente; tres colores y variaciones solo en Editorial.
- **Avanzado** contiene «Ajustar logo» (con región `wordmark` o `logo`), «Restablecer esta familia» y la nota de autoguardado.
- Los valores fuera de la lista se conservan como **(heredado)** con un aviso discreto; «Restablecer esta familia» los corrige.
- Al volver a chicha desde otra familia, estilo, paleta y subrayado se restablecen a los defaults de chicha (regla provisional de la Fase 1).
- `TemplateOption` expone `has_artwork` y `has_wordmark` para que la ventana no muestre controles sin efecto.

Quedan para fases posteriores: el campo `family` explícito y el contrato de capacidades.

### 5.10 Cierre y fragmento

- **Desde / Hasta** viven en la barra de exportación solo en vertical y se guardan en `clip_from`/`clip_to`. **Usar este segundo** marca el inicio y **Marcar final** el final. En horizontal el export usa siempre el tema completo.
- **Cierre** es una sección plegable común. El bloque de YouTube mantiene duración, transición, audio, logo, animación de suscripción y colores; en horizontal oculta mensaje, llamada y zonas, que quedan para el cierre vertical.
- El bloque **TikTok** es independiente y solo aparece en vertical: interruptor, duración y aviso de que reemplaza al cierre de YouTube en ese video.
- Horizontal: el cierre se superpone a los últimos segundos del clip. Vertical: el clip termina en *Hasta*, se añade 1 segundo y después empieza el cierre; su duración se suma al MP4.
- El cierre de YouTube y el de TikTok comparten el logo oficial de `recursos canal`; el de TikTok usa la composición HyperFrames con `@Kumbia_Sound`.

### 5.11 Pestañas por fase (2026-12-03)

Reorganización de la Fase 1 sobre la misma base técnica: sin cambios de motor, sidecar, preview ni exportación. El inspector pasa de un acordeón de nueve secciones a **cuatro pestañas** alineadas con el flujo de [02 · Interfaz y flujo](../producto/02-interfaz-y-flujo.md).

- **Barra fija arriba**: `Canción · Diseño · Letra · Salida`, con roles ARIA (`aria-controls` en las pestañas, `tabindex` en los paneles) y flechas ←/→ (roving tabindex). La barra espaciadora activa la pestaña enfocada y no dispara la reproducción. La pestaña activa se recuerda durante la sesión; no se persiste.
- **Mapeo**: Canción queda como estaba; **Diseño** reúne Identidad, Imagen, Pista y Color y fondo; **Letra** reúne el botón **Editar y sincronizar…** y el grupo de tipografía; **Salida** reúne fps, Cierre y Avanzado. Los grupos siguen siendo `<details>` abiertos por defecto.
- **Letra…** se muda del topbar a la pestaña Letra como **Editar y sincronizar…**; el modal, su flujo y sus garantías no cambian. Los mensajes del flujo sin letra (estado y aviso de apertura) nombran el botón nuevo.
- **Punto ● por pestaña**: enciende cuando algo aplicable difiere del valor de fábrica. Barras contra `rangeDefault`, selects contra los `default_*` de la plantilla activa (con el fallback por familia de «Restablecer esta familia» cuando el manifiesto no declara valor), casillas contra su HTML y colores Editorial contra la variación activa. La dirección del fondo y la transición del cierre tienen fábrica fija (`diagonal`, `fade`). Elegir imagen, insignia o logo propios —o quitar la portada— enciende el punto de Diseño. Los controles deshabilitados u ocultos para la plantilla activa no cuentan; la pestaña inactiva no cuenta como oculta.
- **Colores editoriales en variación «manual»**: al tocar un color, la fábrica de los tres revierte a la variación «referencia»; los dos colores no tocados quedan marcados como cambio mientras la variación sea manual. Aspereza conocida y aceptada.
- **Ancho** del inspector: 330 → 360 px; el scroll pasa del `<aside>` al panel activo (`.tabpanel` endurecido con `:not(.hidden)` para no depender del `!important`).
- Diseño y decisiones: [spec 2026-12-03](../superpowers/specs/2026-12-03-inspector-pestanas-diseno.md). El «Fase 2» de [D-T39](../historial/51-decisiones-tecnicas.md#d-t39) —`family` y capacidades en el manifiesto— sigue pendiente y no forma parte de este cambio.

---

## 6. Criterios y propuestas para la revisión

Esta sección **no es una decisión tomada**; es material para que la otra IA proponga.

### 6.1 Principios de orden

1. **Familia primero, diseño después.** La familia define el lenguaje; el diseño, la geometría. Sin familia, “Diseño” es una lista de 14 nombres sin contexto.
2. **Capacidades, no booleanos.** El manifiesto/ventana debe saber qué permite cada familia: fuentes, estilos, paletas, subrayados, pesos, fondo, foto, insignia, logo, nota, sticker.
3. **Divulgación progresiva.** Mostrar solo lo que aplica; deshabilitar no es lo mismo que ocultar, pero ocultar es más claro. Un control sin efecto es peor que un control ausente.
4. **Contenido ≠ aspecto ≠ salida.** Los metadatos y la letra son contenido; la tipografía/color/medios son aspecto; fps/clip/exportar son salida.
5. **Un solo sistema de color por familia.** Chicha: paleta de letra + pizarra. Gradiente: paleta de letra + fondo degradado. Editorial: tres colores. No mezclar.
6. **Defaults simétricos.** La tipografía ya es simétrica: cada familia restaura su perfil o sus defaults. Queda aplicar la misma regla al estilo, la paleta y el fondo.
7. **Persistencia por familia.** Implementado para tipografía en `params.family_profiles`; si el usuario cambia de familia y vuelve, recupera su configuración.
8. **WYSIWYG.** Cualquier reordenamiento debe conservar preview/export y el autoguardado.
9. **El flujo manda.** El caso feliz —abrir, elegir plantilla, exportar— debe seguir siendo corto; el panel no puede convertir una herramienta de tres pasos en un formulario de cuarenta.
10. **La familia es de la plantilla, no necesariamente del proyecto.** El producto prevé una plantilla 16:9 y otra 9:16 con familias distintas; hoy el modelo guarda una sola plantilla y los perfiles tipográficos son por familia. El orden debe hacer visible esa relación y no pisar la configuración de la otra orientación cuando exista.

### 6.2 Dos órdenes candidatos

**Candidato A — contenido primero**

1. Canción: metadatos, nivel de ficha, **Letra…**.
2. Formato y familia/diseño.
3. Medios: foto, encuadre, insignia, visibilidad.
4. Tipografía y letra.
5. Color y estilo de la familia.
6. Movimiento.
7. Salida: fps, clip, exportar.
8. Avanzado: logo, reset.

**Candidato B — identidad primero**

1. Familia y diseño.
2. Formato.
3. Medios.
4. Tipografía.
5. Color y estilo.
6. Contenido: ficha, nivel, letra.
7. Movimiento.
8. Salida y avanzado.

La diferencia es si el usuario empieza por “qué canción es” o por “qué familia quiere”. Para un editor de videos musicales, la familia/diseño suele ser la decisión más visual; el contenido ya viene de la canción. La revisión debe decidir.

Con los perfiles tipográficos ya implementados, el bloque de tipografía no necesita reiniciarse al cambiar de familia: debe mostrar el perfil de la familia activa y ofrecer su reset. El orden tiene que hacer visible esa pertenencia, no volver a preguntar los mismos valores.

Ninguno de los dos órdenes, tal como están escritos, resuelve por sí solo el **caso de producto** de una canción con 16:9 y 9:16, cada uno con su familia. Hoy el modelo guarda una sola plantilla, así que ese caso todavía no existe en los datos. Si se quiere soportar, cualquiera de los dos órdenes necesita una regla explícita para:

- saber si la familia es del proyecto o de la plantilla;
- conservar por separado la configuración de 16:9 y 9:16;
- impedir que cambiar de formato herede el tamaño, las líneas o el color de la otra orientación.

### 6.3 Contrato de capacidades propuesto (para discutir)

> **Implementado el 2026-12-03** con la forma del [14 · Contrato de plantilla](../especificacion/14-contrato-de-plantilla.md#familia):
> un archivo `templates/familias/<id>.json` por familia con identidad y menús,
> campo `family` en los manifiestos, `list_families` para la ventana y
> perfiles de aspecto por familia. Esta sección queda como la propuesta que
> originó el contrato.

Ya implementado: `fonts` por familia, filtro del selector y perfiles tipográficos persistentes. Sigue en discusión el resto de las capacidades (estilos, paletas, subrayados, pesos permitidos y visibilidad de medios).

```json
{
  "family": "chicha | lyrics | editorial",
  "fonts": ["lilita_one", "bangers", "..."],
  "lyric_styles": ["gradient", "solid", "neon", "shadow"],
  "lyric_palettes": ["chicha", "fuego", "..."],
  "underlines": ["brush", "thin", "none"],
  "lyric_weights": ["normal", "bold", "..."],
  "background": "solid | gradient | editorial",
  "media": { "artwork": true, "badge": false },
  "wordmark": true,
  "note": true,
  "sticker": true,
  "title": false,
  "role_weights": { "lyric": 800, "artist": 900, "title": 700, "meta": 600, "controls": 500 }
}
```

Con esto la ventana podría:

- Filtrar `p-font`, `p-style`, `p-palette`, `p-underline`, `p-lyric-weight`.
- Mostrar/ocultar `Portada`, `Insignia`, `Ajustar logo`, `Subrayado`, `Paleta`, `Fondo`.
- Etiquetar los colores según la familia.
- Aplicar defaults simétricos y guardar por familia. **Ya ocurre con la tipografía**; falta el resto del look.

### 6.4 Matriz de pertenencia sugerida (para revisar)

| Capacidad | Chicha | Gradiente | Editorial |
|---|---|---|---|
| Fuentes | Catálogo completo + sistema | Sora, Space Grotesk, Manrope y DM Sans (+ heredadas) | Montserrat (+ heredadas) |
| Estilos | 4 | `solid` (¿y `gradient`?) | `solid` |
| Paletas de letra | 7 | 7 (¿o solo `cine`?) | — (acento) |
| Subrayado | 3 | `none` / `thin` | `none` |
| Pesos de letra | Una cara + refuerzo | Sora 500–800 | Montserrat 500–900 |
| Fondo | Pizarra | Degradado | Tres colores |
| Foto | Sí / no según plantilla | Sí | Sí |
| Insignia | No | No | Sí |
| Logo | Sí | Sí | No |
| Nota | Sí | Sí | No |
| Sticker | Sí / no según plantilla | No | No |

### 6.5 Preguntas de migración

- Si una Editorial guardada tiene `font=bangers`, ¿se mantiene al abrir o se corrige a Montserrat con aviso?
- Una chicha guardada con `font=montserrat` conserva la fuente como **(heredada)**; no se reescribe sola. Queda decidir si una migración debe cambiarla por Lilita.
- El cambio de formato conserva el perfil de la familia; la contraparte no reinicia la tipografía.
- El reset global pide confirmación y deja los perfiles vacíos; **Restaurar tipografía de esta familia** no toca las demás.
- Los proyectos viejos sin `family` se clasifican por `gradient`/`editorial` como hoy; sin `family_profiles`, el perfil de la familia activa se deriva de `params`.

---

## 7. Datos, pipeline y persistencia

### 7.1 `Params` de la ventana

| Campo | Tipo / rango | Default | Familias donde se usa |
|---|---|---|---|
| `ficha` | full/minimal/hidden | full | Todas con ficha |
| `format` | landscape/vertical | landscape | Todas |
| `template` | id o null | T1/T3 | Todas |
| `font` | id / `system:` | lilita_one | Todas (letra); en Editorial también artista, título, metadatos y tiempos |
| `lyric_style` | gradient/solid/neon/shadow | gradient | Todas |
| `palette` | 7 ids | chicha | Todas |
| `underline` | brush/thin/none | brush | Todas |
| `highlight` | wipe/full | wipe | Todas |
| `artwork_path` | ruta/null | null | Con artwork |
| `artwork_focus_x/y` | 0–1 | 0.5 | Vertical y framing |
| `artwork_zoom` | 1–3 | 1.0 | Vertical y framing |
| `artwork_h_focus_x/y`, `artwork_h_zoom` | 0–1 / 1–3 / null | null | Horizontal con framing |
| `backdrop_palette` | auto/7/manual | auto | Gradiente |
| `backdrop_color`, `backdrop_glow` | color/auto | auto | Gradiente manual |
| `backdrop_intensity` | 0.15–1 | 0.6 | Gradiente |
| `backdrop_direction` | 4 direcciones | diagonal | Gradiente |
| `badge_path` | ruta/null | null | Editorial |
| `editorial_palette` | 9 ids/manual | referencia | Editorial |
| `editorial_bg/support/accent` | color/auto | auto | Editorial manual |
| `editorial_show_artist` | bool | true | Editorial |
| `editorial_show_cover` | bool | true | Editorial |
| `editorial_cover_scale` | 0.6–1.4 | 1.0 | Editorial |
| `lyric_size` | 0.6–1.6 | 1.0 | Gradiente/Editorial |
| `lyric_weight` | 6 valores | normal | Gradiente/Editorial |
| `lyric_color` | color/auto | auto | Gradiente/Editorial |
| `lyric_align` | left/center/right | center | Gradiente/Editorial |
| `lyric_line_height` | 0.8–1.4 | 1.0 | Gradiente/Editorial |
| `lyric_lines` | 1–3 | 3 | Gradiente/Editorial |
| `lyric_gap` | 0.5–2.0 | 1.0 | Gradiente/Editorial |
| `lyric_tracking` | −6..6 | −1.0 | Gradiente/Editorial |
| `family_profiles` | objeto por familia | vacío | Persistencia de la tipografía de Gradiente, Editorial y Chicha |

`font_title`, `font_meta` y `font_ui` no son campos de `Params`: se resuelven del manifiesto y alimentan `ManifestLook`. La ventana actual no los edita por separado; los roles de título, metadatos e interfaz se mantienen dentro de cada familia.

### 7.2 Persistencia

- Sidecar `<audio>.kumbia.json`, esquema 3; incluye `meta`, `params`, `fps`, `format_profiles`, `manual_lyrics`, `manual_lines`, `lyrics_source`.
- Autoguardado con debounce; escritura atómica temporal → rename.
- La posición y el tamaño del logo se guardan en el proyecto, por canción y formato. `%APPDATA%\EditorVideoKumbia\plantillas.json` solo se lee como compatibilidad.
- El audio y los tags no se escriben salvo “Guardar en el audio…”, con confirmación y copia `.kumbia-bak`.
- Los perfiles tipográficos por familia viven en `params.family_profiles` del sidecar; no hay presets de estilo por familia ni historial de cambios.

### 7.3 Preview y export

- Preview: `build_preview` con `apply_ui_params` + `manifest_look` + `Renderer`; el ancho se adapta a la ventana (hasta 1600 en pausa y 960 al reproducir) o al porcentaje elegido en «Calidad de previsualización» (100/75/50 %).
- Export: `export_clip` con el mismo `apply_ui_params` y `manifest_look`; `export_spec` a 1920×1080 o 1080×1920; FFmpeg.
- CLI: `preview` y `render`; usan `Skin::load` y `manifest_look`; el badge del CLI es la portada embebida (no hay `--badge`).
- `Skin::fonts_for_roles` carga la fuente display de la piel, la fuente lyric de la piel y todas las caras de los roles (letra, título, metadatos, interfaz). Montserrat aporta 500–900; Sora 500–800.

### 7.4 Reglas de legibilidad

- La línea activa se escala al ancho de la región; si tendría que encogerse más de un 22 % (`scale < 0.78`), se parte en dos renglones con `split_line`.
- El alto de la línea se limita al 60 % de la región; el tamaño activo se limita al 30 % del alto de la región.
- La línea siguiente y la anterior se omiten con aviso si no caben en la región.
- La ficha/artista/metadatos se ajustan al ancho; la fila Editorial reduce el tamaño si no cabe.
- Las Verticales respetan 15 % inferior y 10 % derecho; las horizontales, 6 % inferior.
- El `lyric_tracking` se acota a −6..6; el tamaño 0.6–1.6; el disco 0.6–1.4.

---

## 8. Anexos

### 8.1 Archivos que gobiernan el diseño

| Tema | Archivo |
|---|---|
| Manifiestos | `templates/*/manifest.json` |
| Pieles | `templates/T1/`, `templates/LYRICS_BASE/`, `templates/EDITORIAL_BASE/` |
| Catálogo y contrapartes | `crates/kumbia-render/src/templates.rs` |
| Fuentes y pesos | `crates/kumbia-render/src/fonts.rs` |
| Colores, estilos, regiones, render | `crates/kumbia-render/src/renderer.rs` |
| Look y defaults | `crates/kumbia-render/src/pipeline.rs` |
| Carga de piel | `crates/kumbia-render/src/skin.rs` |
| Panel derecho | `apps/desktop/index.html` |
| Lógica del panel | `apps/desktop/src/main.ts` |
| Perfiles tipográficos por familia | `apps/desktop/src/main.ts`, `apps/desktop/src-tauri/src/lib.rs` |
| Params, sidecar, preview/export | `apps/desktop/src-tauri/src/lib.rs` |
| Contratos de datos | `docs/especificacion/13-modelo-de-datos.md`, `14-contrato-de-plantilla.md` |
| Identidad y catálogo | `docs/identidad/30-estilo-chicha.md`, `31-catalogo-de-plantillas.md` |

### 8.2 Glosario

- **Familia:** lenguaje visual compartido (Chicha, Gradiente, Editorial).
- **Plantilla / diseño:** manifiesto concreto con regiones, piel y defaults.
- **Piel / skin:** board, wordmark, sticker, nota y fuentes de una plantilla.
- **Región:** rectángulo normalizado donde se dibuja una capa.
- **Look:** estilo + paleta + subrayado de la letra.
- **Ficha:** metadatos de la canción.
- **Barra / progreso:** onda, línea o reproductor.
- **Track / workout:** no aplica; el producto es un video de letras.
- **Default de familia:** conjunto de valores que la familia considera su identidad.
- **Perfil tipográfico:** conjunto persistente de fuente, peso, tamaño, color, alineación y líneas visibles que pertenece a una familia dentro de un proyecto.
- **Preset:** combinación guardada; hoy existen perfiles tipográficos por familia y presets de color Editorial, pero no presets completos de familia.

### 8.3 Checklist para la IA que revisa

1. ¿La familia debe ser una decisión de primer nivel?
2. ¿Qué capacidades debe declarar cada familia?
3. ¿Qué controles deben ocultarse, deshabilitarse o mantenerse?
4. ¿Cómo se aplican defaults al cambiar familia/formato sin destruir el trabajo del usuario?
5. ¿Dónde va cada grupo en el panel?
6. ¿Qué pasa con la tipografía y los roles?
7. ¿Qué pasa con los tres sistemas de color?
8. ¿Qué pasa con los proyectos existentes?
9. ¿Qué se puede implementar sin romper preview/export ni el sidecar?
10. ¿Qué queda como deuda explícita?
11. ¿El orden propuesto mantiene el flujo mínimo de tres pasos y el trabajo de un colaborador ocasional?
12. ¿El orden distingue contenido, aspecto y salida, y deja claro qué pertenece a cada familia?
13. ¿La propuesta resuelve los tres recorridos de la sección 0.10 sin híbridos ni controles muertos?
14. ¿La familia se trata como propiedad del proyecto o de cada formato, y qué pasa con la otra orientación?
15. ¿Los perfiles tipográficos deben quedarse en el sidecar por canción o elevarse a preferencias de la app? Hoy viven en el sidecar y no en `plantillas.json`.
16. ¿El orden propuesto conserva los perfiles por familia y el reset selectivo que ya existen?

---

## 9. Relacionado

- [01 · Qué es](../producto/01-que-es.md) — finalidad, usuario, salidas y principios de producto.
- [02 · Interfaz y flujo](../producto/02-interfaz-y-flujo.md) — el panel, el flujo de ocho pasos y los estados.
- [04 · Fases y estado](../producto/04-fases-y-estado.md) — qué está hecho y qué salidas esperan.
- [05 · Deuda técnica](../producto/05-deuda-tecnica.md) — límites conocidos de la interfaz.
- [40 · Uso diario](../operacion/40-uso.md) — cómo se hace cada tarea, paso a paso.
- [13 · Modelo de datos](../especificacion/13-modelo-de-datos.md) — campos del sidecar y `Params`.
- [14 · Contrato de plantilla](../especificacion/14-contrato-de-plantilla.md) — manifiesto, regiones, parámetros y validación.
- [30 · Estilo chicha](30-estilo-chicha.md) — identidad de la primera familia.
- [31 · Catálogo de plantillas](31-catalogo-de-plantillas.md) — las 14 y sus diferencias.
- [21 · Motor de render](../arquitectura/21-motor-de-render.md) — composición, fuentes, fondos y barras.
- [23 · Integridad](../arquitectura/23-integridad-y-errores.md) — autoguardado, sidecar y audio.
- [51 · Decisiones técnicas](../historial/51-decisiones-tecnicas.md#d-t69) — D-T37 (tipografía cinematográfica), D-T38 (perfiles por familia), D-T47 (cierres), D-T48 (Editorial), D-T49 (logo de la horizontal), D-T50 (controles de letra retirados), D-T51 (perfiles por formato), D-T52 (alfa del cierre), D-T53 (posición del logo), D-T54 (horizontal completo y exportación), D-T55 (posición de la imagen), D-T56 (cierre horizontal), D-T57 (cierre horizontal minimal), D-T58 (familias y personalización transversal), D-T59 (catálogo Chicha), D-T60 (calibración por finales), D-T61 (nota instrumental), D-T62 (borrar tiempos y ancla de cierre), D-T63 (barra del editor), D-T64 (guardado explícito y cierre), D-T65 (posición vertical de la letra), D-T66 (tamaño del logo), D-T67 (calidad de exportación), D-T68 (posición del grupo de pista) y D-T69 (texto sobre la foto en todas las plantillas).
- [52 · Cronología](../historial/52-cronologia.md) — el relato de ambas rondas.
