//! Máquina de estados del tiempo reproducido.
//!
//! Responde una sola pregunta: **en el instante `t`, qué se muestra**. No sabe
//! dibujar; devuelve una decisión y el renderizador la obedece.
//!
//! Los estados salen de datos que ya existen (inicios de verso y duración),
//! nunca de marcas inventadas:
//!
//! - **Activo**: hay un verso cantándose.
//! - **Instrumental**: pasaje explícito (`♪`) con inicio y fin conocidos o
//!   pendientes; el render dibuja su ecualizador.
//! - **Hueco**: la música sigue y no hay verso. Si el hueco es largo, entra el
//!   ecualizador.
//! - **Cola**: la letra terminó y queda música. En los últimos segundos entra el
//!   cierre del canal.
//!
//! La duración de un verso no está en el archivo. Se estima con la mediana de
//! los intervalos entre versos: es la misma lógica que usan las estrofas, y por
//! eso los dos sistemas no se contradicen.

use crate::lyrics::{Cue, CueKind, LyricDoc};

/// Un hueco más corto que esto no enciende el ecualizador automático: parpadearía.
pub const NOTE_MIN_GAP_MS: i64 = 8_000;

/// Cuánto dura el cierre del canal al final del tema.
pub const OUTRO_MS: i64 = 8_000;

/// Factor sobre la mediana para considerar que un intervalo es "largo".
pub const GAP_FACTOR: f64 = 2.5;

/// Margen que el editor descuenta al calcular el fin automático de una línea
/// contra el inicio de la siguiente. Evita que dos barridos se toquen.
pub const AUTO_END_GAP_MS: i64 = 40;

/// Mediana usada cuando no hay suficientes versos para calcularla.
const FALLBACK_MEDIAN_MS: i64 = 3_000;

/// Qué se muestra en un instante.
#[derive(Debug, Clone, PartialEq)]
pub enum Display {
    /// No hay letra utilizable.
    Idle,
    /// Se está cantando este verso.
    Active(Cue),
    /// Pasaje instrumental explícito, con inicio y fin conocidos o pendientes.
    Instrumental {
        since_ms: i64,
        until_ms: Option<i64>,
    },
    /// No hay verso, pero la música sigue.
    Gap {
        since_ms: i64,
        until_ms: i64,
        /// Si el hueco supera el umbral, corresponde el raíl instrumental.
        show_rail: bool,
    },
    /// La letra terminó.
    Tail {
        since_ms: i64,
        /// Verdadero en los últimos segundos: corresponde el cierre del canal.
        outro: bool,
    },
}

impl Display {
    /// Indica si en este estado debe dibujarse el raíl instrumental.
    pub fn shows_rail(&self) -> bool {
        match self {
            Self::Instrumental { .. } => true,
            Self::Gap { show_rail, .. } => *show_rail,
            Self::Tail { outro, .. } => !*outro,
            _ => false,
        }
    }
}

/// Mediana de los intervalos entre inicios de versos sincronizados.
pub fn median_interval_ms(doc: &LyricDoc) -> Option<i64> {
    let mut starts: Vec<i64> = doc
        .stanzas
        .iter()
        .flatten()
        .filter_map(|c| c.start_ms)
        .collect();
    if starts.len() < 2 {
        return None;
    }
    starts.sort_unstable();
    let mut diffs: Vec<i64> = starts.windows(2).map(|w| w[1] - w[0]).collect();
    diffs.sort_unstable();
    let mid = diffs.len() / 2;
    Some(if diffs.len() % 2 == 0 {
        (diffs[mid - 1] + diffs[mid]) / 2
    } else {
        diffs[mid]
    })
}

/// Umbral a partir del cual un hueco automático merece ecualizador.
pub fn note_threshold_ms(doc: &LyricDoc) -> i64 {
    threshold_from_median(median_interval_ms(doc).unwrap_or(FALLBACK_MEDIAN_MS))
}

fn threshold_from_median(median_ms: i64) -> i64 {
    NOTE_MIN_GAP_MS.max((median_ms as f64 * GAP_FACTOR) as i64)
}

/// Estima cuánto dura un verso.
///
/// No hay dato de fin en el archivo, así que se combinan dos señales:
///
/// - la mediana de los intervalos, que representa el ritmo de la canción;
/// - el largo del texto, porque una frase de 40 caracteres no se canta en el
///   mismo tiempo que una de cuatro.
///
/// Se recorta contra el verso siguiente con medio segundo de margen: el
/// ecualizador debe entrar **después** de que la frase termina, nunca antes.
fn estimated_end(start_ms: i64, next_start_ms: Option<i64>, median_ms: i64, chars: usize) -> i64 {
    let by_text = (chars as i64 * 170).max(800);
    let len = median_ms.max(by_text);

    match next_start_ms {
        // Intervalos muy cortos: el verso dura hasta el siguiente.
        Some(next) if next - start_ms < 900 => next,
        Some(next) => (start_ms + len).min(next - 500),
        None => start_ms + len,
    }
}

/// Fin efectivo de un verso: el manual si existe; si no, la estimación.
///
/// El editor guarda fines manuales cuando hay una pausa instrumental. El LRC
/// del tag no tiene ese dato y sigue usando la estimación por texto/intervalos.
pub fn cue_end_ms(doc: &LyricDoc, cue: &Cue) -> i64 {
    let median = median_interval_ms(doc).unwrap_or(FALLBACK_MEDIAN_MS);
    cue_end_with_median(doc, cue, median)
}

/// [`cue_end_ms`] con la mediana ya calculada: el renderer la precomputa una
/// vez por documento en vez de recalcularla (vec + sorts) en cada fotograma.
pub fn cue_end_with_median(doc: &LyricDoc, cue: &Cue, median_ms: i64) -> i64 {
    let start = cue.start_ms.unwrap_or(0);
    let next = doc
        .stanzas
        .iter()
        .flatten()
        .filter_map(|c| c.start_ms)
        .filter(|&s| s > start)
        .min();
    let estimated = estimated_end(start, next, median_ms, cue.text.chars().count());
    cue.end_ms.filter(|&end| end > start).unwrap_or(estimated)
}

/// Inicio del siguiente verso cantado, salteando marcas instrumentales.
fn next_lyric_start(cues: &[&Cue], from: usize) -> Option<i64> {
    cues.iter()
        .skip(from)
        .find(|cue| cue.kind == CueKind::Lyric)
        .and_then(|cue| cue.start_ms)
}

/// Primera marca del tramo consecutivo de interludios que contiene `index`.
fn instrumental_run_start(cues: &[&Cue], index: usize) -> usize {
    let mut start = index;
    while start > 0 && cues[start - 1].kind == CueKind::Instrumental {
        start -= 1;
    }
    start
}

/// Fin efectivo del verso cantado inmediatamente anterior al tramo.
fn previous_lyric_end(
    doc: &LyricDoc,
    cues: &[&Cue],
    run_start: usize,
    median_ms: i64,
) -> Option<i64> {
    cues[..run_start]
        .iter()
        .rev()
        .find(|cue| cue.kind == CueKind::Lyric)
        .map(|cue| cue_end_with_median(doc, cue, median_ms))
}

/// Decide qué se muestra en `t_ms`.
pub fn display_at(doc: &LyricDoc, duration_ms: i64, t_ms: i64) -> Display {
    display_at_with_median(doc, duration_ms, t_ms, median_interval_ms(doc))
}

/// [`display_at`] con la mediana precomputada (el renderer la calcula una
/// vez al construirse; el documento no cambia durante un render).
pub fn display_at_with_median(
    doc: &LyricDoc,
    duration_ms: i64,
    t_ms: i64,
    median: Option<i64>,
) -> Display {
    let median_ms = median.unwrap_or(FALLBACK_MEDIAN_MS);
    let mut cues: Vec<&Cue> = doc
        .stanzas
        .iter()
        .flatten()
        .filter(|c| c.start_ms.is_some())
        .collect();

    if cues.is_empty() {
        return Display::Idle;
    }
    cues.sort_by_key(|c| c.start_ms.unwrap_or(0));

    // El cierre gana sobre un hueco o un interludio, pero nunca sobre un verso
    // que todavía se está cantando. Si la última frase entra en los últimos
    // segundos, se respeta completa; el outro empieza al terminar.
    let outro_now = duration_ms > OUTRO_MS && t_ms >= duration_ms - OUTRO_MS;

    let limit = t_ms.saturating_add(LyricDoc::ANTICIPATION_MS);
    let Some(index) = cues
        .iter()
        .rposition(|c| c.start_ms.unwrap_or(i64::MAX) <= limit)
    else {
        // Hueco inicial (intro). Decisión de diseño: el raíl automático no entra
        // aquí. Una marca explícita sí se mostrará cuando empiece su timestamp.
        if outro_now {
            return Display::Tail {
                since_ms: 0,
                outro: true,
            };
        }
        return Display::Gap {
            since_ms: 0,
            until_ms: cues[0].start_ms.unwrap_or(0),
            show_rail: false,
        };
    };

    let cue = cues[index];
    let start = cue.start_ms.unwrap_or(0);
    let threshold = threshold_from_median(median_ms);

    // Un interludio explícito, o el tramo de hueco que lo precede, es un solo
    // pasaje. La marca nunca se dibuja como verso.
    let passage = if cue.kind == CueKind::Instrumental {
        Some(index)
    } else {
        let end = cue_end_with_median(doc, cue, median_ms);
        if t_ms >= end
            && cues
                .get(index + 1)
                .is_some_and(|next| next.kind == CueKind::Instrumental)
        {
            Some(index + 1)
        } else {
            None
        }
    };

    if let Some(marker_index) = passage {
        let run_start = instrumental_run_start(&cues, marker_index);
        let run_start_ms = cues[run_start].start_ms.unwrap_or(start);
        let since = previous_lyric_end(doc, &cues, run_start, median_ms)
            .unwrap_or(run_start_ms)
            .min(run_start_ms);
        if outro_now {
            return Display::Tail {
                since_ms: since,
                outro: true,
            };
        }
        return Display::Instrumental {
            since_ms: since,
            until_ms: next_lyric_start(&cues, run_start).filter(|until| *until > since),
        };
    }

    let end = cue_end_with_median(doc, cue, median_ms);

    if t_ms < end {
        return Display::Active(cue.clone());
    }

    match cues.get(index + 1) {
        Some(next) if next.kind == CueKind::Lyric => {
            let next_start = next.start_ms.unwrap_or(end);
            if outro_now {
                return Display::Tail {
                    since_ms: end,
                    outro: true,
                };
            }
            Display::Gap {
                since_ms: end,
                until_ms: next_start,
                show_rail: next_start - end >= threshold,
            }
        }
        // Un interludio después de este verso ya se resolvió arriba. Si por una
        // marca sin tiempo no hay siguiente, queda la cola.
        _ => Display::Tail {
            since_ms: end,
            outro: outro_now,
        },
    }
}

/// Progreso de una línea activa entre su inicio y su fin estimado, de 0 a 1.
///
/// Es la base del barrido de karaoke: no hay tiempos por palabra en el LRC, así
/// que el avance se interpola por el texto, igual que en KumbiaTag. La línea se
/// pinta completa al llegar al fin estimado, que es el mismo que usa la máquina
/// de estados para decidir cuándo empieza el hueco.
pub fn active_line_progress(doc: &LyricDoc, cue: &Cue, t_ms: i64) -> f32 {
    let median = median_interval_ms(doc);
    active_line_progress_with_median(doc, cue, t_ms, median)
}

/// [`active_line_progress`] con la mediana precomputada.
pub fn active_line_progress_with_median(
    doc: &LyricDoc,
    cue: &Cue,
    t_ms: i64,
    median: Option<i64>,
) -> f32 {
    let start = cue.start_ms.unwrap_or(0);
    let end = cue_end_with_median(doc, cue, median.unwrap_or(FALLBACK_MEDIAN_MS));
    if end <= start {
        return 1.0;
    }
    ((t_ms - start) as f32 / (end - start) as f32).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lrc;

    fn doc() -> LyricDoc {
        // Intervalos de 1 s entre los primeros versos y luego un hueco largo.
        lrc::parse("[00:10.00] Uno\n[00:11.00] Dos\n[00:12.00] Tres\n[00:30.00] Cuatro\n")
    }

    fn unsynced() -> LyricDoc {
        lrc::parse("Sin tiempo uno\nSin tiempo dos\n")
    }

    #[test]
    fn sin_letra_es_idle() {
        assert_eq!(
            display_at(&LyricDoc::default(), 60_000, 5_000),
            Display::Idle
        );
        assert_eq!(display_at(&unsynced(), 60_000, 5_000), Display::Idle);
    }

    #[test]
    fn durante_un_verso_esta_activo() {
        let d = doc();
        match display_at(&d, 60_000, 10_000) {
            Display::Active(c) => assert_eq!(c.text, "Uno"),
            other => panic!("esperaba activo, llegó {other:?}"),
        }
    }

    #[test]
    fn la_mediana_de_intervalos() {
        // Intervalos: 1 s, 1 s, 18 s → mediana 1 s.
        assert_eq!(median_interval_ms(&doc()), Some(1_000));
        assert_eq!(median_interval_ms(&LyricDoc::default()), None);
    }

    #[test]
    fn hueco_largo_pide_rail() {
        let d = doc();
        // "Tres" empieza en 12 s y "Cuatro" en 30 s: hueco de 18 s.
        match display_at(&d, 60_000, 15_000) {
            Display::Gap {
                show_rail,
                since_ms,
                ..
            } => {
                assert!(show_rail);
                assert_eq!(since_ms, 13_000);
            }
            other => panic!("esperaba hueco, llegó {other:?}"),
        }
    }

    #[test]
    fn hueco_corto_no_pide_rail() {
        // Mediana de 1 s; el último intervalo es de 5 s: hay hueco, pero sin rail.
        let d = lrc::parse("[00:10.00] Uno\n[00:11.00] Dos\n[00:12.00] Tres\n[00:17.00] Cuatro\n");
        match display_at(&d, 60_000, 14_000) {
            Display::Gap {
                show_rail,
                since_ms,
                until_ms,
            } => {
                assert!(!show_rail);
                assert_eq!((since_ms, until_ms), (13_000, 17_000));
            }
            other => panic!("esperaba hueco, llegó {other:?}"),
        }
    }

    #[test]
    fn la_cola_termina_en_cierre() {
        let d = doc();
        // Última línea en 30 s; el texto manda y la estimación da ~31,02 s.
        match display_at(&d, 60_000, 40_000) {
            Display::Tail { since_ms, outro } => {
                assert!((31_000..=31_100).contains(&since_ms));
                assert!(!outro);
            }
            other => panic!("esperaba cola, llegó {other:?}"),
        }
        match display_at(&d, 60_000, 55_000) {
            Display::Tail { outro, .. } => assert!(outro),
            other => panic!("esperaba cierre, llegó {other:?}"),
        }
    }

    #[test]
    fn una_frase_larga_no_deja_paso_a_la_nota_antes_de_tiempo() {
        // Mediana de 3 s, pero la frase tiene 50 caracteres: se canta más tiempo.
        let d = lrc::parse(
            "[00:00.00] a\n[00:03.00] b\n[00:06.00] c\n\
             [00:09.00] Esta es una frase larga que se canta despacio\n[00:40.00] d\n",
        );

        // A los 12 s todavía se está cantando: antes entraba la nota aquí.
        assert!(matches!(display_at(&d, 60_000, 12_000), Display::Active(_)));
        // A los 18 s ya terminó y empieza el hueco.
        match display_at(&d, 60_000, 18_000) {
            Display::Gap { show_rail, .. } => assert!(show_rail),
            other => panic!("esperaba hueco, llegó {other:?}"),
        }
    }

    #[test]
    fn el_rail_no_aparece_durante_el_cierre() {
        let d = doc();
        assert!(display_at(&d, 60_000, 40_000).shows_rail());
        assert!(!display_at(&d, 60_000, 55_000).shows_rail());
    }

    #[test]
    fn un_solo_verso_tiene_cola() {
        let d = lrc::parse("[00:10.00] Única\n");
        match display_at(&d, 60_000, 30_000) {
            Display::Tail { .. } => {}
            other => panic!("esperaba cola, llegó {other:?}"),
        }
    }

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
            Display::Instrumental {
                until_ms: Some(19_000),
                ..
            }
        ));
    }

    #[test]
    fn dos_marcas_consecutivas_forman_un_solo_pasaje() {
        let d = lrc::parse("[00:10.00] Uno\n[00:14.00] ♪\n[00:18.00] ♪\n[00:24.00] Dos\n");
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
    fn el_outro_gana_sobre_la_intro_sin_versos_previos() {
        let d = lrc::parse("[00:55.00] Última\n");
        assert!(matches!(
            display_at(&d, 60_000, 53_000),
            Display::Tail { outro: true, .. }
        ));
    }

    #[test]
    fn la_intro_con_marca_empieza_en_la_marca() {
        let d = lrc::parse("[00:05.00] ♪\n[00:12.00] Uno\n");
        assert!(!display_at(&d, 60_000, 2_000).shows_rail());
        assert!(matches!(
            display_at(&d, 60_000, 6_000),
            Display::Instrumental {
                since_ms: 5_000,
                until_ms: Some(12_000)
            }
        ));
    }

    #[test]
    fn la_nota_no_parpadea_en_un_hueco_realmente_corto() {
        // Frase de 45 caracteres (≈7,65 s cantados) con el siguiente verso a
        // 9 s del inicio: el hueco real es de ~1,3 s. Antes se medía el
        // intervalo entre inicios (9 s > 8 s) y la nota entraba y salía en un
        // parpadeo.
        let frase = "c".repeat(45);
        let lrc = format!("[00:00.00] a\n[00:01.00] b\n[00:02.00] {frase}\n[00:11.00] d\n");
        let d = lrc::parse(&lrc);
        match display_at(&d, 60_000, 9_800) {
            Display::Gap { show_rail, .. } => assert!(!show_rail),
            other => panic!("esperaba hueco, llegó {other:?}"),
        }
    }

    #[test]
    fn el_hueco_inicial_no_muestra_la_nota() {
        // Intro instrumental de un minuto: la nota no entra, la apertura es
        // de la ficha y la portada. Decisión de diseño fijada por prueba.
        let d = lrc::parse("[01:00.00] Primera\n");
        match display_at(&d, 70_000, 30_000) {
            Display::Gap {
                show_rail,
                since_ms,
                until_ms,
            } => {
                assert!(!show_rail);
                assert_eq!((since_ms, until_ms), (0, 60_000));
            }
            other => panic!("esperaba hueco inicial, llegó {other:?}"),
        }
    }

    #[test]
    fn el_fin_manual_termina_el_verso_antes_del_siguiente() {
        let mut d = doc();
        d.stanzas[0][0].end_ms = Some(10_600);
        assert!(matches!(display_at(&d, 60_000, 10_500), Display::Active(_)));
        match display_at(&d, 60_000, 10_700) {
            Display::Gap {
                since_ms,
                until_ms,
                show_rail,
            } => {
                assert_eq!((since_ms, until_ms), (10_600, 11_000));
                assert!(!show_rail);
            }
            other => panic!("esperaba hueco, llegó {other:?}"),
        }
    }

    #[test]
    fn el_barrido_respeta_el_fin_manual() {
        let mut d = doc();
        d.stanzas[0][0].end_ms = Some(10_500);
        let cue = d.stanzas[0][0].clone();
        assert!((active_line_progress(&d, &cue, 10_250) - 0.5).abs() < 1e-6);
        assert_eq!(active_line_progress(&d, &cue, 10_500), 1.0);
    }

    #[test]
    fn el_progreso_de_la_linea_activa_avanza_de_cero_a_uno() {
        let d = doc();
        let cue = d.stanzas[0][0].clone();
        assert_eq!(active_line_progress(&d, &cue, 10_000), 0.0);
        assert!((active_line_progress(&d, &cue, 10_250) - 0.5).abs() < 1e-6);
        assert_eq!(active_line_progress(&d, &cue, 10_500), 1.0);
        assert_eq!(active_line_progress(&d, &cue, 20_000), 1.0);
    }
}
