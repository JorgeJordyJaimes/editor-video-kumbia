//! Raíl de tiempo para pasajes instrumentales.
//!
//! Es un componente del motor, no de la piel: dibuja la pista, el relleno, el
//! marcador y el rótulo con las formas y colores de la familia. Así ninguna
//! plantilla queda en blanco por no traer `note.svg`.

use kumbia_paint::{font_family, rasterize, Fonts, Raster};

use crate::LyricFont;

use super::style::InstrumentalStyle;
use super::Pixels;

/// Colores ya resueltos para una variante del raíl.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RailColors {
    pub track: [u8; 4],
    pub fill: [u8; 4],
    pub glow: [u8; 4],
    pub ink: [u8; 4],
}

impl Default for RailColors {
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
pub(super) struct RailSpec<'a> {
    pub style: InstrumentalStyle,
    pub region: Pixels,
    pub elapsed_ms: i64,
    pub total_ms: Option<i64>,
    pub bpm: Option<u32>,
    pub label: Option<&'a Raster>,
    pub ornament: Option<&'a Raster>,
}

/// Ancho del relleno para un progreso de 0 a 1.
pub(super) fn rail_progress_width(progress: f32, width: f32) -> f32 {
    width.max(0.0) * progress.clamp(0.0, 1.0)
}

/// Posición del marcador. Sin duración conocida no inventa progreso: queda al
/// centro y respira.
pub(super) fn rail_marker_x(total_ms: Option<i64>, elapsed_ms: i64, width: f32) -> f32 {
    let width = width.max(0.0);
    match total_ms {
        Some(total) if total > 0 => rail_progress_width(elapsed_ms as f32 / total as f32, width),
        _ => width / 2.0,
    }
}

/// Dibuja el raíl en el lienzo. `label` ya viene rasterizado y cacheado.
pub(super) fn draw_rail(canvas: &mut Raster, spec: &RailSpec<'_>, colors: &RailColors) {
    let (inner_w, x0) = track_span(spec.region);
    let rail_h = rail_height(spec.style, spec.region.h);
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

    let label_h = spec.label.map(|label| label.height() as f32).unwrap_or(0.0);
    let track_y = if label_h > 0.0 {
        (spec.region.y + spec.region.h * 0.58).max(spec.region.y + label_h + rail_h * 2.0)
    } else {
        spec.region.y + spec.region.h * 0.52
    };
    let marker_x = if total.is_none() {
        rail_marker_x(None, spec.elapsed_ms, inner_w)
    } else if short {
        inner_w
    } else {
        rail_marker_x(total, spec.elapsed_ms, inner_w)
    };

    draw_track(
        canvas, spec.style, x0, track_y, inner_w, rail_h, colors, alpha,
    );

    if total.is_none() {
        draw_indeterminate(
            canvas,
            x0,
            marker_x,
            track_y,
            inner_w,
            rail_h,
            colors,
            alpha,
            spec.elapsed_ms,
        );
    } else {
        let fill_w = rail_progress_width(progress, inner_w);
        if fill_w > 0.0 {
            canvas.fill_rect(x0, track_y, fill_w, rail_h, with_alpha(colors.fill, alpha));
        }
        draw_playhead(canvas, x0, marker_x, track_y, rail_h, colors, alpha);
    }

    let label_y = track_y - label_h - rail_h * 1.4;
    let label_x = spec
        .label
        .map(|label| spec.region.x + (spec.region.w - label.width() as f32) / 2.0)
        .unwrap_or(spec.region.x + spec.region.w / 2.0);
    if let Some(ornament) = spec.ornament {
        let oh = (label_h.max(rail_h * 3.0) * 0.9).clamp(12.0, 72.0);
        let scale = oh / ornament.height() as f32;
        let ow = ornament.width() as f32 * scale;
        let gap = (rail_h * 1.2).max(6.0);
        let ox = label_x - ow - gap;
        if ox >= spec.region.x {
            let oy = label_y + (label_h - oh) / 2.0;
            canvas.draw_centered(ornament, ox + ow / 2.0, oy + oh / 2.0, scale, alpha);
        }
    }
    if let Some(label) = spec.label {
        canvas.draw(label, label_x.round() as i32, label_y.round() as i32, alpha);
    }

    // El BPM solo modula un brillo tenue en las familias expresivas. No cambia
    // el progreso ni inventa información.
    if matches!(
        spec.style,
        InstrumentalStyle::Chicha | InstrumentalStyle::Cinematic
    ) {
        if let Some(bpm) = spec.bpm.filter(|bpm| *bpm > 0) {
            let period = 60_000.0 / bpm as f32;
            let pulse = ((spec.elapsed_ms as f32 % period) / period * std::f32::consts::TAU).sin();
            if pulse > 0.0 && total.is_some() {
                let glow_alpha = alpha * 0.16 * pulse;
                canvas.fill_rect(
                    x0 - rail_h,
                    track_y - rail_h * 0.7,
                    inner_w + rail_h * 2.0,
                    rail_h * 2.4,
                    with_alpha(colors.glow, glow_alpha),
                );
            }
        }
    }
}

/// Rasteriza el rótulo una sola vez; el renderer lo cachea por variante.
pub(super) fn render_rail_label(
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
    let width = ((text.chars().count() as f32 + 2.0) * size).max(80.0);
    let height = (size * 2.0).max(20.0);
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

fn rail_height(style: InstrumentalStyle, region_h: f32) -> f32 {
    match style {
        InstrumentalStyle::Chicha => (region_h * 0.018).clamp(4.0, 12.0),
        _ => (region_h * 0.010).clamp(2.0, 7.0),
    }
}

fn entry_exit_alpha(elapsed_ms: i64, total_ms: Option<i64>) -> f32 {
    let entry = (elapsed_ms as f32 / 250.0).clamp(0.0, 1.0);
    let exit = total_ms
        .map(|total| ((total - elapsed_ms) as f32 / 200.0).clamp(0.0, 1.0))
        .unwrap_or(1.0);
    entry.min(exit)
}

#[allow(clippy::too_many_arguments)]
fn draw_track(
    canvas: &mut Raster,
    style: InstrumentalStyle,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    colors: &RailColors,
    alpha: f32,
) {
    match style {
        InstrumentalStyle::Chicha => {
            let outline = (height * 0.30).max(1.0);
            canvas.fill_rect(
                x - outline,
                y - outline,
                width + outline * 2.0,
                height + outline * 2.0,
                with_alpha(colors.ink, alpha),
            );
            canvas.fill_rect(x, y, width, height, with_alpha(colors.track, alpha));
        }
        InstrumentalStyle::Cinematic => {
            canvas.fill_rect(
                x - height,
                y - height * 0.7,
                width + height * 2.0,
                height * 2.4,
                with_alpha(colors.glow, alpha * 0.28),
            );
            canvas.fill_rect(x, y, width, height, with_alpha(colors.track, alpha));
        }
        InstrumentalStyle::Glossy => {
            canvas.fill_rect(
                x,
                y - height * 0.35,
                width,
                height * 1.7,
                with_alpha([0xFF, 0xFF, 0xFF, 18], alpha),
            );
            canvas.fill_rect(x, y, width, height, with_alpha(colors.track, alpha));
        }
        InstrumentalStyle::Editorial => {
            canvas.fill_rect(x, y, width, height, with_alpha(colors.track, alpha));
        }
    }
}

fn draw_playhead(
    canvas: &mut Raster,
    x0: f32,
    marker_x: f32,
    track_y: f32,
    rail_h: f32,
    colors: &RailColors,
    alpha: f32,
) {
    let play_w = (rail_h * 0.55).max(2.0);
    canvas.fill_rect(
        x0 + marker_x - play_w / 2.0,
        track_y - rail_h * 0.9,
        play_w,
        rail_h * 2.8,
        with_alpha(colors.ink, alpha),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_indeterminate(
    canvas: &mut Raster,
    x0: f32,
    marker_x: f32,
    track_y: f32,
    inner_w: f32,
    rail_h: f32,
    colors: &RailColors,
    alpha: f32,
    elapsed_ms: i64,
) {
    let pulse = 0.45 + 0.55 * ((elapsed_ms as f32 / 900.0).sin() * 0.5 + 0.5);
    let seg_w = (inner_w * 0.12).max(rail_h * 3.0);
    canvas.fill_rect(
        x0 + marker_x - seg_w / 2.0,
        track_y,
        seg_w,
        rail_h,
        with_alpha(colors.fill, alpha * pulse),
    );
    draw_playhead(canvas, x0, marker_x, track_y, rail_h, colors, alpha * pulse);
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

    fn spec(style: InstrumentalStyle, total_ms: Option<i64>) -> RailSpec<'static> {
        RailSpec {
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
            draw_rail(
                &mut canvas,
                &spec(style, Some(10_000)),
                &RailColors::default(),
            );
            assert!(
                canvas.ink_bbox().is_some(),
                "la variante {style:?} no dibujó"
            );
        }
    }

    #[test]
    fn el_rail_indeterminado_se_dibuja_sin_until() {
        let mut canvas = Raster::new(400, 120);
        draw_rail(
            &mut canvas,
            &spec(InstrumentalStyle::Cinematic, None),
            &RailColors::default(),
        );
        assert!(canvas.ink_bbox().is_some());
    }

    #[test]
    fn el_ornamento_se_dibuja_cuando_hay_espacio() {
        let mut note = Raster::new(40, 40);
        note.fill([255, 0, 0, 255]);
        let plain = spec(InstrumentalStyle::Chicha, Some(10_000));
        let mut without = Raster::new(400, 120);
        draw_rail(&mut without, &plain, &RailColors::default());
        let with_ornament = RailSpec {
            ornament: Some(&note),
            ..spec(InstrumentalStyle::Chicha, Some(10_000))
        };
        let mut with = Raster::new(400, 120);
        draw_rail(&mut with, &with_ornament, &RailColors::default());
        assert_ne!(without.data(), with.data());
    }

    #[test]
    fn el_rotulo_se_rasteriza() {
        let fonts = Fonts::bundled();
        let label = render_rail_label(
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
