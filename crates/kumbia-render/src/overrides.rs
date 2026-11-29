//! Posiciones del logo fijadas a mano por el usuario.
//!
//! Son **globales por plantilla**, no por canción: si el usuario arrastró el
//! logo de una plantilla, queda movido para todo lo que use ese diseño. Viven
//! en su propio archivo, fuera del proyecto y del audio.
//!
//! Este módulo es la **única** fuente de verdad: la ventana y la CLI lo usan
//! por igual, para que la misma canción con la misma plantilla no produzca dos
//! videos distintos según la puerta por la que se exporte (NFR-08).

use std::collections::HashMap;
use std::path::PathBuf;

use kumbia_core::Template;
use serde::{Deserialize, Serialize};

/// Posición manual del logo, en coordenadas 0–1.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WordmarkPos {
    pub x: f32,
    pub y: f32,
}

/// Ruta del archivo de ajustes.
///
/// Si `%APPDATA%` no existe (no debería pasar en Windows), cae a `%TEMP%`:
/// mejor un ajuste que no sobrevive a la sesión que romper el arranque. En
/// pruebas se usa una carpeta propia: **el archivo de ajustes del usuario no
/// se toca desde los tests ni por accidente**.
pub fn path() -> PathBuf {
    let base = if cfg!(test) {
        std::env::temp_dir().join("kumbia-render-tests")
    } else {
        std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir())
    };
    base.join("EditorVideoKumbia").join("plantillas.json")
}

/// Carga todos los ajustes guardados.
pub fn load() -> HashMap<String, WordmarkPos> {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

/// Guarda todos los ajustes, creando la carpeta si hace falta.
pub fn save(map: &HashMap<String, WordmarkPos>) -> Result<(), std::io::Error> {
    let target = path();
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let raw =
        serde_json::to_string_pretty(map).map_err(|e| std::io::Error::other(e.to_string()))?;
    std::fs::write(&target, raw)
}

/// Aplica al manifiesto la posición manual del logo, si el usuario la fijó.
///
/// No se valida contra solapes ni zonas seguras: es una decisión explícita del
/// usuario con la previsualización delante.
pub fn apply(template: &mut Template) {
    let Some(pos) = load().get(&template.id).copied() else {
        return;
    };
    if let Some(region) = template.regions.get_mut("wordmark") {
        region.x = pos.x;
        region.y = pos.y;
    }
    template.manual_wordmark = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guardar_y_cargar_es_ida_y_vuelta() {
        let mut map = HashMap::new();
        map.insert("T1".to_string(), WordmarkPos { x: 0.5, y: 0.25 });
        assert!(save(&map).is_ok());
        assert_eq!(
            load().get("T1").copied(),
            Some(WordmarkPos { x: 0.5, y: 0.25 })
        );

        // El ajuste manual puede salir de la zona segura: es una decisión
        // explícita del usuario y el validador debe respetarla.
        let mut template = crate::embedded_template("T3").expect("T3 debe existir");
        template.regions.get_mut("wordmark").unwrap().y = 0.90;
        assert!(
            template.validate().is_err(),
            "sin ajuste manual debe fallar"
        );
        map.insert("T3".to_string(), WordmarkPos { x: 0.5, y: 0.90 });
        save(&map).expect("debe guardar");
        apply(&mut template);
        assert!(template.manual_wordmark);
        assert!(template.validate().is_ok(), "el ajuste manual es válido");

        // Limpieza: el archivo de ajustes es del usuario, no de las pruebas.
        let _ = std::fs::remove_file(path());
    }
}
