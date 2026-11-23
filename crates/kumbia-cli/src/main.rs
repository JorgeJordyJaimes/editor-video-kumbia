//! Consola del motor.
//!
//! Sirve para tres cosas, en este orden: **probar sin UI**, **medir** y
//! **automatizar**. Si algo solo se puede hacer desde la ventana, es que la
//! arquitectura tiene una dependencia de más.
//!
//! Estado actual: esqueleto. Los comandos se implementan junto con los pasos del
//! plan (`docs/plan-implementacion.md`).

use std::process::ExitCode;

const HELP: &str = "\
kumbia — motor de video de Kumbia Studio

USO:
    kumbia <comando> [opciones]

COMANDOS:
    info <proyecto.json>     Valida el proyecto y muestra el plan de render
    check <archivo.lrc>      Valida la letra y muestra la estructura de estrofas
    version                  Muestra versiones de esquema
    help                     Muestra esta ayuda

El comando `render` llega con el paso 2 del plan.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first().map(String::as_str) else {
        print!("{HELP}");
        return ExitCode::SUCCESS;
    };

    match command {
        "help" | "-h" | "--help" => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        "version" | "-V" | "--version" => {
            println!("kumbia {}", env!("CARGO_PKG_VERSION"));
            println!("esquema de proyecto: {}", kumbia_core::PROJECT_SCHEMA);
            println!("esquema de plantilla: {}", kumbia_core::TEMPLATE_SCHEMA);
            ExitCode::SUCCESS
        }
        "info" => {
            let Some(path) = args.get(1) else {
                eprintln!("error: falta la ruta del proyecto");
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(path) {
                Ok(raw) => match serde_json::from_str::<kumbia_core::Project>(&raw) {
                    Ok(project) => match kumbia_render::RenderPlan::from_project(&project) {
                        Ok(plan) => {
                            println!("plantilla: {}", plan.template_id);
                            println!("duración:  {} ms", plan.duration_ms);
                            println!(
                                "salida:    {}×{} @ {} fps",
                                plan.spec.width, plan.spec.height, plan.spec.fps
                            );
                            println!("fotogramas: {}", plan.frame_count);
                            ExitCode::SUCCESS
                        }
                        Err(e) => {
                            eprintln!("error: {e}");
                            ExitCode::FAILURE
                        }
                    },
                    Err(e) => {
                        eprintln!("error: el proyecto no se pudo leer: {e}");
                        ExitCode::FAILURE
                    }
                },
                Err(e) => {
                    eprintln!("error: no se pudo abrir {path}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "check" => {
            eprintln!("error: `check` llega con el paso 1 del plan");
            ExitCode::FAILURE
        }
        other => {
            eprintln!("error: comando desconocido «{other}»");
            print!("{HELP}");
            ExitCode::from(2)
        }
    }
}
