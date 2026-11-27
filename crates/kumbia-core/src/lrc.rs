//! Parser y escritor de LRC.
//!
//! Este módulo es el que protege las letras del usuario. Dos garantías:
//!
//! 1. **Lectura tolerante.** Acepta las cinco formas de marca que usa KumbiaTag
//!    (`[mm:ss.xx]`, `[mm:ss,xx]`, `[mm:ss:xx]`, `[mm:ss]`, `[hh:mm:ss.xx]`),
//!    ignora los encabezados `[ar:]`, `[ti:]`, `[al:]` y respeta las líneas en
//!    blanco como corte de estrofa y los versos sin corchete como "sin tiempo".
//! 2. **Escritura sin pérdida.** No se re-serializa el documento: se parchean
//!    los corchetes sobre el texto original. Una línea cuyo tiempo no cambió se
//!    copia **byte a byte**, incluida su marca original aunque sea no canónica.
//!
//! La segunda garantía es la importante. Re-serializar convertiría `[00:12,45]`
//! en `[00:12.45]`, `[00:12]` en `[00:12.00]` y borraría espacios que el usuario
//! puso a mano. Con parcheo, abrir y guardar sin tocar nada devuelve el mismo
//! archivo.

use crate::lyrics::{Cue, CueKind, LyricDoc, Stanza};

/// Parsea un documento LRC completo.
///
/// Las líneas en blanco separan estrofas. Los encabezados se descartan del
/// modelo pero **se conservan** en [`LyricDoc::original`].
pub fn parse(text: &str) -> LyricDoc {
    let mut stanzas: Vec<Stanza> = Vec::new();
    let mut current: Stanza = Vec::new();

    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                stanzas.push(std::mem::take(&mut current));
            }
            continue;
        }
        if is_tag_line(line) {
            continue;
        }
        let (start_ms, body) = split_leading_timestamps(line);
        let text_body = body.trim();
        let kind = if text_body == "♪" {
            CueKind::Instrumental
        } else {
            CueKind::Lyric
        };
        current.push(Cue {
            text: text_body.to_string(),
            start_ms,
            kind,
        });
    }

    if !current.is_empty() {
        stanzas.push(current);
    }

    LyricDoc {
        stanzas,
        original: text.to_string(),
    }
}

/// Escribe el documento sobre su texto original, cambiando solo lo necesario.
///
/// Recorre las líneas del original en el mismo orden en que [`parse`] produjo los
/// versos. Para cada verso:
///
/// - si el tiempo no cambió, **copia el prefijo original tal cual**;
/// - si cambió, lo reemplaza por la forma canónica `[MM:SS.cc]`.
///
/// Supone que el **texto** de los versos no se editó; solo los tiempos. Editar
/// texto exige re-serializar, que es una operación distinta y todavía no existe.
pub fn apply_timestamps(original: &str, doc: &LyricDoc) -> String {
    let cues: Vec<&Cue> = doc.stanzas.iter().flatten().collect();
    let mut cue_index = 0usize;
    let mut out = String::with_capacity(original.len() + 64);

    for chunk in original.split_inclusive('\n') {
        let (line, terminator) = split_terminator(chunk);

        let rebuilt = if line.trim().is_empty() || is_tag_line(line) {
            line.to_string()
        } else if let Some(cue) = cues.get(cue_index) {
            cue_index += 1;
            patch_line(line, cue)
        } else {
            // Más líneas en el original que versos en el modelo: se respeta.
            line.to_string()
        };

        out.push_str(&rebuilt);
        out.push_str(terminator);
    }

    out
}

/// Devuelve la línea con el corchete ajustado al tiempo del verso.
fn patch_line(line: &str, cue: &Cue) -> String {
    let (parsed_ms, body) = split_leading_timestamps(line);

    match (parsed_ms, cue.start_ms) {
        // Mismo tiempo: no se toca nada, ni siquiera el formato del corchete.
        (Some(a), Some(b)) if a == b && !body.is_empty() => line.to_string(),
        // Había marca y cambia.
        (Some(_), Some(b)) => format!("{}{}", format_timestamp(b), body),
        // Había marca y el verso quedó sin tiempo.
        (Some(_), None) => body.trim_start().to_string(),
        // No había marca y ahora tiene: se añade con un espacio de separación.
        (None, Some(b)) => format!("{} {}", format_timestamp(b), line),
        // Sin marca y sin tiempo: intacta.
        (None, None) => line.to_string(),
    }
}

/// Separa el terminador de línea para poder reproducirlo igual.
fn split_terminator(chunk: &str) -> (&str, &str) {
    if let Some(line) = chunk.strip_suffix("\r\n") {
        (line, "\r\n")
    } else if let Some(line) = chunk.strip_suffix('\n') {
        (line, "\n")
    } else {
        (chunk, "")
    }
}

/// Indica si la línea es un encabezado tipo `[ar:...]` o `[offset:...]`.
fn is_tag_line(line: &str) -> bool {
    let t = line.trim_start();
    let Some(inner) = t.strip_prefix('[') else {
        return false;
    };
    let Some(end) = inner.find(']') else {
        return false;
    };
    let tag = &inner[..end];
    // Un tiempo como `00:12.45` no es un encabezado.
    if tag.starts_with(|c: char| c.is_ascii_digit()) {
        return false;
    }
    tag.contains(':')
}

/// Extrae el primer tiempo de una línea y devuelve el resto del texto.
fn split_leading_timestamps(line: &str) -> (Option<i64>, &str) {
    let mut rest = line.trim_start();
    let mut first: Option<i64> = None;

    while let Some(after_open) = rest.strip_prefix('[') {
        let Some(end) = after_open.find(']') else {
            break;
        };
        let Some(ms) = parse_timestamp(&after_open[..end]) else {
            break;
        };
        if first.is_none() {
            first = Some(ms);
        }
        rest = &after_open[end + 1..];
    }

    (first, rest)
}

/// Interpreta el contenido de un corchete como tiempo en milisegundos.
///
/// Acepta las cinco formas documentadas. La ambigüedad de `[mm:ss:xx]` frente a
/// `[hh:mm:ss]` se resuelve así: tres partes **sin** fracción se leen como
/// `mm:ss:centésimas`; tres partes **con** fracción se leen como
/// `hh:mm:ss.fracción`.
pub fn parse_timestamp(raw: &str) -> Option<i64> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }

    let (main, fraction) = match raw.find(['.', ',']) {
        Some(i) => (&raw[..i], Some(&raw[i + 1..])),
        None => (raw, None),
    };

    let parts: Vec<&str> = main.split(':').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    if !parts
        .iter()
        .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }

    let (h, m, s) = match (parts.len(), fraction) {
        (2, _) => (0, num(parts[0])?, num(parts[1])?),
        // `mm:ss:xx`
        (3, None) => (0, num(parts[0])?, num(parts[1])?),
        // `hh:mm:ss.xx`
        (3, Some(_)) => (num(parts[0])?, num(parts[1])?, num(parts[2])?),
        _ => return None,
    };

    let frac_ms = match fraction {
        Some(f) => {
            if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            // Se aceptan 1, 2 o 3 dígitos: `5` = 500 ms, `45` = 450 ms, `456` = 456 ms.
            match f.len() {
                1 => num(f)? * 100,
                2 => num(f)? * 10,
                _ => num(&f[..3])?,
            }
        }
        None => 0,
    };

    // En `mm:ss:xx` la tercera parte eran centésimas, no segundos.
    if parts.len() == 3 && fraction.is_none() {
        let cs = num(parts[2])?;
        if s > 59 || cs > 99 {
            return None;
        }
        return Some(((m * 60 + s) * 1000 + cs * 10) as i64);
    }

    if (parts.len() == 3 && m > 59) || s > 59 {
        return None;
    }
    Some((((h * 60 + m) * 60 + s) * 1000 + frac_ms) as i64)
}

fn num(s: &str) -> Option<u32> {
    s.parse().ok()
}

/// Formatea un tiempo como `[MM:SS.cc]`, la forma que escribe KumbiaTag.
pub fn format_timestamp(ms: i64) -> String {
    let ms = ms.max(0);
    let total_cs = ms / 10;
    let cs = total_cs % 100;
    let total_s = ms / 1000;
    let s = total_s % 60;
    let m = total_s / 60;
    format!("[{m:02}:{s:02}.{cs:02}]")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[ar:Cielo Gris]\n[ti:Bajo la luna]\n\n[00:12.45] Primera línea\n[00:16.20] Segunda línea\n\n[00:21.00] Estrofa nueva\n[00:24.80] Sin parar\n[00:30.00]♪\nSin tiempo\n";

    #[test]
    fn las_cinco_formas_de_marca() {
        assert_eq!(parse_timestamp("00:12.45"), Some(12_450));
        assert_eq!(parse_timestamp("00:12,45"), Some(12_450));
        assert_eq!(parse_timestamp("00:12:45"), Some(12_450));
        assert_eq!(parse_timestamp("00:12"), Some(12_000));
        assert_eq!(parse_timestamp("01:02:03.50"), Some(3_723_500));
        assert_eq!(parse_timestamp("65:10.00"), Some(3_910_000));
    }

    #[test]
    fn rechaza_lo_que_no_es_tiempo() {
        assert_eq!(parse_timestamp("ar:Cielo"), None);
        assert_eq!(parse_timestamp(""), None);
        assert_eq!(parse_timestamp("00:99.00"), None);
        assert_eq!(parse_timestamp("hola"), None);
    }

    #[test]
    fn separa_estrofras_por_linea_en_blanco() {
        let doc = parse(SAMPLE);
        assert_eq!(doc.stanzas.len(), 2);
        assert_eq!(doc.stanzas[0].len(), 2);
        assert_eq!(doc.stanzas[1].len(), 4);
    }

    #[test]
    fn ignora_encabezados() {
        let doc = parse(SAMPLE);
        assert_eq!(doc.stanzas[0][0].text, "Primera línea");
    }

    #[test]
    fn marca_el_instrumental() {
        let doc = parse(SAMPLE);
        assert_eq!(doc.stanzas[1][2].kind, CueKind::Instrumental);
        assert!(doc.stanzas[1][2].is_synced());
    }

    #[test]
    fn el_verso_sin_corchete_queda_sin_tiempo() {
        let doc = parse(SAMPLE);
        let last = doc.stanzas[1].last().unwrap();
        assert_eq!(last.text, "Sin tiempo");
        assert_eq!(last.start_ms, None);
    }

    #[test]
    fn ida_y_vuelta_byte_a_byte() {
        let doc = parse(SAMPLE);
        assert_eq!(apply_timestamps(SAMPLE, &doc), SAMPLE);
    }

    #[test]
    fn ida_y_vuelta_con_formatos_no_canonicos() {
        let original = "[00:12,45] Uno\n[00:12] Dos\n[00:12:45] Tres\n[01:02:03.50] Cuatro\n";
        let doc = parse(original);
        assert_eq!(apply_timestamps(original, &doc), original);
    }

    #[test]
    fn ida_y_vuelta_con_crlf() {
        let original = "[00:12.45] Uno\r\n[00:16.20] Dos\r\n";
        let doc = parse(original);
        assert_eq!(apply_timestamps(original, &doc), original);
    }

    #[test]
    fn cambiar_un_tiempo_no_toca_el_resto() {
        let mut doc = parse(SAMPLE);
        doc.stanzas[0][1].start_ms = Some(17_000);
        let out = apply_timestamps(SAMPLE, &doc);

        assert!(out.contains("[00:17.00] Segunda línea"));
        assert!(out.contains("[00:12.45] Primera línea"));
        assert!(out.contains("[00:21.00] Estrofa nueva"));
        // El encabezado y las estrofas siguen en su sitio.
        assert!(out.contains("[ar:Cielo Gris]"));
        assert_eq!(out.matches('\n').count(), SAMPLE.matches('\n').count());
    }

    #[test]
    fn quitar_un_tiempo_deja_el_verso() {
        let mut doc = parse("[00:12.45] Hola\n");
        doc.stanzas[0][0].start_ms = None;
        assert_eq!(apply_timestamps("[00:12.45] Hola\n", &doc), "Hola\n");
    }

    #[test]
    fn poner_un_tiempo_a_un_verso_suelto() {
        let original = "Sin tiempo\n";
        let mut doc = parse(original);
        doc.stanzas[0][0].start_ms = Some(5_000);
        assert_eq!(apply_timestamps(original, &doc), "[00:05.00] Sin tiempo\n");
    }

    #[test]
    fn formato_canonico() {
        assert_eq!(format_timestamp(12_450), "[00:12.45]");
        assert_eq!(format_timestamp(0), "[00:00.00]");
        assert_eq!(format_timestamp(65_000), "[01:05.00]");
        assert_eq!(format_timestamp(-5), "[00:00.00]");
    }

    #[test]
    fn documento_vacio() {
        let doc = parse("");
        assert!(doc.is_empty());
        assert_eq!(apply_timestamps("", &doc), "");
    }
}
