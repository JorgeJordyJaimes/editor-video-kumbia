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
        --template <ruta>    Manifiesto de plantilla (por defecto templates/T1_POLAROID/manifest.json)
        --font <id>          Tipografía para la letra (por defecto: la de la plantilla)
        --out <ruta>         Archivo de salida (por defecto out/preview.png)
    check <archivo.lrc>      Valida un LRC suelto e informa si la ida y vuelta es exacta
    lint <audio|.lrc>        Revisa el largo de las líneas y sugiere cortes
        --max <n>            Caracteres máximos por línea (por defecto 26)
    render <audio> [opciones] Compone un clip de video desde el audio y su letra
        --from <seg>         Segundo del tema donde empieza el clip (por defecto 0)
        --seconds <n>        Duración del clip en segundos (por defecto 10)
        --width <px>         Ancho de salida (por defecto: el formato de la plantilla)
        --height <px>        Alto de salida (por defecto: el formato de la plantilla)
        --fps <n>            Fotogramas por segundo (por defecto 30)
        --out <ruta>         Archivo de salida (por defecto out/render.mp4)
        --template <ruta>    Manifiesto de plantilla (por defecto templates/T1_POLAROID/manifest.json)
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

/// Parsea el valor de una opción numérica, o explica qué llegó.
///
/// Antes, un `--from 2O` (o en vez de cero) caía en `unwrap_or(0)` y el clip
/// salía desde el principio **con éxito**: minutos de proceso y una
/// automatización equivocada sin síntoma alguno.
fn parse_num<T: std::str::FromStr>(flag: &str, raw: Option<&String>) -> Result<T, ExitCode> {
    let Some(raw) = raw else {
        eprintln!("error: {flag} necesita un valor");
        return Err(ExitCode::from(2));
    };
    match raw.parse() {
        Ok(v) => Ok(v),
        Err(_) => {
            eprintln!("error: {flag} espera un número y llegó «{raw}»");
            Err(ExitCode::FAILURE)
        }
    }
}

/// Parsea el valor de texto de una opción, exigiendo que esté.
fn parse_str(flag: &str, raw: Option<&String>) -> Result<String, ExitCode> {
    let Some(raw) = raw else {
        eprintln!("error: {flag} necesita un valor");
        return Err(ExitCode::from(2));
    };
    Ok(raw.clone())
}

/// Devuelve el valor o corta la ejecución con el código de error.
///
/// `?` no sirve con `ExitCode` (no implementa `FromResidual`), y esto es lo
/// que hay que escribir en cada flag en su lugar.
macro_rules! exit_on_err {
    ($expr:expr) => {
        match $expr {
            Ok(v) => v,
            Err(code) => return code,
        }
    };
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
                max = exit_on_err!(parse_num("--max", args.get(i + 1)));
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
///
/// Resuelve ficha, portada, estilo, paleta y tipografía por el mismo camino
/// que `render` (`manifest_look`): si el preview decidiera por su cuenta,
/// mostraría una cosa y el video saldría con otra.
fn cmd_preview(args: &[String]) -> ExitCode {
    let Some(audio) = args.first() else {
        eprintln!("error: falta la ruta del audio");
        return ExitCode::from(2);
    };
    let mut t_ms = 0i64;
    let mut width = 800u32;
    let mut template_path = std::path::PathBuf::from("templates/T1_POLAROID/manifest.json");
    let mut font_id: Option<String> = None;
    let mut out = std::path::PathBuf::from("out/preview.png");
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--t" => {
                let secs: f64 = exit_on_err!(parse_num("--t", args.get(i + 1)));
                t_ms = (secs * 1000.0) as i64;
                i += 2;
            }
            "--width" => {
                width = exit_on_err!(parse_num("--width", args.get(i + 1)));
                i += 2;
            }
            "--template" => {
                template_path = std::path::PathBuf::from(exit_on_err!(parse_str(
                    "--template",
                    args.get(i + 1)
                )));
                i += 2;
            }
            "--font" => {
                font_id = Some(exit_on_err!(parse_str("--font", args.get(i + 1))));
                i += 2;
            }
            "--out" => {
                out = std::path::PathBuf::from(exit_on_err!(parse_str("--out", args.get(i + 1))));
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
    let raw = match std::fs::read_to_string(&template_path) {
        Ok(raw) => raw,
        Err(e) => {
            eprintln!(
                "error: no se pudo abrir la plantilla {}: {e}",
                template_path.display()
            );
            return ExitCode::FAILURE;
        }
    };
    let mut template: kumbia_core::Template = match serde_json::from_str(&raw) {
        Ok(t) => t,
        Err(e) => {
            eprintln!(
                "error: la plantilla {} no se pudo leer: {e}",
                template_path.display()
            );
            return ExitCode::FAILURE;
        }
    };
    // La posición del logo que el usuario fijó a mano en la ventana se aplica
    // también aquí: si no, el mismo proyecto producía dos videos distintos
    // según la puerta de exportación.
    kumbia_render::overrides::apply(&mut template);

    eprintln!("[4] construyendo renderer");
    let skin = match kumbia_render::Skin::load(&template, &template_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let look = kumbia_render::manifest_look(&template);
    // `--font` explícito pisa la resolución del manifiesto: sirve para probar
    // tipografías sin editar el manifiesto.
    let lyric_font = match font_id.as_deref() {
        Some(id) => kumbia_render::resolve_lyric_font(Some(id)),
        None => look.lyric_font,
    };
    let height =
        (width as u64 * template.format.height as u64 / template.format.width as u64) as u32;
    let spec = kumbia_core::RenderSpec {
        width,
        height: height.max(1),
        fps: 30,
        crf: kumbia_core::EXPORT_CRF,
    };
    let mut renderer = match kumbia_render::Renderer::new(
        skin.fonts_for_roles(&[
            &lyric_font,
            &look.title_font,
            &look.meta_font,
            &look.ui_font,
        ]),
        spec,
        &template,
        &doc,
        info.duration_ms,
        &skin,
    ) {
        Ok(r) => r
            .with_bpm(info.bpm)
            .with_lyric_font(lyric_font)
            .with_cinematic_fonts(look.title_font, look.meta_font, look.ui_font),
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let meta = info.meta();
    renderer = renderer
        .with_options(look.ficha, look.breathe)
        .with_look(look.look)
        .with_wipe(look.wipe)
        .with_artwork_fit(look.artwork_fit)
        .with_artwork_framing(
            look.artwork_focus_x,
            look.artwork_focus_y,
            look.artwork_zoom,
        )
        .with_gradient(look.gradient.clone())
        .with_editorial(look.editorial.clone())
        .with_editorial_logo(None)
        .with_lyric_layout(look.lyric_layout.clone())
        .with_meta_offset(look.meta_offset_x, look.meta_offset_y)
        .with_meta_overrides(look.meta_overrides.clone())
        .with_media(&meta, info.artwork.as_deref(), info.artwork.as_deref())
        .with_end_screen(
            look.end_screen.clone(),
            (info.duration_ms - look.end_screen.duration_ms).max(0),
        );

    eprintln!("[5] analizando onda");
    match kumbia_render::waveform::analyze(std::path::Path::new(audio), 220) {
        Ok(peaks) => renderer = renderer.with_waveform(peaks),
        Err(_) => eprintln!("aviso: no se pudo analizar el audio; la barra sale sin onda"),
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

    // Las degradaciones se reportan: un fotograma de diagnóstico que se calla
    // una capa perdida no sirve para diagnosticar.
    for warning in renderer.take_warnings() {
        eprintln!("aviso: {warning}");
    }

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
    let mut template_path = std::path::PathBuf::from("templates/T1_POLAROID/manifest.json");

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--from" => {
                from_s = exit_on_err!(parse_num("--from", args.get(i + 1)));
                i += 2;
            }
            "--seconds" => {
                seconds = exit_on_err!(parse_num("--seconds", args.get(i + 1)));
                i += 2;
            }
            "--width" => {
                width = Some(exit_on_err!(parse_num("--width", args.get(i + 1))));
                i += 2;
            }
            "--height" => {
                height = Some(exit_on_err!(parse_num("--height", args.get(i + 1))));
                i += 2;
            }
            "--fps" => {
                fps = exit_on_err!(parse_num("--fps", args.get(i + 1)));
                i += 2;
            }
            "--out" => {
                out = std::path::PathBuf::from(exit_on_err!(parse_str("--out", args.get(i + 1))));
                i += 2;
            }
            "--template" => {
                template_path = std::path::PathBuf::from(exit_on_err!(parse_str(
                    "--template",
                    args.get(i + 1)
                )));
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
    let mut template: kumbia_core::Template = match serde_json::from_str(&raw_template) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: la plantilla no se pudo leer: {e}");
            return ExitCode::FAILURE;
        }
    };
    // La posición del logo que el usuario fijó a mano en la ventana se aplica
    // también aquí: si no, el mismo proyecto producía dos videos distintos
    // según la puerta de exportación.
    kumbia_render::overrides::apply(&mut template);
    let skin = match kumbia_render::Skin::load(&template, &template_path) {
        Ok(skin) => skin,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    // «Parámetros cerrados»: la plantilla declara qué tasas soporta y la CLI
    // respeta el contrato en vez de renderizar cualquier número sin queja.
    if !template.format.fps.contains(&fps) {
        eprintln!(
            "error: la plantilla {} no soporta {fps} fps (declara {:?})",
            template.id, template.format.fps
        );
        return ExitCode::FAILURE;
    }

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
            crf: kumbia_core::EXPORT_CRF,
        },
        audio_duration_ms: info.duration_ms,
        from_ms,
        to_ms: from_ms + (seconds * 1000.0) as i64,
        bpm: info.bpm,
        meta: &meta,
        artwork: info.artwork.as_deref(),
        badge: info.artwork.as_deref(),
        logo: None,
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
            // Las degradaciones (capas perdidas, onda sin analizar) se
            // reportan: un video «exitoso» pero incompleto, en silencio, es
            // peor que un error.
            for warning in &stats.warnings {
                eprintln!("aviso: {warning}");
            }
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
