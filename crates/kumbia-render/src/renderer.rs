//! Composición de un fotograma.
//!
//! El motor sabe tres cosas: dónde van las regiones, qué dice la máquina de
//! estados del tiempo y cuánto lleva sonando. Todo lo demás está precalculado:
//! el fondo se compone una vez y cada línea de letra se rasteriza una vez.
//!
//! Esta es la pieza que después alimenta tanto la previsualización como la
//! exportación, para que "lo que ves es lo que sale".

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use kumbia_core::timeline::{active_line_progress, display_at, Display, OUTRO_MS};
use kumbia_core::{
    ArtworkStyle, BackdropMode, Cue, FichaStyle, LyricDoc, Meta, ProgressStyle, Region, RenderSpec,
    Template, TextAlign,
};
use kumbia_paint::{rasterize, rasterize_scaled, rasterize_sized, Fonts, Raster};
use serde::Serialize;

use crate::Skin;

use crate::RenderError;

/// Título y artista de la canción junto a la barra de progreso editorial.
#[derive(Clone)]
struct TrackArt {
    region: Pixels,
    title: Option<Arc<Raster>>,
    artist: Option<Arc<Raster>>,
}

/// Datos de un barrido de karaoke sobre una línea ya rasterizada.
struct Wipe<'a> {
    art: &'a Raster,
    x: i32,
    y: i32,
    opacity: f32,
    progress: f32,
    text: &'a str,
}

/// Busca el hueco horizontal entre dos renglones de una línea rasterizada.
///
/// Devuelve la coordenada `y` donde empieza el renglón inferior. Se apoya en
/// las filas realmente vacías del raster: es independiente del escalado y del
/// tamaño de fuente, a diferencia de comparar la altura con el tamaño.
fn row_split(art: &Raster) -> Option<u32> {
    let width = art.width() as usize;
    let height = art.height() as usize;
    if width == 0 || height < 8 {
        return None;
    }
    let data = art.data();
    // Una fila cuenta como tinta si supera un umbral bajo: el halo o la sombra
    // pueden dejar píxeles sueltos en el hueco entre renglones y no deben
    // impedir que se detecte.
    let min_ink = (width / 50).max(1);
    let row_has_ink = |y: usize| {
        let start = y * width * 4;
        data[start..start + width * 4]
            .chunks_exact(4)
            .filter(|px| px[3] > 8)
            .count()
            > min_ink
    };

    let mut best: Option<(usize, usize)> = None; // (inicio, alto)
    let mut run_start: Option<usize> = None;
    for y in 0..=height {
        let blank = y == height || !row_has_ink(y);
        match (blank, run_start) {
            (true, None) => run_start = Some(y),
            (false, Some(start)) => {
                let len = y - start;
                // Solo interesan los huecos entre renglones, no los márgenes.
                if len >= 2
                    && start >= height / 5
                    && y <= height * 4 / 5
                    && best.map_or(true, |(_, best_len)| len > best_len)
                {
                    best = Some((start, len));
                }
                run_start = None;
            }
            _ => {}
        }
    }
    best.map(|(start, len)| (start + len / 2) as u32)
}

/// Rectángulos ya resueltos a píxeles.
#[derive(Debug, Clone, Copy)]
struct Pixels {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Pixels {
    fn from_region(region: &Region, width: u32, height: u32) -> Self {
        let (x, y, w, h) = region.to_pixels(width, height);
        Self { x, y, w, h }
    }
}

/// Duración de la animación de entrada de una línea, en milisegundos.
pub const ENTRY_MS: i64 = 200;

/// Paleta de `docs/identidad/30-estilo-chicha.md`.
const BG: [u8; 4] = [0x14, 0x14, 0x14, 0xFF];
const BOARD: [u8; 4] = [0x1B, 0x1B, 0x1B, 0xFF];
const LIME: [u8; 4] = [0xC6, 0xF2, 0x4B, 0xFF];
/// Contorno de las líneas de contexto. Se mantiene fijo para que las
/// plantillas existentes conserven su aspecto.
const NEXT_INK: &str = "#08211F";
const MAGENTA: &str = "#E8326E";
const ORANGE: &str = "#FF7A29";

/// Estilo de resaltado de la línea activa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LyricStyle {
    /// Relleno en degradado, sombra de color y contorno grueso.
    Gradient,
    /// Color plano, el más legible.
    Solid,
    /// Halo ancho detrás y relleno claro.
    Neon,
    /// Sombra dura desplazada, tipo imprenta.
    Shadow,
}

/// Trazo que subraya la línea activa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Underline {
    /// Pincelada irregular.
    Brush,
    /// Línea recta fina.
    Thin,
    /// Sin subrayado.
    None,
}

/// Paleta del degradado y del contorno.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub id: &'static str,
    pub label: &'static str,
    pub a: &'static str,
    pub b: &'static str,
    pub c: &'static str,
    pub ink: &'static str,
}

/// Paletas disponibles. La primera es la del canal.
pub const PALETTES: &[Palette] = &[
    Palette {
        id: "chicha",
        label: "Chicha",
        a: "#FFF6E5",
        b: "#F5E663",
        c: "#E8326E",
        ink: "#08211F",
    },
    Palette {
        id: "fuego",
        label: "Fuego",
        a: "#FFF1C9",
        b: "#FF9F1C",
        c: "#D7263D",
        ink: "#2B0A0A",
    },
    Palette {
        id: "lima",
        label: "Lima",
        a: "#F2FFD9",
        b: "#C6F24B",
        c: "#00B3A4",
        ink: "#06211C",
    },
    Palette {
        id: "oceano",
        label: "Océano",
        a: "#E6FBFF",
        b: "#4CC9F0",
        c: "#4361EE",
        ink: "#06122E",
    },
    Palette {
        id: "violeta",
        label: "Violeta",
        a: "#FFE9F3",
        b: "#F72585",
        c: "#7B2CBF",
        ink: "#1B0A2A",
    },
    Palette {
        id: "dorado",
        label: "Dorado",
        a: "#FFF8E1",
        b: "#FFC300",
        c: "#B8860B",
        ink: "#2A1F00",
    },
    Palette {
        id: "cine",
        label: "Cine",
        a: "#FFFFFF",
        b: "#F3EEFF",
        c: "#A78BFA",
        ink: "#07060D",
    },
];

/// Cómo se ve la línea activa: estilo, paleta y subrayado.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub style: LyricStyle,
    pub palette: &'static Palette,
    pub underline: Underline,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            style: LyricStyle::Gradient,
            palette: &PALETTES[0],
            underline: Underline::Brush,
        }
    }
}

impl Look {
    /// Construye la apariencia desde los identificadores de los parámetros.
    pub fn from_ids(style: &str, palette: &str, underline: &str) -> Self {
        let style = match style {
            "solid" => LyricStyle::Solid,
            "neon" => LyricStyle::Neon,
            "shadow" => LyricStyle::Shadow,
            _ => LyricStyle::Gradient,
        };
        let palette = PALETTES
            .iter()
            .find(|p| p.id == palette)
            .unwrap_or(&PALETTES[0]);
        let underline = match underline {
            "thin" => Underline::Thin,
            "none" => Underline::None,
            _ => Underline::Brush,
        };
        Self {
            style,
            palette,
            underline,
        }
    }
}

/// Dirección del degradado de fondo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GradientDirection {
    /// De la esquina superior izquierda al pie derecho (la de siempre).
    #[default]
    Diagonal,
    /// De arriba abajo.
    Vertical,
    /// De izquierda a derecha.
    Horizontal,
    /// De la esquina superior derecha al pie izquierdo.
    DiagonalInverse,
}

impl GradientDirection {
    pub fn parse(value: &str) -> Self {
        match value {
            "vertical" => Self::Vertical,
            "horizontal" => Self::Horizontal,
            "diagonal_inv" => Self::DiagonalInverse,
            _ => Self::Diagonal,
        }
    }

    /// Extremos del `linearGradient` en coordenadas relativas.
    fn vector(self) -> (f32, f32, f32, f32) {
        match self {
            Self::Diagonal => (0.0, 0.0, 0.65, 1.0),
            Self::Vertical => (0.0, 0.0, 0.0, 1.0),
            Self::Horizontal => (0.0, 0.0, 1.0, 0.0),
            Self::DiagonalInverse => (1.0, 0.0, 0.0, 1.0),
        }
    }
}

/// Fondo degradado derivado de la foto o de colores elegidos a mano.
#[derive(Debug, Clone, PartialEq)]
pub struct GradientStyle {
    /// `auto` extrae los colores de la portada; el resto son presets.
    pub palette: String,
    /// Color primario manual; gana sobre el preset y la extracción.
    pub color: Option<String>,
    /// Color del resplandor manual.
    pub glow: Option<String>,
    /// 0.15 (casi negro) a 1.0 (muy presente).
    pub intensity: f32,
    pub direction: GradientDirection,
}

impl Default for GradientStyle {
    fn default() -> Self {
        Self {
            palette: "auto".into(),
            color: None,
            glow: None,
            intensity: 0.6,
            direction: GradientDirection::Diagonal,
        }
    }
}

/// Grosor visual de la letra.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LyricWeight {
    #[default]
    Normal,
    Regular,
    Medium,
    Semibold,
    Bold,
    Extrabold,
    Black,
}

impl LyricWeight {
    pub fn parse(value: &str) -> Self {
        match value {
            "regular" => Self::Regular,
            "medium" => Self::Medium,
            "semibold" => Self::Semibold,
            "bold" => Self::Bold,
            "extrabold" => Self::Extrabold,
            "black" => Self::Black,
            _ => Self::Normal,
        }
    }

    /// Peso que se declara al motor tipográfico. `normal` conserva el peso real
    /// de la fuente (Sniglet es 800), así las plantillas viejas no cambian.
    /// Las fuentes de una sola cara completan el peso con el refuerzo de abajo.
    fn numeric(self, base: u16) -> u16 {
        match self {
            Self::Normal => base,
            Self::Regular => 400,
            Self::Medium => base.max(500),
            Self::Semibold => base.max(600),
            Self::Bold => base.max(700),
            Self::Extrabold => base.max(800),
            Self::Black => base.max(900),
        }
    }

    /// Refuerzo de glifo, en fracción del tamaño de letra. Sin él, una fuente
    /// de una sola cara ignoraría el peso elegido.
    fn faux(self) -> f32 {
        match self {
            Self::Normal => 0.0,
            Self::Regular => 0.0,
            Self::Medium => 0.008,
            Self::Semibold => 0.016,
            Self::Bold => 0.032,
            Self::Extrabold => 0.046,
            Self::Black => 0.060,
        }
    }
}

/// Cómo se compone el bloque de letra dentro de su región.
#[derive(Debug, Clone, PartialEq)]
pub struct LyricLayout {
    /// Multiplicador del tamaño base (0.6–1.6).
    pub scale: f32,
    pub weight: LyricWeight,
    /// Color manual de la letra; `None` usa la paleta del estilo.
    pub color: Option<String>,
    pub align: TextAlign,
    /// Multiplicador del interlineado dentro de una línea partida.
    pub line_height: f32,
    /// Bloques simultáneos: 1 = activa; 2 = activa y siguiente; 3 = anterior, activa y siguiente.
    pub lines: u8,
    /// Multiplicador del aire entre bloques.
    pub gap: f32,
    /// Espaciado entre caracteres, en píxeles del tamaño de salida.
    pub tracking: f32,
}

impl Default for LyricLayout {
    fn default() -> Self {
        Self {
            scale: 1.0,
            weight: LyricWeight::Normal,
            color: None,
            align: TextAlign::Center,
            line_height: 1.0,
            lines: 3,
            gap: 1.0,
            tracking: -1.0,
        }
    }
}

/// Una variación de color de la familia Editorial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EditorialPalette {
    pub id: &'static str,
    pub name: &'static str,
    pub background: &'static str,
    pub support: &'static str,
    pub accent: &'static str,
}

/// Nueve combinaciones de la familia Editorial. La última reproduce la
/// referencia; las demás son variaciones con la misma estructura.
pub const EDITORIAL_PALETTES: &[EditorialPalette] = &[
    EditorialPalette {
        id: "variacion_1",
        name: "Verde y rosa",
        background: "#0F3B2F",
        support: "#A7DCC5",
        accent: "#FF2E8B",
    },
    EditorialPalette {
        id: "variacion_2",
        name: "Crema y azul",
        background: "#EAE0CD",
        support: "#3D2318",
        accent: "#1F4FFF",
    },
    EditorialPalette {
        id: "variacion_3",
        name: "Azul y amarillo",
        background: "#13284A",
        support: "#A8C8EA",
        accent: "#FFC61A",
    },
    EditorialPalette {
        id: "variacion_4",
        name: "Agua y limón",
        background: "#4D8F8D",
        support: "#FEF0EC",
        accent: "#E5E460",
    },
    EditorialPalette {
        id: "variacion_5",
        name: "Grafito y fresa",
        background: "#2B2E33",
        support: "#E6D6BC",
        accent: "#D93A6E",
    },
    EditorialPalette {
        id: "variacion_6",
        name: "Lima y carmín",
        background: "#D6E18D",
        support: "#2F3E4E",
        accent: "#D9143F",
    },
    EditorialPalette {
        id: "variacion_7",
        name: "Noche y cobre",
        background: "#121037",
        support: "#DAEBF3",
        accent: "#D07B47",
    },
    EditorialPalette {
        id: "variacion_8",
        name: "Marino y jade",
        background: "#141B3A",
        support: "#D9A21B",
        accent: "#3DDC97",
    },
    EditorialPalette {
        id: "referencia",
        name: "Naranja original",
        background: "#E9713D",
        support: "#F6F6F6",
        accent: "#101010",
    },
];

/// Devuelve una variación por identificador; la última es el respaldo.
pub fn editorial_palette(id: &str) -> &'static EditorialPalette {
    EDITORIAL_PALETTES
        .iter()
        .find(|p| p.id == id)
        .unwrap_or(&EDITORIAL_PALETTES[EDITORIAL_PALETTES.len() - 1])
}

/// Catálogo de variaciones editoriales para la interfaz.
pub fn editorial_palettes() -> &'static [EditorialPalette] {
    EDITORIAL_PALETTES
}

/// Colores y opciones de la familia Editorial.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorialStyle {
    pub background: String,
    pub support: String,
    pub accent: String,
    /// Nombre del artista sobre el panel de la foto.
    pub show_artist: bool,
    /// Activa el texto sobre la foto en plantillas que no son Editorial.
    pub photo_text_enabled: bool,
    /// Texto propio sobre la foto; vacío usa el artista.
    pub photo_text: Option<String>,
    /// Desplazamiento horizontal del texto sobre la foto.
    pub photo_text_offset_x: f32,
    /// Desplazamiento vertical del texto sobre la foto.
    pub photo_text_offset_y: f32,
    /// Imagen editorial en la zona superior.
    pub show_cover: bool,
    /// Multiplicador de la imagen dentro de su región, sin cambiar su forma.
    pub cover_scale: f32,
    /// Centro horizontal de la imagen editorial, en fracción del ancho.
    pub cover_x: f32,
    /// Centro vertical de la imagen editorial, en fracción del alto.
    pub cover_y: f32,
    /// Logotipo superior.
    pub show_logo: bool,
    /// Multiplicador del logotipo.
    pub logo_scale: f32,
    /// Centro horizontal del logotipo, en fracción del ancho.
    pub logo_x: f32,
    /// Centro vertical del logotipo, en fracción del alto.
    pub logo_y: f32,
    /// Desplazamiento vertical de la letra, en fracción del alto.
    pub lyric_offset: f32,
    /// Multiplicadores independientes del título, artista y línea de tiempo.
    pub title_scale: f32,
    pub artist_scale: f32,
    pub timeline_scale: f32,
    /// Escalas de álbum, sello y año en la fila de metadatos.
    pub meta_scales: [f32; 3],
}

impl Default for EditorialStyle {
    fn default() -> Self {
        let preset = editorial_palette("referencia");
        Self {
            background: preset.background.into(),
            support: preset.support.into(),
            accent: preset.accent.into(),
            show_artist: true,
            photo_text_enabled: false,
            photo_text: None,
            photo_text_offset_x: 0.0,
            photo_text_offset_y: 0.0,
            show_cover: true,
            cover_scale: 1.0,
            cover_x: 0.4375,
            cover_y: 0.2475,
            show_logo: true,
            logo_scale: 1.0,
            logo_x: 0.11,
            logo_y: 0.08,
            lyric_offset: 0.0,
            title_scale: 1.0,
            artist_scale: 1.0,
            timeline_scale: 1.0,
            meta_scales: [1.0; 3],
        }
    }
}

/// Cómo entra la pantalla final.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndTransition {
    Fade,
    Cut,
}

/// Plataforma del cierre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndScreenKind {
    Youtube,
    Tiktok,
}

impl EndScreenKind {
    pub fn parse(value: &str) -> Self {
        if value == "tiktok" {
            Self::Tiktok
        } else {
            Self::Youtube
        }
    }
}

impl EndTransition {
    pub fn parse(value: &str) -> Self {
        if value == "cut" {
            Self::Cut
        } else {
            Self::Fade
        }
    }
}

/// Configuración de la pantalla final, compartida por todas las plantillas.
#[derive(Debug, Clone, PartialEq)]
pub struct EndScreenStyle {
    pub enabled: bool,
    pub kind: EndScreenKind,
    pub duration_ms: i64,
    pub audio_fade: bool,
    pub transition: EndTransition,
    pub message: String,
    pub cta: String,
    pub show_logo: bool,
    pub show_message: bool,
    pub show_cta: bool,
    pub show_zones: bool,
    pub show_subscribe_video: bool,
    pub background: String,
    pub text: String,
    pub accent: String,
    pub video_label: String,
    pub playlist_label: String,
}

impl Default for EndScreenStyle {
    fn default() -> Self {
        Self {
            enabled: false,
            kind: EndScreenKind::Youtube,
            duration_ms: 6_000,
            audio_fade: true,
            transition: EndTransition::Fade,
            message: "Mira el video completo con letra en el canal".into(),
            cta: "Suscríbete para más".into(),
            show_logo: true,
            show_message: true,
            show_cta: true,
            show_zones: true,
            show_subscribe_video: true,
            background: "#101010".into(),
            text: "#F4EFE2".into(),
            accent: "#C6F24B".into(),
            video_label: "Video recomendado".into(),
            playlist_label: "Lista de reproducción".into(),
        }
    }
}

impl EditorialStyle {
    pub fn from_preset(id: &str, show_artist: bool, show_cover: bool, cover_scale: f32) -> Self {
        let preset = editorial_palette(id);
        Self {
            background: preset.background.into(),
            support: preset.support.into(),
            accent: preset.accent.into(),
            show_artist,
            photo_text_enabled: false,
            photo_text: None,
            photo_text_offset_x: 0.0,
            photo_text_offset_y: 0.0,
            show_cover,
            cover_scale: cover_scale.clamp(0.6, 1.4),
            cover_x: 0.4375,
            cover_y: 0.2475,
            show_logo: true,
            logo_scale: 1.0,
            logo_x: 0.11,
            logo_y: 0.08,
            lyric_offset: 0.0,
            title_scale: 1.0,
            artist_scale: 1.0,
            timeline_scale: 1.0,
            meta_scales: [1.0; 3],
        }
    }

    /// Colores válidos; si un valor manual no es un color, cae al preset.
    pub fn resolved(&self) -> ([u8; 3], [u8; 3], [u8; 3]) {
        let preset = editorial_palette("referencia");
        let parse = |value: &str, fallback: &str| {
            parse_hex_color(value)
                .or_else(|| parse_hex_color(fallback))
                .unwrap_or([0xE9, 0x71, 0x3D])
        };
        (
            parse(&self.background, preset.background),
            parse(&self.support, preset.support),
            parse(&self.accent, preset.accent),
        )
    }

    /// Color de texto sobre el bloque de fondo.
    pub fn ink_on_background(&self) -> String {
        let (background, support, _) = self.resolved();
        let bg = luminance(background);
        let sup = luminance(support);
        let dark = if sup < 0.45 { support } else { [16, 16, 16] };
        let light = if sup > 0.55 { support } else { [246, 246, 246] };
        rgb_hex(if bg > 0.45 { dark } else { light })
    }

    /// Color de texto sobre el panel de la fotografía.
    pub fn ink_on_support(&self) -> String {
        let (background, support, _) = self.resolved();
        let bg = luminance(background);
        let sup = luminance(support);
        let ink = if sup > 0.5 {
            if bg < 0.4 {
                background
            } else {
                [16, 16, 16]
            }
        } else if bg > 0.6 {
            background
        } else {
            [246, 246, 246]
        };
        rgb_hex(ink)
    }

    pub fn accent_rgba(&self) -> [u8; 4] {
        let (_, _, accent) = self.resolved();
        [accent[0], accent[1], accent[2], 255]
    }

    pub fn accent_hex(&self) -> String {
        rgb_hex(self.resolved().2)
    }
}

fn luminance([r, g, b]: [u8; 3]) -> f32 {
    (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0
}

/// Componedor de fotogramas de un proyecto.
pub struct Renderer {
    fonts: Fonts,
    spec: RenderSpec,
    doc: LyricDoc,
    duration_ms: i64,
    bpm: Option<u32>,
    lyric: Pixels,
    progress: Pixels,
    /// Fondo ya compuesto: pizarra, collage y marco.
    board: Raster,
    canvas: Raster,
    /// Caché de piezas rasterizadas, por clave.
    cache: HashMap<String, Arc<Raster>>,
    note: Option<Arc<Raster>>,
    /// Wordmark de esquina, al tamaño de su región.
    wordmark: Option<(Raster, Pixels)>,
    /// Región del wordmark en la plantilla.
    wordmark_region: Option<Pixels>,
    /// Logo original sin escalar, para poder moverlo en vivo durante el ajuste.
    wordmark_base: Option<Arc<Raster>>,
    /// El manifiesto trae una posición global vieja y debe conservarla.
    manual_wordmark: bool,
    /// Etiqueta LETRA, derivada de la región de letra.
    sticker: Option<(Raster, Pixels)>,
    /// Wordmark grande del cierre.
    outro_wordmark: Option<Raster>,
    /// Configuración de la pantalla final.
    end_screen: EndScreenStyle,
    end_screen_start_ms: i64,
    end_screen_art: Option<Arc<Raster>>,
    /// Logo canónico para la pantalla final (cae al wordmark de T1).
    end_logo_base: Option<Arc<Raster>>,
    /// Portada ya encuadrada a su región.
    artwork: Option<(Arc<Raster>, Pixels)>,
    /// Imagen editorial de la familia, limpia y sin máscaras.
    badge: Option<(Arc<Raster>, Pixels)>,
    /// Logotipo del canal en la esquina superior de Editorial.
    editorial_logo: Option<(Arc<Raster>, Pixels)>,
    editorial_logo_base: Option<Arc<Raster>>,
    /// Nombre del artista sobre el panel de la foto.
    artist: Option<(Arc<Raster>, Pixels)>,
    /// Colores y opciones de la familia Editorial.
    editorial: EditorialStyle,
    /// Ficha documental ya rasterizada.
    ficha: Option<(Arc<Raster>, Pixels)>,
    /// Título y artista, ya rasterizados.
    title: Option<(Arc<Raster>, Pixels)>,
    /// Título y artista sobre la barra de progreso editorial.
    track: Option<TrackArt>,
    /// Regiones reservadas para los medios.
    artwork_region: Option<Pixels>,
    ficha_region: Option<Pixels>,
    title_region: Option<Pixels>,
    /// Región del título/artista junto al progreso.
    track_region: Option<Pixels>,
    /// Desplazamiento horizontal del grupo de pista, en fracción del ancho.
    meta_offset_x: f32,
    /// Desplazamiento vertical del grupo de pista, en fracción del alto.
    meta_offset_y: f32,
    /// Región del disco/portada editorial.
    cover_region: Option<Pixels>,
    /// Región del logotipo superior editorial.
    logo_region: Option<Pixels>,
    /// Picos normalizados del audio para dibujar la onda.
    waveform: Vec<f32>,
    /// Nivel de detalle de la ficha.
    ficha_level: FichaLevel,
    /// Si la portada respira con un zoom lentísimo.
    breathe: bool,
    /// Tipografía elegida para las líneas de letra.
    lyric_font: crate::LyricFont,
    /// Tipografía de títulos y artista en la familia cinematográfica.
    title_font: Option<crate::LyricFont>,
    /// Tipografía de metadatos en la familia cinematográfica.
    meta_font: Option<crate::LyricFont>,
    /// Tipografía de tiempos y controles pequeños.
    ui_font: Option<crate::LyricFont>,
    /// Modo de fondo (sólido o portada difuminada).
    backdrop: BackdropMode,
    /// Colores, intensidad y dirección del degradado.
    gradient: GradientStyle,
    /// Composición tipográfica de la letra.
    lyric_layout: LyricLayout,
    /// Estilo de marco para la portada.
    artwork_style: ArtworkStyle,
    /// Estilo de la ficha.
    ficha_style: FichaStyle,
    /// Estilo de la barra de progreso.
    progress_style: ProgressStyle,
    /// Si la portada admite encuadre manual en horizontal.
    framing: bool,
    /// Alineación de la ficha.
    ficha_align: TextAlign,
    /// Si se muestra el sticker `LETRA`.
    show_sticker: bool,
    /// SVG de pizarra guardado para recomponer sobre fondo difuminado en `with_media`.
    board_svg: String,
    /// Búfer reutilizable para encuadrar la portada sin asignar por fotograma.
    scratch: Option<Raster>,
    /// Estilo, paleta y subrayado de la línea activa.
    look: Look,
    /// `true` = barrido de karaoke; `false` = resaltado completo.
    wipe: bool,
    /// Punto focal de la portada dentro de su región (0–1).
    artwork_focus_x: f32,
    artwork_focus_y: f32,
    /// Zoom de la portada sobre el encuadre base.
    artwork_zoom: f32,
    /// Degradaciones silenciosas detectadas al componer (máximo 8, sin repetir).
    ///
    /// El contrato del producto es «lo que ves es lo que sale»: si una capa no
    /// se pudo dibujar, el video sale sin ella **y alguien tiene que enterarse**.
    /// Antes cada `.ok()?` se tragaba el fallo y una estrofa podía evaporarse
    /// sin que ni la preview ni el export dijeran nada.
    warnings: RefCell<Vec<String>>,
}

/// Cuánta información lleva la ficha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FichaLevel {
    /// Artista, álbum, sello · catálogo, año · BPM.
    Full,
    /// Artista y año · BPM.
    Minimal,
    /// Nada.
    Hidden,
}

#[derive(Clone, Copy)]
enum FichaRowKind {
    Artist,
    Title,
    Album,
    Details,
}

impl FichaRowKind {
    fn scale(self, style: &EditorialStyle) -> f32 {
        match self {
            Self::Artist => style.artist_scale,
            Self::Title => style.title_scale,
            Self::Album => style.meta_scales[0],
            Self::Details => (style.meta_scales[1] + style.meta_scales[2]) * 0.5,
        }
        .clamp(0.6, 1.6)
    }
}

impl FichaLevel {
    /// Interpreta el valor del parámetro de plantilla.
    pub fn parse(value: Option<&str>) -> Self {
        match value {
            Some("minimal") => Self::Minimal,
            Some("hidden") => Self::Hidden,
            _ => Self::Full,
        }
    }
}

impl Renderer {
    /// Prepara un compositor para un proyecto.
    pub fn new(
        fonts: Fonts,
        spec: RenderSpec,
        template: &Template,
        doc: &LyricDoc,
        duration_ms: i64,
        skin: &Skin,
    ) -> Result<Self, RenderError> {
        template
            .validate()
            .map_err(|e| RenderError::InvalidTemplate(e.to_string()))?;

        let lyric = template
            .region("lyric")
            .ok_or_else(|| RenderError::InvalidTemplate("falta la región lyric".into()))?;
        let progress = template
            .region("progress")
            .ok_or_else(|| RenderError::InvalidTemplate("falta la región progress".into()))?;

        let lyric = Pixels::from_region(lyric, spec.width, spec.height);
        let progress = Pixels::from_region(progress, spec.width, spec.height);
        let wordmark = template
            .region("wordmark")
            .map(|r| Pixels::from_region(r, spec.width, spec.height));
        let artwork_region = template
            .region("artwork")
            .map(|r| Pixels::from_region(r, spec.width, spec.height));
        let ficha_region = template
            .region("ficha")
            .map(|r| Pixels::from_region(r, spec.width, spec.height));
        let title_region = template
            .region("title")
            .map(|r| Pixels::from_region(r, spec.width, spec.height));
        let track_region = template
            .region("track")
            .map(|r| Pixels::from_region(r, spec.width, spec.height));
        let cover_region = template
            .region("cover")
            .map(|r| Pixels::from_region(r, spec.width, spec.height));
        let logo_region = template
            .region("logo")
            .map(|r| Pixels::from_region(r, spec.width, spec.height));

        let mut renderer = Self {
            fonts,
            spec: spec.clone(),
            doc: doc.clone(),
            duration_ms: duration_ms.max(1),
            bpm: None,
            lyric,
            progress,
            board: Raster::new(spec.width, spec.height),
            canvas: Raster::new(spec.width, spec.height),
            cache: HashMap::new(),
            note: None,
            wordmark: None,
            wordmark_region: wordmark,
            wordmark_base: None,
            manual_wordmark: template.manual_wordmark,
            sticker: None,
            outro_wordmark: None,
            end_screen: EndScreenStyle::default(),
            end_screen_start_ms: 0,
            end_screen_art: None,
            end_logo_base: None,
            artwork: None,
            badge: None,
            editorial_logo: None,
            editorial_logo_base: None,
            artist: None,
            editorial: EditorialStyle::default(),
            ficha: None,
            title: None,
            track: None,
            artwork_region,
            ficha_region,
            title_region,
            track_region,
            meta_offset_x: 0.0,
            meta_offset_y: 0.0,
            cover_region,
            logo_region,
            waveform: Vec::new(),
            ficha_level: FichaLevel::Full,
            breathe: false,
            lyric_font: crate::LyricFont::default(),
            title_font: None,
            meta_font: None,
            ui_font: None,
            backdrop: template.backdrop,
            gradient: GradientStyle::default(),
            lyric_layout: LyricLayout::default(),
            artwork_style: template.artwork_style,
            ficha_style: template.ficha_style,
            progress_style: template.progress_style,
            framing: template.framing,
            ficha_align: template.ficha_align,
            show_sticker: template.sticker,
            board_svg: skin.board_svg.clone(),
            scratch: None,
            look: Look::default(),
            wipe: true,
            artwork_focus_x: 0.5,
            artwork_focus_y: 0.5,
            artwork_zoom: 1.0,
            warnings: RefCell::new(Vec::new()),
        };
        renderer.board = renderer.build_board(skin);
        renderer.note = if template.note {
            renderer.render_note(skin).map(Arc::new)
        } else {
            None
        };
        if template.note && renderer.note.is_none() {
            renderer.warn("la piel no tiene nota utilizable; los huecos quedan sin ella");
        }
        if renderer.show_sticker {
            renderer.sticker = renderer.build_sticker(skin);
            if renderer.sticker.is_none() {
                renderer.warn("la etiqueta LETRA no se pudo rasterizar");
            }
        }

        let brand = skin
            .wordmark_png
            .as_deref()
            .map(Raster::from_png)
            .transpose()
            .map_err(|e| RenderError::Asset(format!("wordmark: {e}")))?
            .map(Arc::new);
        renderer.wordmark = match (brand.as_deref(), wordmark) {
            // El ajuste global viejo se conserva tal cual: solo aplica a
            // proyectos que todavía no migraron a `logo_customized`.
            (Some(base), Some(rect)) if template.manual_wordmark => {
                renderer.build_wordmark(base, rect)
            }
            (Some(base), Some(rect)) => renderer.build_editorial_logo(base, rect),
            _ => None,
        };
        renderer.outro_wordmark = brand
            .as_deref()
            .and_then(|base| renderer.build_outro_wordmark(base));
        // El cierre usa el logotipo oficial del canal, no el wordmark de la
        // plantilla: Editorial no trae uno y el logo debe ser el mismo en todas.
        let end_logo = Raster::from_png(crate::end_screen_assets::LOGO_PNG)
            .ok()
            .map(Arc::new)
            .or_else(|| {
                brand.clone().or_else(|| {
                    Skin::embedded()
                        .wordmark_png
                        .as_deref()
                        .and_then(|bytes| Raster::from_png(bytes).ok())
                        .map(Arc::new)
                })
            });
        renderer.end_logo_base = end_logo;
        renderer.wordmark_base = brand;
        Ok(renderer)
    }

    /// Adjunta la pantalla final y el instante en que empieza.
    pub fn with_end_screen(mut self, style: EndScreenStyle, start_ms: i64) -> Self {
        self.end_screen = style;
        self.end_screen_start_ms = start_ms.max(0);
        self.end_screen_art = if self.end_screen.enabled {
            Some(Arc::new(self.build_end_screen()))
        } else {
            None
        };
        self
    }

    /// Cambia el final del clip sin reconstruir el arte del cierre.
    pub fn set_end_screen_end(&mut self, end_ms: i64) {
        self.end_screen_start_ms = (end_ms - self.end_screen.duration_ms).max(0);
    }

    /// Fija directamente el inicio del cierre (vertical: después del Short).
    pub fn set_end_screen_start(&mut self, start_ms: i64) {
        self.end_screen_start_ms = start_ms.max(0);
    }

    /// Duración configurada del cierre activo.
    pub fn end_screen_duration_ms(&self) -> i64 {
        self.end_screen.duration_ms
    }

    /// Fija el BPM del tema, que gobierna el latido de la nota.
    pub fn with_bpm(mut self, bpm: Option<u32>) -> Self {
        self.bpm = bpm.filter(|b| (20..=300).contains(b));
        self
    }

    /// Adjunta la portada y los datos de la ficha.
    ///
    /// Ambos son opcionales y se resuelven una sola vez: la ficha se reacomoda
    /// según los datos que existan y la portada se encuadra a su región.
    pub fn with_media(mut self, meta: &Meta, artwork: Option<&[u8]>, badge: Option<&[u8]>) -> Self {
        if self.backdrop == BackdropMode::Gradient {
            self.board = self.build_gradient_board(artwork);
        }
        if self.backdrop == BackdropMode::Editorial {
            self.board = self.build_editorial_board();
        }
        if self.backdrop == BackdropMode::AmbientArtwork {
            if let Some(bytes) = artwork {
                if let Some(ambient) = self.build_ambient_board(bytes) {
                    self.board = ambient;
                } else {
                    self.warn("el fondo ambiental no se pudo construir; se usa la pizarra");
                }
            }
        }
        if let Some(region) = self.artwork_region {
            self.artwork = self
                .build_artwork(artwork, region)
                .map(|r| (Arc::new(r), region));
            if artwork.is_some() && self.artwork.is_none() {
                self.warn("la portada embebida no se pudo decodificar; el video sale sin ella");
            }
            self.scratch = Some(Raster::new(region.w as u32, region.h as u32));
        }
        if let Some(region) = self.cover_region {
            if self.backdrop == BackdropMode::Editorial && self.editorial.show_cover {
                if let Some(bytes) = badge {
                    self.badge = self
                        .build_editorial_badge(bytes, region)
                        .map(|(composite, rect)| (Arc::new(composite), rect));
                    if self.badge.is_none() {
                        self.warn(
                            "la imagen del disco no se pudo decodificar; el video sale sin ella",
                        );
                    }
                }
            }
        }
        if self.backdrop == BackdropMode::Editorial && self.editorial.show_logo {
            let logo_base = self
                .editorial_logo_base
                .as_deref()
                .or(self.end_logo_base.as_deref());
            if let (Some(region), Some(base)) = (self.logo_region, logo_base) {
                self.editorial_logo = self
                    .build_editorial_logo(base, region)
                    .map(|(art, rect)| (Arc::new(art), rect));
                if self.editorial_logo.is_none() {
                    self.warn("el logotipo editorial no se pudo decodificar");
                }
            }
        }
        if self.editorial.show_artist || self.editorial.photo_text_enabled {
            if let Some(region) = self.artwork_region {
                let show = if self.backdrop == BackdropMode::Editorial {
                    self.editorial.show_artist
                } else {
                    self.editorial.photo_text_enabled
                };
                if show {
                    self.artist = self
                        .build_editorial_artist(meta, region)
                        .map(|(art, rect)| (Arc::new(art), rect));
                }
            }
        }
        if self.backdrop == BackdropMode::Editorial {
            if let Some(region) = self.track_region {
                self.track = self.build_editorial_track(meta, region);
            }
        }
        if let Some(region) = self.ficha_region {
            self.ficha = self
                .build_ficha(meta, region)
                .map(|r| (Arc::new(r), region));
            let expected = if self.ficha_style == FichaStyle::Editorial {
                !editorial_metadata(meta, self.ficha_level).is_empty()
            } else {
                !ficha_rows(meta, self.ficha_level).is_empty()
            };
            if self.ficha.is_none() && expected {
                self.warn("la ficha no se pudo rasterizar; el video sale sin ella");
            }
        }
        if let Some(region) = self.title_region {
            self.title = self
                .build_title(meta, region)
                .map(|r| (Arc::new(r), region));
            if self.title.is_none() && clean(&meta.title).is_some() {
                self.warn("el título no se pudo rasterizar");
            }
        }
        self
    }

    /// Fija el estilo, la paleta y el subrayado de la letra.
    pub fn with_look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// Elige entre barrido progresivo y resaltado completo.
    pub fn with_wipe(mut self, wipe: bool) -> Self {
        self.wipe = wipe;
        self
    }

    /// Elige colores, intensidad y dirección del degradado de fondo.
    pub fn with_gradient(mut self, gradient: GradientStyle) -> Self {
        self.gradient = gradient;
        self
    }

    /// Desplaza en bloque las regiones de la ficha, el título y la pista.
    /// La línea de tiempo queda fija como referencia. Debe llamarse antes de
    /// `with_media`, que rasteriza esas regiones.
    pub fn with_meta_offset(mut self, x: f32, y: f32) -> Self {
        self.meta_offset_x = x.clamp(-0.5, 0.5);
        self.meta_offset_y = y.clamp(-0.5, 0.5);
        let dx = self.meta_offset_x * self.spec.width as f32;
        let dy = self.meta_offset_y * self.spec.height as f32;
        let frame_w = self.spec.width as f32;
        let frame_h = self.spec.height as f32;
        let shift = |region: &mut Pixels| {
            region.x = (region.x + dx).clamp(0.0, (frame_w - region.w).max(0.0));
            region.y = (region.y + dy).clamp(0.0, (frame_h - region.h).max(0.0));
        };
        if let Some(region) = self.ficha_region.as_mut() {
            shift(region);
        }
        if let Some(region) = self.title_region.as_mut() {
            shift(region);
        }
        if let Some(region) = self.track_region.as_mut() {
            shift(region);
        }
        self
    }

    /// Aplica el desplazamiento del grupo a un rectángulo ya calculado.
    fn meta_rect(&self, rect: Pixels) -> Pixels {
        let frame_w = self.spec.width as f32;
        let frame_h = self.spec.height as f32;
        Pixels {
            x: (rect.x + self.meta_offset_x * frame_w).clamp(0.0, (frame_w - rect.w).max(0.0)),
            y: (rect.y + self.meta_offset_y * frame_h).clamp(0.0, (frame_h - rect.h).max(0.0)),
            ..rect
        }
    }

    /// Elige los tres colores y las opciones de la familia Editorial.
    pub fn with_editorial(mut self, editorial: EditorialStyle) -> Self {
        let dy = editorial.lyric_offset.clamp(-0.4, 0.4) * self.spec.height as f32;
        self.lyric.y =
            (self.lyric.y + dy).clamp(0.0, (self.spec.height as f32 - self.lyric.h).max(0.0));
        self.editorial = editorial;
        if !self.editorial.show_logo {
            self.wordmark = None;
            self.outro_wordmark = None;
        } else if !self.manual_wordmark {
            if let (Some(base), Some(region)) =
                (self.wordmark_base.as_deref(), self.wordmark_region)
            {
                self.wordmark = self.build_editorial_logo(base, region);
            }
        }
        self
    }

    /// Carga el logotipo propio del canal. Sustituye al wordmark de la piel en
    /// las familias que lo tienen y al logo superior de Editorial.
    pub fn with_editorial_logo(mut self, bytes: Option<&[u8]>) -> Self {
        self.editorial_logo_base = bytes
            .and_then(|data| Raster::from_image_bytes(data).ok())
            .map(Arc::new);
        if self.editorial.show_logo {
            if let Some(base) = self.editorial_logo_base.as_deref() {
                // El arrastre reconstruye desde la base: si hay logo propio,
                // debe previsualizar ese logo y no el wordmark de la piel.
                self.wordmark_base = self.editorial_logo_base.clone();
                self.outro_wordmark = self.build_outro_wordmark(base);
                if let Some(region) = self.logo_region {
                    self.editorial_logo = self
                        .build_editorial_logo(base, region)
                        .map(|(art, rect)| (Arc::new(art), rect));
                } else if let Some(region) = self.wordmark_region {
                    self.wordmark = self.build_editorial_logo(base, region);
                }
            }
        }
        self
    }

    /// Ajusta tamaño, peso, color, alineación y aire de la letra.
    pub fn with_lyric_layout(mut self, layout: LyricLayout) -> Self {
        self.lyric_layout = layout;
        self
    }

    /// Ajusta el encuadre de la portada dentro de su región.
    pub fn with_artwork_framing(mut self, x: f32, y: f32, zoom: f32) -> Self {
        self.artwork_focus_x = x.clamp(0.0, 1.0);
        self.artwork_focus_y = y.clamp(0.0, 1.0);
        self.artwork_zoom = zoom.clamp(1.0, 3.0);
        self
    }

    /// Mueve el logo en memoria para la previsualización del arrastre.
    ///
    /// No toca el manifiesto ni el sidecar: el ajuste se guarda al soltar.
    pub fn move_wordmark(&mut self, center_x: f32, center_y: f32) -> bool {
        let center = (center_x.clamp(0.0, 1.0), center_y.clamp(0.0, 1.0));
        // Editorial V usa la región `logo`; Chicha y Gradiente, `wordmark`.
        if let (Some(base), Some(region)) = (
            self.editorial_logo_base
                .as_deref()
                .or(self.end_logo_base.as_deref()),
            self.logo_region,
        ) {
            return match self.build_logo_at(base, region, Some(center)) {
                Some((art, rect)) => {
                    self.editorial_logo = Some((Arc::new(art), rect));
                    true
                }
                None => false,
            };
        }
        let (Some(base), Some(region)) = (self.wordmark_base.as_deref(), self.wordmark_region)
        else {
            return false;
        };
        match self.build_logo_at(base, region, Some(center)) {
            Some(moved) => {
                self.wordmark = Some(moved);
                true
            }
            None => false,
        }
    }

    /// Rectángulo real del logo visible en coordenadas 0-1.
    pub fn wordmark_box(&self) -> Option<(f32, f32, f32, f32)> {
        let rect = self
            .wordmark
            .as_ref()
            .map(|(_, rect)| rect)
            .or_else(|| self.editorial_logo.as_ref().map(|(_, rect)| rect))?;
        let frame_w = self.spec.width as f32;
        let frame_h = self.spec.height as f32;
        Some((
            rect.x / frame_w,
            rect.y / frame_h,
            rect.w / frame_w,
            rect.h / frame_h,
        ))
    }

    /// Registra una degradación para que el export la reporte en vez de
    /// tragársela. Se ignora si ya se avisó lo mismo o si hay demasiadas.
    fn warn(&self, msg: &str) {
        let mut list = self.warnings.borrow_mut();
        if list.len() < 8 && !list.iter().any(|w| w == msg) {
            list.push(msg.to_string());
        }
    }

    /// Vacía y devuelve las degradaciones acumuladas al componer.
    pub fn take_warnings(&self) -> Vec<String> {
        std::mem::take(&mut *self.warnings.borrow_mut())
    }

    /// Ajusta el nivel de ficha y el movimiento de la portada.
    ///
    /// Debe llamarse **antes** de [`Renderer::with_media`], que es quien
    /// rasteriza la ficha.
    pub fn with_options(mut self, ficha: FichaLevel, breathe: bool) -> Self {
        self.ficha_level = ficha;
        self.breathe = breathe;
        self
    }

    /// Adjunta los picos de la onda, en 0..1.
    pub fn with_waveform(mut self, peaks: Vec<f32>) -> Self {
        self.waveform = peaks;
        self
    }

    /// Fija la tipografía usada para las líneas de letra.
    pub fn with_lyric_font(mut self, font: crate::LyricFont) -> Self {
        self.lyric_font = font;
        self
    }

    /// Fija las familias de los roles de la familia cinematográfica.
    pub fn with_cinematic_fonts(
        mut self,
        title: crate::LyricFont,
        meta: crate::LyricFont,
        ui: crate::LyricFont,
    ) -> Self {
        self.title_font = Some(title);
        self.meta_font = Some(meta);
        self.ui_font = Some(ui);
        self
    }

    /// Altura reservada a la onda dentro de la barra.
    fn build_artwork(&self, bytes: Option<&[u8]>, region: Pixels) -> Option<Raster> {
        let image = Raster::from_image_bytes(bytes?).ok()?;
        let mut layer = Raster::new(region.w as u32, region.h as u32);

        // Encuadre tipo "cover": escala al mayor de los dos ejes y recorta.
        // El zoom y el punto focal permiten elegir qué parte de la imagen se ve
        // cuando la proporción original no coincide con la región. En
        // horizontal solo se aplican si la plantilla lo permite.
        let vertical = self.spec.height > self.spec.width;
        let apply_framing = vertical || self.framing;
        let focus_x = if apply_framing {
            self.artwork_focus_x
        } else {
            0.5
        };
        let focus_y = if apply_framing {
            self.artwork_focus_y
        } else {
            0.5
        };
        let zoom = if apply_framing {
            self.artwork_zoom
        } else {
            1.0
        };
        let scale = f32::max(
            region.w / image.width() as f32,
            region.h / image.height() as f32,
        ) * zoom;
        let drawn_w = image.width() as f32 * scale;
        let drawn_h = image.height() as f32 * scale;
        let center_x = region.w / 2.0 + (0.5 - focus_x) * drawn_w;
        let center_y = region.h / 2.0 + (0.5 - focus_y) * drawn_h;
        layer.draw_centered(&image, center_x, center_y, scale, 1.0);
        if self.artwork_style == ArtworkStyle::Cinematic {
            self.apply_cinematic_mask(&mut layer, region);
        }
        Some(layer)
    }

    /// Funde los bordes de la foto con el fondo para que no parezca un rectángulo.
    fn apply_cinematic_mask(&self, layer: &mut Raster, region: Pixels) {
        let width = layer.width() as f32;
        let height = layer.height() as f32;
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let smooth = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let photo_right = region.x > self.spec.width as f32 * 0.25;
        let photo_left = region.x + region.w < self.spec.width as f32 * 0.75;
        let side_fade = (width * 0.30).max(1.0);
        let bottom_fade = (height * 0.16).max(1.0);
        let edge_fade = (width * 0.06).max(1.0);

        for y in 0..layer.height() {
            for x in 0..layer.width() {
                let mut alpha = 1.0f32;
                if photo_right {
                    alpha *= smooth(x as f32 / side_fade);
                    alpha *= smooth((height - 1.0 - y as f32) / bottom_fade);
                } else if photo_left {
                    alpha *= smooth((width - 1.0 - x as f32) / side_fade);
                    alpha *= smooth((height - 1.0 - y as f32) / bottom_fade);
                } else {
                    // Foto superior a todo el ancho: funde el pie y los lados.
                    alpha *= smooth((height - 1.0 - y as f32) / (height * 0.30).max(1.0));
                    alpha *= smooth(x as f32 / edge_fade);
                    alpha *= smooth((width - 1.0 - x as f32) / edge_fade);
                }
                if alpha >= 0.999 {
                    continue;
                }
                let index = (y as usize * layer.width() as usize + x as usize) * 4;
                let data = layer.pixmap.data_mut();
                data[index] = (data[index] as f32 * alpha) as u8;
                data[index + 1] = (data[index + 1] as f32 * alpha) as u8;
                data[index + 2] = (data[index + 2] as f32 * alpha) as u8;
                data[index + 3] = (data[index + 3] as f32 * alpha) as u8;
            }
        }
    }

    /// Rasteriza el título y el artista del formato vertical.
    fn build_title(&self, meta: &Meta, region: Pixels) -> Option<Raster> {
        let title = clean(&meta.title)?.to_uppercase();
        let artist = clean(&meta.artist).unwrap_or_default();
        let base = (region.h * 0.62).clamp(10.0, 190.0);
        let mut size = base * self.editorial.title_scale.clamp(0.6, 1.6);
        let mut small = base * 0.38 * self.editorial.artist_scale.clamp(0.6, 1.6);
        let needed = size * 1.05 + small * 1.2;
        if needed > region.h {
            let fit = region.h / needed;
            size *= fit;
            small *= fit;
        }
        let width = 4000.0;
        let height = size * 1.05 + small * 1.2 + size * 0.35;

        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
  <defs>
    <linearGradient id="t" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="{a}"/>
      <stop offset="45%" stop-color="{b}"/>
      <stop offset="100%" stop-color="{c}"/>
    </linearGradient>
  </defs>
  <text x="{cx}" y="{y1}" text-anchor="middle" font-family="Bungee" font-size="{size}"
        fill="url(#t)" stroke="#08211F" stroke-width="{stroke}" stroke-linejoin="round"
        paint-order="stroke">{title}</text>
  <text x="{cx}" y="{y2}" text-anchor="middle" font-family="Sniglet" font-weight="800"
        font-size="{small}" fill="#C9C3B4">{artist}</text>
</svg>"##,
            cx = width / 2.0,
            a = self.look.palette.a,
            b = self.look.palette.b,
            c = self.look.palette.c,
            y1 = size * 1.05,
            y2 = size * 1.05 + small * 1.2,
            size = size,
            small = small,
            stroke = size * 0.09,
            title = escape_xml(&title),
            artist = escape_xml(artist),
            width = width,
            height = height,
        );

        self.fit_art(&svg, region.w)
    }

    /// Rasteriza un SVG y lo ajusta al ancho disponible.
    fn fit_art(&self, svg: &str, max_w: f32) -> Option<Raster> {
        self.fit_art_with(svg, max_w, None)
    }

    /// Rasteriza un SVG y lo ajusta a la caja disponible.
    fn fit_art_with(&self, svg: &str, max_w: f32, max_h: Option<f32>) -> Option<Raster> {
        let first = rasterize(&self.fonts, svg).ok()?;
        let (_, _, w, h) = first.ink_bbox()?;

        let mut scale = if w as f32 > max_w {
            max_w / w as f32
        } else {
            1.0
        };
        if let Some(max_h) = max_h {
            if h as f32 > max_h {
                scale = scale.min(max_h / h as f32);
            }
        }

        let full = if (scale - 1.0).abs() > f32::EPSILON {
            rasterize_scaled(&self.fonts, svg, scale).ok()?
        } else {
            first
        };

        let (bx, by, bw, bh) = full.ink_bbox()?;
        full.crop(bx as i32, by as i32, bw, bh)
    }

    /// Rasteriza la ficha documental, omitiendo lo que no existe.
    fn build_ficha(&self, meta: &Meta, region: Pixels) -> Option<Raster> {
        if self.ficha_style == FichaStyle::Cinematic {
            return self.build_cinematic_ficha(meta, region);
        }
        if self.ficha_style == FichaStyle::Editorial {
            return self.build_editorial_ficha(meta, region);
        }
        let rows = ficha_rows(meta, self.ficha_level);
        if rows.is_empty() {
            return None;
        }

        let base = (region.h / (rows.len() as f32 * 1.55 + 0.3)).clamp(8.0, 34.0);
        let mut sizes: Vec<f32> = rows
            .iter()
            .map(|(_, _, kind)| base * kind.scale(&self.editorial))
            .collect();
        let total: f32 = sizes.iter().map(|size| size * 1.55).sum::<f32>() + base * 0.3;
        if total > region.h {
            let fit = region.h / total;
            for size in &mut sizes {
                *size *= fit;
            }
        }
        let (x, anchor) = match self.ficha_align {
            TextAlign::Left => (0.0, "start"),
            TextAlign::Center => (region.w / 2.0, "middle"),
            TextAlign::Right => (region.w, "end"),
        };
        let mut body = String::new();
        let mut cursor = 0.0;
        for ((line, color, _), size) in rows.iter().zip(sizes.iter()) {
            let y = cursor + size * 1.15;
            body.push_str(&format!(
                "<text x=\"{x}\" y=\"{y}\" text-anchor=\"{anchor}\" font-family=\"Sniglet\" font-weight=\"800\" \
                 font-size=\"{size}\" letter-spacing=\"0.5\" fill=\"{color}\">{}</text>\n",
                escape_xml(line)
            ));
            cursor += size * 1.55;
        }

        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\">\n{body}</svg>",
            region.w as u32, region.h as u32
        );
        rasterize(&self.fonts, &svg).ok()
    }

    /// Ficha compacta de las plantillas cinematográficas.
    fn build_cinematic_ficha(&self, meta: &Meta, region: Pixels) -> Option<Raster> {
        // La jerarquía no es un solo selector: el nombre y el título usan la
        // familia display; álbum y sello/año, la de metadatos.
        let title_font = self.title_font.as_ref().unwrap_or(&self.lyric_font);
        let meta_font = self.meta_font.as_ref().unwrap_or(&self.lyric_font);
        let mut rows: Vec<(String, &str, &crate::LyricFont, u16, FichaRowKind)> = Vec::new();
        if let Some(artist) = clean(&meta.artist) {
            rows.push((
                artist.to_uppercase(),
                "#E9E4F5",
                title_font,
                700,
                FichaRowKind::Artist,
            ));
        }
        if let Some(title) = clean(&meta.title) {
            rows.push((
                title.to_uppercase(),
                "#FFFFFF",
                title_font,
                700,
                FichaRowKind::Title,
            ));
        }
        if self.ficha_level == FichaLevel::Full {
            if let Some(album) = clean(&meta.album) {
                rows.push((
                    album.to_uppercase(),
                    "#BDB6CC",
                    meta_font,
                    600,
                    FichaRowKind::Album,
                ));
            }
            let mut bottom = Vec::new();
            if let Some(label) = clean(&meta.label) {
                bottom.push(label.to_string());
            }
            if let Some(year) = meta.year {
                bottom.push(year.to_string());
            }
            if !bottom.is_empty() {
                rows.push((
                    bottom.join(" · "),
                    "#8B849C",
                    meta_font,
                    500,
                    FichaRowKind::Details,
                ));
            }
        }
        if rows.is_empty() {
            return None;
        }

        let base = (region.h / (rows.len() as f32 * 1.5 + 0.35)).clamp(10.0, 28.0);
        let mut sizes: Vec<f32> = rows
            .iter()
            .map(|(_, _, _, _, kind)| base * kind.scale(&self.editorial))
            .collect();
        let total: f32 = sizes.iter().map(|size| size * 1.5).sum::<f32>() + base * 0.35;
        if total > region.h {
            let fit = region.h / total;
            for size in &mut sizes {
                *size *= fit;
            }
        }
        let mut body = String::new();
        let mut cursor = 0.0;
        for ((line, color, font, weight, _), size) in rows.iter().zip(sizes.iter()) {
            let y = cursor + size * 1.15;
            body.push_str(&format!(
                "<text x=\"0\" y=\"{y}\" font-family=\"{}\" font-weight=\"{weight}\" font-size=\"{size}\" \
                 letter-spacing=\"1.6\" fill=\"{color}\">{}</text>\n",
                escape_xml(&font.family),
                escape_xml(line),
            ));
            cursor += size * 1.5;
        }
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\">\n{body}</svg>",
            region.w as u32, region.h as u32
        );
        rasterize(&self.fonts, &svg).ok()
    }

    /// Compone el fotograma del instante `t_ms` y lo deja en el lienzo.
    pub fn compose(&mut self, t_ms: i64) -> &Raster {
        self.canvas.copy_from(&self.board);
        self.draw_media(t_ms);

        let display = display_at(&self.doc, self.duration_ms, t_ms);
        let outro = matches!(&display, Display::Tail { outro: true, .. });

        match display {
            Display::Idle => {}
            Display::Active(cue) => {
                let prev = self.previous_of(&cue);
                if self.lyric_layout.lines >= 3 {
                    self.draw_prev(prev);
                }
                let since = cue.start_ms.map(|s| t_ms - s).unwrap_or(ENTRY_MS);
                let progress = active_line_progress(&self.doc, &cue, t_ms);
                let bottom = self.draw_active(&cue.text, since, progress);
                if self.lyric_layout.lines >= 2 {
                    if let Some(next) = self.doc.next_after_active(t_ms) {
                        let next = next.clone();
                        let gap = (self.lyric.h * 0.03 * self.lyric_layout.gap).max(10.0) as i32;
                        self.draw_next(&next.text, bottom + gap);
                    }
                }
            }
            Display::Gap {
                since_ms,
                show_note,
                ..
            } => {
                let prev = self.doc.active_at(t_ms).cloned();
                // Solo la opción de tres bloques conserva la anterior. Con
                // «activa y siguiente» el hueco muestra la próxima, nunca la
                // que ya se cantó.
                if self.lyric_layout.lines >= 3 {
                    self.draw_prev(prev);
                }
                if self.lyric_layout.lines >= 2 {
                    if let Some(next) = self.doc.next_after(t_ms.saturating_sub(1)) {
                        let next = next.clone();
                        self.draw_next(&next.text, 0);
                    }
                }
                if show_note {
                    self.draw_note(t_ms - since_ms);
                }
            }
            Display::Tail { since_ms, outro } => {
                let prev = self.doc.active_at(t_ms).cloned();
                if outro {
                    let p = ((t_ms - (self.duration_ms - OUTRO_MS)) as f32 / 400.0).clamp(0.0, 1.0);
                    if self.lyric_layout.lines >= 3 {
                        self.draw_prev_faded(prev, 1.0 - p);
                    }
                    self.draw_outro(t_ms);
                } else {
                    if self.lyric_layout.lines >= 3 {
                        self.draw_prev(prev);
                    }
                    self.draw_note(t_ms - since_ms);
                }
            }
        }

        if !outro && self.progress_style == ProgressStyle::Editorial {
            self.draw_editorial_track();
        }
        self.draw_progress(t_ms);
        if !outro {
            if self.show_sticker {
                self.draw_sticker();
            }
            self.draw_corner_wordmark();
        }
        if self.end_screen.enabled && t_ms >= self.end_screen_start_ms {
            let p = match self.end_screen.transition {
                EndTransition::Cut => 1.0,
                EndTransition::Fade => {
                    ((t_ms - self.end_screen_start_ms) as f32 / 400.0).clamp(0.0, 1.0)
                }
            };
            if let Some(art) = self.end_screen_art.as_deref() {
                self.canvas.draw(art, 0, 0, p);
            }
        }
        &self.canvas
    }

    /// Avance de la barra de progreso, de 0 a 1.
    pub fn progress_at(&self, t_ms: i64) -> f32 {
        (t_ms as f32 / self.duration_ms as f32).clamp(0.0, 1.0)
    }

    // --- capas -----------------------------------------------------------------

    /// Dibuja la portada con su borde y la ficha documental.
    fn draw_media(&mut self, t_ms: i64) {
        if let Some((art, rect)) = self.artwork.clone() {
            match self.artwork_style {
                ArtworkStyle::Framed => {
                    let pad =
                        (self.spec.width.min(self.spec.height) as f32 * 0.0055).clamp(2.0, 8.0);
                    let cream = [0xF4, 0xEF, 0xE2, 0xFF];
                    // Solo el marco: el interior queda libre para que un PNG
                    // recortado conserve su transparencia.
                    self.canvas.fill_rect(
                        rect.x - pad,
                        rect.y - pad,
                        rect.w + pad * 2.0,
                        pad,
                        cream,
                    );
                    self.canvas.fill_rect(
                        rect.x - pad,
                        rect.y + rect.h,
                        rect.w + pad * 2.0,
                        pad,
                        cream,
                    );
                    self.canvas
                        .fill_rect(rect.x - pad, rect.y, pad, rect.h, cream);
                    self.canvas
                        .fill_rect(rect.x + rect.w, rect.y, pad, rect.h, cream);
                }
                ArtworkStyle::Polaroid => {
                    let side = (rect.w * 0.032).clamp(4.0, 18.0);
                    let bottom = (rect.w * 0.105).clamp(12.0, 56.0);
                    let shadow = (side * 0.55).max(3.0);
                    self.canvas.fill_rect(
                        rect.x - side + shadow,
                        rect.y - side + shadow,
                        rect.w + side * 2.0,
                        rect.h + side + bottom,
                        [0x00, 0x00, 0x00, 120],
                    );
                    let cream = [0xF4, 0xEF, 0xE2, 0xFF];
                    self.canvas.fill_rect(
                        rect.x - side,
                        rect.y - side,
                        rect.w + side * 2.0,
                        side,
                        cream,
                    );
                    self.canvas
                        .fill_rect(rect.x - side, rect.y, side, rect.h, cream);
                    self.canvas
                        .fill_rect(rect.x + rect.w, rect.y, side, rect.h, cream);
                    self.canvas.fill_rect(
                        rect.x - side,
                        rect.y + rect.h,
                        rect.w + side * 2.0,
                        side + bottom,
                        cream,
                    );
                    // Cinta chicha decorativa arriba de la polaroid.
                    let tape_w = rect.w * 0.28;
                    let tape_h = (side * 1.15).max(6.0);
                    self.canvas.fill_rect(
                        rect.x + (rect.w - tape_w) / 2.0,
                        rect.y - side - tape_h * 0.45,
                        tape_w,
                        tape_h,
                        [0xE8, 0x32, 0x6E, 230],
                    );
                }
                ArtworkStyle::Bleed => {}
                ArtworkStyle::Cinematic => {}
            }

            if self.breathe {
                // Zoom lentísimo dentro de la región: el encuadre se recompone
                // en el búfer reutilizable para no invadir el borde ni asignar por frame.
                let p = self.progress_at(t_ms);
                let scale = 1.0 + 0.05 * p;
                if let Some(mut scratch) = self.scratch.take() {
                    scratch.fill([0, 0, 0, 0]);
                    scratch.draw_centered(&art, rect.w / 2.0, rect.h / 2.0, scale, 1.0);
                    self.canvas
                        .draw(&scratch, rect.x as i32, rect.y as i32, 1.0);
                    self.scratch = Some(scratch);
                }
            } else {
                self.canvas.draw(&art, rect.x as i32, rect.y as i32, 1.0);
            }
        }
        if let Some((badge, rect)) = self.badge.clone() {
            self.canvas.draw(&badge, rect.x as i32, rect.y as i32, 1.0);
        }
        if let Some((logo, rect)) = self.editorial_logo.clone() {
            self.canvas.draw(&logo, rect.x as i32, rect.y as i32, 1.0);
        }
        if let Some((artist, rect)) = self.artist.clone() {
            self.canvas
                .draw(&artist, rect.x as i32, rect.y as i32, 0.96);
        }
        if let Some((ficha, rect)) = self.ficha.clone() {
            self.canvas.draw(&ficha, rect.x as i32, rect.y as i32, 1.0);
        }
        if let Some((title, rect)) = self.title.clone() {
            let x = (rect.x + (rect.w - title.width() as f32) / 2.0) as i32;
            self.canvas.draw(&title, x, rect.y as i32, 1.0);
        }
    }

    fn clock_size(&self) -> f32 {
        let base = (self.spec.width.min(self.spec.height) as f32 * 0.026).clamp(12.0, 32.0);
        base * self.editorial.timeline_scale.clamp(0.6, 1.6)
    }

    fn draw_progress(&mut self, t_ms: i64) {
        if self.progress_style == ProgressStyle::Cinematic {
            self.draw_cinematic_progress(t_ms);
            return;
        }
        if self.progress_style == ProgressStyle::Editorial {
            self.draw_editorial_progress(t_ms);
            return;
        }
        let p = self.progress_at(t_ms);
        let region = self.progress;

        // Los tiempos van a los costados, dentro de la barra: así la ficha tiene
        // aire arriba y no se pisan. El margen escala con el tamaño del texto.
        let inset = (self.clock_size() * 3.4).min(region.w * 0.22);
        let wave_x = region.x + inset;
        let wave_w = (region.w - inset * 2.0).max(10.0);

        if self.waveform.is_empty() {
            self.canvas
                .fill_rect(wave_x, region.y, wave_w, region.h, [0x2A, 0x2A, 0x2A, 0xFF]);
            self.canvas
                .fill_rect(wave_x, region.y, wave_w * p, region.h, LIME);
        } else {
            let n = self.waveform.len();
            let pitch = wave_w / n as f32;
            let bar = (pitch * 0.55).max(1.5);

            for (i, value) in self.waveform.iter().enumerate() {
                let played = (i as f32 / n as f32) <= p;
                let h = (value * region.h).max(1.5);
                let x = wave_x + i as f32 * pitch;
                let y = region.y + (region.h - h) / 2.0;
                let color = if played {
                    LIME
                } else {
                    [0x55, 0x55, 0x50, 0xFF]
                };
                self.canvas.fill_rect(x, y, bar, h, color);
            }
        }

        let elapsed = clock(t_ms.max(0));
        let total = clock(self.duration_ms);
        if let Some(art) = self.small_text(&elapsed) {
            let y = region.y + (region.h - art.height() as f32) / 2.0;
            self.canvas.draw(&art, region.x as i32, y as i32, 0.9);
        }
        if let Some(art) = self.small_text(&total) {
            let x = (region.x + region.w - art.width() as f32) as i32;
            let y = region.y + (region.h - art.height() as f32) / 2.0;
            self.canvas.draw(&art, x, y as i32, 0.9);
        }
    }

    /// Barra discreta: una línea fina y los tiempos, sin onda.
    fn draw_cinematic_progress(&mut self, t_ms: i64) {
        let p = self.progress_at(t_ms);
        let region = self.progress;
        let line_y = region.y + region.h * 0.82;
        let thickness = (region.h * 0.09).max(1.5);
        self.canvas
            .fill_rect(region.x, line_y, region.w, thickness, [255, 255, 255, 38]);
        self.canvas.fill_rect(
            region.x,
            line_y,
            region.w * p,
            thickness,
            hex_rgba(self.look.palette.c),
        );
        if let Some(art) = self.cinematic_text(&clock(t_ms.max(0))) {
            let y = region.y + (region.h * 0.55 - art.height() as f32).max(0.0) / 2.0;
            self.canvas.draw(&art, region.x as i32, y as i32, 0.85);
        }
        let total = clock(self.duration_ms);
        if let Some(art) = self.cinematic_text(&total) {
            let x = (region.x + region.w - art.width() as f32) as i32;
            let y = region.y + (region.h * 0.55 - art.height() as f32).max(0.0) / 2.0;
            self.canvas.draw(&art, x, y as i32, 0.55);
        }
    }

    /// Barra editorial: glifo de pausa, tiempos y línea de acento.
    fn draw_editorial_progress(&mut self, t_ms: i64) {
        let p = self.progress_at(t_ms);
        let region = self.progress;
        let ink = parse_hex_color(&self.editorial.ink_on_background()).unwrap_or([16, 16, 16]);
        let accent = self.editorial.accent_rgba();
        let scale = self.editorial.timeline_scale.clamp(0.6, 1.6);
        let glyph = (region.h * 0.82 * scale)
            .min(region.w * 0.09 * scale)
            .min(region.h * 1.15)
            .max(12.0);
        let gx = region.x;
        let gy = region.y + (region.h - glyph) / 2.0;
        let border = (glyph * 0.09).max(1.5);
        let ink_rgba = [ink[0], ink[1], ink[2], 230];
        self.canvas.fill_rect(gx, gy, glyph, border, ink_rgba);
        self.canvas
            .fill_rect(gx, gy + glyph - border, glyph, border, ink_rgba);
        self.canvas.fill_rect(gx, gy, border, glyph, ink_rgba);
        self.canvas
            .fill_rect(gx + glyph - border, gy, border, glyph, ink_rgba);

        let bar_w = (glyph * 0.12).max(2.0);
        let bar_h = glyph * 0.42;
        let bar_gap = glyph * 0.14;
        let center = gx + glyph / 2.0;
        let bar_y = gy + (glyph - bar_h) / 2.0;
        self.canvas
            .fill_rect(center - bar_gap / 2.0 - bar_w, bar_y, bar_w, bar_h, accent);
        self.canvas
            .fill_rect(center + bar_gap / 2.0, bar_y, bar_w, bar_h, accent);

        let size = (region.h * 0.40 * scale).clamp(9.0, 32.0);
        let color = rgb_hex(ink);
        let elapsed =
            self.editorial_text_art(&clock(t_ms.max(0)), size, 500, &color, region.w * 0.22);
        let total =
            self.editorial_text_art(&clock(self.duration_ms), size, 500, &color, region.w * 0.22);
        let gap = (glyph * 0.5).max(8.0);
        let mut line_start = gx + glyph + gap;
        if let Some(art) = elapsed {
            let y = region.y + (region.h - art.height() as f32) / 2.0;
            self.canvas.draw(&art, line_start as i32, y as i32, 0.9);
            line_start += art.width() as f32 + gap;
        }
        let mut line_end = region.x + region.w;
        if let Some(art) = total {
            let x = region.x + region.w - art.width() as f32;
            let y = region.y + (region.h - art.height() as f32) / 2.0;
            self.canvas.draw(&art, x as i32, y as i32, 0.65);
            line_end = x - gap;
        }
        let thickness = (region.h * 0.07 * scale).max(1.5);
        let line_y = region.y + region.h / 2.0 - thickness / 2.0;
        let line_w = (line_end - line_start).max(10.0);
        self.canvas.fill_rect(
            line_start,
            line_y,
            line_w,
            thickness,
            [ink[0], ink[1], ink[2], 70],
        );
        self.canvas
            .fill_rect(line_start, line_y, line_w * p, thickness, accent);
    }

    /// Texto pequeño con la tipografía de interfaz, para la barra cinematográfica.
    fn cinematic_text(&mut self, text: &str) -> Option<Arc<Raster>> {
        let size = (self.clock_size() * 0.8).clamp(10.0, 24.0);
        let (family, weight) = self
            .ui_font
            .as_ref()
            .map(|font| (font.family.clone(), font.weight))
            .unwrap_or_else(|| (self.lyric_font.family.clone(), self.lyric_font.weight));
        let key = format!("c{}|{text}", size.round() as i32);
        if !self.cache.contains_key(&key) {
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="80"><text x="2" y="{}" font-family="{}" font-weight="{}" font-size="{size}" letter-spacing="1.5" fill="#D8D2E8">{}</text></svg>"##,
                size * 1.25,
                escape_xml(&family),
                weight,
                escape_xml(text)
            );
            let full = rasterize(&self.fonts, &svg).ok()?;
            let (bx, by, bw, bh) = full.ink_bbox()?;
            let cropped = full.crop(bx as i32, by as i32, bw, bh)?;
            self.cache.insert(key.clone(), Arc::new(cropped));
        }
        self.cache.get(&key).cloned()
    }

    /// Texto pequeño y estático, como los tiempos de la barra.
    fn small_text(&mut self, text: &str) -> Option<Arc<Raster>> {
        let size = self.clock_size();
        let key = format!("s{}|{text}", size.round() as i32);
        if !self.cache.contains_key(&key) {
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="80">
  <text x="2" y="{}" font-family="Sniglet" font-weight="800" font-size="{size}" fill="#C9C3B4">{}</text>
</svg>"##,
                size * 1.25,
                escape_xml(text)
            );
            let full = match rasterize(&self.fonts, &svg) {
                Ok(r) => r,
                Err(_) => {
                    self.warn("los tiempos de la barra no se pudieron rasterizar");
                    return None;
                }
            };
            let (bx, by, bw, bh) = full.ink_bbox()?;
            let cropped = full.crop(bx as i32, by as i32, bw, bh)?;
            self.cache.insert(key.clone(), Arc::new(cropped));
        }
        self.cache.get(&key).cloned()
    }

    fn draw_sticker(&mut self) {
        let Some((art, rect)) = self.sticker.clone() else {
            return;
        };
        self.canvas.draw(&art, rect.x as i32, rect.y as i32, 0.96);
    }

    fn draw_corner_wordmark(&mut self) {
        let Some((art, rect)) = self.wordmark.clone() else {
            return;
        };
        self.canvas.draw(&art, rect.x as i32, rect.y as i32, 0.92);
    }

    fn draw_active(&mut self, text: &str, _since_ms: i64, progress: f32) -> i32 {
        // La línea activa se ve desde el primer fotograma en que la máquina de
        // estados la considera activa; no hay fundido de entrada.
        let p = 1.0f32;
        let progress = progress.clamp(0.0, 1.0);
        // La línea aparece en su posición definitiva: sin desplazamiento de
        // entrada que pueda confundirse con un cambio de línea.
        let offset = 0;
        let lyric = self.lyric;
        let size = self.active_size();
        let mut bottom = (lyric.y + lyric.h * 0.34) as i32;

        if let Some(art) = self.line_art(text, Variant::Active, size) {
            let x = self.lyric_x(art.width() as f32);
            let y = (lyric.y + lyric.h * 0.34) as i32 - offset;

            // Capa pendiente: la línea completa, atenuada. El barrido pinta
            // encima la misma textura, así que no hay desalineación entre la
            // parte cantada y la que falta.
            // Capa pendiente: la línea completa, atenuada. El barrido pinta
            // encima la misma textura, así que no hay desalineación entre la
            // parte cantada y la que falta.
            if self.wipe {
                self.canvas.draw(&art, x, y, p * 0.20);
                self.draw_wipe_line(Wipe {
                    art: &art,
                    x,
                    y,
                    opacity: p,
                    progress,
                    text,
                });
            } else {
                self.canvas.draw(&art, x, y, p);
            }
            bottom = y + art.height() as i32;

            // El subrayado crece con el avance en el barrido; en el resaltado
            // completo aparece con la línea, como antes.
            let underline_alpha = if self.wipe { p * progress } else { p };
            if underline_alpha > 0.02 {
                match self.look.underline {
                    Underline::None => {}
                    Underline::Brush => {
                        let brush_width = (art.width() as f32 * 0.88).round() as u32;
                        if let Some(brush) = self.underline_art(brush_width, size) {
                            let bx = x + (art.width() as i32 - brush.width() as i32) / 2;
                            let by = y + art.height() as i32 + (size * 0.005) as i32;
                            self.canvas.draw(&brush, bx, by, underline_alpha * 0.7);
                        }
                    }
                    Underline::Thin => {
                        let w = art.width() as f32 * 0.86;
                        let thickness = (size * 0.035).max(3.0);
                        let bx = x as f32 + (art.width() as f32 - w) / 2.0;
                        let by = y as f32 + art.height() as f32 + (size * 0.06);
                        let color = hex_rgba(self.look.palette.c);
                        self.canvas.fill_rect(bx, by, w, thickness, color);
                    }
                }
            }
        }

        bottom
    }

    /// Recorta la capa activa para que el color avance de izquierda a derecha.
    ///
    /// Si la línea se partió en dos renglones, el avance respeta el orden de
    /// lectura: primero el renglón de arriba, después el de abajo. No hay
    /// tiempos por palabra en el LRC, así que la proporción se calcula por
    /// caracteres, igual que en KumbiaTag.
    fn draw_wipe_line(&mut self, wipe: Wipe<'_>) {
        let Wipe {
            art,
            x,
            y,
            opacity,
            progress,
            text,
        } = wipe;
        if progress <= 0.0 {
            return;
        }
        // El corte se busca en el hueco real entre renglones, no por altura:
        // al escalar una línea larga, dos renglones pueden quedar por debajo
        // del umbral de altura y el barrido se aplicaba a ambos a la vez.
        let Some(split) = row_split(art) else {
            self.canvas.draw_wipe(art, x, y, opacity, progress);
            return;
        };
        let share = kumbia_core::lyrics::split_line(text)
            .map(|(first, second)| {
                let first = first.chars().count();
                let total = first + second.chars().count();
                if total == 0 {
                    0.5
                } else {
                    first as f32 / total as f32
                }
            })
            .unwrap_or(0.5)
            .clamp(0.05, 0.95);
        let top = art.crop(0, 0, art.width(), split);
        let bottom = art.crop(0, split as i32, art.width(), art.height() - split);
        let top_progress = (progress / share).clamp(0.0, 1.0);
        let bottom_progress = ((progress - share) / (1.0 - share)).clamp(0.0, 1.0);
        if let Some(top) = top {
            self.canvas.draw_wipe(&top, x, y, opacity, top_progress);
        }
        if let Some(bottom) = bottom {
            self.canvas
                .draw_wipe(&bottom, x, y + split as i32, opacity, bottom_progress);
        }
    }

    /// Dibuja la línea siguiente. `min_top` evita que choque con una activa que
    /// ocupa dos renglones.
    fn draw_next(&mut self, text: &str, min_top: i32) {
        let lyric = self.lyric;
        let size = self.active_size() * 0.52;

        if let Some(art) = self.line_art(text, Variant::Next, size) {
            let x = self.lyric_x(art.width() as f32);
            let mut y = (self.next_base() as i32).max(min_top);
            // Si la siguiente va en dos renglones, se sube lo justo para no
            // salir de la región. Si aun así invade la activa, se omite.
            let bottom = (lyric.y + lyric.h) as i32;
            if y + art.height() as i32 > bottom {
                y = bottom - art.height() as i32;
            }
            if y < min_top {
                self.warn("la línea siguiente no cabe en la región y se omite");
                return;
            }
            self.canvas.draw(&art, x, y, 0.45);
        }
    }

    fn draw_prev(&mut self, cue: Option<kumbia_core::Cue>) {
        self.draw_prev_faded(cue, 0.28);
    }

    fn draw_prev_faded(&mut self, cue: Option<kumbia_core::Cue>, opacity: f32) {
        let Some(cue) = cue else { return };
        if cue.text.is_empty() || opacity <= 0.0 {
            return;
        }
        let lyric = self.lyric;
        let size = self.active_size() * 0.40;

        if let Some(art) = self.line_art(&cue.text, Variant::Next, size) {
            let x = self.lyric_x(art.width() as f32);
            let y = self.prev_top() as i32;
            // La anterior también puede venir en dos renglones: sin este freno
            // se metía unos veinte píxeles dentro de la línea activa.
            if y + art.height() as i32 > (lyric.y + lyric.h * 0.30) as i32 {
                self.warn("la línea anterior no cabe como contexto y se omite");
                return;
            }
            self.canvas.draw(&art, x, y, opacity);
        }
    }

    /// Nota musical con latido al BPM.
    fn draw_note(&mut self, elapsed_ms: i64) {
        let Some(note) = self.note.clone() else {
            return;
        };

        let entry = (elapsed_ms as f32 / 300.0).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - entry).powi(2);

        // Período del pulso: un latido por negra.
        let period = 60_000.0 / self.bpm.unwrap_or(15) as f32; // 15 BPM ≈ 4 s
        let phase = (elapsed_ms as f32 % period) / period * std::f32::consts::TAU;
        let pulse = if entry >= 1.0 {
            0.06 * phase.sin().max(0.0)
        } else {
            0.0
        };

        let base = self.lyric.h * 0.42;
        let fit = base / note.height() as f32;
        let scale = fit * (0.85 + 0.15 * eased) * (1.0 + pulse);

        let cx = self.lyric.x + self.lyric.w / 2.0;
        let cy = self.lyric.y + self.lyric.h * 0.42;
        self.canvas.draw_centered(&note, cx, cy, scale, eased);
    }

    /// Cierre del canal: el wordmark entra mientras la nota se va.
    fn draw_outro(&mut self, t_ms: i64) {
        let since = t_ms - (self.duration_ms - OUTRO_MS);
        let p = (since as f32 / 400.0).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - p).powi(2);

        if let Some(note) = self.note.clone() {
            let base = self.lyric.h * 0.42;
            let fit = base / note.height() as f32;
            let scale = fit * (1.0 - 0.10 * eased);
            let cx = self.lyric.x + self.lyric.w / 2.0;
            let cy = self.lyric.y + self.lyric.h * 0.42;
            self.canvas.draw_centered(&note, cx, cy, scale, 1.0 - eased);
        }

        let Some(art) = self.outro_wordmark.clone() else {
            return;
        };
        let cx = self.lyric.x + self.lyric.w / 2.0;
        let cy = self.lyric.y + self.lyric.h * 0.42;
        let scale = 0.92 + 0.08 * eased;
        self.canvas.draw_centered(&art, cx, cy, scale, eased);
    }

    // --- preparación -----------------------------------------------------------

    /// Prepara el fondo: collage, pizarra y borde pintado.
    ///
    /// El asset viaja embebido y se adapta al tamaño de salida. Si el SVG no se
    /// pudiera interpretar, cae a un fondo plano para no romper el render.
    fn build_board(&self, skin: &Skin) -> Raster {
        if self.backdrop == BackdropMode::Editorial {
            return self.build_editorial_board();
        }
        let overlay = rasterize_sized(
            &self.fonts,
            &skin.board_svg,
            self.spec.width,
            self.spec.height,
        );
        match (self.backdrop, overlay) {
            (BackdropMode::AmbientArtwork, Ok(fg)) => {
                let mut bg = Raster::new(self.spec.width, self.spec.height);
                bg.fill(BG);
                bg.draw(&fg, 0, 0, 1.0);
                bg
            }
            (_, Ok(fg)) => fg,
            (_, Err(_)) => self.fallback_board(),
        }
    }

    /// Compone el fondo ambiental usando la portada difuminada debajo de la piel SVG.
    /// Construye el fondo degradado de las plantillas cinematográficas.
    ///
    /// Si la paleta es `auto`, extrae uno o dos acentos de la portada; si no
    /// hay portada o la extracción no da un color útil, cae al violeta oscuro
    /// del sistema. Los colores manuales ganan sobre ambos.
    fn build_gradient_board(&self, artwork: Option<&[u8]>) -> Raster {
        let (top, glow) = gradient_colors(&self.gradient, artwork);
        let intensity = self.gradient.intensity.clamp(0.15, 1.0);
        let (x1, y1, x2, y2) = self.gradient.direction.vector();
        let (cx, cy) = self
            .artwork_region
            .map(|r| {
                (
                    ((r.x + r.w / 2.0) / self.spec.width as f32).clamp(0.1, 0.9),
                    ((r.y + r.h / 2.0) / self.spec.height as f32).clamp(0.1, 0.9),
                )
            })
            .unwrap_or((0.62, 0.4));
        let glow_alpha = 0.25 + intensity * 0.55;
        let mid_alpha = glow_alpha * 0.28;
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">
  <defs>
    <linearGradient id="g" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">
      <stop offset="0%" stop-color="{top}"/>
      <stop offset="55%" stop-color="#0A0712"/>
      <stop offset="100%" stop-color="#030208"/>
    </linearGradient>
    <radialGradient id="r" cx="{cx}" cy="{cy}" r="0.78">
      <stop offset="0%" stop-color="{glow}" stop-opacity="{glow_alpha:.2}"/>
      <stop offset="62%" stop-color="{glow}" stop-opacity="{mid_alpha:.2}"/>
      <stop offset="100%" stop-color="{glow}" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="v" cx="0.5" cy="0.45" r="0.8">
      <stop offset="55%" stop-color="#000000" stop-opacity="0"/>
      <stop offset="100%" stop-color="#000000" stop-opacity="0.55"/>
    </radialGradient>
  </defs>
  <rect width="{w}" height="{h}" fill="url(#g)"/>
  <rect width="{w}" height="{h}" fill="url(#r)"/>
  <rect width="{w}" height="{h}" fill="url(#v)"/>
</svg>"##,
            w = self.spec.width,
            h = self.spec.height,
            top = escape_xml(&top),
            glow = escape_xml(&glow),
            cx = cx,
            cy = cy,
            x1 = x1,
            y1 = y1,
            x2 = x2,
            y2 = y2,
        );
        match rasterize_sized(&self.fonts, &svg, self.spec.width, self.spec.height) {
            Ok(board) => board,
            Err(_) => {
                self.warn("el fondo degradado no se pudo rasterizar; se usa el fondo liso");
                self.fallback_board()
            }
        }
    }

    /// Rectángulo del panel de la fotografía (color de apoyo).
    fn editorial_panel(&self) -> Pixels {
        let (w, h) = (self.spec.width as f32, self.spec.height as f32);
        if w >= h {
            let right = self
                .artwork_region
                .map(|r| r.x * 2.0 + r.w)
                .unwrap_or(w * 0.34);
            Pixels {
                x: 0.0,
                y: 0.0,
                w: right.clamp(w * 0.24, w * 0.46),
                h,
            }
        } else {
            let bottom = self
                .artwork_region
                .map(|r| r.y * 2.0 + r.h)
                .unwrap_or(h * 0.42);
            Pixels {
                x: 0.0,
                y: 0.0,
                w,
                h: bottom.clamp(h * 0.26, h * 0.55),
            }
        }
    }

    /// Fondo de la familia Editorial: panel de foto, bloque de color, línea
    /// de acento y retícula de puntos.
    fn build_editorial_board(&self) -> Raster {
        let (bg, support, accent) = self.editorial.resolved();
        let ink = parse_hex_color(&self.editorial.ink_on_background()).unwrap_or([16, 16, 16]);
        let panel = self.editorial_panel();
        let horizontal = self.spec.width >= self.spec.height;
        let (w, h) = (self.spec.width as f32, self.spec.height as f32);
        let line = if horizontal {
            (w * 0.0026).max(2.0)
        } else {
            (h * 0.0016).max(2.0)
        };
        let mut shapes = String::new();
        if horizontal {
            shapes.push_str(&format!(
                r#"<rect x="0" y="0" width="{pw}" height="{h}" fill="{support}"/>
<rect x="{px}" y="0" width="{line}" height="{h}" fill="{accent}"/>"#,
                pw = panel.w,
                h = h,
                support = rgb_hex(support),
                px = panel.w - line / 2.0,
                line = line,
                accent = rgb_hex(accent),
            ));
        } else {
            shapes.push_str(&format!(
                r#"<rect x="0" y="0" width="{w}" height="{ph}" fill="{support}"/>
<rect x="0" y="{py}" width="{w}" height="{line}" fill="{accent}"/>"#,
                w = w,
                ph = panel.h,
                support = rgb_hex(support),
                py = panel.h - line / 2.0,
                line = line,
                accent = rgb_hex(accent),
            ));
        }

        // La retícula es parte de la composición horizontal. En la vertical
        // ocupaba el espacio reservado al disco/logo, que se elimina.
        if horizontal {
            let dot_r = (w.min(h) * 0.0035).clamp(1.5, 4.0);
            let dot_gap = dot_r * 4.6;
            let dx = panel.w + w * 0.022;
            let dy = h * 0.16;
            let ink_hex = rgb_hex(ink);
            for row in 0..3 {
                for col in 0..3 {
                    shapes.push_str(&format!(
                        r#"<circle cx="{cx}" cy="{cy}" r="{r}" fill="{ink}" opacity="0.5"/>"#,
                        cx = dx + col as f32 * dot_gap,
                        cy = dy + row as f32 * dot_gap,
                        r = dot_r,
                        ink = ink_hex,
                    ));
                }
            }
        }

        let square = (w.min(h) * 0.009).clamp(6.0, 14.0);
        let (sx, sy) = if horizontal {
            (w * 0.018, h * 0.91)
        } else {
            (w * 0.07, panel.h - h * 0.055)
        };
        shapes.push_str(&format!(
            r#"<rect x="{sx}" y="{sy}" width="{square}" height="{square}" fill="{accent}"/>"#,
            sx = sx,
            sy = sy,
            square = square,
            accent = rgb_hex(accent),
        ));

        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">
<rect width="{w}" height="{h}" fill="{bg}"/>
{shapes}</svg>"#,
            w = self.spec.width,
            h = self.spec.height,
            bg = rgb_hex(bg),
            shapes = shapes,
        );
        match rasterize_sized(&self.fonts, &svg, self.spec.width, self.spec.height) {
            Ok(board) => board,
            Err(_) => {
                self.warn("el fondo editorial no se pudo rasterizar; se usa el fondo liso");
                let mut board = Raster::new(self.spec.width, self.spec.height);
                board.fill([bg[0], bg[1], bg[2], 255]);
                board
            }
        }
    }

    /// Texto corto ya recortado a su tinta, para metadatos y tiempos.
    fn editorial_text_art(
        &self,
        text: &str,
        size: f32,
        weight: u16,
        color: &str,
        max_w: f32,
    ) -> Option<Raster> {
        let text = text.trim();
        if text.is_empty() || max_w <= 1.0 || size <= 0.0 {
            return None;
        }
        let family = escape_xml(&self.lyric_font.family);
        let width = ((text.chars().count() as f32 + 4.0) * size).max(600.0);
        let height = (size * 2.0).max(20.0);
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
  <text x="4" y="{baseline}" font-family="{family}" font-weight="{weight}"
        font-size="{size}" letter-spacing="0.6" fill="{color}">{text}</text>
</svg>"##,
            width = width,
            height = height,
            baseline = size * 1.4,
            family = family,
            weight = weight,
            size = size,
            color = color,
            text = escape_xml(text),
        );
        let first = rasterize(&self.fonts, &svg).ok()?;
        let (_, _, w, _) = first.ink_bbox()?;
        let scale = (max_w / w as f32).min(1.0);
        let full = if (scale - 1.0).abs() > f32::EPSILON {
            rasterize_scaled(&self.fonts, &svg, scale).ok()?
        } else {
            first
        };
        let (bx, by, bw, bh) = full.ink_bbox()?;
        full.crop(bx as i32, by as i32, bw, bh)
    }

    /// Título y artista de la canción sobre la barra editorial.
    fn build_editorial_track(&self, meta: &Meta, region: Pixels) -> Option<TrackArt> {
        let ink = self.editorial.ink_on_background();
        let base = (self.spec.height as f32 * 0.033).clamp(20.0, 52.0)
            * self.editorial.title_scale.clamp(0.6, 1.6);
        let title = clean(&meta.title)
            .and_then(|text| self.editorial_text_art(text, base, 800, &ink, region.w));
        let artist_size = base * 0.52 * self.editorial.artist_scale.clamp(0.6, 1.6);
        let artist = clean(&meta.artist)
            .and_then(|text| self.editorial_text_art(text, artist_size, 600, &ink, region.w));
        if title.is_none() && artist.is_none() {
            return None;
        }
        Some(TrackArt {
            region,
            title: title.map(Arc::new),
            artist: artist.map(Arc::new),
        })
    }

    fn draw_editorial_track(&mut self) {
        let Some(track) = self.track.clone() else {
            return;
        };
        let gap = (track.region.h * 0.10).max(3.0);
        let mut bottom = track.region.y + track.region.h;
        if let Some(artist) = track.artist {
            bottom -= artist.height() as f32;
            self.canvas
                .draw(&artist, track.region.x as i32, bottom as i32, 0.72);
            bottom -= gap;
        }
        if let Some(title) = track.title {
            bottom -= title.height() as f32;
            let y = bottom.max(track.region.y);
            self.canvas
                .draw(&title, track.region.x as i32, y as i32, 1.0);
        }
    }

    /// Logotipo superior limpio, sin máscaras ni marcos.
    fn build_editorial_logo(&self, image: &Raster, region: Pixels) -> Option<(Raster, Pixels)> {
        self.build_logo_at(image, region, None)
    }

    /// Compone el logo al tamaño que corresponde a su región y lo centra.
    ///
    /// El `center` explícito lo usa el arrastre para previsualizar sin tocar
    /// los parámetros. El escalado baja con filtro bicúbico: con
    /// `draw_centered` el filtro por defecto de `tiny-skia` es el vecino más
    /// cercano y el logo grande se veía en bloques.
    fn build_logo_at(
        &self,
        image: &Raster,
        region: Pixels,
        center: Option<(f32, f32)>,
    ) -> Option<(Raster, Pixels)> {
        let factor = self.editorial.logo_scale.clamp(0.5, 1.4);
        let scale =
            (region.w / image.width() as f32).min(region.h / image.height() as f32) * factor;
        if scale <= 0.0 {
            return None;
        }
        let width = (image.width() as f32 * scale).round().max(1.0) as u32;
        let height = (image.height() as f32 * scale).round().max(1.0) as u32;
        let art = image.resized(width, height);
        let frame_w = self.spec.width as f32;
        let frame_h = self.spec.height as f32;
        let half_w = width as f32 / 2.0;
        let half_h = height as f32 / 2.0;
        let (nx, ny) = center.unwrap_or((self.editorial.logo_x, self.editorial.logo_y));
        let center_x = (nx.clamp(0.0, 1.0) * frame_w).clamp(half_w, (frame_w - half_w).max(half_w));
        let center_y = (ny.clamp(0.0, 1.0) * frame_h).clamp(half_h, (frame_h - half_h).max(half_h));
        let rect = Pixels {
            x: center_x - half_w,
            y: center_y - half_h,
            w: width as f32,
            h: height as f32,
        };
        Some((art, rect))
    }

    fn build_editorial_artist(&self, meta: &Meta, region: Pixels) -> Option<(Raster, Pixels)> {
        let text = self
            .editorial
            .photo_text
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .or_else(|| clean(&meta.artist))?
            .to_uppercase();
        let height = self.spec.height as f32;
        let size = (height * 0.030).clamp(16.0, 44.0);
        let color = if self.backdrop == BackdropMode::Editorial {
            self.editorial.ink_on_support()
        } else {
            "#F4EFE2".to_string()
        };
        let panel = self.editorial_panel();
        let max_w = (panel.w - region.x * 2.0).max(region.w);
        let art = self.editorial_text_art(&text, size, 900, &color, max_w)?;
        let horizontal = self.spec.width >= self.spec.height;
        let x = region.x + self.editorial.photo_text_offset_x.clamp(-1.0, 1.0) * region.w;
        let base_y = if horizontal {
            (region.y - art.height() as f32 - height * 0.012).max(height * 0.015)
        } else {
            (panel.h - art.height() as f32 - height * 0.008).max(height * 0.01)
        };
        let y = base_y + self.editorial.photo_text_offset_y.clamp(-1.0, 1.0) * region.h;
        let rect = self.meta_rect(Pixels {
            x,
            y,
            w: art.width() as f32,
            h: art.height() as f32,
        });
        Some((art, rect))
    }

    /// Imagen editorial limpia: se ajusta a la región sin cambiar su forma.
    fn build_editorial_badge(&self, bytes: &[u8], region: Pixels) -> Option<(Raster, Pixels)> {
        let image = Raster::from_image_bytes(bytes).ok()?;
        let factor = self.editorial.cover_scale.clamp(0.6, 1.4);
        let scale =
            (region.w / image.width() as f32).min(region.h / image.height() as f32) * factor;
        if scale <= 0.0 {
            return None;
        }
        let width = (image.width() as f32 * scale).round().max(1.0) as u32;
        let height = (image.height() as f32 * scale).round().max(1.0) as u32;
        let mut out = Raster::new(width, height);
        out.draw_centered(&image, width as f32 / 2.0, height as f32 / 2.0, scale, 1.0);
        let frame_w = self.spec.width as f32;
        let frame_h = self.spec.height as f32;
        let half_w = width as f32 / 2.0;
        let half_h = height as f32 / 2.0;
        let center_x = (self.editorial.cover_x.clamp(0.0, 1.0) * frame_w)
            .clamp(half_w, (frame_w - half_w).max(half_w));
        let center_y = (self.editorial.cover_y.clamp(0.0, 1.0) * frame_h)
            .clamp(half_h, (frame_h - half_h).max(half_h));
        let rect = Pixels {
            x: center_x - half_w,
            y: center_y - half_h,
            w: width as f32,
            h: height as f32,
        };
        Some((out, rect))
    }

    /// Fila horizontal de metadatos de la familia Editorial.
    fn build_editorial_ficha(&self, meta: &Meta, region: Pixels) -> Option<Raster> {
        let items = editorial_metadata(meta, self.ficha_level);
        if items.is_empty() {
            return None;
        }
        let color = self.editorial.ink_on_background();
        let accent = self.editorial.accent_rgba();
        let base_size = (region.h * 0.52).clamp(8.0, 24.0);
        let mut arts: Vec<Raster> = items
            .iter()
            .filter_map(|(item, weight, index)| {
                let size = (base_size * self.editorial.meta_scales[*index].clamp(0.6, 1.6))
                    .clamp(6.0, 40.0);
                self.editorial_text_art(item, size, *weight, &color, region.w * 0.9)
            })
            .collect();
        if arts.is_empty() {
            return None;
        }
        let gap = (base_size * 1.1).max(8.0);
        let original: f32 =
            arts.iter().map(|a| a.width() as f32).sum::<f32>() + gap * (arts.len() as f32 - 1.0);
        let scale = (region.w / original).min(1.0);
        if scale < 1.0 {
            for art in &mut arts {
                let w = (art.width() as f32 * scale).round().max(1.0) as u32;
                let h = (art.height() as f32 * scale).round().max(1.0) as u32;
                *art = art.resized(w, h);
            }
        }
        let sum: f32 = arts.iter().map(|a| a.width() as f32).sum();
        let gap = if arts.len() > 1 {
            (region.w - sum) / (arts.len() as f32 - 1.0)
        } else {
            0.0
        };
        let start = if arts.len() > 1 {
            0.0
        } else {
            (region.w - sum) / 2.0
        };
        let mut out = Raster::new(region.w.max(1.0) as u32, region.h.max(1.0) as u32);
        let dot = (base_size * 0.14).max(2.0);
        let mut x = start;
        for (index, art) in arts.iter().enumerate() {
            let y = (region.h - art.height() as f32) / 2.0;
            out.draw(art, x as i32, y as i32, 1.0);
            x += art.width() as f32;
            if index + 1 < arts.len() {
                out.fill_rect(
                    x + gap / 2.0 - dot / 2.0,
                    region.h / 2.0 - dot / 2.0,
                    dot,
                    dot,
                    accent,
                );
                x += gap;
            }
        }
        Some(out)
    }

    fn build_ambient_board(&self, bytes: &[u8]) -> Option<Raster> {
        let mut bg = Raster::blurred_cover(bytes, self.spec.width, self.spec.height, 14.0).ok()?;
        bg.fill_rect(
            0.0,
            0.0,
            self.spec.width as f32,
            self.spec.height as f32,
            [0x10, 0x10, 0x10, 105],
        );
        if let Ok(fg) = rasterize_sized(
            &self.fonts,
            &self.board_svg,
            self.spec.width,
            self.spec.height,
        ) {
            bg.draw(&fg, 0, 0, 1.0);
        }
        Some(bg)
    }

    /// Fondo mínimo de emergencia.
    fn fallback_board(&self) -> Raster {
        let mut board = Raster::new(self.spec.width, self.spec.height);
        board.fill(BG);

        let (w, h) = (self.spec.width as f32, self.spec.height as f32);
        let mx = w * 0.06;
        let my = h * 0.08;
        board.fill_rect(mx, my, w - mx * 2.0, h - my * 2.0, BOARD);

        let t = 7.0;
        board.fill_rect(mx, my, w - mx * 2.0, t, LIME);
        board.fill_rect(mx, h - my - t, w - mx * 2.0, t, LIME);
        board.fill_rect(mx, my, t, h - my * 2.0, LIME);
        board.fill_rect(w - mx - t, my, t, h - my * 2.0, LIME);
        board
    }

    /// Rasteriza un asset al rectángulo de su región.
    fn region_asset(&self, svg: &str, rect: Pixels) -> Option<(Raster, Pixels)> {
        let art = rasterize_sized(
            &self.fonts,
            svg,
            rect.w.round().max(1.0) as u32,
            rect.h.round().max(1.0) as u32,
        )
        .ok()?;
        Some((art, rect))
    }

    /// Etiqueta LETRA: se ancla arriba de la región de letra.
    fn build_sticker(&self, skin: &Skin) -> Option<(Raster, Pixels)> {
        let svg = skin.sticker_svg.as_deref()?;
        let w = (self.spec.width as f32 * 0.135).max(96.0);
        let h = w * 120.0 / 460.0;
        let rect = Pixels {
            x: self.lyric.x,
            y: (self.lyric.y - h - self.spec.height as f32 * 0.012).max(0.0),
            w,
            h,
        };
        self.region_asset(svg, rect)
    }

    /// Logo de marca en la esquina, alineado a la derecha de su región.
    fn build_wordmark(&self, base: &Raster, rect: Pixels) -> Option<(Raster, Pixels)> {
        // El logo se ajusta a su región: si la plantilla declara un hueco chico,
        // el logo no lo desborda. Así una plantilla nueva no puede romper el cuadro.
        let ratio = base.width() as f32 / base.height() as f32;
        let mut h = (self.spec.height as f32 * 0.115).min(rect.h).max(24.0);
        let mut w = h * ratio;
        if w > rect.w {
            w = rect.w.max(24.0);
            h = w / ratio;
        }

        let art = base.resized(w.round() as u32, h.round() as u32);
        let x = rect.x + rect.w - art.width() as f32;
        let y = rect.y;
        if std::env::var_os("KUMBIA_DEBUG").is_some() {
            eprintln!(
                "wordmark: region x={:.1} y={:.1} w={:.1} h={:.1} → arte {}x{} en ({:.1}, {:.1})",
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                art.width(),
                art.height(),
                x,
                y
            );
        }
        Some((art, Pixels { x, y, w, h }))
    }

    /// Logo grande que entra en el cierre.
    /// Compone una sola vez la pantalla final completa.
    fn build_end_screen(&self) -> Raster {
        if self.end_screen.kind == EndScreenKind::Tiktok {
            return self.build_tiktok_end_screen();
        }
        let w = self.spec.width as f32;
        let h = self.spec.height as f32;
        let vertical = h > w;
        let bg = parse_hex_color(&self.end_screen.background).unwrap_or([16, 16, 16]);
        let text = parse_hex_color(&self.end_screen.text).unwrap_or([244, 239, 226]);
        let accent = parse_hex_color(&self.end_screen.accent).unwrap_or([198, 242, 75]);
        let text_hex = rgb_hex(text);
        let accent_hex = rgb_hex(accent);
        let mut out = Raster::new(self.spec.width.max(1), self.spec.height.max(1));
        out.fill([bg[0], bg[1], bg[2], 255]);

        let logo_w = if vertical { w * 0.56 } else { w * 0.30 };
        let mut top = h * 0.14;
        if self.end_screen.show_logo {
            if let Some(logo) = self.end_logo_base.as_deref() {
                let scale = logo_w / logo.width() as f32;
                let lh = logo.height() as f32 * scale;
                let (cx, cy) = if vertical {
                    (w / 2.0, top + lh / 2.0)
                } else {
                    (w / 2.0, h * 0.35)
                };
                out.draw_centered(logo, cx, cy, scale, 1.0);
                if vertical {
                    top = cy + lh / 2.0 + h * 0.08;
                }
            }
        }

        // En horizontal solo quedan el logo y la animación de suscripción.
        // El mensaje, la llamada y las zonas se reservan al cierre vertical.
        if !vertical {
            return out;
        }

        let max_w = w * 0.82;
        let title_size = h * 0.045;
        let mut cursor = (top + h * 0.04).max(h * 0.30);
        let centered = |art: &Raster| (w - art.width() as f32) / 2.0;

        if self.end_screen.show_message {
            let max_chars = (max_w / (title_size * 0.54)).max(12.0) as usize;
            for line in wrap_end_text(&self.end_screen.message, max_chars) {
                if let Some(art) = self.editorial_text_art(&line, title_size, 800, &text_hex, max_w)
                {
                    let x = centered(&art);
                    out.draw(&art, x as i32, cursor as i32, 1.0);
                    cursor += art.height() as f32 + title_size * 0.18;
                }
            }
            cursor += title_size * 0.22;
        }

        if self.end_screen.show_cta && !self.end_screen.cta.trim().is_empty() {
            let size = title_size * 0.55;
            if let Some(art) =
                self.editorial_text_art(self.end_screen.cta.trim(), size, 600, &accent_hex, max_w)
            {
                let x = centered(&art);
                out.draw(&art, x as i32, cursor as i32, 1.0);
                cursor += art.height() as f32 + size * 0.30;
            }
        }

        let bar_w = w * 0.22;
        out.fill_rect(
            (w - bar_w) / 2.0,
            cursor.max(h * 0.88),
            bar_w,
            (h * 0.0035).max(2.0),
            [accent[0], accent[1], accent[2], 255],
        );

        out
    }

    fn build_tiktok_end_screen(&self) -> Raster {
        let w = self.spec.width as f32;
        let h = self.spec.height as f32;
        let bg = parse_hex_color(&self.end_screen.background).unwrap_or([7, 7, 7]);
        let text = parse_hex_color(&self.end_screen.text).unwrap_or([247, 242, 232]);
        let accent = parse_hex_color(&self.end_screen.accent).unwrap_or([41, 215, 232]);
        let text_hex = rgb_hex(text);
        let accent_hex = rgb_hex(accent);
        let mut out = Raster::new(self.spec.width.max(1), self.spec.height.max(1));
        out.fill([bg[0], bg[1], bg[2], 255]);

        if self.end_screen.show_logo {
            if let Some(logo) = self.end_logo_base.as_deref() {
                let logo_w = w * 0.40;
                let scale = logo_w / logo.width() as f32;
                out.draw_centered(logo, w / 2.0, h * 0.25, scale, 1.0);
            }
        }

        if self.end_screen.show_message {
            if let Some(art) = self.editorial_text_art(
                self.end_screen.message.trim(),
                h * 0.060,
                900,
                &text_hex,
                w * 0.82,
            ) {
                let x = (w - art.width() as f32) / 2.0;
                out.draw(&art, x as i32, (h * 0.43) as i32, 1.0);
            }
        }

        if self.end_screen.show_cta {
            let bar_w = w * 0.40;
            let bar_h = (h * 0.006).max(4.0);
            out.fill_rect(
                (w - bar_w) / 2.0,
                h * 0.535,
                bar_w,
                bar_h,
                [accent[0], accent[1], accent[2], 255],
            );
            if let Some(art) = self.editorial_text_art(
                self.end_screen.cta.trim(),
                h * 0.032,
                700,
                &accent_hex,
                w * 0.82,
            ) {
                let x = (w - art.width() as f32) / 2.0;
                out.draw(&art, x as i32, (h * 0.59) as i32, 1.0);
            }
        }
        out
    }

    fn build_outro_wordmark(&self, base: &Raster) -> Option<Raster> {
        let w = (self.lyric.w * 0.52).round().max(64.0);
        let h = (w * base.height() as f32 / base.width() as f32)
            .round()
            .max(64.0);
        Some(base.resized(w as u32, h as u32))
    }

    fn active_size(&self) -> f32 {
        let base = (self.spec.height as f32 * 0.115).min(self.lyric.h * 0.25);
        let scale = self.lyric_layout.scale.clamp(0.6, 1.6);
        // El bloque activo no puede crecer más allá de la región: la letra
        // nunca debe invadir la ficha ni la barra.
        (base * scale).min(self.lyric.h * 0.30)
    }

    /// Posición horizontal de una línea según la alineación elegida.
    fn lyric_x(&self, art_w: f32) -> i32 {
        let x = match self.lyric_layout.align {
            TextAlign::Left => self.lyric.x,
            TextAlign::Center => self.lyric.x + (self.lyric.w - art_w) / 2.0,
            TextAlign::Right => self.lyric.x + self.lyric.w - art_w,
        };
        x as i32
    }

    /// Techo del bloque anterior; el aire crece o se encoge con `lyric_gap`.
    fn prev_top(&self) -> f32 {
        let offset = (0.12 - (self.lyric_layout.gap - 1.0) * 0.04).clamp(0.03, 0.24);
        self.lyric.y + self.lyric.h * offset
    }

    /// Base del bloque siguiente; el aire crece o se encoge con `lyric_gap`.
    fn next_base(&self) -> f32 {
        let offset = (0.66 + (self.lyric_layout.gap - 1.0) * 0.06).clamp(0.55, 0.86);
        self.lyric.y + self.lyric.h * offset
    }

    /// Verso anterior al activo, para dejarlo de contexto arriba.
    ///
    /// Hay que retroceder **más** que la anticipación visual: si se consulta
    /// `start - 1`, `active_at` todavía encuentra el verso que empieza en
    /// `start` por los 150 ms de anticipación y se dibuja la línea activa dos
    /// veces.
    fn previous_of(&self, cue: &Cue) -> Option<Cue> {
        let start = cue.start_ms?;
        let before = start - LyricDoc::ANTICIPATION_MS - 1;
        self.doc.active_at(before).cloned()
    }

    /// Rasteriza la nota una sola vez.
    fn render_note(&self, skin: &Skin) -> Option<Raster> {
        let svg = skin.note_svg.as_deref()?;
        rasterize(&self.fonts, svg).ok()
    }

    /// Trazo de pincel del ancho de una línea, cacheado por ancho.
    fn underline_art(&mut self, width: u32, size: f32) -> Option<Arc<Raster>> {
        let height = (size * 0.14).round().max(5.0) as u32;
        let key = format!("u|{width}|{height}");
        if !self.cache.contains_key(&key) {
            let svg = underline_svg(width, height);
            let art = Arc::new(rasterize(&self.fonts, &svg).ok()?);
            self.cache.insert(key.clone(), art);
        }
        self.cache.get(&key).cloned()
    }

    fn line_art(&mut self, text: &str, variant: Variant, size: f32) -> Option<Arc<Raster>> {
        let key = format!(
            "{}|{}|{}|{}|{}",
            match variant {
                Variant::Active => "a",
                Variant::Next => "n",
            },
            self.lyric_font.family,
            self.lyric_font.weight,
            size.round() as i32,
            text
        );
        if !self.cache.contains_key(&key) {
            let art = Arc::new(self.render_line(text, variant, size)?);
            self.cache.insert(key.clone(), art);
        }
        self.cache.get(&key).cloned()
    }

    fn render_line(&self, text: &str, variant: Variant, size: f32) -> Option<Raster> {
        let editorial = self.backdrop == BackdropMode::Editorial;
        let mut color = self.lyric_layout.color.as_deref().and_then(normalize_hex);
        if color.is_none() && editorial {
            color = Some(self.editorial.accent_hex());
        }
        let ink = editorial.then(|| self.editorial.ink_on_background());
        let requested_weight = self.lyric_layout.weight.numeric(self.lyric_font.weight);
        let has_face = self.lyric_font.weights.contains(&requested_weight);
        // En una familia con varias caras, un peso que no existe se resuelve
        // con la cara más cercana. El refuerzo faux queda para las familias de
        // una sola cara, donde no hay otra forma de cambiar el grosor.
        let weight = if has_face || self.lyric_font.weights.len() <= 1 {
            requested_weight
        } else {
            self.lyric_font
                .weights
                .iter()
                .copied()
                .min_by_key(|w| (*w as i32 - requested_weight as i32).abs())
                .unwrap_or(requested_weight)
        };
        let style = LineStyle {
            look: &self.look,
            family: &self.lyric_font.family,
            weight,
            faux: if has_face || self.lyric_font.weights.len() > 1 {
                0.0
            } else {
                self.lyric_layout.weight.faux()
            },
            color: color.as_deref(),
            align: self.lyric_layout.align,
            line_height: self.lyric_layout.line_height.clamp(0.8, 1.4),
            tracking: self.lyric_layout.tracking.clamp(-6.0, 6.0),
            ink,
            stroke_scale: if matches!(self.look.style, LyricStyle::Solid) {
                0.0
            } else if editorial {
                0.22
            } else {
                1.0
            },
            // Presentación limpia: sin inclinación de línea.
            rotation: 0.0,
        };
        let svg = line_svg(text, size, variant, &style);
        let first = match rasterize(&self.fonts, &svg) {
            Ok(r) => r,
            Err(_) => {
                // Una estrofa entera puede evaporarse del video si esto se
                // calla: la línea jamás entra a la caché y no se dibuja nunca.
                self.warn(&format!("una línea de letra no se pudo dibujar: «{text}»"));
                return None;
            }
        };
        let (_, _, w, h) = first.ink_bbox()?;

        let max_w = self.lyric.w;
        let max_h = self.lyric.h * 0.60;
        // El ajuste respeta las dos dimensiones: crecer el tamaño a mano no
        // puede empujar la letra fuera de su región.
        let scale = (max_w / w as f32).min(max_h / h as f32).min(1.0);

        // Si para entrar hay que encogerla mucho, se parte en dos renglones.
        // Así la letra se queda grande en vez de volverse un subtítulo.
        if scale < 0.78 {
            if let Some((first, second)) = kumbia_core::lyrics::split_line(text) {
                let wrapped = line_svg_wrapped(&first, &second, size * 0.96, variant, &style);
                let art = self.fit_art_with(&wrapped, max_w, Some(max_h));
                if art.is_none() {
                    self.warn(&format!("una línea de letra no se pudo dibujar: «{text}»"));
                }
                return art;
            }
        }

        let full = if (scale - 1.0).abs() > f32::EPSILON {
            rasterize_scaled(&self.fonts, &svg, scale).ok()?
        } else {
            first
        };

        let (bx, by, bw, bh) = full.ink_bbox()?;
        full.crop(bx as i32, by as i32, bw, bh)
    }
}

/// Variante visual de una línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Variant {
    /// Línea activa: tratamiento completo.
    Active,
    /// Vecina: plana y atenuada.
    Next,
}

/// Estilo tipográfico resuelto para una línea de letra.
struct LineStyle<'a> {
    look: &'a Look,
    family: &'a str,
    weight: u16,
    /// Radio del refuerzo de glifo, como fracción del tamaño de letra.
    faux: f32,
    /// Color manual ya validado; `None` usa la paleta del estilo.
    color: Option<&'a str>,
    align: TextAlign,
    line_height: f32,
    /// Espaciado entre caracteres, en píxeles.
    tracking: f32,
    /// Contorno propio de la familia Editorial.
    ink: Option<String>,
    /// Multiplicador del contorno (1.0 = el de siempre).
    stroke_scale: f32,
    /// Grados de inclinación; la familia Editorial va recta.
    rotation: f32,
}

impl LineStyle<'_> {
    /// Relleno del texto: paleta del look o color manual.
    ///
    /// Con color manual se derivan claro/medio/oscuro para que degradado,
    /// neón y sombra sigan teniendo contraste sin perder el color elegido.
    fn colors(&self) -> ([String; 3], String) {
        let palette = self.look.palette;
        let ink = self.ink.clone().unwrap_or_else(|| palette.ink.to_string());
        if let Some(base) = self.color.and_then(parse_hex_color) {
            let light = mix_rgb(base, [255, 255, 255], 0.35);
            let dark = mix_rgb(base, [0, 0, 0], 0.45);
            ([rgb_hex(light), rgb_hex(base), rgb_hex(dark)], ink)
        } else {
            (
                [
                    palette.a.to_string(),
                    palette.b.to_string(),
                    palette.c.to_string(),
                ],
                ink,
            )
        }
    }

    /// Punto de anclaje de una fila. El margen evita que el primer glifo se
    /// recorte contra el borde del SVG.
    fn anchor_x(&self, width: f32, size: f32) -> (f32, &'static str) {
        let margin = (size * 0.25).max(4.0);
        match self.align {
            TextAlign::Left => (margin, "start"),
            TextAlign::Center => (width / 2.0, "middle"),
            TextAlign::Right => (width - margin, "end"),
        }
    }
}

/// Atributo que activa el filtro de grosor, o vacío si el peso es normal.
fn weight_attr(style: &LineStyle<'_>) -> &'static str {
    if style.faux > 0.0 {
        r#" filter="url(#b)""#
    } else {
        ""
    }
}

/// Definición del filtro que dilata el glifo para simular negrita.
///
/// Las fuentes empaquetadas tienen una sola cara: `font-weight` no basta.
/// `feMorphology` engrosa el trazo y el relleno a la vez, sin el fleco de
/// color que dejaba la técnica de dibujar el texto dos veces.
fn weight_filter(style: &LineStyle<'_>, size: f32) -> String {
    if style.faux <= 0.0 {
        return String::new();
    }
    format!(
        r#"<filter id="b" x="-15%" y="-15%" width="130%" height="130%"><feMorphology operator="dilate" radius="{:.2}"/></filter>"#,
        size * style.faux
    )
}

/// Una fila del rol display, con su sombra y su contorno.
fn active_row(
    spans: &str,
    size: f32,
    baseline: f32,
    x: f32,
    anchor: &str,
    style: &LineStyle<'_>,
) -> String {
    let (colors, ink) = style.colors();
    let (a, b, c) = (&colors[0], &colors[1], &colors[2]);
    let weight = weight_attr(style);
    let tracking = style.tracking;

    match style.look.style {
        // Relleno en degradado, sombra de color y contorno grueso.
        LyricStyle::Gradient => format!(
            r##"  <g transform="rotate({rotation} {x} {y})"{weight}>
    <text x="{sx}" y="{sy}" text-anchor="{anchor}" font-family="{family}" font-weight="{weight_num}"
          font-size="{size}" letter-spacing="{tracking}" fill="{shadow}" opacity="0.85">{spans}</text>
    <text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{family}" font-weight="{weight_num}"
          font-size="{size}" letter-spacing="{tracking}"
          fill="url(#g)" stroke="{ink}" stroke-width="{stroke}" stroke-linejoin="round"
          paint-order="stroke">{spans}</text>
  </g>
"##,
            sx = x + size * 0.075,
            sy = baseline + size * 0.085,
            x = x,
            y = baseline,
            anchor = anchor,
            rotation = style.rotation,
            stroke = size * 0.125 * style.stroke_scale,
            size = size,
            spans = spans,
            family = escape_xml(style.family),
            weight_num = style.weight,
            ink = ink,
            shadow = c,
            weight = weight,
        ),
        // Color plano: el más legible de todos.
        LyricStyle::Solid => format!(
            r##"  <g transform="rotate({rotation} {x} {y})"{weight}>
    <text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{family}" font-weight="{weight_num}"
          font-size="{size}" letter-spacing="{tracking}"
          fill="{fill}" stroke="{ink}" stroke-width="{stroke}" stroke-linejoin="round"
          paint-order="stroke">{spans}</text>
  </g>
"##,
            x = x,
            y = baseline,
            anchor = anchor,
            rotation = style.rotation,
            stroke = size * 0.10 * style.stroke_scale,
            size = size,
            spans = spans,
            family = escape_xml(style.family),
            weight_num = style.weight,
            fill = b,
            ink = ink,
            weight = weight,
        ),
        // Neón: halo ancho detrás y relleno claro.
        LyricStyle::Neon => format!(
            r##"  <g transform="rotate({rotation} {x} {y})"{weight}>
    <text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{family}" font-weight="{weight_num}"
          font-size="{size}" letter-spacing="{tracking}" fill="{glow}" opacity="0.55"
          stroke="{glow}" stroke-width="{halo}" stroke-linejoin="round"
          paint-order="stroke">{spans}</text>
    <text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{family}" font-weight="{weight_num}"
          font-size="{size}" letter-spacing="{tracking}"
          fill="{fill}" stroke="{edge}" stroke-width="{stroke}" stroke-linejoin="round"
          paint-order="stroke">{spans}</text>
  </g>
"##,
            x = x,
            y = baseline,
            anchor = anchor,
            rotation = style.rotation,
            stroke = size * 0.035 * style.stroke_scale,
            halo = size * 0.20,
            size = size,
            spans = spans,
            family = escape_xml(style.family),
            weight_num = style.weight,
            fill = a,
            glow = b,
            edge = c,
            weight = weight,
        ),
        // Sombra dura desplazada, estilo imprenta.
        LyricStyle::Shadow => format!(
            r##"  <g transform="rotate({rotation} {x} {y})"{weight}>
    <text x="{sx}" y="{sy}" text-anchor="{anchor}" font-family="{family}" font-weight="{weight_num}"
          font-size="{size}" letter-spacing="{tracking}" fill="{ink}">{spans}</text>
    <text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{family}" font-weight="{weight_num}"
          font-size="{size}" letter-spacing="{tracking}"
          fill="{fill}" stroke="{ink}" stroke-width="{stroke}" stroke-linejoin="round"
          paint-order="stroke">{spans}</text>
  </g>
"##,
            sx = x + size * 0.11,
            sy = baseline + size * 0.11,
            x = x,
            y = baseline,
            anchor = anchor,
            rotation = style.rotation,
            stroke = size * 0.055 * style.stroke_scale,
            size = size,
            spans = spans,
            family = escape_xml(style.family),
            weight_num = style.weight,
            fill = b,
            ink = ink,
            weight = weight,
        ),
    }
}

/// SVG de una línea partida en dos renglones.
///
/// Se usa cuando la línea es tan larga que el ajuste automático la dejaría
/// demasiado chica. Mantiene el mismo tratamiento que la versión de una fila.
fn line_svg_wrapped(
    first: &str,
    second: &str,
    size: f32,
    variant: Variant,
    style: &LineStyle<'_>,
) -> String {
    let width = 6000.0;
    let step = size * 1.05 * style.line_height;
    let height = size * 2.1 + step;
    let (x, anchor) = style.anchor_x(width, size);
    let base1 = size * 1.45;
    let base2 = base1 + step;
    let (colors, _ink) = style.colors();
    let (a, b, c) = (&colors[0], &colors[1], &colors[2]);
    let filter = weight_filter(style, size);
    let weight = weight_attr(style);
    let tracking = style.tracking;

    match variant {
        Variant::Active => format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
{filter}
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="{a}"/>
      <stop offset="50%" stop-color="{b}"/>
      <stop offset="100%" stop-color="{c}"/>
    </linearGradient>
  </defs>
{row1}{row2}</svg>"##,
            row1 = active_row(&word_spans(first, size), size, base1, x, anchor, style),
            row2 = active_row(&word_spans(second, size), size, base2, x, anchor, style),
            width = width,
            height = height,
            a = a,
            b = b,
            c = c,
            filter = filter,
        ),
        Variant::Next => {
            let fill = "#D6D6D6";
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
{filter}  <text x="{x}" y="{y1}" text-anchor="{anchor}" font-family="{family}" font-weight="{weight_num}"
        font-size="{size}" letter-spacing="{tracking}" fill="{fill}"{weight}
        stroke="{ink}" stroke-width="{stroke}" stroke-linejoin="round"
        paint-order="stroke">{first}</text>
  <text x="{x}" y="{y2}" text-anchor="{anchor}" font-family="{family}" font-weight="{weight_num}"
        font-size="{size}" letter-spacing="{tracking}" fill="{fill}"{weight}
        stroke="{ink}" stroke-width="{stroke}" stroke-linejoin="round"
        paint-order="stroke">{second}</text>
</svg>"##,
                x = x,
                y1 = base1,
                y2 = base2,
                anchor = anchor,
                stroke = size * 0.028,
                size = size,
                first = escape_xml(first),
                second = escape_xml(second),
                width = width,
                height = height,
                family = escape_xml(style.family),
                weight_num = style.weight,
                fill = fill,
                ink = NEXT_INK,
                filter = filter,
                weight = weight,
            )
        }
    }
}

fn line_svg(text: &str, size: f32, variant: Variant, style: &LineStyle<'_>) -> String {
    let escaped = escape_xml(text);
    let width = 6000.0;
    let height = size * 2.1;
    let baseline = size * 1.45;
    let center = width / 2.0;
    let (colors, _ink) = style.colors();
    let (a, b, c) = (&colors[0], &colors[1], &colors[2]);
    let filter = weight_filter(style, size);
    let tracking = style.tracking;

    match variant {
        // Rol A: el tratamiento lo decide el estilo elegido.
        Variant::Active => {
            let row = active_row(
                &word_spans(text, size),
                size,
                baseline,
                center,
                "middle",
                style,
            );
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
{filter}
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="{a}"/>
      <stop offset="50%" stop-color="{b}"/>
      <stop offset="100%" stop-color="{c}"/>
    </linearGradient>
  </defs>
{row}</svg>"##,
                width = width,
                height = height,
                a = a,
                b = b,
                c = c,
                row = row,
                filter = filter,
            )
        }
        // Rol B: misma familia, plana y atenuada, sin rotación ni degradado.
        Variant::Next => {
            let fill = "#D6D6D6";
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
{filter}  <text x="{x}" y="{y}" text-anchor="middle" font-family="{family}" font-weight="{weight_num}"
        font-size="{size}" letter-spacing="{tracking}" fill="{fill}"{weight}
        stroke="{ink}" stroke-width="{stroke}" stroke-linejoin="round"
        paint-order="stroke">{text}</text>
</svg>"##,
                x = center,
                y = baseline,
                stroke = size * 0.028,
                size = size,
                text = escaped,
                width = width,
                height = height,
                family = escape_xml(style.family),
                weight_num = style.weight,
                fill = fill,
                ink = NEXT_INK,
                filter = filter,
                weight = weight_attr(style),
            )
        }
    }
}

/// Trazo de pincel que subraya la línea activa.
fn underline_svg(width: u32, height: u32) -> String {
    let w = width.max(2) as f32;
    let h = height.max(2) as f32;
    let mid = h * 0.52;
    let d = format!(
        "M 6 {mid} C {c1x} {c1y}, {c2x} {c2y}, {mx} {mid} S {c3x} {c3y}, {end} {mid}",
        c1x = w * 0.18,
        c1y = h * 0.16,
        c2x = w * 0.30,
        c2y = h * 0.92,
        mx = w * 0.48,
        c3x = w * 0.74,
        c3y = h * 0.18,
        end = w - 6.0,
    );
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
  <path d="{d}" fill="none" stroke="{magenta}" stroke-width="{stroke}"
        stroke-linecap="round" opacity="0.95"/>
  <path d="{d}" fill="none" stroke="{orange}" stroke-width="{thin}"
        stroke-linecap="round" opacity="0.42" transform="translate(0 -1)"/>
</svg>"##,
        width = width,
        height = height,
        stroke = h * 0.58,
        thin = h * 0.12,
        magenta = MAGENTA,
        orange = ORANGE,
    )
}

/// Convierte la línea en texto plano, sin rotaciones ni tamaños por palabra.
///
/// La presentación debe ser uniforme: la misma línea se lee igual en todos los
/// fotogramas y las palabras comparten baseline y cuerpo.
fn word_spans(text: &str, _size: f32) -> String {
    text.split_whitespace()
        .map(escape_xml)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Parte un mensaje en líneas de longitud aproximada para la pantalla final.
fn wrap_end_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let next_len =
                line.chars().count() + usize::from(!line.is_empty()) + word.chars().count();
            if !line.is_empty() && next_len > max_chars {
                lines.push(line);
                line = word.to_string();
            } else {
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(word);
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    if lines.is_empty() && !text.trim().is_empty() {
        lines.push(text.trim().to_string());
    }
    lines
}

/// Convierte `#RRGGBB` a RGBA opaco.
fn hex_rgba(hex: &str) -> [u8; 4] {
    let h = hex.trim_start_matches('#');
    let parse = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(255);
    if h.len() >= 6 {
        [parse(0), parse(2), parse(4), 255]
    } else {
        [255, 255, 255, 255]
    }
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Arma las líneas de la ficha omitiendo lo que no existe.
///
/// Nunca deja un rótulo vacío: si no queda nada, devuelve una lista vacía y la
/// plantilla no dibuja la ficha.
/// Paletas manuales del fondo degradado.
fn gradient_preset(name: &str) -> Option<(String, String)> {
    let (top, glow) = match name {
        "violeta" => ("#2A0E4F", "#8B5CF6"),
        "azul" => ("#0B1D3A", "#3B82F6"),
        "rojo" => ("#2A0A12", "#E11D48"),
        "naranja" => ("#2A1206", "#F97316"),
        "verde" => ("#06201B", "#10B981"),
        "neutro" => ("#15151C", "#6B7280"),
        _ => return None,
    };
    Some((top.to_string(), glow.to_string()))
}

fn default_gradient() -> (String, String) {
    ("#1B0B33".to_string(), "#7C3AED".to_string())
}

/// Colores efectivos del degradado: manuales > preset > extracción de la foto.
fn gradient_colors(style: &GradientStyle, artwork: Option<&[u8]>) -> (String, String) {
    let auto = artwork
        .and_then(|bytes| Raster::from_image_bytes(bytes).ok())
        .and_then(|image| dominant_palette(&image))
        .map(|(primary, secondary)| accent_colors(primary, secondary))
        .unwrap_or_else(default_gradient);
    let (base_top, base_glow) = if style.palette == "auto" || style.palette == "manual" {
        auto
    } else {
        gradient_preset(&style.palette).unwrap_or(auto)
    };
    // Los colores escritos a mano solo mandan en el modo manual: elegir un
    // preset después no deja el degradado pegado a los colores anteriores.
    let (top, glow) = if style.palette == "manual" {
        (
            style
                .color
                .as_deref()
                .and_then(normalize_hex)
                .unwrap_or(base_top),
            style
                .glow
                .as_deref()
                .and_then(normalize_hex)
                .unwrap_or(base_glow),
        )
    } else {
        (base_top, base_glow)
    };
    apply_intensity(&top, &glow, style.intensity)
}

/// Acerca el fondo al negro o al acento sin cambiar el color elegido.
///
/// Con la intensidad por defecto (0.6) los colores quedan intactos: los
/// proyectos existentes conservan exactamente su degradado.
fn apply_intensity(top: &str, glow: &str, intensity: f32) -> (String, String) {
    let intensity = intensity.clamp(0.15, 1.0);
    let black = [0u8, 0, 0];
    let Some(top_rgb) = parse_hex_color(top) else {
        return (top.to_string(), glow.to_string());
    };
    let top_rgb = if intensity < 0.6 {
        mix_rgb(top_rgb, black, (0.6 - intensity) * 1.1)
    } else {
        top_rgb
    };
    let Some(glow_rgb) = parse_hex_color(glow) else {
        return (rgb_hex(top_rgb), glow.to_string());
    };
    let glow_rgb = if intensity < 0.6 {
        mix_rgb(glow_rgb, black, (0.6 - intensity) * 0.35)
    } else {
        mix_rgb(glow_rgb, [255, 255, 255], (intensity - 0.6) * 0.35)
    };
    (rgb_hex(top_rgb), rgb_hex(glow_rgb))
}

/// Color dominante aproximado de una portada (el acento primario).
#[cfg(test)]
fn dominant_color(image: &Raster) -> Option<[u8; 3]> {
    dominant_palette(image).map(|(primary, _)| primary)
}

/// Dos acentos de la portada, agrupados por tono.
///
/// Pondera por saturación y brillo para que el color salga de la parte con
/// color de la foto y no del fondo oscuro. Es determinista: mismo archivo,
/// mismos colores. El segundo acento es el grupo de tono más pesado que no sea
/// el mismo que el primero; si la foto es monocroma, se repite el primero.
fn dominant_palette(image: &Raster) -> Option<([u8; 3], [u8; 3])> {
    const BUCKETS: usize = 15;
    let width = image.width() as usize;
    let height = image.height() as usize;
    if width == 0 || height == 0 {
        return None;
    }
    let step = (width.min(height) / 80).max(1);
    let data = image.data();
    let mut sums = [[0.0f32; 3]; BUCKETS];
    let mut weights = [0.0f32; BUCKETS];
    for y in (0..height).step_by(step) {
        for x in (0..width).step_by(step) {
            let index = (y * width + x) * 4;
            let alpha = data[index + 3] as f32 / 255.0;
            if alpha < 0.1 {
                continue;
            }
            let (r, g, b) = (data[index], data[index + 1], data[index + 2]);
            let (hue, saturation, value) = rgb_to_hsv(r, g, b);
            if value < 0.08 || saturation < 0.12 {
                continue;
            }
            let bucket = ((hue * BUCKETS as f32) as usize).min(BUCKETS - 1);
            let weight = (saturation * value).max(0.01) * alpha;
            for channel in 0..3 {
                sums[bucket][channel] += [r, g, b][channel] as f32 * weight;
            }
            weights[bucket] += weight;
        }
    }

    let mut order: Vec<usize> = (0..BUCKETS).filter(|&i| weights[i] > 0.0).collect();
    order.sort_by(|&a, &b| weights[b].total_cmp(&weights[a]));
    let primary = *order.first()?;
    let secondary = order
        .iter()
        .copied()
        .find(|&i| hue_distance(i, primary, BUCKETS) >= 1)
        .unwrap_or(primary);

    let average = |bucket: usize| -> [u8; 3] {
        let weight = weights[bucket];
        [
            (sums[bucket][0] / weight).clamp(0.0, 255.0) as u8,
            (sums[bucket][1] / weight).clamp(0.0, 255.0) as u8,
            (sums[bucket][2] / weight).clamp(0.0, 255.0) as u8,
        ]
    };
    Some((average(primary), average(secondary)))
}

fn hue_distance(a: usize, b: usize, buckets: usize) -> usize {
    let diff = a.abs_diff(b);
    diff.min(buckets - diff)
}

/// Convierte los acentos de la foto en (fondo, resplandor) con saturación
/// suficiente para que el degradado se note.
fn accent_colors([r, g, b]: [u8; 3], [r2, g2, b2]: [u8; 3]) -> (String, String) {
    let (hue, _, _) = rgb_to_hsv(r, g, b);
    let (glow_hue, _, _) = rgb_to_hsv(r2, g2, b2);
    let top = hsv_to_rgb(hue, 0.60, 0.24);
    let glow = hsv_to_rgb(glow_hue, 0.72, 0.74);
    (rgb_hex(top), rgb_hex(glow))
}

/// Normaliza `#RGB`/`#RRGGBB` a `#RRGGBB`. Cualquier otra cosa se descarta:
/// el color viaja a un SVG y no puede entrar crudo.
fn normalize_hex(value: &str) -> Option<String> {
    parse_hex_color(value).map(rgb_hex)
}

fn parse_hex_color(value: &str) -> Option<[u8; 3]> {
    let value = value.trim();
    let hex = value.strip_prefix('#')?;
    let parse = |s: &str| u8::from_str_radix(s, 16).ok();
    match hex.len() {
        3 => {
            let mut chars = hex.chars();
            let r = chars.next()?.to_digit(16)? as u8 * 17;
            let g = chars.next()?.to_digit(16)? as u8 * 17;
            let b = chars.next()?.to_digit(16)? as u8 * 17;
            Some([r, g, b])
        }
        6 => Some([parse(&hex[0..2])?, parse(&hex[2..4])?, parse(&hex[4..6])?]),
        _ => None,
    }
}

fn mix_rgb(from: [u8; 3], to: [u8; 3], amount: f32) -> [u8; 3] {
    let amount = amount.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| -> u8 {
        (a as f32 + (b as f32 - a as f32) * amount)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [
        mix(from[0], to[0]),
        mix(from[1], to[1]),
        mix(from[2], to[2]),
    ]
}

fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= f32::EPSILON {
        0.0
    } else if (max - r).abs() <= f32::EPSILON {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if (max - g).abs() <= f32::EPSILON {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    let saturation = if max <= f32::EPSILON {
        0.0
    } else {
        delta / max
    };
    (hue, saturation, max)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = (h.rem_euclid(1.0)) * 6.0;
    let sector = h.floor() as i32;
    let f = h - sector as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match sector.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [
        (r * 255.0).round().clamp(0.0, 255.0) as u8,
        (g * 255.0).round().clamp(0.0, 255.0) as u8,
        (b * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

fn rgb_hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// Metadatos de la fila editorial.
///
/// El artista va sobre la foto y el título junto al progreso; la fila superior
/// conserva el resto para no repetir datos en el mismo cuadro.
fn editorial_metadata(meta: &Meta, level: FichaLevel) -> Vec<(String, u16, usize)> {
    if level == FichaLevel::Hidden {
        return Vec::new();
    }
    let mut items = Vec::new();
    if level == FichaLevel::Full {
        if let Some(album) = clean(&meta.album) {
            items.push((album.to_uppercase(), 600, 0));
        }
        if let Some(label) = clean(&meta.label) {
            items.push((label.to_uppercase(), 500, 1));
        }
    }
    if let Some(year) = meta.year {
        items.push((year.to_string(), 500, 2));
    }
    if let Some(artist) = clean(&meta.artist) {
        let artist = artist.to_uppercase();
        items.retain(|(item, _, _)| !item.eq_ignore_ascii_case(&artist));
    }
    items
}

fn ficha_rows(meta: &Meta, level: FichaLevel) -> Vec<(String, &'static str, FichaRowKind)> {
    if level == FichaLevel::Hidden {
        return Vec::new();
    }

    let mut rows: Vec<(String, &'static str, FichaRowKind)> = Vec::new();

    // Jerarquía: artista y título mandan; el resto acompaña.
    if let Some(artist) = clean(&meta.artist) {
        rows.push((artist.to_uppercase(), "#C6F24B", FichaRowKind::Artist));
    }
    if let Some(title) = clean(&meta.title) {
        rows.push((title.to_uppercase(), "#F4EFE2", FichaRowKind::Title));
    }

    if level == FichaLevel::Full {
        if let Some(album) = clean(&meta.album) {
            rows.push((album.to_uppercase(), "#B8B2A4", FichaRowKind::Album));
        }

        let mut bottom = Vec::new();
        if let Some(label) = clean(&meta.label) {
            bottom.push(label.to_string());
        }
        if let Some(year) = meta.year {
            bottom.push(year.to_string());
        }
        if !bottom.is_empty() {
            rows.push((bottom.join(" · "), "#7E7A72", FichaRowKind::Details));
        }
    }

    rows
}

/// Texto limpio de un campo opcional, o `None` si está vacío.
fn clean(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

/// Formatea milisegundos como `m:ss`.
fn clock(ms: i64) -> String {
    let total = ms / 1000;
    format!("{}:{:02}", total / 60, total % 60)
}
#[cfg(test)]
mod tests {
    use super::*;
    use kumbia_core::lrc;
    use kumbia_paint::{rasterize, Fonts};

    #[test]
    fn el_motor_soporta_el_filtro_de_grosor() {
        let preset = &crate::fonts::LYRIC_FONTS[0];
        let fonts = Fonts::from_data(&[preset.data]);
        let (family, _) = Fonts::inspect_font(preset.data).expect("fuente válida");
        let make = |filter: &str, use_filter: bool| {
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="160">{filter}
  <text x="20" y="120" font-family="{}" font-size="80" fill="#FFFFFF"{}>Kumbia</text>
</svg>"##,
                family,
                if use_filter {
                    r#" filter="url(#b)""#
                } else {
                    ""
                },
            )
        };
        let filter = r#"<defs><filter id="b" x="-20%" y="-20%" width="140%" height="140%"><feMorphology operator="dilate" radius="4"/></filter></defs>"#;
        let plain = rasterize(&fonts, &make("", false)).expect("sin filtro");
        let bold = rasterize(&fonts, &make(filter, true)).expect("con filtro");
        let (_, _, plain_w, _) = plain.ink_bbox().expect("tinta normal");
        let (_, _, bold_w, _) = bold.ink_bbox().expect("tinta gruesa");
        assert!(
            bold_w > plain_w + 2,
            "el filtro debe engrosar el glifo: {plain_w} vs {bold_w}"
        );
    }

    fn template() -> Template {
        let raw = include_str!("../../../templates/T1/manifest.json");
        serde_json::from_str(raw).expect("el manifiesto T1 debe ser válido")
    }

    fn doc() -> LyricDoc {
        lrc::parse("[00:01.00] Primera línea\n[00:03.00] Segunda línea\n")
    }

    fn build(doc: &LyricDoc, duration_ms: i64) -> Renderer {
        let skin = Skin::embedded();
        let template = template();
        Renderer::new(
            skin.fonts(),
            RenderSpec::default(),
            &template,
            doc,
            duration_ms,
            &skin,
        )
        .expect("el compositor debe construirse")
    }

    #[test]
    fn el_desplazamiento_de_pista_mueve_el_grupo_sin_tocar_letra_ni_tiempo() {
        let doc = doc();
        let base = build(&doc, 10_000);
        let shifted = build(&doc, 10_000).with_meta_offset(0.1, 0.05);
        let base_ficha = base.ficha_region.expect("T1 tiene ficha");
        let shifted_ficha = shifted.ficha_region.expect("T1 tiene ficha");
        assert!(shifted_ficha.x > base_ficha.x);
        assert!(shifted_ficha.y > base_ficha.y);
        assert_eq!(shifted.progress.x, base.progress.x);
        assert_eq!(shifted.progress.y, base.progress.y);
        assert_eq!(shifted.lyric.x, base.lyric.x);
        assert_eq!(shifted.lyric.y, base.lyric.y);
    }

    #[test]
    fn el_color_manual_solo_pinta_la_linea_activa() {
        let look = Look::default();
        let style = LineStyle {
            look: &look,
            family: "Sora",
            weight: 700,
            faux: 0.0,
            color: Some("#00FF00"),
            align: TextAlign::Center,
            line_height: 1.0,
            tracking: 0.0,
            ink: None,
            stroke_scale: 0.0,
            rotation: 0.0,
        };
        let next = line_svg("Hola", 100.0, Variant::Next, &style);
        assert!(next.contains("#D6D6D6"));
        assert!(!next.contains("#00FF00"));
    }

    #[test]
    fn el_logo_personalizado_reemplaza_el_wordmark_de_la_plantilla() {
        let doc = doc();
        let renderer = build(&doc, 10_000)
            .with_editorial(EditorialStyle {
                logo_x: 0.5,
                logo_y: 0.5,
                ..EditorialStyle::default()
            })
            .with_editorial_logo(Some(crate::end_screen_assets::LOGO_PNG));
        let (_, rect) = renderer.wordmark.expect("debe existir el logo propio");
        assert!((rect.x + rect.w / 2.0 - 960.0).abs() < 2.0);
        assert!((rect.y + rect.h / 2.0 - 540.0).abs() < 2.0);
    }

    #[test]
    fn ocultar_el_logo_quita_el_wordmark_de_la_plantilla() {
        let doc = doc();
        let renderer = build(&doc, 10_000).with_editorial(EditorialStyle {
            show_logo: false,
            ..EditorialStyle::default()
        });
        assert!(renderer.wordmark.is_none());
    }

    #[test]
    fn el_logo_de_fabrica_obedece_escala_y_centro() {
        let doc = doc();
        let base = build(&doc, 10_000);
        let (_, _, _, base_h) = base.wordmark_box().expect("T1 tiene logo de fábrica");

        let scaled = build(&doc, 10_000).with_editorial(EditorialStyle {
            logo_scale: 1.4,
            logo_x: 0.5,
            logo_y: 0.5,
            ..EditorialStyle::default()
        });
        let (x, y, w, h) = scaled
            .wordmark_box()
            .expect("el logo de fábrica debe seguir visible");

        assert!((x + w / 2.0 - 0.5).abs() < 0.01, "centro horizontal");
        assert!((y + h / 2.0 - 0.5).abs() < 0.01, "centro vertical");
        assert!(h > base_h, "el logo debe crecer con la escala");
    }

    #[test]
    fn el_progreso_va_de_cero_a_uno() {
        let doc = doc();
        let mut r = build(&doc, 10_000);
        assert_eq!(r.progress_at(0), 0.0);
        assert!((r.progress_at(5_000) - 0.5).abs() < 1e-6);
        assert_eq!(r.progress_at(20_000), 1.0);
        r.compose(-100);
        r.compose(99_999);
    }

    #[test]
    fn detecta_el_hueco_entre_dos_renglones() {
        let mut art = Raster::new(100, 60);
        art.fill_rect(0.0, 8.0, 100.0, 12.0, [255, 255, 255, 255]);
        art.fill_rect(0.0, 38.0, 100.0, 12.0, [255, 255, 255, 255]);
        let split = super::row_split(&art).expect("debe encontrar el hueco");
        assert!((20..=37).contains(&split), "split inesperado: {split}");
    }

    #[test]
    fn extrae_el_color_dominante_de_una_imagen() {
        let mut image = Raster::new(40, 40);
        image.fill_rect(0.0, 0.0, 40.0, 40.0, [200, 30, 30, 255]);
        let color = dominant_color(&image).expect("debe extraer un color");
        assert!(color[0] > color[1] && color[0] > color[2]);
    }

    #[test]
    fn extrae_dos_acentos_cuando_la_foto_tiene_dos_tonos() {
        let mut image = Raster::new(40, 40);
        image.fill_rect(0.0, 0.0, 20.0, 40.0, [200, 30, 30, 255]);
        image.fill_rect(20.0, 0.0, 20.0, 40.0, [30, 60, 200, 255]);
        let (primary, secondary) = dominant_palette(&image).expect("debe extraer acentos");
        let (primary_hue, _, _) = rgb_to_hsv(primary[0], primary[1], primary[2]);
        let (secondary_hue, _, _) = rgb_to_hsv(secondary[0], secondary[1], secondary[2]);
        assert!(
            hue_distance(
                (primary_hue * 15.0) as usize % 15,
                (secondary_hue * 15.0) as usize % 15,
                15
            ) >= 1,
            "los dos acentos deben ser de tonos distintos"
        );
    }

    #[test]
    fn normaliza_colores_y_descarta_lo_que_no_es_un_color() {
        assert_eq!(normalize_hex("#abc").as_deref(), Some("#AABBCC"));
        assert_eq!(normalize_hex(" #112233 ").as_deref(), Some("#112233"));
        assert!(normalize_hex("rojo").is_none());
        assert!(normalize_hex("#12\" onload=\"x").is_none());
    }

    #[test]
    fn el_color_manual_solo_manda_en_el_modo_manual() {
        let manual = GradientStyle {
            palette: "manual".into(),
            color: Some("#112233".into()),
            glow: Some("#445566".into()),
            ..GradientStyle::default()
        };
        assert_eq!(
            gradient_colors(&manual, None),
            ("#112233".into(), "#445566".into())
        );

        let preset = GradientStyle {
            palette: "azul".into(),
            color: Some("#112233".into()),
            ..GradientStyle::default()
        };
        let (top, glow) = gradient_colors(&preset, None);
        assert_eq!(top, "#0B1D3A");
        assert_eq!(glow, "#3B82F6");
    }

    #[test]
    fn el_editorial_tiene_nueve_variaciones_y_la_referencia_es_la_ultima() {
        assert_eq!(EDITORIAL_PALETTES.len(), 9);
        let reference = editorial_palette("referencia");
        assert_eq!(reference.background, "#E9713D");
        assert_eq!(reference.support, "#F6F6F6");
        assert_eq!(reference.accent, "#101010");
    }

    #[test]
    fn la_fila_editorial_deja_titulo_y_artista_fuera() {
        let items = editorial_metadata(&meta_completa(), FichaLevel::Full);
        assert_eq!(
            items,
            vec![
                ("SENTIMIENTOS".to_string(), 600, 0),
                ("INFOPESA".to_string(), 500, 1),
                ("1982".to_string(), 500, 2)
            ]
        );
        assert!(!items.iter().any(|(item, _, _)| item == "GRUPO CELESTE"));
        assert!(!items.iter().any(|(item, _, _)| item == "LOS OBREROS"));
    }

    #[test]
    fn la_tinta_editorial_contrasta_con_el_fondo_y_el_panel() {
        let reference = EditorialStyle::default();
        assert_eq!(reference.ink_on_background(), "#101010");
        assert_eq!(reference.ink_on_support(), "#101010");

        let night = EditorialStyle {
            background: "#13284A".into(),
            support: "#A8C8EA".into(),
            accent: "#FFC61A".into(),
            ..EditorialStyle::default()
        };
        assert_eq!(night.ink_on_background(), "#A8C8EA");
        assert_eq!(night.ink_on_support(), "#13284A");
    }

    #[test]
    fn una_linea_de_un_renglon_no_tiene_hueco() {
        let mut art = Raster::new(100, 60);
        art.fill_rect(0.0, 20.0, 100.0, 20.0, [255, 255, 255, 255]);
        assert!(super::row_split(&art).is_none());
    }

    #[test]
    fn mover_el_logo_cambia_su_region_en_memoria() {
        let doc = doc();
        let mut r = build(&doc, 10_000).with_editorial(EditorialStyle {
            logo_x: 0.9,
            logo_y: 0.1,
            ..EditorialStyle::default()
        });
        assert!(r.move_wordmark(0.2, 0.8));
        let (x, y, w, h) = r.wordmark_box().expect("sigue teniendo logo");
        assert!((x + w / 2.0 - 0.2).abs() < 0.01);
        assert!((y + h / 2.0 - 0.8).abs() < 0.01);
        r.compose(1_000);
    }

    #[test]
    fn el_logo_oficial_de_editorial_v_se_puede_mover() {
        let template = crate::embedded_template("EDITORIAL_V").expect("debe existir");
        let skin = Skin::embedded_for("EDITORIAL_V");
        let doc = doc();
        let mut r = Renderer::new(
            skin.fonts(),
            RenderSpec {
                width: 1080,
                height: 1920,
                fps: 30,
                crf: 20,
            },
            &template,
            &doc,
            10_000,
            &skin,
        )
        .expect("el compositor debe construirse")
        .with_editorial(EditorialStyle {
            logo_x: 0.11,
            logo_y: 0.08,
            ..EditorialStyle::default()
        })
        .with_editorial_logo(Some(crate::end_screen_assets::LOGO_PNG));

        assert!(r.wordmark_box().is_some(), "falta el logo editorial");
        assert!(r.move_wordmark(0.5, 0.5));
        let (x, y, w, h) = r.wordmark_box().expect("sigue visible");
        assert!((x + w / 2.0 - 0.5).abs() < 0.01);
        assert!((y + h / 2.0 - 0.5).abs() < 0.01);
    }

    #[test]
    fn todas_las_plantillas_componen_y_ubican_su_logo() {
        for entry in crate::template_catalog() {
            let template = crate::embedded_template(&entry.id).expect("la plantilla existe");
            let skin = Skin::embedded_for(&entry.id);
            let height = (320 * template.format.height / template.format.width).max(1);
            let spec = RenderSpec {
                width: 320,
                height,
                fps: 30,
                crf: 20,
            };
            let mut renderer = Renderer::new(skin.fonts(), spec, &template, &doc(), 10_000, &skin)
                .expect("el compositor debe construirse")
                .with_editorial(crate::manifest_look(&template).editorial)
                .with_media(&meta_completa(), None, None);

            let box_ = renderer.wordmark_box();
            assert_eq!(
                box_.is_some(),
                entry.has_logo,
                "{}: logo presente/ausente inesperado",
                entry.id
            );
            if let Some((x, y, w, h)) = box_ {
                assert!(
                    x >= 0.0 && y >= 0.0 && x + w <= 1.0001 && y + h <= 1.0001,
                    "{}: el logo se sale del cuadro",
                    entry.id
                );
            }
            renderer.compose(1_000);
        }
    }

    #[test]
    fn el_texto_de_la_barra_cinematografica_se_rasteriza() {
        let doc = doc();
        let mut r = build(&doc, 10_000);
        assert!(r.cinematic_text("0:31").is_some());
    }

    #[test]
    fn compone_con_y_sin_letra_activa() {
        let doc = doc();
        let mut r = build(&doc, 10_000);

        let empty = r.compose(200).data().to_vec();
        let with_text = r.compose(2_000).data().to_vec();
        assert_eq!(empty.len(), with_text.len());
        assert_ne!(empty, with_text, "la línea debería cambiar el cuadro");
    }

    #[test]
    fn el_anterior_no_duplica_el_activo() {
        let doc = lrc::parse("[00:01.00] Uno\n[00:04.00] Dos\n[00:07.00] Tres\n");
        let renderer = build(&doc, 10_000);

        let active = doc.active_at(5_000).expect("debe haber activo").clone();
        assert_eq!(active.text, "Dos");

        let previous = renderer.previous_of(&active).expect("debe haber anterior");
        assert_eq!(previous.text, "Uno");
    }

    fn has_exact_pixel(raster: &Raster, rgba: [u8; 4]) -> bool {
        raster.data().chunks_exact(4).any(|pixel| pixel == rgba)
    }

    #[test]
    fn la_piel_chicha_esta_cargada() {
        let doc = doc();
        let renderer = build(&doc, 10_000);

        assert!(renderer.sticker.is_some(), "falta la etiqueta LETRA");
        assert!(renderer.wordmark.is_some(), "falta el wordmark de esquina");
        assert!(
            renderer.outro_wordmark.is_some(),
            "falta el wordmark del cierre"
        );

        for color in [
            [0xE8, 0x32, 0x6E, 0xFF], // magenta
            [0x00, 0xB3, 0xA4, 0xFF], // teal
            [0xC6, 0xF2, 0x4B, 0xFF], // lima
        ] {
            assert!(
                has_exact_pixel(&renderer.board, color),
                "el fondo no usa el color {color:?}"
            );
        }
    }

    #[test]
    fn el_mismo_fotograma_da_los_mismos_bytes() {
        let doc = doc();
        let mut renderer = build(&doc, 10_000);

        let first = renderer.compose(5_000).data().to_vec();
        let second = renderer.compose(5_000).data().to_vec();
        assert_eq!(first, second);
    }

    #[test]
    fn compone_hueco_y_cierre_sin_panico() {
        let doc =
            lrc::parse("[00:01.00] Uno\n[00:02.00] Dos\n[00:03.00] Tres\n[00:20.00] Cuatro\n");
        let mut r = build(&doc, 40_000).with_bpm(Some(104));

        // Hueco entre 3 s y 20 s.
        r.compose(10_000);
        // Cola: última línea en 20 s.
        r.compose(25_000);
        // Cierre: últimos 8 s.
        r.compose(36_000);
    }

    #[test]
    fn la_linea_activa_se_rasteriza_sin_rotaciones_ni_saltos() {
        let spans = word_spans("ATRÉVETE A SER DISTINTO", 100.0);
        assert_eq!(spans, "ATRÉVETE A SER DISTINTO");
        assert!(!spans.contains("rotate"));
        assert!(!spans.contains("dy="));
    }

    #[test]
    fn el_cierre_se_compone_en_todas_las_familias() {
        for id in ["T1", "LYRICS_H_DER", "EDITORIAL_V"] {
            let template = crate::embedded_template(id).expect("plantilla embebida");
            let skin = Skin::embedded_for(id);
            let spec = if template.format.width >= template.format.height {
                RenderSpec::default()
            } else {
                RenderSpec::vertical()
            };
            let renderer = Renderer::new(skin.fonts(), spec, &template, &doc(), 10_000, &skin)
                .expect("compositor")
                .with_media(&meta_completa(), None, None)
                .with_end_screen(
                    EndScreenStyle {
                        enabled: true,
                        ..EndScreenStyle::default()
                    },
                    0,
                );
            assert!(
                renderer.end_screen_art.is_some(),
                "{id} debe tener pantalla final"
            );
        }
    }

    #[test]
    fn el_mensaje_del_cierre_se_parte_en_lineas() {
        let lines = wrap_end_text("Mira el video completo con letra en el canal", 18);
        assert!(lines.len() >= 2);
        assert!(lines.iter().all(|line| line.chars().count() <= 18));
    }

    #[test]
    fn escapa_xml() {
        assert_eq!(escape_xml("A & B < C"), "A &amp; B &lt; C");
    }

    fn meta_completa() -> Meta {
        Meta {
            title: Some("Los obreros".into()),
            artist: Some("Grupo Celeste".into()),
            album: Some("Sentimientos".into()),
            year: Some(1982),
            label: Some("Infopesa".into()),
            catalog: Some("INF-208304".into()),
            bpm: Some(107),
        }
    }

    #[test]
    fn la_ficha_completa_lleva_cuatro_filas() {
        let rows = ficha_rows(&meta_completa(), FichaLevel::Full);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].0, "GRUPO CELESTE");
        assert_eq!(rows[1].0, "LOS OBREROS");
        assert_eq!(rows[2].0, "SENTIMIENTOS");
        assert_eq!(rows[3].0, "Infopesa · 1982");
    }

    #[test]
    fn la_ficha_minimal_solo_lleva_artista_y_titulo() {
        let rows = ficha_rows(&meta_completa(), FichaLevel::Minimal);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].0, "GRUPO CELESTE");
        assert_eq!(rows[1].0, "LOS OBREROS");
    }

    #[test]
    fn la_ficha_oculta_no_dibuja_nada() {
        assert!(ficha_rows(&meta_completa(), FichaLevel::Hidden).is_empty());
    }

    #[test]
    fn la_ficha_omite_los_campos_vacios() {
        let meta = Meta {
            artist: Some("  ".into()),
            ..Meta::default()
        };
        assert!(ficha_rows(&meta, FichaLevel::Full).is_empty());

        let meta = Meta {
            artist: Some("Solista".into()),
            ..Meta::default()
        };
        let rows = ficha_rows(&meta, FichaLevel::Full);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].0, "SOLISTA");
    }

    #[test]
    fn el_reloj_formatea_minutos_y_segundos() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(65_000), "1:05");
        assert_eq!(clock(217_860), "3:37");
    }

    #[test]
    fn la_linea_larga_se_ajusta_al_ancho() {
        let doc = doc();
        let mut r = build(&doc, 10_000);
        let art = r
            .line_art(
                "Cuando por la mañana se oye un lamento muy largo de verdad",
                Variant::Active,
                124.0,
            )
            .expect("debe rasterizar");
        assert!(art.width() as f32 <= r.lyric.w + 1.0);
    }

    #[test]
    fn t3_vertical_no_desborda_tamano_de_letra() {
        let raw = include_str!("../../../templates/T3/manifest.json");
        let template: Template =
            serde_json::from_str(raw).expect("el manifiesto T3 debe ser válido");
        let skin = Skin::embedded_for("T3");
        let doc = doc();
        let mut r = Renderer::new(
            skin.fonts(),
            RenderSpec::vertical(),
            &template,
            &doc,
            10_000,
            &skin,
        )
        .expect("el compositor T3 debe construirse")
        .with_media(&meta_completa(), None, None);

        assert!(r.active_size() <= r.lyric.h * 0.25 + 0.1);
        let frame = r.compose(1_500);
        assert_eq!((frame.width(), frame.height()), (1080, 1920));
    }

    #[test]
    fn el_track_editorial_muestra_titulo_y_artista() {
        let raw = include_str!("../../../templates/EDITORIAL_H/manifest.json");
        let template: Template =
            serde_json::from_str(raw).expect("el manifiesto Editorial debe ser válido");
        let skin = Skin::embedded_for("EDITORIAL_H");
        let r = Renderer::new(
            skin.fonts(),
            RenderSpec::default(),
            &template,
            &doc(),
            10_000,
            &skin,
        )
        .expect("el compositor Editorial debe construirse")
        .with_media(&meta_completa(), None, None);
        let track = r.track.expect("debe existir el bloque de pista");
        assert!(track.title.is_some(), "debe rasterizar el título");
        assert!(track.artist.is_some(), "debe rasterizar el artista");
    }

    #[test]
    fn el_tamano_del_titulo_editorial_es_independiente() {
        let raw = include_str!("../../../templates/EDITORIAL_H/manifest.json");
        let template: Template =
            serde_json::from_str(raw).expect("el manifiesto Editorial debe ser válido");
        let height = |scale: f32| {
            let skin = Skin::embedded_for("EDITORIAL_H");
            let renderer = Renderer::new(
                skin.fonts(),
                RenderSpec::default(),
                &template,
                &doc(),
                10_000,
                &skin,
            )
            .expect("el compositor Editorial debe construirse")
            .with_editorial(EditorialStyle {
                title_scale: scale,
                ..EditorialStyle::default()
            })
            .with_media(&meta_completa(), None, None);
            renderer
                .track
                .expect("debe existir la pista")
                .title
                .expect("debe existir el título")
                .height()
        };
        assert!(height(1.4) > height(0.8), "el título debe escalar solo");
    }

    #[test]
    fn el_texto_de_la_foto_puede_ser_independiente_del_artista() {
        let raw = include_str!("../../../templates/EDITORIAL_H/manifest.json");
        let template: Template =
            serde_json::from_str(raw).expect("el manifiesto Editorial debe ser válido");
        let skin = Skin::embedded_for("EDITORIAL_H");
        let mut meta = meta_completa();
        meta.artist = None;
        let r = Renderer::new(
            skin.fonts(),
            RenderSpec::default(),
            &template,
            &doc(),
            10_000,
            &skin,
        )
        .expect("el compositor Editorial debe construirse")
        .with_editorial(EditorialStyle {
            photo_text: Some("Cantante".into()),
            show_artist: true,
            ..EditorialStyle::default()
        })
        .with_media(&meta, None, None);
        assert!(
            r.artist.is_some(),
            "el texto propio debe dibujarse aunque falte el artista"
        );
    }

    #[test]
    fn el_texto_sobre_la_foto_funciona_en_plantillas_no_editoriales() {
        let raw = include_str!("../../../templates/LYRICS_V/manifest.json");
        let template: Template =
            serde_json::from_str(raw).expect("el manifiesto de Gradiente debe ser válido");
        let skin = Skin::embedded_for("LYRICS_V");
        let build = |enabled: bool, offset_x: f32, offset_y: f32| {
            Renderer::new(
                skin.fonts(),
                RenderSpec::vertical(),
                &template,
                &doc(),
                10_000,
                &skin,
            )
            .expect("el compositor Gradiente debe construirse")
            .with_lyric_font(crate::resolve_lyric_font(Some("sora")))
            .with_editorial(EditorialStyle {
                photo_text_enabled: enabled,
                photo_text_offset_x: offset_x,
                photo_text_offset_y: offset_y,
                ..EditorialStyle::default()
            })
            .with_media(&meta_completa(), None, None)
        };
        let base = build(true, 0.0, 0.0);
        assert!(
            base.artwork_region.is_some(),
            "la plantilla debe tener foto"
        );
        let base_artist = base.artist.expect("debe dibujar el texto");
        let moved = build(true, 0.5, 0.2).artist.expect("debe dibujar el texto");
        assert!(moved.1.x > base_artist.1.x);
        assert!(moved.1.y > base_artist.1.y);
        assert!(build(false, 0.0, 0.0).artist.is_none());
    }

    #[test]
    fn una_portada_transparente_muestra_el_fondo_de_la_plantilla() {
        let mut art = Raster::new(40, 40);
        for px in art.pixmap.data_mut().chunks_exact_mut(4) {
            px.copy_from_slice(&[255, 255, 255, 0]);
        }
        art.fill_rect(16.0, 16.0, 8.0, 8.0, [255, 0, 0, 255]);
        let png = art.pixmap.encode_png().expect("png de prueba");

        let raw = include_str!("../../../templates/EDITORIAL_H/manifest.json");
        let template: Template =
            serde_json::from_str(raw).expect("el manifiesto Editorial debe ser válido");
        let skin = Skin::embedded_for("EDITORIAL_H");
        let mut r = Renderer::new(
            skin.fonts(),
            RenderSpec::default(),
            &template,
            &doc(),
            10_000,
            &skin,
        )
        .expect("el compositor Editorial debe construirse")
        .with_editorial(EditorialStyle {
            background: "#101010".into(),
            support: "#00FF00".into(),
            accent: "#FFFFFF".into(),
            show_artist: false,
            photo_text_enabled: false,
            photo_text: None,
            photo_text_offset_x: 0.0,
            photo_text_offset_y: 0.0,
            show_cover: false,
            cover_scale: 1.0,
            cover_x: 0.4375,
            cover_y: 0.2475,
            show_logo: false,
            logo_scale: 1.0,
            logo_x: 0.11,
            logo_y: 0.08,
            lyric_offset: 0.0,
            title_scale: 1.0,
            artist_scale: 1.0,
            timeline_scale: 1.0,
            meta_scales: [1.0; 3],
        })
        .with_media(&meta_completa(), Some(&png), None);

        let region = r.artwork_region.expect("región artwork");
        let frame = r.compose(1_500);
        let sample = |x: f32, y: f32| {
            let xi = x as u32;
            let yi = y as u32;
            let i = ((yi * frame.width() + xi) * 4) as usize;
            [
                frame.data()[i],
                frame.data()[i + 1],
                frame.data()[i + 2],
                frame.data()[i + 3],
            ]
        };
        assert_eq!(
            sample(region.x + 4.0, region.y + 4.0),
            [0, 255, 0, 255],
            "el alfa debe dejar ver el apoyo de la plantilla, no un fondo blanco"
        );
        assert_eq!(
            sample(region.x + region.w / 2.0, region.y + region.h / 2.0),
            [255, 0, 0, 255],
            "el sujeto opaco debe conservarse"
        );
    }
}
