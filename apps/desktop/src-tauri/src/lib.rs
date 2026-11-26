//! Ventana de Editor de Video Kumbia.
//!
//! Alcance del paso 6: previsualización sobre el cabezal, edición de la ficha,
//! parámetros de plantilla, autoguardado del proyecto y exportación con progreso
//! y cancelación.
//!
//! La regla sigue siendo la misma: la UI **no implementa reglas**. Pide, muestra
//! y espera; todo lo que se ve viene calculado desde los crates.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::{Emitter, State};

use kumbia_core::lrc;
use kumbia_core::{LyricDoc, Meta, RenderSpec, Template};
use kumbia_render::{FichaLevel, Renderer, Skin};
use kumbia_tags::{AudioInfo, LyricsStore};

/// La plantilla viaja dentro del binario: una ventana mínima no puede depender
/// de que exista una carpeta `templates/` al lado del ejecutable.
const TEMPLATE_T1: &str = include_str!("../../../../templates/T1/manifest.json");
const TEMPLATE_T3: &str = include_str!("../../../../templates/T3/manifest.json");

/// Estado compartido de la ventana.
#[derive(Default)]
struct AppState {
    session: Mutex<Option<Session>>,
    cancel: Arc<AtomicBool>,
}

/// Todo lo que la ventana necesita de la canción abierta.
struct Session {
    audio: String,
    info: AudioInfo,
    doc: LyricDoc,
    template: Template,
    preview: Renderer,
    preview_width: u32,
    params: Params,
    meta: Meta,
    fps: u32,
}

/// Parámetros que el usuario puede cambiar sin romper la identidad.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Params {
    /// `full`, `minimal` o `hidden`.
    ficha: String,
    /// `still` o `breathe`.
    artwork: String,
    /// `landscape` (16:9) o `vertical` (9:16).
    #[serde(default = "default_format")]
    format: String,
}

fn default_format() -> String {
    "landscape".into()
}

impl Default for Params {
    fn default() -> Self {
        Self {
            ficha: "full".into(),
            artwork: "breathe".into(),
            format: default_format(),
        }
    }
}

/// Archivo de proyecto que se guarda junto al audio.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProjectFile {
    schema: u32,
    meta: Meta,
    params: Params,
    fps: u32,
}

/// Lo que la UI recibe al abrir una canción.
#[derive(Serialize)]
struct ProjectView {
    path: String,
    title: Option<String>,
    duration_ms: i64,
    has_lyrics: bool,
    verses: usize,
    synced: usize,
    stanzas: usize,
    first_line: Option<String>,
    meta: Meta,
    params: Params,
    fps: u32,
    audio_bpm: Option<u32>,
    /// Marcas de tiempo de los versos, para dibujar el timeline.
    marks_ms: Vec<i64>,
}

/// Resultado de una exportación.
#[derive(Serialize)]
struct ClipSummary {
    out: String,
    frames: u64,
    elapsed_s: f64,
    fps: f64,
    size_bytes: u64,
}

#[derive(Clone, Serialize)]
struct Progress {
    done: u64,
    total: u64,
}

/// Ruta del archivo de proyecto junto al audio.
fn project_path(audio: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(format!("{audio}.kumbia.json"))
}

fn load_project(audio: &str, info: &AudioInfo) -> ProjectFile {
    let fallback = ProjectFile {
        schema: 1,
        meta: info.meta(),
        params: Params::default(),
        fps: 30,
    };
    let Ok(raw) = std::fs::read_to_string(project_path(audio)) else {
        return fallback;
    };
    serde_json::from_str(&raw).unwrap_or(fallback)
}

fn parse_template(format: &str) -> Result<Template, String> {
    let raw = if format == "vertical" {
        TEMPLATE_T3
    } else {
        TEMPLATE_T1
    };
    serde_json::from_str(raw).map_err(|e| format!("plantilla inválida: {e}"))
}

/// Resolución de trabajo según el formato.
fn preview_spec(format: &str, width: u32) -> RenderSpec {
    let width = width.clamp(320, 1920);
    let (w, h) = if format == "vertical" {
        (width, width * 16 / 9)
    } else {
        (width, width * 9 / 16)
    };
    RenderSpec {
        width: w,
        height: h,
        fps: 30,
        crf: 20,
    }
}

fn export_spec(format: &str, fps: u32) -> RenderSpec {
    let (width, height) = if format == "vertical" {
        (1080, 1920)
    } else {
        (1920, 1080)
    };
    RenderSpec {
        width,
        height,
        fps,
        crf: 20,
    }
}

fn build_preview(
    doc: &LyricDoc,
    template: &Template,
    info: &AudioInfo,
    audio: &str,
    params: &Params,
    meta: &Meta,
    width: u32,
) -> Result<Renderer, String> {
    let spec = preview_spec(&params.format, width);
    let skin = Skin::embedded();
    let mut renderer = Renderer::new(skin.fonts(), spec, template, doc, info.duration_ms, &skin)
        .map_err(|e| e.to_string())?
        .with_bpm(info.bpm)
        .with_options(
            FichaLevel::parse(Some(&params.ficha)),
            params.artwork == "breathe",
        )
        .with_media(meta, info.artwork.as_deref());

    if let Ok(peaks) = kumbia_render::waveform::analyze(std::path::Path::new(audio), 220) {
        renderer = renderer.with_waveform(peaks);
    }
    Ok(renderer)
}

#[tauri::command]
fn open_audio(path: String, state: State<'_, AppState>) -> Result<ProjectView, String> {
    let info = kumbia_tags::FileStore
        .read(std::path::Path::new(&path))
        .map_err(|e| e.to_string())?;

    let text = info.lrc.clone().unwrap_or_default();
    let doc = lrc::parse(&text);
    let saved = load_project(&path, &info);
    let template = parse_template(&saved.params.format)?;

    let marks_ms = doc
        .stanzas
        .iter()
        .flatten()
        .filter_map(|c| c.start_ms)
        .collect::<Vec<_>>();

    let preview = build_preview(
        &doc,
        &template,
        &info,
        &path,
        &saved.params,
        &saved.meta,
        1200,
    )?;

    let view = ProjectView {
        path: path.clone(),
        title: info.title.clone(),
        duration_ms: info.duration_ms,
        has_lyrics: info.lrc.is_some(),
        verses: doc.len(),
        synced: doc
            .stanzas
            .iter()
            .flatten()
            .filter(|c| c.is_synced())
            .count(),
        stanzas: doc.stanzas.len(),
        first_line: doc
            .stanzas
            .first()
            .and_then(|s| s.first())
            .map(|c| c.text.clone()),
        meta: saved.meta.clone(),
        params: saved.params.clone(),
        fps: saved.fps,
        audio_bpm: info.bpm,
        marks_ms,
    };

    let mut slot = state.session.lock().map_err(|e| e.to_string())?;
    *slot = Some(Session {
        audio: path,
        info,
        doc,
        template,
        preview,
        preview_width: 1200,
        params: saved.params,
        meta: saved.meta,
        fps: saved.fps,
    });

    Ok(view)
}

/// Devuelve el fotograma del instante pedido como `data:` URL PNG.
#[tauri::command]
fn preview_frame(
    t_ms: i64,
    width: Option<u32>,
    state: State<'_, AppState>,
) -> Result<tauri::ipc::Response, String> {
    let mut slot = state.session.lock().map_err(|e| e.to_string())?;
    let session = slot.as_mut().ok_or("no hay canción abierta")?;

    // La previsualización se ajusta al tamaño real que ocupa en pantalla: si el
    // usuario maximiza, se recompone a más resolución en vez de estirar un PNG
    // chico (que es lo que se veía borroso).
    if let Some(requested) = width {
        let requested = requested.clamp(320, 1920);
        if (requested as i64 - session.preview_width as i64).abs() > 80 {
            session.preview = build_preview(
                &session.doc,
                &session.template,
                &session.info,
                &session.audio,
                &session.params,
                &session.meta,
                requested,
            )?;
            session.preview_width = requested;
        }
    }

    let raster = session.preview.compose(t_ms);
    let png = raster
        .pixmap
        .encode_png()
        .map_err(|e| format!("no se pudo codificar el fotograma: {e}"))?;

    // Se devuelven los bytes crudos: la base64 suma un tercio de tamaño y una
    // decodificación en cada fotograma, y eso se nota al reproducir.
    Ok(tauri::ipc::Response::new(png))
}

/// Reconstruye la previsualización con parámetros nuevos y guarda el proyecto.
#[tauri::command]
fn apply_params(
    params: Params,
    meta: Meta,
    fps: u32,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut slot = state.session.lock().map_err(|e| e.to_string())?;
    let session = slot.as_mut().ok_or("no hay canción abierta")?;

    session.template = parse_template(&params.format)?;

    session.preview = build_preview(
        &session.doc,
        &session.template,
        &session.info,
        &session.audio,
        &params,
        &meta,
        session.preview_width,
    )?;

    session.params = params.clone();
    session.meta = meta.clone();
    session.fps = fps;

    let file = ProjectFile {
        schema: 1,
        meta,
        params,
        fps,
    };
    let json = serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?;
    std::fs::write(project_path(&session.audio), json).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
async fn export_clip(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    from_s: f64,
    seconds: f64,
    out: String,
) -> Result<ClipSummary, String> {
    if seconds <= 0.0 || seconds > 600.0 {
        return Err("la duración del clip debe estar entre 0 y 600 segundos".into());
    }

    // Se copia lo necesario y se suelta el candado: un render de minutos no debe
    // bloquear la previsualización.
    let (audio, doc, mut template, info, meta, params, fps) = {
        let slot = state.session.lock().map_err(|e| e.to_string())?;
        let s = slot.as_ref().ok_or("no hay canción abierta")?;
        (
            s.audio.clone(),
            s.doc.clone(),
            s.template.clone(),
            s.info.clone(),
            s.meta.clone(),
            s.params.clone(),
            s.fps,
        )
    };

    // Las elecciones del usuario pisan los valores por defecto del manifiesto.
    if let Some(spec) = template.params.get_mut("ficha") {
        spec.default = serde_json::json!(params.ficha);
    }
    if let Some(spec) = template.params.get_mut("artwork") {
        spec.default = serde_json::json!(params.artwork);
    }

    let cancel = Arc::clone(&state.cancel);
    cancel.store(false, Ordering::Relaxed);

    let out_clone = out.clone();
    let handle = tauri::async_runtime::spawn_blocking(move || -> Result<ClipSummary, String> {
        let skin = Skin::embedded();
        let spec = export_spec(&params.format, fps);

        let from_ms = (from_s * 1000.0) as i64;
        let job = kumbia_render::RenderJob {
            audio: std::path::Path::new(&audio),
            lyrics: &doc,
            template: &template,
            spec,
            audio_duration_ms: info.duration_ms,
            from_ms,
            to_ms: from_ms + (seconds * 1000.0) as i64,
            bpm: info.bpm,
            meta: &meta,
            artwork: info.artwork.as_deref(),
            skin: &skin,
            cancel: Some(&cancel),
            progress: Some(&|done, total| {
                let _ = app.emit("export-progress", Progress { done, total });
            }),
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

#[tauri::command]
fn cancel_export(state: State<'_, AppState>) {
    state.cancel.store(true, Ordering::Relaxed);
}

/// Comprobación mínima del entorno antes de dejar exportar.
#[derive(Serialize)]
struct SystemReport {
    ffmpeg: bool,
    version: Option<String>,
}

#[tauri::command]
fn system_check() -> SystemReport {
    match std::process::Command::new("ffmpeg").arg("-version").output() {
        Ok(out) if out.status.success() => SystemReport {
            ffmpeg: true,
            version: String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .map(str::to_string),
        },
        _ => SystemReport {
            ffmpeg: false,
            version: None,
        },
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            open_audio,
            preview_frame,
            apply_params,
            export_clip,
            cancel_export,
            system_check
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar la aplicación");
}
