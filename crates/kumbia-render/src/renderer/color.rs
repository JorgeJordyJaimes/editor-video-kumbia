//! Color: paletas, degradados y conversiones.

use kumbia_paint::Raster;

use super::style::GradientStyle;

pub(super) fn luminance([r, g, b]: [u8; 3]) -> f32 {
    (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0
}

/// Convierte `#RRGGBB` a RGBA opaco.
pub(super) fn hex_rgba(hex: &str) -> [u8; 4] {
    let h = hex.trim_start_matches('#');
    let parse = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(255);
    if h.len() >= 6 {
        [parse(0), parse(2), parse(4), 255]
    } else {
        [255, 255, 255, 255]
    }
}
pub(super) fn gradient_preset(name: &str) -> Option<(String, String)> {
    let (top, glow) = match name {
        "violeta" => ("#2A0E4F", "#8B5CF6"),
        "azul" => ("#0B1D3A", "#3B82F6"),
        "rojo" => ("#2A0A12", "#E11D48"),
        "naranja" => ("#2A1206", "#F97316"),
        "verde" => ("#06201B", "#10B981"),
        "neutro" => ("#15151C", "#6B7280"),
        _ => return None,
    };
    Some((top.to_string(), glow.to_string()))
}

pub(super) fn default_gradient() -> (String, String) {
    ("#1B0B33".to_string(), "#7C3AED".to_string())
}

/// Colores efectivos del degradado: manuales > preset > extracción de la foto.
///
/// La extracción (`auto`) solo se calcula si hace falta: con un preset
/// conocido o con ambos colores manuales válidos, la foto ni se toca (la
/// imagen ya viene decodificada por el llamador, pero la paleta dominante
/// es un recorrido completo que no hay que pagar en vano).
pub(super) fn gradient_colors(style: &GradientStyle, artwork: Option<&Raster>) -> (String, String) {
    fn auto_colors(artwork: Option<&Raster>) -> (String, String) {
        artwork
            .and_then(dominant_palette)
            .map(|(primary, secondary)| accent_colors(primary, secondary))
            .unwrap_or_else(default_gradient)
    }
    // Los colores escritos a mano solo mandan en el modo manual: elegir un
    // preset después no deja el degradado pegado a los colores anteriores.
    let manual_top = style.color.as_deref().and_then(normalize_hex);
    let manual_glow = style.glow.as_deref().and_then(normalize_hex);
    let (top, glow) = match style.palette.as_str() {
        "manual" => match (manual_top, manual_glow) {
            (Some(top), Some(glow)) => (top, glow),
            (top, glow) => {
                let (base_top, base_glow) = auto_colors(artwork);
                (top.unwrap_or(base_top), glow.unwrap_or(base_glow))
            }
        },
        "auto" => auto_colors(artwork),
        other => gradient_preset(other).unwrap_or_else(|| auto_colors(artwork)),
    };
    apply_intensity(&top, &glow, style.intensity)
}

/// Acerca el fondo al negro o al acento sin cambiar el color elegido.
///
/// Con la intensidad por defecto (0.6) los colores quedan intactos: los
/// proyectos existentes conservan exactamente su degradado.
pub(super) fn apply_intensity(top: &str, glow: &str, intensity: f32) -> (String, String) {
    let intensity = intensity.clamp(0.15, 1.0);
    let black = [0u8, 0, 0];
    let Some(top_rgb) = parse_hex_color(top) else {
        return (top.to_string(), glow.to_string());
    };
    let top_rgb = if intensity < 0.6 {
        mix_rgb(top_rgb, black, (0.6 - intensity) * 1.1)
    } else {
        top_rgb
    };
    let Some(glow_rgb) = parse_hex_color(glow) else {
        return (rgb_hex(top_rgb), glow.to_string());
    };
    let glow_rgb = if intensity < 0.6 {
        mix_rgb(glow_rgb, black, (0.6 - intensity) * 0.35)
    } else {
        mix_rgb(glow_rgb, [255, 255, 255], (intensity - 0.6) * 0.35)
    };
    (rgb_hex(top_rgb), rgb_hex(glow_rgb))
}

/// Color dominante aproximado de una portada (el acento primario).
#[cfg(test)]
pub(super) fn dominant_color(image: &Raster) -> Option<[u8; 3]> {
    dominant_palette(image).map(|(primary, _)| primary)
}

/// Dos acentos de la portada, agrupados por tono.
///
/// Pondera por saturación y brillo para que el color salga de la parte con
/// color de la foto y no del fondo oscuro. Es determinista: mismo archivo,
/// mismos colores. El segundo acento es el grupo de tono más pesado que no sea
/// el mismo que el primero; si la foto es monocroma, se repite el primero.
pub(super) fn dominant_palette(image: &Raster) -> Option<([u8; 3], [u8; 3])> {
    const BUCKETS: usize = 15;
    let width = image.width() as usize;
    let height = image.height() as usize;
    if width == 0 || height == 0 {
        return None;
    }
    let step = (width.min(height) / 80).max(1);
    let data = image.data();
    let mut sums = [[0.0f32; 3]; BUCKETS];
    let mut weights = [0.0f32; BUCKETS];
    for y in (0..height).step_by(step) {
        for x in (0..width).step_by(step) {
            let index = (y * width + x) * 4;
            let alpha = data[index + 3] as f32 / 255.0;
            if alpha < 0.1 {
                continue;
            }
            let (r, g, b) = (data[index], data[index + 1], data[index + 2]);
            let (hue, saturation, value) = rgb_to_hsv(r, g, b);
            if value < 0.08 || saturation < 0.12 {
                continue;
            }
            let bucket = ((hue * BUCKETS as f32) as usize).min(BUCKETS - 1);
            let weight = (saturation * value).max(0.01) * alpha;
            for channel in 0..3 {
                sums[bucket][channel] += [r, g, b][channel] as f32 * weight;
            }
            weights[bucket] += weight;
        }
    }

    let mut order: Vec<usize> = (0..BUCKETS).filter(|&i| weights[i] > 0.0).collect();
    order.sort_by(|&a, &b| weights[b].total_cmp(&weights[a]));
    let primary = *order.first()?;
    let secondary = order
        .iter()
        .copied()
        .find(|&i| hue_distance(i, primary, BUCKETS) >= 1)
        .unwrap_or(primary);

    let average = |bucket: usize| -> [u8; 3] {
        let weight = weights[bucket];
        [
            (sums[bucket][0] / weight).clamp(0.0, 255.0) as u8,
            (sums[bucket][1] / weight).clamp(0.0, 255.0) as u8,
            (sums[bucket][2] / weight).clamp(0.0, 255.0) as u8,
        ]
    };
    Some((average(primary), average(secondary)))
}

pub(super) fn hue_distance(a: usize, b: usize, buckets: usize) -> usize {
    let diff = a.abs_diff(b);
    diff.min(buckets - diff)
}

/// Convierte los acentos de la foto en (fondo, resplandor) con saturación
/// suficiente para que el degradado se note.
pub(super) fn accent_colors([r, g, b]: [u8; 3], [r2, g2, b2]: [u8; 3]) -> (String, String) {
    let (hue, _, _) = rgb_to_hsv(r, g, b);
    let (glow_hue, _, _) = rgb_to_hsv(r2, g2, b2);
    let top = hsv_to_rgb(hue, 0.60, 0.24);
    let glow = hsv_to_rgb(glow_hue, 0.72, 0.74);
    (rgb_hex(top), rgb_hex(glow))
}

/// Normaliza `#RGB`/`#RRGGBB` a `#RRGGBB`. Cualquier otra cosa se descarta:
/// el color viaja a un SVG y no puede entrar crudo.
pub(super) fn normalize_hex(value: &str) -> Option<String> {
    parse_hex_color(value).map(rgb_hex)
}

pub(super) fn parse_hex_color(value: &str) -> Option<[u8; 3]> {
    let value = value.trim();
    let hex = value.strip_prefix('#')?;
    let parse = |s: &str| u8::from_str_radix(s, 16).ok();
    match hex.len() {
        3 => {
            let mut chars = hex.chars();
            let r = chars.next()?.to_digit(16)? as u8 * 17;
            let g = chars.next()?.to_digit(16)? as u8 * 17;
            let b = chars.next()?.to_digit(16)? as u8 * 17;
            Some([r, g, b])
        }
        6 => Some([parse(&hex[0..2])?, parse(&hex[2..4])?, parse(&hex[4..6])?]),
        _ => None,
    }
}

pub(super) fn mix_rgb(from: [u8; 3], to: [u8; 3], amount: f32) -> [u8; 3] {
    let amount = amount.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| -> u8 {
        (a as f32 + (b as f32 - a as f32) * amount)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [
        mix(from[0], to[0]),
        mix(from[1], to[1]),
        mix(from[2], to[2]),
    ]
}

pub(super) fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= f32::EPSILON {
        0.0
    } else if (max - r).abs() <= f32::EPSILON {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if (max - g).abs() <= f32::EPSILON {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    let saturation = if max <= f32::EPSILON {
        0.0
    } else {
        delta / max
    };
    (hue, saturation, max)
}

pub(super) fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = (h.rem_euclid(1.0)) * 6.0;
    let sector = h.floor() as i32;
    let f = h - sector as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match sector.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [
        (r * 255.0).round().clamp(0.0, 255.0) as u8,
        (g * 255.0).round().clamp(0.0, 255.0) as u8,
        (b * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

pub(super) fn rgb_hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}
