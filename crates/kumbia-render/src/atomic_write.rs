//! Escritura atómica de archivos pequeños: temporal único en el mismo
//! directorio, `fsync` y renombrar sobre el destino.
//!
//! Es el patrón que ya usaba el sidecar del proyecto; aquí queda como
//! helper único para que overrides, exportaciones y temporales de cierre
//! no reescriban archivos del usuario en sitio. Un fallo a mitad deja el
//! destino anterior intacto y limpia el temporal.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Ruta temporal única junto a `target` (mismo directorio, para que el
/// rename sea en el mismo volumen), **conservando la extensión** del
/// destino: hay consumidores que determinan el formato por ella (FFmpeg
/// al escribir el MP4 temporal). No crea el archivo.
pub fn unique_temp_path(target: &Path) -> PathBuf {
    let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let stem = target
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "kumbia".to_string());
    let suffix = target
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    target.with_file_name(format!(
        ".{stem}.kumbia-tmp-{}-{n}{suffix}",
        std::process::id()
    ))
}

/// Escribe `bytes` en `target` de forma atómica (el directorio debe existir).
pub fn atomic_write(target: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = unique_temp_path(target);
    let result = (|| {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, target)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_target(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("kumbia-atomic-write-{}-{name}", std::process::id()))
    }

    #[test]
    fn escribe_y_sobrescribe_sin_dejar_temporales() {
        let target = temp_target("datos.txt");
        let _ = std::fs::remove_file(&target);

        atomic_write(&target, b"primero").expect("primer escritura");
        assert_eq!(std::fs::read(&target).expect("leer"), b"primero");

        atomic_write(&target, b"segundo, mas largo").expect("segunda escritura");
        assert_eq!(std::fs::read(&target).expect("leer"), b"segundo, mas largo");

        let dir = target.parent().expect("directorio temporal");
        let leftovers: Vec<_> = std::fs::read_dir(dir)
            .expect("listar temporal")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains("kumbia-tmp"))
            .collect();
        assert!(leftovers.is_empty(), "quedan temporales: {leftovers:?}");

        let _ = std::fs::remove_file(&target);
    }

    #[test]
    fn los_temporales_son_unicos_por_escritura() {
        let target = temp_target("unicos.txt");
        assert_ne!(unique_temp_path(&target), unique_temp_path(&target));
    }
}
