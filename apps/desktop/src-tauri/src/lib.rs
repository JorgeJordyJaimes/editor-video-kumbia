//! Ventana de Editor de Video Kumbia.
//!
//! Alcance del paso 6: previsualización sobre el cabezal, edición de la ficha,
//! parámetros de plantilla, autoguardado del proyecto y exportación con progreso
//! y cancelación.
//!
//! La regla sigue siendo la misma: la UI **no implementa reglas**. Pide, muestra
//! y espera; todo lo que se ve viene calculado desde los crates.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::{Emitter, State};

use kumbia_core::lrc;
use kumbia_core::{LyricDoc, Meta, RenderSpec, Template};
use kumbia_render::overrides;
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

/// De dónde sale la letra que se está usando.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
enum LyricsSource {
    /// Letra guardada en el tag del audio.
    #[default]
    Tag,
    /// Letra escrita o corregida en la app, guardada en el sidecar.
    Manual,
}

impl LyricsSource {
    fn as_str(self) -> &'static str {
        match self {
            Self::Tag => "tag",
            Self::Manual => "manual",
        }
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
    /// Imagen del disco editorial: la elegida a mano o la embebida.
    badge: Option<Vec<u8>>,
    /// Logotipo personalizado del canal; `None` usa el de la plantilla o el oficial.
    logo: Option<Vec<u8>>,
    /// Composición y salida de cada formato.
    format_profiles: FormatProfiles,
    /// Letra original del tag, si existe.
    tag_lrc: Option<String>,
    /// Líneas del tag con fines manuales, si el archivo las trae.
    tag_lines: Option<Vec<EditorLine>>,
    /// Letra manual guardada en el sidecar, si existe.
    manual_lrc: Option<String>,
    manual_lines: Option<Vec<EditorLine>>,
    /// Cuál de las dos se está usando.
    lyrics_source: LyricsSource,
    /// Líneas seleccionadas, ya resueltas.
    lyrics_lines: Vec<EditorLine>,
    /// LRC seleccionado, ya resuelto.
    lyrics_text: String,
}

/// Perfil de una familia: tipografía + aspecto (estilo, paleta, subrayado y
/// bloque de fondo). Los campos de aspecto son opcionales porque los sidecars
/// escritos antes del contrato no los traen; `None` = sembrar desde `params`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct TypeProfile {
    font: String,
    weight: String,
    size: f32,
    color: String,
    align: String,
    lines: u32,
    #[serde(default)]
    lyric_style: Option<String>,
    #[serde(default)]
    palette: Option<String>,
    #[serde(default)]
    underline: Option<String>,
    #[serde(default)]
    backdrop_palette: Option<String>,
    #[serde(default)]
    backdrop_color: Option<String>,
    #[serde(default)]
    backdrop_glow: Option<String>,
    #[serde(default)]
    backdrop_intensity: Option<f32>,
    #[serde(default)]
    backdrop_direction: Option<String>,
}

/// Perfiles por familia como mapa abierto: una cuarta familia persiste sin
/// tocar el modelo. Clave ausente = esa familia todavía no tiene preferencias.
type FamilyTypeProfiles = BTreeMap<String, TypeProfile>;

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
    /// Identificador de la fuente para la letra (`lilita_one`, `sora`, `montserrat`, `system:Arial`, ...).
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
    /// Oculta la portada: ni la elegida ni la del audio.
    #[serde(default)]
    artwork_none: bool,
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
    /// Imagen del disco/insignia de la familia Editorial.
    #[serde(default)]
    badge_path: Option<String>,
    /// Logo propio para la esquina superior de Editorial; `null` usa el oficial.
    #[serde(default)]
    editorial_logo_path: Option<String>,
    #[serde(default = "default_true")]
    editorial_show_logo: bool,
    #[serde(default = "default_one")]
    editorial_logo_scale: f32,
    /// Centro horizontal del logo editorial, en fracción del ancho.
    #[serde(default = "default_logo_x")]
    editorial_logo_x: f32,
    /// Centro vertical del logo editorial, en fracción del alto.
    #[serde(default = "default_logo_y")]
    editorial_logo_y: f32,
    /// El usuario ajustó tamaño o posición del logo. `false` = de fábrica.
    #[serde(default)]
    logo_customized: bool,
    /// Desplazamiento vertical de la letra editorial, en fracción del alto.
    #[serde(default = "default_lyric_offset")]
    editorial_lyric_offset: f32,
    /// Variación editorial: una de las nueve, o `manual`.
    #[serde(default = "default_editorial_palette")]
    editorial_palette: String,
    /// Colores manuales de la familia Editorial.
    #[serde(default = "default_auto")]
    editorial_bg: String,
    #[serde(default = "default_auto")]
    editorial_support: String,
    #[serde(default = "default_auto")]
    editorial_accent: String,
    #[serde(default = "default_true")]
    editorial_show_artist: bool,
    /// Texto propio sobre la foto; vacío usa el nombre del artista.
    #[serde(default)]
    editorial_photo_text: String,
    /// Muestra el texto sobre la foto en plantillas que no son Editorial.
    #[serde(default)]
    photo_text_enabled: bool,
    /// Desplazamiento horizontal del texto sobre la foto, en fracción del ancho.
    #[serde(default)]
    photo_text_offset_x: f32,
    /// Desplazamiento vertical del texto sobre la foto, en fracción del alto.
    #[serde(default)]
    photo_text_offset_y: f32,
    #[serde(default = "default_true")]
    editorial_show_cover: bool,
    #[serde(default = "default_one")]
    editorial_cover_scale: f32,
    /// Centro horizontal de la imagen editorial, en fracción del ancho.
    #[serde(default = "default_cover_x")]
    editorial_cover_x: f32,
    /// Centro vertical de la imagen editorial, en fracción del alto.
    #[serde(default = "default_cover_y")]
    editorial_cover_y: f32,
    /// Multiplicador del título junto a la barra editorial.
    #[serde(default = "default_one")]
    editorial_title_scale: f32,
    /// Multiplicador del artista junto a la barra editorial.
    #[serde(default = "default_one")]
    editorial_artist_scale: f32,
    /// Multiplicador de la línea de tiempo editorial.
    #[serde(default = "default_one")]
    editorial_timeline_scale: f32,
    /// Tamaños de los tres metadatos, independientes por formato.
    #[serde(default = "default_one")]
    editorial_meta_h_album: f32,
    #[serde(default = "default_one")]
    editorial_meta_h_label: f32,
    #[serde(default = "default_one")]
    editorial_meta_h_year: f32,
    #[serde(default = "default_one")]
    editorial_meta_v_album: f32,
    #[serde(default = "default_one")]
    editorial_meta_v_label: f32,
    #[serde(default = "default_one")]
    editorial_meta_v_year: f32,
    /// Desplazamiento del grupo de pista, en fracción del lienzo.
    #[serde(default)]
    meta_group_x: f32,
    #[serde(default)]
    meta_group_y: f32,
    /// Pantalla final compartida por todas las plantillas.
    #[serde(default)]
    end_screen_enabled: bool,
    #[serde(default = "default_end_duration")]
    end_screen_duration: f32,
    /// Cierre exclusivo de TikTok, solo vertical.
    #[serde(default)]
    tiktok_end_screen_enabled: bool,
    #[serde(default = "default_end_duration")]
    tiktok_end_screen_duration: f32,
    /// Animación de suscripción dentro del cierre de YouTube.
    #[serde(default = "default_true")]
    end_screen_show_subscribe_video: bool,
    #[serde(default = "default_end_message")]
    end_screen_message: String,
    #[serde(default = "default_end_cta")]
    end_screen_cta: String,
    #[serde(default = "default_true")]
    end_screen_show_logo: bool,
    #[serde(default = "default_true")]
    end_screen_show_message: bool,
    #[serde(default = "default_true")]
    end_screen_show_cta: bool,
    #[serde(default = "default_true")]
    end_screen_show_zones: bool,
    #[serde(default = "default_true")]
    end_screen_audio_fade: bool,
    #[serde(default = "default_end_transition")]
    end_screen_transition: String,
    #[serde(default = "default_end_bg")]
    end_screen_bg: String,
    #[serde(default = "default_end_text")]
    end_screen_text: String,
    #[serde(default = "default_end_accent")]
    end_screen_accent: String,
    #[serde(default = "default_end_video_label")]
    end_screen_video_label: String,
    #[serde(default = "default_end_playlist_label")]
    end_screen_playlist_label: String,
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
    /// Espaciado entre caracteres, en píxeles (-6–6).
    #[serde(default = "default_neg_one")]
    lyric_tracking: f32,
    /// Encuadre horizontal independiente del vertical.
    #[serde(default)]
    artwork_h_focus_x: Option<f32>,
    #[serde(default)]
    artwork_h_focus_y: Option<f32>,
    #[serde(default)]
    artwork_h_zoom: Option<f32>,
    /// Preferencias por familia —tipografía, aspecto y fondo—, persistidas
    /// con el proyecto como mapa abierto.
    #[serde(default)]
    family_profiles: FamilyTypeProfiles,
    /// Marcas del fragmento; `None` deja que la ventana use 0 / duración.
    #[serde(default)]
    clip_from: Option<f32>,
    #[serde(default)]
    clip_to: Option<f32>,
}

/// Ajustes de composición y salida de un formato.
///
/// Horizontal y vertical guardan su propia copia: cambiar de formato no arrastra
/// tamaños, posición de letra, colores, cierre ni recorte. La canción, la letra,
/// los metadatos, la tipografía y los archivos de imagen/logo son compartidos.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct FormatSnapshot {
    #[serde(default)]
    params: Params,
    #[serde(default = "default_fps")]
    fps: u32,
}

type FormatProfiles = BTreeMap<String, FormatSnapshot>;

fn default_fps() -> u32 {
    30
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

fn default_lyric_offset() -> f32 {
    0.0
}

fn default_logo_x() -> f32 {
    0.11
}

fn default_logo_y() -> f32 {
    0.08
}

fn default_cover_x() -> f32 {
    0.4375
}

fn default_cover_y() -> f32 {
    0.2475
}

fn default_neg_one() -> f32 {
    -1.0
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

fn default_true() -> bool {
    true
}

fn default_editorial_palette() -> String {
    "referencia".into()
}

fn default_font() -> String {
    "lilita_one".into()
}

fn default_end_duration() -> f32 {
    6.0
}

fn default_end_message() -> String {
    "Mira el video completo con letra en el canal".into()
}

fn default_end_cta() -> String {
    "Suscríbete para más".into()
}

fn default_end_transition() -> String {
    "fade".into()
}

fn default_end_bg() -> String {
    "#101010".into()
}

fn default_end_text() -> String {
    "#F4EFE2".into()
}

fn default_end_accent() -> String {
    "#C6F24B".into()
}

fn default_end_video_label() -> String {
    "Video recomendado".into()
}

fn default_end_playlist_label() -> String {
    "Lista de reproducción".into()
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
            artwork_none: false,
            artwork_focus_x: default_half(),
            artwork_focus_y: default_half(),
            artwork_zoom: default_one(),
            backdrop_palette: default_auto(),
            backdrop_color: default_auto(),
            backdrop_glow: default_auto(),
            backdrop_intensity: default_backdrop_intensity(),
            backdrop_direction: default_diagonal(),
            badge_path: None,
            editorial_logo_path: None,
            editorial_show_logo: true,
            editorial_logo_scale: default_one(),
            editorial_logo_x: default_logo_x(),
            editorial_logo_y: default_logo_y(),
            logo_customized: false,
            editorial_lyric_offset: default_lyric_offset(),
            editorial_palette: default_editorial_palette(),
            editorial_bg: default_auto(),
            editorial_support: default_auto(),
            editorial_accent: default_auto(),
            editorial_show_artist: true,
            editorial_photo_text: String::new(),
            photo_text_enabled: false,
            photo_text_offset_x: 0.0,
            photo_text_offset_y: 0.0,
            editorial_show_cover: true,
            editorial_cover_scale: default_one(),
            editorial_cover_x: default_cover_x(),
            editorial_cover_y: default_cover_y(),
            editorial_title_scale: default_one(),
            editorial_artist_scale: default_one(),
            editorial_timeline_scale: default_one(),
            editorial_meta_h_album: default_one(),
            editorial_meta_h_label: default_one(),
            editorial_meta_h_year: default_one(),
            editorial_meta_v_album: default_one(),
            editorial_meta_v_label: default_one(),
            editorial_meta_v_year: default_one(),
            meta_group_x: 0.0,
            meta_group_y: 0.0,
            end_screen_enabled: false,
            end_screen_duration: default_end_duration(),
            tiktok_end_screen_enabled: false,
            tiktok_end_screen_duration: default_end_duration(),
            end_screen_show_subscribe_video: true,
            end_screen_message: default_end_message(),
            end_screen_cta: default_end_cta(),
            end_screen_show_logo: true,
            end_screen_show_message: true,
            end_screen_show_cta: true,
            end_screen_show_zones: true,
            end_screen_audio_fade: true,
            end_screen_transition: default_end_transition(),
            end_screen_bg: default_end_bg(),
            end_screen_text: default_end_text(),
            end_screen_accent: default_end_accent(),
            end_screen_video_label: default_end_video_label(),
            end_screen_playlist_label: default_end_playlist_label(),
            lyric_size: default_one(),
            lyric_weight: default_lyric_weight(),
            lyric_color: default_auto(),
            lyric_align: default_lyric_align(),
            lyric_line_height: default_one(),
            lyric_lines: default_lyric_lines(),
            lyric_gap: default_one(),
            lyric_tracking: default_neg_one(),
            artwork_h_focus_x: None,
            artwork_h_focus_y: None,
            artwork_h_zoom: None,
            family_profiles: FamilyTypeProfiles::default(),
            clip_from: None,
            clip_to: None,
            template: Some("T1_POLAROID".into()),
            font: default_font(),
        }
    }
}

/// Versión del archivo de proyecto que escribe esta app.
const PROJECT_FILE_SCHEMA: u32 = 3;

/// Archivo de proyecto que se guarda junto al audio.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProjectFile {
    schema: u32,
    meta: Meta,
    params: Params,
    fps: u32,
    /// Composición y salida independientes por formato.
    #[serde(default)]
    format_profiles: FormatProfiles,
    /// LRC escrito o corregido en la app. El audio y sus tags no se tocan.
    #[serde(default)]
    manual_lyrics: Option<String>,
    /// Líneas completas, con fines manuales y separadores de estrofa.
    #[serde(default)]
    manual_lines: Option<Vec<EditorLine>>,
    #[serde(default)]
    lyrics_source: LyricsSource,
}

/// Una línea del editor de letra.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct EditorLine {
    text: String,
    start_ms: Option<i64>,
    /// Fin manual. `None` deja que el motor lo calcule contra la línea siguiente.
    #[serde(default)]
    end_ms: Option<i64>,
    /// Fin efectivo (manual o automático), solo de salida hacia la ventana.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    effective_end_ms: Option<i64>,
    /// Separador de estrofa; no se puede marcar.
    blank: bool,
}

/// Un cambio del plan de cierre de huecos.
#[derive(Debug, Clone, Serialize)]
struct GapChange {
    index: usize,
    /// `start` o `end`.
    target: &'static str,
    from: Option<i64>,
    to: i64,
}

/// Plan completo que la ventana muestra antes de aplicar.
#[derive(Debug, Clone, Serialize)]
struct GapPlan {
    lines: Vec<EditorLine>,
    changes: Vec<GapChange>,
    large_gaps: Vec<usize>,
    unresolved: Vec<usize>,
}

const GAP_MS: i64 = 20;
const MAX_GAP_MS: i64 = 1_000;

fn line_is_content(line: &EditorLine) -> bool {
    !line.text.trim().is_empty() && (!line.blank || is_note_line(line))
}

fn is_note_line(line: &EditorLine) -> bool {
    line.blank && line.text.trim() == "♪"
}

fn has_start(line: &EditorLine) -> bool {
    line.start_ms.is_some_and(|start| start >= 0)
}

/// Exige que la primera línea tenga inicio y final manuales antes de cerrar
/// huecos: es el ancla desde la que se derivan los inicios siguientes.
fn anchor_gap_error(lines: &[EditorLine]) -> Option<String> {
    let Some(first) = lines.iter().find(|line| line_is_content(line)) else {
        return Some("No hay líneas de letra para cerrar huecos.".into());
    };
    if first.start_ms.is_some() && first.end_ms.is_some() {
        None
    } else {
        Some(
            "Para cerrar huecos, marca el inicio y el final de la primera línea de la letra."
                .into(),
        )
    }
}

fn orphan_end_count(lines: &[EditorLine]) -> usize {
    lines
        .iter()
        .filter(|line| line_is_content(line) && line.end_ms.is_some() && !has_start(line))
        .count()
}

fn orphan_end_message(count: usize) -> String {
    if count == 1 {
        "Hay 1 línea con final pero sin inicio. Usa «Cerrar huecos» o marca su inicio antes de guardar.".into()
    } else {
        format!(
            "Hay {count} líneas con final pero sin inicio. Usa «Cerrar huecos» o marca su inicio antes de guardar."
        )
    }
}

/// Deriva inicios desde los finales y cierra huecos cortos sin tocar los inicios
/// que el usuario ya marcó. Es una función pura: recibe una copia y devuelve un
/// plan; no modifica el vector que le pasó el llamador.
fn close_gaps(mut lines: Vec<EditorLine>) -> GapPlan {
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

/// Estado completo del editor de letra para la ventana.
#[derive(Serialize)]
struct LyricsState {
    lines: Vec<EditorLine>,
    lyrics: String,
    source: String,
    has_tag: bool,
    has_manual: bool,
    verses: usize,
    synced: usize,
    stanzas: usize,
    first_line: Option<String>,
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
    /// El audio trae una portada embebida, aunque el proyecto la oculte.
    has_audio_cover: bool,
    /// Hay una imagen de disco disponible para la familia Editorial.
    has_badge: bool,
    verses: usize,
    synced: usize,
    stanzas: usize,
    first_line: Option<String>,
    meta: Meta,
    params: Params,
    fps: u32,
    /// Composición y salida de cada formato.
    format_profiles: FormatProfiles,
    audio_bpm: Option<u32>,
    /// Fuente de la letra activa: `tag` o `manual`.
    lyrics_source: String,
    has_tag_lyrics: bool,
    has_manual_lyrics: bool,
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

/// Resultado de aplicar parámetros: región del logo y avisos no fatales.
#[derive(Serialize)]
struct ApplyResult {
    wordmark: RegionBox,
    warnings: Vec<String>,
}

/// Resultado de escribir la letra en los tags del audio.
#[derive(Serialize)]
struct TagSaveResult {
    state: LyricsState,
    backup: String,
    /// El archivo de audio tenía tiempos y se limpiaron.
    audio_cleared: bool,
}

/// Resultado de volver una canción a sus valores por defecto.
#[derive(Serialize)]
struct ResetResult {
    meta: Meta,
    params: Params,
    fps: u32,
    /// Instantáneas de composición y salida por formato.
    format_profiles: FormatProfiles,
    /// Si tras el reinicio hay una portada disponible (la del audio).
    has_cover: bool,
    has_badge: bool,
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
        schema: PROJECT_FILE_SCHEMA,
        meta: info.meta(),
        params: Params::default(),
        fps: 30,
        format_profiles: FormatProfiles::new(),
        manual_lyrics: None,
        manual_lines: None,
        lyrics_source: LyricsSource::Tag,
    };
    let path = project_path(audio);
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return (fallback, None);
    };
    match serde_json::from_str::<ProjectFile>(&raw) {
        Ok(file) if (1..=PROJECT_FILE_SCHEMA).contains(&file.schema) => (file, None),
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

fn has_text(value: &Option<String>) -> bool {
    value.as_deref().is_some_and(|text| !text.trim().is_empty())
}

/// Decide qué LRC se usa y devuelve su fuente efectiva.
///
/// La preferencia guardada manda, salvo que esa fuente ya no exista: un audio
/// sin tag no puede quedarse apuntando a una letra vacía.
#[cfg(test)]
fn select_lyrics(
    tag: &Option<String>,
    manual: &Option<String>,
    preferred: LyricsSource,
) -> (LyricsSource, String) {
    if preferred == LyricsSource::Manual && has_text(manual) {
        return (LyricsSource::Manual, manual.clone().unwrap_or_default());
    }
    if has_text(tag) {
        return (LyricsSource::Tag, tag.clone().unwrap_or_default());
    }
    if has_text(manual) {
        return (LyricsSource::Manual, manual.clone().unwrap_or_default());
    }
    (preferred, String::new())
}

/// Convierte un LRC (o texto plano) a líneas del editor.
fn lines_from_lrc(text: &str) -> Vec<EditorLine> {
    let doc = lrc::parse(text);
    let mut lines = Vec::new();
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

fn timestamp(ms: i64) -> String {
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
fn without_times(lines: &[EditorLine]) -> Vec<EditorLine> {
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
fn lrc_from_lines(lines: &[EditorLine]) -> String {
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
            if rows.last().is_some_and(|row| !row.is_empty()) {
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
fn doc_from_lines(lines: &[EditorLine]) -> LyricDoc {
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

fn has_lines(lines: &[EditorLine]) -> bool {
    lines.iter().any(line_is_content)
}

fn parse_sync_lines(json: &str) -> Option<Vec<EditorLine>> {
    let lines: Vec<EditorLine> = serde_json::from_str(json).ok()?;
    has_lines(&lines).then_some(lines)
}

fn select_lines(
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
fn with_effective_ends(mut lines: Vec<EditorLine>, doc: &LyricDoc) -> Vec<EditorLine> {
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

fn selected_lines_view(session: &Session) -> Vec<EditorLine> {
    with_effective_ends(session.lyrics_lines.clone(), &session.doc)
}

fn set_selected_lyrics(session: &mut Session, source: LyricsSource, lines: Vec<EditorLine>) {
    session.lyrics_source = source;
    session.lyrics_lines = lines;
    session.lyrics_text = lrc_from_lines(&session.lyrics_lines);
    session.doc = doc_from_lines(&session.lyrics_lines);
}

fn lyrics_view(session: &Session) -> LyricsState {
    LyricsState {
        lines: selected_lines_view(session),
        lyrics: session.lyrics_text.clone(),
        source: session.lyrics_source.as_str().to_string(),
        has_tag: session.tag_lines.as_ref().is_some_and(|l| has_lines(l))
            || has_text(&session.tag_lrc),
        has_manual: session.manual_lines.as_ref().is_some_and(|l| has_lines(l))
            || has_text(&session.manual_lrc),
        verses: session.doc.len(),
        synced: session
            .doc
            .stanzas
            .iter()
            .flatten()
            .filter(|cue| cue.is_synced())
            .count(),
        stanzas: session.doc.stanzas.len(),
        first_line: session
            .doc
            .stanzas
            .first()
            .and_then(|stanza| stanza.first())
            .map(|cue| cue.text.clone()),
    }
}

fn resolve_template_id(params: &Params) -> &str {
    match params.template.as_deref().map(str::trim) {
        Some(id) if !id.is_empty() => id,
        _ if params.format == "vertical" => "T3",
        _ => "T1_POLAROID",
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

/// Portada de la canción: una imagen elegida, la del audio o ninguna.
///
/// `hidden` gana sobre todo lo demás: el usuario pidió quitar la imagen y el
/// proyecto debe seguir sin ella aunque el audio traiga una portada.
fn resolve_song_artwork(
    path: Option<&str>,
    embedded: Option<&[u8]>,
    hidden: bool,
) -> (Option<Vec<u8>>, Option<String>) {
    if hidden {
        return (None, None);
    }
    resolve_artwork(path, embedded)
}

/// Resuelve el logotipo editorial: propio si existe, oficial en caso contrario.
fn resolve_editorial_logo(path: Option<&str>) -> (Option<Vec<u8>>, Option<String>) {
    let Some(path) = path.map(str::trim).filter(|p| !p.is_empty()) else {
        return (None, None);
    };
    match std::fs::read(path) {
        Ok(bytes) if !bytes.is_empty() => (Some(bytes), None),
        Ok(_) => (
            None,
            Some(format!(
                "El logo «{path}» está vacío; se usa el logo de la plantilla o del canal."
            )),
        ),
        Err(e) => (
            None,
            Some(format!(
                "No se pudo leer el logo «{path}»: {e}. Se usa el logo de la plantilla o del canal."
            )),
        ),
    }
}

/// Posición del logo que el usuario fijó a mano, en coordenadas 0-1.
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
                "T1_POLAROID"
            };
            kumbia_render::embedded_template(fallback)
        })
        .map_err(|e| e.to_string())?;

    // Compatibilidad: el ajuste global viejo solo aplica mientras el proyecto
    // no tenga su propio logo ajustado.
    if !params.logo_customized {
        overrides::apply(&mut template);
    }

    Ok(template)
}

/// Borra la posición global vieja del logo para una plantilla.
///
/// Solo se usa al restablecer el logo: el ajuste nuevo vive en el proyecto.
#[tauri::command]
fn clear_wordmark(template: String) -> Result<(), String> {
    let mut map = overrides::load();
    if map.remove(&template).is_some() {
        overrides::save(&map).map_err(|e| e.to_string())?;
    }
    Ok(())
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
        // El preview no pasa por x264; este CRF solo completa el contrato.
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
        crf: kumbia_core::EXPORT_CRF,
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
            &[
                "normal",
                "regular",
                "medium",
                "semibold",
                "bold",
                "extrabold",
                "black",
            ][..],
        ),
        (
            "lyric_align",
            params.lyric_align.as_str(),
            "Alineación de letra",
            &["left", "center", "right"][..],
        ),
        (
            "editorial_palette",
            params.editorial_palette.as_str(),
            "Variación editorial",
            &[
                "variacion_1",
                "variacion_2",
                "variacion_3",
                "variacion_4",
                "variacion_5",
                "variacion_6",
                "variacion_7",
                "variacion_8",
                "referencia",
                "manual",
            ][..],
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
    // Un logo de fábrica usa la posición calibrada en el manifiesto. Los
    // `editorial_logo_*` viejos del sidecar solo mandan cuando el usuario los
    // tocó o eligió un logo propio.
    let keep_factory_logo = !params.logo_customized
        && params.editorial_logo_path.is_none()
        && template.region("wordmark").is_some();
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
        (
            "lyric_tracking",
            params.lyric_tracking.clamp(-6.0, 6.0),
            -6.0,
            6.0,
            "Espaciado de letra",
        ),
        (
            "editorial_cover_scale",
            params.editorial_cover_scale.clamp(0.6, 1.4),
            0.6,
            1.4,
            "Tamaño de la imagen",
        ),
        (
            "editorial_cover_x",
            params.editorial_cover_x.clamp(0.0, 1.0),
            0.0,
            1.0,
            "Posición horizontal de la imagen",
        ),
        (
            "editorial_cover_y",
            params.editorial_cover_y.clamp(0.0, 1.0),
            0.0,
            1.0,
            "Posición vertical de la imagen",
        ),
        (
            "editorial_logo_scale",
            params.editorial_logo_scale.clamp(0.5, 1.4),
            0.5,
            1.4,
            "Tamaño del logo",
        ),
        (
            "editorial_logo_x",
            params.editorial_logo_x.clamp(0.0, 1.0),
            0.0,
            1.0,
            "Posición horizontal del logo",
        ),
        (
            "editorial_logo_y",
            params.editorial_logo_y.clamp(0.0, 1.0),
            0.0,
            1.0,
            "Posición vertical del logo",
        ),
        (
            "editorial_lyric_offset",
            params.editorial_lyric_offset.clamp(-0.4, 0.4),
            -0.4,
            0.4,
            "Posición de la letra",
        ),
        (
            "editorial_title_scale",
            params.editorial_title_scale.clamp(0.6, 1.6),
            0.6,
            1.6,
            "Tamaño del título",
        ),
        (
            "editorial_artist_scale",
            params.editorial_artist_scale.clamp(0.6, 1.6),
            0.6,
            1.6,
            "Tamaño del artista",
        ),
        (
            "editorial_timeline_scale",
            params.editorial_timeline_scale.clamp(0.6, 1.6),
            0.6,
            1.6,
            "Tamaño de la línea de tiempo",
        ),
        (
            "editorial_meta_album",
            if params.format == "vertical" {
                params.editorial_meta_v_album
            } else {
                params.editorial_meta_h_album
            }
            .clamp(0.6, 1.6),
            0.6,
            1.6,
            "Tamaño del álbum",
        ),
        (
            "editorial_meta_label",
            if params.format == "vertical" {
                params.editorial_meta_v_label
            } else {
                params.editorial_meta_h_label
            }
            .clamp(0.6, 1.6),
            0.6,
            1.6,
            "Tamaño del sello",
        ),
        (
            "editorial_meta_year",
            if params.format == "vertical" {
                params.editorial_meta_v_year
            } else {
                params.editorial_meta_h_year
            }
            .clamp(0.6, 1.6),
            0.6,
            1.6,
            "Tamaño del año",
        ),
        (
            "meta_group_x",
            params.meta_group_x.clamp(-0.5, 0.5),
            -0.5,
            0.5,
            "Posición horizontal del grupo",
        ),
        (
            "meta_group_y",
            params.meta_group_y.clamp(-0.5, 0.5),
            -0.5,
            0.5,
            "Posición vertical del grupo",
        ),
        (
            "photo_text_offset_x",
            params.photo_text_offset_x.clamp(-1.0, 1.0),
            -1.0,
            1.0,
            "Posición horizontal del texto sobre la foto",
        ),
        (
            "photo_text_offset_y",
            params.photo_text_offset_y.clamp(-1.0, 1.0),
            -1.0,
            1.0,
            "Posición vertical del texto sobre la foto",
        ),
    ] {
        if keep_factory_logo
            && matches!(
                key,
                "editorial_logo_scale" | "editorial_logo_x" | "editorial_logo_y"
            )
        {
            continue;
        }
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
        (
            "editorial_bg",
            params.editorial_bg.as_str(),
            "Fondo editorial",
        ),
        (
            "editorial_support",
            params.editorial_support.as_str(),
            "Apoyo editorial",
        ),
        (
            "editorial_accent",
            params.editorial_accent.as_str(),
            "Acento editorial",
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

    // Pantalla final: parámetros globales que la ventana inyecta en cualquier
    // plantilla. Los textos y colores libres usan `choice` sin opciones.
    template.params.insert(
        "end_screen_duration".into(),
        kumbia_core::ParamSpec {
            kind: kumbia_core::template::ParamKind::Number {
                min: 2.0,
                max: 20.0,
            },
            default: serde_json::json!(params.end_screen_duration.clamp(2.0, 20.0)),
            label: "Duración del cierre".into(),
        },
    );
    template.params.insert(
        "tiktok_end_screen_duration".into(),
        kumbia_core::ParamSpec {
            kind: kumbia_core::template::ParamKind::Number {
                min: 2.0,
                max: 20.0,
            },
            default: serde_json::json!(params.tiktok_end_screen_duration.clamp(2.0, 20.0)),
            label: "Duración del cierre de TikTok".into(),
        },
    );
    for (key, value, label) in [
        (
            "end_screen_enabled",
            params.end_screen_enabled,
            "Incluir pantalla final",
        ),
        (
            "tiktok_end_screen_enabled",
            params.tiktok_end_screen_enabled,
            "Incluir cierre de TikTok",
        ),
        (
            "end_screen_show_subscribe_video",
            params.end_screen_show_subscribe_video,
            "Mostrar animación de suscripción",
        ),
        (
            "end_screen_show_logo",
            params.end_screen_show_logo,
            "Mostrar logo",
        ),
        (
            "end_screen_show_message",
            params.end_screen_show_message,
            "Mostrar mensaje",
        ),
        (
            "end_screen_show_cta",
            params.end_screen_show_cta,
            "Mostrar llamada",
        ),
        (
            "end_screen_show_zones",
            params.end_screen_show_zones,
            "Mostrar zonas de YouTube",
        ),
        (
            "end_screen_audio_fade",
            params.end_screen_audio_fade,
            "Fundir audio",
        ),
    ] {
        template.params.insert(
            key.to_string(),
            kumbia_core::ParamSpec {
                kind: kumbia_core::template::ParamKind::Bool,
                default: serde_json::json!(value),
                label: label.to_string(),
            },
        );
    }
    for (key, value, label) in [
        (
            "end_screen_message",
            params.end_screen_message.as_str(),
            "Mensaje del cierre",
        ),
        (
            "end_screen_cta",
            params.end_screen_cta.as_str(),
            "Llamada a la acción",
        ),
        (
            "end_screen_transition",
            params.end_screen_transition.as_str(),
            "Transición del cierre",
        ),
        (
            "end_screen_bg",
            params.end_screen_bg.as_str(),
            "Fondo del cierre",
        ),
        (
            "end_screen_text",
            params.end_screen_text.as_str(),
            "Texto del cierre",
        ),
        (
            "end_screen_accent",
            params.end_screen_accent.as_str(),
            "Acento del cierre",
        ),
        (
            "end_screen_video_label",
            params.end_screen_video_label.as_str(),
            "Zona de video",
        ),
        (
            "end_screen_playlist_label",
            params.end_screen_playlist_label.as_str(),
            "Zona de lista",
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

    for (key, value, label) in [
        (
            "editorial_show_artist",
            params.editorial_show_artist,
            "Mostrar artista",
        ),
        (
            "photo_text_enabled",
            params.photo_text_enabled,
            "Mostrar texto sobre la foto",
        ),
        (
            "editorial_show_cover",
            params.editorial_show_cover,
            "Mostrar imagen",
        ),
        (
            "editorial_show_logo",
            params.editorial_show_logo,
            "Mostrar logotipo",
        ),
    ] {
        template.params.insert(
            key.to_string(),
            kumbia_core::ParamSpec {
                kind: kumbia_core::template::ParamKind::Bool,
                default: serde_json::json!(value),
                label: label.to_string(),
            },
        );
    }

    // Texto libre de la foto editorial. Se modela como elección sin opciones,
    // igual que la tipografía: el valor lo pone la ventana.
    template.params.insert(
        "editorial_photo_text".into(),
        kumbia_core::ParamSpec {
            kind: kumbia_core::template::ParamKind::Choice {
                options: Vec::new(),
            },
            default: serde_json::json!(params.editorial_photo_text),
            label: "Texto sobre la foto".into(),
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
    if let Some(value) = text("editorial_palette") {
        params.editorial_palette = value;
    }
    if let Some(value) = text("editorial_bg") {
        params.editorial_bg = value;
    }
    if let Some(value) = text("editorial_support") {
        params.editorial_support = value;
    }
    if let Some(value) = text("editorial_accent") {
        params.editorial_accent = value;
    }
    if let Some(value) = template
        .param_default("editorial_show_artist")
        .and_then(serde_json::Value::as_bool)
    {
        params.editorial_show_artist = value;
    }
    if let Some(value) = template
        .param_default("editorial_show_cover")
        .and_then(serde_json::Value::as_bool)
    {
        params.editorial_show_cover = value;
    }
    if let Some(value) = template
        .param_default("editorial_show_logo")
        .and_then(serde_json::Value::as_bool)
    {
        params.editorial_show_logo = value;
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
    if let Some(value) = number("editorial_cover_scale") {
        params.editorial_cover_scale = value as f32;
    }
    if let Some(value) = number("editorial_cover_x") {
        params.editorial_cover_x = value as f32;
    }
    if let Some(value) = number("editorial_cover_y") {
        params.editorial_cover_y = value as f32;
    }
    if let Some(value) = number("editorial_logo_scale") {
        params.editorial_logo_scale = value as f32;
    }
    if let Some(value) = number("editorial_logo_x") {
        params.editorial_logo_x = value as f32;
    }
    if let Some(value) = number("editorial_logo_y") {
        params.editorial_logo_y = value as f32;
    }
    if let Some(value) = number("editorial_lyric_offset") {
        params.editorial_lyric_offset = value as f32;
    }
    if let Some(value) = number("lyric_line_height") {
        params.lyric_line_height = value as f32;
    }
    if let Some(value) = number("lyric_gap") {
        params.lyric_gap = value as f32;
    }
    if let Some(value) = number("lyric_tracking") {
        params.lyric_tracking = value as f32;
    }
    if let Some(value) = template
        .param_default("lyric_lines")
        .and_then(serde_json::Value::as_u64)
    {
        params.lyric_lines = value.clamp(1, 3) as u32;
    }

    // Portada, encuadre y fps: los valores de la primera apertura.
    params.artwork_path = None;
    params.badge_path = None;
    params.artwork_focus_x = default_half();
    params.artwork_focus_y = default_half();
    params.artwork_zoom = default_one();
    params.artwork_h_focus_x = None;
    params.artwork_h_focus_y = None;
    params.artwork_h_zoom = None;
    params
}

fn template_default_f32(template: &Template, key: &str, fallback: f32) -> f32 {
    template
        .param_default(key)
        .and_then(serde_json::Value::as_f64)
        .map(|value| value as f32)
        .unwrap_or(fallback)
}

/// Los tres controles retirados de Letra vuelven al valor del manifiesto.
fn reset_removed_lyric_params(params: &mut Params, template: &Template) {
    params.lyric_line_height = template_default_f32(template, "lyric_line_height", 1.0);
    params.lyric_gap = template_default_f32(template, "lyric_gap", 1.0);
    params.lyric_tracking = template_default_f32(template, "lyric_tracking", -1.0);
}

/// Copia lo que pertenece a la canción y a la identidad, no a la composición.
fn share_params(target: &mut Params, source: &Params) {
    target.artwork_path = source.artwork_path.clone();
    target.artwork_none = source.artwork_none;
    target.badge_path = source.badge_path.clone();
    target.editorial_logo_path = source.editorial_logo_path.clone();
    target.font = source.font.clone();
    target.editorial_photo_text = source.editorial_photo_text.clone();
    target.photo_text_enabled = source.photo_text_enabled;
    target.lyric_weight = source.lyric_weight.clone();
    target.lyric_size = source.lyric_size;
    target.lyric_color = source.lyric_color.clone();
    target.lyric_align = source.lyric_align.clone();
    target.lyric_lines = source.lyric_lines;
    target.lyric_line_height = source.lyric_line_height;
    target.lyric_gap = source.lyric_gap;
    target.lyric_tracking = source.lyric_tracking;
    target.family_profiles = source.family_profiles.clone();
}

fn counterpart_format(format: &str) -> &'static str {
    if format == "vertical" {
        "landscape"
    } else {
        "vertical"
    }
}

fn counterpart_template_id(params: &Params) -> String {
    let id = resolve_template_id(params);
    kumbia_render::template_catalog()
        .iter()
        .find(|template| template.id == id)
        .map(|template| template.counterpart.clone())
        .unwrap_or_else(|| {
            if params.format == "vertical" {
                "T1_POLAROID".to_string()
            } else {
                "T3".to_string()
            }
        })
}

/// Garantiza una instantánea por formato y mantiene sincronizados los datos
/// compartidos. La instantánea del formato activo sale de `params`.
fn ensure_format_profiles(
    params: &Params,
    fps: u32,
    mut profiles: FormatProfiles,
) -> FormatProfiles {
    let current = params.format.clone();
    let other = counterpart_format(&current).to_string();

    for (format, snapshot) in profiles.iter_mut() {
        snapshot.params.format = format.clone();
        if let Ok(template) =
            kumbia_render::embedded_template(resolve_template_id(&snapshot.params))
        {
            reset_removed_lyric_params(&mut snapshot.params, &template);
        }
        share_params(&mut snapshot.params, params);
    }

    let mut current_params = params.clone();
    if let Ok(template) = kumbia_render::embedded_template(resolve_template_id(params)) {
        reset_removed_lyric_params(&mut current_params, &template);
    }
    profiles.insert(
        current,
        FormatSnapshot {
            params: current_params,
            fps,
        },
    );

    if let std::collections::btree_map::Entry::Vacant(entry) = profiles.entry(other) {
        let counterpart = counterpart_template_id(params);
        if let Ok(template) = kumbia_render::embedded_template(&counterpart) {
            let mut other_params = default_params_for(&template, entry.key());
            share_params(&mut other_params, params);
            reset_removed_lyric_params(&mut other_params, &template);
            entry.insert(FormatSnapshot {
                params: other_params,
                fps: default_fps(),
            });
        }
    }

    profiles
}

/// Escribe el sidecar del proyecto de forma atómica.
#[allow(clippy::too_many_arguments)]
fn write_project(
    audio: &str,
    meta: &Meta,
    params: &Params,
    fps: u32,
    format_profiles: &FormatProfiles,
    manual_lyrics: Option<&str>,
    manual_lines: Option<&[EditorLine]>,
    lyrics_source: LyricsSource,
) -> Result<(), String> {
    let file = ProjectFile {
        schema: PROJECT_FILE_SCHEMA,
        meta: meta.clone(),
        params: params.clone(),
        fps,
        format_profiles: format_profiles.clone(),
        manual_lyrics: manual_lyrics.map(str::to_string),
        manual_lines: manual_lines.map(<[EditorLine]>::to_vec),
        lyrics_source,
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
    badge: Option<&[u8]>,
    logo: Option<&[u8]>,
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
        skin.fonts_for_roles(&[
            &look.lyric_font,
            &look.title_font,
            &look.meta_font,
            &look.ui_font,
        ]),
        spec,
        &template,
        doc,
        info.duration_ms,
        &skin,
    )
    .map_err(|e| e.to_string())?
    .with_bpm(meta.bpm.or(info.bpm))
    .with_lyric_font(look.lyric_font)
    .with_cinematic_fonts(look.title_font, look.meta_font, look.ui_font)
    .with_options(look.ficha, look.breathe)
    .with_look(look.look)
    .with_wipe(look.wipe)
    .with_artwork_framing(
        look.artwork_focus_x,
        look.artwork_focus_y,
        look.artwork_zoom,
    )
    .with_gradient(look.gradient.clone())
    .with_editorial(look.editorial.clone())
    .with_editorial_logo(logo)
    .with_lyric_layout(look.lyric_layout.clone())
    .with_meta_offset(look.meta_offset_x, look.meta_offset_y)
    .with_media(meta, artwork, badge)
    .with_end_screen(
        look.end_screen.clone(),
        (info.duration_ms - look.end_screen.duration_ms).max(0),
    );

    if !peaks.is_empty() {
        renderer = renderer.with_waveform(peaks.to_vec());
    }
    Ok(renderer)
}

/// Reconstruye la previsualización con la letra y parámetros actuales.
fn refresh_preview(session: &mut Session) -> Result<(), String> {
    session.preview = build_preview(
        &session.doc,
        &session.template,
        &session.info,
        session.artwork.as_deref(),
        session.badge.as_deref(),
        session.logo.as_deref(),
        &session.peaks,
        &session.params,
        &session.meta,
        session.preview_width,
    )?;
    Ok(())
}

#[tauri::command]
async fn open_audio(path: String, state: State<'_, AppState>) -> Result<ProjectView, String> {
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<ProjectView, String> {
        let info = kumbia_tags::FileStore
            .read(std::path::Path::new(&path))
            .map_err(|e| e.to_string())?;

        let (mut saved, mut sidecar_warning) = load_project(&path, &info);
        let tag_lrc = info.lrc.clone().filter(|text| !text.trim().is_empty());
        let tag_lines = info
            .sync_json
            .as_deref()
            .and_then(parse_sync_lines)
            .or_else(|| tag_lrc.as_deref().map(lines_from_lrc));
        let manual_lrc = saved
            .manual_lyrics
            .clone()
            .filter(|text| !text.trim().is_empty());
        let manual_lines = saved
            .manual_lines
            .clone()
            .filter(|lines| has_lines(lines))
            .or_else(|| manual_lrc.as_deref().map(lines_from_lrc));
        let (lyrics_source, lyrics_lines) =
            select_lines(&tag_lines, &manual_lines, saved.lyrics_source);
        let lyrics_text = lrc_from_lines(&lyrics_lines);
        let doc = doc_from_lines(&lyrics_lines);
        saved.manual_lyrics = manual_lrc.clone();
        saved.manual_lines = manual_lines.clone();
        saved.lyrics_source = lyrics_source;
        let template = parse_template(&saved.params)?;
        let peaks =
            kumbia_render::waveform::analyze(std::path::Path::new(&path), 220).unwrap_or_default();

        // La portada elegida a mano gana; si no se puede leer, se avisa y se
        // conserva la del audio para no dejar el proyecto sin imagen.
        let (artwork, artwork_warning) = resolve_song_artwork(
            saved.params.artwork_path.as_deref(),
            info.artwork.as_deref(),
            saved.params.artwork_none,
        );
        if let Some(msg) = artwork_warning {
            saved.params.artwork_path = None;
            sidecar_warning = Some(match sidecar_warning {
                Some(prev) => format!("{prev} {msg}"),
                None => msg,
            });
        }
        let (badge, badge_warning) =
            resolve_artwork(saved.params.badge_path.as_deref(), info.artwork.as_deref());
        if let Some(msg) = badge_warning {
            saved.params.badge_path = None;
            sidecar_warning = Some(match sidecar_warning {
                Some(prev) => format!("{prev} {msg}"),
                None => msg,
            });
        }
        let (logo, logo_warning) =
            resolve_editorial_logo(saved.params.editorial_logo_path.as_deref());
        if let Some(msg) = logo_warning {
            saved.params.editorial_logo_path = None;
            sidecar_warning = Some(match sidecar_warning {
                Some(prev) => format!("{prev} {msg}"),
                None => msg,
            });
        }

        reset_removed_lyric_params(&mut saved.params, &template);
        let format_profiles =
            ensure_format_profiles(&saved.params, saved.fps, saved.format_profiles.clone());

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
            badge.as_deref(),
            logo.as_deref(),
            &peaks,
            &saved.params,
            &saved.meta,
            1200,
        )?;

        let view = ProjectView {
            path: path.clone(),
            title: info.title.clone(),
            duration_ms: info.duration_ms,
            has_lyrics: has_lines(&lyrics_lines),
            has_cover: artwork.is_some(),
            has_audio_cover: info.artwork.is_some(),
            has_badge: badge.is_some(),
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
            format_profiles: format_profiles.clone(),
            audio_bpm: info.bpm,
            lyrics_source: lyrics_source.as_str().to_string(),
            has_tag_lyrics: tag_lines.as_ref().is_some_and(|l| has_lines(l)),
            has_manual_lyrics: manual_lines.as_ref().is_some_and(|l| has_lines(l)),
            marks_ms,
            wordmark: preview
                .wordmark_box()
                .map(|(x, y, w, h)| RegionBox { x, y, w, h })
                .or_else(|| {
                    template.regions.get("wordmark").map(|r| RegionBox {
                        x: r.x,
                        y: r.y,
                        w: r.w,
                        h: r.h,
                    })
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
            badge,
            logo,
            format_profiles,
            tag_lrc,
            tag_lines,
            manual_lrc,
            manual_lines,
            lyrics_source,
            lyrics_lines,
            lyrics_text,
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
    end_ms: Option<i64>,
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
                    session.badge.as_deref(),
                    session.logo.as_deref(),
                    &session.peaks,
                    &session.params,
                    &session.meta,
                    requested,
                )?;
                session.preview_width = requested;
            }
        }
        if let Some(end_ms) = end_ms {
            let vertical = session.template.format.height > session.template.format.width;
            let start = if vertical {
                end_ms.max(0) + 1_000
            } else {
                end_ms.max(0) - session.preview.end_screen_duration_ms()
            };
            session.preview.set_end_screen_start(start.max(0));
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
/// `x` e `y` son el centro normalizado del logo. Solo mueve el compositor en
/// memoria: el ajuste se persiste al soltar, cuando la ventana guarda el
/// proyecto con las nuevas coordenadas.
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
        if !session.preview.move_wordmark(x, y) {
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

#[tauri::command]
async fn lyrics_state(state: State<'_, AppState>) -> Result<LyricsState, String> {
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<LyricsState, String> {
        let slot = lock_session(&session_lock)?;
        let session = slot.as_ref().ok_or("no hay canción abierta")?;
        Ok(lyrics_view(session))
    })
    .await
    .map_err(|e| format!("no se pudo leer la letra: {e}"))?
}

/// Convierte texto pegado (LRC o plano) en líneas editables.
#[tauri::command]
fn parse_lyrics_text(text: String) -> Vec<EditorLine> {
    lines_from_lrc(&text)
}

/// Propone un corte en dos líneas equilibrado (puntuación, conectores, centro).
#[tauri::command]
fn split_line_text(text: String) -> Option<(String, String)> {
    kumbia_core::lyrics::split_line(&text)
}

/// Calcula el plan de «Cerrar huecos» sin tocar el proyecto.
#[tauri::command]
fn plan_close_gaps(lines: Vec<EditorLine>) -> Result<GapPlan, String> {
    let plan = close_gaps(lines);
    if let Some(message) = anchor_gap_error(&plan.lines) {
        return Err(message);
    }
    Ok(plan)
}

/// Guarda la letra manual, reconstruye la previsualización y persiste el sidecar.
#[tauri::command]
async fn apply_manual_lyrics(
    mut lines: Vec<EditorLine>,
    state: State<'_, AppState>,
) -> Result<LyricsState, String> {
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<LyricsState, String> {
        let mut slot = lock_session(&session_lock)?;
        let session = slot.as_mut().ok_or("no hay canción abierta")?;

        for line in &mut lines {
            if let Some(start) = line.start_ms {
                line.start_ms = (start >= 0).then(|| start.clamp(0, session.info.duration_ms));
            }
            if let Some(end) = line.end_ms {
                line.end_ms = (end >= 0).then(|| end.clamp(0, session.info.duration_ms));
            }
            if matches!((line.start_ms, line.end_ms), (Some(start), Some(end)) if end <= start) {
                line.end_ms = None;
            }
            line.effective_end_ms = None;
        }
        let orphans = orphan_end_count(&lines);
        if orphans > 0 {
            return Err(orphan_end_message(orphans));
        }
        let lrc = lrc_from_lines(&lines);
        session.manual_lrc = if lrc.trim().is_empty() {
            None
        } else {
            Some(lrc)
        };
        session.manual_lines = if has_lines(&lines) {
            Some(lines.clone())
        } else {
            None
        };
        let (source, selected) = select_lines(
            &session.tag_lines,
            &session.manual_lines,
            LyricsSource::Manual,
        );
        set_selected_lyrics(session, source, selected);
        refresh_preview(session)?;
        write_project(
            &session.audio,
            &session.meta,
            &session.params,
            session.fps,
            &session.format_profiles,
            session.manual_lrc.as_deref(),
            session.manual_lines.as_deref(),
            session.lyrics_source,
        )?;
        Ok(lyrics_view(session))
    })
    .await
    .map_err(|e| format!("no se pudo guardar la letra: {e}"))?
}

/// Cambia entre la letra del tag y la manual sin borrar ninguna de las dos.
#[tauri::command]
async fn set_lyrics_source(
    source: String,
    state: State<'_, AppState>,
) -> Result<LyricsState, String> {
    let preferred = match source.as_str() {
        "tag" => LyricsSource::Tag,
        "manual" => LyricsSource::Manual,
        other => return Err(format!("fuente de letra desconocida: {other}")),
    };
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<LyricsState, String> {
        let mut slot = lock_session(&session_lock)?;
        let session = slot.as_mut().ok_or("no hay canción abierta")?;

        let lines = match preferred {
            LyricsSource::Tag if session.tag_lines.as_ref().is_some_and(|l| has_lines(l)) => {
                session.tag_lines.clone().unwrap_or_default()
            }
            LyricsSource::Manual if session.manual_lines.as_ref().is_some_and(|l| has_lines(l)) => {
                session.manual_lines.clone().unwrap_or_default()
            }
            LyricsSource::Tag => return Err("el audio no tiene letra en el tag".into()),
            LyricsSource::Manual => return Err("todavía no hay una letra manual".into()),
        };
        set_selected_lyrics(session, preferred, lines);
        refresh_preview(session)?;
        write_project(
            &session.audio,
            &session.meta,
            &session.params,
            session.fps,
            &session.format_profiles,
            session.manual_lrc.as_deref(),
            session.manual_lines.as_deref(),
            session.lyrics_source,
        )?;
        Ok(lyrics_view(session))
    })
    .await
    .map_err(|e| format!("no se pudo cambiar la letra: {e}"))?
}

#[tauri::command]
async fn read_lrc_file(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::read_to_string(&path).map_err(|e| format!("no se pudo leer «{path}»: {e}"))
    })
    .await
    .map_err(|e| format!("no se pudo leer el LRC: {e}"))?
}

#[tauri::command]
async fn export_lrc(path: String, state: State<'_, AppState>) -> Result<(), String> {
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let slot = lock_session(&session_lock)?;
        let session = slot.as_ref().ok_or("no hay canción abierta")?;
        if session.lyrics_text.trim().is_empty() {
            return Err("no hay letra para exportar".into());
        }
        let orphans = orphan_end_count(&session.lyrics_lines);
        if orphans > 0 {
            return Err(orphan_end_message(orphans));
        }
        std::fs::write(&path, &session.lyrics_text)
            .map_err(|e| format!("no se pudo escribir «{path}»: {e}"))
    })
    .await
    .map_err(|e| format!("no se pudo exportar el LRC: {e}"))?
}

/// Escribe la letra y los tiempos en los tags del audio, con respaldo previo.
#[tauri::command]
async fn write_audio_tags(state: State<'_, AppState>) -> Result<TagSaveResult, String> {
    if state.exporting.load(Ordering::Acquire) {
        return Err("no se puede escribir el audio mientras se exporta".into());
    }
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<TagSaveResult, String> {
        let mut slot = lock_session(&session_lock)?;
        let session = slot.as_mut().ok_or("no hay canción abierta")?;

        if !has_lines(&session.lyrics_lines) {
            return Err("no hay letra para escribir".into());
        }
        let orphans = orphan_end_count(&session.lyrics_lines);
        if orphans > 0 {
            return Err(orphan_end_message(orphans));
        }
        let synced = session
            .lyrics_lines
            .iter()
            .any(|line| !line.blank && line.start_ms.is_some());
        if !synced {
            return Err("marca al menos una línea antes de guardar en el audio".into());
        }

        // El JSON del audio guarda también los fines efectivos, no solo los
        // manuales: así el archivo conserva lo que se ve en pantalla.
        let lines = with_effective_ends(session.lyrics_lines.clone(), &session.doc);
        let lrc = lrc_from_lines(&lines);
        let json = serde_json::to_string(&lines).map_err(|e| e.to_string())?;
        let backup = kumbia_tags::FileStore
            .write_editor_tags(std::path::Path::new(&session.audio), &lrc, Some(&json))
            .map_err(|e| e.to_string())?;

        session.tag_lrc = Some(lrc);
        session.tag_lines = Some(lines.clone());
        set_selected_lyrics(session, LyricsSource::Tag, lines);
        refresh_preview(session)?;
        write_project(
            &session.audio,
            &session.meta,
            &session.params,
            session.fps,
            &session.format_profiles,
            session.manual_lrc.as_deref(),
            session.manual_lines.as_deref(),
            session.lyrics_source,
        )?;

        Ok(TagSaveResult {
            state: lyrics_view(session),
            backup: backup.display().to_string(),
            audio_cleared: true,
        })
    })
    .await
    .map_err(|e| format!("no se pudo escribir la letra en el audio: {e}"))?
}

/// Borra todos los tiempos de la letra activa y, si los tiene, del audio.
///
/// Conserva el texto, los separadores y el resto de los metadatos. La copia que
/// no está activa (tag o sidecar) no se toca salvo que sea el propio audio, que
/// se limpia cuando tiene marcas de tiempo.
#[tauri::command]
async fn clear_lyrics_timestamps(state: State<'_, AppState>) -> Result<TagSaveResult, String> {
    if state.exporting.load(Ordering::Acquire) {
        return Err("no se puede escribir el audio mientras se exporta".into());
    }
    let session_lock = Arc::clone(&state.session);
    tauri::async_runtime::spawn_blocking(move || -> Result<TagSaveResult, String> {
        let mut slot = lock_session(&session_lock)?;
        let session = slot.as_mut().ok_or("no hay canción abierta")?;

        let (backup, audio_cleared) = match kumbia_tags::FileStore
            .clear_editor_timestamps(std::path::Path::new(&session.audio))
        {
            Ok(backup) => (Some(backup), true),
            Err(kumbia_tags::TagsError::NoLyrics | kumbia_tags::TagsError::NoTimestamps) => {
                (None, false)
            }
            Err(e) => return Err(e.to_string()),
        };

        if audio_cleared {
            let info = kumbia_tags::FileStore
                .read(std::path::Path::new(&session.audio))
                .map_err(|e| e.to_string())?;
            session.info.lrc = info.lrc.clone();
            session.info.sync_json = None;
            session.tag_lrc = info.lrc.clone().filter(|text| !text.trim().is_empty());
            session.tag_lines = session
                .tag_lrc
                .as_deref()
                .map(lines_from_lrc)
                .filter(|lines| has_lines(lines));
        }

        let plain = without_times(&session.lyrics_lines);
        let plain_lrc = lrc_from_lines(&plain);
        match session.lyrics_source {
            LyricsSource::Manual => {
                session.manual_lrc = (!plain_lrc.trim().is_empty()).then_some(plain_lrc);
                session.manual_lines = has_lines(&plain).then(|| plain.clone());
                set_selected_lyrics(session, LyricsSource::Manual, plain);
            }
            LyricsSource::Tag => {
                session.tag_lrc = (!plain_lrc.trim().is_empty()).then_some(plain_lrc);
                session.tag_lines = has_lines(&plain).then(|| plain.clone());
                set_selected_lyrics(session, LyricsSource::Tag, plain);
            }
        }
        refresh_preview(session)?;
        write_project(
            &session.audio,
            &session.meta,
            &session.params,
            session.fps,
            &session.format_profiles,
            session.manual_lrc.as_deref(),
            session.manual_lines.as_deref(),
            session.lyrics_source,
        )?;

        Ok(TagSaveResult {
            state: lyrics_view(session),
            backup: backup
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            audio_cleared,
        })
    })
    .await
    .map_err(|e| format!("no se pudieron borrar los tiempos del audio: {e}"))?
}

/// Reconstruye la previsualización con parámetros nuevos y guarda el proyecto.
#[tauri::command]
async fn apply_params(
    params: Params,
    meta: Meta,
    fps: u32,
    format_profiles: FormatProfiles,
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
        reset_removed_lyric_params(&mut params, &session.template);

        // La portada activa puede ser la elegida a mano o la del audio. Se
        // resuelve antes de reconstruir el compositor y se guarda en la sesión
        // para que el export use exactamente la misma imagen que el preview.
        let (artwork, artwork_warning) = resolve_song_artwork(
            params.artwork_path.as_deref(),
            session.info.artwork.as_deref(),
            params.artwork_none,
        );
        if artwork_warning.is_some() {
            params.artwork_path = None;
        }
        session.artwork = artwork;

        // La insignia del disco se resuelve aparte: si no hay imagen propia,
        // usa la portada embebida; si tampoco hay, la familia no dibuja disco.
        let (badge, badge_warning) = resolve_artwork(
            params.badge_path.as_deref(),
            session.info.artwork.as_deref(),
        );
        if badge_warning.is_some() {
            params.badge_path = None;
        }
        session.badge = badge;
        let (logo, logo_warning) = resolve_editorial_logo(params.editorial_logo_path.as_deref());
        if logo_warning.is_some() {
            params.editorial_logo_path = None;
        }
        session.logo = logo;

        session.preview = build_preview(
            &session.doc,
            &session.template,
            &session.info,
            session.artwork.as_deref(),
            session.badge.as_deref(),
            session.logo.as_deref(),
            &session.peaks,
            &params,
            &meta,
            session.preview_width,
        )?;

        // El fps llega por IPC y del sidecar: sin cota, un valor disparado
        // haría un render de billones de fotogramas.
        let fps = fps.clamp(1, 240);
        let format_profiles = ensure_format_profiles(&params, fps, format_profiles);
        session.params = params.clone();
        session.meta = meta.clone();
        session.fps = fps;
        session.format_profiles = format_profiles.clone();

        write_project(
            &session.audio,
            &meta,
            &params,
            fps,
            &format_profiles,
            session.manual_lrc.as_deref(),
            session.manual_lines.as_deref(),
            session.lyrics_source,
        )?;

        // La ventana necesita el rectángulo real del logo para colocar el
        // recuadro: si cambia el formato, la plantilla o la escala, no puede
        // seguir usando el rectángulo del diseño anterior.
        let wordmark = session
            .preview
            .wordmark_box()
            .map(|(x, y, w, h)| RegionBox { x, y, w, h })
            .or_else(|| {
                session
                    .template
                    .region("wordmark")
                    .copied()
                    .map(|r| RegionBox {
                        x: r.x,
                        y: r.y,
                        w: r.w,
                        h: r.h,
                    })
            })
            .unwrap_or(RegionBox {
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            });

        let warnings = artwork_warning
            .into_iter()
            .chain(badge_warning)
            .chain(logo_warning)
            .collect();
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
        let (badge, badge_warning) = resolve_artwork(None, session.info.artwork.as_deref());
        let (logo, logo_warning) = resolve_editorial_logo(None);
        let template = parse_template(&params)?;
        let format_profiles = ensure_format_profiles(&params, 30, FormatProfiles::new());

        session.template = template;
        session.artwork = artwork;
        session.badge = badge;
        session.logo = logo;
        session.params = params.clone();
        session.meta = meta.clone();
        session.fps = 30;
        session.format_profiles = format_profiles.clone();
        session.preview = build_preview(
            &session.doc,
            &session.template,
            &session.info,
            session.artwork.as_deref(),
            session.badge.as_deref(),
            session.logo.as_deref(),
            &session.peaks,
            &params,
            &meta,
            session.preview_width,
        )?;
        write_project(
            &session.audio,
            &meta,
            &params,
            30,
            &format_profiles,
            session.manual_lrc.as_deref(),
            session.manual_lines.as_deref(),
            session.lyrics_source,
        )?;

        Ok(ResetResult {
            meta,
            params,
            fps: 30,
            format_profiles,
            has_cover: session.artwork.is_some(),
            has_badge: session.badge.is_some(),
            wordmark: session
                .preview
                .wordmark_box()
                .map(|(x, y, w, h)| RegionBox { x, y, w, h })
                .or_else(|| {
                    session
                        .template
                        .region("wordmark")
                        .or_else(|| session.template.region("logo"))
                        .copied()
                        .map(|r| RegionBox {
                            x: r.x,
                            y: r.y,
                            w: r.w,
                            h: r.h,
                        })
                })
                .unwrap_or(RegionBox {
                    x: 0.0,
                    y: 0.0,
                    w: 0.0,
                    h: 0.0,
                }),
            warnings: artwork_warning
                .into_iter()
                .chain(badge_warning)
                .chain(logo_warning)
                .collect(),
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
    let (audio, doc, mut template, info, meta, params, fps, artwork, badge, logo) = {
        let slot = lock_session(&state.session)?;
        let s = slot.as_ref().ok_or("no hay canción abierta")?;
        // El volumen del reproductor de la ventana no entra aquí: el MP4 usa
        // siempre el audio original del archivo, sin atenuaciones de edición.
        (
            s.audio.clone(),
            s.doc.clone(),
            s.template.clone(),
            s.info.clone(),
            s.meta.clone(),
            s.params.clone(),
            s.fps,
            s.artwork.clone(),
            s.badge.clone(),
            s.logo.clone(),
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
    let look = kumbia_render::manifest_look(&template);
    let appended_end = params.format == "vertical" && look.end_screen.enabled;
    let render_to_ms = if appended_end {
        to_ms + 1_000 + look.end_screen.duration_ms
    } else {
        to_ms
    };
    let frames_expected = ((render_to_ms - from_ms) as u128 * fps as u128 / 1000) as u64;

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
            badge: badge.as_deref(),
            logo: logo.as_deref(),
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

/// Devuelve las familias declaradas en `templates/familias/`: identidad y
/// menús que la ventana renderiza sin familias escritas en su código.
#[tauri::command]
fn list_families() -> Vec<kumbia_render::FamilySpec> {
    kumbia_render::family_specs()
}

/// Devuelve los videos del cierre para que la ventana los muestre en preview.
#[tauri::command]
fn end_screen_video(kind: String) -> Result<tauri::ipc::Response, String> {
    let bytes = match kind.as_str() {
        "subscribe" => kumbia_render::end_screen_assets::SUBSCRIBE_WEBM,
        "tiktok" => kumbia_render::end_screen_assets::TIKTOK_MP4,
        other => return Err(format!("video de cierre desconocido: {other}")),
    };
    Ok(tauri::ipc::Response::new(bytes.to_vec()))
}

#[tauri::command]
fn list_editorial_palettes() -> &'static [kumbia_render::EditorialPalette] {
    kumbia_render::editorial_palettes()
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
            lyrics_state,
            parse_lyrics_text,
            split_line_text,
            plan_close_gaps,
            apply_manual_lyrics,
            set_lyrics_source,
            read_lrc_file,
            export_lrc,
            write_audio_tags,
            clear_lyrics_timestamps,
            apply_params,
            reset_project,
            export_clip,
            cancel_export,
            list_templates,
            list_families,
            end_screen_video,
            list_editorial_palettes,
            list_fonts,
            clear_wordmark,
            system_check
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar la aplicación");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_line(text: &str, start: Option<i64>, end: Option<i64>) -> EditorLine {
        EditorLine {
            text: text.into(),
            start_ms: start,
            end_ms: end,
            effective_end_ms: None,
            blank: false,
        }
    }

    fn separator() -> EditorLine {
        EditorLine {
            text: String::new(),
            start_ms: None,
            end_ms: None,
            effective_end_ms: None,
            blank: true,
        }
    }

    fn note_separator(start: Option<i64>, end: Option<i64>) -> EditorLine {
        EditorLine {
            text: "♪".into(),
            start_ms: start,
            end_ms: end,
            effective_end_ms: None,
            blank: true,
        }
    }

    #[test]
    fn cierra_huecos_deriva_inicios_en_cadena() {
        let plan = close_gaps(vec![
            text_line("A", Some(0), Some(1_000)),
            text_line("B", None, Some(2_000)),
            text_line("C", None, Some(3_000)),
        ]);
        assert_eq!(plan.lines[0].start_ms, Some(0));
        assert_eq!(plan.lines[1].start_ms, Some(1_020));
        assert_eq!(plan.lines[2].start_ms, Some(2_020));
        assert!(plan.unresolved.is_empty());
    }

    #[test]
    fn la_primera_linea_sin_inicio_no_inventa_cero() {
        let plan = close_gaps(vec![text_line("A", None, Some(500))]);
        assert_eq!(plan.lines[0].start_ms, None);
        assert_eq!(plan.unresolved, vec![0]);
    }

    #[test]
    fn el_cierre_exige_inicio_y_final_en_la_primera_linea() {
        let sin_inicio = vec![
            text_line("A", None, Some(1_000)),
            text_line("B", Some(1_020), Some(2_000)),
        ];
        assert!(anchor_gap_error(&sin_inicio).is_some());

        let sin_final = vec![
            text_line("A", Some(0), None),
            text_line("B", None, Some(2_000)),
        ];
        assert!(anchor_gap_error(&sin_final).is_some());

        let anclada = vec![
            text_line("A", Some(0), Some(1_000)),
            text_line("B", None, Some(2_000)),
        ];
        assert!(anchor_gap_error(&anclada).is_none());

        let solo_separadores = vec![separator()];
        assert!(anchor_gap_error(&solo_separadores).is_some());
    }

    #[test]
    fn conserva_un_inicio_existente() {
        let plan = close_gaps(vec![
            text_line("A", Some(100), Some(500)),
            text_line("B", Some(700), None),
        ]);
        assert_eq!(plan.lines[1].start_ms, Some(700));
        assert_eq!(plan.lines[0].end_ms, Some(680));
    }

    #[test]
    fn estira_el_final_para_cerrar_un_hueco_pequeno() {
        let plan = close_gaps(vec![
            text_line("A", Some(100), Some(1_000)),
            text_line("B", Some(1_500), None),
        ]);
        assert_eq!(plan.lines[0].end_ms, Some(1_480));
        assert!(plan
            .changes
            .iter()
            .any(|change| change.target == "end" && change.to == 1_480));
    }

    #[test]
    fn no_toca_un_hueco_grande() {
        let plan = close_gaps(vec![
            text_line("A", Some(100), Some(1_000)),
            text_line("B", Some(3_000), None),
        ]);
        assert_eq!(plan.lines[0].end_ms, Some(1_000));
        assert_eq!(plan.large_gaps, vec![1]);
    }

    #[test]
    fn no_deriva_un_inicio_posterior_al_final_de_su_linea() {
        let plan = close_gaps(vec![
            text_line("A", Some(100), Some(1_000)),
            text_line("B", None, Some(1_010)),
        ]);
        assert_eq!(plan.lines[1].start_ms, None);
        assert_eq!(plan.unresolved, vec![1]);
    }

    #[test]
    fn informa_lineas_con_final_sin_inicio() {
        let plan = close_gaps(vec![text_line("A", None, Some(0))]);
        assert_eq!(plan.lines[0].start_ms, None);
        assert_eq!(plan.unresolved, vec![0]);
    }

    #[test]
    fn el_plan_no_muta_la_entrada() {
        let original = vec![
            text_line("A", None, Some(1_000)),
            text_line("B", None, Some(2_000)),
        ];
        let copy = original.clone();
        let _ = close_gaps(original.clone());
        assert_eq!(original, copy);
    }

    #[test]
    fn ignora_separadores_y_lineas_vacias() {
        let plan = close_gaps(vec![
            text_line("A", None, Some(1_000)),
            separator(),
            text_line("B", None, Some(2_000)),
        ]);
        assert_eq!(plan.lines[2].start_ms, Some(1_020));
        assert_eq!(plan.lines[1].start_ms, None);
    }

    #[test]
    fn redondea_con_la_precision_real_en_milisegundos() {
        let plan = close_gaps(vec![
            text_line("A", None, Some(1_234)),
            text_line("B", None, Some(2_000)),
        ]);
        assert_eq!(plan.lines[1].start_ms, Some(1_254));
    }

    #[test]
    fn el_marcador_instrumental_no_rompe_la_cadena() {
        let plan = close_gaps(vec![
            text_line("A", None, Some(1_000)),
            text_line("♪", None, Some(2_000)),
            text_line("B", None, Some(3_000)),
        ]);
        assert_eq!(plan.lines[1].start_ms, Some(1_020));
        assert_eq!(plan.lines[2].start_ms, Some(2_020));
    }

    #[test]
    fn el_guardado_detecta_finales_huerfanos() {
        let lines = vec![
            text_line("A", None, Some(1_000)),
            text_line("B", Some(1_100), Some(2_000)),
            separator(),
        ];
        assert_eq!(orphan_end_count(&lines), 1);
        assert!(orphan_end_message(1).contains("1 línea"));
        assert!(orphan_end_message(2).contains("2 líneas"));
    }

    #[test]
    fn la_nota_instrumental_se_convierte_en_cue_instrumental() {
        let lines = vec![text_line("♪", Some(1_000), None)];
        let doc = doc_from_lines(&lines);
        assert_eq!(doc.stanzas[0][0].kind, kumbia_core::CueKind::Instrumental);
    }

    #[test]
    fn borrar_tiempos_conserva_texto_y_separadores() {
        let lines = vec![
            text_line("A", Some(1_000), Some(2_000)),
            note_separator(Some(3_000), Some(4_000)),
            separator(),
            text_line("B", Some(5_000), None),
        ];
        let plain = without_times(&lines);
        assert!(plain.iter().all(|line| line.start_ms.is_none()));
        assert!(plain.iter().all(|line| line.end_ms.is_none()));
        assert!(plain.iter().all(|line| line.effective_end_ms.is_none()));
        assert_eq!(plain[0].text, "A");
        assert!(plain[1].blank);
        assert_eq!(plain[1].text, "♪");
        assert!(plain[2].blank);
        assert_eq!(plain[3].text, "B");
        let lrc = lrc_from_lines(&plain);
        assert!(!lrc.contains('['), "el LRC no debe conservar tiempos");
    }

    #[test]
    fn borrar_tiempos_no_muta_la_entrada() {
        let lines = vec![text_line("A", Some(1_000), Some(2_000))];
        let copy = lines.clone();
        let _ = without_times(&lines);
        assert_eq!(lines, copy);
    }

    #[test]
    fn la_nota_separadora_es_nota_y_frontera_de_estrofa() {
        let lines = vec![
            text_line("A", Some(1_000), Some(1_500)),
            note_separator(Some(2_000), None),
            text_line("B", Some(3_000), None),
        ];
        let doc = doc_from_lines(&lines);
        assert_eq!(doc.stanzas.len(), 2);
        assert_eq!(doc.stanzas[0].len(), 2);
        assert_eq!(doc.stanzas[0][1].kind, kumbia_core::CueKind::Instrumental);
        assert_eq!(doc.stanzas[1][0].text, "B");
    }

    #[test]
    fn el_lrc_de_una_nota_separadora_hace_ida_y_vuelta() {
        let lines = vec![
            text_line("A", Some(1_000), Some(1_500)),
            note_separator(Some(2_000), None),
            text_line("B", Some(3_000), None),
        ];
        let lrc = lrc_from_lines(&lines);
        assert!(lrc.contains("[00:02.00] ♪"));
        let roundtrip = lines_from_lrc(&lrc);
        assert_eq!(roundtrip.len(), 3);
        assert!(roundtrip[1].blank);
        assert_eq!(roundtrip[1].text, "♪");
        assert_eq!(roundtrip[1].start_ms, Some(2_000));
        assert_eq!(roundtrip[2].text, "B");
    }

    #[test]
    fn la_nota_separadora_participa_del_cierre_de_huecos() {
        let plan = close_gaps(vec![
            text_line("A", Some(0), Some(1_000)),
            note_separator(None, Some(2_000)),
            text_line("B", None, Some(3_000)),
        ]);
        assert_eq!(plan.lines[1].start_ms, Some(1_020));
        assert_eq!(plan.lines[2].start_ms, Some(2_020));
        assert!(plan.unresolved.is_empty());
    }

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
    fn list_families_devuelve_las_tres_con_identidad() {
        let families = list_families();
        assert_eq!(families.len(), 3);
        assert_eq!(families[0].id, "chicha");
        assert_eq!(families[0].label, "Chicha");
        assert_eq!(families[1].id, "lyrics");
        assert_eq!(families[1].label, "Gradiente");
        assert_eq!(families[2].id, "editorial");
        assert_eq!(families[2].label, "Editorial");
        for family in &families {
            assert!(!family.desc.is_empty());
            assert!(!family.font_note.is_empty());
        }
    }

    #[test]
    fn el_catalogo_lleva_la_familia_correcta_por_plantilla() {
        let expected = [
            (
                "chicha",
                vec![
                    "T1",
                    "T1_PIZARRA",
                    "T1_POLAROID",
                    "T2",
                    "T3",
                    "T3_CARTEL",
                    "T3_PIZARRA",
                    "T5_SPLIT",
                    "T6_ASIMETRICA",
                ],
            ),
            ("lyrics", vec!["LYRICS_H_DER", "LYRICS_H_IZQ", "LYRICS_V"]),
            ("editorial", vec!["EDITORIAL_H", "EDITORIAL_V"]),
        ];
        for (family, ids) in expected {
            for id in ids {
                let item = kumbia_render::template_catalog()
                    .into_iter()
                    .find(|t| t.id == id)
                    .expect("la plantilla debe existir");
                assert_eq!(item.family, family, "{}: familia equivocada", id);
            }
        }
    }

    #[test]
    fn restablecer_usa_los_defaults_de_la_plantilla_y_conserva_el_diseno() {
        let lyrics = kumbia_render::embedded_template("LYRICS_H_DER").unwrap();
        let params = default_params_for(&lyrics, "landscape");
        assert_eq!(params.format, "landscape");
        assert_eq!(params.template.as_deref(), Some("LYRICS_H_DER"));
        assert_eq!(params.font, "sora");
        assert_eq!(params.lyric_style, "solid");
        assert_eq!(params.palette, "cine");
        assert_eq!(params.underline, "none");
        assert_eq!(params.ficha, "full");
        assert_eq!(params.lyric_size, 1.0);
        assert_eq!(params.lyric_weight, "bold");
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
    fn los_perfiles_tipograficos_van_y_vuelven_en_el_sidecar() {
        let mut params = Params::default();
        params.family_profiles.insert(
            "lyrics".into(),
            TypeProfile {
                font: "sora".into(),
                weight: "bold".into(),
                size: 1.2,
                color: "auto".into(),
                align: "left".into(),
                lines: 2,
                lyric_style: Some("solid".into()),
                palette: Some("violeta".into()),
                underline: Some("none".into()),
                backdrop_palette: Some("auto".into()),
                backdrop_color: Some("#1b0b33".into()),
                backdrop_glow: Some("#7c3aed".into()),
                backdrop_intensity: Some(0.6),
                backdrop_direction: Some("diagonal".into()),
            },
        );
        params.family_profiles.insert(
            "editorial".into(),
            TypeProfile {
                font: "montserrat".into(),
                weight: "extrabold".into(),
                size: 1.15,
                color: "#FFC61A".into(),
                align: "left".into(),
                lines: 1,
                lyric_style: None,
                palette: None,
                underline: None,
                backdrop_palette: None,
                backdrop_color: None,
                backdrop_glow: None,
                backdrop_intensity: None,
                backdrop_direction: None,
            },
        );
        params.family_profiles.insert(
            "chicha".into(),
            TypeProfile {
                font: "lilita_one".into(),
                weight: "normal".into(),
                size: 1.0,
                color: "auto".into(),
                align: "center".into(),
                lines: 3,
                lyric_style: Some("gradient".into()),
                palette: Some("chicha".into()),
                underline: Some("brush".into()),
                backdrop_palette: None,
                backdrop_color: None,
                backdrop_glow: None,
                backdrop_intensity: None,
                backdrop_direction: None,
            },
        );

        let raw = serde_json::to_string(&params).expect("debe serializar");
        let back: Params = serde_json::from_str(&raw).expect("debe deserializar");
        assert_eq!(back.family_profiles, params.family_profiles);
        assert_eq!(back.family_profiles.len(), 3);
        let lyrics = back
            .family_profiles
            .get("lyrics")
            .expect("la clave lyrics sobrevive");
        assert_eq!(lyrics.lyric_style.as_deref(), Some("solid"));
        assert_eq!(lyrics.backdrop_direction.as_deref(), Some("diagonal"));
    }

    #[test]
    fn un_perfil_viejo_sin_campos_de_aspecto_abre_con_nulos() {
        // Un sidecar escrito antes del contrato: el perfil solo traía tipografía.
        let raw = r#"{
            "font": "sora",
            "weight": "bold",
            "size": 1.2,
            "color": "auto",
            "align": "left",
            "lines": 2
        }"#;
        let profile: TypeProfile = serde_json::from_str(raw).expect("debe deserializar");
        assert_eq!(profile.font, "sora");
        assert!(profile.lyric_style.is_none());
        assert!(profile.palette.is_none());
        assert!(profile.underline.is_none());
        assert!(profile.backdrop_palette.is_none());
        assert!(profile.backdrop_color.is_none());
        assert!(profile.backdrop_glow.is_none());
        assert!(profile.backdrop_intensity.is_none());
        assert!(profile.backdrop_direction.is_none());
    }

    #[test]
    fn una_cuarta_familia_persiste_y_se_relee() {
        let mut params = Params::default();
        params.family_profiles.insert(
            "rockola".into(),
            TypeProfile {
                font: "bangers".into(),
                weight: "normal".into(),
                size: 1.0,
                color: "auto".into(),
                align: "center".into(),
                lines: 3,
                lyric_style: Some("neon".into()),
                palette: Some("fuego".into()),
                underline: None,
                backdrop_palette: None,
                backdrop_color: None,
                backdrop_glow: None,
                backdrop_intensity: None,
                backdrop_direction: None,
            },
        );

        let raw = serde_json::to_string(&params).expect("debe serializar");
        let back: Params = serde_json::from_str(&raw).expect("debe deserializar");
        let rockola = back
            .family_profiles
            .get("rockola")
            .expect("la cuarta familia sobrevive");
        assert_eq!(rockola.font, "bangers");
        assert_eq!(rockola.lyric_style.as_deref(), Some("neon"));
    }

    #[test]
    fn el_logo_editorial_lee_su_posicion_del_manifiesto() {
        let template = kumbia_render::embedded_template("EDITORIAL_V").expect("debe existir");
        let params = default_params_for(&template, "vertical");
        assert_eq!(params.editorial_logo_x, 0.11);
        assert_eq!(params.editorial_logo_y, 0.08);
    }

    #[test]
    fn un_sidecar_viejo_sin_logo_customized_abre_en_falso() {
        let mut value = serde_json::to_value(Params::default()).expect("Params es un objeto");
        value
            .as_object_mut()
            .expect("Params es un objeto")
            .remove("logo_customized");
        let back: Params = serde_json::from_value(value).expect("debe abrir");
        assert!(!back.logo_customized);
    }

    #[test]
    fn apply_ui_params_no_pisa_el_logo_de_fabrica_sin_logo_customized() {
        let template = kumbia_render::embedded_template("T1").expect("debe existir");
        let manifest_x = template
            .param_default("editorial_logo_x")
            .and_then(serde_json::Value::as_f64)
            .expect("T1 declara la posición del logo");

        let mut target = template.clone();
        let params = Params {
            editorial_logo_x: 0.2,
            editorial_logo_y: 0.2,
            editorial_logo_scale: 1.3,
            logo_customized: false,
            ..Params::default()
        };
        apply_ui_params(&mut target, &params);

        assert_eq!(
            target
                .param_default("editorial_logo_x")
                .and_then(serde_json::Value::as_f64),
            Some(manifest_x)
        );
    }

    #[test]
    fn apply_ui_params_aplica_el_logo_cuando_logo_customized_es_verdadero() {
        let mut target = kumbia_render::embedded_template("T1").expect("debe existir");
        let params = Params {
            editorial_logo_x: 0.2,
            editorial_logo_y: 0.3,
            editorial_logo_scale: 1.25,
            logo_customized: true,
            ..Params::default()
        };
        apply_ui_params(&mut target, &params);

        let number = |key: &str| {
            target
                .param_default(key)
                .and_then(serde_json::Value::as_f64)
                .unwrap_or_default()
        };
        assert!((number("editorial_logo_x") - 0.2).abs() < 1e-6);
        assert!((number("editorial_logo_y") - 0.3).abs() < 1e-6);
        assert!((number("editorial_logo_scale") - 1.25).abs() < 1e-6);
    }

    #[test]
    fn la_imagen_editorial_lee_su_posicion_del_manifiesto() {
        let template = kumbia_render::embedded_template("EDITORIAL_H").expect("debe existir");
        let params = default_params_for(&template, "landscape");
        assert_eq!(params.editorial_cover_x, 0.4375);
        assert_eq!(params.editorial_cover_y, 0.2475);
    }

    #[test]
    fn la_composicion_se_guarda_por_formato_y_comparte_la_imagen() {
        let params = Params {
            format: "landscape".into(),
            template: Some("EDITORIAL_H".into()),
            editorial_lyric_offset: 0.12,
            artwork_path: Some("portada.png".into()),
            lyric_tracking: 3.0,
            ..Params::default()
        };

        let profiles = ensure_format_profiles(&params, 60, FormatProfiles::new());
        let horizontal = profiles.get("landscape").expect("falta horizontal");
        let vertical = profiles.get("vertical").expect("falta vertical");

        assert_eq!(horizontal.params.template.as_deref(), Some("EDITORIAL_H"));
        assert_eq!(vertical.params.template.as_deref(), Some("EDITORIAL_V"));
        assert_eq!(horizontal.params.editorial_lyric_offset, 0.12);
        assert_eq!(vertical.params.editorial_lyric_offset, -0.06);
        assert_eq!(vertical.params.artwork_path.as_deref(), Some("portada.png"));
        assert_eq!(horizontal.params.lyric_tracking, -2.0);
        assert_eq!(vertical.params.lyric_tracking, -2.0);
        assert_eq!(horizontal.fps, 60);
        assert_eq!(vertical.fps, 30);
    }

    #[test]
    fn cambiar_de_formato_conserva_la_composicion_de_cada_uno() {
        let horizontal = Params {
            format: "landscape".into(),
            template: Some("EDITORIAL_H".into()),
            editorial_lyric_offset: 0.12,
            artwork_path: Some("portada.png".into()),
            ..Params::default()
        };

        let mut profiles = ensure_format_profiles(&horizontal, 60, FormatProfiles::new());

        // El usuario ajusta la vertical y vuelve a guardar.
        let mut vertical = profiles
            .get("vertical")
            .expect("falta vertical")
            .params
            .clone();
        vertical.editorial_lyric_offset = 0.04;
        profiles = ensure_format_profiles(&vertical, 30, profiles);

        let horizontal_back = profiles.get("landscape").expect("falta horizontal");
        let vertical_back = profiles.get("vertical").expect("falta vertical");
        assert_eq!(horizontal_back.params.editorial_lyric_offset, 0.12);
        assert_eq!(vertical_back.params.editorial_lyric_offset, 0.04);
        assert_eq!(
            vertical_back.params.artwork_path.as_deref(),
            Some("portada.png")
        );
        assert_eq!(
            horizontal_back.params.template.as_deref(),
            Some("EDITORIAL_H")
        );
        assert_eq!(
            vertical_back.params.template.as_deref(),
            Some("EDITORIAL_V")
        );
    }

    #[test]
    fn los_perfiles_por_formato_van_y_vuelven_en_el_sidecar() {
        let params = Params {
            format: "landscape".into(),
            template: Some("EDITORIAL_H".into()),
            editorial_lyric_offset: 0.12,
            ..Params::default()
        };
        let profiles = ensure_format_profiles(&params, 60, FormatProfiles::new());
        let file = ProjectFile {
            schema: PROJECT_FILE_SCHEMA,
            meta: Meta::default(),
            params,
            fps: 60,
            format_profiles: profiles,
            manual_lyrics: None,
            manual_lines: None,
            lyrics_source: LyricsSource::Manual,
        };

        let raw = serde_json::to_string(&file).expect("debe serializar");
        let back: ProjectFile = serde_json::from_str(&raw).expect("debe deserializar");
        assert_eq!(
            back.format_profiles["landscape"]
                .params
                .editorial_lyric_offset,
            0.12
        );
        assert_eq!(
            back.format_profiles["vertical"]
                .params
                .editorial_lyric_offset,
            -0.06
        );
        assert_eq!(back.format_profiles["landscape"].fps, 60);
        assert_eq!(back.format_profiles["vertical"].fps, 30);
    }

    #[test]
    fn un_sidecar_viejo_sin_perfiles_sigue_abriendo() {
        let mut value = serde_json::to_value(Params::default()).expect("debe serializar");
        value
            .as_object_mut()
            .expect("Params es un objeto")
            .remove("family_profiles");
        let back: Params = serde_json::from_value(value).expect("debe abrir");
        assert!(!back.family_profiles.contains_key("lyrics"));
        assert!(!back.family_profiles.contains_key("editorial"));
        assert!(!back.family_profiles.contains_key("chicha"));
    }

    #[test]
    fn el_lrc_del_editor_va_y_vuelve() {
        assert_eq!(timestamp(65_230), "01:05.23");
        let lines = vec![
            EditorLine {
                text: "Uno".into(),
                start_ms: Some(1_000),
                end_ms: None,
                effective_end_ms: None,
                blank: false,
            },
            EditorLine {
                text: "Dos".into(),
                start_ms: Some(4_500),
                end_ms: None,
                effective_end_ms: None,
                blank: false,
            },
            EditorLine {
                text: String::new(),
                start_ms: None,
                end_ms: None,
                effective_end_ms: None,
                blank: true,
            },
            EditorLine {
                text: "Tres".into(),
                start_ms: None,
                end_ms: None,
                effective_end_ms: None,
                blank: false,
            },
        ];
        let lrc = lrc_from_lines(&lines);
        assert_eq!(lrc, "[00:01.00] Uno\n[00:04.50] Dos\n\nTres\n");

        let back = lines_from_lrc(&lrc);
        assert_eq!(back.len(), 4);
        assert_eq!(back[0].text, "Uno");
        assert_eq!(back[0].start_ms, Some(1_000));
        assert_eq!(back[1].start_ms, Some(4_500));
        assert!(back[2].blank);
        assert_eq!(back[3].text, "Tres");
        assert_eq!(back[3].start_ms, None);
    }

    #[test]
    fn las_lineas_del_editor_llegan_por_ipc_con_sus_campos() {
        let raw = r#"[
            {"text":"Uno","start_ms":1000,"end_ms":2500,"blank":false},
            {"text":"","start_ms":null,"end_ms":null,"blank":true},
            {"text":"Dos","start_ms":null,"end_ms":null,"blank":false}
        ]"#;
        let lines: Vec<EditorLine> = serde_json::from_str(raw).expect("el IPC debe parsear");
        assert_eq!(lines[0].end_ms, Some(2_500));
        assert_eq!(lrc_from_lines(&lines), "[00:01.00] Uno\n\nDos\n");
    }

    #[test]
    fn el_doc_del_editor_calcula_fin_automatico_y_respeta_el_manual() {
        let lines = vec![
            EditorLine {
                text: "Uno".into(),
                start_ms: Some(1_000),
                end_ms: None,
                effective_end_ms: None,
                blank: false,
            },
            EditorLine {
                text: "Dos".into(),
                start_ms: Some(5_000),
                end_ms: Some(6_000),
                effective_end_ms: None,
                blank: false,
            },
            EditorLine {
                text: "Tres".into(),
                start_ms: Some(8_000),
                end_ms: None,
                effective_end_ms: None,
                blank: false,
            },
        ];
        let doc = doc_from_lines(&lines);
        let cues: Vec<&kumbia_core::Cue> = doc.stanzas.iter().flatten().collect();
        assert_eq!(cues[0].end_ms, Some(4_960));
        assert_eq!(cues[1].end_ms, Some(6_000));
        assert!(cues[2].end_ms.is_none(), "la última usa la estimación");

        let view = with_effective_ends(lines, &doc);
        assert_eq!(view[0].effective_end_ms, Some(4_960));
        assert_eq!(view[1].effective_end_ms, Some(6_000));
        assert!(view[2].effective_end_ms.is_some_and(|end| end > 8_000));
    }

    #[test]
    fn la_fuente_de_letra_cae_a_la_que_existe() {
        let tag_text = "[00:01.00] Del tag\n".to_string();
        let manual_text = "[00:02.00] Manual\n".to_string();
        let tag = Some(tag_text.clone());
        let manual = Some(manual_text.clone());
        assert_eq!(
            select_lyrics(&tag, &manual, LyricsSource::Manual),
            (LyricsSource::Manual, manual_text.clone())
        );
        assert_eq!(
            select_lyrics(&tag, &manual, LyricsSource::Tag),
            (LyricsSource::Tag, tag_text.clone())
        );
        assert_eq!(
            select_lyrics(&None, &manual, LyricsSource::Tag),
            (LyricsSource::Manual, manual_text)
        );
        assert_eq!(
            select_lyrics(&tag, &None, LyricsSource::Manual),
            (LyricsSource::Tag, tag_text)
        );
        assert_eq!(
            select_lyrics(&None, &None, LyricsSource::Manual),
            (LyricsSource::Manual, String::new())
        );
    }

    #[test]
    fn un_sidecar_viejo_sin_letra_manual_migra() {
        let audio = std::env::temp_dir().join(format!("kumbia-migra-{}.mp3", std::process::id()));
        let audio_str = audio.to_str().unwrap();
        let sidecar = project_path(audio_str);
        let raw = serde_json::json!({
            "schema": 1,
            "meta": Meta::default(),
            "params": Params::default(),
            "fps": 30,
        })
        .to_string();
        std::fs::write(&sidecar, raw).unwrap();

        let info = AudioInfo {
            lrc: None,
            sync_json: None,
            container: kumbia_tags::Container::Mp3,
            duration_ms: 120_000,
            bpm: None,
            album: None,
            year: None,
            label: None,
            catalog: None,
            artwork: None,
            title: Some("Vieja".into()),
            artist: None,
        };
        let (file, warning) = load_project(audio_str, &info);
        assert!(warning.is_none());
        assert_eq!(file.schema, 1);
        assert!(file.manual_lyrics.is_none());
        assert_eq!(file.lyrics_source, LyricsSource::Tag);

        let _ = std::fs::remove_file(sidecar);
    }

    #[test]
    fn guardar_letra_manual_escribe_el_esquema_actual() {
        let audio = std::env::temp_dir().join(format!("kumbia-manual-{}.mp3", std::process::id()));
        let audio_str = audio.to_str().unwrap();
        let sidecar = project_path(audio_str);
        let lines = vec![EditorLine {
            text: "Hola".into(),
            start_ms: Some(1_000),
            end_ms: Some(2_500),
            effective_end_ms: None,
            blank: false,
        }];
        write_project(
            audio_str,
            &Meta::default(),
            &Params::default(),
            30,
            &FormatProfiles::new(),
            Some("[00:01.00] Hola\n"),
            Some(&lines),
            LyricsSource::Manual,
        )
        .unwrap();

        let raw = std::fs::read_to_string(&sidecar).unwrap();
        let file: ProjectFile = serde_json::from_str(&raw).unwrap();
        assert_eq!(file.schema, PROJECT_FILE_SCHEMA);
        assert_eq!(file.manual_lyrics.as_deref(), Some("[00:01.00] Hola\n"));
        assert_eq!(file.manual_lines.unwrap()[0].end_ms, Some(2_500));
        assert_eq!(file.lyrics_source, LyricsSource::Manual);

        let _ = std::fs::remove_file(sidecar);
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
            sync_json: None,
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
            sync_json: None,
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
    fn el_grupo_de_pista_llega_al_look_en_todas_las_plantillas() {
        let params = Params {
            meta_group_x: 0.25,
            meta_group_y: -0.2,
            ..Params::default()
        };
        for item in kumbia_render::template_catalog() {
            let mut template = kumbia_render::embedded_template(&item.id)
                .unwrap_or_else(|_| panic!("falta la plantilla {}", item.id));
            apply_ui_params(&mut template, &params);
            let look = kumbia_render::manifest_look(&template);
            assert_eq!(look.meta_offset_x, 0.25, "{}", item.id);
            assert_eq!(look.meta_offset_y, -0.2, "{}", item.id);
        }
    }

    #[test]
    fn la_paleta_editorial_llega_al_look_y_el_acento_pinta_la_letra() {
        let mut template = kumbia_render::embedded_template("EDITORIAL_H").unwrap();
        let params = Params {
            editorial_palette: "variacion_3".into(),
            editorial_show_artist: false,
            editorial_photo_text: "Cantante".into(),
            editorial_show_cover: false,
            editorial_cover_scale: 1.2,
            editorial_title_scale: 1.3,
            editorial_artist_scale: 0.8,
            editorial_timeline_scale: 1.2,
            editorial_meta_h_album: 1.1,
            editorial_meta_h_label: 0.9,
            editorial_meta_h_year: 1.2,
            meta_group_x: 0.2,
            meta_group_y: -0.15,
            end_screen_enabled: true,
            end_screen_duration: 8.0,
            end_screen_message: "Mira más".into(),
            end_screen_cta: "Suscríbete".into(),
            end_screen_show_zones: false,
            end_screen_transition: "cut".into(),
            end_screen_bg: "#112233".into(),
            lyric_weight: "black".into(),
            lyric_tracking: -2.5,
            ..Params::default()
        };
        apply_ui_params(&mut template, &params);

        let look = kumbia_render::manifest_look(&template);
        assert_eq!(look.editorial.background, "#13284A");
        assert_eq!(look.editorial.support, "#A8C8EA");
        assert_eq!(look.editorial.accent, "#FFC61A");
        assert_eq!(look.lyric_layout.color.as_deref(), Some("#FFC61A"));
        assert!(!look.editorial.show_artist);
        assert_eq!(look.editorial.photo_text.as_deref(), Some("Cantante"));
        assert!(!look.editorial.show_cover);
        assert_eq!(look.editorial.cover_scale, 1.2);
        assert_eq!(look.editorial.title_scale, 1.3);
        assert_eq!(look.editorial.artist_scale, 0.8);
        assert_eq!(look.editorial.timeline_scale, 1.2);
        assert_eq!(look.editorial.meta_scales, [1.1, 0.9, 1.2]);
        assert_eq!(look.meta_offset_x, 0.2);
        assert_eq!(look.meta_offset_y, -0.15);
        assert!(look.end_screen.enabled);
        assert_eq!(look.end_screen.duration_ms, 8_000);
        assert_eq!(look.end_screen.message, "Mira más");
        assert_eq!(look.end_screen.cta, "Suscríbete");
        assert!(!look.end_screen.show_zones);
        assert_eq!(
            look.end_screen.transition,
            kumbia_render::EndTransition::Cut
        );
        assert_eq!(look.end_screen.background, "#112233");
        assert_eq!(look.lyric_layout.weight, kumbia_render::LyricWeight::Black);
        assert_eq!(look.lyric_layout.tracking, -2.5);

        // Las escalas de metadatos son independientes por formato.
        let mut vertical = Params {
            format: "vertical".into(),
            editorial_meta_h_album: 0.8,
            editorial_meta_v_album: 1.4,
            editorial_meta_v_label: 0.7,
            editorial_meta_v_year: 1.1,
            ..Params::default()
        };
        let mut vertical_template = kumbia_render::embedded_template("EDITORIAL_V").unwrap();
        apply_ui_params(&mut vertical_template, &vertical);
        let vertical_look = kumbia_render::manifest_look(&vertical_template);
        assert_eq!(vertical_look.editorial.meta_scales, [1.4, 0.7, 1.1]);
        // La otra orientación conserva su valor almacenado.
        vertical.format = "landscape".into();
        let mut horizontal_template = kumbia_render::embedded_template("EDITORIAL_H").unwrap();
        apply_ui_params(&mut horizontal_template, &vertical);
        assert_eq!(
            kumbia_render::manifest_look(&horizontal_template)
                .editorial
                .meta_scales,
            [0.8, 1.0, 1.0]
        );
    }

    #[test]
    fn el_editorial_manual_usa_sus_tres_colores() {
        let mut template = kumbia_render::embedded_template("EDITORIAL_V").unwrap();
        let params = Params {
            editorial_palette: "manual".into(),
            editorial_bg: "#112233".into(),
            editorial_support: "#445566".into(),
            editorial_accent: "#778899".into(),
            ..Params::default()
        };
        apply_ui_params(&mut template, &params);

        let look = kumbia_render::manifest_look(&template);
        assert_eq!(look.editorial.background, "#112233");
        assert_eq!(look.editorial.support, "#445566");
        assert_eq!(look.editorial.accent, "#778899");
        assert_eq!(look.lyric_layout.color.as_deref(), Some("#778899"));
    }

    #[test]
    fn el_logo_sin_imagen_deja_que_la_plantilla_use_el_suyo() {
        let (logo, warning) = resolve_editorial_logo(None);
        assert!(logo.is_none());
        assert!(warning.is_none());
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

        let (hidden, warning) = resolve_song_artwork(path.to_str(), Some(&[9u8, 9, 9]), true);
        assert_eq!(hidden, None);
        assert!(warning.is_none());

        let (visible, warning) = resolve_song_artwork(None, Some(&[7u8, 7]), false);
        assert_eq!(visible, Some(vec![7, 7]));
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
