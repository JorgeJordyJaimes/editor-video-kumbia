//! Ventana de Editor de Video Kumbia.
//!
//! Alcance de este paso (2.5): abrir una canción, ver lo que el motor entendió
//! de su letra, y exportar un clip. **No** edita metadatos ni gestiona
//! plantillas: eso es el paso 6.
//!
//! La regla es que la UI **no implementa reglas**: pide, muestra y espera. Todo
//! lo que se ve acá viene calculado desde los crates.

use serde::Serialize;

use kumbia_core::lrc;
use kumbia_core::{LyricDoc, RenderSpec, Template};
use kumbia_tags::LyricsStore;

/// La plantilla viaja dentro del binario: una ventana mínima no puede depender
/// de que exista una carpeta `templates/` al lado del ejecutable.
const TEMPLATE_T1: &str = include_str!("../../../../templates/T1/manifest.json");

/// Lo que la ventana muestra al abrir una canción.
#[derive(Serialize)]
pub struct AudioSummary {
    pub path: String,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub duration_ms: i64,
    pub bpm: Option<u32>,
    pub stanzas: usize,
    pub verses: usize,
    pub synced: usize,
    pub has_lyrics: bool,
    pub first_line: Option<String>,
    pub last_wall_clock: Option<String>,
}

/// Resultado de una exportación.
#[derive(Serialize)]
pub struct ClipSummary {
    pub out: String,
    pub frames: u64,
    pub elapsed_s: f64,
    pub fps: f64,
    pub size_bytes: u64,
}

#[tauri::command]
fn load_audio(path: String) -> Result<AudioSummary, String> {
    let info = kumbia_tags::FileStore
        .read(std::path::Path::new(&path))
        .map_err(|e| e.to_string())?;

    let Some(text) = info.lrc else {
        return Ok(AudioSummary {
            path,
            title: info.title,
            artist: info.artist,
            duration_ms: info.duration_ms,
            bpm: info.bpm,
            stanzas: 0,
            verses: 0,
            synced: 0,
            has_lyrics: false,
            first_line: None,
            last_wall_clock: None,
        });
    };

    let doc = lrc::parse(&text);
    let cues: Vec<_> = doc.stanzas.iter().flatten().collect();

    Ok(AudioSummary {
        path,
        title: info.title,
        artist: info.artist,
        duration_ms: info.duration_ms,
        bpm: info.bpm,
        stanzas: doc.stanzas.len(),
        verses: cues.len(),
        synced: cues.iter().filter(|c| c.is_synced()).count(),
        has_lyrics: true,
        first_line: cues.first().map(|c| c.text.clone()),
        last_wall_clock: cues.iter().filter_map(|c| c.start_ms).max().map(clock),
    })
}

#[tauri::command]
async fn render_clip(
    audio: String,
    from_s: f64,
    seconds: f64,
    out: String,
) -> Result<ClipSummary, String> {
    if seconds <= 0.0 || seconds > 600.0 {
        return Err("la duración del clip debe estar entre 0 y 600 segundos".into());
    }

    let out_clone = out.clone();
    let handle = tauri::async_runtime::spawn_blocking(move || -> Result<ClipSummary, String> {
        let info = kumbia_tags::FileStore
            .read(std::path::Path::new(&audio))
            .map_err(|e| e.to_string())?;
        let text = info
            .lrc
            .clone()
            .ok_or("el audio no tiene letra en el tag")?;
        let doc: LyricDoc = lrc::parse(&text);

        let template: Template =
            serde_json::from_str(TEMPLATE_T1).map_err(|e| format!("plantilla inválida: {e}"))?;

        if let Some(parent) = std::path::Path::new(&out).parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let from_ms = (from_s * 1000.0) as i64;
        let skin = kumbia_render::Skin::embedded();
        let meta = info.meta();
        let job = kumbia_render::RenderJob {
            audio: std::path::Path::new(&audio),
            lyrics: &doc,
            template: &template,
            spec: RenderSpec::default(),
            audio_duration_ms: info.duration_ms,
            from_ms,
            to_ms: from_ms + (seconds * 1000.0) as i64,
            bpm: info.bpm,
            meta: &meta,
            artwork: info.artwork.as_deref(),
            skin: &skin,
            out: std::path::Path::new(&out),
        };

        let stats = kumbia_render::render(&job).map_err(|e| e.to_string())?;
        let size_bytes = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);

        Ok(ClipSummary {
            out: out_clone,
            frames: stats.frames,
            elapsed_s: stats.elapsed_s,
            fps: stats.fps(),
            size_bytes,
        })
    });

    handle
        .await
        .map_err(|e| format!("el render se interrumpió: {e}"))?
}

/// Formatea milisegundos como `m:ss`.
fn clock(ms: i64) -> String {
    let total = ms / 1000;
    format!("{}:{:02}", total / 60, total % 60)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![load_audio, render_clip])
        .run(tauri::generate_context!())
        .expect("error al iniciar la aplicación");
}
