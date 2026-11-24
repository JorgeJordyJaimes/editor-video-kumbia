//! Spike del paso 0 — ¿puede este pipeline acercarse al look chicha y a qué velocidad?
//!
//! Hace exactamente lo que haría el motor real, en miniatura:
//!
//! 1. Rasteriza **una vez** un SVG con el tratamiento de cartel (degradado,
//!    contorno, rotación) usando `resvg`.
//! 2. Compone cada fotograma con `tiny-skia`: fondo, capa de texto desplazada
//!    (la animación de entrada) y una barra de progreso.
//! 3. Envía los fotogramas en bruto a FFmpeg por stdin, que codifica con x264.
//!
//! No forma parte del producto. Existe para medir. Se borra cuando responda.

use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Instant;

use resvg::tiny_skia::{Color, Paint, Pixmap, PixmapPaint, Rect, Transform};
use resvg::usvg;

const W: u32 = 1920;
const H: u32 = 1080;
const FPS: u32 = 30;
const SECONDS: u32 = 60;

/// SVG de una línea de letra con el tratamiento completo de cartel.
///
/// Si `resvg` no respeta `paint-order`, el contorno se comerá el relleno y el
/// resultado se verá sucio: eso también es información.
fn lyric_svg() -> String {
    r##"<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="460">
  <defs>
    <linearGradient id="fill" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#FFF6E5"/>
      <stop offset="38%" stop-color="#F5E663"/>
      <stop offset="70%" stop-color="#E8326E"/>
      <stop offset="100%" stop-color="#FF7A29"/>
    </linearGradient>
  </defs>
  <g transform="rotate(-4 640 230)">
    <text x="654" y="184" text-anchor="middle" font-family="Arial Black, Impact, sans-serif"
          font-size="150" font-weight="900" letter-spacing="3" fill="#08211F">POR TI,</text>
    <text x="640" y="170" text-anchor="middle" font-family="Arial Black, Impact, sans-serif"
          font-size="150" font-weight="900" letter-spacing="3"
          fill="url(#fill)" stroke="#08211F" stroke-width="22" stroke-linejoin="round"
          paint-order="stroke">POR TI,</text>
    <text x="654" y="374" text-anchor="middle" font-family="Arial Black, Impact, sans-serif"
          font-size="150" font-weight="900" letter-spacing="3" fill="#08211F">LLORÉ</text>
    <text x="640" y="360" text-anchor="middle" font-family="Arial Black, Impact, sans-serif"
          font-size="150" font-weight="900" letter-spacing="3"
          fill="url(#fill)" stroke="#08211F" stroke-width="22" stroke-linejoin="round"
          paint-order="stroke">LLORÉ</text>
  </g>
</svg>"##
        .to_string()
}

/// Rasteriza el SVG una sola vez. En el motor real esto se cachea por hash.
fn rasterize(svg: &str) -> Pixmap {
    let mut opt = usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    let tree = usvg::Tree::from_str(svg, &opt).expect("el SVG del spike no se pudo interpretar");
    let size = tree.size().to_int_size();
    let mut pixmap = Pixmap::new(size.width(), size.height()).expect("sin memoria para la capa");
    resvg::render(&tree, Transform::identity(), &mut pixmap.as_mut());
    pixmap
}

fn main() {
    let out = "spike0.mp4";
    println!("spike0 — {W}×{H} @ {FPS} fps, {SECONDS}s");

    let t_raster = Instant::now();
    let layer = rasterize(&lyric_svg());
    println!(
        "rasterizado de la capa: {:?} ({}×{})",
        t_raster.elapsed(),
        layer.width(),
        layer.height()
    );

    let mut child = Command::new("ffmpeg")
        .args([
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
            "-f",
            "lavfi",
            "-i",
            &format!("sine=frequency=330:duration={SECONDS}"),
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "20",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            "-c:a",
            "aac",
            "-b:a",
            "128k",
            "-shortest",
            out,
        ])
        .stdin(Stdio::piped())
        .spawn()
        .expect("no se pudo lanzar ffmpeg: ¿está en el PATH?");
    let mut stdin = child.stdin.take().expect("ffmpeg sin stdin");

    let frames = FPS * SECONDS;
    let mut canvas = Pixmap::new(W, H).expect("sin memoria para el lienzo");
    let mut t_frame = 0f64;
    let start = Instant::now();

    for i in 0..frames {
        // Entrada de línea: 200 ms de subida, luego quieta.
        let t = i as f64 / FPS as f64;
        let progress = (t / 0.2).min(1.0);
        let offset = ((1.0 - progress) * (1.0 - (1.0 - progress)) * 4.0 * 22.0) as i32;

        canvas.fill(Color::from_rgba8(0x14, 0x14, 0x14, 0xFF));

        // Pizarra algo más clara que el fondo, con borde pintado.
        let board = Rect::from_xywh(120.0, 90.0, 1680.0, 760.0).unwrap();
        canvas.fill_rect(
            board,
            &Paint {
                shader: resvg::tiny_skia::Shader::SolidColor(Color::from_rgba8(
                    0x1B, 0x1B, 0x1B, 0xFF,
                )),
                ..Paint::default()
            },
            Transform::identity(),
            None,
        );
        let lime = Paint {
            shader: resvg::tiny_skia::Shader::SolidColor(Color::from_rgba8(
                0xC6, 0xF2, 0x4B, 0xFF,
            )),
            ..Paint::default()
        };
        let t = 7.0;
        for (x, y, w, h) in [
            (120.0, 90.0, 1680.0, t),
            (120.0, 90.0 + 760.0 - t, 1680.0, t),
            (120.0, 90.0, t, 760.0),
            (120.0 + 1680.0 - t, 90.0, t, 760.0),
        ] {
            canvas.fill_rect(
                Rect::from_xywh(x, y, w, h).unwrap(),
                &lime,
                Transform::identity(),
                None,
            );
        }

        canvas.draw_pixmap(
            320,
            250 + offset,
            layer.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );

        // Barra de progreso: lo único que cambia en cada fotograma.
        let p = i as f32 / frames as f32;
        canvas.fill_rect(
            Rect::from_xywh(120.0, 960.0, 1680.0 * p, 10.0).unwrap(),
            &Paint {
                shader: resvg::tiny_skia::Shader::SolidColor(Color::from_rgba8(
                    0xC6, 0xF2, 0x4B, 0xFF,
                )),
                ..Paint::default()
            },
            Transform::identity(),
            None,
        );

        if let Err(e) = stdin.write_all(canvas.data()) {
            eprintln!("ffmpeg cerró la tubería en el fotograma {i}: {e}");
            break;
        }
        t_frame += 1.0;
    }

    drop(stdin);
    let status = child.wait().expect("ffmpeg no terminó");
    let elapsed = start.elapsed();

    let fps = t_frame / elapsed.as_secs_f64();
    let ms_frame = elapsed.as_secs_f64() * 1000.0 / t_frame;
    let frames_45 = 45.0 * 60.0 * FPS as f64;
    let est_45 = frames_45 / fps;

    println!("\n--- resultado ---");
    println!("ffmpeg: {status}");
    println!("fotogramas: {:.0}", t_frame);
    println!("tiempo total: {elapsed:?}");
    println!("velocidad: {fps:.1} fotogramas/s  ({ms_frame:.2} ms por fotograma)");
    println!(
        "extrapolación rockola 45 min: {:.1} min de render",
        est_45 / 60.0
    );
    if let Ok(meta) = std::fs::metadata(out) {
        println!("salida: {out} ({:.1} MB)", meta.len() as f64 / 1_048_576.0);
    }
}
