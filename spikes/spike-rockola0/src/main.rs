//! Spike de la etapa 0 de la rockola — ¿cuánto cuesta un render largo real y
//! funciona el cambio de foto por timestamp con fundido cruzado?
//!
//! No forma parte del producto. Reutiliza las APIs públicas del motor
//! (`renderer_from_look`, `Renderer::compose`) igual que el pipeline, pero con
//! dos renderers precargados (foto A / foto B) y un bucle propio que los cruza
//! en la ventana de fundido. Genera él mismo sus entradas (maestro de silencio
//! de la duración pedida, dos fotos sólidas, letra sintética de ~900 cues) en
//! `%TEMP%\spike-rockola0`, así no toca `fixtures/` ni medios del usuario.
//!
//! Uso:
//!   spike-rockola0 [--seconds 2700] [--template T1_PIZARRA]
//!                  [--fade-ms 600] [--boundary-ms 744000]
//!
//! Primero un humo corto (`--seconds 20`) y después el completo (defecto).

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use kumbia_core::{lrc, Meta, RenderSpec};
use kumbia_render::{embedded_template, ffmpeg_binary, manifest_look, renderer_from_look, Skin};

const W: u32 = 1920;
const H: u32 = 1080;
const FPS: u32 = 30;
const SEGMENT_MS: i64 = 180_000;
const CUE_STEP_MS: i64 = 3_000;

fn arg_value(name: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == name {
            return args.next();
        }
    }
    None
}

fn run_checked(program: &Path, args: &[String], what: &str) -> Result<(), String> {
    let out = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("{what}: no se pudo ejecutar {}: {e}", program.display()))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{what} falló: {}",
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

fn fmt_ts(ms: i64) -> String {
    let mm = ms / 60_000;
    let ss = (ms % 60_000) / 1_000;
    let cs = (ms % 1_000) / 10;
    format!("{mm:02}:{ss:02}.{cs:02}")
}

/// Letra sintética: segmentos de 3 min con un verso cada 3 s, fusionada en un
/// solo documento con tiempos absolutos, como haría el plan de la rockola.
fn synthetic_lyrics(duration_ms: i64) -> String {
    let mut text = String::new();
    let mut seg_start = 0;
    let mut seg_no = 1;
    while seg_start < duration_ms {
        let seg_end = (seg_start + SEGMENT_MS).min(duration_ms);
        let mut t = seg_start;
        let mut line_no = 1;
        while t < seg_end {
            text.push_str(&format!(
                "[{}] Tema {seg_no} — verso {line_no} de la prueba del spike\n",
                fmt_ts(t)
            ));
            t += CUE_STEP_MS;
            line_no += 1;
        }
        text.push('\n');
        seg_start = seg_end;
        seg_no += 1;
    }
    text
}

fn main() {
    if let Err(e) = real_main() {
        eprintln!("ERROR: {e}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<(), String> {
    let seconds: i64 = arg_value("--seconds")
        .and_then(|v| v.parse().ok())
        .unwrap_or(2_700);
    let template_id = arg_value("--template").unwrap_or_else(|| "T1_PIZARRA".into());
    let fade_ms: i64 = arg_value("--fade-ms")
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    let duration_ms = seconds * 1_000;
    let boundary_ms: i64 = arg_value("--boundary-ms")
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| 744_000.min(duration_ms / 2));
    let boundary_ms = boundary_ms.clamp(fade_ms + 1_000, duration_ms - fade_ms - 1_000);

    let work = std::env::temp_dir().join("spike-rockola0");
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let ffmpeg = ffmpeg_binary();
    println!("workdir={}", work.display());
    println!("ffmpeg={}", ffmpeg.display());

    // --- Entradas sintéticas (una sola vez por duración) -------------------
    let audio = work.join(format!("maestro-{seconds}s.mp3"));
    if !audio.exists() {
        run_checked(
            &ffmpeg,
            &[
                "-y".into(),
                "-hide_banner".into(),
                "-loglevel".into(),
                "error".into(),
                "-f".into(),
                "lavfi".into(),
                "-t".into(),
                seconds.to_string(),
                "-i".into(),
                "anullsrc=channel_layout=stereo:sample_rate=44100".into(),
                "-codec:a".into(),
                "libmp3lame".into(),
                "-b:a".into(),
                "64k".into(),
                "--".into(),
                audio.display().to_string(),
            ],
            "generar maestro",
        )?;
        println!(
            "maestro generado: {} ({} bytes)",
            audio.display(),
            std::fs::metadata(&audio).map(|m| m.len()).unwrap_or(0)
        );
    }
    let foto_a_path = work.join("foto-a.png");
    let foto_b_path = work.join("foto-b.png");
    for (path, color) in [(&foto_a_path, "0xC02828"), (&foto_b_path, "0x2860C0")] {
        run_checked(
            &ffmpeg,
            &[
                "-y".into(),
                "-hide_banner".into(),
                "-loglevel".into(),
                "error".into(),
                "-f".into(),
                "lavfi".into(),
                "-i".into(),
                format!("color=c={color}:s=900x900"),
                "-frames:v".into(),
                "1".into(),
                "--".into(),
                path.display().to_string(),
            ],
            "generar foto",
        )?;
    }
    let foto_a = std::fs::read(&foto_a_path).map_err(|e| e.to_string())?;
    let foto_b = std::fs::read(&foto_b_path).map_err(|e| e.to_string())?;

    // --- Letra fusionada -----------------------------------------------------
    let lrc_text = synthetic_lyrics(duration_ms);
    let lrc_path = work.join(format!("letra-{seconds}s.lrc"));
    std::fs::write(&lrc_path, &lrc_text).map_err(|e| e.to_string())?;
    let doc = lrc::parse(&lrc_text);
    let synced = doc
        .stanzas
        .iter()
        .flatten()
        .filter(|c| c.is_synced())
        .count();
    println!("cues_sincronizados={synced} (lrc={})", lrc_path.display());

    // --- Dos renderers: foto A (1974–1979) y foto B (1980–1985) -------------
    let template = embedded_template(&template_id).map_err(|e| e.to_string())?;
    let skin = Skin::embedded_for(&template_id);
    let look = manifest_look(&template);
    let spec = RenderSpec {
        width: W,
        height: H,
        fps: FPS,
        crf: 16,
    };
    let peaks: Vec<f32> = (0..220).map(|i| ((i * 37) % 10) as f32 / 10.0).collect();
    let meta_a = Meta {
        title: Some("1974–1979".into()),
        artist: Some("Cantante Spike".into()),
        album: Some("Rockola de prueba".into()),
        ..Meta::default()
    };
    let meta_b = Meta {
        title: Some("1980–1985".into()),
        ..meta_a.clone()
    };
    let prep = Instant::now();
    let mut ra = renderer_from_look(
        &skin,
        &spec,
        &template,
        &doc,
        duration_ms,
        &meta_a,
        None,
        &look,
        Some(&foto_a),
        None,
        None,
        &peaks,
        duration_ms,
    )
    .map_err(|e| e.to_string())?;
    let mut rb = renderer_from_look(
        &skin,
        &spec,
        &template,
        &doc,
        duration_ms,
        &meta_b,
        None,
        &look,
        Some(&foto_b),
        None,
        None,
        &peaks,
        duration_ms,
    )
    .map_err(|e| e.to_string())?;
    println!(
        "preparacion_renderers_s={:.3}",
        prep.elapsed().as_secs_f64()
    );

    // --- Encode: mismo grafo que el pipeline, sin pantalla final -----------
    let out = work.join(format!("spike-rockola0-{seconds}s.mp4"));
    let tmp_out = work.join(format!("spike-rockola0-{seconds}s.tmp.mp4"));
    let args: Vec<String> = [
        "-hide_banner",
        "-loglevel",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgba",
        "-s",
        &format!("{W}x{H}"),
        "-r",
        &FPS.to_string(),
        "-i",
        "-",
        "-i",
        &audio.display().to_string(),
        "-c:v",
        "libx264",
        "-preset",
        "medium",
        "-crf",
        "16",
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
        "-t",
        &seconds.to_string(),
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-shortest",
        "--",
        &tmp_out.display().to_string(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();

    let mut child = Command::new(&ffmpeg)
        .args(&args)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "ffmpeg no disponible".to_string())?;
    let mut stdin = child.stdin.take().expect("stdin");
    let stderr_thread = child.stderr.take().map(|mut pipe| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = pipe.read_to_end(&mut buf);
            buf
        })
    });

    let frames = (duration_ms as u128 * FPS as u128 / 1000) as u64;
    let half_fade = fade_ms / 2;
    let fade_start = boundary_ms - half_fade;
    let fade_end = boundary_ms + half_fade;
    let start = Instant::now();
    let mut compose_acc = Duration::ZERO;
    let mut write_acc = Duration::ZERO;
    let mut written: u64 = 0;
    let mut fade_frames: u64 = 0;

    for i in 0..frames {
        let t = (i as i128 * 1000 / FPS as i128) as i64;
        let c0 = Instant::now();
        let in_fade = fade_ms > 0 && t >= fade_start && t < fade_end;
        if in_fade {
            fade_frames += 1;
            let p = ((t - fade_start) as f32 / fade_ms as f32).clamp(0.0, 1.0);
            let mut base = ra.compose(t).clone();
            let top = rb.compose(t).clone();
            base.draw(&top, 0, 0, p);
            compose_acc += c0.elapsed();
            let w0 = Instant::now();
            stdin
                .write_all(base.data())
                .map_err(|e| format!("pipe a ffmpeg: {e}"))?;
            write_acc += w0.elapsed();
        } else if t < boundary_ms {
            let raster = ra.compose(t);
            compose_acc += c0.elapsed();
            let w0 = Instant::now();
            stdin
                .write_all(raster.data())
                .map_err(|e| format!("pipe a ffmpeg: {e}"))?;
            write_acc += w0.elapsed();
        } else {
            let raster = rb.compose(t);
            compose_acc += c0.elapsed();
            let w0 = Instant::now();
            stdin
                .write_all(raster.data())
                .map_err(|e| format!("pipe a ffmpeg: {e}"))?;
            write_acc += w0.elapsed();
        }
        written += 1;
        if written % (frames / 20).max(1) == 0 {
            let el = start.elapsed().as_secs_f64();
            eprintln!(
                "progreso {}% fotogramas={written}/{frames} elapsed={el:.1}s fps={:.1}",
                written * 100 / frames,
                written as f64 / el
            );
        }
    }
    drop(stdin);
    let warnings = {
        let mut w = ra.take_warnings();
        w.extend(rb.take_warnings());
        w
    };
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    let stderr = stderr_thread
        .and_then(|t| t.join().ok())
        .unwrap_or_default();
    if !output.status.success() {
        return Err(format!(
            "ffmpeg falló: {}",
            String::from_utf8_lossy(&stderr)
        ));
    }
    std::fs::rename(&tmp_out, &out).map_err(|e| e.to_string())?;
    let elapsed = start.elapsed().as_secs_f64();

    // --- Fotogramas de verificación alrededor del borde ---------------------
    for (label, t_ms) in [
        ("inicio", 5_000i64),
        ("antes", boundary_ms - 1_000),
        ("medio", boundary_ms),
        ("despues", boundary_ms + 1_000),
    ] {
        let path = work.join(format!("frame-{label}.png"));
        let s = format!("{:.3}", t_ms as f64 / 1000.0);
        run_checked(
            &ffmpeg,
            &[
                "-y".into(),
                "-hide_banner".into(),
                "-loglevel".into(),
                "error".into(),
                "-ss".into(),
                s,
                "-i".into(),
                out.display().to_string(),
                "-frames:v".into(),
                "1".into(),
                "--".into(),
                path.display().to_string(),
            ],
            "extraer fotograma",
        )?;
        println!("frame_{label}={} (t={}ms)", path.display(), t_ms);
    }

    println!("RESULT frames={written}");
    println!("RESULT elapsed_s={elapsed:.3}");
    println!(
        "RESULT compose_ms={:.1}",
        compose_acc.as_secs_f64() * 1000.0
    );
    println!("RESULT write_ms={:.1}", write_acc.as_secs_f64() * 1000.0);
    println!("RESULT fps={:.2}", written as f64 / elapsed);
    println!("RESULT fade_frames={fade_frames} fade_ms={fade_ms} boundary_ms={boundary_ms}");
    println!("RESULT warnings={warnings:?}");
    println!(
        "RESULT out={} bytes={}",
        out.display(),
        std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0)
    );
    Ok(())
}
