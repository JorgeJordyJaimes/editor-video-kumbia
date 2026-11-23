//! Acceso a la letra guardada en los tags del archivo de audio.
//!
//! **Este es el único módulo del sistema que escribe en archivos del usuario**,
//! y por eso concentra todas las garantías de integridad:
//!
//! - Se lee del campo estándar (`USLT` en MP3, `LYRICS` en FLAC, `©lyr` en MP4).
//! - `SYLT` es solo copia: nunca la única fuente.
//! - La escritura es **atómica**: temporal + `fsync` + renombrar.
//! - Nunca se sobrescribe sin respaldo previo del valor anterior.
//!
//! La implementación llega en el paso 1 del plan. Esta caja existe desde el
//! principio para que la frontera de IO sea explícita: ningún otro crate toca
//! archivos de audio.

use std::path::Path;

use kumbia_core::LyricDoc;

/// Contenedores de audio soportados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    Mp3,
    Flac,
    M4a,
    Wav,
}

impl Container {
    /// Deduce el contenedor por extensión. `None` si no está soportado.
    pub fn from_path(path: &Path) -> Option<Self> {
        match path
            .extension()?
            .to_string_lossy()
            .to_ascii_lowercase()
            .as_str()
        {
            "mp3" => Some(Self::Mp3),
            "flac" => Some(Self::Flac),
            "m4a" | "mp4" => Some(Self::M4a),
            "wav" => Some(Self::Wav),
            _ => None,
        }
    }
}

/// Resultado de leer la letra de un archivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricsRead {
    /// Texto LRC tal cual estaba guardado, o `None` si el archivo no tiene letra.
    pub lrc: Option<String>,
    /// Contenedor detectado.
    pub container: Container,
    /// Indica si se encontró una copia `SYLT` además del texto.
    pub has_sylt: bool,
}

/// Contrato de acceso a tags.
///
/// Existe como trait para poder probar el resto del sistema con un doble en
/// memoria, sin tocar archivos reales.
pub trait LyricsStore {
    /// Lee la letra de un archivo.
    fn read(&self, path: &Path) -> Result<LyricsRead, TagsError>;

    /// Escribe la letra. Debe ser atómica y respaldar el valor anterior.
    fn write(&self, path: &Path, doc: &LyricDoc) -> Result<(), TagsError>;
}

/// Errores de acceso a tags.
#[derive(Debug, thiserror::Error)]
pub enum TagsError {
    #[error("contenedor no soportado: {0}")]
    UnsupportedContainer(String),
    #[error("no se pudo leer el archivo: {0}")]
    Io(#[from] std::io::Error),
    #[error("el archivo no contiene un tag de letra reconocible")]
    NoLyrics,
    #[error("no implementado todavía")]
    NotImplemented,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduce_contenedor() {
        assert_eq!(
            Container::from_path(Path::new("a/b/cancion.MP3")),
            Some(Container::Mp3)
        );
        assert_eq!(
            Container::from_path(Path::new("tema.flac")),
            Some(Container::Flac)
        );
        assert_eq!(Container::from_path(Path::new("tema.ogg")), None);
    }
}
