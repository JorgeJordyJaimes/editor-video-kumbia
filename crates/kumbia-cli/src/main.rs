//! Consola del motor.
//!
//! Sirve para tres cosas, en este orden: **probar sin UI**, **medir** y
//! **automatizar**. Si algo solo se puede hacer desde la ventana, es que la
//! arquitectura tiene una dependencia de más.

use std::process::ExitCode;

use kumbia_core::{lrc, CueKind, LyricDoc};
use kumbia_tags::LyricsStore;

const HELP: &str = "\
kumbia — motor de video de Kumbia Studio

USO:
    kumbia <comando> [opciones]

COMANDOS:
    info <proyecto.json>     Valida el proyecto y muestra el plan de render
    lyrics <audio>           Lee la letra del tag del audio y verifica la ida y vuelta
    check <archivo.lrc>      Valida un LRC suelto e informa si la ida y vuelta es exacta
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
        "info" => cmd_info(args.get(1).map(String::as_str)),
        "lyrics" => cmd_lyrics(args.get(1).map(String::as_str)),
        "check" => cmd_check(args.get(1).map(String::as_str)),
        other => {
            eprintln!("error: comando desconocido «{other}»");
            print!("{HELP}");
            ExitCode::from(2)
        }
    }
}

fn cmd_info(path: Option<&str>) -> ExitCode {
    let Some(path) = path else {
        eprintln!("error: falta la ruta del proyecto");
        return ExitCode::from(2);
    };
    let raw = match std::fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) => {
            eprintln!("error: no se pudo abrir {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let project: kumbia_core::Project = match serde_json::from_str(&raw) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: el proyecto no se pudo leer: {e}");
            return ExitCode::FAILURE;
        }
    };
    match kumbia_render::RenderPlan::from_project(&project) {
        Ok(plan) => {
            println!("plantilla:  {}", plan.template_id);
            println!("duración:   {} ms", plan.duration_ms);
            println!(
                "salida:     {}×{} @ {} fps",
                plan.spec.width, plan.spec.height, plan.spec.fps
            );
            println!("fotogramas: {}", plan.frame_count);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_lyrics(path: Option<&str>) -> ExitCode {
    let Some(path) = path else {
        eprintln!("error: falta la ruta del archivo de audio");
        return ExitCode::from(2);
    };
    let file = std::path::Path::new(path);

    let info = match kumbia_tags::FileStore.read(file) {
        Ok(info) => info,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    println!("contenedor:   {}", info.container.label());
    println!("duración:     {:.2} s", info.duration_ms as f64 / 1000.0);
    if let Some(title) = &info.title {
        println!("título:       {title}");
    }
    if let Some(artist) = &info.artist {
        println!("artista:      {artist}");
    }

    let Some(lrc) = info.lrc else {
        eprintln!("error: el archivo no tiene letra en el tag");
        return ExitCode::FAILURE;
    };

    let doc = lrc::parse(&lrc);
    report(&doc);

    let rewritten = lrc::apply_timestamps(&lrc, &doc);
    if rewritten == lrc {
        println!("ida y vuelta: EXACTA ({} bytes)", lrc.len());
        ExitCode::SUCCESS
    } else {
        println!("ida y vuelta: DIFIERE");
        report_first_difference(&lrc, &rewritten);
        ExitCode::FAILURE
    }
}

fn cmd_check(path: Option<&str>) -> ExitCode {
    let Some(path) = path else {
        eprintln!("error: falta la ruta del archivo .lrc");
        return ExitCode::from(2);
    };
    let raw = match std::fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) => {
            eprintln!("error: no se pudo abrir {path}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let doc = lrc::parse(&raw);
    report(&doc);

    let rewritten = lrc::apply_timestamps(&raw, &doc);
    if rewritten == raw {
        println!("ida y vuelta: EXACTA ({} bytes)", raw.len());
        ExitCode::SUCCESS
    } else {
        println!("ida y vuelta: DIFIERE");
        report_first_difference(&raw, &rewritten);
        ExitCode::FAILURE
    }
}

fn report(doc: &LyricDoc) {
    let cues: Vec<_> = doc.stanzas.iter().flatten().collect();
    let synced = cues.iter().filter(|c| c.is_synced()).count();
    let instrumental = cues
        .iter()
        .filter(|c| c.kind == CueKind::Instrumental)
        .count();
    let last = cues.iter().filter_map(|c| c.start_ms).max().unwrap_or(0);

    println!("estrofas:     {}", doc.stanzas.len());
    println!(
        "versos:       {} ({} con tiempo, {} sin tiempo)",
        cues.len(),
        synced,
        cues.len() - synced
    );
    println!("instrumentales: {instrumental}");
    println!("último tiempo: {:.2} s", last as f64 / 1000.0);
}

fn report_first_difference(original: &str, rewritten: &str) {
    for (i, (a, b)) in original.lines().zip(rewritten.lines()).enumerate() {
        if a != b {
            println!("  línea {}:", i + 1);
            println!("    original:  {a:?}");
            println!("    reescrito: {b:?}");
            return;
        }
    }
    println!(
        "  difieren en longitud: {} → {} bytes",
        original.len(),
        rewritten.len()
    );
}
