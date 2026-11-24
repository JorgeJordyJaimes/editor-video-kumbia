//! Composición de un fotograma.
//!
//! El motor sabe tres cosas: dónde van las regiones, qué dice la máquina de
//! estados del tiempo y cuánto lleva sonando. Todo lo demás está precalculado:
//! el fondo se compone una vez y cada línea de letra se rasteriza una vez.
//!
//! Esta es la pieza que después alimenta tanto la previsualización como la
//! exportación, para que "lo que ves es lo que sale".

use std::collections::HashMap;
use std::sync::Arc;

use kumbia_core::timeline::{display_at, Display, OUTRO_MS};
use kumbia_core::{LyricDoc, Region, RenderSpec, Template};
use kumbia_paint::{rasterize, rasterize_scaled, Fonts, Raster};

use crate::RenderError;

/// Rectángulos ya resueltos a píxeles.
#[derive(Debug, Clone, Copy)]
struct Pixels {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Pixels {
    fn from_region(region: &Region, width: u32, height: u32) -> Self {
        let (x, y, w, h) = region.to_pixels(width, height);
        Self { x, y, w, h }
    }
}

/// Duración de la animación de entrada de una línea, en milisegundos.
pub const ENTRY_MS: i64 = 200;
/// Desplazamiento vertical de la animación de entrada, en píxeles.
const ENTRY_SHIFT: f32 = 12.0;

/// Paleta provisoria de la fase 1. La definitiva sale de `docs/estilo-chicha.md`
/// y de los assets, en el paso 4.
const BG: [u8; 4] = [0x14, 0x14, 0x14, 0xFF];
const BOARD: [u8; 4] = [0x1B, 0x1B, 0x1B, 0xFF];
const LIME: [u8; 4] = [0xC6, 0xF2, 0x4B, 0xFF];

/// Nombre que se dibuja en el cierre mientras no exista el logo definitivo.
const WORDMARK_PLACEHOLDER: &str = "KUMBIA SOUND";

/// Componedor de fotogramas de un proyecto.
pub struct Renderer<'a> {
    fonts: Fonts,
    spec: RenderSpec,
    doc: &'a LyricDoc,
    duration_ms: i64,
    bpm: Option<u32>,
    lyric: Pixels,
    progress: Pixels,
    /// Fondo ya compuesto: pizarra y marco.
    board: Raster,
    canvas: Raster,
    /// Caché de piezas rasterizadas, por clave.
    cache: HashMap<String, Arc<Raster>>,
    note: Option<Arc<Raster>>,
}

impl<'a> Renderer<'a> {
    /// Prepara un compositor para un proyecto.
    pub fn new(
        fonts: Fonts,
        spec: RenderSpec,
        template: &Template,
        doc: &'a LyricDoc,
        duration_ms: i64,
    ) -> Result<Self, RenderError> {
        template
            .validate()
            .map_err(|e| RenderError::InvalidTemplate(e.to_string()))?;

        let lyric = template
            .region("lyric")
            .ok_or_else(|| RenderError::InvalidTemplate("falta la región lyric".into()))?;
        let progress = template
            .region("progress")
            .ok_or_else(|| RenderError::InvalidTemplate("falta la región progress".into()))?;

        let lyric = Pixels::from_region(lyric, spec.width, spec.height);
        let progress = Pixels::from_region(progress, spec.width, spec.height);

        let mut renderer = Self {
            fonts,
            spec: spec.clone(),
            doc,
            duration_ms: duration_ms.max(1),
            bpm: None,
            lyric,
            progress,
            board: Raster::new(spec.width, spec.height),
            canvas: Raster::new(spec.width, spec.height),
            cache: HashMap::new(),
            note: None,
        };
        renderer.board = renderer.build_board();
        renderer.note = renderer.render_note().map(Arc::new);
        Ok(renderer)
    }

    /// Fija el BPM del tema, que gobierna el latido de la nota.
    pub fn with_bpm(mut self, bpm: Option<u32>) -> Self {
        self.bpm = bpm.filter(|b| (20..=300).contains(b));
        self
    }

    /// Compone el fotograma del instante `t_ms` y lo deja en el lienzo.
    pub fn compose(&mut self, t_ms: i64) -> &Raster {
        self.canvas.draw(&self.board, 0, 0, 1.0);

        let display = display_at(self.doc, self.duration_ms, t_ms);

        match display {
            Display::Idle => {}
            Display::Active(cue) => {
                let prev = self.previous_of(&cue);
                self.draw_prev(prev);
                let since = cue.start_ms.map(|s| t_ms - s).unwrap_or(ENTRY_MS);
                self.draw_active(&cue.text, since);
                if let Some(next) = self.doc.next_after_active(t_ms) {
                    let next = next.clone();
                    self.draw_next(&next.text);
                }
            }
            Display::Gap {
                since_ms,
                show_note,
                ..
            } => {
                let prev = self.doc.active_at(t_ms).cloned();
                self.draw_prev(prev);
                if show_note {
                    self.draw_note(t_ms - since_ms);
                }
            }
            Display::Tail { since_ms, outro } => {
                let prev = self.doc.active_at(t_ms).cloned();
                if outro {
                    let p = ((t_ms - (self.duration_ms - OUTRO_MS)) as f32 / 400.0).clamp(0.0, 1.0);
                    self.draw_prev_faded(prev, 1.0 - p);
                    self.draw_outro(t_ms);
                } else {
                    self.draw_prev(prev);
                    self.draw_note(t_ms - since_ms);
                }
            }
        }

        self.draw_progress(t_ms);
        &self.canvas
    }

    /// Avance de la barra de progreso, de 0 a 1.
    pub fn progress_at(&self, t_ms: i64) -> f32 {
        (t_ms as f32 / self.duration_ms as f32).clamp(0.0, 1.0)
    }

    // --- capas -----------------------------------------------------------------

    fn draw_progress(&mut self, t_ms: i64) {
        let p = self.progress_at(t_ms);
        let h = self.progress.h;
        self.canvas.fill_rect(
            self.progress.x,
            self.progress.y,
            self.progress.w,
            h,
            [0x2A, 0x2A, 0x2A, 0xFF],
        );
        self.canvas.fill_rect(
            self.progress.x,
            self.progress.y,
            self.progress.w * p,
            h,
            LIME,
        );
    }

    fn draw_active(&mut self, text: &str, since_ms: i64) {
        let p = (since_ms as f32 / ENTRY_MS as f32).clamp(0.0, 1.0);
        let offset = ((1.0 - p) * (1.0 - (1.0 - p)) * 4.0 * ENTRY_SHIFT) as i32;
        let lyric = self.lyric;
        let size = self.active_size();

        if let Some(art) = self.line_art(text, Variant::Active, size) {
            let x = (lyric.x + (lyric.w - art.width() as f32) / 2.0) as i32;
            let y = (lyric.y + lyric.h * 0.18) as i32 - offset;
            self.canvas.draw(&art, x, y, p);
        }
    }

    fn draw_next(&mut self, text: &str) {
        let lyric = self.lyric;
        let size = self.active_size() * 0.52;

        if let Some(art) = self.line_art(text, Variant::Next, size) {
            let x = (lyric.x + (lyric.w - art.width() as f32) / 2.0) as i32;
            let y = (lyric.y + lyric.h * 0.54) as i32;
            self.canvas.draw(&art, x, y, 0.45);
        }
    }

    fn draw_prev(&mut self, cue: Option<kumbia_core::Cue>) {
        self.draw_prev_faded(cue, 0.28);
    }

    fn draw_prev_faded(&mut self, cue: Option<kumbia_core::Cue>, opacity: f32) {
        let Some(cue) = cue else { return };
        if cue.text.is_empty() || opacity <= 0.0 {
            return;
        }
        let lyric = self.lyric;
        let size = self.active_size() * 0.40;

        if let Some(art) = self.line_art(&cue.text, Variant::Next, size) {
            let x = (lyric.x + (lyric.w - art.width() as f32) / 2.0) as i32;
            let y = (lyric.y + lyric.h * 0.02) as i32;
            self.canvas.draw(&art, x, y, opacity);
        }
    }

    /// Nota musical con latido al BPM.
    fn draw_note(&mut self, elapsed_ms: i64) {
        let Some(note) = self.note.clone() else {
            return;
        };

        let entry = (elapsed_ms as f32 / 300.0).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - entry).powi(2);

        // Período del pulso: un latido por negra.
        let period = 60_000.0 / self.bpm.unwrap_or(15) as f32; // 15 BPM ≈ 4 s
        let phase = (elapsed_ms as f32 % period) / period * std::f32::consts::TAU;
        let pulse = if entry >= 1.0 {
            0.06 * phase.sin().max(0.0)
        } else {
            0.0
        };

        let base = self.lyric.h * 0.42;
        let fit = base / note.height() as f32;
        let scale = fit * (0.85 + 0.15 * eased) * (1.0 + pulse);

        let cx = self.lyric.x + self.lyric.w / 2.0;
        let cy = self.lyric.y + self.lyric.h * 0.42;
        self.canvas.draw_centered(&note, cx, cy, scale, eased);
    }

    /// Cierre del canal: el wordmark entra mientras la nota se va.
    fn draw_outro(&mut self, t_ms: i64) {
        let since = t_ms - (self.duration_ms - OUTRO_MS);
        let p = (since as f32 / 400.0).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - p).powi(2);

        if let Some(note) = self.note.clone() {
            let base = self.lyric.h * 0.42;
            let fit = base / note.height() as f32;
            let scale = fit * (1.0 - 0.10 * eased);
            let cx = self.lyric.x + self.lyric.w / 2.0;
            let cy = self.lyric.y + self.lyric.h * 0.42;
            self.canvas.draw_centered(&note, cx, cy, scale, 1.0 - eased);
        }

        let size = self.active_size() * 0.85;
        if let Some(art) = self.line_art(WORDMARK_PLACEHOLDER, Variant::Active, size) {
            let cx = self.lyric.x + self.lyric.w / 2.0;
            let cy = self.lyric.y + self.lyric.h * 0.42;
            let scale = 0.92 + 0.08 * eased;
            self.canvas.draw_centered(&art, cx, cy, scale, eased);
        }
    }

    // --- preparación -----------------------------------------------------------

    /// Prepara el fondo: pizarra oscura y marco pintado.
    fn build_board(&self) -> Raster {
        let mut board = Raster::new(self.spec.width, self.spec.height);
        board.fill(BG);

        let (w, h) = (self.spec.width as f32, self.spec.height as f32);
        let mx = w * 0.06;
        let my = h * 0.08;
        board.fill_rect(mx, my, w - mx * 2.0, h - my * 2.0, BOARD);

        let t = 7.0;
        board.fill_rect(mx, my, w - mx * 2.0, t, LIME);
        board.fill_rect(mx, h - my - t, w - mx * 2.0, t, LIME);
        board.fill_rect(mx, my, t, h - my * 2.0, LIME);
        board.fill_rect(w - mx - t, my, t, h - my * 2.0, LIME);
        board
    }

    fn active_size(&self) -> f32 {
        self.spec.height as f32 * 0.115
    }

    /// Verso anterior al activo, para dejarlo de contexto arriba.
    fn previous_of(&self, cue: &kumbia_core::Cue) -> Option<kumbia_core::Cue> {
        let start = cue.start_ms?;
        self.doc.active_at(start - 1).cloned()
    }

    /// Rasteriza la nota una sola vez.
    fn render_note(&self) -> Option<Raster> {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="220" height="264">
  <g fill="#F4EFE2" stroke="#08211F" stroke-width="7" stroke-linejoin="round">
    <ellipse cx="60" cy="200" rx="48" ry="33" transform="rotate(-18 60 200)"/>
    <rect x="100" y="36" width="20" height="166" rx="6"/>
    <path d="M120 36 C 158 62, 178 96, 170 126 C 172 92, 150 66, 120 54 Z"/>
  </g>
</svg>"##;
        rasterize(&self.fonts, svg).ok()
    }

    fn line_art(&mut self, text: &str, variant: Variant, size: f32) -> Option<Arc<Raster>> {
        let key = format!(
            "{}|{}|{}",
            match variant {
                Variant::Active => "a",
                Variant::Next => "n",
            },
            size.round() as i32,
            text
        );
        if !self.cache.contains_key(&key) {
            let art = Arc::new(self.render_line(text, variant, size)?);
            self.cache.insert(key.clone(), art);
        }
        self.cache.get(&key).cloned()
    }

    fn render_line(&self, text: &str, variant: Variant, size: f32) -> Option<Raster> {
        let svg = line_svg(text, size, variant);
        let first = rasterize(&self.fonts, &svg).ok()?;
        let (_, _, w, _) = first.ink_bbox()?;

        let max_w = self.lyric.w;
        let scale = if w as f32 > max_w {
            max_w / w as f32
        } else {
            1.0
        };

        let full = if (scale - 1.0).abs() > f32::EPSILON {
            rasterize_scaled(&self.fonts, &svg, scale).ok()?
        } else {
            first
        };

        let (bx, by, bw, bh) = full.ink_bbox()?;
        full.crop(bx as i32, by as i32, bw, bh)
    }
}

/// Variante visual de una línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Variant {
    /// Línea activa: tratamiento completo.
    Active,
    /// Vecina: plana y atenuada.
    Next,
}

/// SVG de una línea de letra.
fn line_svg(text: &str, size: f32, variant: Variant) -> String {
    let text = escape_xml(text);
    let width = 4000.0;
    let height = size * 1.8;
    let baseline = size * 1.32;
    let center = width / 2.0;

    match variant {
        Variant::Active => format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#FFF6E5"/>
      <stop offset="38%" stop-color="#F5E663"/>
      <stop offset="70%" stop-color="#E8326E"/>
      <stop offset="100%" stop-color="#FF7A29"/>
    </linearGradient>
  </defs>
  <text x="{sx}" y="{sy}" text-anchor="middle" font-family="Arial Black, Impact, sans-serif"
        font-size="{size}" font-weight="900" letter-spacing="1" fill="#08211F">{text}</text>
  <text x="{x}" y="{y}" text-anchor="middle" font-family="Arial Black, Impact, sans-serif"
        font-size="{size}" font-weight="900" letter-spacing="1"
        fill="url(#g)" stroke="#08211F" stroke-width="{stroke}" stroke-linejoin="round"
        paint-order="stroke">{text}</text>
</svg>"##,
            sx = center + size * 0.08,
            sy = baseline + size * 0.08,
            x = center,
            y = baseline,
            stroke = size * 0.12,
            size = size,
            text = text,
            width = width,
            height = height,
        ),
        Variant::Next => format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
  <text x="{x}" y="{y}" text-anchor="middle" font-family="Arial, Helvetica, sans-serif"
        font-size="{size}" font-weight="700" fill="#D8D8D8">{text}</text>
</svg>"##,
            x = center,
            y = baseline,
            size = size,
            text = text,
            width = width,
            height = height,
        ),
    }
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use kumbia_core::lrc;

    fn template() -> Template {
        let raw = include_str!("../../../templates/T1/manifest.json");
        serde_json::from_str(raw).expect("el manifiesto T1 debe ser válido")
    }

    fn doc() -> LyricDoc {
        lrc::parse("[00:01.00] Primera línea\n[00:03.00] Segunda línea\n")
    }

    #[test]
    fn el_progreso_va_de_cero_a_uno() {
        let doc = doc();
        let mut r = Renderer::new(
            Fonts::system(),
            RenderSpec::default(),
            &template(),
            &doc,
            10_000,
        )
        .unwrap();
        assert_eq!(r.progress_at(0), 0.0);
        assert!((r.progress_at(5_000) - 0.5).abs() < 1e-6);
        assert_eq!(r.progress_at(20_000), 1.0);
        r.compose(-100);
        r.compose(99_999);
    }

    #[test]
    fn compone_con_y_sin_letra_activa() {
        let doc = doc();
        let mut r = Renderer::new(
            Fonts::system(),
            RenderSpec::default(),
            &template(),
            &doc,
            10_000,
        )
        .unwrap();

        let empty = r.compose(200).data().to_vec();
        let with_text = r.compose(2_000).data().to_vec();
        assert_eq!(empty.len(), with_text.len());
        assert_ne!(empty, with_text, "la línea debería cambiar el cuadro");
    }

    #[test]
    fn compone_hueco_y_cierre_sin_panico() {
        let doc =
            lrc::parse("[00:01.00] Uno\n[00:02.00] Dos\n[00:03.00] Tres\n[00:20.00] Cuatro\n");
        let mut r = Renderer::new(
            Fonts::system(),
            RenderSpec::default(),
            &template(),
            &doc,
            40_000,
        )
        .unwrap()
        .with_bpm(Some(104));

        // Hueco entre 3 s y 20 s.
        r.compose(10_000);
        // Cola: última línea en 20 s.
        r.compose(25_000);
        // Cierre: últimos 8 s.
        r.compose(36_000);
    }

    #[test]
    fn escapa_xml() {
        assert_eq!(escape_xml("A & B < C"), "A &amp; B &lt; C");
    }

    #[test]
    fn la_linea_larga_se_ajusta_al_ancho() {
        let doc = doc();
        let mut r = Renderer::new(
            Fonts::system(),
            RenderSpec::default(),
            &template(),
            &doc,
            10_000,
        )
        .unwrap();
        let art = r
            .line_art(
                "Cuando por la mañana se oye un lamento muy largo de verdad",
                Variant::Active,
                124.0,
            )
            .expect("debe rasterizar");
        assert!(art.width() as f32 <= r.lyric.w + 1.0);
    }
}
