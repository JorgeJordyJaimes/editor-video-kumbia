//! Rasterizado y composición.
//!
//! Dos responsabilidades, separadas a propósito:
//!
//! 1. **Rasterizar una vez** las capas que no cambian: pizarra, collage,
//!    stickers, wordmark, y cada línea de letra con su tratamiento completo
//!    (degradado, contorno, rotación). Se hace fuera del bucle de fotogramas y
//!    se cachea.
//! 2. **Componer por fotograma**: rellenar el fondo y estampar capas ya
//!    rasterizadas con su desplazamiento y su opacidad.
//!
//! Este crate **no conoce el proyecto ni la letra**: recibe SVG ya armados y
//! rectángulos ya resueltos. Así se puede probar el dibujo con fotogramas
//! dorados sin montar un proyecto entero.

use std::sync::Arc;

use resvg::tiny_skia::{Color, FilterQuality, Paint, Pixmap, PixmapPaint, Rect, Transform};
use resvg::usvg;
use resvg::usvg::fontdb;
use thiserror::Error;

/// Colección de fuentes con la que se rasteriza texto.
///
/// Se construye **una vez** por proceso: cargar las fuentes del sistema cuesta
/// cientos de milisegundos la primera vez y nada después.
pub struct Fonts {
    db: Arc<fontdb::Database>,
}

/// Fuente display, empaquetada para que el render no dependa del sistema.
const BUNGEE: &[u8] = include_bytes!("../../../templates/T1/fonts/Bungee-Regular.ttf");
/// Fuente de la letra, redonda y de peso alto.
const SNIGLET: &[u8] = include_bytes!("../../../templates/T1/fonts/Sniglet-ExtraBold.ttf");

impl Fonts {
    /// Carga las fuentes del sistema.
    ///
    /// Solo para spikes y herramientas de diagnóstico. El producto usa
    /// [`Fonts::bundled`]: la misma tipografía en todas las máquinas es
    /// condición del determinismo.
    pub fn system() -> Self {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        Self { db: Arc::new(db) }
    }

    /// Carga las fuentes que viajan con el binario.
    ///
    /// No toca el sistema de archivos ni el registro de fuentes del sistema:
    /// el look es el mismo en cualquier máquina, incluso si el usuario no tiene
    /// instalada la familia.
    pub fn bundled() -> Self {
        Self::from_data(&[BUNGEE, SNIGLET])
    }

    /// Carga un conjunto de fuentes desde bytes.
    ///
    /// Lo usa la piel de cada plantilla: las fuentes viajan con el paquete y
    /// nunca se resuelven contra el sistema.
    pub fn from_data(fonts: &[&[u8]]) -> Self {
        let mut db = fontdb::Database::new();
        for data in fonts {
            if !data.is_empty() {
                db.load_font_data(data.to_vec());
            }
        }
        Self { db: Arc::new(db) }
    }

    /// Carga solo las fuentes indicadas. Es lo que usará el producto.
    pub fn from_files(paths: &[std::path::PathBuf]) -> Result<Self, PaintError> {
        let mut db = fontdb::Database::new();
        for path in paths {
            db.load_font_file(path)
                .map_err(|e| PaintError::Font(format!("{}: {e}", path.display())))?;
        }
        Ok(Self { db: Arc::new(db) })
    }

    fn options(&self) -> usvg::Options<'_> {
        usvg::Options {
            fontdb: Arc::clone(&self.db),
            ..usvg::Options::default()
        }
    }
}

/// Búfer RGBA de 8 bits por canal, fila a fila, sin padding.
///
/// Envuelve un `Pixmap` de tiny-skia para no copiar 8 MB por fotograma.
#[derive(Clone)]
pub struct Raster {
    pub pixmap: Pixmap,
}

impl std::fmt::Debug for Raster {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Raster")
            .field("width", &self.pixmap.width())
            .field("height", &self.pixmap.height())
            .finish()
    }
}

impl Raster {
    /// Crea el búfer que corresponde a una región de plantilla.
    ///
    /// Las capas se rasterizan al tamaño exacto de su región: así el bucle de
    /// fotogramas solo tiene que trasladarlas, nunca escalarlas en caliente.
    pub fn for_region(region: &kumbia_core::Region, frame_width: u32, frame_height: u32) -> Self {
        let (_, _, w, h) = region.to_pixels(frame_width, frame_height);
        Self::new(w.round() as u32, h.round() as u32)
    }

    /// Crea un búfer transparente.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            pixmap: Pixmap::new(width.max(1), height.max(1)).expect("sin memoria para el lienzo"),
        }
    }

    /// Decodifica un PNG con alfa.
    pub fn from_png(bytes: &[u8]) -> Result<Self, PaintError> {
        let pixmap = Pixmap::decode_png(bytes).map_err(|e| PaintError::Image(e.to_string()))?;
        Ok(Self { pixmap })
    }

    /// Reescala el búfer al tamaño pedido.
    ///
    /// Se usa una sola vez al preparar la piel; el bucle de fotogramas nunca
    /// escala una imagen en caliente.
    pub fn resized(&self, width: u32, height: u32) -> Raster {
        let mut out = Raster::new(width, height);
        let sx = width as f32 / self.width() as f32;
        let sy = height as f32 / self.height() as f32;
        out.pixmap.draw_pixmap(
            0,
            0,
            self.pixmap.as_ref(),
            &PixmapPaint {
                quality: FilterQuality::Bicubic,
                ..PixmapPaint::default()
            },
            Transform::from_scale(sx, sy),
            None,
        );
        out
    }

    pub fn width(&self) -> u32 {
        self.pixmap.width()
    }

    pub fn height(&self) -> u32 {
        self.pixmap.height()
    }

    /// Bytes en orden R, G, B, A.
    pub fn data(&self) -> &[u8] {
        self.pixmap.data()
    }

    /// Tamaño en bytes de un búfer de ese tamaño.
    pub fn byte_len(width: u32, height: u32) -> usize {
        (width as usize) * (height as usize) * 4
    }

    /// Rellena todo el búfer con un color opaco.
    pub fn fill(&mut self, rgba: [u8; 4]) {
        self.pixmap.fill(color(rgba));
    }

    /// Copia otro búfer completo, sin mezcla.
    ///
    /// Es el caso del fondo: ya está compuesto y es opaco, así que cada
    /// fotograma empieza con una copia de memoria en vez de una composición
    /// alfa sobre ocho megabytes. La diferencia se nota en equipos lentos.
    pub fn copy_from(&mut self, src: &Raster) {
        if self.width() == src.width() && self.height() == src.height() {
            self.pixmap.data_mut().copy_from_slice(src.pixmap.data());
        }
    }

    /// Dibuja un rectángulo.
    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgba: [u8; 4]) {
        let Some(rect) = Rect::from_xywh(x, y, w.max(0.0), h.max(0.0)) else {
            return;
        };
        self.pixmap.fill_rect(
            rect,
            &Paint {
                shader: resvg::tiny_skia::Shader::SolidColor(color(rgba)),
                ..Paint::default()
            },
            Transform::identity(),
            None,
        );
    }

    /// Estampa otra capa con desplazamiento y opacidad.
    ///
    /// Es la operación del bucle de fotogramas: todo lo demás se precalcula.
    pub fn draw(&mut self, src: &Raster, x: i32, y: i32, opacity: f32) {
        if opacity <= 0.0 {
            return;
        }
        self.pixmap.draw_pixmap(
            x,
            y,
            src.pixmap.as_ref(),
            &PixmapPaint {
                opacity: opacity.clamp(0.0, 1.0),
                ..PixmapPaint::default()
            },
            Transform::identity(),
            None,
        );
    }

    /// Estampa una capa escalada y centrada en un punto.
    ///
    /// Se usa para el latido de la nota y para el cierre del canal: escalar en
    /// el momento evita tener que pre-rasterizar decenas de tamaños.
    pub fn draw_centered(
        &mut self,
        src: &Raster,
        center_x: f32,
        center_y: f32,
        scale: f32,
        opacity: f32,
    ) {
        if opacity <= 0.0 || scale <= 0.0 {
            return;
        }
        let w = src.width() as f32 * scale;
        let h = src.height() as f32 * scale;
        let transform = Transform::from_scale(scale, scale)
            .post_translate(center_x - w / 2.0, center_y - h / 2.0);
        self.pixmap.draw_pixmap(
            0,
            0,
            src.pixmap.as_ref(),
            &PixmapPaint {
                opacity: opacity.clamp(0.0, 1.0),
                ..PixmapPaint::default()
            },
            transform,
            None,
        );
    }

    /// Construye un búfer desde bytes de una imagen PNG o JPEG.
    ///
    /// Es lo que permite usar la portada embebida en el audio sin convertirla
    /// antes a un formato intermedio.
    pub fn from_image_bytes(bytes: &[u8]) -> Result<Self, PaintError> {
        let img = image::load_from_memory(bytes)
            .map_err(|e| PaintError::Image(e.to_string()))?
            .to_rgba8();
        let (w, h) = img.dimensions();
        let mut raster = Raster::new(w, h);
        raster.pixmap.data_mut().copy_from_slice(img.as_raw());
        Ok(raster)
    }

    /// Recorta una subregión. Devuelve `None` si queda fuera del búfer.
    pub fn crop(&self, x: i32, y: i32, w: u32, h: u32) -> Option<Raster> {
        if x < 0 || y < 0 || w == 0 || h == 0 {
            return None;
        }
        let mut out = Raster::new(w, h);
        out.pixmap.draw_pixmap(
            -x,
            -y,
            self.pixmap.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        Some(out)
    }

    /// Caja de tinta: rectángulo mínimo que contiene píxeles no transparentes.
    ///
    /// Se usa para recortar el aire que deja el texto y poder centrarlo sin
    /// adivinar métricas tipográficas.
    pub fn ink_bbox(&self) -> Option<(u32, u32, u32, u32)> {
        let (w, h) = (self.width(), self.height());
        let data = self.data();
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (w, h, 0u32, 0u32);

        for y in 0..h {
            for x in 0..w {
                let a = data[((y * w + x) * 4 + 3) as usize];
                if a > 8 {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }

        if min_x > max_x || min_y > max_y {
            return None;
        }
        Some((min_x, min_y, max_x - min_x + 1, max_y - min_y + 1))
    }
}

fn color(rgba: [u8; 4]) -> Color {
    Color::from_rgba8(rgba[0], rgba[1], rgba[2], rgba[3])
}

/// Rasteriza un SVG a su tamaño natural.
pub fn rasterize(fonts: &Fonts, svg: &str) -> Result<Raster, PaintError> {
    rasterize_with(fonts, svg, Transform::identity(), None)
}

/// Rasteriza un SVG a la escala indicada.
///
/// Escalar en el rasterizado (no en el bitmap) mantiene los bordes limpios: es
/// lo que permite ajustar una línea larga al ancho de su región sin perder
/// calidad.
pub fn rasterize_scaled(fonts: &Fonts, svg: &str, scale: f32) -> Result<Raster, PaintError> {
    rasterize_with(fonts, svg, Transform::from_scale(scale, scale), None)
}

/// Rasteriza un SVG al tamaño exacto pedido.
///
/// Se usa para las capas de fondo: el manifiesto de la plantilla declara
/// regiones normalizadas y el asset se adapta al tamaño de salida sin tocar el
/// código del renderizador.
pub fn rasterize_sized(
    fonts: &Fonts,
    svg: &str,
    width: u32,
    height: u32,
) -> Result<Raster, PaintError> {
    let tree =
        usvg::Tree::from_str(svg, &fonts.options()).map_err(|e| PaintError::Svg(e.to_string()))?;
    let natural = tree.size();
    let sx = width as f32 / natural.width().max(1.0);
    let sy = height as f32 / natural.height().max(1.0);

    let mut raster = Raster::new(width.max(1), height.max(1));
    resvg::render(
        &tree,
        Transform::from_scale(sx, sy),
        &mut raster.pixmap.as_mut(),
    );
    Ok(raster)
}

fn rasterize_with(
    fonts: &Fonts,
    svg: &str,
    transform: Transform,
    size: Option<(u32, u32)>,
) -> Result<Raster, PaintError> {
    let tree =
        usvg::Tree::from_str(svg, &fonts.options()).map_err(|e| PaintError::Svg(e.to_string()))?;

    let natural = tree.size().to_int_size();
    let base = Transform::from_scale(transform.sx, transform.sy);
    let (w, h) = size.unwrap_or_else(|| {
        (
            (natural.width() as f32 * base.sx).ceil().max(1.0) as u32,
            (natural.height() as f32 * base.sy).ceil().max(1.0) as u32,
        )
    });

    let mut raster = Raster::new(w, h);
    resvg::render(&tree, base, &mut raster.pixmap.as_mut());
    Ok(raster)
}

/// Errores de pintura.
#[derive(Debug, Error)]
pub enum PaintError {
    #[error("el SVG no se pudo interpretar: {0}")]
    Svg(String),
    #[error("la fuente no se pudo cargar: {0}")]
    Font(String),
    #[error("la imagen no se pudo decodificar: {0}")]
    Image(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonts() -> Fonts {
        Fonts::bundled()
    }

    #[test]
    fn buffer_coherente() {
        let r = Raster::new(1920, 1080);
        assert_eq!(r.data().len(), 1920 * 1080 * 4);
        assert_eq!(r.width(), 1920);
        assert_eq!(r.height(), 1080);
    }

    #[test]
    fn relleno_y_tinta() {
        let mut r = Raster::new(100, 50);
        assert!(r.ink_bbox().is_none());
        r.fill_rect(10.0, 10.0, 20.0, 20.0, [255, 0, 0, 255]);
        let (x, y, w, h) = r.ink_bbox().expect("debe haber tinta");
        assert_eq!((x, y, w, h), (10, 10, 20, 20));
    }

    #[test]
    fn decodifica_y_reescala_un_png() {
        let bytes = include_bytes!("../../../templates/T1/layers/wordmark.png");
        let logo = Raster::from_png(bytes).expect("el PNG debe decodificar");
        assert!(logo.width() > 100);
        assert!(logo.height() > 100);

        let small = logo.resized(64, 62);
        assert_eq!((small.width(), small.height()), (64, 62));
        assert!(small.ink_bbox().is_some());
        assert!(Raster::from_png(b"no es un png").is_err());
    }

    #[test]
    fn copia_un_buffer_completo() {
        let mut src = Raster::new(8, 4);
        src.fill([0xE8, 0x32, 0x6E, 0xFF]);
        let mut dst = Raster::new(8, 4);
        dst.copy_from(&src);
        assert_eq!(dst.data(), src.data());

        // Un tamaño distinto no debe corromper el destino.
        let mut other = Raster::new(2, 2);
        other.copy_from(&src);
        assert_eq!((other.width(), other.height()), (2, 2));
    }

    #[test]
    fn estampar_con_opacidad_cero_no_cambia_nada() {
        let mut dst = Raster::new(10, 10);
        dst.fill([0, 0, 0, 255]);
        let src = Raster::new(10, 10);
        let before = dst.data().to_vec();
        dst.draw(&src, 0, 0, 0.0);
        assert_eq!(dst.data(), before.as_slice());
    }

    #[test]
    fn rasteriza_un_svg() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">
            <rect width="200" height="100" fill="#E8326E"/></svg>"##;
        let r = rasterize(&fonts(), svg).expect("el SVG debe rasterizarse");
        assert_eq!((r.width(), r.height()), (200, 100));
        assert!(r.ink_bbox().is_some());
    }

    #[test]
    fn escala_el_rasterizado() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">
            <rect width="200" height="100" fill="#C6F24B"/></svg>"##;
        let r = rasterize_scaled(&fonts(), svg, 2.0).expect("debe escalar");
        assert_eq!((r.width(), r.height()), (400, 200));
    }

    #[test]
    fn las_fuentes_empaquetadas_rasterizan_texto() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="200">
            <text x="20" y="140" font-family="Sniglet" font-size="100" font-weight="800"
                  fill="#F4EFE2">Kumbia</text></svg>"##;
        let r = rasterize(&fonts(), svg).expect("el texto debe rasterizarse");
        let (_, _, w, h) = r.ink_bbox().expect("debe haber tinta");
        assert!(w > 200, "la fuente debe medir, llegó {w}");
        assert!(h > 50, "la fuente debe tener altura, llegó {h}");
    }

    #[test]
    fn rasteriza_a_un_tamano_exacto() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">
            <rect width="200" height="100" fill="#E8326E"/></svg>"##;
        let r = rasterize_sized(&fonts(), svg, 640, 360).expect("debe adaptarse");
        assert_eq!((r.width(), r.height()), (640, 360));
    }

    #[test]
    fn recorta() {
        let mut r = Raster::new(100, 100);
        r.fill_rect(25.0, 25.0, 10.0, 10.0, [255, 255, 255, 255]);
        let c = r.crop(20, 20, 30, 30).expect("el recorte debe existir");
        assert_eq!((c.width(), c.height()), (30, 30));
        let (x, y, _, _) = c.ink_bbox().expect("debe conservar la tinta");
        assert_eq!((x, y), (5, 5));
    }
}
