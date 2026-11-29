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
use kumbia_render::overrides::{self, WordmarkPos};
use kumbia_render::{Renderer, Skin};
use kumbia_tags::{AudioInfo, LyricsStore};

/// Estado compartido de la ventana.
#[derive(Default)]
struct AppState {
    session: Arc<Mutex<Option<Session>>>,
    cancel: Arc<AtomicBool>,
    exporting: Arc<AtomicBool>,
}

/// Restaura la bandera de exportación aunque la función salga por error.
struct ExportGuard(Arc<AtomicBool>);

impl Drop for ExportGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Bloquea el estado compartido, recuperándose si un pánico anterior lo
/// envenenó.
///
/// Sin esto, un solo pánico dejaba **toda** la app inservible: cada comando
/// devolvía `poisoned lock` hasta reiniciar. Con `into_inner` se recupera el
/// dato, que es lo único que importa — el estado quedó consistente hasta el
/// instante del pánico.
fn lock_session(
    session: &Arc<Mutex<Option<Session>>>,
) -> Result<std::sync::MutexGuard<'_, Option<Session>>, String> {
    match session.lock() {
        Ok(guard) => Ok(guard),
        Err(poisoned) => Ok(poisoned.into_inner()),
    }
}

/// Todo lo que la ventana necesita de la canción abierta.
struct Session {
    audio: String,
    info: AudioInfo,
    doc: LyricDoc,
    template: Template,
    preview: Renderer,
    preview_width: u32,
    peaks: Vec<f32>,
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
    /// Identificador de la plantilla (`T1`, `T2`, `T5_SPLIT`, `T3`, ...).
    #[serde(default)]
    template: Option<String>,
    /// Identificador de la fuente para la letra (`lilita_one`, `shrikhand`, `system:Arial`, ...).
    #[serde(default = "default_font")]
    font: String,
    /// `gradient`, `solid`, `neon` o `shadow`.
    #[serde(default = "default_style")]
    lyric_style: String,
    /// Paleta del degradado: `chicha`, `fuego`, `lima`, `oceano`, `violeta`, `dorado`.
    #[serde(default = "default_palette")]
    palette: String,
    /// Subrayado de la línea activa: `brush`, `thin` o `none`.
    #[serde(default = "default_underline")]
    underline: String,
}

fn default_format() -> String {
    "landscape".into()
}

fn default_style() -> String {
    "gradient".into()
}

fn default_palette() -> String {
    "chicha".into()
}

fn default_underline() -> String {
    "brush".into()
}

fn default_font() -> String {
    "lilita_one".into()
}

impl Default for Params {
    fn default() -> Self {
        Self {
            ficha: "full".into(),
            artwork: "breathe".into(),
            format: default_format(),
            lyric_style: default_style(),
            palette: default_palette(),
            underline: default_underline(),
            template: Some("T1".into()),
            font: default_font(),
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
    /// Región del logo en la plantilla, en coordenadas 0–1, para poder moverla.
    wordmark: RegionBox,
    /// Aviso sobre el proyecto guardado junto al audio, si no se pudo leer.
    sidecar_warning: Option<String>,
}

/// Caja normalizada de un elemento de la plantilla.
#[derive(Serialize, Clone, Copy)]
struct RegionBox {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// Resultado de una exportación.
#[derive(Serialize)]
struct ClipSummary {
    out: String,
    /// Fotogramas realmente escritos. Puede ser menor que `frames_expected`
    /// si el audio termina antes que el rango pedido (`-shortest`).
    frames: u64,
    /// Fotogramas que se pidieron. Sirve para avisar el recorte.
    frames_expected: u64,
    elapsed_s: f64,
    fps: f64,
    size_bytes: u64,
    /// Degradaciones del render: capas que no se pudieron dibujar.
    warnings: Vec<String>,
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

/// Proyecto guardado, o el motivo por el que no se pudo leer.
///
/// Un sidecar dañado **no** se silencia: se avisa y se respalda antes de que
/// el próximo autoguardado lo pise, porque pisarlo destruiría lo único
/// recuperable que queda.
fn load_project(audio: &str, info: &AudioInfo) -> (ProjectFile, Option<String>) {
    let fallback = ProjectFile {
        schema: 1,
        meta: info.meta(),
        params: Params::default(),
        fps: 30,
    };
    let path = project_path(audio);
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return (fallback, None);
    };
    match serde_json::from_str::<ProjectFile>(&raw) {
        Ok(file) if file.schema == 1 => (file, None),
        Ok(_) => {
            let _ = std::fs::copy(&path, path.with_extension("bak"));
            let bak = path.with_extension("bak").display().to_string();
            (
                fallback,
                Some(format!(
                    "El proyecto guardado junto al audio es de una versión que esta \
                     app no conoce; se usaron los tags. Hay una copia en {bak}."
                )),
            )
        }
        Err(_) => {
            let _ = std::fs::copy(&path, path.with_extension("bak"));
            let bak = path.with_extension("bak").display().to_string();
            (
                fallback,
                Some(format!(
                    "El proyecto guardado junto al audio está dañado; se usaron los \
                     tags. Hay una copia en {bak}."
                )),
            )
        }
    }
}

fn resolve_template_id(params: &Params) -> &str {
    match params.template.as_deref().map(str::trim) {
        Some(id) if !id.is_empty() => id,
        _ if params.format == "vertical" => "T3",
        _ => "T1",
    }
}

/// Posición del logo que el usuario fijó a mano, en coordenadas 0–1.
///
/// Vive en `kumbia_render::overrides` para que la ventana y la CLI lean el
/// mismo archivo: si no, el mismo proyecto producía dos videos distintos
/// según la puerta de exportación.
fn parse_template(params: &Params) -> Result<Template, String> {
    let id = resolve_template_id(params);
    let mut template = kumbia_render::embedded_template(id)
        .or_else(|_| {
            let fallback = if params.format == "vertical" {
                "T3"
            } else {
                "T1"
            };
            kumbia_render::embedded_template(fallback)
        })
        .map_err(|e| e.to_string())?;

    // Ajuste manual del logo, si el usuario lo movió alguna vez.
    overrides::apply(&mut template);

    Ok(template)
}

/// Guarda la posición manual del logo para una plantilla.
///
/// No toca la canción abierta: la interfaz vuelve a pedir la previsualización
/// con los parámetros actuales y el ajuste se aplica al reparsear la plantilla.
#[tauri::command]
fn set_wordmark(template: String, x: f32, y: f32) -> Result<(), String> {
    // Las coordenadas llegan por IPC: se acotan al cuadro para que un valor
    // fuera de rango no pueda fijar el logo fuera del lienzo.
    let x = x.clamp(0.0, 1.0);
    let y = y.clamp(0.0, 1.0);
    let mut map = overrides::load();
    map.insert(template, WordmarkPos { x, y });
    overrides::save(&map).map_err(|e| e.to_string())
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

/// Vuelca las elecciones de la ventana en el manifiesto.
///
/// La ventana y la exportación deben resolver el mismo look. En vez de
/// mantener dos mapeos (`Params` → `Renderer` en preview y `Params` →
/// `Template` en export), se aplican aquí y **ambos pasan por
/// `manifest_look`**. Insertar los parámetros siempre —aunque el manifiesto no
/// los declare— evita que el MP4 salga con un estilo distinto al preview.
fn apply_ui_params(template: &mut Template, params: &Params) {
    let choices = [
        (
            "ficha",
            params.ficha.as_str(),
            "Ficha",
            &["full", "minimal", "hidden"][..],
        ),
        (
            "artwork",
            params.artwork.as_str(),
            "Portada",
            &["still", "breathe"][..],
        ),
        (
            "lyric_style",
            params.lyric_style.as_str(),
            "Estilo de letra",
            &["gradient", "solid", "neon", "shadow"][..],
        ),
        (
            "palette",
            params.palette.as_str(),
            "Paleta",
            &["chicha", "fuego", "lima", "oceano", "violeta", "dorado"][..],
        ),
        (
            "underline",
            params.underline.as_str(),
            "Subrayado",
            &["brush", "thin", "none"][..],
        ),
    ];
    for (key, value, label, options) in choices {
        template.params.insert(
            key.to_string(),
            kumbia_core::ParamSpec {
                kind: kumbia_core::template::ParamKind::Choice {
                    options: options.iter().map(|s| (*s).to_string()).collect(),
                },
                default: serde_json::json!(value),
                label: label.to_string(),
            },
        );
    }

    // La tipografía es un catálogo dinámico (empaquetadas + sistema), no una
    // lista fija del manifiesto; el tipo `choice` sin opciones solo documenta
    // que se elige de una lista.
    template.params.insert(
        "font".into(),
        kumbia_core::ParamSpec {
            kind: kumbia_core::template::ParamKind::Choice {
                options: Vec::new(),
            },
            default: serde_json::json!(params.font),
            label: "Tipografía".into(),
        },
    );
}

fn build_preview(
    doc: &LyricDoc,
    template: &Template,
    info: &AudioInfo,
    peaks: &[f32],
    params: &Params,
    meta: &Meta,
    width: u32,
) -> Result<Renderer, String> {
    let spec = preview_spec(&params.format, width);
    let skin = Skin::embedded_for(&template.id);

    // Mismo camino que la exportación: `Params` → manifiesto → `manifest_look`.
    let mut template = template.clone();
    apply_ui_params(&mut template, params);
    let look = kumbia_render::manifest_look(&template);

    let mut renderer = Renderer::new(
        skin.fonts_for(&look.lyric_font),
        spec,
        &template,
        doc,
        info.duration_ms,
        &skin,
    )
    .map_err(|e| e.to_string())?
    .with_bpm(meta.bpm.or(info.bpm))
    .with_lyric_font(look.lyric_font)
    .with_options(look.ficha, look.breathe)
    .with_look(look.look)
    .with_media(meta, info.artwork.as_deref());

    if !peaks.is_empty() {
        renderer = renderer.with_waveform(peaks.to_vec());
    }
    Ok(renderer)
}

#[tauri::command]
async fn open_audio(path: String, state: State<'_, AppState>) -> Result<ProjectView, String> {
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<ProjectView, String> {
        let info = kumbia_tags::FileStore
            .read(std::path::Path::new(&path))
            .map_err(|e| e.to_string())?;

        let text = info.lrc.clone().unwrap_or_default();
        let doc = lrc::parse(&text);
        let (saved, sidecar_warning) = load_project(&path, &info);
        let template = parse_template(&saved.params)?;
        let peaks =
            kumbia_render::waveform::analyze(std::path::Path::new(&path), 220).unwrap_or_default();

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
            &peaks,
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
            wordmark: template
                .regions
                .get("wordmark")
                .map(|r| RegionBox {
                    x: r.x,
                    y: r.y,
                    w: r.w,
                    h: r.h,
                })
                .unwrap_or(RegionBox {
                    x: 0.895,
                    y: 0.065,
                    w: 0.06,
                    h: 0.095,
                }),
            sidecar_warning,
        };

        let mut slot = lock_session(&session_lock)?;
        *slot = Some(Session {
            audio: path,
            info,
            doc,
            template,
            preview,
            preview_width: 1200,
            peaks,
            params: saved.params,
            meta: saved.meta,
            fps: saved.fps,
        });

        Ok(view)
    })
    .await
    .map_err(|e| format!("no se pudo abrir el audio: {e}"))?
}

/// Devuelve el fotograma del instante pedido como bytes PNG crudos.
#[tauri::command]
async fn preview_frame(
    t_ms: i64,
    width: Option<u32>,
    state: State<'_, AppState>,
) -> Result<tauri::ipc::Response, String> {
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<tauri::ipc::Response, String> {
        let mut slot = lock_session(&session_lock)?;
        let session = slot.as_mut().ok_or("no hay canción abierta")?;

        // El instante llega por IPC y puede ser cualquier i64: sin acotarlo,
        // un valor extremo entraba a la aritmética de composición.
        let t_ms = t_ms.max(0);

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
                    &session.peaks,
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
    })
    .await
    .map_err(|e| format!("no se pudo generar la vista previa: {e}"))?
}

/// Reconstruye la previsualización con parámetros nuevos y guarda el proyecto.
#[tauri::command]
async fn apply_params(
    params: Params,
    meta: Meta,
    fps: u32,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let mut slot = lock_session(&session_lock)?;
        let session = slot.as_mut().ok_or("no hay canción abierta")?;

        session.template = parse_template(&params)?;

        session.preview = build_preview(
            &session.doc,
            &session.template,
            &session.info,
            &session.peaks,
            &params,
            &meta,
            session.preview_width,
        )?;

        // El fps llega por IPC y del sidecar: sin cota, un valor disparado
        // haría un render de billones de fotogramas.
        let fps = fps.clamp(1, 240);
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
        let target = project_path(&session.audio);
        let tmp = target.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;

        Ok(())
    })
    .await
    .map_err(|e| format!("no se pudieron aplicar los parámetros: {e}"))?
}

#[tauri::command]
async fn export_clip(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    from_s: f64,
    seconds: f64,
    out: String,
) -> Result<ClipSummary, String> {
    if !from_s.is_finite() || from_s < 0.0 {
        return Err("el inicio del clip no puede ser negativo".into());
    }
    if !seconds.is_finite() || seconds <= 0.0 || seconds > 3600.0 {
        return Err("la duración del clip debe estar entre 0 y 3600 segundos".into());
    }
    if state.exporting.swap(true, Ordering::AcqRel) {
        return Err("ya hay una exportación en curso".into());
    }
    let _guard = ExportGuard(Arc::clone(&state.exporting));

    // Se copia lo necesario y se suelta el candado: un render de minutos no debe
    // bloquear la previsualización.
    let (audio, doc, mut template, info, meta, params, fps) = {
        let slot = lock_session(&state.session)?;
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
    // El preview usa el mismo helper, así que ambos resuelven igual.
    apply_ui_params(&mut template, &params);

    // Cota defensiva: el fps puede venir de un sidecar editado a mano y sin
    // ella el bucle de fotogramas se vuelve de facto infinito.
    let fps = fps.clamp(1, 240);
    let from_ms = (from_s * 1000.0) as i64;
    let to_ms = from_ms + (seconds * 1000.0) as i64;
    let frames_expected = ((to_ms - from_ms) as u128 * fps as u128 / 1000) as u64;

    let cancel = Arc::clone(&state.cancel);
    cancel.store(false, Ordering::Relaxed);

    let out_clone = out.clone();
    let handle = tauri::async_runtime::spawn_blocking(move || -> Result<ClipSummary, String> {
        let skin = Skin::embedded_for(&template.id);
        let spec = export_spec(&params.format, fps);

        let job = kumbia_render::RenderJob {
            audio: std::path::Path::new(&audio),
            lyrics: &doc,
            template: &template,
            spec,
            audio_duration_ms: info.duration_ms,
            from_ms,
            to_ms,
            bpm: meta.bpm.or(info.bpm),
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
            frames_expected,
            elapsed_s: stats.elapsed_s,
            fps: stats.fps(),
            size_bytes,
            warnings: stats.warnings,
        })
    });

    handle
        .await
        .map_err(|e| format!("el render se interrumpió: {e}"))?
}

/// Una línea que pasa del límite, con su corte sugerido.
#[derive(Serialize)]
struct LintItem {
    index: usize,
    chars: usize,
    text: String,
    first: Option<String>,
    second: Option<String>,
    start_ms: i64,
}

/// Resultado de revisar la letra.
#[derive(Serialize)]
struct LintReport {
    total: usize,
    max: u32,
    items: Vec<LintItem>,
}

/// Revisa el largo de las líneas de la canción abierta.
///
/// Misma regla que `kumbia lint` en la consola: `kumbia_core::lyrics::split_line`.
#[tauri::command]
fn lint_lyrics(max: u32, state: State<'_, AppState>) -> Result<LintReport, String> {
    let slot = lock_session(&state.session)?;
    let session = slot.as_ref().ok_or("no hay canción abierta")?;

    let cues: Vec<&kumbia_core::Cue> = session.doc.stanzas.iter().flatten().collect();
    let max = max.clamp(10, 60) as usize;

    let items = cues
        .iter()
        .enumerate()
        .filter(|(_, cue)| cue.text.chars().count() > max)
        .map(|(index, cue)| {
            let (first, second) = match kumbia_core::lyrics::split_line(&cue.text) {
                Some((a, b)) => (Some(a), Some(b)),
                None => (None, None),
            };
            LintItem {
                index,
                chars: cue.text.chars().count(),
                text: cue.text.clone(),
                first,
                second,
                start_ms: cue.start_ms.unwrap_or(0),
            }
        })
        .collect();

    Ok(LintReport {
        total: cues.len(),
        max: max as u32,
        items,
    })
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
fn list_templates() -> Vec<kumbia_render::TemplateOption> {
    kumbia_render::template_catalog()
}

#[tauri::command]
async fn list_fonts() -> Result<kumbia_render::FontCatalog, String> {
    tauri::async_runtime::spawn_blocking(kumbia_render::font_catalog)
        .await
        .map_err(|e| format!("no se pudieron listar las fuentes: {e}"))
}

#[tauri::command]
fn system_check() -> SystemReport {
    match std::process::Command::new("ffmpeg")
        .arg("-version")
        .output()
    {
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
            list_templates,
            list_fonts,
            lint_lyrics,
            set_wordmark,
            system_check
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar la aplicación");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plantillas_embebidas_son_validas_y_tienen_su_piel() {
        for item in kumbia_render::template_catalog() {
            let params = Params {
                template: Some(item.id.clone()),
                format: item.format.clone(),
                ..Params::default()
            };
            let t = parse_template(&params).expect("la plantilla debe parsear");
            assert!(t.validate().is_ok());
            let expected_h = if item.format == "vertical" {
                "1920"
            } else {
                "1080"
            };
            assert!(
                Skin::embedded_for(&t.id).board_svg.contains(expected_h),
                "{} no tiene pizarra para su formato",
                t.id
            );
        }
    }

    #[test]
    fn resoluciones_de_preview_y_exportacion() {
        let p_land = preview_spec("landscape", 800);
        assert_eq!((p_land.width, p_land.height), (800, 450));
        let p_vert = preview_spec("vertical", 450);
        assert_eq!((p_vert.width, p_vert.height), (450, 800));

        let e_land = export_spec("landscape", 30);
        assert_eq!((e_land.width, e_land.height, e_land.fps), (1920, 1080, 30));
        let e_vert = export_spec("vertical", 60);
        assert_eq!((e_vert.width, e_vert.height, e_vert.fps), (1080, 1920, 60));
    }

    #[test]
    fn proyecto_inexistente_o_corrupto_cae_a_metadatos_del_audio() {
        let info = AudioInfo {
            lrc: None,
            container: kumbia_tags::Container::Mp3,
            duration_ms: 120_000,
            bpm: Some(104),
            album: Some("Sentimientos".into()),
            year: Some(1982),
            label: Some("Infopesa".into()),
            catalog: Some("INF-1".into()),
            artwork: None,
            title: Some("Los obreros".into()),
            artist: Some("Grupo Celeste".into()),
        };
        let (loaded, warning) = load_project("no-existe-este-archivo.mp3", &info);
        assert_eq!(loaded.meta.title.as_deref(), Some("Los obreros"));
        assert_eq!(loaded.fps, 30);
        assert!(warning.is_none());
    }

    #[test]
    fn sidecar_corrupto_avisa_y_se_respalda_antes_de_pisarlo() {
        let dir = std::env::temp_dir();
        let audio = dir.join(format!("kumbia-test-{}.mp3", std::process::id()));
        let audio = audio.to_str().unwrap();
        let sidecar = project_path(audio);
        std::fs::write(&sidecar, "{ esto no es json").unwrap();

        let info = AudioInfo {
            lrc: None,
            container: kumbia_tags::Container::Mp3,
            duration_ms: 120_000,
            bpm: None,
            album: None,
            year: None,
            label: None,
            catalog: None,
            artwork: None,
            title: Some("Título del tag".into()),
            artist: None,
        };

        let (loaded, warning) = load_project(audio, &info);
        // Se avisó y se usaron los tags…
        assert!(warning.is_some());
        assert_eq!(loaded.meta.title.as_deref(), Some("Título del tag"));
        // …pero el original dañado sobrevive en el respaldo.
        assert!(sidecar.with_extension("bak").exists());

        std::fs::remove_file(&sidecar).ok();
        std::fs::remove_file(sidecar.with_extension("bak")).ok();
    }

    #[test]
    fn el_export_respeta_el_look_elegido_aunque_el_manifiesto_no_lo_declare() {
        // T3 no declara lyric_style/palette/underline: era el caso que hacía
        // que el preview mostrara Neón y el MP4 saliera con degradado.
        let mut template = kumbia_render::embedded_template("T3").unwrap();
        assert!(template.param_default("lyric_style").is_none());

        let params = Params {
            lyric_style: "neon".into(),
            palette: "fuego".into(),
            underline: "thin".into(),
            ..Params::default()
        };
        apply_ui_params(&mut template, &params);

        let look = kumbia_render::manifest_look(&template);
        assert_eq!(look.look.style, kumbia_render::LyricStyle::Neon);
        assert_eq!(look.look.palette.id, "fuego");
        assert_eq!(look.look.underline, kumbia_render::Underline::Thin);
        assert_eq!(look.ficha, kumbia_render::FichaLevel::Full);
        assert!(look.breathe);
    }
}
