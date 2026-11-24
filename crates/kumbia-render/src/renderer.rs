//! Composición de un fotograma.
//!
//! El motor sabe tres cosas: dónde van las regiones, qué verso está activo y
//! cuánto lleva sonando. Todo lo demás está precalculado: el fondo se compone una
//! vez y cada línea de letra se rasteriza una vez y se cachea.
//!
//! Esta es la pieza que después alimenta tanto la previsualización como la
//! exportación, para que "lo que ves es lo que sale".

use std::collections::HashMap;
use std::sync::Arc;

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

/// Componedor de fotogramas de un proyecto.
pub struct Renderer<'a> {
    fonts: Fonts,
    spec: RenderSpec,
    doc: &'a LyricDoc,
    duration_ms: i64,
    lyric: Pixels,
    progress: Pixels,
    /// Fondo ya compuesto: pizarra, marco y wordmark si lo hubiera.
    board: Raster,
    canvas: Raster,
    /// Caché de líneas rasterizadas, por texto y variante.
    lines: HashMap<String, Arc<Raster>>,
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
            lyric,
            progress,
            board: Raster::new(spec.width, spec.height),
            canvas: Raster::new(spec.width, spec.height),
            lines: HashMap::new(),
        };
        renderer.board = renderer.build_board();
        Ok(renderer)
    }

    /// Compone el fotograma del instante `t_ms` y lo deja en el lienzo.
    pub fn compose(&mut self, t_ms: i64) -> &Raster {
        self.canvas.draw(&self.board, 0, 0, 1.0);

        let active = self.doc.active_at(t_ms).cloned();
        let next = self.doc.next_after_active(t_ms).cloned();

        if let Some(cue) = &active {
            if !cue.text.is_empty() {
                let since = cue.start_ms.map(|s| t_ms - s).unwrap_or(ENTRY_MS);
                let p = (since as f32 / ENTRY_MS as f32).clamp(0.0, 1.0);
                let offset = ((1.0 - p) * (1.0 - (1.0 - p)) * 4.0 * ENTRY_SHIFT) as i32;
                let lyric = self.lyric;

                if let Some(art) = self.line_art(&cue.text, true) {
                    let x = (lyric.x + (lyric.w - art.width() as f32) / 2.0) as i32;
                    let y = (lyric.y + lyric.h * 0.18) as i32 - offset;
                    self.canvas.draw(&art, x, y, p);
                }
            }
        }

        if let Some(cue) = &next {
            if !cue.text.is_empty() {
                let size = self.active_size();
                let lyric = self.lyric;
                if let Some(art) = self.line_art_sized(&cue.text, false, size * 0.52) {
                    let x = (lyric.x + (lyric.w - art.width() as f32) / 2.0) as i32;
                    let y = (lyric.y + lyric.h * 0.18) as i32 + (size * 1.25) as i32;
                    self.canvas.draw(&art, x, y, 0.45);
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

    fn line_art(&mut self, text: &str, active: bool) -> Option<Arc<Raster>> {
        let size = self.active_size();
        self.line_art_sized(text, active, size)
    }

    /// Rasteriza una línea al tamaño que quepa en la región.
    ///
    /// Se cachea por texto y variante: en una canción hay decenas de líneas, no
    /// miles, y cada una se dibuja cientos de veces.
    fn line_art_sized(&mut self, text: &str, active: bool, size: f32) -> Option<Arc<Raster>> {
        let key = format!(
            "{}|{}|{}",
            if active { "a" } else { "n" },
            size.round() as i32,
            text
        );
        if !self.lines.contains_key(&key) {
            let art = Arc::new(self.render_line(text, active, size)?);
            self.lines.insert(key.clone(), art);
        }
        self.lines.get(&key).cloned()
    }

    fn render_line(&self, text: &str, active: bool, size: f32) -> Option<Raster> {
        let svg = line_svg(text, size, active);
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

/// SVG de una línea de letra.
///
/// El tratamiento completo (degradado, contorno, sombra) va solo en la línea
/// activa; la siguiente va plana y atenuada, como manda el sistema.
fn line_svg(text: &str, size: f32, active: bool) -> String {
    let text = escape_xml(text);
    let width = 4000.0;
    let height = size * 1.8;
    let baseline = size * 1.32;
    let center = width / 2.0;

    if active {
        format!(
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
        )
    } else {
        format!(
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
        )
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
    use kumbia_core::{lrc, LyricDoc};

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
        // Componer no debe entrar en pánico con tiempos fuera de rango.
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

        let empty = r.compose(0).data().to_vec();
        let with_text = r.compose(2_000).data().to_vec();
        assert_eq!(empty.len(), with_text.len());
        assert_ne!(empty, with_text, "la línea debería cambiar el cuadro");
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
            .line_art_sized(
                "Cuando por la mañana se oye un lamento muy largo de verdad",
                true,
                124.0,
            )
            .expect("debe rasterizar");
        assert!(art.width() as f32 <= r.lyric.w + 1.0);
    }
}
