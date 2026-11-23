//! Rasterizado y composición.
//!
//! Dos responsabilidades, separadas a propósito:
//!
//! 1. **Rasterizar una vez** las capas que no cambian: pizarra, collage,
//!    stickers, wordmark, y cada línea de letra con su tratamiento completo
//!    (degradado, contorno, rotación). Se hace fuera del bucle de fotogramas y
//!    se cachea por hash.
//! 2. **Componer por fotograma**: blit de un fondo precompuesto más la línea
//!    activa, la siguiente y el progreso.
//!
//! La implementación usa `resvg` para SVG y `tiny-skia` para el búfer. Este crate
//! **no conoce el proyecto ni la letra**: recibe capas y rectángulos ya resueltos
//! por `kumbia-core` y `kumbia-render`. Así se puede probar el dibujo con
//! fotogramas dorados sin montar un proyecto entero.

use thiserror::Error;

use kumbia_core::Region;

/// Búfer RGBA de 8 bits por canal, fila a fila, sin padding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    /// `width * height * 4` bytes en orden R, G, B, A.
    pub data: Vec<u8>,
}

impl Raster {
    /// Crea un búfer transparente.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            data: vec![0; Self::byte_len(width, height)],
        }
    }

    /// Crea el búfer que corresponde a una región de plantilla.
    ///
    /// Las capas se rasterizan al tamaño exacto de su región: así el bucle de
    /// fotogramas solo tiene que trasladarlas, nunca escalarlas en caliente.
    pub fn for_region(region: &Region, frame_width: u32, frame_height: u32) -> Self {
        let (_, _, w, h) = region.to_pixels(frame_width, frame_height);
        Self::new(w.round() as u32, h.round() as u32)
    }

    /// Cantidad de bytes de un búfer de ese tamaño.
    pub fn byte_len(width: u32, height: u32) -> usize {
        (width as usize) * (height as usize) * 4
    }

    /// Cantidad de píxeles.
    pub fn pixel_count(&self) -> usize {
        (self.width as usize) * (self.height as usize)
    }

    /// Indica si el búfer es coherente con sus dimensiones.
    pub fn is_consistent(&self) -> bool {
        self.data.len() == Self::byte_len(self.width, self.height)
    }
}

/// Errores de pintura.
#[derive(Debug, Error)]
pub enum PaintError {
    #[error("el SVG no se pudo interpretar: {0}")]
    Svg(String),
    #[error("la capa no cabe en el lienzo")]
    OutOfBounds,
    #[error("no implementado todavía")]
    NotImplemented,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_coherente() {
        let r = Raster::new(1920, 1080);
        assert_eq!(r.data.len(), 1920 * 1080 * 4);
        assert_eq!(r.pixel_count(), 1920 * 1080);
        assert!(r.is_consistent());
    }

    #[test]
    fn buffer_de_una_region() {
        let region = Region {
            x: 0.06,
            y: 0.16,
            w: 0.30,
            h: 0.53,
        };
        let r = Raster::for_region(&region, 1920, 1080);
        assert_eq!(r.width, 576);
        assert_eq!(r.height, 572);
        assert!(r.is_consistent());
    }
}
