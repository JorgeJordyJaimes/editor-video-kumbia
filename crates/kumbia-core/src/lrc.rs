//! Parser y escritor de LRC.
//!
//! Este módulo es el que protege las letras del usuario. Dos garantías:
//!
//! 1. **Lectura tolerante.** Acepta las cinco formas de marca que usa KumbiaTag
//!    (`[mm:ss.xx]`, `[mm:ss,xx]`, `[mm:ss:xx]`, `[mm:ss]`, `[hh:mm:ss.xx]`),
//!    el BOM UTF-8 que Windows deja al inicio, las líneas multi-marca
//!    (`[00:12.45][00:20.00] Coro`, el coro que se repite), ignora los
//!    encabezados estándar (`[ar:]`, `[ti:]`, `[al:]`, `[au:]`, `[by:]`,
//!    `[length:]`, `[offset:]`) y respeta las líneas en blanco como corte de
//!    estrofa y los versos sin corchete como "sin tiempo".
//! 2. **Escritura sin pérdida.** No se re-serializa el documento: se parchean
//!    los corchetes sobre el texto original. Una línea cuyo tiempo no cambió se
//!    copia **byte a byte**, incluida su marca original aunque sea no canónica.
//!
//! La segunda garantía es la importante. Re-serializar convertiría `[00:12,45]`
//! en `[00:12.45]`, `[00:12]` en `[00:12.00]` y borraría espacios que el usuario
//! puso a mano. Con parcheo, abrir y guardar sin tocar nada devuelve el mismo
//! archivo.
//!
//! Nota sobre `[offset:]`: es un encabezado estándar que desplaza todos los
//! tiempos, pero las convenciones de signo varían entre herramientas. Aplicarlo
//! sin la referencia de KumbiaTag rompería la regla de oro de este contrato
//! ("misma activación en ambas apps"), así que se reconoce para no tratarlo
//! como letra, pero **no se aplica**: si aparece, el LRC viene de afuera y hay
//! que re-sincronizarlo en KumbiaTag.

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
        let (marks, body) = split_leading_marks(line);
        let text_body = body.trim();
        // Línea que era solo corchetes: una etiqueta de estrofa como
        // `[Estribillo]` o `[Verse 1: Intro]`. No es letra cantada y no debe
        // aparecer en pantalla como verso basura.
        if marks.is_empty() && text_body.is_empty() {
            continue;
        }
        let kind = if text_body == "♪" {
            CueKind::Instrumental
        } else {
            CueKind::Lyric
        };
        if marks.is_empty() {
            current.push(Cue {
                text: text_body.to_string(),
                start_ms: None,
                end_ms: None,
                kind,
            });
        } else {
            // LRC multi-marca: `[00:12.45][00:20.00] Coro` es la misma línea
            // cantada dos veces. Cada marca es un verso; quedarse solo con la
            // primera haría desaparecer el coro de la segunda vuelta.
            for ms in marks {
                current.push(Cue {
                    text: text_body.to_string(),
                    start_ms: Some(ms),
                    end_ms: None,
                    kind,
                });
            }
        }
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
/// Recorre las líneas del original en el mismo orden en que [`parse`] produjo
/// los versos, **consumiendo por línea tantos cues como marcas tenía** (una
/// línea multi-marca produjo varios versos). Para cada verso:
///
/// - si ningún tiempo cambió, **copia el prefijo original tal cual**;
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
        } else {
            let (marks, body) = split_leading_marks(line);
            if marks.is_empty() && body.trim().is_empty() {
                // Etiqueta de estrofa: `parse` no le hizo caso, acá tampoco,
                // para no comerse el cue de la línea siguiente.
                line.to_string()
            } else {
                patch_line(line, marks, body, &cues, &mut cue_index)
            }
        };

        out.push_str(&rebuilt);
        out.push_str(terminator);
    }

    out
}

/// Quita las marcas de tiempo de una letra sin tocar el texto ni los encabezados.
///
/// Es la operación inversa a [`apply_timestamps`]: conserva el orden, las líneas
/// en blanco y cualquier corchete que no sea un tiempo (`[ar:...]`,
/// `[Estribillo]`). Una línea que solo tenía marcas queda vacía.
pub fn strip_timestamps(original: &str) -> String {
    let mut out = String::with_capacity(original.len());

    for chunk in original.split_inclusive('\n') {
        let (line, terminator) = split_terminator(chunk);
        let mut rest = line.trim_start().trim_start_matches('\u{FEFF}');
        let mut removed = false;

        while let Some(after_open) = rest.strip_prefix('[') {
            let Some(end) = after_open.find(']') else {
                break;
            };
            if parse_timestamp(&after_open[..end]).is_none() {
                break;
            }
            rest = &after_open[end + 1..];
            removed = true;
        }

        if removed {
            out.push_str(rest.trim_start());
        } else {
            out.push_str(line);
        }
        out.push_str(terminator);
    }

    out
}

/// Devuelve la línea con los corchetes ajustados a los tiempos de los cues que
/// le corresponden.
fn patch_line(
    line: &str,
    marks: Vec<i64>,
    body: &str,
    cues: &[&Cue],
    cue_index: &mut usize,
) -> String {
    // Una línea con N marcas produjo N cues al parsear: se consumen juntos
    // para que el resto del documento siga emparejando con su línea.
    let n = marks.len().max(1);
    let Some(slice) = cues.get(*cue_index..*cue_index + n) else {
        // Más líneas en el original que versos en el modelo: se respeta.
        return line.to_string();
    };
    *cue_index += n;

    // Ningún tiempo cambió y los versos conservan su texto: copia byte a byte.
    let times_match = slice
        .iter()
        .enumerate()
        .all(|(i, cue)| cue.start_ms == marks.get(i).copied());
    let texts_match = body.trim().is_empty() || slice.iter().all(|cue| cue.text == body.trim());
    if times_match && texts_match {
        return line.to_string();
    }

    let mut rebuilt = String::new();
    for cue in slice {
        if let Some(ms) = cue.start_ms {
            rebuilt.push_str(&format_timestamp(ms));
        }
    }
    if rebuilt.is_empty() {
        // Ningún cue conserva tiempo: queda el verso pelado, sin espacio.
        body.trim().to_string()
    } else if body.trim().is_empty() {
        rebuilt
    } else {
        format!("{rebuilt} {}", body.trim())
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

/// Encabezados LRC estándar. Todo lo demás que venga entre corchetes se trata
/// como letra o como etiqueta de estrofa: nunca se descarta en silencio con la
/// excusa de "parece un encabezado".
const KNOWN_TAGS: &[&str] = &["ar", "ti", "al", "au", "by", "length", "offset"];

/// Indica si la línea es un encabezado estándar tipo `[ar:...]` o `[offset:...]`.
fn is_tag_line(line: &str) -> bool {
    // El BOM de Windows no es parte del contenido: no debe tapar la marca.
    let t = line.trim_start().trim_start_matches('\u{FEFF}');
    let Some(inner) = t.strip_prefix('[') else {
        return false;
    };
    let Some(end) = inner.find(']') else {
        return false;
    };
    is_known_tag_key(&inner[..end])
}

/// Indica si el contenido de un corchete es la clave de un encabezado estándar.
///
/// Un tiempo como `00:12.45` empieza por dígito y jamás coincide.
fn is_known_tag_key(inner: &str) -> bool {
    let key = inner
        .split(':')
        .next()
        .unwrap_or(inner)
        .trim()
        .to_ascii_lowercase();
    KNOWN_TAGS.contains(&key.as_str())
}

/// Extrae todas las marcas de una línea y devuelve el resto del texto.
///
/// Acepta varias marcas por línea (`[00:12.45][00:20.00] Coro`). Si el corchete
/// inicial no es ni un tiempo ni un encabezado conocido, es una marca malformada
/// (`[12:70.00]`) o una etiqueta (`[Estribillo]`): se aparta del texto, pero
/// **nunca** se convierte en tiempo inventado.
fn split_leading_marks(line: &str) -> (Vec<i64>, &str) {
    // El BOM de Windows se queda al inicio del string leído y no es espacio
    // según Rust: sin esto, la primera marca de un archivo con BOM no se ve.
    let mut rest = line.trim_start().trim_start_matches('\u{FEFF}');
    let mut marks: Vec<i64> = Vec::new();

    while let Some(after_open) = rest.strip_prefix('[') {
        let Some(end) = after_open.find(']') else {
            break;
        };
        let inner = &after_open[..end];
        if let Some(ms) = parse_timestamp(inner) {
            marks.push(ms);
        } else if !marks.is_empty() || is_known_tag_key(inner) {
            // Corchete que ya no es marca: ahí termina lo que se consume.
            break;
        }
        rest = &after_open[end + 1..];
    }

    (marks, rest)
}

/// Interpreta el contenido de un corchete como tiempo en milisegundos.
///
/// Acepta las cinco formas documentadas. La ambigüedad de `[mm:ss:xx]` frente a
/// `[hh:mm:ss]` se resuelve así: tres partes **sin** fracción se leen como
/// `mm:ss:centésimas`; tres partes **con** fracción se leen como
/// `hh:mm:ss.fracción`.
///
/// Los componentes vienen del archivo y pueden ser basura: se calcula con
/// aritmética acotada y un máximo absoluto, porque un desbordamiento acá era un
/// pánico en debug y un tiempo envuelto aceptado en release.
pub fn parse_timestamp(raw: &str) -> Option<i64> {
    /// Tope absoluto: casi 25 días de audio. Lo que lo pase es basura.
    const MAX_MS: u64 = i32::MAX as u64;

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
        let total = m
            .checked_mul(60)?
            .checked_add(s)?
            .checked_mul(1000)?
            .checked_add(cs.checked_mul(10)?)?;
        return (total <= MAX_MS).then_some(total as i64);
    }

    if (parts.len() == 3 && m > 59) || s > 59 {
        return None;
    }
    let total = h
        .checked_mul(60)?
        .checked_add(m)?
        .checked_mul(60)?
        .checked_add(s)?
        .checked_mul(1000)?
        .checked_add(frac_ms)?;
    (total <= MAX_MS).then_some(total as i64)
}

fn num(s: &str) -> Option<u64> {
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
    fn borra_solo_las_marcas_de_tiempo() {
        let plain = strip_timestamps(SAMPLE);
        assert_eq!(
            plain,
            "[ar:Cielo Gris]\n[ti:Bajo la luna]\n\nPrimera línea\nSegunda línea\n\nEstrofa nueva\nSin parar\n♪\nSin tiempo\n"
        );
    }

    #[test]
    fn borra_varias_marcas_y_conserva_etiquetas() {
        let original = "[00:01.00][00:10.00] Coro\n[Estribillo]\n[00:20.00]\n[00:30.00] ♪\n";
        assert_eq!(strip_timestamps(original), "Coro\n[Estribillo]\n\n♪\n");
    }

    #[test]
    fn borrar_marcas_es_idempotente_y_respeta_el_texto_sin_tiempo() {
        let plain = "Hola\n\n[Estribillo]\nMundo\n";
        assert_eq!(strip_timestamps(plain), plain);
        assert_eq!(
            strip_timestamps(&strip_timestamps(SAMPLE)),
            strip_timestamps(SAMPLE)
        );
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

    #[test]
    fn el_bom_utf8_no_tapa_la_primera_marca() {
        // `read_to_string` conserva el BOM y U+FEFF no es espacio según Rust:
        // sin este caso, la primera línea perdía su marca y el corchete
        // entraba dentro del verso cantado.
        let original = "\u{FEFF}[00:12.45] Primera línea\n[00:16.20] Segunda línea\n";
        let doc = parse(original);
        assert_eq!(doc.stanzas[0][0].text, "Primera línea");
        assert_eq!(doc.stanzas[0][0].start_ms, Some(12_450));
        // Y la escritura no lo destruye: copia byte a byte.
        assert_eq!(apply_timestamps(original, &doc), original);
    }

    #[test]
    fn una_linea_con_dos_marcas_da_dos_versos() {
        // El coro que se repite: LRC estándar. Antes la segunda marca se
        // descartaba en silencio y esa vuelta del coro no existía.
        let original = "[00:12.45][00:20.00] Coro\n[00:30.00] Última\n";
        let doc = parse(original);
        let cue = &doc.stanzas[0][0];
        assert_eq!(cue.text, "Coro");
        assert_eq!(doc.stanzas[0][0].start_ms, Some(12_450));
        assert_eq!(doc.stanzas[0][1].start_ms, Some(20_000));
        assert_eq!(apply_timestamps(original, &doc), original);
    }

    #[test]
    fn cambiar_un_tiempo_multi_marca_no_desalinea_el_documento() {
        let original = "[00:12.45][00:20.00] Coro\n[00:30.00] Última\n";
        let mut doc = parse(original);
        // Segunda vuelta del coro: se adelanta un segundo.
        doc.stanzas[0][1].start_ms = Some(19_000);
        let out = apply_timestamps(original, &doc);
        assert!(out.contains("[00:12.45][00:19.00] Coro"));
        // La línea siguiente sigue emparejada con su propio cue.
        assert!(out.contains("[00:30.00] Última"));
    }

    #[test]
    fn una_marca_malformada_no_se_canta_con_corchete() {
        // `70` segundos: typo típico de edición a mano. Antes el corchete
        // crudo quedaba dentro del texto del verso y se veía en el karaoke.
        let original = "[12:70.00] texto cantado\n";
        let doc = parse(original);
        assert_eq!(doc.stanzas[0][0].text, "texto cantado");
        assert_eq!(doc.stanzas[0][0].start_ms, None);
        assert_eq!(apply_timestamps(original, &doc), original);
    }

    #[test]
    fn una_etiqueta_de_estrofa_no_se_canta_ni_come_el_cue_siguiente() {
        let original = "[Estribillo]\n[00:10.00] Uno\n";
        let doc = parse(original);
        assert_eq!(doc.len(), 1);
        assert_eq!(doc.stanzas[0][0].text, "Uno");
        // La etiqueta sigue en el archivo original, intacta.
        assert_eq!(apply_timestamps(original, &doc), original);
    }

    #[test]
    fn un_encabezado_falso_no_traga_la_letra() {
        // Antes `is_tag_line` descartaba cualquier `[...:...]`: esta línea
        // desaparecía del modelo sin registro.
        let original = "[Verse 1: Intro]\n[00:05.00] Hola\n";
        let doc = parse(original);
        assert_eq!(doc.len(), 1);
        assert_eq!(doc.stanzas[0][0].text, "Hola");
        assert_eq!(apply_timestamps(original, &doc), original);
    }

    #[test]
    fn el_encabezado_offset_se_reconoce_pero_no_se_aplica() {
        // Decisión documentada: aplicar `[offset:]` sin la referencia de
        // KumbiaTag rompería la sincronía entre las dos apps. Se reconoce
        // para que no se cante, pero no desplaza nada.
        let original = "[offset:+500]\n[00:10.00] Uno\n";
        let doc = parse(original);
        assert_eq!(doc.len(), 1);
        assert_eq!(doc.stanzas[0][0].start_ms, Some(10_000));
        assert_eq!(apply_timestamps(original, &doc), original);
    }

    #[test]
    fn rechaza_tiempos_gigantes() {
        // Antes desbordaba la aritmética: pánico en debug, tiempo envuelto
        // aceptado en release.
        assert_eq!(parse_timestamp("4294967295:00.00"), None);
        assert_eq!(parse_timestamp("999999999999:00.00"), None);
        // Lo razonable sigue siendo válido. La fracción de más de tres
        // dígitos se trunca a milisegundos: es la precisión del formato.
        assert_eq!(parse_timestamp("9999:59.99"), Some(599_999_990));
        assert_eq!(parse_timestamp("01:02:03.9999"), Some(3_723_999));
    }
}
