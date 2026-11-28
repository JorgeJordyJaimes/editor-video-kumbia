//! Consola del motor.
//!
//! Sirve para tres cosas, en este orden: **probar sin UI**, **medir** y
//! **automatizar**. Si algo solo se puede hacer desde la ventana, es que la
//! arquitectura tiene una dependencia de más.

use std::process::ExitCode;

use kumbia_core::{lrc, CueKind, LyricDoc};
use kumbia_tags::LyricsStore;

const HELP: &str = "\
kumbia — motor de video de Editor de Video Kumbia

USO:
    kumbia <comando> [opciones]

COMANDOS:
    info <proyecto.json>     Valida el proyecto y muestra el plan de render
    lyrics <audio>           Lee la letra del tag del audio y verifica la ida y vuelta
    preview <audio> [opciones] Compone un fotograma y lo guarda en PNG
        --t <seg>            Segundo del tema a componer (por defecto 0)
        --width <px>         Ancho de salida (por defecto 800; alto según plantilla)
        --template <ruta>    Manifiesto de plantilla (por defecto templates/T1/manifest.json)
        --font <id>          Tipografía para la letra (por defecto lilita_one)
        --out <ruta>         Archivo de salida (por defecto out/preview.png)
    check <archivo.lrc>      Valida un LRC suelto e informa si la ida y vuelta es exacta
    lint <audio|.lrc>        Revisa el largo de las líneas y sugiere cortes
        --max <n>            Caracteres máximos por línea (por defecto 26)
    render <audio> [opciones] Compone un clip de video desde el audio y su letra
        --from <seg>         Segundo del tema donde empieza el clip (por defecto 0)
        --seconds <n>        Duración del clip en segundos (por defecto 10)
        --width <px>         Ancho de salida (por defecto 1920)
        --height <px>        Alto de salida (por defecto 1080)
        --fps <n>            Fotogramas por segundo (por defecto 30)
        --out <ruta>         Archivo de salida (por defecto out/render.mp4)
        --template <ruta>    Manifiesto de plantilla (por defecto templates/T1/manifest.json)
    version                  Muestra versiones de esquema
    help                     Muestra esta ayuda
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
        "render" => cmd_render(&args[1..]),
        "preview" => cmd_preview(&args[1..]),
        "lint" => cmd_lint(&args[1..]),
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
    if let Err(code) = existing(path) {
        return code;
    }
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

/// Revisa el largo de las líneas y propone cortes.
///
/// Es la herramienta para escribir mejor la letra **antes** de exportar: el
/// motor ajusta el tamaño solo, pero una línea de 40 caracteres se ve como un
/// subtítulo de noticiero.
fn cmd_lint(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("error: falta la ruta del audio o del .lrc");
        return ExitCode::from(2);
    };

    let mut max = 26usize;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--max" => {
                max = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(26);
                i += 2;
            }
            other => {
                eprintln!("error: opción desconocida «{other}»");
                return ExitCode::from(2);
            }
        }
    }

    let resolved = match existing(path) {
        Ok(p) => p,
        Err(code) => return code,
    };
    let path = &resolved.display().to_string();

    let (text, label) = if path.to_ascii_lowercase().ends_with(".lrc") {
        match std::fs::read_to_string(path) {
            Ok(text) => (text, path.clone()),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        match kumbia_tags::FileStore.read(std::path::Path::new(path)) {
            Ok(info) => match info.lrc {
                Some(text) => (text, info.title.unwrap_or_else(|| path.clone())),
                None => {
                    eprintln!("error: el audio no tiene letra en el tag");
                    return ExitCode::FAILURE;
                }
            },
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
        }
    };

    let doc = lrc::parse(&text);
    let cues: Vec<&kumbia_core::Cue> = doc.stanzas.iter().flatten().collect();
    let long: Vec<(usize, &&kumbia_core::Cue)> = cues
        .iter()
        .enumerate()
        .filter(|(_, cue)| cue.text.chars().count() > max)
        .collect();

    println!("{label} — {} versos, límite {max} caracteres\n", cues.len());

    for (index, cue) in &long {
        let len = cue.text.chars().count();
        println!("  {:>3}  {:>3}  {}", index + 1, len, cue.text);
        if let Some((a, b)) = kumbia_core::lyrics::split_line(&cue.text) {
            println!("            → {a}");
            println!("              {b}");
        } else {
            println!("            → demasiado corta para partirse");
        }
    }

    if long.is_empty() {
        println!("Todas las líneas entran en {max} caracteres.");
    } else {
        let pct = (long.len() as f64 / cues.len() as f64 * 100.0).round() as i64;
        println!(
            "\n{} de {} líneas pasan el límite ({pct} %).",
            long.len(),
            cues.len()
        );
        println!("Un corte en dos renglones se ve mejor que una línea encogida.");
    }

    ExitCode::SUCCESS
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

/// Diagnóstico: compone un solo fotograma con la plantilla pedida y lo escribe como PNG.
fn cmd_preview(args: &[String]) -> ExitCode {
    let Some(audio) = args.first() else {
        eprintln!("error: falta la ruta del audio");
        return ExitCode::from(2);
    };
    let mut t_ms = 0i64;
    let mut width = 800u32;
    let mut template_path = std::path::PathBuf::from("templates/T1/manifest.json");
    let mut font_id = String::from("lilita_one");
    let mut out = std::path::PathBuf::from("out/preview.png");
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--t" => {
                t_ms = args
                    .get(i + 1)
                    .and_then(|v| v.parse::<f64>().ok())
                    .map(|s| (s * 1000.0) as i64)
                    .unwrap_or(0);
                i += 2;
            }
            "--width" => {
                width = args
                    .get(i + 1)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(width);
                i += 2;
            }
            "--template" => {
                template_path = args.get(i + 1).map(Into::into).unwrap_or(template_path);
                i += 2;
            }
            "--font" => {
                font_id = args.get(i + 1).cloned().unwrap_or(font_id);
                i += 2;
            }
            "--out" => {
                out = args.get(i + 1).map(Into::into).unwrap_or(out);
                i += 2;
            }
            other => {
                eprintln!("error: opción desconocida «{other}»");
                return ExitCode::from(2);
            }
        }
    }

    if let Err(code) = existing(audio) {
        return code;
    }
    eprintln!("[1] leyendo tag");
    let info = match kumbia_tags::FileStore.read(std::path::Path::new(audio)) {
        Ok(info) => info,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(text) = info.lrc.clone() else {
        eprintln!("error: sin letra");
        return ExitCode::FAILURE;
    };

    eprintln!("[2] parseando letra");
    let doc = lrc::parse(&text);

    eprintln!("[3] plantilla");
    let template: kumbia_core::Template = match std::fs::read_to_string(&template_path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
    {
        Some(t) => t,
        None => {
            eprintln!("error: no se pudo leer la plantilla");
            return ExitCode::FAILURE;
        }
    };

    eprintln!("[4] construyendo renderer");
    let skin = match kumbia_render::Skin::load(&template, &template_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let lyric_font = kumbia_render::resolve_lyric_font(Some(&font_id));
    let height =
        (width as u64 * template.format.height as u64 / template.format.width as u64) as u32;
    let spec = kumbia_core::RenderSpec {
        width,
        height: height.max(1),
        fps: 30,
        crf: 20,
    };
    let mut renderer = match kumbia_render::Renderer::new(
        skin.fonts_for(&lyric_font),
        spec,
        &template,
        &doc,
        info.duration_ms,
        &skin,
    ) {
        Ok(r) => r.with_bpm(info.bpm).with_lyric_font(lyric_font),
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let meta = info.meta();
    renderer = renderer
        .with_options(kumbia_render::FichaLevel::Full, true)
        .with_media(&meta, info.artwork.as_deref());

    eprintln!("[5] analizando onda");
    if let Ok(peaks) = kumbia_render::waveform::analyze(std::path::Path::new(audio), 220) {
        renderer = renderer.with_waveform(peaks);
    }

    eprintln!("[6] componiendo t={t_ms}");
    let raster = renderer.compose(t_ms);

    eprintln!("[7] codificando png");
    let png = match raster.pixmap.encode_png() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    eprintln!("[8] escribiendo {} ({} bytes)", out.display(), png.len());
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Err(e) = std::fs::write(&out, png) {
        eprintln!("error: {e}");
        return ExitCode::FAILURE;
    }
    eprintln!("[9] listo");
    ExitCode::SUCCESS
}

/// Comprueba que la ruta exista y, si no, explica dónde se buscó.
///
/// Un `error: no se pudo leer` sin la ruta resuelta obliga a adivinar desde qué
/// carpeta se ejecutó el comando. Esto lo dice de una vez.
fn existing(path: &str) -> Result<std::path::PathBuf, ExitCode> {
    let given = std::path::Path::new(path);
    if given.exists() {
        return Ok(given.to_path_buf());
    }

    let cwd = std::env::current_dir().unwrap_or_default();
    let absolute = cwd.join(given);
    eprintln!("error: no existe el archivo");
    eprintln!("       buscado en: {}", absolute.display());
    eprintln!("       carpeta actual: {}", cwd.display());

    if let Some(parent) = absolute.parent() {
        if parent.is_dir() {
            let mut found: Vec<String> = std::fs::read_dir(parent)
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|e| {
                    let p = e.path();
                    let ext = p.extension()?.to_string_lossy().to_lowercase();
                    if !matches!(ext.as_str(), "mp3" | "flac" | "m4a" | "wav") {
                        return None;
                    }
                    Some(p.file_name()?.to_string_lossy().to_string())
                })
                .collect();
            found.sort();
            if !found.is_empty() {
                eprintln!("       audios en esa carpeta:");
                for name in found.iter().take(8) {
                    eprintln!("         · {name}");
                }
            }
        }
    }

    eprintln!("pista: la ruta es relativa a la carpeta donde estás. Si el proyecto");
    eprintln!("       está en otro sitio, entra primero con: cd <carpeta del proyecto>");
    Err(ExitCode::FAILURE)
}

fn cmd_render(args: &[String]) -> ExitCode {
    let Some(audio) = args.first() else {
        eprintln!("error: falta la ruta del audio");
        return ExitCode::from(2);
    };
    if let Err(code) = existing(audio) {
        return code;
    }

    let mut from_s = 0.0f64;
    let mut seconds = 10.0f64;
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut fps = 30u32;
    let mut out = std::path::PathBuf::from("out/render.mp4");
    let mut template_path = std::path::PathBuf::from("templates/T1/manifest.json");

    let mut i = 1;
    while i < args.len() {
        let need = |i: usize| -> Option<&String> { args.get(i + 1) };
        match args[i].as_str() {
            "--from" => {
                from_s = need(i).and_then(|v| v.parse().ok()).unwrap_or(0.0);
                i += 2;
            }
            "--seconds" => {
                seconds = need(i).and_then(|v| v.parse().ok()).unwrap_or(10.0);
                i += 2;
            }
            "--width" => {
                width = need(i).and_then(|v| v.parse().ok());
                i += 2;
            }
            "--height" => {
                height = need(i).and_then(|v| v.parse().ok());
                i += 2;
            }
            "--fps" => {
                fps = need(i).and_then(|v| v.parse().ok()).unwrap_or(30);
                i += 2;
            }
            "--out" => {
                out = need(i).map(Into::into).unwrap_or(out);
                i += 2;
            }
            "--template" => {
                template_path = need(i).map(Into::into).unwrap_or(template_path);
                i += 2;
            }
            other => {
                eprintln!("error: opción desconocida «{other}»");
                return ExitCode::from(2);
            }
        }
    }

    let info = match kumbia_tags::FileStore.read(std::path::Path::new(audio)) {
        Ok(info) => info,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(lrc) = info.lrc.clone() else {
        eprintln!("error: el audio no tiene letra en el tag");
        return ExitCode::FAILURE;
    };
    let doc = lrc::parse(&lrc);

    let raw_template = match std::fs::read_to_string(&template_path) {
        Ok(raw) => raw,
        Err(e) => {
            eprintln!("error: no se pudo abrir la plantilla: {e}");
            return ExitCode::FAILURE;
        }
    };
    let template: kumbia_core::Template = match serde_json::from_str(&raw_template) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: la plantilla no se pudo leer: {e}");
            return ExitCode::FAILURE;
        }
    };
    let skin = match kumbia_render::Skin::load(&template, &template_path) {
        Ok(skin) => skin,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let from_ms = (from_s * 1000.0) as i64;
    let meta = info.meta();
    let job = kumbia_render::RenderJob {
        audio: std::path::Path::new(audio),
        lyrics: &doc,
        template: &template,
        spec: kumbia_core::RenderSpec {
            // Si no se piden medidas, manda el formato de la plantilla: una
            // vertical renderizada a 16:9 sale deformada.
            width: width.unwrap_or(template.format.width),
            height: height.unwrap_or(template.format.height).max(1),
            fps,
            crf: 20,
        },
        audio_duration_ms: info.duration_ms,
        from_ms,
        to_ms: from_ms + (seconds * 1000.0) as i64,
        bpm: info.bpm,
        meta: &meta,
        artwork: info.artwork.as_deref(),
        skin: &skin,
        cancel: None,
        progress: None,
        out: &out,
    };

    println!(
        "renderizando {} s desde {:.2} s · {} versos · plantilla {}",
        seconds,
        from_s,
        doc.len(),
        template.id
    );

    match kumbia_render::render(&job) {
        Ok(stats) => {
            println!(
                "listo: {} fotogramas en {:.1} s ({:.1} fps)",
                stats.frames,
                stats.elapsed_s,
                stats.fps()
            );
            println!("salida: {}", out.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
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
