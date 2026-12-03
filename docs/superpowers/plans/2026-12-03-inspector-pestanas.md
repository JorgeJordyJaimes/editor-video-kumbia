# Inspector con pestañas por fase — Plan de implementación

> **Para agentes:** SUB-SKILL REQUERIDO: usar superpowers:subagent-driven-development o superpowers:executing-plans para implementar este plan tarea por tarea. Los pasos usan casillas (`- [ ]`).

**Objetivo:** Convertir el inspector derecho (acordeón de 9 secciones) en 4 pestañas por fase — Canción · Diseño · Letra · Salida — con punto ● de cambios por pestaña.

**Arquitectura:** El HTML envuelve las secciones `<details>` existentes en 4 `div[role=tabpanel]` bajo una barra `div[role=tablist]`; `main.ts` suma un conmutador de pestañas (puro DOM, con teclado) y `syncTabDots()`, que compara cada control del panel contra su valor de fábrica y se engancha al final de `syncFormatUi()`. Ningún `id` de control cambia; la lógica por familia, el autoguardado y la exportación no se tocan.

**Stack:** Tauri 2 + TypeScript vanilla (DOM) + CSS plano. Sin framework, sin runner de pruebas: la verificación es `npm run build` (tsc + vite) y capturas/inspección en navegador con `npx vite` (el modo sin backend sirve para comprobar DOM y pestañas).

**Espec:** `docs/superpowers/specs/2026-12-03-inspector-pestanas-diseno.md` (diseño aprobado; el plan argumenta desde ella).

## Restricciones globales

- Idioma: interfaz y documentación en **español**; identificadores en inglés.
- Solo se tocan `apps/desktop/index.html`, `apps/desktop/src/styles.css`, `apps/desktop/src/main.ts` y documentos en `docs/`. **Nada de `crates/` ni `src-tauri/`.**
- Los **`id` de los controles existentes se conservan** (`main.ts` los cachea en el objeto `el`).
- Convención de visibilidad existente: clase **`.hidden`** (no el atributo `hidden`).
- `npm run build` en verde al final de cada tarea de código.
- Un commit por tarea; `git push origin main` al cerrar la última (regla del repo).
- Comportamiento intacto: `syncFormatUi`, autoguardado con debounce, exportación y modales siguen igual salvo el cableado nuevo de pestañas y puntos.

## Foco de revisión

1. **Conflicto display/`.hidden`**: si el CSS declara `display` para `.tabpanel`, la clase `.hidden` deja de ocultar y se ven 4 paneles a la vez. Verificación en navegador tras la Tarea 3: al conmutar, los inactivos quedan ocultos.
2. **Estado sin canción**: pestañas operables, punto ● apagado, «Editar y sincronizar…» deshabilitado (como hoy `lyrics-open`). Se comprueba en la Tarea 4 (navegador, sin backend) y en el recorrido final.
3. **Ocultado por familia**: `syncFormatUi()` oculta `#image-section`/`#track-section` con `.hidden`; tras la mudanza debe seguir ocurriendo dentro del panel Diseño. Prueba de identidad del doc 35 §0.10 en la Tarea 6.
4. **Teclado**: ←/→ mueven el foco entre pestañas (roving tabindex), Enter/Espacio activan, sin trampa de foco con el modal abierto. Pasos de teclado en la Tarea 3.
5. **Punto ● tras reset/cambio de formato**: «Restablecer valores…» y el cambio 16:9↔9:16 pasan por `fillParams()` → `syncFormatUi()` → `syncTabDots()`, así que el punto se apaga/repinta solo. Recorridos 1 y 2 del doc 35 §0.10 en la Tarea 6.

---

### Tarea 1: HTML — barra de pestañas y 4 paneles

**Archivos:**
- Modificar: `apps/desktop/index.html` (líneas 66-439: `<aside class="inspector">` y topbar 15-33).

**Interfaces:**
- Produce (la Tarea 3 los consume): botones `tab-cancion`, `tab-diseno`, `tab-letra`, `tab-salida` dentro de `<div class="tabs" role="tablist" aria-label="Fases del editor">`; paneles `panel-cancion`, `panel-diseno`, `panel-letra`, `panel-salida` como `<div class="tabpanel" role="tabpanel" aria-labelledby="tab-…">`.
- Produce: el botón `lyrics-open` **mudado** del topbar al panel Letra, mismo `id`, texto «Editar y sincronizar…», clase `secondary wide`, arriba de la sección Letra.

- [ ] **Paso 1: Reestructurar el inspector**

Dentro de `<aside class="inspector">`: primero la barra de pestañas (4 `<button type="button" role="tab" class="tab" id="tab-cancion" aria-selected="true">Canción</button>`…; `tab-cancion` con `tabindex="0"`, el resto `tabindex="-1"`), luego 4 `div.tabpanel`. Mudar sin tocar un solo `id` ni `class` interno de los controles:

| Panel | `<details>` que entran |
|---|---|
| `panel-cancion` | Canción |
| `panel-diseno` (clase `hidden`) | Identidad, Imagen (`image-section`), Pista (`track-section`), Color y fondo |
| `panel-letra` (clase `hidden`) | Letra + botón `lyrics-open` («Editar y sincronizar…») |
| `panel-salida` (clase `hidden`) | Salida, Cierre, Avanzado |

Quitar el botón `lyrics-open` del topbar (deja **Elegir canción…** y **Restablecer valores…**). Todos los `<details>` llevan `open` (diseño: subgrupos abiertos por defecto).

- [ ] **Paso 2: Verificar en navegador**

Run: `npx vite` (desde `apps/desktop`) y abrir la URL en el navegador.
Expected: barra de 4 pestañas arriba del inspector; solo el panel Canción visible; el botón «Editar y sincronizar…» ya no está en el topbar; sin estilos nuevos la barra se ve como botones sin activar.

- [ ] **Paso 3: Commit**

```bash
git add apps/desktop/index.html
git commit -m "feat(app): inspector con barra de pestañas y 4 paneles por fase"
```

### Tarea 2: CSS — pestañas, punto ● y ancho 360

**Archivos:**
- Modificar: `apps/desktop/src/styles.css` (regla `.workspace` ~línea 96, `.inspector` ~línea 282).

**Interfaces:**
- Produce (las Tareas 3 y 4 las usan): `.tabs`, `.tab` con estados `[aria-selected="true"]` y `[data-dirty="true"]::after` (punto ● de 6 px, color de acento del tema), `.tabpanel` **sin declarar `display`** (el ocultado lo hace `.hidden` global), `.inspector` en `flex-direction: column` con `.tabs` fija arriba y los paneles con `overflow-y: auto` propio.

- [ ] **Paso 1: Estilos**

1. `.workspace`: `grid-template-columns: minmax(0, 1fr) 360px`.
2. `.inspector`: `display: flex; flex-direction: column; min-height: 0;` sin scroll propio; el scroll pasa a un contenedor `.tabpanels` (`flex: 1; overflow-y: auto;`) que envuelve los 4 paneles. En la media query de 900 px el inspector sigue cayendo a una columna.
3. `.tabs`: fila de botones con borde inferior; `.tab[aria-selected="true"]` resaltado; `.tab[data-dirty="true"]::after` punto ● junto al texto; `.tab:focus-visible` visible para teclado.
4. Respetar la tipografía, radios y colores existentes del archivo; nada de tema nuevo.

- [ ] **Paso 2: Verificar en navegador**

Run: `npx vite` y captura.
Expected: barra de pestañas con estilo, panel Canción ocupa el alto del inspector, sin scroll en el `<aside>` (solo dentro de los paneles). `npm run build` en verde.

- [ ] **Paso 3: Commit**

```bash
git add apps/desktop/src/styles.css
git commit -m "feat(app): estilos de pestañas, punto de cambios e inspector de 360px"
```

### Tarea 3: TS — conmutador de pestañas con teclado

**Archivos:**
- Modificar: `apps/desktop/src/main.ts` (objeto `el` ~líneas 255-330, funciones junto a `syncFormatUi` ~línea 1060).

**Interfaces:**
- Consume: ids de la Tarea 1.
- Produce (la Tarea 4 la usa): `type TabName = "cancion" | "diseno" | "letra" | "salida"`; `const TAB_NAMES: readonly TabName[]`; `const tabButtons: Record<TabName, HTMLButtonElement>`; `const tabPanels: Record<TabName, HTMLElement>`; `function showTab(name: TabName): void`; `let activeTab: TabName`.

- [ ] **Paso 1: Implementar el conmutador**

En `el` (o junto a él) mapear los 8 ids nuevos. `showTab(name)`: quita/pon `.hidden` en los 4 paneles, `aria-selected` y `tabindex` (0 activo, −1 resto) en los 4 botones, y asigna `activeTab`. Al cargar: `showTab("cancion")`. La pestaña activa se recuerda en la variable durante la sesión; no se persiste. Clic en cada botón → `showTab`.

- [ ] **Paso 2: Teclado**

`keydown` en la barra: `ArrowRight`/`ArrowLeft` pasan a la pestaña siguiente/anterior (cíclico) activándola y enfocándola. Enter/Espacio activan solos (botones nativos).

- [ ] **Paso 3: Verificar**

Run: `npm run build` → verde. Run: `npx vite`, en el navegador clic en cada pestaña y flechas ←/→.
Expected: cada clic muestra su panel y oculta los otros tres; las flechas conmutan y enfocan; el foco es visible.

- [ ] **Paso 4: Commit**

```bash
git add apps/desktop/src/main.ts
git commit -m "feat(app): conmutador de pestañas del inspector con teclado"
```

### Tarea 4: TS — punto ● de cambios por pestaña

**Archivos:**
- Modificar: `apps/desktop/src/main.ts` (al final de `syncFormatUi`, ~línea 1169).

**Interfaces:**
- Consumo: `activeTemplate()` y `rangeDefault()` (ya existen); la lista de paletas editoriales ya cargada en el módulo (la que llena `#editorial-palettes`, buscada por `list_editorial_palettes`); `project.params.editorial_palette`.
- Produce: `function syncTabDots(): void` enganchada como última línea de `syncFormatUi()`; `type PanelControl = HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement`; `function controlDefault(c: PanelControl): string | null`; `function controlEquals(c: PanelControl, def: string): boolean`.

- [ ] **Paso 1: Implementar la comparación por control**

`syncTabDots()` recorre, por panel, `input, select, textarea` y **descarta** los que estén `disabled` o dentro de un ancestro con clase `.hidden` (sin efecto en la plantilla activa ⇒ no encienden el punto). `controlDefault(c)`:

| Tipo de control | Valor de fábrica |
|---|---|
| `input[type=range]` | `String(rangeDefault(c))` (ya cubre el perfil tipográfico de `p-lyric-size`) |
| `input[type=checkbox]` | `c.defaultChecked ? "checked" : "unchecked"` |
| `input[type=color]` | `c.defaultValue` en minúsculas; **excepción**: `p-editorial-bg/support/accent` usan la variación activa (`params.editorial_palette`) de la lista de paletas editoriales |
| `select` | mapa por `id` → campo `default_*` de `TemplateOption`: `p-ficha→default_ficha`, `p-font→default_font`, `p-style→default_lyric_style`, `p-palette→default_palette`, `p-underline→default_underline`, `p-highlight→default_highlight`, `p-backdrop→default_backdrop_palette`, `p-lyric-weight→default_lyric_weight`, `p-lyric-align→default_lyric_align`, `p-lyric-lines→default_lyric_lines`; `p-fps→"30"`; para `p-format`, `p-template` y cualquier select sin campo → `null` (no rastreados) |
| `input[type=number]`, `textarea`, resto de texto | `c.defaultValue` recortado |

`controlEquals` compara según tipo (ranges con redondeo al `step` vía `rangeDecimals`; colores en minúsculas; el resto cadena contra cadena). `default_*` nulo ⇒ `null` ⇒ sin rastrear.

- [ ] **Paso 2: Enganchar en `syncFormatUi`**

Última línea de `syncFormatUi()`: `syncTabDots()`. Con eso el punto se repinta tras cada edición (todo pasa por `scheduleSave→syncFormatUi`), tras `fillParams` (carga, reset, cambio de formato) y tras cambiar plantilla.

- [ ] **Paso 3: Verificar**

Run: `npm run build` → verde. Run: `npx vite`; mover una barra de Diseño (p. ej. encuadre) y una de Letra (`p-lyric-size` está deshabilitada sin canción: usar una barra activa del panel).
Expected: aparece el punto ● solo en la pestaña con cambios; «Restablecer valores…» no disponible sin canción, pero volver la barra a 0 apaga el punto.

- [ ] **Paso 4: Commit**

```bash
git add apps/desktop/src/main.ts
git commit -m "feat(app): punto de cambios por pestaña contra el valor de fábrica"
```

### Tarea 5: Documentación dueña

**Archivos:**
- Modificar: `docs/producto/02-interfaz-y-flujo.md`, `docs/identidad/35-mapa-de-familias-y-panel.md`, `docs/historial/52-cronologia.md`; corregir referencias sueltas (p. ej. `docs/operacion/40-uso.md`).

**Interfaces:**
- Consumo: la Tarea 6 verifica con estos documentos en la mano.

- [ ] **Paso 1: Actualizar los dueños**

1. `02-interfaz-y-flujo.md`: quitar **Letra…** de la tabla del topbar; describir el inspector como 4 pestañas con la tabla de mapeo del diseño; «Letra y sincronización» se abre desde la pestaña Letra («Editar y sincronizar…»).
2. `35-mapa-de-familias-y-panel.md`: nueva subsección §5.11 «Fase 2: pestañas por fase (2026-12-03)» con el mapeo y el punto ●; §5.10 sigue como referencia.
3. `52-cronologia.md`: entrada con fecha 2026-12-03 y referencia al diseño en `docs/superpowers/specs/`.

- [ ] **Paso 2: Purga de referencias viejas**

Run: `grep -rn "Letra…" docs/ AUDITORIA.md README.md` y revisar cada golpe: el botón ya no vive en el topbar. Corregir solo lo que describe la interfaz (el significado del botón no cambió).

- [ ] **Paso 3: Commit**

```bash
git add docs/
git commit -m "docs: inspector con pestañas por fase en los documentos dueños"
```

### Tarea 6: Verificación final y publicación

**Archivos:**
- Sin cambios nuevos salvo correcciones de las tareas previas.

**Interfaces:**
- Consumo: todo lo anterior.

- [ ] **Paso 1: Puertas de calidad**

Run: `npm run build` (en `apps/desktop`), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
Expected: todo en verde (el workspace de Rust no se tocó; es la puerta del repo).

- [ ] **Paso 2: Recorridos reales con una canción**

Run: `npm run tauri dev` (en `apps/desktop`, con `fixtures/` del usuario).
Pedir al usuario los tres recorridos del doc 35 §0.10: (1) tema del canal 16:9; (2) short 9:16 con «Usar este segundo»; (3) prueba de identidad cambiando de familia y volviendo. Mirar: pestañas conmutan, punto ● correcto (se enciende al tocar, se apaga con «Restablecer valores…»), ninguna sección invisible por familia, «Editar y sincronizar…» abre el modal y sigue deshabilitado sin canción.
Expected: sin regresiones; corregir lo que falle y repetir la puerta del Paso 1.

- [ ] **Paso 3: Publicar**

```bash
git push origin main
```

Expected: rama main limpia y sincronizada.
