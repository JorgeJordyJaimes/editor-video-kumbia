# Discografía Retrato — Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Agregar la plantilla horizontal `DISCOGRAFIA_RETRATO` a la familia Discografía: portada a sangre a la izquierda y, a la derecha, metadatos arriba, letra sincronizada en el espacio del listado y reproductor abajo.

**Architecture:** Un campo `layout` en el contrato de plantilla distingue la composición clásica de la nueva `split_player`. El renderer mantiene intactos los caminos actuales y agrega tablero, header y reproductor propios para Retrato, reutilizando `LyricDoc`, `display_at`, `line_art`, `waveform`, `cached_icon` y `editorial_text_art`.

**Tech Stack:** Rust (kumbia-core, kumbia-render, kumbia-cli, Tauri), TypeScript, resvg/tiny-skia, ffmpeg para verificación visual.

**Spec:** `docs/superpowers/specs/2026-12-05-discografia-retrato-design.md`

## Global Constraints

- Documentación, comentarios y mensajes en español; identificadores de código en inglés.
- No escribir en los archivos de audio del usuario.
- Mantener las tres opciones actuales de letra; no agregar un modo de canción completa.
- Respetar la caja exacta de los metadatos: sin `to_uppercase`, `to_lowercase` ni title case.
- Cada dato aparece una sola vez por cuadro.
- No cambiar la apariencia de `DISCOGRAFIA_H` ni `DISCOGRAFIA_V`.
- Renderizar y verificar siempre con `--release`.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` y `npm --prefix apps/desktop run build` en verde.
- Cada commit termina con `git push origin main`.

## Review Focus

- Un manifiesto viejo sin `layout` debe seguir abriendo como `classic` y producir el mismo video.
- Un archivo sin álbum no debe repetir la canción entre el título grande y el reproductor.
- Con ficha `hidden`, la canción debe seguir visible en el reproductor.
- La portada de Retrato no debe recibir el marco ni la sombra de la composición glossy clásica.
- Mover `editorial_lyric_offset` no debe meter la letra sobre el reproductor.
- El header no debe invadir la caja del logo.
- El reproductor debe componer con onda vacía y con onda real.

---

### Task 1: Contrato `TemplateLayout`

**Files:**
- Modify: `crates/kumbia-core/src/template.rs`
- Modify: `crates/kumbia-core/src/lib.rs`
- Test: `crates/kumbia-core/src/template.rs` (módulo `tests`)

**Interfaces:**
- Produces: `TemplateLayout { Classic, SplitPlayer }`, `Template.layout: TemplateLayout`.

- [ ] **Step 1: Escribir las pruebas de compatibilidad**

En `template.rs`, dentro del módulo de tests, agregar:

```rust
#[test]
fn layout_ausente_cae_en_classic() {
    let mut value = serde_json::to_value(manifest()).unwrap();
    value.as_object_mut().unwrap().remove("layout");
    let parsed: Template = serde_json::from_value(value).unwrap();
    assert_eq!(parsed.layout, TemplateLayout::Classic);
}

#[test]
fn layout_split_player_se_lee() {
    let mut value = serde_json::to_value(manifest()).unwrap();
    value["layout"] = json!("split_player");
    let parsed: Template = serde_json::from_value(value).unwrap();
    assert_eq!(parsed.layout, TemplateLayout::SplitPlayer);
}
```

Agregar `layout: TemplateLayout::Classic` al literal de `manifest()`.

- [ ] **Step 2: Correr las pruebas y ver que fallan**

Run: `cargo test -p kumbia-core layout_`
Expected: FAIL porque `TemplateLayout` y `layout` todavía no existen.

- [ ] **Step 3: Implementar**

Agregar en `template.rs`:

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateLayout {
    #[default]
    Classic,
    SplitPlayer,
}
```

Agregar a `Template`:

```rust
#[serde(default)]
pub layout: TemplateLayout,
```

Reexportar `TemplateLayout` en `crates/kumbia-core/src/lib.rs` junto a los demás tipos de `template`.

- [ ] **Step 4: Correr las pruebas**

Run: `cargo test -p kumbia-core`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/kumbia-core/src/template.rs crates/kumbia-core/src/lib.rs docs/superpowers/specs/2026-12-05-discografia-retrato-design.md docs/superpowers/plans/2026-12-05-discografia-retrato.md
git commit -m "feat(plantillas): contrato de composición classic/split_player"
```

---

### Task 2: Manifiesto, catálogo y piel de `DISCOGRAFIA_RETRATO`

**Files:**
- Create: `templates/DISCOGRAFIA_RETRATO/manifest.json`
- Modify: `crates/kumbia-render/src/templates.rs`
- Modify: `crates/kumbia-render/src/skin.rs`
- Modify: `apps/desktop/src-tauri/src/lib.rs` (lista esperada de familias)
- Test: `crates/kumbia-render/src/templates.rs`, `apps/desktop/src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: `TemplateLayout` de Task 1.
- Produces: plantilla embebida `DISCOGRAFIA_RETRATO`; `Skin::embedded_for("DISCOGRAFIA_RETRATO")` usa la piel editorial.

- [ ] **Step 1: Crear el manifiesto**

Copiar `templates/DISCOGRAFIA_H/manifest.json` a `templates/DISCOGRAFIA_RETRATO/manifest.json` y aplicar exactamente estos cambios:

| Campo | Valor |
|---|---|
| `id` | `"DISCOGRAFIA_RETRATO"` |
| `name` | `"Discografía · Retrato"` |
| `layout` | `"split_player"` |
| `family` | `"discografia"` |
| `glossy` | `true` |
| `backdrop` | `"editorial"` |
| `artwork_style` | `"bleed"` |
| `ficha_style` | `"editorial"` |
| `progress_style` | `"editorial"` |
| `framing` | `false` (portada cover base, sin zoom ni punto focal) |
| `ficha_align` | `"left"` |
| `sticker` | `false` |
| `note` | `false` |
| `regions` | ver tabla de abajo |
| `skin` | copiar el de `DISCOGRAFIA_H` |
| `fonts` | `["display", "lyric"]` (roles de la piel; las opciones del selector viven en el parámetro `font`) |

Regiones normalizadas:

```json
"artwork":  { "x": 0.00, "y": 0.00,  "w": 0.50, "h": 1.00 },
"ficha":    { "x": 0.55, "y": 0.055, "w": 0.32, "h": 0.22 },
"lyric":    { "x": 0.55, "y": 0.31,  "w": 0.38, "h": 0.43 },
"progress": { "x": 0.55, "y": 0.78,  "w": 0.38, "h": 0.17 },
"logo":     { "x": 0.90, "y": 0.045, "w": 0.055, "h": 0.055 }
```

Parámetros que cambian respecto de `DISCOGRAFIA_H`:

| Parámetro | Default |
|---|---|
| `font` | `"inter"` |
| `highlight` | `"full"` |
| `underline` | `"none"` |
| `lyric_lines` | `3` |
| `lyric_weight` | `"medium"` |
| `lyric_color` | `"#F2F2F2"` |
| `editorial_palette` | `"variacion_5"` |
| `editorial_show_artist` | `false` |
| `editorial_show_cover` | `false` |
| `editorial_show_logo` | `true` |
| `editorial_logo_x` | `0.93` |
| `editorial_logo_y` | `0.06` |
| `editorial_logo_scale` | `0.8` |
| `editorial_lyric_offset` | `0` |

Conservar `format` (1920×1080, fps 30/60), `safe_area`, el resto de los parámetros y las opciones de fuente de la familia.

- [ ] **Step 2: Agregar la plantilla al catálogo y a la piel**

En `templates.rs`, agregar al final del bloque Discografía:

```rust
TemplateEntry {
    id: "DISCOGRAFIA_RETRATO",
    format: "landscape",
    counterpart: "DISCOGRAFIA_V",
    manifest: include_str!("../../../templates/DISCOGRAFIA_RETRATO/manifest.json"),
},
```

En `skin.rs`, incluir `"DISCOGRAFIA_RETRATO"` en el `matches!` que usa `EDITORIAL_BOARD`.

En `apps/desktop/src-tauri/src/lib.rs`, agregar `"DISCOGRAFIA_RETRATO"` a la lista esperada de `discografia`.

- [ ] **Step 3: Escribir la prueba del manifiesto**

En `templates.rs`, dentro del test del catálogo, agregar (con
`use kumbia_core::TemplateLayout;` en el módulo de tests):

```rust
let retrato = catalog
    .iter()
    .find(|t| t.id == "DISCOGRAFIA_RETRATO")
    .expect("Retrato debe existir");
assert_eq!(retrato.family, "discografia");
assert!(retrato.glossy);
assert!(retrato.editorial);
assert!(retrato.has_artwork);
assert!(retrato.has_ficha);
assert!(retrato.has_logo);
assert!(!retrato.has_cover);
assert!(!retrato.has_wordmark);
assert_eq!(retrato.default_font.as_deref(), Some("inter"));
assert_eq!(retrato.default_lyric_lines, Some(3));
assert_eq!(retrato.default_highlight.as_deref(), Some("full"));
assert_eq!(
    retrato.default_editorial_palette.as_deref(),
    Some("variacion_5")
);

let template = embedded_template("DISCOGRAFIA_RETRATO").expect("manifiesto válido");
assert_eq!(template.layout, TemplateLayout::SplitPlayer);
template.validate().expect("Retrato debe validar");
let ficha = template.region("ficha").expect("falta ficha");
let logo = template.region("logo").expect("falta logo");
assert!(ficha.x + ficha.w <= logo.x, "el header no debe invadir el logo");
```

- [ ] **Step 4: Correr las pruebas**

Run: `cargo test -p kumbia-render templates::tests && cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml el_catalogo_lleva_la_familia_correcta_por_plantilla`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add templates/DISCOGRAFIA_RETRATO/manifest.json crates/kumbia-render/src/templates.rs crates/kumbia-render/src/skin.rs apps/desktop/src-tauri/src/lib.rs
git commit -m "feat(discografia): manifiesto y catálogo de Retrato"
```

---

### Task 3: Composición split, tablero y portada a sangre

**Files:**
- Modify: `crates/kumbia-render/src/renderer/mod.rs`
- Test: mismo archivo, módulo `tests`

**Interfaces:**
- Consumes: `Template.layout`, `TemplateLayout`.
- Produces: `Renderer.layout`, `Renderer::build_split_board(&self, artwork: Option<&[u8]>) -> Raster`.

- [ ] **Step 1: Escribir la prueba del tablero y del recorte de letra**

Agregar un helper de test:

```rust
fn retrato(meta: &Meta) -> Renderer {
    let raw = include_str!("../../../../templates/DISCOGRAFIA_RETRATO/manifest.json");
    let template: Template = serde_json::from_str(raw).expect("manifiesto Retrato");
    let skin = Skin::embedded_for("DISCOGRAFIA_RETRATO");
    let doc = lrc::parse("[00:01.00] Uno\n[00:03.00] Dos\n");
    Renderer::new(
        skin.fonts(),
        RenderSpec::default(),
        &template,
        &doc,
        10_000,
        &skin,
    )
    .expect("compositor Retrato")
    .with_media(meta, None, None)
}

#[test]
fn el_retrato_usa_el_layout_split_player() {
    let renderer = retrato(&Meta::default());
    assert_eq!(renderer.layout, TemplateLayout::SplitPlayer);
}

#[test]
fn la_letra_del_retrato_no_invade_el_reproductor() {
    let mut renderer = retrato(&Meta::default());
    renderer.lyric.y = renderer.progress.y - 20.0;
    renderer.clamp_split_lyric();
    assert!(renderer.lyric.y + renderer.lyric.h <= renderer.progress.y);
}

#[test]
fn el_retrato_no_dibuja_el_marco_glossy() {
    let renderer = retrato(&Meta::default());
    assert!(renderer.glossy);
    assert_eq!(renderer.layout, TemplateLayout::SplitPlayer);
    assert!(!renderer.draws_glossy_frame());
}
```

- [ ] **Step 2: Correr las pruebas y ver que fallan**

Run: `cargo test -p kumbia-render retrato`
Expected: FAIL porque `layout`, `clamp_split_lyric` y el tablero no existen.

Nota de ajuste posterior: Retrato ignora `artwork_zoom`, el punto focal y el
`breathe` de la portada. Se cubre con
`el_retrato_ignora_zoom_y_encuadre_de_la_portada` y
`el_retrato_no_hace_breathe_de_portada`.

- [ ] **Step 3: Agregar el campo `layout` y pasar la prueba de layout**

- Agregar `use kumbia_core::TemplateLayout;`.
- Agregar `layout: TemplateLayout` al `Renderer`, inicializado con `template.layout`.
- Correr `cargo test -p kumbia-render el_retrato_usa_el_layout_split_player`.
- Expected: PASS.

- [ ] **Step 4: Implementar `clamp_split_lyric` y pasar la prueba de recorte**

- Agregar `fn clamp_split_lyric(&mut self)` que acote `self.lyric.y` entre
  `ficha.y + ficha.h + 1%` del alto y `progress.y - 1% - lyric.h`.
- En `with_media`, para `SplitPlayer`, llamar `clamp_split_lyric()` después de
  ajustar la letra.
- Correr `cargo test -p kumbia-render la_letra_del_retrato_no_invade_el_reproductor`.
- Expected: PASS.

- [ ] **Step 5: Implementar el tablero split y la portada sin marco**

- Agregar `fn draws_glossy_frame(&self) -> bool` y usarlo en `draw_media` para
  saltar sombra/borde cuando `layout == SplitPlayer`.
- Implementar `build_split_board(artwork)`:
  - base `Raster` negro (#08080A);
  - panel derecho con degradado oscuro, resplandor radial del acento de la
    portada (`dominant_palette`/`accent_colors` o `glossy_accent`);
  - línea vertical sutil en `x = 0.5`, línea sobre el reproductor en
    `self.progress.y - 0.012*h`, línea bajo el header en `0.29*h`;
  - la portada real se sigue dibujando con `draw_media`.
- En `with_media`, para `SplitPlayer`, asignar `self.board =
  self.build_split_board(artwork)` y dejar los caminos `Gradient`, `Editorial`
  y `glossy` existentes para `Classic`.
- Correr `cargo test -p kumbia-render el_retrato_no_dibuja_el_marco_glossy`.
- Expected: PASS.

- [ ] **Step 6: Agregar la rama split a `compose`**

- En `compose`, si `layout == SplitPlayer`, dibujar solo la letra por ahora;
  no dibujar la cabecera ni la barra glossy clásicas.
- Correr `cargo test -p kumbia-render`.
- Expected: PASS.

- [ ] **Step 7: Commit**

```bash
git add crates/kumbia-render/src/renderer/mod.rs
git commit -m "feat(retrato): tablero split y portada a sangre"
```

---

### Task 4: Header de Retrato y reparto de datos

**Files:**
- Modify: `crates/kumbia-render/src/renderer/mod.rs`
- Test: mismo archivo, módulo `tests`

**Interfaces:**
- Produces: `SplitHeader`, `SplitHeaderSpec`, `SplitMetaPart`, `Renderer::split_header_spec`, `Renderer::build_split_header`, `Renderer::draw_split_header`.

- [ ] **Step 1: Escribir las pruebas del reparto de datos**

```rust
#[test]
fn el_retrato_pone_el_album_en_el_titulo_y_la_cancion_en_el_reproductor() {
    let meta = Meta {
        title: Some("canción en minúscula".into()),
        artist: Some("Grupo Celeste".into()),
        album: Some("Álbum exacto".into()),
        label: Some("Infopesa".into()),
        year: Some(1982),
        ..Meta::default()
    };
    let renderer = retrato(&meta);
    let spec = renderer.split_header_spec(&meta);
    assert_eq!(spec.title.as_deref(), Some("Álbum exacto"));
    assert_eq!(spec.now_playing.as_deref(), Some("canción en minúscula"));
    assert_eq!(
        spec.meta,
        vec![
            (SplitMetaPart::Artist, "Grupo Celeste".into()),
            (SplitMetaPart::Year, "1982".into()),
            (SplitMetaPart::Label, "Infopesa".into()),
        ]
    );
}

#[test]
fn sin_album_el_titulo_es_la_cancion_y_el_reproductor_no_la_repite() {
    let meta = Meta {
        title: Some("Solo canción".into()),
        artist: Some("Grupo".into()),
        ..Meta::default()
    };
    let renderer = retrato(&meta);
    let spec = renderer.split_header_spec(&meta);
    assert_eq!(spec.title.as_deref(), Some("Solo canción"));
    assert_eq!(spec.now_playing, None);
}

#[test]
fn ficha_oculta_deja_la_cancion_en_el_reproductor() {
    let meta = Meta {
        title: Some("Solo canción".into()),
        album: Some("Álbum".into()),
        ..Meta::default()
    };
    let mut renderer = retrato(&meta);
    renderer.ficha_level = FichaLevel::Hidden;
    let spec = renderer.split_header_spec(&meta);
    assert_eq!(spec.title, None);
    assert!(spec.meta.is_empty());
    assert_eq!(spec.now_playing.as_deref(), Some("Solo canción"));
}

#[test]
fn ficha_minimal_muestra_solo_el_titulo() {
    let meta = Meta {
        title: Some("Canción".into()),
        artist: Some("Grupo".into()),
        album: Some("Álbum".into()),
        ..Meta::default()
    };
    let mut renderer = retrato(&meta);
    renderer.ficha_level = FichaLevel::Minimal;
    let spec = renderer.split_header_spec(&meta);
    assert!(spec.meta.is_empty());
    assert_eq!(spec.title.as_deref(), Some("Álbum"));
    assert_eq!(spec.now_playing.as_deref(), Some("Canción"));
}

#[test]
fn el_retrato_omite_metadatos_vacios_sin_dejar_separadores() {
    let meta = Meta {
        title: Some("Canción".into()),
        artist: Some("Grupo".into()),
        album: Some("Álbum".into()),
        ..Meta::default()
    };
    let renderer = retrato(&meta);
    let spec = renderer.split_header_spec(&meta);
    assert_eq!(spec.meta, vec![(SplitMetaPart::Artist, "Grupo".into())]);
}
```

- [ ] **Step 2: Correr las pruebas y ver que fallan**

Run: `cargo test -p kumbia-render split_header`
Expected: FAIL porque los tipos y métodos no existen.

- [ ] **Step 3: Definir los tipos y `split_header_spec`**

Definir:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SplitMetaPart {
    Artist,
    Year,
    Label,
}

#[derive(Debug, PartialEq, Eq)]
struct SplitHeaderSpec {
    meta: Vec<(SplitMetaPart, String)>,
    title: Option<String>,
    now_playing: Option<String>,
}

struct SplitHeader {
    meta: Vec<(Arc<Raster>, f32, f32)>,
    title: Option<Arc<Raster>>,
    now_playing: Option<Arc<Raster>>,
}
```

`split_header_spec`:
- partes: artista si existe, año si existe, sello (`label` o `catalog`) si existe;
- si `ficha_level == Minimal`, `meta` vacío;
- si `ficha_level == Hidden`, `meta` vacío y `title = None`;
- `title = album` si hay álbum; si no, `title`;
- `now_playing = title` si la ficha está oculta o si hay álbum; si no, `None`.

Correr `cargo test -p kumbia-render`.
Expected: PASS.

- [ ] **Step 4: Construir los rasters del header**

- Agregar `split_header: Option<SplitHeader>` al `Renderer`.
- `build_split_header(meta)`:
  - construir cada parte con `editorial_text_art` y su escala:
    - artista → `editorial.artist_scale`;
    - año → `editorial.meta_scales[2]`;
    - sello → `editorial.meta_scales[1]`;
  - separar las partes con `"/"` y un aire de `0.35 * tamaño_base`; no dibujar
    slash antes de la primera ni después de la última;
  - título grande con `build_split_title`: dos líneas como máximo, peso 700,
    color `#F2F2F2`, escala `editorial.meta_scales[0]`;
  - canción del reproductor con `editorial_text_art` y
    `editorial.title_scale`, color `#E8E8E8`;
  - usar `self.ficha_region` directamente: `with_meta_offset` ya la desplazó;
    no volver a aplicar `meta_rect` (evita mover el header dos veces);
  - si la ficha es `Hidden`, devolver `Some` únicamente si hay `now_playing`.
- En `with_media`, para `SplitPlayer`, asignar `self.split_header =
  self.build_split_header(meta)`.
- Correr `cargo test -p kumbia-render`.
- Expected: PASS.

- [ ] **Step 5: Dibujar el header en `compose`**

- Implementar `draw_split_header` y llamarlo antes de la letra en la rama
  `SplitPlayer`.
- Correr `cargo test -p kumbia-render`.
- Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/kumbia-render/src/renderer/mod.rs
git commit -m "feat(retrato): cabecera editorial con álbum y metadatos"
```

---

### Task 5: Reproductor de Retrato con onda y controles

**Files:**
- Modify: `crates/kumbia-render/src/renderer/mod.rs`
- Test: mismo archivo, módulo `tests`

**Interfaces:**
- Consumes: `SplitHeader.now_playing`, `Renderer.waveform`, `Renderer.progress`, `cached_icon`, `editorial_text_art`.
- Produces: `Renderer::draw_split_player(t_ms: i64)`.

- [ ] **Step 1: Escribir la prueba de composición con y sin onda**

```rust
#[test]
fn el_reproductor_retrato_compone_con_y_sin_onda() {
    let meta = Meta {
        title: Some("Canción".into()),
        album: Some("Álbum".into()),
        ..Meta::default()
    };
    for waveform in [vec![], vec![0.2, 0.8, 0.4, 0.9, 0.3, 0.7]] {
        let mut renderer = retrato(&meta).with_waveform(waveform);
        let canvas = renderer.compose(2_000);
        assert!(canvas.ink_bbox().is_some());
    }
}
```

- [ ] **Step 2: Correr la prueba y ver que falla**

Run: `cargo test -p kumbia-render el_reproductor_retrato_compone_con_y_sin_onda`
Expected: FAIL porque `draw_split_player` no existe o el frame no compone.

- [ ] **Step 3: Dibujar canción actual y tiempos**

- Implementar `draw_split_player(t_ms)` dentro de `self.progress`:
  - canción actual: `self.split_header.as_ref().and_then(|h| h.now_playing.clone())`,
    arriba a la izquierda, color `#E8E8E8`;
  - tiempos: `format!("{} / {}", clock(t_ms.max(0)), clock(self.duration_ms))`,
    alineados a la derecha, tamaño base × `editorial.timeline_scale`, color
    `#C8C8C8`;
  - sin caja y sin fondo propio.
- Llamar `draw_split_player` desde la rama `SplitPlayer` de `compose`,
  después de la letra.
- Correr `cargo test -p kumbia-render el_reproductor_retrato_compone_con_y_sin_onda`.
- Expected: PASS.

- [ ] **Step 4: Dibujar la onda**

- Barras desde `self.waveform`; parte reproducida en `glossy_accent`, resto en
  `#3A3A3A`; playhead de 2 px en el acento.
- Si la onda está vacía, una línea fina.
- Correr `cargo test -p kumbia-render el_reproductor_retrato_compone_con_y_sin_onda`.
- Expected: PASS.

- [ ] **Step 5: Dibujar controles y volumen**

- `prev`, `pause`, `next` con `cached_icon`, tamaño `0.11 * progress.h`, color
  `#F2F2F2`.
- Icono `speaker` a la derecha.
- Correr `cargo test -p kumbia-render`.
- Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add crates/kumbia-render/src/renderer/mod.rs
git commit -m "feat(retrato): reproductor con onda, tiempos y controles"
```

---

### Task 6: Integración, los tres modos de letra y verificación visual

**Files:**
- Modify: `crates/kumbia-render/src/renderer/mod.rs` (tests)
- Modify: `docs/superpowers/specs/2026-12-05-discografia-retrato-design.md` solo si la implementación descubre un ajuste que contradiga el spec.
- Test: mismo módulo de tests y `./scripts/check.ps1`

**Interfaces:**
- Consumes: todo lo anterior.
- Produces: plantilla verificada en preview y export.

- [ ] **Step 1: Escribir la prueba de los tres modos y de las plantillas clásicas**

```rust
#[test]
fn el_retrato_compone_los_tres_modos_de_letra() {
    // Compone en t=4 s (activa «Dos», anterior «Uno»).
    // Muestrea la región de letra y suma la luminancia de sus píxeles.
    // Afirma que cada modo deja tinta y que el modo 3 suma más que el modo 1.
}

#[test]
fn las_plantillas_clasicas_siguen_en_classic() {
    for id in ["DISCOGRAFIA_H", "DISCOGRAFIA_V"] {
        let template = crate::embedded_template(id).expect("plantilla clásica");
        assert_eq!(template.layout, TemplateLayout::Classic);
    }
}
```

- [ ] **Step 2: Correr la suite completa**

Run: `./scripts/check.ps1`
Expected: `Todo verde.`

- [ ] **Step 3: Generar previews con dos portadas**

```powershell
cargo run --release -q -p kumbia-cli -- preview "fixtures/003 - A1 - Recuerdos.mp3" --template templates/DISCOGRAFIA_RETRATO/manifest.json --font inter --t 26 --width 1920 --out out/disco-retrato.png
cargo run --release -q -p kumbia-cli -- preview "fixtures/03 Perdón amor.mp3" --template templates/DISCOGRAFIA_RETRATO/manifest.json --font inter --t 26 --width 1920 --out out/disco-retrato-otro.png
```

Revisar a ojo:
- portada a sangre, sin marco ni sombra;
- header sin invadir el logo;
- letra sin viñetas ni divisores y sin pisar el reproductor;
- onda y controles en el panel derecho;
- fondo oscuro y resplandor derivado de cada portada.

- [ ] **Step 4: Exportar y extraer un fotograma**

```powershell
cargo run --release -q -p kumbia-cli -- render "fixtures/003 - A1 - Recuerdos.mp3" --from 26 --seconds 2 --fps 30 --width 1280 --template templates/DISCOGRAFIA_RETRATO/manifest.json --out out/disco-retrato.mp4
ffmpeg -y -loglevel error -ss 1 -i out/disco-retrato.mp4 -frames:v 1 out/disco-retrato-frame.png
```

Revisar `out/disco-retrato-frame.png` y confirmar que coincide con el preview.

- [ ] **Step 5: Commit y push**

```bash
git add crates/kumbia-render/src/renderer/mod.rs docs/superpowers/specs/2026-12-05-discografia-retrato-design.md
git commit -m "test(retrato): tres modos de letra y verificación visual"
git push origin main
```

---

### Ajuste posterior: contener portada y degradado del panel

- Nuevo parámetro `artwork_fit` (`cover`/`contain`) en el manifiesto de Retrato,
  selector «Ajuste de portada» en la sección Imagen y `ArtworkFit` en el
  renderer. `contain` usa la escala menor y centra la imagen; `cover` mantiene
  el encuadre base.
- Retrato ignora `artwork_zoom`, el punto focal y el `breathe`; el encuadre
  manual no se muestra.
- `panel_gradient: true` y los parámetros `backdrop_palette`, `backdrop_color`,
  `backdrop_glow`, `backdrop_intensity` y `backdrop_direction` se copian del
  manifiesto de Gradiente Horizontal.
- `build_split_board` usa `GradientStyle`/`gradient_colors`: el panel derecho
  deja de ser negro plano y el izquierdo usa un tinte oscuro derivado del
  degradado para las franjas de `contain`.
- Pruebas: `la_portada_contiene_la_imagen_sin_recortarla`,
  `el_panel_derecho_usa_el_degradado_configurable`,
  `retrato_lee_el_ajuste_de_portada_y_su_degradado`.
- Verificación visual con `contain` + paleta violeta y con `cover` + paleta
  automática; `./scripts/check.ps1` verde.

---

### Ajuste posterior: metadatos y espacio para la letra

- La cabecera visible ahora muestra primero el **nombre de la canción** (un
  poco más grande), y debajo `grupo / álbum / año / sello`. El álbum se omite
  si repite exactamente el nombre de la canción.
- El reproductor ya no repite la canción cuando la cabecera está visible; solo
  la muestra con ficha `hidden`.
- `SplitMetaPart` incorpora `Album`; `editorial_title_scale` pasa a controlar
  el título de la canción y `editorial_meta_h_album` el álbum de la línea.
- La ficha baja a `h = 0.14` y la letra sube a `y = 0.225`, `h = 0.515`; el
  divisor del tablero sigue el borde inferior de la ficha. El límite superior
  de `clamp_split_lyric` queda en la ficha, dando más espacio hacia arriba.
- Pruebas actualizadas: `el_retrato_pone_la_cancion_primero_y_los_metadatos_despues`,
  `ficha_minimal_muestra_solo_el_titulo`, `album_igual_al_titulo_no_repite_la_cancion`
  y la verificación visual en un instante activo de la letra.
