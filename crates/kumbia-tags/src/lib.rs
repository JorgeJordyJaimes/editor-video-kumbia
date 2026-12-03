//! Acceso a la letra guardada en los tags del archivo de audio.
//!
//! **Este es el único módulo del sistema que escribe en archivos del usuario**,
//! y por eso concentra todas las garantías de integridad:
//!
//! - Se lee del campo estándar: `USLT` en MP3, `LYRICS` en FLAC, `©lyr` en MP4.
//!   `SYLT` es solo copia: nunca la única fuente.
//! - `lofty` mapea esos tres campos al mismo [`ItemKey::Lyrics`], así que la
//!   búsqueda es por clave exacta: un ítem de otro nombre jamás se lee como
//!   letra por accidente.
//! - La escritura será atómica (temporal + renombrar) y con respaldo previo.
//!
//! Hoy la escritura todavía no está implementada: leer es lo que necesita el
//! motor para producir video.

use std::path::Path;

use std::path::PathBuf;

use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::{ItemKey, ItemValue, Tag};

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

    /// Nombre legible para la interfaz.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Mp3 => "MP3",
            Self::Flac => "FLAC",
            Self::M4a => "M4A",
            Self::Wav => "WAV",
        }
    }
}

/// Resultado de leer un archivo de audio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioInfo {
    /// Texto LRC tal cual está guardado, o `None` si el archivo no tiene letra.
    pub lrc: Option<String>,
    /// JSON con las líneas completas del editor (fines manuales incluidos).
    pub sync_json: Option<String>,
    /// Contenedor detectado.
    pub container: Container,
    /// Duración en milisegundos.
    pub duration_ms: i64,
    /// BPM declarado en el tag, si existe. Gobierna el latido de la nota.
    pub bpm: Option<u32>,
    /// Álbum o LP.
    pub album: Option<String>,
    /// Año de edición.
    pub year: Option<i32>,
    /// Sello discográfico.
    pub label: Option<String>,
    /// Número de catálogo.
    pub catalog: Option<String>,
    /// Portada embebida, tal cual, sin decodificar.
    pub artwork: Option<Vec<u8>>,
    /// Título tal como está en el tag, si existe.
    pub title: Option<String>,
    /// Artista tal como está en el tag, si existe.
    pub artist: Option<String>,
}

impl AudioInfo {
    /// Metadatos documentales para la ficha del video.
    pub fn meta(&self) -> kumbia_core::Meta {
        kumbia_core::Meta {
            title: self.title.clone(),
            artist: self.artist.clone(),
            album: self.album.clone(),
            year: self.year,
            label: self.label.clone(),
            catalog: self.catalog.clone(),
            bpm: self.bpm,
        }
    }
}

/// Contrato de acceso a tags.
///
/// Existe como trait para poder probar el resto del sistema con un doble en
/// memoria, sin tocar archivos reales.
pub trait LyricsStore {
    /// Lee la letra y los datos básicos de un archivo.
    fn read(&self, path: &Path) -> Result<AudioInfo, TagsError>;

    /// Escribe la letra. Debe ser atómica y respaldar el valor anterior.
    fn write(&self, path: &Path, doc: &LyricDoc) -> Result<(), TagsError>;
}

/// Marca dentro del comentario que guarda las líneas completas del editor.
const SYNC_MARKER: &str = "KUMBIA_EDITOR:";

/// Implementación sobre `lofty`, que cubre ID3, Vorbis y MP4 con una sola API.
#[derive(Debug, Default, Clone, Copy)]
pub struct FileStore;

impl FileStore {
    /// Escribe la letra estándar y el JSON de tiempos en el audio.
    ///
    /// Antes de tocar el archivo guarda una copia `<audio>.kumbia-bak`. El LRC
    /// va al tag estándar (USLT / LYRICS / ©lyr) para que otras apps lo lean;
    /// el JSON con los fines manuales va a un tag propio.
    pub fn write_editor_tags(
        &self,
        path: &Path,
        lrc: &str,
        sync_json: Option<&str>,
    ) -> Result<PathBuf, TagsError> {
        if Container::from_path(path).is_none() {
            return Err(TagsError::UnsupportedContainer(path.display().to_string()));
        }

        let backup = PathBuf::from(format!("{}.kumbia-bak", path.display()));
        std::fs::copy(path, &backup)
            .map_err(|e| TagsError::Write(format!("respaldo {}: {e}", backup.display())))?;

        let mut tagged = Probe::open(path)
            .map_err(|e| TagsError::Write(e.to_string()))?
            .read()
            .map_err(|e| TagsError::Write(e.to_string()))?;

        let tag_type = tagged.primary_tag_type();
        let mut tag = tagged
            .primary_tag()
            .cloned()
            .or_else(|| tagged.first_tag().cloned())
            .unwrap_or_else(|| Tag::new(tag_type));

        if !tag.insert_text(ItemKey::Lyrics, lrc.to_string()) {
            return Err(TagsError::Write(
                "el formato no acepta el campo de letra".into(),
            ));
        }
        if let Some(json) = sync_json {
            let existing = tag.get_string(&ItemKey::Comment).unwrap_or("");
            let kept = existing
                .lines()
                .filter(|line| !line.starts_with(SYNC_MARKER))
                .collect::<Vec<_>>()
                .join("\n");
            let mut comment = kept;
            if !comment.is_empty() {
                comment.push('\n');
            }
            comment.push_str(SYNC_MARKER);
            comment.push_str(json);
            if !tag.insert_text(ItemKey::Comment, comment) {
                return Err(TagsError::Write(
                    "el formato no acepta el tag de tiempos".into(),
                ));
            }
        }

        tagged.insert_tag(tag);
        tagged
            .save_to_path(path, WriteOptions::default())
            .map_err(|e| TagsError::Write(e.to_string()))?;

        Ok(backup)
    }

    /// Quita las marcas de tiempo de la letra guardada en el audio.
    ///
    /// Conserva el texto y los encabezados, elimina el JSON del editor con los
    /// fines y deja un respaldo `<audio>.kumbia-bak` antes de tocar el archivo.
    pub fn clear_editor_timestamps(&self, path: &Path) -> Result<PathBuf, TagsError> {
        if Container::from_path(path).is_none() {
            return Err(TagsError::UnsupportedContainer(path.display().to_string()));
        }

        let mut tagged = Probe::open(path)
            .map_err(|e| TagsError::Read(e.to_string()))?
            .read()
            .map_err(|e| TagsError::Read(e.to_string()))?;

        let mut tag = tagged
            .primary_tag()
            .cloned()
            .or_else(|| tagged.first_tag().cloned())
            .ok_or(TagsError::NoLyrics)?;

        let lrc = find_lyrics(&tag).ok_or(TagsError::NoLyrics)?;
        let plain = kumbia_core::lrc::strip_timestamps(&lrc);
        let comment = tag.get_string(&ItemKey::Comment).unwrap_or("").to_string();
        let has_sync = comment.lines().any(|line| line.starts_with(SYNC_MARKER));

        if plain == lrc && !has_sync {
            return Err(TagsError::NoTimestamps);
        }

        let backup = PathBuf::from(format!("{}.kumbia-bak", path.display()));
        std::fs::copy(path, &backup)
            .map_err(|e| TagsError::Write(format!("respaldo {}: {e}", backup.display())))?;

        if !tag.insert_text(ItemKey::Lyrics, plain) {
            return Err(TagsError::Write(
                "el formato no acepta el campo de letra".into(),
            ));
        }

        if has_sync {
            let kept = comment
                .lines()
                .filter(|line| !line.starts_with(SYNC_MARKER))
                .collect::<Vec<_>>()
                .join("\n");
            if kept.is_empty() {
                tag.remove_key(&ItemKey::Comment);
            } else if !tag.insert_text(ItemKey::Comment, kept) {
                return Err(TagsError::Write(
                    "el formato no acepta el tag de tiempos".into(),
                ));
            }
        }

        tagged.insert_tag(tag);
        tagged
            .save_to_path(path, WriteOptions::default())
            .map_err(|e| TagsError::Write(e.to_string()))?;

        Ok(backup)
    }
}

impl LyricsStore for FileStore {
    fn read(&self, path: &Path) -> Result<AudioInfo, TagsError> {
        let container = Container::from_path(path)
            .ok_or_else(|| TagsError::UnsupportedContainer(path.display().to_string()))?;

        let tagged = Probe::open(path)
            .map_err(|e| TagsError::Read(e.to_string()))?
            .read()
            .map_err(|e| TagsError::Read(e.to_string()))?;

        let duration_ms = tagged
            .properties()
            .duration()
            .as_millis()
            .min(i64::MAX as u128) as i64;

        let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

        let lrc = tag.and_then(find_lyrics);
        let sync_json = tag.and_then(find_sync_json);
        let bpm = tag.and_then(find_bpm);
        let title = tag.and_then(|t| t.get_string(&ItemKey::TrackTitle).map(str::to_string));
        let artist = tag.and_then(|t| t.get_string(&ItemKey::TrackArtist).map(str::to_string));
        let album = tag.and_then(|t| t.get_string(&ItemKey::AlbumTitle).map(str::to_string));
        let label = tag.and_then(|t| {
            t.get_string(&ItemKey::Label)
                .or_else(|| t.get_string(&ItemKey::Publisher))
                .map(str::to_string)
        });
        let catalog = tag.and_then(|t| t.get_string(&ItemKey::CatalogNumber).map(str::to_string));
        let year = tag.and_then(find_year);
        let artwork = tag.and_then(|t| t.pictures().first().map(|p| p.data().to_vec()));

        Ok(AudioInfo {
            lrc,
            sync_json,
            container,
            duration_ms,
            bpm,
            album,
            year,
            label,
            catalog,
            artwork,
            title,
            artist,
        })
    }

    fn write(&self, path: &Path, doc: &LyricDoc) -> Result<(), TagsError> {
        let lrc = kumbia_core::lrc::apply_timestamps(&doc.original, doc);
        self.write_editor_tags(path, &lrc, None)?;
        Ok(())
    }
}

/// Lee el JSON de tiempos del comentario reservado, si existe.
fn find_sync_json(tag: &Tag) -> Option<String> {
    for item in tag.items() {
        if *item.key() != ItemKey::Comment {
            continue;
        }
        let ItemValue::Text(text) = item.value() else {
            continue;
        };
        for line in text.lines() {
            if let Some(json) = line.strip_prefix(SYNC_MARKER) {
                if !json.trim().is_empty() {
                    return Some(json.to_string());
                }
            }
        }
    }
    None
}

/// Busca la letra entre los ítems del tag.
///
/// `lofty` mapea `USLT`, `LYRICS` y `©lyr` al mismo [`ItemKey::Lyrics`], así que
/// no hace falta adivinar el nombre por contenedor. Si hay varias, gana la
/// primera que contenga corchetes, que es la sincronizada.
fn find_lyrics(tag: &Tag) -> Option<String> {
    let mut fallback: Option<String> = None;

    for item in tag.items() {
        if *item.key() != ItemKey::Lyrics {
            continue;
        }
        let ItemValue::Text(text) = item.value() else {
            continue;
        };
        if text.trim().is_empty() {
            continue;
        }
        if text.contains('[') {
            return Some(text.clone());
        }
        fallback.get_or_insert_with(|| text.clone());
    }

    fallback
}

/// Lee el BPM del tag.
///
/// `lofty` lo expone como entero o como texto según el contenedor, así que se
/// prueban ambas formas y se acepta `104` o `104.0`. Un frame **binario** se
/// descarta: formatear su `Debug` y barrer los dígitos podía fabricar un BPM
/// (p. ej. el byte `104` → "104") desde basura de un tag malformado, y ese
/// número falso gobierna el latido de la nota.
fn find_bpm(tag: &Tag) -> Option<u32> {
    for item in tag.items() {
        if *item.key() != ItemKey::IntegerBpm {
            continue;
        }
        let ItemValue::Text(raw) = item.value() else {
            continue;
        };
        let digits: String = raw
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if let Ok(bpm) = digits.parse::<u32>() {
            if (20..=300).contains(&bpm) {
                return Some(bpm);
            }
        }
    }
    None
}

/// Lee el año de `TYER` o de la fecha de grabación (`TDRC`).
///
/// Igual que el BPM: un frame binario se descarta en vez de fabricar un año
/// a partir de sus bytes.
fn find_year(tag: &Tag) -> Option<i32> {
    for item in tag.items() {
        if *item.key() != ItemKey::Year && *item.key() != ItemKey::RecordingDate {
            continue;
        }
        let ItemValue::Text(raw) = item.value() else {
            continue;
        };
        let digits: String = raw
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take(4)
            .collect();
        if let Ok(year) = digits.parse::<i32>() {
            if (1900..=2100).contains(&year) {
                return Some(year);
            }
        }
    }
    None
}

/// Errores de acceso a tags.
#[derive(Debug, thiserror::Error)]
pub enum TagsError {
    #[error("contenedor no soportado: {0}")]
    UnsupportedContainer(String),
    #[error("no se pudo leer el archivo: {0}")]
    Read(String),
    #[error("no se pudo escribir el archivo: {0}")]
    Write(String),
    #[error("el archivo no contiene un tag de letra reconocible")]
    NoLyrics,
    #[error("el audio no tiene tiempos que borrar")]
    NoTimestamps,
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

    #[test]
    fn escribe_y_lee_letra_y_json_del_editor_si_hay_fixture() {
        let source = Path::new("../../fixtures/cancion.mp3");
        if !source.exists() {
            return;
        }
        let temp =
            std::env::temp_dir().join(format!("kumbia-tags-editor-{}.mp3", std::process::id()));
        std::fs::copy(source, &temp).unwrap();

        let lrc = "[00:01.00] Hola\n[00:03.00] Mundo\n";
        let json = r#"[{"text":"Hola","start_ms":1000,"end_ms":2500,"blank":false}]"#;
        let backup = FileStore
            .write_editor_tags(&temp, lrc, Some(json))
            .expect("debe escribir los tags");
        assert!(backup.exists(), "falta el respaldo");

        let info = FileStore.read(&temp).expect("debe releer");
        assert_eq!(info.lrc.as_deref(), Some(lrc));
        assert_eq!(info.sync_json.as_deref(), Some(json));

        let _ = std::fs::remove_file(&temp);
        let _ = std::fs::remove_file(backup);
    }

    #[test]
    fn borra_los_tiempos_del_audio_y_deja_el_texto() {
        let source = Path::new("../../fixtures/cancion.mp3");
        if !source.exists() {
            return;
        }
        let temp =
            std::env::temp_dir().join(format!("kumbia-tags-clear-{}.mp3", std::process::id()));
        std::fs::copy(source, &temp).unwrap();

        let lrc = "[ar:Cielo]\n[00:01.00] Hola\n[00:03.00] ♪\n\n[00:05.00] Mundo\n";
        let json = r#"[{"text":"Hola","start_ms":1000,"end_ms":2500,"blank":false}]"#;
        FileStore
            .write_editor_tags(&temp, lrc, Some(json))
            .expect("debe escribir los tags");

        let backup = FileStore
            .clear_editor_timestamps(&temp)
            .expect("debe borrar los tiempos");
        assert!(backup.exists(), "falta el respaldo");

        let info = FileStore.read(&temp).expect("debe releer");
        assert_eq!(info.lrc.as_deref(), Some("[ar:Cielo]\nHola\n♪\n\nMundo\n"));
        assert_eq!(info.sync_json, None);

        let _ = std::fs::remove_file(&temp);
        let _ = std::fs::remove_file(backup);
    }

    #[test]
    fn lee_los_fixtures_reales_si_existen() {
        // Los fixtures del usuario no se versionan: la prueba se salta si no están.
        let dir = Path::new("../../fixtures");
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };

        let mut checked = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            if Container::from_path(&path) != Some(Container::Mp3) {
                continue;
            }
            let info = FileStore.read(&path).expect("el fixture debe leerse");
            let lrc = info
                .lrc
                .expect("los fixtures del usuario tienen letra sincronizada");
            assert!(info.duration_ms > 0);
            assert!(lrc.contains('['));

            let doc = kumbia_core::lrc::parse(&lrc);
            assert!(!doc.is_empty());
            assert_eq!(kumbia_core::lrc::apply_timestamps(&lrc, &doc), lrc);
            checked += 1;
        }
        println!("fixtures verificados: {checked}");
    }
}
