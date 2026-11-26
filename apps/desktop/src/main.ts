import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openPath } from "@tauri-apps/plugin-opener";

type Meta = {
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
  scrub: $<HTMLInputElement>("scrub"),
  time: $<HTMLSpanElement>("time"),
  total: $<HTMLSpanElement>("total"),
  from: $<HTMLInputElement>("from"),
  seconds: $<HTMLInputElement>("seconds"),
  export: $<HTMLButtonElement>("export"),
  cancel: $<HTMLButtonElement>("cancel"),
  open: $<HTMLButtonElement>("open"),
  progress: $<HTMLDivElement>("progress"),
  status: $<HTMLParagraphElement>("status"),
  mTitle: $<HTMLInputElement>("m-title"),
  mArtist: $<HTMLInputElement>("m-artist"),
  mAlbum: $<HTMLInputElement>("m-album"),
  mYear: $<HTMLInputElement>("m-year"),
  mBpm: $<HTMLInputElement>("m-bpm"),
  mLabel: $<HTMLInputElement>("m-label"),
  mCatalog: $<HTMLInputElement>("m-catalog"),
  pFicha: $<HTMLSelectElement>("p-ficha"),
  pArtwork: $<HTMLSelectElement>("p-artwork"),
  pFps: $<HTMLSelectElement>("p-fps"),
  pFormat: $<HTMLSelectElement>("p-format"),
  frame: $<HTMLDivElement>("frame"),
};

let project: ProjectView | null = null;
let lastOut: string | null = null;
let saving: number | null = null;
let frameRequest = 0;
let exporting = false;
let ffmpegOk = true;

const mmss = (ms: number) => {
  const total = Math.floor(Math.max(0, ms) / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
};

const kb = (bytes: number) =>
  bytes > 1_048_576 ? `${(bytes / 1_048_576).toFixed(1)} MB` : `${Math.round(bytes / 1024)} KB`;

function setStatus(text: string, kind: "info" | "error" | "ok" = "info") {
  el.status.textContent = text;
  el.status.dataset.kind = kind;
}

/** Ajusta la proporción del marco de previsualización al formato elegido. */
function updateAspect() {
  el.frame.classList.toggle("vertical", el.pFormat.value === "vertical");
}

function fillMeta(meta: Meta) {
  el.mArtist.value = meta.artist ?? "";
  el.mAlbum.value = meta.album ?? "";
  el.mYear.value = meta.year ? String(meta.year) : "";
  el.mBpm.value = meta.bpm ? String(meta.bpm) : "";
  el.mLabel.value = meta.label ?? "";
  el.mCatalog.value = meta.catalog ?? "";
}

function readMeta(): Meta {
  const num = (v: string) => (v.trim() === "" ? null : Number(v));
  return {
    artist: el.mArtist.value.trim() || null,
    album: el.mAlbum.value.trim() || null,
    year: num(el.mYear.value),
    label: el.mLabel.value.trim() || null,
    catalog: el.mCatalog.value.trim() || null,
    bpm: num(el.mBpm.value),
  };
}

/** Pide el fotograma del cabezal, descartando respuestas viejas. */
async function requestFrame(t: number) {
  const token = ++frameRequest;
  try {
    const url = await invoke<string>("preview_frame", { tMs: Math.round(t) });
    if (token === frameRequest) {
      el.preview.src = url;
      el.empty.classList.add("hidden");
      el.time.textContent = mmss(t);
    }
  } catch (e) {
    setStatus(`No se pudo previsualizar: ${e}`, "error");
  }
}

/** Guarda metadatos y parámetros con un pequeño retardo. */
function scheduleSave() {
  if (!project) return;
  if (saving !== null) window.clearTimeout(saving);
  saving = window.setTimeout(async () => {
    saving = null;
    try {
      await invoke("apply_params", {
        params: { ficha: el.pFicha.value, artwork: el.pArtwork.value, format: el.pFormat.value },
        meta: readMeta(),
        fps: Number(el.pFps.value),
      });
      setStatus("Guardado.", "ok");
      await requestFrame(Number(el.scrub.value));
    } catch (e) {
      setStatus(`Error al guardar: ${e}`, "error");
    }
  }, 400);
}

el.pick.addEventListener("click", async () => {
  const path = await open({
    multiple: false,
    directory: false,
    filters: [{ name: "Audio", extensions: ["mp3", "flac", "m4a", "wav"] }],
  });
  if (typeof path !== "string") return;

  el.file.textContent = path.split(/[\\/]/).pop() ?? path;
  el.empty.textContent = "Leyendo…";
  el.empty.classList.remove("hidden");
  setStatus("Abriendo…");

  try {
    const view = await invoke<ProjectView>("open_audio", { path });
    project = view;

    el.mTitle.value = view.title ?? "";
    fillMeta(view.meta);
    el.pFicha.value = view.params.ficha;
    el.pArtwork.value = view.params.artwork;
    el.pFps.value = String(view.fps);
    el.pFormat.value = view.params.format;
    updateAspect();

    el.scrub.max = String(view.duration_ms);
    el.scrub.disabled = false;
    el.export.disabled = !view.has_lyrics || !ffmpegOk;

    const start = view.marks_ms.length ? Math.max(0, view.marks_ms[0] - 700) : 0;
    el.scrub.value = String(start);
    el.from.value = (start / 1000).toFixed(1);
    el.total.textContent = mmss(view.duration_ms);

    if (!view.has_lyrics) {
      el.empty.textContent = "Ese archivo no tiene letra en el tag";
      el.empty.classList.remove("hidden");
      setStatus("El archivo no tiene letra sincronizada.", "error");
      return;
    }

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
  el.time.textContent = mmss(t);
  window.requestAnimationFrame(() => requestFrame(t));
});

[el.mArtist, el.mAlbum, el.mYear, el.mBpm, el.mLabel, el.mCatalog, el.pFicha, el.pArtwork, el.pFps, el.pFormat].forEach(
  (input) => input.addEventListener("change", scheduleSave),
);

el.export.addEventListener("click", async () => {
  if (!project) return;

  const base = (project.title ?? "clip").replace(/[\\/:*?"<>|]/g, "_");
  const out = await save({
    defaultPath: `${base}.mp4`,
    filters: [{ name: "Video", extensions: ["mp4"] }],
  });
  if (!out) return;

  exporting = true;
  el.export.disabled = true;
  el.cancel.classList.remove("hidden");
  el.open.classList.add("hidden");
  el.progress.style.width = "0%";
  setStatus("Renderizando…");

  try {
    const clip = await invoke<ClipSummary>("export_clip", {
      fromS: Number(el.from.value) || 0,
      seconds: Number(el.seconds.value) || 10,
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
      el.export.title = "FFmpeg no está disponible";
    }
  } catch {
    // Si la comprobación falla, no se bloquea nada: el error real aparecerá al exportar.
  }
})();
