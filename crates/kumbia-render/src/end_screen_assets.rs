//! Assets del cierre: logo oficial, animación de suscripción y cierre TikTok.
//!
//! Viajan embebidos para que preview y export usen exactamente los mismos
//! archivos. FFmpeg necesita rutas reales para superponerlos; se materializan
//! en una carpeta temporal estable y se reutilizan mientras no cambien.

use std::path::PathBuf;

/// Logotipo oficial del canal, tal como está en `recursos canal/`.
pub const LOGO_PNG: &[u8] =
    include_bytes!("../../../recursos canal/VECTOR CIRCULAR LOGO KUMBIA SOUND PNG.png");
/// Animación original de suscripción (VP9/WebM, 1920×1080).
pub const SUBSCRIBE_WEBM: &[u8] =
    include_bytes!("../../../recursos canal/Animación Suscribirse.webm");
/// Cierre vertical de TikTok renderizado con HyperFrames.
pub const TIKTOK_MP4: &[u8] = include_bytes!("../../../assets/end-screen/tiktok-end.mp4");

const SUBSCRIBE_NAME: &str = "subscribe.webm";
const TIKTOK_NAME: &str = "tiktok-end.mp4";

fn dir() -> PathBuf {
    std::env::temp_dir()
        .join("EditorVideoKumbia")
        .join("end-screen")
}

fn materialize(name: &str, bytes: &[u8]) -> Result<PathBuf, std::io::Error> {
    let target = dir().join(name);
    if std::fs::metadata(&target).map(|m| m.len()).ok() == Some(bytes.len() as u64) {
        return Ok(target);
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&target, bytes)?;
    Ok(target)
}

/// Ruta temporal del WebM de suscripción, listo para FFmpeg.
pub fn subscribe_path() -> Result<PathBuf, std::io::Error> {
    materialize(SUBSCRIBE_NAME, SUBSCRIBE_WEBM)
}

/// Ruta temporal del cierre TikTok, listo para FFmpeg.
pub fn tiktok_path() -> Result<PathBuf, std::io::Error> {
    materialize(TIKTOK_NAME, TIKTOK_MP4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_assets_embebidos_tienen_firma_de_video_o_png() {
        assert!(SUBSCRIBE_WEBM.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]));
        assert_eq!(&TIKTOK_MP4[4..8], b"ftyp");
        assert!(LOGO_PNG.starts_with(&[0x89, b'P', b'N', b'G']));
    }

    #[test]
    fn materializa_los_videos_en_temporal() {
        let subscribe = subscribe_path().expect("debe escribir el WebM");
        let tiktok = tiktok_path().expect("debe escribir el MP4");
        assert_eq!(
            std::fs::metadata(subscribe).unwrap().len(),
            SUBSCRIBE_WEBM.len() as u64
        );
        assert_eq!(
            std::fs::metadata(tiktok).unwrap().len(),
            TIKTOK_MP4.len() as u64
        );
    }
}
