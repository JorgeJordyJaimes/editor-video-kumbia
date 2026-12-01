//! Documento de letra sincronizada.
//!
//! El origen es un texto LRC guardado en el campo de letra estándar del archivo
//! de audio (ver `docs/especificacion/12-contrato-lrc.md`, contrato con KumbiaTag). Este tipo
//! conserva tres cosas que se pierden si se re-serializa a la ligera:
//!
//! 1. **La línea en blanco** que separa estrofas.
//! 2. **El verso sin corchete**, que no tiene tiempo y nunca se activa.
//! 3. **El texto original completo**, para poder escribir de vuelta parcheando
//!    solo los timestamps en lugar de reconstruir el archivo.
//!
//! El campo `original` es deliberado: es la garantía de cero pérdida.

use serde::{Deserialize, Serialize};

/// Qué clase de verso es.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CueKind {
    /// Verso cantado.
    Lyric,
    /// Pasaje instrumental, marcado con `♪` en el LRC.
    Instrumental,
}

/// Una línea de letra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cue {
    /// Texto sin el corchete de tiempo.
    pub text: String,
    /// Inicio en milisegundos. `None` significa verso sin sincronizar.
    pub start_ms: Option<i64>,
    /// Fin explícito en milisegundos. `None` deja que el motor lo estime con
    /// el verso siguiente y el largo del texto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<i64>,
    /// Clase de verso.
    pub kind: CueKind,
}

impl Cue {
    /// Crea un verso sincronizado.
    pub fn timed(text: impl Into<String>, start_ms: i64) -> Self {
        Self {
            text: text.into(),
            start_ms: Some(start_ms),
            end_ms: None,
            kind: CueKind::Lyric,
        }
    }

    /// Crea un verso sin tiempo. Nunca se activa.
    pub fn untimed(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            start_ms: None,
            end_ms: None,
            kind: CueKind::Lyric,
        }
    }

    /// Fija el fin explícito del verso.
    pub fn with_end(mut self, end_ms: i64) -> Self {
        self.end_ms = Some(end_ms);
        self
    }

    /// Indica si el verso tiene marca de tiempo.
    pub fn is_synced(&self) -> bool {
        self.start_ms.is_some()
    }
}

/// Una estrofa: conjunto de versos separados del resto por una línea en blanco.
pub type Stanza = Vec<Cue>;

/// Documento de letra de una canción.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricDoc {
    /// Estrofas en orden. Las líneas en blanco del LRC son la frontera.
    pub stanzas: Vec<Stanza>,
    /// Texto LRC tal cual se leyó. Es la fuente de verdad para escribir de vuelta.
    pub original: String,
}

impl LyricDoc {
    /// Anticipación visual del karaoke, en milisegundos.
    ///
    /// Debe coincidir con KumbiaTag o la previsualización miente respecto de la
    /// app de tags. Ver `docs/especificacion/12-contrato-lrc.md` (RF-10).
    pub const ANTICIPATION_MS: i64 = 150;

    /// Devuelve el verso activo en un instante dado.
    ///
    /// Regla: el último verso cantado cuya marca sea menor o igual a `t + 150 ms`.
    /// Los versos sin tiempo y las marcas instrumentales (`♪`) nunca ganan.
    pub fn active_at(&self, t_ms: i64) -> Option<&Cue> {
        let limit = t_ms.saturating_add(Self::ANTICIPATION_MS);
        self.stanzas
            .iter()
            .flatten()
            .filter(|cue| {
                cue.kind == CueKind::Lyric && matches!(cue.start_ms, Some(start) if start <= limit)
            })
            .max_by_key(|cue| cue.start_ms)
    }

    /// Devuelve el verso siguiente al activo, si existe.
    ///
    /// Es el que se muestra atenuado debajo (decisión de diseño "opción B").
    /// Ignora los versos sin sincronizar y las marcas instrumentales (`♪`), ya
    /// que ninguno de los dos se canta como línea de letra.
    pub fn next_after_active(&self, t_ms: i64) -> Option<&Cue> {
        let active = self.active_at(t_ms)?;
        let mut flat: Vec<&Cue> = self
            .stanzas
            .iter()
            .flatten()
            .filter(|cue| cue.is_synced() && cue.kind == CueKind::Lyric)
            .collect();
        flat.sort_by_key(|cue| cue.start_ms);
        let pos = flat.iter().position(|cue| std::ptr::eq(*cue, active))?;
        flat.get(pos + 1).copied()
    }

    /// Primer verso sincronizado que empieza después de `t_ms`.
    ///
    /// Se usa en los huecos, donde no hay línea activa: permite mostrar la
    /// siguiente sin recurrir a la anterior.
    pub fn next_after(&self, t_ms: i64) -> Option<&Cue> {
        self.stanzas
            .iter()
            .flatten()
            .filter(|cue| cue.kind == CueKind::Lyric && cue.is_synced())
            .filter(|cue| cue.start_ms.unwrap_or(i64::MAX) > t_ms)
            .min_by_key(|cue| cue.start_ms)
    }

    /// Cantidad total de versos, sincronizados o no.
    pub fn len(&self) -> usize {
        self.stanzas.iter().map(Vec::len).sum()
    }

    /// Indica si el documento no tiene ningún verso.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Indica si al menos un verso tiene tiempo.
    pub fn is_synced(&self) -> bool {
        self.stanzas.iter().flatten().any(Cue::is_synced)
    }
}

/// Palabras por las que es natural cortar una línea al pasarla a dos renglones.
///
/// Son conjunciones y preposiciones: la segunda mitad empieza con ellas y la
/// frase se lee igual, solo que en dos tiempos.
const BREAK_WORDS: &[&str] = &[
    "que", "y", "pero", "para", "con", "sin", "de", "del", "en", "a", "al", "por", "porque",
    "como", "cuando", "donde", "mientras", "aunque", "si", "ni", "o", "u", "e", "se", "me", "te",
    "le", "les", "nos", "lo", "la", "los", "las", "un", "una", "mi", "tu", "su",
];

/// Propone un corte en dos renglones.
///
/// Devuelve las dos mitades ya recortadas, o `None` si la línea es demasiado
/// corta para partirse. Prioriza, en este orden:
///
/// 1. después de un signo de puntuación;
/// 2. antes de una conjunción o preposición;
/// 3. el espacio más cercano al centro.
///
/// Nunca corta antes de las dos primeras palabras ni después de las dos últimas.
pub fn split_line(text: &str) -> Option<(String, String)> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    if n < 14 {
        return None;
    }

    let mid = n / 2;
    // Cada mitad debe quedarse con al menos el 30 % del texto: un corte
    // "correcto" por puntuación pero con siete caracteres a un lado se ve peor
    // que uno equilibrado.
    let min_side = ((n as f64 * 0.3) as usize).max(5);

    // `kind` menor gana; a igualdad, el corte más cercano al centro.
    let mut best: Option<(usize, u8, usize)> = None;

    let mut consider = |at: usize, kind: u8| {
        if at < min_side || n - at < min_side {
            return;
        }
        let distance = mid.abs_diff(at);
        let better = match best {
            None => true,
            Some((_, k, d)) => kind < k || (kind == k && distance < d),
        };
        if better {
            best = Some((at, kind, distance));
        }
    };

    // 1. Después de puntuación seguida de espacio.
    for i in 0..n.saturating_sub(1) {
        if matches!(chars[i], ',' | ';' | ':' | '!' | '?' | '.' | '…') && chars[i + 1] == ' ' {
            consider(i + 1, 0);
        }
    }

    // 2. Antes de una palabra conectora.
    let mut word_start: Option<usize> = None;
    for i in 0..=n {
        let is_space = i == n || chars[i] == ' ';
        if is_space {
            if let Some(start) = word_start.take() {
                let word: String = chars[start..i].iter().collect();
                let clean = word
                    .trim_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase();
                if start > 0 && BREAK_WORDS.contains(&clean.as_str()) {
                    consider(start, 1);
                }
            }
        } else if word_start.is_none() {
            word_start = Some(i);
        }
    }

    // 3. Cualquier espacio.
    for (i, c) in chars.iter().enumerate() {
        if *c == ' ' {
            consider(i + 1, 2);
        }
    }

    let (at, _, _) = best?;
    let left: String = chars[..at].iter().collect::<String>().trim().to_string();
    let right: String = chars[at..].iter().collect::<String>().trim().to_string();
    if left.is_empty() || right.is_empty() {
        return None;
    }
    Some((left, right))
}

#[cfg(test)]
mod split_tests {
    use super::split_line;

    #[test]
    fn corta_despues_de_la_puntuacion_cuando_esta_equilibrada() {
        let (a, b) = split_line("Cuando canto, el pueblo entero despierta").unwrap();
        assert_eq!(a, "Cuando canto,");
        assert_eq!(b, "el pueblo entero despierta");
    }

    #[test]
    fn ignora_una_puntuacion_que_deja_una_mitad_muy_corta() {
        // "¡Señor!" son 7 de 38 caracteres: se prefiere el corte equilibrado.
        let (a, b) = split_line("¡Señor! ¿por qué mi pueblo sufre tanto?").unwrap();
        assert_eq!(a, "¡Señor! ¿por qué");
        assert_eq!(b, "mi pueblo sufre tanto?");
    }

    #[test]
    fn corta_antes_de_una_conjuncion() {
        let (a, b) = split_line("Y mis ojos me dicen que es solo el viento").unwrap();
        assert_eq!(a, "Y mis ojos me dicen");
        assert_eq!(b, "que es solo el viento");
    }

    #[test]
    fn corta_en_el_espacio_mas_cercano_al_centro() {
        let (a, b) = split_line("Cuando por la mañana se oye un lamento").unwrap();
        assert!(a.chars().count() >= 6);
        assert!(b.chars().count() >= 6);
        assert_eq!(format!("{a} {b}"), "Cuando por la mañana se oye un lamento");
    }

    #[test]
    fn no_parte_lineas_cortas() {
        assert!(split_line("Sin parar").is_none());
        assert!(split_line("Ay, mi amor").is_none());
    }

    #[test]
    fn el_corte_reconstruye_el_texto() {
        for text in [
            "Cuando por la mañana se oye un lamento",
            "Y mis ojos me dicen que es solo el viento",
            "¡Señor! ¿por qué mi pueblo sufre tanto?",
        ] {
            let (a, b) = split_line(text).unwrap();
            assert_eq!(format!("{a} {b}"), text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> LyricDoc {
        LyricDoc {
            stanzas: vec![
                vec![Cue::timed("primera", 12_450), Cue::timed("segunda", 16_200)],
                vec![Cue::timed("tercera", 21_000), Cue::untimed("sin tiempo")],
            ],
            original: String::new(),
        }
    }

    #[test]
    fn sin_tiempo_no_activa_nada() {
        let doc = sample();
        assert!(doc.active_at(0).is_none());
    }

    #[test]
    fn activa_el_ultimo_que_ya_empezo() {
        let doc = sample();
        assert_eq!(
            doc.active_at(13_000).map(|c| c.text.as_str()),
            Some("primera")
        );
        assert_eq!(
            doc.active_at(16_500).map(|c| c.text.as_str()),
            Some("segunda")
        );
        assert_eq!(
            doc.active_at(60_000).map(|c| c.text.as_str()),
            Some("tercera")
        );
    }

    #[test]
    fn respeta_la_anticipacion_de_150_ms() {
        let doc = sample();
        // 16_200 - 150 = 16_050: desde ahí "segunda" ya está activa.
        assert_eq!(
            doc.active_at(16_050).map(|c| c.text.as_str()),
            Some("segunda")
        );
        assert_eq!(
            doc.active_at(16_049).map(|c| c.text.as_str()),
            Some("primera")
        );
    }

    #[test]
    fn el_siguiente_ignora_los_no_sincronizados() {
        let doc = sample();
        assert_eq!(
            doc.next_after_active(13_000).map(|c| c.text.as_str()),
            Some("segunda")
        );
        assert_eq!(doc.next_after_active(22_000), None);
    }

    #[test]
    fn el_hueco_sabe_cual_es_la_siguiente_sin_linea_activa() {
        let doc = sample();
        assert_eq!(
            doc.next_after(13_000).map(|c| c.text.as_str()),
            Some("segunda")
        );
        assert_eq!(
            doc.next_after(17_000).map(|c| c.text.as_str()),
            Some("tercera")
        );
        assert_eq!(doc.next_after(30_000), None);
    }

    #[test]
    fn el_siguiente_ignora_marcas_instrumentales() {
        let doc = LyricDoc {
            stanzas: vec![vec![
                Cue::timed("primera", 10_000),
                Cue {
                    text: "♪".into(),
                    start_ms: Some(15_000),
                    end_ms: None,
                    kind: CueKind::Instrumental,
                },
            ]],
            original: String::new(),
        };
        assert_eq!(doc.next_after_active(11_000), None);
    }

    #[test]
    fn documento_vacio_no_tiene_activo() {
        let doc = LyricDoc::default();
        assert!(doc.is_empty());
        assert!(doc.active_at(1_000).is_none());
        assert!(!doc.is_synced());
    }
}
