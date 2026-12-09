//! Ecualizador vivo para pasajes instrumentales.
//!
//! Es un componente del motor, no de la piel: dibuja barras que pulsan con el
//! BPM y se llenan con el progreso del interludio. Así ninguna plantilla queda
//! en blanco por no traer `note.svg`.

use kumbia_paint::{font_family, rasterize, Fonts, Raster};

use crate::LyricFont;

use super::style::InstrumentalStyle;
use super::Pixels;

const MIN_BARS: usize = 12;
const MAX_BARS: usize = 48;

/// Colores ya resueltos para una variante del ecualizador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct EqualizerColors {
    pub track: [u8; 4],
    pub fill: [u8; 4],
    pub glow: [u8; 4],
    pub ink: [u8; 4],
}

impl Default for EqualizerColors {
    fn default() -> Self {
        Self {
            track: [0xF4, 0xEF, 0xE2, 38],
            fill: [0xC6, 0xF2, 0x4B, 255],
            glow: [0xC6, 0xF2, 0x4B, 55],
            ink: [0xF4, 0xEF, 0xE2, 255],
        }
    }
}

/// Todo lo que el dibujo necesita en un instante.
pub(super) struct EqualizerSpec<'a> {
    pub style: InstrumentalStyle,
    pub region: Pixels,
    pub elapsed_ms: i64,
    pub total_ms: Option<i64>,
    pub bpm: Option<u32>,
    pub label: Option<&'a Raster>,
    pub ornament: Option<&'a Raster>,
}

/// Cantidad de barras según el ancho disponible.
pub(super) fn bar_count(width: f32) -> usize {
    ((width.max(1.0) / 14.0).floor() as usize).clamp(MIN_BARS, MAX_BARS)
}

/// Ancho del barrido continuo del ecualizador.
pub(super) fn sweep_width(progress: f32, width: f32) -> f32 {
    width.max(0.0) * progress.clamp(0.0, 1.0)
}

/// Altura de una barra en un instante. El pulso es determinista y usa el BPM.
pub(super) fn bar_height(
    index: usize,
    elapsed_ms: i64,
    bpm: Option<u32>,
    base: f32,
    count: usize,
) -> f32 {
    let base = base.max(1.0);
    let bpm = bpm.unwrap_or(90).clamp(40, 220) as f32;
    let period = 60_000.0 / bpm;
    let phase = (elapsed_ms as f32 / period) * std::f32::consts::TAU;
    let spread = index as f32 / count.max(1) as f32;
    let wave = 0.55
        + 0.25 * (phase + index as f32 * 0.7).sin()
        + 0.20 * (phase * 0.5 + spread * std::f32::consts::TAU).sin();
    base * (0.22 + 0.78 * wave.clamp(0.0, 1.0))
}

/// Dibuja el ecualizador en el lienzo. `label` ya viene rasterizado y cacheado.
pub(super) fn draw_equalizer(
    canvas: &mut Raster,
    spec: &EqualizerSpec<'_>,
    colors: &EqualizerColors,
) {
    let (inner_w, x0) = track_span(spec.region);
    let count = bar_count(inner_w);
    let slot = inner_w / count as f32;
    let gap = (slot * 0.30).max(1.0);
    let bar_w = (slot - gap).max(1.0);
    let base_h = (spec.region.h * 0.22).clamp(18.0, 130.0);
    let track_y = spec.region.y + spec.region.h * 0.60;
    let baseline_y = track_y + base_h;
    let total = spec.total_ms.filter(|total| *total > 0);
    let short = total.is_some_and(|total| total < 600);
    let progress = if short {
        1.0
    } else {
        total
            .map(|total| (spec.elapsed_ms as f32 / total as f32).clamp(0.0, 1.0))
            .unwrap_or(0.0)
    };
    let alpha = if short {
        1.0
    } else {
        entry_exit_alpha(spec.elapsed_ms, total)
    };
    let sweep = sweep_width(progress, inner_w);

    // Línea base discreta: el ecualizador manda, pero la duración sigue siendo
    // legible de un vistazo.
    canvas.fill_rect(
        x0,
        baseline_y,
        inner_w,
        (base_h * 0.018).max(1.0),
        with_alpha(colors.track, alpha * 0.9),
    );

    for index in 0..count {
        let height = if short {
            base_h * 0.55
        } else {
            bar_height(index, spec.elapsed_ms, spec.bpm, base_h, count)
        };
        let x = x0 + index as f32 * slot + gap / 2.0;
        let y = baseline_y - height;
        let draw_w = match spec.style {
            InstrumentalStyle::Cinematic | InstrumentalStyle::Editorial => bar_w * 0.55,
            _ => bar_w,
        };

        match spec.style {
            InstrumentalStyle::Cinematic => {
                let glow_w = (bar_w * 1.8).max(bar_w);
                canvas.fill_rect(
                    x + bar_w / 2.0 - glow_w / 2.0,
                    y,
                    glow_w,
                    height,
                    with_alpha(colors.glow, alpha * 0.20),
                );
            }
            InstrumentalStyle::Glossy => {
                canvas.fill_rect(
                    x,
                    y - bar_w * 0.02,
                    bar_w,
                    height,
                    with_alpha([0xFF, 0xFF, 0xFF, 14], alpha),
                );
            }
            _ => {}
        }

        // La pista pulsa siempre; el relleno es un barrido continuo que corta
        // las barras a mitad, sin depender del resaltado de la letra.
        canvas.fill_rect(x, y, draw_w, height, with_alpha(colors.track, alpha));
        if total.is_none() {
            let travel = (spec.elapsed_ms as f32 / 900.0 - index as f32 * 0.22).sin();
            canvas.fill_rect(
                x,
                y,
                draw_w,
                height,
                with_alpha(colors.fill, alpha * (0.35 + 0.35 * travel.max(0.0))),
            );
            continue;
        }

        let visible = (sweep - (x - x0)).clamp(0.0, draw_w);
        if visible <= 0.0 {
            continue;
        }
        canvas.fill_rect(x, y, visible, height, with_alpha(colors.fill, alpha));
        match spec.style {
            InstrumentalStyle::Glossy => {
                canvas.fill_rect(
                    x,
                    y,
                    visible,
                    (height * 0.18).max(1.0),
                    with_alpha(colors.glow, alpha * 0.55),
                );
            }
            InstrumentalStyle::Chicha => {
                canvas.fill_rect(
                    x,
                    y,
                    visible,
                    (base_h * 0.035).max(2.0),
                    with_alpha(colors.ink, alpha * 0.75),
                );
            }
            _ => {}
        }
    }

    if total.is_some() && !short {
        let play_x = x0 + inner_w * progress;
        let play_w = (bar_w * 0.9).max(2.0);
        canvas.fill_rect(
            play_x - play_w / 2.0,
            track_y - base_h * 0.10,
            play_w,
            base_h * 1.20,
            with_alpha(colors.ink, alpha),
        );
    }

    let label_h = spec.label.map(|label| label.height() as f32).unwrap_or(0.0);
    let label_y = track_y - label_h - base_h * 0.12;
    let label_x = spec
        .label
        .map(|label| spec.region.x + (spec.region.w - label.width() as f32) / 2.0)
        .unwrap_or(spec.region.x + spec.region.w / 2.0);
    if let Some(ornament) = spec.ornament {
        let oh = (label_h.max(base_h * 0.28) * 0.9).clamp(12.0, 72.0);
        let scale = oh / ornament.height() as f32;
        let ow = ornament.width() as f32 * scale;
        let gap = (base_h * 0.08).max(6.0);
        let ox = label_x - ow - gap;
        if ox >= spec.region.x {
            let oy = label_y + (label_h - oh) / 2.0;
            canvas.draw_centered(ornament, ox + ow / 2.0, oy + oh / 2.0, scale, alpha);
        }
    }
    if let Some(label) = spec.label {
        canvas.draw(label, label_x.round() as i32, label_y.round() as i32, alpha);
    }
}

/// Rasteriza el rótulo una sola vez; el renderer lo cachea por variante.
pub(super) fn render_label(
    fonts: &Fonts,
    font: &LyricFont,
    size: f32,
    color: &str,
    text: &str,
) -> Option<Raster> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let size = size.max(6.0);
    let width = (text.chars().count() as f32 * size * 1.15 + 80.0).max(120.0);
    let height = (size * 2.4).max(24.0);
    let family = font_family(&font.family);
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
  <text x="4" y="{}" font-family="{family}" font-weight="{}" font-size="{size}"
        letter-spacing="2" fill="{color}">{}</text>
</svg>"##,
        size * 1.35,
        font.weight,
        escape_xml(text)
    );
    let first = rasterize(fonts, &svg).ok()?;
    let (bx, by, bw, bh) = first.ink_bbox()?;
    first.crop(bx as i32, by as i32, bw, bh)
}

fn track_span(region: Pixels) -> (f32, f32) {
    let inner = (region.w * 0.84).max(1.0);
    (inner, region.x + (region.w - inner) / 2.0)
}

fn entry_exit_alpha(elapsed_ms: i64, total_ms: Option<i64>) -> f32 {
    let entry = (elapsed_ms as f32 / 250.0).clamp(0.0, 1.0);
    let exit = total_ms
        .map(|total| ((total - elapsed_ms) as f32 / 200.0).clamp(0.0, 1.0))
        .unwrap_or(1.0);
    entry.min(exit)
}

fn with_alpha(mut color: [u8; 4], alpha: f32) -> [u8; 4] {
    color[3] = (color[3] as f32 * alpha.clamp(0.0, 1.0)).round() as u8;
    color
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(style: InstrumentalStyle, total_ms: Option<i64>) -> EqualizerSpec<'static> {
        EqualizerSpec {
            style,
            region: Pixels {
                x: 0.0,
                y: 0.0,
                w: 400.0,
                h: 120.0,
            },
            elapsed_ms: 2_000,
            total_ms,
            bpm: Some(100),
            label: None,
            ornament: None,
        }
    }

    #[test]
    fn la_cantidad_de_barras_respeta_los_limites() {
        assert_eq!(bar_count(10.0), MIN_BARS);
        assert_eq!(bar_count(700.0), MAX_BARS);
        assert!(bar_count(300.0) > MIN_BARS);
    }

    #[test]
    fn el_barrido_avanza_de_forma_continua() {
        assert_eq!(sweep_width(0.0, 100.0), 0.0);
        assert_eq!(sweep_width(0.5, 100.0), 50.0);
        assert_eq!(sweep_width(1.0, 100.0), 100.0);
        assert_eq!(sweep_width(2.0, 100.0), 100.0);
    }

    #[test]
    fn las_barras_pulsan_con_el_tiempo_y_el_bpm() {
        let a = bar_height(0, 0, Some(120), 100.0, 24);
        let b = bar_height(0, 250, Some(120), 100.0, 24);
        assert!(a > 0.0);
        assert!(b > 0.0);
        assert!((a - b).abs() > 0.1);
    }

    #[test]
    fn el_ecualizador_dibuja_en_las_cuatro_variantes() {
        for style in [
            InstrumentalStyle::Chicha,
            InstrumentalStyle::Cinematic,
            InstrumentalStyle::Editorial,
            InstrumentalStyle::Glossy,
        ] {
            let mut canvas = Raster::new(400, 120);
            draw_equalizer(
                &mut canvas,
                &spec(style, Some(10_000)),
                &EqualizerColors::default(),
            );
            assert!(
                canvas.ink_bbox().is_some(),
                "la variante {style:?} no dibujó"
            );
        }
    }

    #[test]
    fn el_ecualizador_indeterminado_se_dibuja_sin_until() {
        let mut canvas = Raster::new(400, 120);
        draw_equalizer(
            &mut canvas,
            &spec(InstrumentalStyle::Cinematic, None),
            &EqualizerColors::default(),
        );
        assert!(canvas.ink_bbox().is_some());
    }

    #[test]
    fn el_ornamento_se_dibuja_cuando_hay_espacio() {
        let mut note = Raster::new(40, 40);
        note.fill([255, 0, 0, 255]);
        let plain = spec(InstrumentalStyle::Chicha, Some(10_000));
        let mut without = Raster::new(400, 120);
        draw_equalizer(&mut without, &plain, &EqualizerColors::default());
        let with_ornament = EqualizerSpec {
            ornament: Some(&note),
            ..spec(InstrumentalStyle::Chicha, Some(10_000))
        };
        let mut with = Raster::new(400, 120);
        draw_equalizer(&mut with, &with_ornament, &EqualizerColors::default());
        assert_ne!(without.data(), with.data());
    }

    #[test]
    fn el_rotulo_se_rasteriza() {
        let fonts = Fonts::bundled();
        let label = render_label(
            &fonts,
            &LyricFont::default(),
            20.0,
            "#FFFFFF",
            "PASAJE INSTRUMENTAL",
        )
        .expect("rótulo");
        assert!(label.width() > 0);
        assert!(label.height() > 0);
    }
}
