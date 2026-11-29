import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openPath } from "@tauri-apps/plugin-opener";
import { getCurrentWindow } from "@tauri-apps/api/window";

type Meta = {
  title: string | null;
  artist: string | null;
  album: string | null;
  year: number | null;
  label: string | null;
  catalog: string | null;
  bpm: number | null;
};

type Params = {
  ficha: string;
  format: string;
  template: string | null;
  font: string;
  lyric_style: string;
  palette: string;
  underline: string;
  highlight: string;
  artwork_path: string | null;
  artwork_focus_x: number;
  artwork_focus_y: number;
  artwork_zoom: number;
  backdrop_palette: string;
};

type TemplateOption = {
  id: string;
  name: string;
  format: string;
  has_ficha: boolean;
  counterpart: string;
  gradient: boolean;
  framing: boolean;
  default_font: string | null;
  default_lyric_style: string | null;
  default_palette: string | null;
  default_underline: string | null;
  default_ficha: string | null;
  default_highlight: string | null;
  default_backdrop_palette: string | null;
};

type FontOption = { id: string; label: string };
type FontCatalog = { bundled: FontOption[]; system: string[] };

type RegionBox = { x: number; y: number; w: number; h: number };
type ApplyResult = { wordmark: RegionBox; warnings: string[] };

type ProjectView = {
  path: string;
  title: string | null;
  duration_ms: number;
  has_lyrics: boolean;
  has_cover: boolean;
  verses: number;
  synced: number;
  stanzas: number;
  first_line: string | null;
  meta: Meta;
  params: Params;
  fps: number;
  audio_bpm: number | null;
  marks_ms: number[];
  wordmark: { x: number; y: number; w: number; h: number };
  sidecar_warning: string | null;
};

type ClipSummary = {
  out: string;
  frames: number;
  frames_expected: number;
  elapsed_s: number;
  fps: number;
  size_bytes: number;
  warnings: string[];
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
  fromNow: $<HTMLButtonElement>("from-now"),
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
  pFps: $<HTMLSelectElement>("p-fps"),
  pStyle: $<HTMLSelectElement>("p-style"),
  pHighlight: $<HTMLSelectElement>("p-highlight"),
  pPalette: $<HTMLSelectElement>("p-palette"),
  pBackdrop: $<HTMLSelectElement>("p-backdrop"),
  pUnderline: $<HTMLSelectElement>("p-underline"),
  pArtworkX: $<HTMLInputElement>("p-artwork-x"),
  pArtworkY: $<HTMLInputElement>("p-artwork-y"),
  pArtworkZoom: $<HTMLInputElement>("p-artwork-zoom"),
  artworkStatus: $<HTMLParagraphElement>("artwork-status"),
  artworkFraming: $<HTMLDivElement>("artwork-framing"),
  pickArtwork: $<HTMLButtonElement>("pick-artwork"),
  resetArtwork: $<HTMLButtonElement>("reset-artwork"),
  resetFraming: $<HTMLButtonElement>("reset-framing"),
  pFormat: $<HTMLSelectElement>("p-format"),
  pTemplate: $<HTMLSelectElement>("p-template"),
  pFont: $<HTMLSelectElement>("p-font"),
};

const audio = new Audio();
audio.preload = "auto";

let project: ProjectView | null = null;
let templates: TemplateOption[] = [];
let lastOut: string | null = null;
let saving: number | null = null;
let frameRequest = 0;
let inFlight = false;
let pendingFrame: number | null = null;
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

/** Muestra bytes PNG (o una data URL) en la previsualización. */
function showPreviewBytes(bytes: ArrayBuffer | string) {
  if (typeof bytes === "string") {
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

/** Pide el fotograma del cabezal. Si `force` es true y hay uno en vuelo, encola el último. */
async function requestFrame(t: number, force = false) {
  if (inFlight) {
    if (force) pendingFrame = t;
    return;
  }
  inFlight = true;
  const token = ++frameRequest;
  try {
    // Llegan bytes PNG crudos, no una URL base64: menos peso por fotograma.
    const bytes = await invoke<ArrayBuffer>("preview_frame", {
      tMs: Math.round(t),
      width: previewWidth(),
    });
    if (token === frameRequest) showPreviewBytes(bytes);
  } catch (e) {
    setStatus(`No se pudo previsualizar: ${e}`, "error");
  } finally {
    inFlight = false;
    if (pendingFrame !== null) {
      const next = pendingFrame;
      pendingFrame = null;
      void requestFrame(next);
    }
  }
}

let wordmarkPreviewToken = 0;
let wordmarkPreviewAt = 0;

/** Pide un fotograma con el logo en una posición provisional (sin guardar). */
async function requestWordmarkFrame(x: number, y: number) {
  if (!adjustingLogo || !project) return;
  const now = performance.now();
  if (now - wordmarkPreviewAt < 70) return;
  wordmarkPreviewAt = now;
  const token = ++wordmarkPreviewToken;
  try {
    const bytes = await invoke<ArrayBuffer>("preview_wordmark", {
      x,
      y,
      tMs: Number(el.scrub.value),
    });
    if (token === wordmarkPreviewToken) showPreviewBytes(bytes);
  } catch {
    // El ajuste final avisa si hay un error real.
  }
}

function populateTemplates(format: string, selectedId?: string | null) {
  const list = templates.filter((t) => t.format === format);
  if (list.length === 0) return;

  el.pTemplate.innerHTML = "";
  for (const t of list) {
    const opt = document.createElement("option");
    opt.value = t.id;
    opt.textContent = t.name;
    el.pTemplate.appendChild(opt);
  }

  const valid = selectedId && list.some((t) => t.id === selectedId) ? selectedId : list[0].id;
  el.pTemplate.value = valid;
}

function syncFormatUi() {
  const format = el.pFormat.value;
  const current = templates.find((t) => t.id === el.pTemplate.value);
  if (current && current.format !== format) {
    populateTemplates(format, current.counterpart);
  } else if (el.pTemplate.options.length <= 1 && templates.length > 0) {
    populateTemplates(format, el.pTemplate.value);
  }
  const active = templates.find((t) => t.id === el.pTemplate.value);
  el.pFicha.disabled = active ? !active.has_ficha : format === "vertical";
  el.pBackdrop.disabled = active ? !active.gradient : true;
  const vertical = format === "vertical";
  el.fromNow.classList.toggle("hidden", !vertical);
  el.fromNow.disabled = !project;
  syncArtworkUi(false);
}

function syncArtworkUi(syncValues = true) {
  const custom = !!(project?.params.artwork_path);
  el.artworkStatus.textContent = custom
    ? "Imagen personalizada."
    : project?.has_cover
      ? "Portada del audio."
      : "Sin portada; elige una imagen.";
  el.resetArtwork.disabled = !custom;
  const active = templates.find((t) => t.id === el.pTemplate.value);
  const supportsFraming = !!active?.framing || el.pFormat.value === "vertical";
  el.artworkFraming.classList.toggle("hidden", !supportsFraming);
  if (syncValues && project) {
    el.pArtworkX.value = String(project.params.artwork_focus_x);
    el.pArtworkY.value = String(project.params.artwork_focus_y);
    el.pArtworkZoom.value = String(project.params.artwork_zoom);
  }
}

function updateTime(t: number) {
  el.time.textContent = mmss(t);
  el.scrub.value = String(Math.round(t));
}

function scheduleSave() {
  if (!project) return;
  syncFormatUi();
  if (saving !== null) window.clearTimeout(saving);
  saving = window.setTimeout(() => {
    saving = null;
    void saveNow();
  }, 400);
}

/** Guarda el proyecto ya mismo. Devuelve si la escritura salió bien. */
async function saveNow(): Promise<boolean> {
  if (!project) return false;
  const params: Params = currentParams();
  const meta = readMeta();
  const fps = Number(el.pFps.value);
  try {
    const result = await invoke<ApplyResult>("apply_params", {
      params,
      meta,
      fps,
    });
    project.params = params;
    project.meta = meta;
    project.fps = fps;
    project.wordmark = result.wordmark;
    if (adjustingLogo) placeHandle();
    await requestFrame(Number(el.scrub.value), true);
    if (result.warnings.length > 0) {
      setStatus(`Guardado con avisos: ${result.warnings.join("; ")}`, "info");
    } else {
      setStatus("Guardado.", "ok");
    }
    return true;
  } catch (e) {
    setStatus(`Error al guardar: ${e}`, "error");
    return false;
  }
}

/** Guarda ya mismo si hay una escritura pendiente, antes de exportar o cerrar. */
async function flushSave() {
  if (saving === null) return;
  window.clearTimeout(saving);
  saving = null;
  await saveNow();
}

function readMeta(): Meta {
  const parseYear = (v: string) => {
    const trimmed = v.trim();
    if (trimmed === "") return null;
    const n = Number(trimmed);
    return Number.isInteger(n) && n >= 1900 && n <= 2100 ? n : null;
  };
  return {
    title: el.mTitle.value.trim() || null,
    artist: el.mArtist.value.trim() || null,
    album: el.mAlbum.value.trim() || null,
    year: parseYear(el.mYear.value),
    label: el.mLabel.value.trim() || null,
    catalog: project?.meta.catalog ?? null,
    bpm: project?.meta.bpm ?? null,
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

let scrubbing = false;
el.scrub.addEventListener("pointerdown", () => {
  scrubbing = true;
});
window.addEventListener("pointerup", () => {
  scrubbing = false;
});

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

    // Mientras el usuario arrastra el deslizador, el pulso no le pisa el valor
    // al cursor: la posición la manda su dedo, no el reloj.
    if (!scrubbing) {
      el.scrub.value = String(Math.round(t));
    }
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
  let path: unknown;
  try {
    path = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "Audio", extensions: ["mp3", "flac", "m4a", "wav"] }],
    });
  } catch (e) {
    setStatus(`No se pudo abrir el diálogo de archivo: ${e}`, "error");
    return;
  }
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
    el.pFormat.value = view.params.format;
    const defaultId = view.params.format === "vertical" ? "T3" : "T1";
    populateTemplates(view.params.format, view.params.template ?? defaultId);
    ensureFontOption(view.params.font);
    el.pFont.value = view.params.font;
    el.pStyle.value = view.params.lyric_style;
    el.pHighlight.value = view.params.highlight;
    el.pPalette.value = view.params.palette;
    el.pBackdrop.value = view.params.backdrop_palette;
    el.pUnderline.value = view.params.underline;
    el.pArtworkX.value = String(view.params.artwork_focus_x);
    el.pArtworkY.value = String(view.params.artwork_focus_y);
    el.pArtworkZoom.value = String(view.params.artwork_zoom);
    el.pFps.value = String(view.fps);
    syncFormatUi();
    syncArtworkUi();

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
    if (view.sidecar_warning) {
      // El proyecto guardado junto al audio no se pudo leer: avisa en la
      // barra de estado (hay una copia .bak resguardada por el backend).
      setStatus(view.sidecar_warning, "error");
    } else {
      setStatus(
        `${view.synced} de ${view.verses} versos sincronizados, ${view.stanzas} estrofas.`,
        "ok",
      );
    }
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
  void requestFrame(t, true);
});

[
  el.mArtist,
  el.mTitle,
  el.mAlbum,
  el.mYear,
  el.mLabel,
  el.pFicha,
  el.pFps,
  el.pFormat,
  el.pFont,
  el.pStyle,
  el.pPalette,
  el.pBackdrop,
  el.pUnderline,
  el.pHighlight,
  el.pArtworkX,
  el.pArtworkY,
  el.pArtworkZoom,
].forEach((input) => input.addEventListener("change", scheduleSave));

el.pTemplate.addEventListener("change", () => {
  const template = templates.find((t) => t.id === el.pTemplate.value);
  // Las plantillas Lyrics traen su propio look por defecto; las demás
  // conservan lo que el usuario ya tenía.
  if (template?.gradient) {
    if (template.default_font) {
      ensureFontOption(template.default_font);
      el.pFont.value = template.default_font;
    }
    if (template.default_lyric_style) el.pStyle.value = template.default_lyric_style;
    if (template.default_palette) el.pPalette.value = template.default_palette;
    if (template.default_underline) el.pUnderline.value = template.default_underline;
    if (template.default_ficha) el.pFicha.value = template.default_ficha;
    if (template.default_highlight) el.pHighlight.value = template.default_highlight;
    el.pBackdrop.value = template.default_backdrop_palette ?? "auto";
  }
  scheduleSave();
});

el.pickArtwork.addEventListener("click", async () => {
  if (!project) return;
  let path: unknown;
  try {
    path = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "Imagen", extensions: ["png", "jpg", "jpeg", "webp"] }],
    });
  } catch (e) {
    setStatus(`No se pudo abrir el diálogo de imagen: ${e}`, "error");
    return;
  }
  if (typeof path !== "string") return;

  const previous = project.params.artwork_path;
  project.params.artwork_path = path;
  const ok = await saveNow();
  if (!ok) project.params.artwork_path = previous;
  syncArtworkUi();
});

el.resetArtwork.addEventListener("click", async () => {
  if (!project) return;
  const previous = project.params.artwork_path;
  project.params.artwork_path = null;
  const ok = await saveNow();
  if (!ok) project.params.artwork_path = previous;
  syncArtworkUi();
});

el.resetFraming.addEventListener("click", () => {
  el.pArtworkX.value = "0.5";
  el.pArtworkY.value = "0.5";
  el.pArtworkZoom.value = "1";
  scheduleSave();
});

let resizeTimer: number | null = null;
window.addEventListener("resize", () => {
  if (!project) return;
  if (resizeTimer !== null) window.clearTimeout(resizeTimer);
  resizeTimer = window.setTimeout(() => {
    resizeTimer = null;
    void requestFrame(Number(el.scrub.value), true);
  }, 250);
});

el.fromNow.addEventListener("click", () => {
  if (!project) return;
  const seconds = Math.max(
    0,
    Math.min(audio.currentTime, project.duration_ms / 1000),
  );
  const rounded = Math.round(seconds * 10) / 10;
  el.from.value = rounded.toFixed(1);
  const to = Number(el.to.value);
  if (!Number.isFinite(to) || to <= rounded) {
    el.to.value = (project.duration_ms / 1000).toFixed(1);
  }
  setStatus(`Inicio del clip: ${mmss(rounded * 1000)}.`, "info");
});

el.export.addEventListener("click", async () => {
  if (!project || exporting) return;

  // Lo editado en los últimos 400 ms todavía no está guardado: sin este
  // flush, el MP4 salía con la configuración anterior sin que nadie avisara.
  await flushSave();

  const fromS = Number(el.from.value);
  const toS = Number(el.to.value);
  if (!Number.isFinite(fromS) || !Number.isFinite(toS) || fromS < 0) {
    setStatus("El tiempo inicial debe ser mayor o igual a 0.", "error");
    return;
  }
  const seconds = toS - fromS;
  if (seconds <= 0) {
    setStatus("El final debe ser mayor que el inicio.", "error");
    return;
  }

  const base = (project.meta.title ?? project.title ?? "clip").replace(/[\\/:*?"<>|]/g, "_");
  let out: string | null = null;
  try {
    out = await save({
      defaultPath: `${base}.mp4`,
      filters: [{ name: "Video", extensions: ["mp4"] }],
    });
  } catch (e) {
    setStatus(`No se pudo abrir el diálogo de guardado: ${e}`, "error");
    return;
  }
  if (!out) return;

  stopPlayback();
  exporting = true;
  el.pick.disabled = true;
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
    // Si el audio termina antes que el rango pedido, FFmpeg corta ahí
    // (`-shortest`): el video es válido pero más corto, y hay que decirlo
    // en vez de reportar como éxito el total pedido.
    const truncated = clip.frames < clip.frames_expected;
    const detail =
      `${clip.frames} fotogramas en ${clip.elapsed_s.toFixed(1)} s ` +
      `(${clip.fps.toFixed(0)} fps), ${kb(clip.size_bytes)}.`;
    if (clip.warnings.length > 0) {
      // El video salió, pero sin algo (portada, onda, una línea): el
      // usuario decide si publicarlo así o arreglar la causa.
      setStatus(`Listo con avisos: ${clip.warnings.join("; ")}`, "info");
    } else if (truncated) {
      setStatus(
        `Listo, pero el audio termina antes: ${detail} — se pidieron ${clip.frames_expected}.`,
        "info",
      );
    } else {
      setStatus(`Listo: ${detail}`, "ok");
    }
  } catch (e) {
    setStatus(`Error: ${e}`, "error");
    el.progress.style.width = "0%";
  } finally {
    exporting = false;
    el.pick.disabled = false;
    el.export.disabled = !project || !project.has_lyrics || !ffmpegOk;
    el.cancel.classList.add("hidden");
  }
});

el.cancel.addEventListener("click", async () => {
  try {
    await invoke("cancel_export");
    setStatus("Cancelando…");
  } catch (e) {
    setStatus(`No se pudo cancelar: ${e}`, "error");
  }
});

el.open.addEventListener("click", async () => {
  if (!lastOut) return;
  try {
    await openPath(lastOut);
  } catch (e) {
    setStatus(`No se pudo abrir el video: ${e}`, "error");
  }
});

void listen<{ done: number; total: number }>("export-progress", (event) => {
  if (!exporting) return;
  const { done, total } = event.payload;
  const pct = total > 0 ? (done / total) * 100 : 0;
  el.progress.style.width = `${pct.toFixed(1)}%`;
  setStatus(`Renderizando… ${pct.toFixed(0)} %`);
}).catch(() => {
  // Sin el canal de progreso el render igual avisa al terminar; no se
  // interrumpe nada por no poder dibujar la barra.
});

window.addEventListener("keydown", (event) => {
  if (event.code !== "Space" || !project) return;
  // Mantener la tecla pulsada no debe alternar play/pause al ritmo del
  // autorepeat del teclado, con el audio entrecortándose.
  if (event.repeat) return;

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

function ensureFontOption(value: string) {
  if (!value) return;
  const exists = Array.from(el.pFont.options).some((opt) => opt.value === value);
  if (exists) return;
  const opt = document.createElement("option");
  opt.value = value;
  opt.textContent = value.startsWith("system:") ? value.slice(7) : value;
  el.pFont.appendChild(opt);
}

/** Carga las plantillas disponibles al arrancar. */
(async () => {
  try {
    templates = await invoke<TemplateOption[]>("list_templates");
    const active = project as ProjectView | null;
    const format = active?.params.format ?? el.pFormat.value;
    const selected = active?.params.template ?? (format === "vertical" ? "T3" : "T1");
    populateTemplates(format, selected);
    syncFormatUi();
  } catch {
    // Mantiene la opción por defecto si falla la carga.
  }
})();

/** Carga el catálogo de fuentes empaquetadas y del sistema al arrancar. */
(async () => {
  try {
    const catalog = await invoke<FontCatalog>("list_fonts");
    const current = (project as ProjectView | null)?.params.font ?? el.pFont.value;
    el.pFont.innerHTML = "";

    const recGroup = document.createElement("optgroup");
    recGroup.label = "Recomendadas (empaquetadas)";
    for (const f of catalog.bundled) {
      const opt = document.createElement("option");
      opt.value = f.id;
      opt.textContent = f.label;
      recGroup.appendChild(opt);
    }
    el.pFont.appendChild(recGroup);

    if (catalog.system.length > 0) {
      const sysGroup = document.createElement("optgroup");
      sysGroup.label = "Fuentes de Windows";
      for (const family of catalog.system) {
        const opt = document.createElement("option");
        opt.value = `system:${family}`;
        opt.textContent = family;
        sysGroup.appendChild(opt);
      }
      el.pFont.appendChild(sysGroup);
    }

    ensureFontOption(current);
    el.pFont.value = current;
  } catch {
    // Mantiene la opción por defecto si falla la enumeración.
  }
})();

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

// --- revisión de letra -----------------------------------------------------
// Se añade al final y no toca el resto: usa las funciones y el estado que ya
// existen en este módulo.

// --- volumen ---------------------------------------------------------------
// Se añade al final para no tocar el resto del módulo.

const volumeInput = document.getElementById("volume") as HTMLInputElement | null;
const muteBtn = document.getElementById("mute") as HTMLButtonElement | null;
let lastVolume = 1;

function paintVolumeIcon() {
  if (!muteBtn) return;
  muteBtn.textContent = audio.volume === 0 ? "🔇" : audio.volume < 0.5 ? "🔉" : "🔊";
}

volumeInput?.addEventListener("input", () => {
  const value = Number(volumeInput.value) / 100;
  audio.volume = value;
  if (value > 0) lastVolume = value;
  paintVolumeIcon();
});

muteBtn?.addEventListener("click", () => {
  if (!volumeInput) return;
  if (audio.volume > 0) {
    lastVolume = audio.volume;
    audio.volume = 0;
    volumeInput.value = "0";
  } else {
    audio.volume = lastVolume || 1;
    volumeInput.value = String(Math.round((lastVolume || 1) * 100));
  }
  paintVolumeIcon();
});

// --- posición manual del logo ---------------------------------------------

const logoBtn = document.getElementById("logo-adjust") as HTMLButtonElement | null;
const logoHandle = document.getElementById("logo-handle") as HTMLDivElement | null;

let adjustingLogo = false;
let drag: { x: number; y: number; left: number; top: number } | null = null;

function currentParams(): Params {
  // Debe llevar TODOS los campos de Params: el backend rellena los que falten
  // con sus valores por defecto y los persiste en el sidecar. Enviarlo
  // parcial hacía que mover el logo restableciera estilo, paleta y subrayado.
  return {
    ficha: el.pFicha.value,
    format: el.pFormat.value,
    template: el.pTemplate.value || null,
    font: el.pFont.value,
    lyric_style: el.pStyle.value,
    palette: el.pPalette.value,
    backdrop_palette: el.pBackdrop.value,
    underline: el.pUnderline.value,
    highlight: el.pHighlight.value,
    artwork_path: project?.params.artwork_path ?? null,
    artwork_focus_x: Number(el.pArtworkX.value),
    artwork_focus_y: Number(el.pArtworkY.value),
    artwork_zoom: Number(el.pArtworkZoom.value),
  };
}

/** Coloca el recuadro arrastrable encima del logo, en píxeles de pantalla. */
function placeHandle() {
  if (!logoHandle || !project) return;
  const img = el.preview.getBoundingClientRect();
  const frame = el.frame.getBoundingClientRect();
  if (img.width === 0) return;
  const box = project.wordmark;
  logoHandle.style.left = `${img.left - frame.left + box.x * img.width}px`;
  logoHandle.style.top = `${img.top - frame.top + box.y * img.height}px`;
  logoHandle.style.width = `${box.w * img.width}px`;
  logoHandle.style.height = `${box.h * img.height}px`;
}

logoBtn?.addEventListener("click", async () => {
  if (!project || !logoHandle) return;
  if (!adjustingLogo) {
    // Si se acaba de cambiar el formato o la plantilla, el autoguardado aún
    // puede tener la región anterior: se resuelve antes de colocar el recuadro.
    await saveNow();
  }
  adjustingLogo = !adjustingLogo;
  logoHandle.classList.toggle("hidden", !adjustingLogo);
  logoBtn.textContent = adjustingLogo ? "Terminar de ajustar" : "Ajustar logo…";
  if (adjustingLogo) {
    placeHandle();
    setStatus("Arrastra el recuadro sobre el logo y suéltalo. Se guarda para todas las canciones.");
  } else {
    setStatus("Posición del logo guardada.", "ok");
  }
});

logoHandle?.addEventListener("pointerdown", (event) => {
  event.preventDefault();
  logoHandle.setPointerCapture(event.pointerId);
  drag = {
    x: event.clientX,
    y: event.clientY,
    left: parseFloat(logoHandle.style.left || "0"),
    top: parseFloat(logoHandle.style.top || "0"),
  };
});

logoHandle?.addEventListener("pointermove", (event) => {
  if (!drag || !logoHandle) return;
  logoHandle.style.left = `${drag.left + event.clientX - drag.x}px`;
  logoHandle.style.top = `${drag.top + event.clientY - drag.y}px`;
  if (!project) return;
  const img = el.preview.getBoundingClientRect();
  const frame = el.frame.getBoundingClientRect();
  if (img.width === 0) return;
  const left = parseFloat(logoHandle.style.left || "0") - (img.left - frame.left);
  const top = parseFloat(logoHandle.style.top || "0") - (img.top - frame.top);
  const x = Math.max(0, Math.min(1 - project.wordmark.w, left / img.width));
  const y = Math.max(0, Math.min(1 - project.wordmark.h, top / img.height));
  void requestWordmarkFrame(x, y);
});

logoHandle?.addEventListener("pointerup", async (event) => {
  if (!drag || !logoHandle || !project) return;
  logoHandle.releasePointerCapture(event.pointerId);
  drag = null;

  const img = el.preview.getBoundingClientRect();
  const frame = el.frame.getBoundingClientRect();
  const left = parseFloat(logoHandle.style.left || "0") - (img.left - frame.left);
  const top = parseFloat(logoHandle.style.top || "0") - (img.top - frame.top);

  const x = Math.max(
    0,
    Math.min(1 - project.wordmark.w, left / img.width),
  );
  const y = Math.max(
    0,
    Math.min(1 - project.wordmark.h, top / img.height),
  );

  try {
    await invoke("set_wordmark", { template: el.pTemplate.value, x, y });
    const result = await invoke<ApplyResult>("apply_params", {
      params: currentParams(),
      meta: readMeta(),
      fps: Number(el.pFps.value),
    });
    project.wordmark = result.wordmark;
    await requestFrame(Number(el.scrub.value));
    placeHandle();
    setStatus(
      result.warnings.length > 0
        ? `Logo movido, con avisos: ${result.warnings.join("; ")}`
        : "Logo movido y guardado.",
      result.warnings.length > 0 ? "info" : "ok",
    );
  } catch (e) {
    setStatus(`No se pudo mover el logo: ${e}`, "error");
  }
});

window.addEventListener("resize", () => {
  if (adjustingLogo) placeHandle();
});

// Al cerrar la ventana no se pierde la última edición: si hay una escritura
// pendiente (los 400 ms del autoguardado), se guarda antes de cerrar.
// El cierre nunca queda bloqueado: si el guardado tarda o falla, se destruye
// la ventana igual pasado un plazo corto.
const win = getCurrentWindow();
let closing = false;
void win.onCloseRequested(async (event) => {
  // Un segundo cierre mientras se vacía la escritura pasa directo al cierre
  // nativo, para que nunca quede una ventana atascada.
  if (closing || saving === null) return;
  event.preventDefault();
  closing = true;
  window.clearTimeout(saving);
  saving = null;
  await Promise.race([
    saveNow().catch(() => false),
    new Promise((resolve) => window.setTimeout(resolve, 1500)),
  ]);
  await win.destroy();
});
