//! Núcleo del dominio de Lyric Maker.
//!
//! Reglas de esta caja:
//!
//! - **Sin IO.** No abre archivos, no lanza procesos, no toca la red. Todo lo que
//!   entra y sale son valores. Eso la hace testeable sin fixtures y reutilizable
//!   por el CLI, el motor y la UI.
//! - **Sin dependencias de presentación.** No sabe qué es un píxel, un SVG ni un
//!   fotograma.
//! - **Determinista.** Mismas entradas, mismas salidas, sin relojes ni aleatoriedad.
//!
//! Lo que sí vive acá: el [modelo de proyecto](Project), el [documento de
//! letra](LyricDoc) con su regla de activación, y el [contrato de
//! plantilla](Template) que el resto del sistema obedece.

pub mod lrc;
pub mod lyrics;
pub mod project;
pub mod rockola;
pub mod template;
pub mod timeline;

pub use lyrics::{Cue, CueKind, LyricDoc, Stanza};
pub use project::{AudioRef, Meta, PieceKind, Project, RenderSpec, TemplateRef, EXPORT_CRF};
pub use rockola::{
    PhotoCue, RockolaLine, RockolaProject, RockolaSegment, ROCKOLA_MAX_SEGMENTS, ROCKOLA_SCHEMA,
};
pub use template::{
    AmbientBackdrop, ArtworkStyle, BackdropMode, FichaStyle, Format, ParamSpec, ProgressStyle,
    Region, SafeArea, SkinSpec, Template, TemplateLayout, TextAlign,
};

/// Versión del esquema de proyecto que este código entiende.
///
/// Se incrementa cuando un cambio deja de ser compatible hacia atrás. El
/// cargador debe rechazar versiones futuras con un error legible antes que
/// intentar adivinar.
pub const PROJECT_SCHEMA: u32 = 1;

/// Versión del esquema de plantilla.
pub const TEMPLATE_SCHEMA: u32 = 1;
