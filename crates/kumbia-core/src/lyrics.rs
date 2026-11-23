//! Documento de letra sincronizada.
//!
//! El origen es un texto LRC guardado en el campo de letra estándar del archivo
//! de audio (ver `docs/requerimientos.md`, contrato con KumbiaTag). Este tipo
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
    /// Clase de verso.
    pub kind: CueKind,
}

impl Cue {
    /// Crea un verso sincronizado.
    pub fn timed(text: impl Into<String>, start_ms: i64) -> Self {
        Self {
            text: text.into(),
            start_ms: Some(start_ms),
            kind: CueKind::Lyric,
        }
    }

    /// Crea un verso sin tiempo. Nunca se activa.
    pub fn untimed(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            start_ms: None,
            kind: CueKind::Lyric,
        }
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
    /// app de tags. Ver `docs/requerimientos.md` (RF-10).
    pub const ANTICIPATION_MS: i64 = 150;

    /// Devuelve el verso activo en un instante dado.
    ///
    /// Regla: el último verso cuya marca sea menor o igual a `t + 150 ms`. Los
    /// versos sin tiempo nunca ganan.
    pub fn active_at(&self, t_ms: i64) -> Option<&Cue> {
        let limit = t_ms.saturating_add(Self::ANTICIPATION_MS);
        self.stanzas
            .iter()
            .flatten()
            .filter(|cue| matches!(cue.start_ms, Some(start) if start <= limit))
            .max_by_key(|cue| cue.start_ms)
    }

    /// Devuelve el verso siguiente al activo, si existe.
    ///
    /// Es el que se muestra atenuado debajo (decisión de diseño "opción B").
    /// Se calcula sobre el orden del documento, no sobre los tiempos, para que
    /// un verso sin sincronizar siga teniendo sucesor.
    pub fn next_after_active(&self, t_ms: i64) -> Option<&Cue> {
        let mut flat: Vec<&Cue> = self.stanzas.iter().flatten().collect();
        flat.sort_by_key(|cue| cue.start_ms.unwrap_or(i64::MAX));
        let active = self.active_at(t_ms)?;
        let pos = flat.iter().position(|cue| std::ptr::eq(*cue, active))?;
        flat.get(pos + 1).copied()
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
    }

    #[test]
    fn documento_vacio_no_tiene_activo() {
        let doc = LyricDoc::default();
        assert!(doc.is_empty());
        assert!(doc.active_at(1_000).is_none());
        assert!(!doc.is_synced());
    }
}
