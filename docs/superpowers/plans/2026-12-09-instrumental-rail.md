# Raíl Instrumental Universal Implementation Plan

> **Revisión 2 (2026-12-09):** la capa visual se reemplazó por un ecualizador
> vivo. Las tareas de tiempo, estilo por familia, integración y pruebas siguen
> vigentes; donde el plan diga `draw_rail`/`RailSpec`/`RailColors`, el código
> actual usa `draw_equalizer`/`EqualizerSpec`/`EqualizerColors`.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Reemplazar la nota estática por un raíl de tiempo universal que represente cada pasaje instrumental durante todo su intervalo, en las 14 plantillas.

**Architecture:** La máquina de estados entrega un estado `Instrumental` con `since_ms`/`until_ms`. El renderer dibuja un componente vectorial propio, con una variante por familia, sin depender de `note.svg` ni del flag `note`. El preview y el export comparten el mismo `compose`.

**Tech Stack:** Rust, `kumbia-core` (timeline), `kumbia-render` (tiny-skia/resvg vía `kumbia-paint`), pruebas de workspace y frontend.

**Spec:** `docs/superpowers/specs/2026-12-09-instrumental-rail-design.md`

## Global Constraints

- Todas las plantillas de todas las familias deben mostrar el raíl, en horizontal y vertical.
- No se implementa un `match` por `template.id`; solo variantes por familia (`InstrumentalStyle`).
- No se inventan timestamps. Sin siguiente verso, el raíl es indeterminado.
- `Template.note` y `Skin.note_svg` dejan de ser requisito de visibilidad; el `note.svg` puede quedar como adorno opcional.
- El cierre (`outro`) tiene prioridad sobre cualquier raíl.
- El hueco entre el fin efectivo del verso y la marca `♪` pertenece al mismo pasaje.
- Marcas `♪` consecutivas son un solo pasaje; `until` salta marcas y busca la próxima `CueKind::Lyric`.
- En layouts de 3 líneas no se dibuja la línea anterior durante el raíl.
- No se modifica el editor de timestamps ni se escriben tags de audio.
- Renderizar con `--release` para mirar fotogramas reales.
- Cierre: `./scripts/check.ps1` verde y `git push origin main`.

## Review Focus

- Interludio que cruza los últimos `OUTRO_MS`: debe ganar el cierre, no quedar atrapado en `Instrumental`.
- Hueco de ~500 ms antes de una marca `♪`: debe ser parte del pasaje y no mostrar la línea siguiente.
- Marcas consecutivas: un solo raíl continuo, sin reinicio.
- Marca sin siguiente verso: raíl indeterminado, sin división por cero ni relleno inventado.
- Editorial y Discografía con `note = false` y `note_svg = None`: deben mostrar el raíl igual.

---

### Task 1: Contrato de tiempo del interludio

**Files:**
- Modify: `crates/kumbia-core/src/timeline.rs`
- Test: `crates/kumbia-core/src/timeline.rs` (módulo `tests` existente)

**Interfaces:**
- Consumes: `Cue`, `CueKind`, `LyricDoc`, `cue_end_ms`, `note_threshold_ms`, `OUTRO_MS`.
- Produces:
  - `Display::Instrumental { since_ms: i64, until_ms: Option<i64> }`
  - `Display::Gap { since_ms: i64, until_ms: i64, show_rail: bool }`
  - `Display::shows_rail(&self) -> bool`
  - `display_at(doc: &LyricDoc, duration_ms: i64, t_ms: i64) -> Display`

- [ ] **Step 1: Write the failing tests**

Añadir al módulo de pruebas, junto a las pruebas de huecos:

```rust
#[test]
fn la_marca_instrumental_produce_el_estado_instrumental() {
    let d = lrc::parse("[00:10.00] Uno\n[00:14.00] ♪\n[00:26.00] Dos\n");
    match display_at(&d, 60_000, 15_000) {
        Display::Instrumental { since_ms, until_ms } => {
            assert_eq!(since_ms, 13_500);
            assert_eq!(until_ms, Some(26_000));
        }
        other => panic!("esperaba instrumental, llegó {other:?}"),
    }
}

#[test]
fn el_hueco_previo_a_la_marca_pertenece_al_interludio() {
    let d = lrc::parse("[00:10.00] Uno\n[00:14.00] ♪\n[00:26.00] Dos\n");
    match display_at(&d, 60_000, 13_700) {
        Display::Instrumental { since_ms, until_ms } => {
            assert_eq!(since_ms, 13_500);
            assert_eq!(until_ms, Some(26_000));
        }
        other => panic!("esperaba instrumental, llegó {other:?}"),
    }
}

#[test]
fn una_marca_corta_se_muestra_igual() {
    let d = lrc::parse("[00:10.00] Uno\n[00:14.00] ♪\n[00:19.00] Dos\n");
    assert!(matches!(
        display_at(&d, 60_000, 16_000),
        Display::Instrumental { until_ms: Some(19_000), .. }
    ));
}

#[test]
fn dos_marcas_consecutivas_forman_un_solo_pasaje() {
    let d = lrc::parse(
        "[00:10.00] Uno\n[00:14.00] ♪\n[00:18.00] ♪\n[00:24.00] Dos\n",
    );
    match display_at(&d, 60_000, 19_000) {
        Display::Instrumental { since_ms, until_ms } => {
            assert_eq!(since_ms, 13_500);
            assert_eq!(until_ms, Some(24_000));
        }
        other => panic!("esperaba instrumental, llegó {other:?}"),
    }
}

#[test]
fn la_marca_sin_siguiente_verso_es_indeterminada() {
    let d = lrc::parse("[00:10.00] Uno\n[00:20.00] ♪\n");
    match display_at(&d, 60_000, 25_000) {
        Display::Instrumental { since_ms, until_ms } => {
            assert_eq!(since_ms, 19_500);
            assert_eq!(until_ms, None);
        }
        other => panic!("esperaba instrumental, llegó {other:?}"),
    }
}

#[test]
fn el_outro_gana_sobre_el_interludio() {
    let d = lrc::parse("[00:10.00] Uno\n[00:20.00] ♪\n");
    assert!(matches!(
        display_at(&d, 60_000, 55_000),
        Display::Tail { outro: true, .. }
    ));
}

#[test]
fn la_intro_con_marca_empieza_en_la_marca() {
    let d = lrc::parse("[00:05.00] ♪\n[00:12.00] Uno\n");
    assert!(!display_at(&d, 60_000, 2_000).shows_rail());
    assert!(matches!(
        display_at(&d, 60_000, 6_000),
        Display::Instrumental { since_ms: 5_000, until_ms: Some(12_000) }
    ));
}
```

Actualizar las pruebas existentes que usan `show_note` por `show_rail`, y las que esperaban `Gap` para una marca instrumental por `Instrumental`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p kumbia-core timeline::tests -- --nocapture`
Expected: FAIL: no existe `Display::Instrumental` ni `show_rail`.

- [ ] **Step 3: Implement the display contract**

En `timeline.rs`:

```rust
pub enum Display {
    Idle,
    Active(Cue),
    Instrumental {
        since_ms: i64,
        until_ms: Option<i64>,
    },
    Gap {
        since_ms: i64,
        until_ms: i64,
        show_rail: bool,
    },
    Tail {
        since_ms: i64,
        outro: bool,
    },
}

impl Display {
    pub fn shows_rail(&self) -> bool {
        match self {
            Self::Instrumental { .. } => true,
            Self::Gap { show_rail, .. } => *show_rail,
            Self::Tail { outro, .. } => !*outro,
            _ => false,
        }
    }
}
```

Añadir helpers privados:

```rust
fn next_lyric_start(cues: &[&Cue], from: usize) -> Option<i64>;
fn instrumental_run_start(cues: &[&Cue], index: usize) -> usize;
fn previous_lyric_end(doc: &LyricDoc, cues: &[&Cue], run_start: usize) -> Option<i64>;
```

Algoritmo de `display_at`:

1. Si no hay cues sincronizados, `Idle`.
2. Si `duration_ms > OUTRO_MS` y `t_ms >= duration_ms - OUTRO_MS`, el cierre gana sobre un `Gap` o `Instrumental`, pero nunca sobre un verso `Active`: en ese caso se devuelve `Tail { outro: true }`; si hay un verso activo, se respeta completo.
3. Hallar el cue activo con anticipación. Si no hay, devolver el `Gap` inicial con `show_rail: false`.
4. Si el cue activo es `Instrumental`, o si el siguiente cue es `Instrumental` y `t_ms >= cue_end_ms`:
   - Encontrar el inicio del tramo consecutivo de marcas.
   - `since = previous_lyric_end(...).unwrap_or(start de la primera marca)`, acotado a no superar el inicio del tramo.
   - `until = next_lyric_start(...)` saltando marcas.
   - Devolver `Instrumental`.
5. Si el cue activo es una letra y `t < cue_end`, `Active`.
6. Si no hay siguiente cue, `Tail { since_ms: cue_end, outro: false }`.
7. Si el siguiente cue es una letra, `Gap` con `show_rail = next_start - cue_end >= note_threshold_ms`.
8. Una marca `♪` nunca se devuelve como `Active`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p kumbia-core timeline::tests -- --nocapture`
Expected: PASS, incluidas las pruebas existentes actualizadas.

- [ ] **Step 5: Commit**

```bash
git add crates/kumbia-core/src/timeline.rs
git commit -m "feat(timeline): estado instrumental con intervalo y cierre prioritario"
```

---

### Task 2: Estilo instrumental por familia

**Files:**
- Modify: `crates/kumbia-render/src/renderer/style.rs`
- Modify: `crates/kumbia-render/src/renderer/mod.rs`
- Test: `crates/kumbia-render/src/renderer/mod.rs` (módulo `tests`)

**Interfaces:**
- Consumes: `kumbia_core::Template`, `BackdropMode`.
- Produces:
  - `pub enum InstrumentalStyle { Chicha, Cinematic, Editorial, Glossy }`
  - `InstrumentalStyle::for_template(template: &Template) -> InstrumentalStyle`
  - `Renderer.instrumental_style: InstrumentalStyle` (campo privado, seteado en `Renderer::new`)

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn el_estilo_instrumental_se_resuelve_por_familia() {
    let cases = [
        ("T1", InstrumentalStyle::Chicha),
        ("LYRICS_H_DER", InstrumentalStyle::Cinematic),
        ("EDITORIAL_H", InstrumentalStyle::Editorial),
        ("DISCOGRAFIA_H", InstrumentalStyle::Glossy),
    ];
    for (id, expected) in cases {
        let template = crate::embedded_template(id).expect(id);
        assert_eq!(InstrumentalStyle::for_template(&template), expected, "{id}");
    }
}

#[test]
fn todas_las_plantillas_resuelven_un_estilo_instrumental() {
    for item in crate::template_catalog() {
        let template = crate::embedded_template(&item.id).expect(&item.id);
        let _ = InstrumentalStyle::for_template(&template);
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p kumbia-render el_estilo_instrumental -- --nocapture`
Expected: FAIL: no existe `InstrumentalStyle`.

- [ ] **Step 3: Implement the enum and resolution**

En `style.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstrumentalStyle {
    Chicha,
    Cinematic,
    Editorial,
    Glossy,
}

impl InstrumentalStyle {
    pub fn for_template(template: &kumbia_core::Template) -> Self {
        match template.family.as_str() {
            "lyrics" => Self::Cinematic,
            "editorial" => Self::Editorial,
            "discografia" => Self::Glossy,
            _ if template.glossy => Self::Glossy,
            _ if template.backdrop == kumbia_core::BackdropMode::Editorial => Self::Editorial,
            _ => Self::Chicha,
        }
    }
}
```

En `Renderer::new`, setear `instrumental_style: InstrumentalStyle::for_template(&template)`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p kumbia-render el_estilo_instrumental todas_las_plantillas_resuelven -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/kumbia-render/src/renderer/style.rs crates/kumbia-render/src/renderer/mod.rs
git commit -m "feat(render): estilo instrumental por familia"
```

---

### Task 3: Módulo de dibujo del raíl

**Files:**
- Create: `crates/kumbia-render/src/renderer/instrumental.rs`
- Modify: `crates/kumbia-render/src/renderer/mod.rs` (declarar `mod instrumental;`)
- Test: `crates/kumbia-render/src/renderer/instrumental.rs` (módulo `tests`)

**Interfaces:**
- Consumes: `InstrumentalStyle`, `Pixels`, `Raster`, `Fonts`, `LyricFont`, `kumbia_paint::rasterize`.
- Produces:
  - `pub(super) struct RailColors { track: [u8;4], fill: [u8;4], glow: [u8;4], ink: [u8;4] }`
  - `pub(super) struct RailSpec<'a> { style, region, elapsed_ms, total_ms, bpm, label }`
  - `pub(super) fn draw_rail(canvas: &mut Raster, spec: &RailSpec<'_>, colors: &RailColors)`
  - `pub(super) fn rail_progress_width(progress: f32, width: f32) -> f32`
  - `pub(super) fn rail_marker_x(total_ms: Option<i64>, elapsed_ms: i64, width: f32) -> f32`
  - `pub(super) fn render_rail_label(fonts: &Fonts, font: &LyricFont, size: f32, color: &str, text: &str) -> Option<Raster>`

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn el_ancho_del_relleno_sigue_el_progreso() {
    assert_eq!(rail_progress_width(0.0, 100.0), 0.0);
    assert_eq!(rail_progress_width(0.5, 100.0), 50.0);
    assert_eq!(rail_progress_width(1.0, 100.0), 100.0);
    assert_eq!(rail_progress_width(2.0, 100.0), 100.0);
}

#[test]
fn el_marcador_indeterminado_no_inventa_progreso() {
    assert_eq!(rail_marker_x(None, 1_000, 100.0), 50.0);
    assert_eq!(rail_marker_x(Some(10_000), 2_500, 100.0), 25.0);
}

#[test]
fn el_rail_dibuja_en_las_cuatro_variantes() {
    for style in [
        InstrumentalStyle::Chicha,
        InstrumentalStyle::Cinematic,
        InstrumentalStyle::Editorial,
        InstrumentalStyle::Glossy,
    ] {
        let mut canvas = Raster::new(400, 120);
        let spec = RailSpec {
            style,
            region: Pixels { x: 0.0, y: 0.0, w: 400.0, h: 120.0 },
            elapsed_ms: 2_000,
            total_ms: Some(10_000),
            bpm: Some(100),
            label: None,
        };
        draw_rail(&mut canvas, &spec, &RailColors::default());
        assert!(canvas.ink_bbox().is_some(), "la variante {style:?} no dibujó");
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p kumbia-render instrumental::tests -- --nocapture`
Expected: FAIL: no existe el módulo.

- [ ] **Step 3: Implement the module**

`draw_rail` debe:

- Calcular `progress` con `total_ms`: `((elapsed as f32) / (total as f32)).clamp(0,1)`. Si `total < 600`, `progress = 1.0` y sin fade de entrada.
- `marker_x = rail_marker_x(total_ms, elapsed_ms, width)`.
- Elegir grosor, color de pista y relleno según `style`:
  - Chicha: track oscuro con contorno, relleno en `colors.fill`, glow opcional, altura mayor.
  - Cinematic: track fino, glow translúcido, relleno `colors.fill`.
  - Editorial: track fino, relleno `colors.fill`, sin glow.
  - Glossy: track blanco translúcido, relleno `colors.fill`, línea superior sutil.
- Los hex se convierten a `[u8;4]` con alfa 255 usando `super::color::parse_hex_color`; los tracks y glows usan alfa menor.
- Draw label above the rail using `spec.label`; if `None`, center the rail vertically.
- Entry/exit: `alpha = min(1, elapsed/250)` para total >= 600; salida `min(1, (total-elapsed)/200)`. Aplicar alpha a label, track, fill y marker.
- Si `total_ms.is_none()`, dibujar track completo y un marcador que respira en `marker_x` (sin relleno de progreso).
- `render_rail_label` rasteriza el texto y lo recorta con `ink_bbox`, igual que otros textos del renderer.

Añadir `Default for RailColors` con colores neutros para las pruebas.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p kumbia-render instrumental::tests -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/kumbia-render/src/renderer/instrumental.rs crates/kumbia-render/src/renderer/mod.rs
git commit -m "feat(render): módulo de dibujo del raíl instrumental"
```

---

### Task 4: Integración en `draw_lyrics`

**Files:**
- Modify: `crates/kumbia-render/src/renderer/mod.rs`
- Test: `crates/kumbia-render/src/renderer/mod.rs` (módulo `tests`)

**Interfaces:**
- Consumes: `Display::Instrumental`, `Display::Gap::show_rail`, `InstrumentalStyle`, `instrumental::{draw_rail, RailSpec, RailColors, render_rail_label}`.
- Produces:
  - `Renderer::draw_instrumental_rail(&mut self, t_ms: i64, since_ms: i64, until_ms: Option<i64>)`
  - `Renderer::instrumental_colors(&self) -> RailColors`
  - `Renderer::instrumental_label(&self) -> Option<(&'static str, &LyricFont, f32, String)>`

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn el_rail_se_dibuja_en_las_catorce_plantillas() {
    for item in crate::template_catalog() {
        let template = crate::embedded_template(&item.id).expect(&item.id);
        let skin = Skin::embedded_for(&item.id);
        let doc = lrc::parse("[00:10.00] Uno\n[00:14.00] ♪\n[00:26.00] Dos\n");
        let spec = if item.format == "vertical" {
            RenderSpec::vertical()
        } else {
            RenderSpec::default()
        };
        let mut r = Renderer::new(skin.fonts(), spec, &template, &doc, 60_000, &skin)
            .expect("compositor")
            .with_media(&meta_completa(), None, None);
        r.canvas.copy_from(&r.board);
        let before = r.canvas.data().to_vec();
        r.draw_instrumental_rail(15_000, 13_500, Some(26_000));
        assert_ne!(before, r.canvas.data(), "{} no dibujó el raíl", item.id);
    }
}

#[test]
fn editorial_y_discografia_dibujan_sin_nota_de_piel() {
    for id in ["EDITORIAL_H", "EDITORIAL_V", "DISCOGRAFIA_H", "DISCOGRAFIA_V"] {
        let template = crate::embedded_template(id).expect(id);
        let skin = Skin::embedded_for(id);
        assert!(skin.note_svg.is_none(), "{id} ya no debería necesitar note.svg");
        let doc = lrc::parse("[00:10.00] Uno\n[00:14.00] ♪\n[00:26.00] Dos\n");
        let mut r = Renderer::new(skin.fonts(), RenderSpec::default(), &template, &doc, 60_000, &skin)
            .expect("compositor")
            .with_media(&meta_completa(), None, None);
        r.canvas.copy_from(&r.board);
        let before = r.canvas.data().to_vec();
        r.draw_instrumental_rail(15_000, 13_500, Some(26_000));
        assert_ne!(before, r.canvas.data(), "{id} no dibujó el raíl");
    }
}

#[test]
fn el_interludio_no_dibuja_la_siguiente_linea() {
    let template = crate::embedded_template("T1").unwrap();
    let skin = Skin::embedded_for("T1");
    let doc = lrc::parse("[00:10.00] Uno\n[00:14.00] ♪\n[00:26.00] Dos\n");
    let mut r = Renderer::new(skin.fonts(), RenderSpec::default(), &template, &doc, 60_000, &skin)
        .expect("compositor")
        .with_media(&meta_completa(), None, None);
    r.canvas.copy_from(&r.board);
    r.draw_lyrics(
        Display::Instrumental { since_ms: 13_500, until_ms: Some(26_000) },
        15_000,
    );
    let only_rail = r.canvas.data().to_vec();
    r.canvas.copy_from(&r.board);
    r.draw_instrumental_rail(15_000, 13_500, Some(26_000));
    assert_eq!(only_rail, r.canvas.data());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p kumbia-render el_rail_se_dibuja_editorial_y_discografia_el_interludio_no -- --nocapture`
Expected: FAIL: no existe `draw_instrumental_rail` o el raíl no dibuja.

- [ ] **Step 3: Implement the renderer integration**

En `Renderer`:

- `draw_instrumental_rail` construye `RailColors` desde la familia:
  - Chicha: `look.palette.c` relleno, `look.palette.b` glow, `look.palette.ink` tinta.
  - Cinematic: `look.palette.c` relleno, `look.palette.b` glow, `#FFFFFF` tinta.
  - Editorial: `editorial.accent` relleno, `editorial.ink_on_background` tinta.
  - Glossy: `editorial.glossy_accent` relleno, `editorial.glossy_ink` tinta.
- `instrumental_label` devuelve:
  - Chicha: `"INTERLUDIO"`, `lyric_font`, tamaño `(lyric.h * 0.055).clamp(11, 30)`.
  - Resto: `"PASAJE INSTRUMENTAL"`, `ui_font` o `lyric_font`, mismo tamaño.
- Cachea la etiqueta en `self.cache` con clave `rail|{style:?}|{size}|{color}|{label}`.
- `draw_lyrics`:
  - `Display::Instrumental { since_ms, until_ms }` → `draw_instrumental_rail(t_ms, since_ms, until_ms)`.
  - `Display::Gap { show_rail: true, since_ms, until_ms }` → `draw_instrumental_rail(t_ms, since_ms, Some(until_ms))`.
  - `Display::Gap { show_rail: false, .. }` → conservar el comportamiento actual de prev/next.
  - `Display::Tail { outro: false, since_ms }` → `draw_instrumental_rail(t_ms, since_ms, None)`.
  - `Display::Tail { outro: true }` → `draw_outro`.
- No dibujar `draw_prev` ni `draw_next` en `Instrumental`, en `Gap { show_rail: true }` ni en `Tail` sin outro.
- No usar `self.note` para decidir el raíl; `self.note` queda solo para el cierre/ornamento.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p kumbia-render el_rail_se_dibuja editorial_y_discografia el_interludio_no -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/kumbia-render/src/renderer/mod.rs
git commit -m "feat(render): raíl instrumental en todas las plantillas"
```

---

### Task 5: Verificación visual y cierre

**Files:**
- No nuevos archivos versionados.
- Salida temporal: `out/` (ignorado o limpiado).

- [ ] **Step 1: Run the workspace checks**

Run: `./scripts/check.ps1`
Expected: `Todo verde.`

- [ ] **Step 2: Render real frames for visual review**

Añadir temporalmente una prueba `#[ignore]` que componga y guarde PNGs para:
- `T1` (chicha, horizontal)
- `LYRICS_H_DER` (cinemática, horizontal)
- `EDITORIAL_H` (editorial, horizontal)
- `DISCOGRAFIA_H` (glossy, horizontal)
- `T3` o `LYRICS_V` (vertical)

Usar un LRC `[00:10.00] Uno\n[00:14.00] ♪\n[00:26.00] Dos\n`, `compose(15_000)`, y comprobar visualmente:
- el raíl se ve y no tapa ficha/portada;
- el relleno está a ~1/12 del recorrido;
- el rótulo se lee;
- no aparece la línea siguiente;
- editorial y discografía no quedan en blanco.

Borrar la prueba temporal y los PNGs después de revisar. Renderizar con `--release`.

- [ ] **Step 3: Verify the full catalog and commit**

Run: `cargo test --workspace`
Expected: PASS.

```bash
git status --short
git add crates/kumbia-core/src/timeline.rs \
  crates/kumbia-render/src/renderer/style.rs \
  crates/kumbia-render/src/renderer/instrumental.rs \
  crates/kumbia-render/src/renderer/mod.rs \
  docs/superpowers/specs/2026-12-09-instrumental-rail-design.md \
  docs/superpowers/plans/2026-12-09-instrumental-rail.md
git commit -m "feat(instrumental): raíl de tiempo universal en todas las plantillas"
git push origin main
```
