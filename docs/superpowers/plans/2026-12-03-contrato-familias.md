# Contrato de familias — Plan de implementación

> **Para agentes:** SUB-SKILL REQUERIDO: usar superpowers:subagent-driven-development o superpowers:executing-plans para implementar este plan tarea por tarea. Los pasos usan casillas (`- [ ]`).

**Objetivo:** La «familia» de plantillas pasa de convención repartida en 5 lugares a datos con dueño único (un archivo por familia), con menús congelados, perfiles de aspecto por familia y sidecar abierto a N familias.

**Arquitectura:** Tres archivos `templates/familias/*.json` se embeben en el binario (`include_str!`); `kumbia-render` los valida y los expone vía `list_families()`; la ventana renderiza optgroups, filtros e insignia desde esos datos; el sidecar cambia `FamilyTypeProfiles` de struct con 3 claves a mapa abierto, y el perfil gana estilo/paleta/subrayado/fondo.

**Stack:** Rust (kumbia-core, kumbia-render, src-tauri) con TDD en `cargo test`; TypeScript vanilla (`apps/desktop/src/main.ts`) verificado con `npm run build` + recorrido en la app real.

**Espec:** `docs/superpowers/specs/2026-12-03-contrato-familias-design.md` (diseño aprobado con builder check; sus «Reglas de decisión» son vinculantes).

## Restricciones globales

- WYSIWYG intacto: preview y export usan el mismo `Renderer`; el contrato no crea camino paralelo.
- Sin bump de `TEMPLATE_SCHEMA` ni `PROJECT_FILE_SCHEMA` (todo campo nuevo con `#[serde(default)]`; precedente: `family_profiles`).
- Los archivos de familia viajan embebidos con `include_str!`, como los manifiestos.
- Menús congelados = comportamiento actual de `familyChoices` en `main.ts` (incluido el orden). El único delta aprobado: perfiles de aspecto (cruce de familia restaura; variante intra-familia conserva; `ficha`/`highlight` siguen viniendo del manifiesto en cada cambio de plantilla).
- Idioma: datos y documentación en español; identificadores en inglés.
- Puertas por tarea: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `npm run build` para tareas de ventana.
- Un commit por tarea; `git push origin main` al cerrar la última.

## Foco de revisión

1. **Sidecar viejo con las 3 claves fijas abre con el mapa** — Prueba: Task 4, sidecar con claves `lyrics`/`editorial`/`chicha` deserializa en `BTreeMap` sin error.
2. **Proyecto existente: `params` manda sobre el perfil al abrir** (anti-meta: el primer render no cambia) — Prueba: Task 4 (siembra) + recorrido final: abrir proyecto viejo y verificar render idéntico.
3. **Variante intra-familia conserva el aspecto** (LYRICS_H_DER→LYRICS_V no borra tu estilo/paleta) — Recorrido final, Task 6.
4. **Cruce de familias ida y vuelta restaura estilo/paleta/subrayado/fondo** — Recorrido final (chicha→gradiente→chicha), Task 6.
5. **Manifiesto que apunta a familia inexistente falla en pruebas, no en silencio** — Prueba: Task 2, catálogo con familia sin archivo → `family_by_id` devuelve `None` y la prueba lo exige `Some`.

---

### Task 1: `FamilySpec` y los tres archivos de familia

**Archivos:**
- Create: `templates/familias/chicha.json`, `templates/familias/lyrics.json`, `templates/familias/editorial.json`
- Create: `crates/kumbia-render/src/families.rs`
- Modify: `crates/kumbia-render/src/lib.rs` (exportar el módulo)

**Interfaces:**
- Produce: `pub struct FamilySpec { pub schema: u32, pub id: String, pub label: String, pub desc: String, pub font_note: String, pub fonts: Vec<String>, pub lyric_styles: Vec<String>, pub palettes: Vec<String>, pub underlines: Vec<String> }` (serde snake_case, como `TemplateOption`); `pub fn family_specs() -> Vec<FamilySpec>`; `pub fn family_by_id(id: &str) -> Option<FamilySpec>`.

- [ ] **Paso 1: Prueba fallida en `families.rs`**

`mod tests` con: `family_specs()` devuelve 3 con ids `chicha`/`lyrics`/`editorial`; chicha con menús `["gradient","solid","neon","shadow"]`, 7 paletas (con `cine` al final), `["brush","thin","none"]`; lyrics con `["solid","gradient"]`, `["cine","violeta","oceano"]`, `["none","thin"]`; editorial con los tres menús vacíos; `label`/`desc` no vacíos en todas (font_note no vacío salvo editorial, que hoy no lo muestra); `family_by_id("chicha")` es `Some` y `family_by_id("inexistente")` es `None`.

Run: `cargo test -p kumbia-render familias`
Expected: FAIL — módulo inexistente.

- [ ] **Paso 2: Implementar**

Archivos JSON con los valores congelados (rótulos y descripciones = `FAMILY_INFO` de `main.ts`, verbatim; `fonts` de chicha vacío, lyrics `["sora","manrope","space_grotesk","dmsans"]`, editorial `["montserrat","archivo_black","sora","league_spartan"]`). `families.rs` con las tres constantes `include_str!("../../../templates/familias/<id>.json")`, parseo con `serde_json`, y la regla de validez: los tres menús vacíos o los tres no vacíos (implementada como prueba y como comprobación en `family_specs()` que hace `panic!` en binario si falla — embebido, el fallo es de build).

- [ ] **Paso 3: Verde + commit**

Run: `cargo test -p kumbia-render familias` → PASS; `cargo fmt --all --check` y `clippy` limpios.
Commit: `feat(render): archivo de familia con identidad y menús embebidos`

### Task 2: `Template.family`, manifiestos y validación cruzada

**Archivos:**
- Modify: `crates/kumbia-core/src/template.rs:214-265` (`Template` gana `#[serde(default)] pub family: String`)
- Modify: los 14 `templates/*/manifest.json` (una línea `"family": "<id>"` cada uno)
- Modify: `crates/kumbia-render/src/templates.rs` (resolución y validación)

**Interfaces:**
- Consume: `family_by_id` de Task 1.
- Produce: `fn resolve_family(t: &Template) -> String` en `templates.rs` (campo si no vacío; si no, derivación por `backdrop`: `Gradient`→`lyrics`, `Editorial`→`editorial`, resto→`chicha`); `TemplateOption.family: String` (se rellena en Task 3 pero el campo se agrega acá).

- [ ] **Paso 1: Pruebas fallidas**

En `templates.rs::tests`: (a) todo el catálogo (14) declara `family` no vacío y `family_by_id(&family)` es `Some`; (b) los defaults de `lyric_style`/`palette`/`underline` de cada plantilla pertenecen al menú de su familia cuando ese menú no está vacío; (c) las opciones del param `font` de cada plantilla ⊆ `fonts` de su familia cuando la familia declara lista no vacía; (d) una plantilla con `family: "inventada"` no resuelve (`family_by_id` `None`) — caso cubierto construyendo un `Template` sintético en la prueba. NO validar las opciones de `lyric_style`/`palette`/`underline` de los manifiestos contra los menús: el dueño del menú es el archivo de familia (deriva real documentada: T1 declara 6 paletas, la ventana ofrece 7).

Run: `cargo test -p kumbia-render templates`
Expected: FAIL (campo no existe / manifiestos sin family).

- [ ] **Paso 2: Implementar**

Campo en `Template` con `#[serde(default)]`; `"family"` en los 14 manifiestos (chicha: T1, T1_PIZARRA, T1_POLAROID, T2, T3, T3_CARTEL, T3_PIZARRA, T5_SPLIT, T6_ASIMETRICA; lyrics: LYRICS_H_DER, LYRICS_H_IZQ, LYRICS_V; editorial: EDITORIAL_H, EDITORIAL_V); `resolve_family` + validación en `template_catalog()`.

- [ ] **Paso 3: Verde + commit**

Run: `cargo test --workspace` → PASS (incluye las 67 de kumbia-render ya existentes).
Commit: `feat(render): familia explícita en manifiestos con validación cruzada`

### Task 3: `TemplateOption.family` y comando `list_families`

**Archivos:**
- Modify: `crates/kumbia-render/src/templates.rs:115-157` (`TemplateOption` gana `family: String`)
- Modify: `apps/desktop/src-tauri/src/lib.rs` (comando + registro en `run()`)

**Interfaces:**
- Produce: `TemplateOption.family: String` (consumido por main.ts, Task 5); `#[tauri::command] fn list_families() -> Vec<FamilySpec>`.

- [ ] **Paso 1: Prueba fallida**

En `templates.rs::tests`: cada opción del catálogo lleva `family` == `resolve_family` de su manifiesto (chicha para las 9 chicha, `lyrics` para las 3 gradientes, `editorial` para las 2 editoriales). En `lib.rs::tests`: `list_families()` devuelve 3 con labels no vacíos.

Run: `cargo test -p kumbia-render template_catalog; cargo test -p editor-video-kumbia list_families` (nombre real del crate de la app según su Cargo.toml)
Expected: FAIL — campo inexistente.

- [ ] **Paso 2: Implementar + registro del comando**

- [ ] **Paso 3: Verde + commit**

Run: `cargo test --workspace` → PASS.
Commit: `feat(app): list_families y familia en TemplateOption`

### Task 4: Sidecar abierto — mapa de perfiles y campos de aspecto

**Archivos:**
- Modify: `apps/desktop/src-tauri/src/lib.rs:117-135` (`TypeProfile` gana campos con `#[serde(default)]`; `FamilyTypeProfiles` → `BTreeMap<String, TypeProfile>`)

**Interfaces:**
- Produce: `TypeProfile` con `lyric_style: Option<String>`, `palette: Option<String>`, `underline: Option<String>`, `backdrop_palette: Option<String>`, `backdrop_color: Option<String>`, `backdrop_glow: Option<String>`, `backdrop_intensity: Option<f32>`, `backdrop_direction: Option<String>`; `params.family_profiles: BTreeMap<String, TypeProfile>` (mismo nombre de campo, mismo JSON, claves abiertas).

- [ ] **Paso 1: Pruebas fallidas**

En `lib.rs::tests`, siguiendo el patrón de `un_sidecar_viejo_sin_perfiles_sigue_abriendo`: (a) sidecar v3 con `family_profiles` de 3 claves deserializa en el mapa; (b) sidecar sin los campos nuevos de aspecto deserializa con `None` en ellos; (c) un `family_profiles` con una cuarta clave arbitraria (`"rockola"`) persiste y se relee — sin bump de `PROJECT_FILE_SCHEMA`.

Run: `cargo test -p <crate app> sidecar`
Expected: FAIL — struct no compila como mapa / campos inexistentes.

- [ ] **Paso 2: Implementar**

Reemplazo del struct por `BTreeMap`; revisar los usos existentes (`apply_params`, `reset`, `share_params` en `:2118-2135`, `fillParams` del lado TS no toca esta tarea) — la mayoría ya accede por clave y compila igual.

- [ ] **Paso 3: Verde + commit**

Run: `cargo test --workspace` → PASS (ojo con las pruebas de reset que leen las tres claves; adaptarlas al mapa sin cambiar su intención).
Commit: `feat(app): perfiles por familia como mapa abierto con aspecto y fondo`

### Task 5: Ventana — familias desde datos

**Archivos:**
- Modify: `apps/desktop/src/main.ts` (tipo `TemplateOption` gana `family: string`; `FamilyKey` pasa a `string`; `familyOf` usa `t.family`; `FAMILY_INFO`, `familyChoices` y los optgroups de `populateTemplates` se derivan de `list_families`; el bloque de color se oculta con los tres menús vacíos)

**Interfaces:**
- Consume: `list_families` y `TemplateOption.family` (Task 3); `FamilySpec` serializado: `{ id, label, desc, font_note, fonts, lyric_styles, palettes, underlines }`.
- Produce: `families: Map<string, FamilyInfo>` (módulo), `familyMenus(family: string)`; el resto de main.ts sigue usando `familyOf(t)` con la misma firma.

- [ ] **Paso 1: Cambiar el consumo (sin pruebas automáticas posibles)**

Los switches que son de motor (fondo degradado solo con `backdrop == gradient` booleano; paletas editoriales solo si existe el param) se mantienen keyados por booleanos/params, no por nombre de familia — regla de la spec. `familyOf` con fallback a la derivación por booleans si `family` viene vacío (proyectos viejos contra un backend nuevo no ocurren, pero el fallback es gratis).

- [ ] **Paso 2: Verde parcial + commit**

Run: `npm run build` → PASS. Run: `npx vite` + navegador en estado vacío: `list_families` falla como cualquier invoke → sin crashee, pestañas y punto ● intactos.
Commit: `refactor(app): familia y menús desde list_families, sin familias en el código`

### Task 6: Ventana — perfiles de aspecto

**Archivos:**
- Modify: `apps/desktop/src/main.ts` (`TypeProfile` TS gana los campos opcionales de aspecto; `readTypeProfile`/`captureActiveTypeProfile`/restauración; `fillParams` siembra el perfil desde `params`; handler de `pTemplate`: cruce restaura destino / intra-familia conserva; muere la regla provisional de reset a chicha y la aplicación de defaults de aspecto en saltos a gradient/editorial; `controlDefault` usa primer ítem del menú como fábrica)

**Interfaces:**
- Consume: mapa de perfiles de Task 4; menús de Task 5.

- [ ] **Paso 1: Implementar las reglas de la spec**

Reglas vinculantes: cruce de familia → capturar perfil origen (incluye los 5 `backdrop_*` leídos de los controles) y restaurar destino (o defaults de su manifiesto si no hay perfil); variante intra-familia → conservar y no aplicar defaults de aspecto (`ficha`/`highlight` siguen aplicándose del manifiesto en cada cambio de plantilla, como hoy); `fillParams` siembra los campos nuevos del perfil desde `params` cuando faltan; `controlDefault` reemplaza los tres fallbacks hardcodeados por el primer ítem del menú de la familia activa.

- [ ] **Paso 2: Verde + commit**

Run: `npm run build` → PASS.
Commit: `feat(app): perfiles de aspecto por familia; intra-familia conserva`

### Task 7: «No se rompe», documentos dueños y cierre

**Archivos:**
- Sin cambios nuevos salvo docs: `docs/especificacion/14-*.md` (contrato de plantilla: dueño del archivo de familia), `docs/especificacion/13-*.md` (modelo: mapa de perfiles), `docs/identidad/35-mapa-de-familias-y-panel.md` (§5.8/§6.3 marcados implementados, cita por ruta), `docs/historial/52-cronologia.md`, `docs/historial/51-decisiones-tecnicas.md` (D-T nuevo con antes/ahora/por qué), `templates/README.md`.

**Interfaces:**
- Consume: todo lo anterior.

- [ ] **Paso 1: Prueba de «no se rompe» (descartable)**

En el árbol de trabajo, sin commit: crear `templates/familias/rockola.json` (menú propio), una plantilla mínima válida con `"family": "rockola"` añadida al catálogo (o reutilizar T1 copiado) → `cargo test` de validación pasa, y en `npm run tauri dev` la familia aparece en optgroups, con menús propios, punto ● y «Restablecer esta familia» funcionando **sin tocar main.ts**. Revertir todo antes de continuar.

- [ ] **Paso 2: Documentación dueña**

Cada documento trata un tema; el contrato de familia vive en 14 y se cita por ruta desde 35. Entrada en 52 y decisión técnica en 51 («antes: familia inferida en 5 lugares / ahora: archivo por familia + validación / por qué: sumar familias sin tocar la ventana»).

- [ ] **Paso 3: Puertas y recorrido final**

Run: `cargo fmt --all --check`, `clippy -D warnings`, `cargo test --workspace`, `npm run build` → todo verde.
Recorrido con canción real: abrir un proyecto existente (render idéntico), chicha→gradiente→chicha (aspecto y fondo se recuperan), LYRICS_H_DER→LYRICS_V (aspecto se conserva), punto ● y Restablecer funcionando en las tres familias.

- [ ] **Paso 4: Publicar**

```bash
git push origin main
```
