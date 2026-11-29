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
    /// Portada activa: la elegida a mano o la embebida en el audio.
    artwork: Option<Vec<u8>>,
}

/// Parámetros que el usuario puede cambiar sin romper la identidad.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Params {
    /// `full`, `minimal` o `hidden`.
    ficha: String,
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
    /// Resaltado de la línea activa: `wipe` (barrido) o `full` (completo).
    #[serde(default = "default_highlight")]
    highlight: String,
    /// Ruta de una imagen elegida a mano; si falta, se usa la portada del audio.
    #[serde(default)]
    artwork_path: Option<String>,
    /// Punto focal horizontal de la portada (0–1).
    #[serde(default = "default_half")]
    artwork_focus_x: f32,
    /// Punto focal vertical de la portada (0–1).
    #[serde(default = "default_half")]
    artwork_focus_y: f32,
    /// Zoom de la portada; 1.0 cubre la región.
    #[serde(default = "default_one")]
    artwork_zoom: f32,
    /// Paleta del fondo degradado: `auto`, un preset o `manual`.
    #[serde(default = "default_auto")]
    backdrop_palette: String,
    /// Color primario manual del degradado (`auto` usa preset/foto).
    #[serde(default = "default_auto")]
    backdrop_color: String,
    /// Color del resplandor manual (`auto` usa preset/foto).
    #[serde(default = "default_auto")]
    backdrop_glow: String,
    /// Presencia del degradado, de 0.15 a 1.0.
    #[serde(default = "default_backdrop_intensity")]
    backdrop_intensity: f32,
    /// `diagonal`, `vertical`, `horizontal` o `diagonal_inv`.
    #[serde(default = "default_diagonal")]
    backdrop_direction: String,
    /// Multiplicador del tamaño de letra (0.6–1.6).
    #[serde(default = "default_one")]
    lyric_size: f32,
    /// `normal`, `semibold` o `bold`.
    #[serde(default = "default_lyric_weight")]
    lyric_weight: String,
    /// Color manual de la letra (`auto` usa la paleta del estilo).
    #[serde(default = "default_auto")]
    lyric_color: String,
    /// `left`, `center` o `right`.
    #[serde(default = "default_lyric_align")]
    lyric_align: String,
    /// Multiplicador del interlineado (0.8–1.4).
    #[serde(default = "default_one")]
    lyric_line_height: f32,
    /// Bloques visibles a la vez: 1, 2 o 3.
    #[serde(default = "default_lyric_lines")]
    lyric_lines: u32,
    /// Multiplicador del aire entre bloques (0.5–2.0).
    #[serde(default = "default_one")]
    lyric_gap: f32,
    /// Encuadre horizontal independiente del vertical.
    #[serde(default)]
    artwork_h_focus_x: Option<f32>,
    #[serde(default)]
    artwork_h_focus_y: Option<f32>,
    #[serde(default)]
    artwork_h_zoom: Option<f32>,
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

fn default_highlight() -> String {
    "wipe".into()
}

fn default_half() -> f32 {
    0.5
}

fn default_one() -> f32 {
    1.0
}

fn default_auto() -> String {
    "auto".into()
}

fn default_backdrop_intensity() -> f32 {
    0.6
}

fn default_diagonal() -> String {
    "diagonal".into()
}

fn default_lyric_weight() -> String {
    "normal".into()
}

fn default_lyric_align() -> String {
    "center".into()
}

fn default_lyric_lines() -> u32 {
    3
}

fn default_font() -> String {
    "lilita_one".into()
}

impl Default for Params {
    fn default() -> Self {
        Self {
            ficha: "full".into(),
            format: default_format(),
            lyric_style: default_style(),
            palette: default_palette(),
            underline: default_underline(),
            highlight: default_highlight(),
            artwork_path: None,
            artwork_focus_x: default_half(),
            artwork_focus_y: default_half(),
            artwork_zoom: default_one(),
            backdrop_palette: default_auto(),
            backdrop_color: default_auto(),
            backdrop_glow: default_auto(),
            backdrop_intensity: default_backdrop_intensity(),
            backdrop_direction: default_diagonal(),
            lyric_size: default_one(),
            lyric_weight: default_lyric_weight(),
            lyric_color: default_auto(),
            lyric_align: default_lyric_align(),
            lyric_line_height: default_one(),
            lyric_lines: default_lyric_lines(),
            lyric_gap: default_one(),
            artwork_h_focus_x: None,
            artwork_h_focus_y: None,
            artwork_h_zoom: None,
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
    /// Hay una portada disponible (elegida a mano o embebida).
    has_cover: bool,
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

fn wordmark_box(template: &Template) -> RegionBox {
    template
        .region("wordmark")
        .copied()
        .map(|r| RegionBox {
            x: r.x,
            y: r.y,
            w: r.w,
            h: r.h,
        })
        .unwrap_or(RegionBox {
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        })
}

/// Resultado de aplicar parámetros: región del logo y avisos no fatales.
#[derive(Serialize)]
struct ApplyResult {
    wordmark: RegionBox,
    warnings: Vec<String>,
}

/// Resultado de volver una canción a sus valores por defecto.
#[derive(Serialize)]
struct ResetResult {
    meta: Meta,
    params: Params,
    fps: u32,
    /// Si tras el reinicio hay una portada disponible (la del audio).
    has_cover: bool,
    wordmark: RegionBox,
    warnings: Vec<String>,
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

/// Resuelve la portada activa: la elegida a mano o la embebida en el audio.
///
/// Un archivo elegido que ya no se puede leer no rompe la sesión: se avisa y
/// se conserva la portada del audio.
fn resolve_artwork(
    path: Option<&str>,
    embedded: Option<&[u8]>,
) -> (Option<Vec<u8>>, Option<String>) {
    let Some(path) = path.map(str::trim).filter(|p| !p.is_empty()) else {
        return (embedded.map(|b| b.to_vec()), None);
    };
    match std::fs::read(path) {
        Ok(bytes) if !bytes.is_empty() => (Some(bytes), None),
        Ok(_) => (
            embedded.map(|b| b.to_vec()),
            Some(format!(
                "La imagen elegida «{path}» está vacía; se usa la portada del audio."
            )),
        ),
        Err(e) => (
            embedded.map(|b| b.to_vec()),
            Some(format!(
                "No se pudo leer la imagen «{path}»: {e}. Se usa la portada del audio."
            )),
        ),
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
    // Las coordenadas llegan por IPC: se acotan al cuadro y al tamaño real de
    // la región, para que el logo no pueda quedar recortado por el borde.
    let (w, h) = kumbia_render::embedded_template(&template)
        .ok()
        .and_then(|t| t.region("wordmark").map(|r| (r.w, r.h)))
        .unwrap_or((0.06, 0.095));
    let x = x.clamp(0.0, (1.0 - w).max(0.0));
    let y = y.clamp(0.0, (1.0 - h).max(0.0));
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
/// Encuadre que corresponde al formato activo.
///
/// Horizontal y vertical guardan su propio punto focal y zoom: acercar el
/// rostro en 9:16 no debe mover la foto del 16:9. `None` cae al valor legado,
/// que es el que traían los proyectos anteriores.
fn effective_framing(params: &Params) -> (f32, f32, f32) {
    if params.format == "vertical" {
        (
            params.artwork_focus_x,
            params.artwork_focus_y,
            params.artwork_zoom,
        )
    } else {
        (
            params.artwork_h_focus_x.unwrap_or(params.artwork_focus_x),
            params.artwork_h_focus_y.unwrap_or(params.artwork_focus_y),
            params.artwork_h_zoom.unwrap_or(params.artwork_zoom),
        )
    }
}

fn apply_ui_params(template: &mut Template, params: &Params) {
    let choices = [
        (
            "ficha",
            params.ficha.as_str(),
            "Ficha",
            &["full", "minimal", "hidden"][..],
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
            &[
                "chicha", "fuego", "lima", "oceano", "violeta", "dorado", "cine",
            ][..],
        ),
        (
            "underline",
            params.underline.as_str(),
            "Subrayado",
            &["brush", "thin", "none"][..],
        ),
        (
            "highlight",
            params.highlight.as_str(),
            "Resaltado",
            &["wipe", "full"][..],
        ),
        (
            "backdrop_palette",
            params.backdrop_palette.as_str(),
            "Fondo",
            &[
                "auto", "violeta", "azul", "rojo", "naranja", "verde", "neutro", "manual",
            ][..],
        ),
        (
            "backdrop_direction",
            params.backdrop_direction.as_str(),
            "Dirección del fondo",
            &["diagonal", "vertical", "horizontal", "diagonal_inv"][..],
        ),
        (
            "lyric_weight",
            params.lyric_weight.as_str(),
            "Grosor de letra",
            &["normal", "semibold", "bold"][..],
        ),
        (
            "lyric_align",
            params.lyric_align.as_str(),
            "Alineación de letra",
            &["left", "center", "right"][..],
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

    let (focus_x, focus_y, zoom) = effective_framing(params);
    for (key, value, min, max, label) in [
        ("artwork_focus_x", focus_x, 0.0, 1.0, "Encuadre horizontal"),
        ("artwork_focus_y", focus_y, 0.0, 1.0, "Encuadre vertical"),
        ("artwork_zoom", zoom, 1.0, 3.0, "Zoom de portada"),
        (
            "backdrop_intensity",
            params.backdrop_intensity.clamp(0.15, 1.0),
            0.15,
            1.0,
            "Intensidad del fondo",
        ),
        (
            "lyric_size",
            params.lyric_size.clamp(0.6, 1.6),
            0.6,
            1.6,
            "Tamaño de letra",
        ),
        (
            "lyric_line_height",
            params.lyric_line_height.clamp(0.8, 1.4),
            0.8,
            1.4,
            "Interlineado",
        ),
        (
            "lyric_lines",
            params.lyric_lines.clamp(1, 3) as f32,
            1.0,
            3.0,
            "Líneas visibles",
        ),
        (
            "lyric_gap",
            params.lyric_gap.clamp(0.5, 2.0),
            0.5,
            2.0,
            "Aire entre bloques",
        ),
    ] {
        template.params.insert(
            key.to_string(),
            kumbia_core::ParamSpec {
                kind: kumbia_core::template::ParamKind::Number { min, max },
                default: serde_json::json!(value),
                label: label.to_string(),
            },
        );
    }

    // Los colores no son una lista cerrada: se validan al renderizar. El tipo
    // `choice` sin opciones solo documenta que la ventana los elige.
    for (key, value, label) in [
        (
            "backdrop_color",
            params.backdrop_color.as_str(),
            "Color del fondo",
        ),
        (
            "backdrop_glow",
            params.backdrop_glow.as_str(),
            "Color del resplandor",
        ),
        (
            "lyric_color",
            params.lyric_color.as_str(),
            "Color de la letra",
        ),
    ] {
        template.params.insert(
            key.to_string(),
            kumbia_core::ParamSpec {
                kind: kumbia_core::template::ParamKind::Choice {
                    options: Vec::new(),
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

/// Parámetros de fábrica para una plantilla y un formato.
///
/// Conserva el diseño elegido y vuelve cada ajuste al valor declarado por su
/// manifiesto; los que el manifiesto no declara caen a [`Params::default`].
/// La portada elegida a mano, el encuadre y el fps también vuelven al inicio.
fn default_params_for(template: &Template, format: &str) -> Params {
    let mut params = Params {
        format: format.to_string(),
        template: Some(template.id.clone()),
        ..Params::default()
    };

    let text = |key: &str| {
        template
            .param_default(key)
            .and_then(|value| value.as_str())
            .map(str::to_string)
    };
    if let Some(value) = text("ficha") {
        params.ficha = value;
    }
    if let Some(value) = text("font") {
        params.font = value;
    }
    if let Some(value) = text("lyric_style") {
        params.lyric_style = value;
    }
    if let Some(value) = text("palette") {
        params.palette = value;
    }
    if let Some(value) = text("underline") {
        params.underline = value;
    }
    if let Some(value) = text("highlight") {
        params.highlight = value;
    }
    if let Some(value) = text("backdrop_palette") {
        params.backdrop_palette = value;
    }
    if let Some(value) = text("backdrop_color") {
        params.backdrop_color = value;
    }
    if let Some(value) = text("backdrop_glow") {
        params.backdrop_glow = value;
    }
    if let Some(value) = text("backdrop_direction") {
        params.backdrop_direction = value;
    }
    if let Some(value) = text("lyric_weight") {
        params.lyric_weight = value;
    }
    if let Some(value) = text("lyric_color") {
        params.lyric_color = value;
    }
    if let Some(value) = text("lyric_align") {
        params.lyric_align = value;
    }

    let number = |key: &str| {
        template
            .param_default(key)
            .and_then(serde_json::Value::as_f64)
    };
    if let Some(value) = number("backdrop_intensity") {
        params.backdrop_intensity = value as f32;
    }
    if let Some(value) = number("lyric_size") {
        params.lyric_size = value as f32;
    }
    if let Some(value) = number("lyric_line_height") {
        params.lyric_line_height = value as f32;
    }
    if let Some(value) = number("lyric_gap") {
        params.lyric_gap = value as f32;
    }
    if let Some(value) = template
        .param_default("lyric_lines")
        .and_then(serde_json::Value::as_u64)
    {
        params.lyric_lines = value.clamp(1, 3) as u32;
    }

    // Portada, encuadre y fps: los valores de la primera apertura.
    params.artwork_path = None;
    params.artwork_focus_x = default_half();
    params.artwork_focus_y = default_half();
    params.artwork_zoom = default_one();
    params.artwork_h_focus_x = None;
    params.artwork_h_focus_y = None;
    params.artwork_h_zoom = None;
    params
}

/// Escribe el sidecar del proyecto de forma atómica.
fn write_project(audio: &str, meta: &Meta, params: &Params, fps: u32) -> Result<(), String> {
    let file = ProjectFile {
        schema: 1,
        meta: meta.clone(),
        params: params.clone(),
        fps,
    };
    let json = serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?;
    let target = project_path(audio);
    let tmp = target.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &target).map_err(|e| e.to_string())
}

#[allow(clippy::too_many_arguments)]
fn build_preview(
    doc: &LyricDoc,
    template: &Template,
    info: &AudioInfo,
    artwork: Option<&[u8]>,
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
    .with_wipe(look.wipe)
    .with_artwork_framing(
        look.artwork_focus_x,
        look.artwork_focus_y,
        look.artwork_zoom,
    )
    .with_gradient(look.gradient.clone())
    .with_lyric_layout(look.lyric_layout.clone())
    .with_media(meta, artwork);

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
        let (mut saved, mut sidecar_warning) = load_project(&path, &info);
        let template = parse_template(&saved.params)?;
        let peaks =
            kumbia_render::waveform::analyze(std::path::Path::new(&path), 220).unwrap_or_default();

        // La portada elegida a mano gana; si no se puede leer, se avisa y se
        // conserva la del audio para no dejar el proyecto sin imagen.
        let (artwork, artwork_warning) = resolve_artwork(
            saved.params.artwork_path.as_deref(),
            info.artwork.as_deref(),
        );
        if let Some(msg) = artwork_warning {
            saved.params.artwork_path = None;
            sidecar_warning = Some(match sidecar_warning {
                Some(prev) => format!("{prev} {msg}"),
                None => msg,
            });
        }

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
            artwork.as_deref(),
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
            has_cover: artwork.is_some(),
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
            artwork,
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
                    session.artwork.as_deref(),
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

/// Compone el fotograma actual con el logo en una posición provisional.
///
/// Solo mueve el logo del compositor en memoria: el ajuste se persiste al
/// soltar, con `set_wordmark`.
#[tauri::command]
async fn preview_wordmark(
    x: f32,
    y: f32,
    t_ms: i64,
    state: State<'_, AppState>,
) -> Result<tauri::ipc::Response, String> {
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<tauri::ipc::Response, String> {
        let mut slot = lock_session(&session_lock)?;
        let session = slot.as_mut().ok_or("no hay canción abierta")?;
        let (w, h) = session
            .template
            .region("wordmark")
            .map(|r| (r.w, r.h))
            .unwrap_or((0.06, 0.095));
        if !session.preview.move_wordmark(x, y, w, h) {
            return Err("la plantilla no tiene logo para mover".into());
        }
        let raster = session.preview.compose(t_ms.max(0));
        let png = raster
            .pixmap
            .encode_png()
            .map_err(|e| format!("no se pudo codificar el fotograma: {e}"))?;
        Ok(tauri::ipc::Response::new(png))
    })
    .await
    .map_err(|e| format!("no se pudo previsualizar el logo: {e}"))?
}

/// Reconstruye la previsualización con parámetros nuevos y guarda el proyecto.
#[tauri::command]
async fn apply_params(
    params: Params,
    meta: Meta,
    fps: u32,
    state: State<'_, AppState>,
) -> Result<ApplyResult, String> {
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<ApplyResult, String> {
        let mut slot = lock_session(&session_lock)?;
        let session = slot.as_mut().ok_or("no hay canción abierta")?;

        let mut params = params;
        params.artwork_focus_x = params.artwork_focus_x.clamp(0.0, 1.0);
        params.artwork_focus_y = params.artwork_focus_y.clamp(0.0, 1.0);
        params.artwork_zoom = params.artwork_zoom.clamp(1.0, 3.0);

        session.template = parse_template(&params)?;

        // La portada activa puede ser la elegida a mano o la del audio. Se
        // resuelve antes de reconstruir el compositor y se guarda en la sesión
        // para que el export use exactamente la misma imagen que el preview.
        let (artwork, artwork_warning) = resolve_artwork(
            params.artwork_path.as_deref(),
            session.info.artwork.as_deref(),
        );
        if artwork_warning.is_some() {
            params.artwork_path = None;
        }
        session.artwork = artwork;

        session.preview = build_preview(
            &session.doc,
            &session.template,
            &session.info,
            session.artwork.as_deref(),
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

        write_project(&session.audio, &meta, &params, fps)?;

        // La ventana necesita la región resuelta para colocar el recuadro del
        // logo: si cambia el formato o la plantilla, no puede seguir usando la
        // región del diseño anterior.
        let wordmark = session
            .template
            .region("wordmark")
            .copied()
            .map(|r| RegionBox {
                x: r.x,
                y: r.y,
                w: r.w,
                h: r.h,
            })
            .unwrap_or(RegionBox {
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            });

        let warnings = artwork_warning.into_iter().collect();
        Ok(ApplyResult { wordmark, warnings })
    })
    .await
    .map_err(|e| format!("no se pudieron aplicar los parámetros: {e}"))?
}

/// Vuelve la canción abierta a los valores por defecto de su plantilla.
///
/// Conserva canción, letra, formato y diseño; reinicia estilos, ficha, portada,
/// encuadre, fps y la posición manual del logo de esa plantilla. Los metadatos
/// vuelven a los tags del audio.
#[tauri::command]
async fn reset_project(state: State<'_, AppState>) -> Result<ResetResult, String> {
    if state.exporting.load(Ordering::Acquire) {
        return Err("no se puede restablecer mientras se exporta".into());
    }

    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<ResetResult, String> {
        let mut slot = lock_session(&session_lock)?;
        let session = slot.as_mut().ok_or("no hay canción abierta")?;

        let format = session.params.format.clone();
        let template_id = resolve_template_id(&session.params).to_string();

        // El logo movido es global por plantilla: se borra solo el de esta, para
        // que el reinicio de una canción no altere diseños que no se están viendo.
        let mut saved_positions = overrides::load();
        if saved_positions.remove(&template_id).is_some() {
            overrides::save(&saved_positions)
                .map_err(|e| format!("no se pudo restablecer el logo: {e}"))?;
        }

        let params = default_params_for(&session.template, &format);
        let meta = session.info.meta();
        let (artwork, artwork_warning) = resolve_artwork(None, session.info.artwork.as_deref());
        let template = parse_template(&params)?;

        session.template = template;
        session.artwork = artwork;
        session.params = params.clone();
        session.meta = meta.clone();
        session.fps = 30;
        session.preview = build_preview(
            &session.doc,
            &session.template,
            &session.info,
            session.artwork.as_deref(),
            &session.peaks,
            &params,
            &meta,
            session.preview_width,
        )?;
        write_project(&session.audio, &meta, &params, 30)?;

        Ok(ResetResult {
            meta,
            params,
            fps: 30,
            has_cover: session.artwork.is_some(),
            wordmark: wordmark_box(&session.template),
            warnings: artwork_warning.into_iter().collect(),
        })
    })
    .await
    .map_err(|e| format!("no se pudieron restablecer los valores: {e}"))?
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
    let (audio, doc, mut template, info, meta, params, fps, artwork) = {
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
            s.artwork.clone(),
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
            artwork: artwork.as_deref(),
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
            preview_wordmark,
            apply_params,
            reset_project,
            export_clip,
            cancel_export,
            list_templates,
            list_fonts,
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
    fn restablecer_usa_los_defaults_de_la_plantilla_y_conserva_el_diseno() {
        let lyrics = kumbia_render::embedded_template("LYRICS_H_DER").unwrap();
        let params = default_params_for(&lyrics, "landscape");
        assert_eq!(params.format, "landscape");
        assert_eq!(params.template.as_deref(), Some("LYRICS_H_DER"));
        assert_eq!(params.font, "righteous");
        assert_eq!(params.lyric_style, "solid");
        assert_eq!(params.palette, "cine");
        assert_eq!(params.underline, "none");
        assert_eq!(params.ficha, "full");
        assert_eq!(params.lyric_size, 1.0);
        assert_eq!(params.lyric_lines, 3);
        assert_eq!(params.artwork_path, None);
        assert!(params.artwork_h_focus_x.is_none());

        let vertical = kumbia_render::embedded_template("T3").unwrap();
        let params = default_params_for(&vertical, "vertical");
        assert_eq!(params.format, "vertical");
        assert_eq!(params.template.as_deref(), Some("T3"));
    }

    #[test]
    fn restablecer_sin_defaults_del_manifiesto_cae_a_los_de_la_app() {
        let t1 = kumbia_render::embedded_template("T1").unwrap();
        let params = default_params_for(&t1, "landscape");
        assert_eq!(params.font, "lilita_one");
        assert_eq!(params.lyric_style, "gradient");
        assert_eq!(params.palette, "chicha");
        assert_eq!(params.underline, "brush");
        assert_eq!(params.highlight, "wipe");
        assert_eq!(params.backdrop_palette, "auto");
        assert_eq!(params.lyric_align, "center");
        assert_eq!(params.lyric_lines, 3);
        assert_eq!(params.artwork_focus_x, 0.5);
        assert_eq!(params.artwork_focus_y, 0.5);
        assert_eq!(params.artwork_zoom, 1.0);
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
        assert!(kumbia_render::manifest_look(&template).wipe);

        let params = Params {
            lyric_style: "neon".into(),
            palette: "fuego".into(),
            underline: "thin".into(),
            highlight: "full".into(),
            artwork_focus_x: 0.25,
            artwork_focus_y: 0.75,
            artwork_zoom: 1.5,
            backdrop_palette: "violeta".into(),
            ..Params::default()
        };
        apply_ui_params(&mut template, &params);

        let look = kumbia_render::manifest_look(&template);
        assert_eq!(look.look.style, kumbia_render::LyricStyle::Neon);
        assert_eq!(look.look.palette.id, "fuego");
        assert_eq!(look.look.underline, kumbia_render::Underline::Thin);
        assert_eq!(look.ficha, kumbia_render::FichaLevel::Full);
        assert!(!look.breathe);
        assert!(!look.wipe);
        assert_eq!(look.artwork_focus_x, 0.25);
        assert_eq!(look.artwork_focus_y, 0.75);
        assert_eq!(look.artwork_zoom, 1.5);
        assert_eq!(look.gradient.palette, "violeta");
    }

    #[test]
    fn el_encuadre_de_cada_formato_es_independiente() {
        let horizontal = Params {
            format: "landscape".into(),
            artwork_focus_x: 0.4,
            artwork_focus_y: 0.6,
            artwork_zoom: 1.2,
            artwork_h_focus_x: Some(0.2),
            artwork_h_focus_y: Some(0.8),
            artwork_h_zoom: Some(2.2),
            ..Params::default()
        };
        assert_eq!(effective_framing(&horizontal), (0.2, 0.8, 2.2));

        let vertical = Params {
            format: "vertical".into(),
            ..horizontal
        };
        assert_eq!(effective_framing(&vertical), (0.4, 0.6, 1.2));
    }

    #[test]
    fn la_tipografia_y_el_fondo_elegidos_llegan_al_look() {
        let mut template = kumbia_render::embedded_template("LYRICS_H_DER").unwrap();
        let params = Params {
            lyric_size: 1.3,
            lyric_weight: "bold".into(),
            lyric_color: "#FFD166".into(),
            lyric_align: "right".into(),
            lyric_line_height: 1.2,
            lyric_lines: 2,
            lyric_gap: 1.5,
            backdrop_palette: "manual".into(),
            backdrop_color: "#1B0B33".into(),
            backdrop_glow: "#FF7A29".into(),
            backdrop_intensity: 0.9,
            backdrop_direction: "horizontal".into(),
            ..Params::default()
        };
        apply_ui_params(&mut template, &params);

        let look = kumbia_render::manifest_look(&template);
        assert_eq!(look.lyric_layout.scale, 1.3);
        assert_eq!(look.lyric_layout.weight, kumbia_render::LyricWeight::Bold);
        assert_eq!(look.lyric_layout.color.as_deref(), Some("#FFD166"));
        assert_eq!(look.lyric_layout.align, kumbia_core::TextAlign::Right);
        assert_eq!(look.lyric_layout.line_height, 1.2);
        assert_eq!(look.lyric_layout.lines, 2);
        assert_eq!(look.lyric_layout.gap, 1.5);
        assert_eq!(look.gradient.palette, "manual");
        assert_eq!(look.gradient.color.as_deref(), Some("#1B0B33"));
        assert_eq!(look.gradient.glow.as_deref(), Some("#FF7A29"));
        assert_eq!(look.gradient.intensity, 0.9);
        assert_eq!(
            look.gradient.direction,
            kumbia_render::GradientDirection::Horizontal
        );
    }

    #[test]
    fn la_portada_elegida_gana_y_si_falta_cae_a_la_embebida() {
        let path = std::env::temp_dir().join(format!("kumbia-cover-{}.png", std::process::id()));
        std::fs::write(&path, [1u8, 2, 3, 4]).unwrap();
        let (artwork, warning) = resolve_artwork(path.to_str(), Some(&[9u8, 9, 9]));
        assert_eq!(artwork, Some(vec![1, 2, 3, 4]));
        assert!(warning.is_none());

        let (fallback, warning) =
            resolve_artwork(Some("no-existe-esta-portada.png"), Some(&[9u8, 9, 9]));
        assert_eq!(fallback, Some(vec![9, 9, 9]));
        assert!(warning.is_some());

        let (embedded, warning) = resolve_artwork(None, Some(&[7u8, 7]));
        assert_eq!(embedded, Some(vec![7, 7]));
        assert!(warning.is_none());

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn el_cierre_tiene_permiso_para_destruir_la_ventana() {
        // `onCloseRequested` destruye la ventana por dentro; sin este permiso
        // la X no cierra nada y el proceso queda vivo.
        let caps = include_str!("../capabilities/default.json");
        assert!(
            caps.contains("core:window:allow-destroy"),
            "falta core:window:allow-destroy en las capacidades"
        );
    }
}
