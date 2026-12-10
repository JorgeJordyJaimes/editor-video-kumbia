//! Editor de letra: conversiones puras entre texto/LRC y líneas editables.
//!
//! Sin IO ni estado de sesión: estas funciones solo transforman valores,
//! por eso viven separadas de los comandos Tauri que las orquestan.

use serde::{Deserialize, Serialize};

use kumbia_core::lrc;
use kumbia_core::LyricDoc;

/// De dónde sale la letra que se está usando.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub(crate) enum LyricsSource {
    /// Letra guardada en el tag del audio.
    #[default]
    Tag,
    /// Letra escrita o corregida en la app, guardada en el sidecar.
    Manual,
}

impl LyricsSource {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Tag => "tag",
            Self::Manual => "manual",
        }
    }
}

/// Una línea del editor de letra.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct EditorLine {
    pub(crate) text: String,
    pub(crate) start_ms: Option<i64>,
    /// Fin manual. `None` deja que el motor lo calcule contra la línea siguiente.
    #[serde(default)]
    pub(crate) end_ms: Option<i64>,
    /// Fin efectivo (manual o automático), solo de salida hacia la ventana.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) effective_end_ms: Option<i64>,
    /// Separador de estrofa; no se puede marcar.
    pub(crate) blank: bool,
}

/// Un cambio del plan de cierre de huecos.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct GapChange {
    pub(crate) index: usize,
    /// `start` o `end`.
    pub(crate) target: &'static str,
    pub(crate) from: Option<i64>,
    pub(crate) to: i64,
}

/// Plan completo que la ventana muestra antes de aplicar.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct GapPlan {
    pub(crate) lines: Vec<EditorLine>,
    pub(crate) changes: Vec<GapChange>,
    pub(crate) large_gaps: Vec<usize>,
    pub(crate) unresolved: Vec<usize>,
}

const GAP_MS: i64 = 20;
const MAX_GAP_MS: i64 = 1_000;

pub(crate) fn line_is_content(line: &EditorLine) -> bool {
    !line.text.trim().is_empty() && (!line.blank || is_note_line(line))
}

pub(crate) fn is_note_line(line: &EditorLine) -> bool {
    line.blank && line.text.trim() == "♪"
}

/// Deriva inicios desde los finales y cierra huecos cortos sin tocar los inicios
/// que el usuario ya marcó. Es una función pura: recibe una copia y devuelve un
/// plan; no modifica el vector que le pasó el llamador.
pub(crate) fn close_gaps(mut lines: Vec<EditorLine>) -> GapPlan {
    for line in &mut lines {
        line.effective_end_ms = None;
        if line.blank && !is_note_line(line) {
            continue;
        }
        if line.start_ms.is_some_and(|start| start < 0) {
            line.start_ms = None;
        }
        if line.end_ms.is_some_and(|end| end < 0) {
            line.end_ms = None;
        }
        if let (Some(start), Some(end)) = (line.start_ms, line.end_ms) {
            if end <= start {
                line.end_ms = None;
            }
        }
    }

    let content: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line_is_content(line))
        .map(|(index, _)| index)
        .collect();
    let mut changes = Vec::new();
    let mut large_gaps = Vec::new();

    for pair in content.windows(2) {
        let (a_index, b_index) = (pair[0], pair[1]);
        let Some(a_end) = lines[a_index].end_ms else {
            continue;
        };

        if lines[b_index].start_ms.is_none() {
            if lines[b_index].end_ms.is_some_and(|end| end <= a_end) {
                continue;
            }
            let candidate = a_end + GAP_MS;
            if lines[b_index].end_ms.is_some_and(|end| candidate >= end) {
                continue;
            }
            lines[b_index].start_ms = Some(candidate);
            changes.push(GapChange {
                index: b_index,
                target: "start",
                from: None,
                to: candidate,
            });
            continue;
        }

        let b_start = lines[b_index].start_ms.unwrap_or(0);
        let gap = b_start - a_end;
        if gap <= GAP_MS {
            continue;
        }
        if gap > MAX_GAP_MS {
            large_gaps.push(b_index);
            continue;
        }
        let Some(a_start) = lines[a_index].start_ms else {
            continue;
        };
        let candidate = b_start - GAP_MS;
        if candidate <= a_start {
            continue;
        }
        lines[a_index].end_ms = Some(candidate);
        changes.push(GapChange {
            index: a_index,
            target: "end",
            from: Some(a_end),
            to: candidate,
        });
    }

    let unresolved = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| {
            line_is_content(line) && line.end_ms.is_some() && line.start_ms.is_none()
        })
        .map(|(index, _)| index)
        .collect();

    GapPlan {
        lines,
        changes,
        large_gaps,
        unresolved,
    }
}

/// Indica si el texto arranca con una línea en blanco.
///
/// Esa primera línea es un separador que el usuario puede convertir en nota
/// instrumental (por ejemplo, una intro). [`lrc::parse`] la descarta como
/// frontera de estrofa sin estrofa previa, así que hay que mirar el texto
/// original para no perderla.
pub(crate) fn starts_with_blank_line(text: &str) -> bool {
    text.lines()
        .next()
        .is_some_and(|line| line.trim_start_matches('\u{FEFF}').trim().is_empty())
}

/// Convierte un LRC (o texto plano) a líneas del editor.
pub(crate) fn lines_from_lrc(text: &str) -> Vec<EditorLine> {
    let doc = lrc::parse(text);
    let mut lines = Vec::new();
    if starts_with_blank_line(text) {
        lines.push(EditorLine {
            text: String::new(),
            start_ms: None,
            end_ms: None,
            effective_end_ms: None,
            blank: true,
        });
    }
    for (index, stanza) in doc.stanzas.iter().enumerate() {
        if index > 0 {
            lines.push(EditorLine {
                text: String::new(),
                start_ms: None,
                end_ms: None,
                effective_end_ms: None,
                blank: true,
            });
        }
        for cue in stanza {
            lines.push(EditorLine {
                text: cue.text.clone(),
                start_ms: cue.start_ms,
                end_ms: cue.end_ms,
                effective_end_ms: cue
                    .start_ms
                    .map(|_| kumbia_core::timeline::cue_end_ms(&doc, cue)),
                blank: false,
            });
        }
    }
    // Un `♪` al final de una estrofa es, a la vez, nota y frontera. Se
    // representa como una sola fila `blank` con texto `♪`.
    let mut merged = Vec::with_capacity(lines.len());
    let mut index = 0;
    while index < lines.len() {
        let is_note = !lines[index].blank && lines[index].text.trim() == "♪";
        if is_note && lines.get(index + 1).is_some_and(|next| next.blank) {
            let mut note = lines[index].clone();
            note.blank = true;
            merged.push(note);
            index += 2;
        } else {
            merged.push(lines[index].clone());
            index += 1;
        }
    }
    merged
}

pub(crate) fn timestamp(ms: i64) -> String {
    let ms = ms.max(0);
    let total = ms / 1000;
    format!(
        "{:02}:{:02}.{:02}",
        total / 60,
        total % 60,
        (ms % 1000) / 10
    )
}

/// Devuelve una copia de las líneas sin ningún tiempo, conservando texto y
/// separadores. Es la base de «Borrar tiempos».
pub(crate) fn without_times(lines: &[EditorLine]) -> Vec<EditorLine> {
    lines
        .iter()
        .map(|line| EditorLine {
            text: line.text.clone(),
            start_ms: None,
            end_ms: None,
            effective_end_ms: None,
            blank: line.blank,
        })
        .collect()
}

/// Serializa las líneas del editor a un LRC canónico.
///
/// Es la única salida manual: no reescribe headers ni formatos raros del LRC
/// original; el original del tag nunca se toca.
pub(crate) fn lrc_from_lines(lines: &[EditorLine]) -> String {
    let mut rows: Vec<String> = Vec::new();
    for line in lines {
        if line.blank || line.text.trim().is_empty() {
            if is_note_line(line) {
                let row = match line.start_ms {
                    Some(ms) => format!("[{}] ♪", timestamp(ms)),
                    None => "♪".to_string(),
                };
                rows.push(row);
            }
            // Un separador inicial no tiene fila previa: se conserva igual para
            // que el round-trip no borre la fila que habilita la nota de intro.
            if rows.is_empty() || rows.last().is_some_and(|row| !row.is_empty()) {
                rows.push(String::new());
            }
            continue;
        }
        let text = line.text.trim();
        let row = match line.start_ms {
            Some(ms) => format!("[{}] {text}", timestamp(ms)),
            None => text.to_string(),
        };
        rows.push(row);
    }
    while rows.last().is_some_and(String::is_empty) {
        rows.pop();
    }
    let mut out = rows.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

/// Construye el documento que consume el motor desde las líneas del editor.
pub(crate) fn doc_from_lines(lines: &[EditorLine]) -> LyricDoc {
    let mut stanzas: Vec<Vec<kumbia_core::Cue>> = Vec::new();
    let mut current: Vec<kumbia_core::Cue> = Vec::new();

    for line in lines {
        let text = line.text.trim();
        let end_ms = match (line.start_ms, line.end_ms) {
            (Some(start), Some(end)) if end > start => Some(end),
            _ => None,
        };
        if line.blank || text.is_empty() {
            if is_note_line(line) {
                current.push(kumbia_core::Cue {
                    text: "♪".to_string(),
                    start_ms: line.start_ms,
                    end_ms,
                    kind: kumbia_core::CueKind::Instrumental,
                });
            }
            if !current.is_empty() {
                stanzas.push(std::mem::take(&mut current));
            }
            continue;
        }
        let kind = if text == "♪" {
            kumbia_core::CueKind::Instrumental
        } else {
            kumbia_core::CueKind::Lyric
        };
        current.push(kumbia_core::Cue {
            text: text.to_string(),
            start_ms: line.start_ms,
            end_ms,
            kind,
        });
    }
    if !current.is_empty() {
        stanzas.push(current);
    }

    // Fin automático del editor: el inicio de la línea siguiente menos un
    // margen corto. Así un hueco instrumental solo existe si el usuario puso
    // un fin manual antes.
    let starts: Vec<i64> = stanzas
        .iter()
        .flatten()
        .filter_map(|cue| cue.start_ms)
        .collect();
    for cue in stanzas.iter_mut().flatten() {
        if cue.end_ms.is_some() {
            continue;
        }
        let Some(start) = cue.start_ms else {
            continue;
        };
        let next = starts.iter().copied().filter(|&s| s > start).min();
        if let Some(next) = next {
            let end = (next - kumbia_core::timeline::AUTO_END_GAP_MS).max(start + 1);
            cue.end_ms = Some(end);
        }
    }

    LyricDoc {
        stanzas,
        original: lrc_from_lines(lines),
    }
}

pub(crate) fn has_lines(lines: &[EditorLine]) -> bool {
    lines.iter().any(line_is_content)
}

pub(crate) fn parse_sync_lines(json: &str) -> Option<Vec<EditorLine>> {
    let lines: Vec<EditorLine> = serde_json::from_str(json).ok()?;
    has_lines(&lines).then_some(lines)
}

pub(crate) fn select_lines(
    tag: &Option<Vec<EditorLine>>,
    manual: &Option<Vec<EditorLine>>,
    preferred: LyricsSource,
) -> (LyricsSource, Vec<EditorLine>) {
    if preferred == LyricsSource::Manual && manual.as_ref().is_some_and(|l| has_lines(l)) {
        return (LyricsSource::Manual, manual.clone().unwrap_or_default());
    }
    if tag.as_ref().is_some_and(|l| has_lines(l)) {
        return (LyricsSource::Tag, tag.clone().unwrap_or_default());
    }
    if manual.as_ref().is_some_and(|l| has_lines(l)) {
        return (LyricsSource::Manual, manual.clone().unwrap_or_default());
    }
    (preferred, Vec::new())
}

/// Completa el fin efectivo de cada línea para mostrarlo en la ventana.
pub(crate) fn with_effective_ends(mut lines: Vec<EditorLine>, doc: &LyricDoc) -> Vec<EditorLine> {
    let cues: Vec<&kumbia_core::Cue> = doc.stanzas.iter().flatten().collect();
    let mut cue_index = 0usize;
    for line in &mut lines {
        if !line_is_content(line) {
            continue;
        }
        let Some(cue) = cues.get(cue_index) else {
            break;
        };
        cue_index += 1;
        line.effective_end_ms = cue
            .start_ms
            .map(|_| kumbia_core::timeline::cue_end_ms(doc, cue));
    }
    lines
}
