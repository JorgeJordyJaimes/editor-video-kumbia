//! Catálogo de plantillas empaquetadas en el binario.
//!
//! Mantiene la lista única de plantillas horizontales (16:9) y verticales (9:16)
//! disponibles tanto en la app de escritorio como en las pruebas.

use kumbia_core::Template;
use serde::Serialize;

use crate::RenderError;

struct TemplateEntry {
    id: &'static str,
    format: &'static str,
    counterpart: &'static str,
    manifest: &'static str,
}

const CATALOG: &[TemplateEntry] = &[
    // --- 16:9 (horizontal) ---------------------------------------------------
    TemplateEntry {
        id: "T1",
        format: "landscape",
        counterpart: "T3",
        manifest: include_str!("../../../templates/T1/manifest.json"),
    },
    TemplateEntry {
        id: "T1_PIZARRA",
        format: "landscape",
        counterpart: "T3_PIZARRA",
        manifest: include_str!("../../../templates/T1_PIZARRA/manifest.json"),
    },
    TemplateEntry {
        id: "T1_AMBIENTE",
        format: "landscape",
        counterpart: "T3_AMBIENTE",
        manifest: include_str!("../../../templates/T1_AMBIENTE/manifest.json"),
    },
    TemplateEntry {
        id: "T1_POLAROID",
        format: "landscape",
        counterpart: "T3_POLAROID",
        manifest: include_str!("../../../templates/T1_POLAROID/manifest.json"),
    },
    TemplateEntry {
        id: "T2",
        format: "landscape",
        counterpart: "T3_CARTEL",
        manifest: include_str!("../../../templates/T2/manifest.json"),
    },
    TemplateEntry {
        id: "T5_SPLIT",
        format: "landscape",
        counterpart: "T3_SPLIT",
        manifest: include_str!("../../../templates/T5_SPLIT/manifest.json"),
    },
    TemplateEntry {
        id: "T6_ASIMETRICA",
        format: "landscape",
        counterpart: "T3_ASIMETRICA",
        manifest: include_str!("../../../templates/T6_ASIMETRICA/manifest.json"),
    },
    TemplateEntry {
        id: "T7_EDITORIAL",
        format: "landscape",
        counterpart: "T3_EDITORIAL",
        manifest: include_str!("../../../templates/T7_EDITORIAL/manifest.json"),
    },
    // --- 9:16 (vertical) -----------------------------------------------------
    TemplateEntry {
        id: "T3",
        format: "vertical",
        counterpart: "T1",
        manifest: include_str!("../../../templates/T3/manifest.json"),
    },
    TemplateEntry {
        id: "T3_PIZARRA",
        format: "vertical",
        counterpart: "T1_PIZARRA",
        manifest: include_str!("../../../templates/T3_PIZARRA/manifest.json"),
    },
    TemplateEntry {
        id: "T3_AMBIENTE",
        format: "vertical",
        counterpart: "T1_AMBIENTE",
        manifest: include_str!("../../../templates/T3_AMBIENTE/manifest.json"),
    },
    TemplateEntry {
        id: "T3_POLAROID",
        format: "vertical",
        counterpart: "T1_POLAROID",
        manifest: include_str!("../../../templates/T3_POLAROID/manifest.json"),
    },
    TemplateEntry {
        id: "T3_CARTEL",
        format: "vertical",
        counterpart: "T2",
        manifest: include_str!("../../../templates/T3_CARTEL/manifest.json"),
    },
    TemplateEntry {
        id: "T3_SPLIT",
        format: "vertical",
        counterpart: "T5_SPLIT",
        manifest: include_str!("../../../templates/T3_SPLIT/manifest.json"),
    },
    TemplateEntry {
        id: "T3_ASIMETRICA",
        format: "vertical",
        counterpart: "T6_ASIMETRICA",
        manifest: include_str!("../../../templates/T3_ASIMETRICA/manifest.json"),
    },
    TemplateEntry {
        id: "T3_EDITORIAL",
        format: "vertical",
        counterpart: "T7_EDITORIAL",
        manifest: include_str!("../../../templates/T3_EDITORIAL/manifest.json"),
    },
];

/// Descripción resumida de una plantilla para la interfaz.
#[derive(Debug, Clone, Serialize)]
pub struct TemplateOption {
    pub id: String,
    pub name: String,
    pub format: String,
    pub has_ficha: bool,
    pub has_artwork: bool,
    pub counterpart: String,
}

/// Lista todas las plantillas embebidas con sus metadatos de interfaz.
pub fn template_catalog() -> Vec<TemplateOption> {
    CATALOG
        .iter()
        .filter_map(|entry| {
            let t: Template = serde_json::from_str(entry.manifest).ok()?;
            Some(TemplateOption {
                id: t.id.clone(),
                name: t.name.clone(),
                format: entry.format.to_string(),
                has_ficha: t.region("ficha").is_some(),
                has_artwork: t.region("artwork").is_some(),
                counterpart: entry.counterpart.to_string(),
            })
        })
        .collect()
}

/// Carga el manifiesto embebido de la plantilla indicada.
pub fn embedded_template(id: &str) -> Result<Template, RenderError> {
    let entry = CATALOG
        .iter()
        .find(|e| e.id == id)
        .ok_or_else(|| RenderError::InvalidTemplate(format!("plantilla desconocida: {id}")))?;
    serde_json::from_str(entry.manifest)
        .map_err(|e| RenderError::InvalidTemplate(format!("{id}: {e}")))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::Skin;

    #[test]
    fn todas_las_plantillas_del_catalogo_son_validas_y_tienen_piel() {
        let catalog = template_catalog();
        assert_eq!(catalog.len(), 16);

        let mut ids = HashSet::new();
        for item in &catalog {
            assert!(ids.insert(item.id.clone()), "id duplicado: {}", item.id);
            let template = embedded_template(&item.id).expect("el manifiesto debe parsear");
            template.validate().expect("el manifiesto debe ser válido");

            // Verifica que cada plantilla tenga su contraparte en el otro formato.
            let pair = embedded_template(&item.counterpart).expect("debe existir contraparte");
            assert_ne!(
                pair.format.width >= pair.format.height,
                template.format.width >= template.format.height
            );

            // Verifica que la piel carga y tiene board válido.
            let skin = Skin::embedded_for(&template.id);
            assert!(!skin.board_svg.is_empty());
        }
    }
}
