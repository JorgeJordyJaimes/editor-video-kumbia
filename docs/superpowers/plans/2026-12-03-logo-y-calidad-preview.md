# Logo precargado personalizable y calidad de previsualización — Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Permitir ajustar tamaño y posición del logo precargado por canción y formato, corregir el filtro que lo pixelaba, y agregar un selector de calidad de previsualización.

**Architecture:** El logo pasa a usar la misma ruta de composición que un logo propio (`build_editorial_logo`), con un marcador `logo_customized` para distinguir fábrica de ajuste. La calidad de la previsualización es una preferencia local de la ventana que solo cambia el ancho solicitado al motor; el render de exportación no se toca.

**Tech Stack:** Rust (Tauri, tiny-skia, resvg), TypeScript, HTML, localStorage.

**Spec:** `docs/superpowers/specs/2026-12-03-logo-precargado-personalizable-design.md`

## Global Constraints

- Español para documentación, comentarios y mensajes al usuario; identificadores en inglés.
- No tocar los archivos de audio del usuario.
- Renderizar y verificar siempre con `--release`.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo test --workspace` en verde.
- `npm run build` en `apps/desktop` en verde.
- Cada commit termina con `git push origin main`.

## Review Focus

- Un proyecto viejo sin `logo_customized` debe verse exactamente igual al abrirse.
- El logo de fábrica no debe moverse ni cambiar de tamaño al activar los controles.
- Ocultar el logo debe seguir funcionando en Chicha, Gradiente y Editorial V.
- Un logo propio debe conservar su posición y tamaño actuales.
- El selector de calidad no debe afectar el MP4 exportado ni romper la reproducción.

---

### Task 1: Filtro bicúbico y logo precargado en el renderer

**Files:**
- Modify: `crates/kumbia-render/src/renderer.rs:1022-1052`, `:1243-1315`, `:2601-2627`, tests around `:4175`
- Test: mismo archivo, módulo `tests`

**Interfaces:**
- Consumes: `EditorialStyle { logo_scale, logo_x, logo_y }`, `Template.manual_wordmark`.
- Produces: `Renderer::wordmark_box() -> Option<(f32, f32, f32, f32)>` normalizado; `Renderer::move_wordmark(center_x: f32, center_y: f32) -> bool`.

- [ ] **Step 1: Escribir la prueba del logo de fábrica escalado y centrado**

Añadir un test que construya `T1`, aplique `with_editorial` con `logo_scale = 1.4`, `logo_x = 0.5`, `logo_y = 0.5`, y compruebe que `wordmark_box()` existe, que su centro está cerca de `(0.5, 0.5)` y que su alto es mayor que con escala `1.0`.

- [ ] **Step 2: Correr la prueba y ver que falla**

Run: `cargo test -p kumbia-render el_logo_de_fabrica_obedece_escala_y_centro`
Expected: FAIL porque `wordmark_box` no existe o el logo no se mueve.

- [ ] **Step 3: Implementar**

- En `Renderer::build`, usar `build_editorial_logo` para el wordmark salvo cuando `template.manual_wordmark` sea `true` (compatibilidad con overrides globales viejos).
- Reemplazar `out.draw_centered(...)` dentro de `build_editorial_logo` por `image.resized(width, height)` y devolver ese raster.
- Añadir `wordmark_box()` que devuelva el rectángulo real normalizado.
- Cambiar `move_wordmark` a recibir el centro normalizado y reconstruir el logo con `build_editorial_logo` y un centro explícito.
- Actualizar el test existente de `move_wordmark` a la nueva firma.

- [ ] **Step 4: Correr las pruebas**

Run: `cargo test -p kumbia-render`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/kumbia-render/src/renderer.rs
git commit -m "fix(render): logo escalado con filtro bicúbico y centro configurable"
```

### Task 2: Params, defaults calibrados y comandos

**Files:**
- Modify: `apps/desktop/src-tauri/src/lib.rs`
- Modify: `templates/*/manifest.json` (defaults `editorial_logo_x/y`)
- Test: `apps/desktop/src-tauri/src/lib.rs` módulo `tests`

**Interfaces:**
- Consumes: `Renderer::wordmark_box()`, `params.logo_customized`.
- Produces: `Params.logo_customized: bool`; `apply_ui_params` decide si inyecta escala/posición; `preview_wordmark(x, y, t_ms)` recibe el centro.

- [ ] **Step 1: Escribir pruebas**

- `un_sidecar_viejo_sin_logo_customized_abre_en_falso`.
- `apply_ui_params_no_pisa_el_logo_de_fabrica_sin_logo_customized`.
- `apply_ui_params_aplica_el_logo_cuando_logo_customized_es_verdadero`.

- [ ] **Step 2: Correr y ver que fallan**

Run: `cargo test -p editor-video-kumbia un_sidecar_viejo_sin_logo_customized_abre_en_falso`
Expected: FAIL porque el campo no existe.

- [ ] **Step 3: Implementar**

- Agregar `logo_customized: bool` con `#[serde(default)]` y `false` en `Params::default`.
- En `apply_ui_params`, inyectar `editorial_logo_scale/x/y` solo si `params.logo_customized` o `editorial_logo_path.is_some()` o la plantilla no tiene región `wordmark`.
- En `parse_template`, aplicar `overrides::apply` solo si `!params.logo_customized`.
- Calcular centros de fábrica para cada plantilla con región `wordmark` y actualizar `editorial_logo_x/y` en su manifiesto.
- Cambiar `preview_wordmark` a recibir centro `x,y` y llamar `move_wordmark(x,y)`.
- Retirar el comando `set_wordmark` del registro; conservar `overrides` solo como lectura de compatibilidad.
- Devolver en `ApplyResult.wordmark` el rectángulo real del logo cuando exista.

- [ ] **Step 4: Correr pruebas**

Run: `cargo test -p editor-video-kumbia`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add apps/desktop/src-tauri/src/lib.rs templates
git commit -m "feat(app): logo precargado con posición por canción y formato"
```

### Task 3: Controles de logo en la ventana

**Files:**
- Modify: `apps/desktop/src/main.ts`
- Modify: `apps/desktop/src-tauri/src/lib.rs` (`TemplateOption` y `default_logo_*`)
- Test: `npm run build`

**Interfaces:**
- Consumes: `Params.logo_customized`, `TemplateOption.default_logo_scale/x/y`, `project.wordmark` con rectángulo real.
- Produces: sliders y arrastre escriben `editorial_logo_*` en el proyecto; reset vuelve a fábrica.

- [ ] **Step 1: Añadir los defaults de logo a `TemplateOption`**

Agregar `default_logo_scale`, `default_logo_x`, `default_logo_y` al struct y a la respuesta, leyendo `editorial_logo_*` del manifiesto.

- [ ] **Step 2: Adaptar `main.ts`**

- Añadir `logo_customized` al tipo `Params` y a `currentParams`.
- Habilitar `pEditorialLogoScale/X/Y` para cualquier logo visible.
- Mostrar «Ajustar logo» cuando haya logo, sin exigir ruta propia.
- Si `logo_customized` es falso y no hay logo propio, mostrar los defaults del manifiesto en los sliders.
- Al mover cualquier slider de logo, marcar `logo_customized = true`.
- En el arrastre, usar `project.wordmark` real, enviar el centro a `preview_wordmark`, y al soltar escribir `editorial_logo_x/y` + `logo_customized = true` y guardar.
- Reset: limpiar ruta, `logo_customized`, escala y posición a los defaults del manifiesto.

- [ ] **Step 3: Compilar**

Run: `npm run build` en `apps/desktop`.
Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add apps/desktop/src/main.ts apps/desktop/src-tauri/src/lib.rs
git commit -m "feat(app): controles de logo para la marca precargada"
```

### Task 4: Selector de calidad de previsualización

**Files:**
- Modify: `apps/desktop/index.html`
- Modify: `apps/desktop/src/main.ts`

**Interfaces:**
- Consumes: `el.pFormat.value`, `el.scrub.value`, `playing`.
- Produces: preferencia `kumbia.previewQuality` en `localStorage` con valores `auto`, `1`, `0.75`, `0.5`.

- [ ] **Step 1: Añadir el control**

En `Salida`, agregar un `select#p-preview-quality` con Automática, 100 %, 75 % y 50 %, más una nota con la resolución efectiva.

- [ ] **Step 2: Implementar en `main.ts`**

- Leer y guardar la preferencia en `localStorage`.
- `previewWidth()`: si no está reproduciendo y la calidad no es automática, devolver `ancho nativo × factor` (1920 o 1080 según formato). Si reproduce, conservar el tope de 960.
- Al cambiar el selector, actualizar la nota y pedir un fotograma nuevo.
- Actualizar la nota al cambiar de formato.

- [ ] **Step 3: Compilar**

Run: `npm run build` en `apps/desktop`.
Expected: PASS.

- [ ] **Step 4: Commit**

```bash
git add apps/desktop/index.html apps/desktop/src/main.ts
git commit -m "feat(app): selector de calidad de previsualización"
```

### Task 5: Documentación y verificación final

**Files:**
- Modify: `docs/especificacion/13-modelo-de-datos.md`
- Modify: `docs/especificacion/14-contrato-de-plantilla.md`
- Modify: `docs/arquitectura/22-previsualizacion.md`
- Modify: `docs/identidad/35-mapa-de-familias-y-panel.md`
- Modify: `docs/operacion/40-uso.md`
- Modify: `docs/producto/05-deuda-tecnica.md`
- Modify: `docs/historial/51-decisiones-tecnicas.md`
- Modify: `docs/historial/52-cronologia.md`

- [ ] **Step 1: Actualizar los documentos dueños**

- 13: `logo_customized`, posición por canción/formato, `plantillas.json` como compatibilidad.
- 14: el recuadro usa el rectángulo real y el ajuste es del proyecto.
- 22: selector de calidad y por qué solo afecta a la pausa.
- 35 y 40: controles y uso.
- 05: retirar la deuda de «no hay control de calidad».
- 51/52: decisiones y cronología.

- [ ] **Step 2: Verificación completa**

Run:
```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run build --prefix apps/desktop
```
Expected: todo en verde.

- [ ] **Step 3: Revisar un fotograma real**

Run:
```powershell
cargo run --release -p kumbia-cli -- render "fixtures/cancion.mp3" --from 26 --seconds 3
```
o abrir la app y revisar pausa al 100 % con el logo movido.

- [ ] **Step 4: Commit y push**

```bash
git add docs
git commit -m "docs: logo precargado y calidad de previsualización"
git push origin main
```
