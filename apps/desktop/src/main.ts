import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openPath } from "@tauri-apps/plugin-opener";

type Meta = {
  title: string | null;
  artist: string | null;
  album: string | null;
  year: number | null;
  label: string | null;
  catalog: string | null;
  bpm: number | null;
};

type Params = { ficha: string; artwork: string; format: string };

type ProjectView = {
  path: string;
  title: string | null;
  duration_ms: number;
  has_lyrics: boolean;
  verses: number;
  synced: number;
  stanzas: number;
  first_line: string | null;
  meta: Meta;
  params: Params;
  fps: number;
  audio_bpm: number | null;
  marks_ms: number[];
};

type ClipSummary = {
  out: string;
  frames: number;
  elapsed_s: number;
  fps: number;
  size_bytes: number;
};

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

const el = {
  pick: $<HTMLButtonElement>("pick"),
  file: $<HTMLSpanElement>("file"),
  banner: $<HTMLDivElement>("env-banner"),
  preview: $<HTMLImageElement>("preview"),
  empty: $<HTMLParagraphElement>("empty"),
  frame: $<HTMLDivElement>("frame"),
  play: $<HTMLButtonElement>("play"),
  scrub: $<HTMLInputElement>("scrub"),
  time: $<HTMLSpanElement>("time"),
  total: $<HTMLSpanElement>("total"),
  from: $<HTMLInputElement>("from"),
  to: $<HTMLInputElement>("to"),
  export: $<HTMLButtonElement>("export"),
  cancel: $<HTMLButtonElement>("cancel"),
  open: $<HTMLButtonElement>("open"),
  progress: $<HTMLDivElement>("progress"),
  status: $<HTMLParagraphElement>("status"),
  mTitle: $<HTMLInputElement>("m-title"),
  mArtist: $<HTMLInputElement>("m-artist"),
  mAlbum: $<HTMLInputElement>("m-album"),
  mYear: $<HTMLInputElement>("m-year"),
  mLabel: $<HTMLInputElement>("m-label"),
  pFicha: $<HTMLSelectElement>("p-ficha"),
  pArtwork: $<HTMLSelectElement>("p-artwork"),
  pFps: $<HTMLSelectElement>("p-fps"),
  pFormat: $<HTMLSelectElement>("p-format"),
};

const audio = new Audio();
audio.preload = "auto";

let project: ProjectView | null = null;
let lastOut: string | null = null;
let saving: number | null = null;
let frameRequest = 0;
let inFlight = false;
let exporting = false;
let playing = false;
let lastFrameUrl: string | null = null;
let ffmpegOk = true;

const mmss = (ms: number) => {
  const total = Math.floor(Math.max(0, ms) / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
};

const kb = (bytes: number) =>
  bytes > 1_048_576
    ? `${(bytes / 1_048_576).toFixed(1)} MB`
    : `${Math.round(bytes / 1024)} KB`;

function setStatus(text: string, kind: "info" | "error" | "ok" = "info") {
  el.status.textContent = text;
  el.status.dataset.kind = kind;
}

/** Ancho real de la previsualización en píxeles de pantalla. */
function previewWidth(): number {
  const dpr = window.devicePixelRatio || 1;
  const full = Math.round(el.frame.clientWidth * dpr);
  // Al reproducir se baja la resolución: el movimiento fluido importa más que
  // el detalle fino, y al pausar vuelve la nitidez completa.
  const cap = playing ? 960 : 1600;
  return Math.min(cap, Math.max(400, full));
}

/** Pide el fotograma del cabezal. Descarta respuestas viejas y no acumula. */
async function requestFrame(t: number) {
  if (inFlight) return;
  inFlight = true;
  const token = ++frameRequest;
  try {
    // Llegan bytes PNG crudos, no una URL base64: menos peso por fotograma.
    const bytes = await invoke<ArrayBuffer>("preview_frame", {
      tMs: Math.round(t),
      width: previewWidth(),
    });
    if (token === frameRequest) {
      if (typeof bytes === "string") {
        // Compatibilidad: si el backend devolviera una data URL.
        el.preview.src = bytes;
      } else {
        const data =
          bytes instanceof ArrayBuffer
            ? bytes
            : new Uint8Array(bytes as unknown as number[]);
        const url = URL.createObjectURL(new Blob([data], { type: "image/png" }));
        el.preview.src = url;
        if (lastFrameUrl) URL.revokeObjectURL(lastFrameUrl);
        lastFrameUrl = url;
      }
      el.empty.classList.add("hidden");
    }
  } catch (e) {
    setStatus(`No se pudo previsualizar: ${e}`, "error");
  } finally {
    inFlight = false;
  }
}

function updateTime(t: number) {
  el.time.textContent = mmss(t);
  el.scrub.value = String(Math.round(t));
}

function scheduleSave() {
  if (!project) return;
  if (saving !== null) window.clearTimeout(saving);
  saving = window.setTimeout(async () => {
    saving = null;
    try {
      await invoke("apply_params", {
        params: {
          ficha: el.pFicha.value,
          artwork: el.pArtwork.value,
          format: el.pFormat.value,
        },
        meta: readMeta(),
        fps: Number(el.pFps.value),
      });
      await requestFrame(Number(el.scrub.value));
      setStatus("Guardado.", "ok");
    } catch (e) {
      setStatus(`Error al guardar: ${e}`, "error");
    }
  }, 400);
}

function readMeta(): Meta {
  const num = (v: string) => (v.trim() === "" ? null : Number(v));
  return {
    title: el.mTitle.value.trim() || null,
    artist: el.mArtist.value.trim() || null,
    album: el.mAlbum.value.trim() || null,
    year: num(el.mYear.value),
    label: el.mLabel.value.trim() || null,
    catalog: null,
    bpm: null,
  };
}

function fillMeta(meta: Meta) {
  el.mTitle.value = meta.title ?? "";
  el.mArtist.value = meta.artist ?? "";
  el.mAlbum.value = meta.album ?? "";
  el.mYear.value = meta.year ? String(meta.year) : "";
  el.mLabel.value = meta.label ?? "";
}

// --- reproducción ---------------------------------------------------------

// Reloj de respaldo: si el audio no puede sonar (por ejemplo, un formato que el
// webview no decodifica), la animación igual avanza a velocidad real.
let clockBaseMs = 0;
let clockStart = 0;

function currentTimeMs(): number {
  if (!audio.paused && !audio.ended && audio.readyState >= 2) {
    return audio.currentTime * 1000;
  }
  return clockBaseMs + (performance.now() - clockStart);
}

function stopPlayback() {
  playing = false;
  audio.pause();
  el.play.textContent = "▶";
  el.play.title = "Reproducir (espacio)";
  // Al pausar se recupera la resolución completa.
  void requestFrame(Number(el.scrub.value));
}

function startPlayback() {
  if (!project) return;
  if (Number(el.scrub.value) >= project.duration_ms - 100) {
    el.scrub.value = "0";
  }

  clockBaseMs = Number(el.scrub.value);
  clockStart = performance.now();
  audio.currentTime = clockBaseMs / 1000;
  playing = true;
  el.play.textContent = "❚❚";
  el.play.title = "Pausar (espacio)";

  audio.play().catch(() => {
    // Sin audio disponible, el reloj de respaldo mantiene la animación.
  });

  const loop = () => {
    if (!playing) return;
    let t = currentTimeMs();

    if (project && t >= project.duration_ms) {
      t = project.duration_ms;
      stopPlayback();
    }

    el.scrub.value = String(Math.round(t));
    el.time.textContent = mmss(t);
    void requestFrame(t);

    if (playing) window.requestAnimationFrame(loop);
  };
  window.requestAnimationFrame(loop);
}

el.play.addEventListener("click", () => {
  if (playing) stopPlayback();
  else startPlayback();
});

audio.addEventListener("ended", () => stopPlayback());

// --- eventos --------------------------------------------------------------

el.pick.addEventListener("click", async () => {
  const path = await open({
    multiple: false,
    directory: false,
    filters: [{ name: "Audio", extensions: ["mp3", "flac", "m4a", "wav"] }],
  });
  if (typeof path !== "string") return;

  stopPlayback();
  el.file.textContent = path.split(/[\\/]/).pop() ?? path;
  el.empty.textContent = "Leyendo…";
  el.empty.classList.remove("hidden");
  setStatus("Abriendo…");

  try {
    const view = await invoke<ProjectView>("open_audio", { path });
    project = view;

    fillMeta(view.meta);
    el.pFicha.value = view.params.ficha;
    el.pArtwork.value = view.params.artwork;
    el.pFormat.value = view.params.format;
    el.pFps.value = String(view.fps);

    el.scrub.max = String(view.duration_ms);
    el.scrub.disabled = false;
    el.total.textContent = mmss(view.duration_ms);

    el.from.value = "0";
    el.to.value = (view.duration_ms / 1000).toFixed(1);

    el.play.disabled = false;
    el.export.disabled = !view.has_lyrics || !ffmpegOk;

    // Fuente de audio de la previsualización.
    audio.src = convertFileSrc(path);

    if (!view.has_lyrics) {
      el.empty.textContent = "Ese archivo no tiene letra en el tag";
      el.empty.classList.remove("hidden");
      setStatus("El archivo no tiene letra sincronizada.", "error");
      return;
    }

    const start = view.marks_ms.length ? Math.max(0, view.marks_ms[0] - 700) : 0;
    el.scrub.value = String(start);
    el.time.textContent = mmss(start);

    await requestFrame(start);
    setStatus(
      `${view.synced} de ${view.verses} versos sincronizados, ${view.stanzas} estrofas.`,
      "ok",
    );
  } catch (e) {
    el.empty.textContent = "No se pudo abrir";
    el.empty.classList.remove("hidden");
    setStatus(`Error: ${e}`, "error");
  }
});

el.scrub.addEventListener("input", () => {
  const t = Number(el.scrub.value);
  updateTime(t);
  // Buscar en la pista no corta la reproducción: el audio salta y sigue.
  if (playing) {
    clockBaseMs = t;
    clockStart = performance.now();
    if (!audio.paused) audio.currentTime = t / 1000;
  }
  void requestFrame(t);
});

[el.mArtist, el.mTitle, el.mAlbum, el.mYear, el.mLabel, el.pFicha, el.pArtwork, el.pFps, el.pFormat].forEach(
  (input) => input.addEventListener("change", scheduleSave),
);

let resizeTimer: number | null = null;
window.addEventListener("resize", () => {
  if (!project) return;
  if (resizeTimer !== null) window.clearTimeout(resizeTimer);
  resizeTimer = window.setTimeout(() => {
    resizeTimer = null;
    void requestFrame(Number(el.scrub.value));
  }, 250);
});

el.export.addEventListener("click", async () => {
  if (!project) return;

  const fromS = Number(el.from.value) || 0;
  const toS = Number(el.to.value) || 0;
  const seconds = toS - fromS;
  if (seconds <= 0) {
    setStatus("El final debe ser mayor que el inicio.", "error");
    return;
  }

  const base = (project.title ?? "clip").replace(/[\\/:*?"<>|]/g, "_");
  const out = await save({
    defaultPath: `${base}.mp4`,
    filters: [{ name: "Video", extensions: ["mp4"] }],
  });
  if (!out) return;

  stopPlayback();
  exporting = true;
  el.export.disabled = true;
  el.cancel.classList.remove("hidden");
  el.open.classList.add("hidden");
  el.progress.style.width = "0%";
  setStatus("Renderizando…");

  try {
    const clip = await invoke<ClipSummary>("export_clip", {
      fromS,
      seconds,
      out,
    });
    lastOut = clip.out;
    el.open.classList.remove("hidden");
    el.progress.style.width = "100%";
    setStatus(
      `Listo: ${clip.frames} fotogramas en ${clip.elapsed_s.toFixed(1)} s ` +
        `(${clip.fps.toFixed(0)} fps), ${kb(clip.size_bytes)}.`,
      "ok",
    );
  } catch (e) {
    setStatus(`Error: ${e}`, "error");
    el.progress.style.width = "0%";
  } finally {
    exporting = false;
    el.export.disabled = false;
    el.cancel.classList.add("hidden");
  }
});

el.cancel.addEventListener("click", async () => {
  await invoke("cancel_export");
  setStatus("Cancelando…");
});

el.open.addEventListener("click", async () => {
  if (lastOut) await openPath(lastOut);
});

listen<{ done: number; total: number }>("export-progress", (event) => {
  if (!exporting) return;
  const { done, total } = event.payload;
  const pct = total > 0 ? (done / total) * 100 : 0;
  el.progress.style.width = `${pct.toFixed(1)}%`;
  setStatus(`Renderizando… ${pct.toFixed(0)} %`);
});

window.addEventListener("keydown", (event) => {
  if (event.code !== "Space" || !project) return;

  const target = event.target as HTMLElement | null;
  const tag = target?.tagName ?? "";
  const type = (target as HTMLInputElement | null)?.type ?? "";
  // Solo se ignora mientras se escribe en un campo; en la barra de tiempo
  // —un input de tipo range— la barra espaciadora debe reproducir.
  const typing =
    tag === "TEXTAREA" ||
    tag === "SELECT" ||
    (tag === "INPUT" && type !== "range");
  if (typing) return;

  event.preventDefault();
  if (playing) stopPlayback();
  else startPlayback();
});

/** Comprueba al arrancar que FFmpeg esté disponible. */
(async () => {
  try {
    const report = await invoke<{ ffmpeg: boolean; version: string | null }>("system_check");
    if (!report.ffmpeg) {
      el.banner.innerHTML =
        "No encuentro <code>ffmpeg</code> en el PATH. Puedes abrir canciones y " +
        "previsualizar, pero exportar va a fallar. Instálalo (por ejemplo con " +
        "<code>winget install Gyan.FFmpeg</code>) y vuelve a abrir la aplicación.";
      el.banner.classList.remove("hidden");
      ffmpegOk = false;
      el.export.disabled = true;
    }
  } catch {
    // Si la comprobación falla, no se bloquea nada: el error real aparecerá al exportar.
  }
})();
