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
  artwork: string;
  format: string;
  template: string | null;
  font: string;
  lyric_style: string;
  palette: string;
  underline: string;
};

type TemplateOption = {
  id: string;
  name: string;
  format: string;
  has_ficha: boolean;
  has_artwork: boolean;
  counterpart: string;
};

type FontOption = { id: string; label: string };
type FontCatalog = { bundled: FontOption[]; system: string[] };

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
  pStyle: $<HTMLSelectElement>("p-style"),
  pPalette: $<HTMLSelectElement>("p-palette"),
  pUnderline: $<HTMLSelectElement>("p-underline"),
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
    if (pendingFrame !== null) {
      const next = pendingFrame;
      pendingFrame = null;
      void requestFrame(next);
    }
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
  el.pArtwork.disabled = active ? !active.has_artwork : false;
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

/** Guarda el proyecto ya mismo. Nunca lanza: el error va a la barra de estado. */
async function saveNow() {
  if (!project) return;
  const params: Params = currentParams();
  const meta = readMeta();
  const fps = Number(el.pFps.value);
  try {
    await invoke("apply_params", {
      params,
      meta,
      fps,
    });
    project.params = params;
    project.meta = meta;
    project.fps = fps;
    await requestFrame(Number(el.scrub.value), true);
    setStatus("Guardado.", "ok");
  } catch (e) {
    setStatus(`Error al guardar: ${e}`, "error");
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
    el.pArtwork.value = view.params.artwork;
    el.pFormat.value = view.params.format;
    const defaultId = view.params.format === "vertical" ? "T3" : "T1";
    populateTemplates(view.params.format, view.params.template ?? defaultId);
    ensureFontOption(view.params.font);
    el.pFont.value = view.params.font;
    el.pStyle.value = view.params.lyric_style;
    el.pPalette.value = view.params.palette;
    el.pUnderline.value = view.params.underline;
    el.pFps.value = String(view.fps);
    syncFormatUi();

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
  el.pArtwork,
  el.pFps,
  el.pFormat,
  el.pTemplate,
  el.pFont,
  el.pStyle,
  el.pPalette,
  el.pUnderline,
].forEach((input) => input.addEventListener("change", scheduleSave));

let resizeTimer: number | null = null;
window.addEventListener("resize", () => {
  if (!project) return;
  if (resizeTimer !== null) window.clearTimeout(resizeTimer);
  resizeTimer = window.setTimeout(() => {
    resizeTimer = null;
    void requestFrame(Number(el.scrub.value), true);
  }, 250);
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

type LintItem = {
  index: number;
  chars: number;
  text: string;
  first: string | null;
  second: string | null;
  start_ms: number;
};

type LintReport = { total: number; max: number; items: LintItem[] };

const lintBtn = document.getElementById("lint") as HTMLButtonElement | null;
const lintPanel = document.getElementById("lint-panel") as HTMLDialogElement | null;
const lintList = document.getElementById("lint-list");
const lintSub = document.getElementById("lint-sub");
const lintTitle = document.getElementById("lint-title");
const lintClose = document.getElementById("lint-close");

function closeLint() {
  // Cierre nativo del <dialog>. Antes se añadía una clase `hidden` y nunca se
  // llamaba a close(): el botón y Escape dejaban el diálogo invisible pero con
  // el foco atrapado, y el clic en el fondo lo dejaba abierto para que el
  // próximo showModal() lanzara InvalidStateError.
  lintPanel?.close();
}

function seekTo(ms: number) {
  stopPlayback();
  el.scrub.value = String(Math.round(ms));
  el.time.textContent = mmss(ms);
  void requestFrame(ms);
}

async function openLint() {
  if (!project) {
    setStatus("Abre una canción primero.", "error");
    return;
  }
  if (!lintPanel || !lintList || !lintSub || !lintTitle) return;

  const max = el.pFormat.value === "vertical" ? 20 : 26;

  try {
    const report = await invoke<LintReport>("lint_lyrics", { max });
    lintList.innerHTML = "";

    lintTitle.textContent =
      report.items.length === 0
        ? "La letra está bien"
        : `Líneas largas — ${report.items.length} de ${report.total}`;

    lintSub.textContent =
      report.items.length === 0
        ? `Ninguna línea pasa de ${report.max} caracteres.`
        : `Límite: ${report.max} caracteres. El video las parte en dos renglones así. Toca una para verlo.`;

    for (const item of report.items) {
      const row = document.createElement("button");
      row.className = "lint-item";

      const count = document.createElement("span");
      count.className = "lint-count";
      count.textContent = `${item.chars} car.`;

      const body = document.createElement("span");
      body.className = "lint-body";

      const text = document.createElement("span");
      text.className = "lint-text";
      text.textContent = item.text;
      body.appendChild(text);

      if (item.first && item.second) {
        const split = document.createElement("span");
        split.className = "lint-split";
        split.textContent = `${item.first}\n${item.second}`;
        body.appendChild(split);
      }

      const here = document.createElement("span");
      here.className = "lint-here";
      here.textContent = mmss(item.start_ms);
      body.appendChild(here);

      row.append(count, body);
      row.addEventListener("click", () => {
        seekTo(item.start_ms);
        closeLint();
      });
      lintList.appendChild(row);
    }

    lintPanel.showModal();
  } catch (e) {
    setStatus(`No se pudo revisar la letra: ${e}`, "error");
  }
}

lintBtn?.addEventListener("click", openLint);
lintClose?.addEventListener("click", closeLint);
lintPanel?.addEventListener("click", (event) => {
  if (event.target === lintPanel) closeLint();
});
window.addEventListener("keydown", (event) => {
  if (event.key === "Escape") closeLint();
});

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
    artwork: el.pArtwork.value,
    format: el.pFormat.value,
    template: el.pTemplate.value || null,
    font: el.pFont.value,
    lyric_style: el.pStyle.value,
    palette: el.pPalette.value,
    underline: el.pUnderline.value,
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

logoBtn?.addEventListener("click", () => {
  if (!project || !logoHandle) return;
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
});

logoHandle?.addEventListener("pointerup", async (event) => {
  if (!drag || !logoHandle || !project) return;
  logoHandle.releasePointerCapture(event.pointerId);
  drag = null;

  const img = el.preview.getBoundingClientRect();
  const frame = el.frame.getBoundingClientRect();
  const left = parseFloat(logoHandle.style.left || "0") - (img.left - frame.left);
  const top = parseFloat(logoHandle.style.top || "0") - (img.top - frame.top);

  const x = Math.max(0, Math.min(0.99, left / img.width));
  const y = Math.max(0, Math.min(0.99, top / img.height));

  try {
    await invoke("set_wordmark", { template: el.pTemplate.value, x, y });
    await invoke("apply_params", {
      params: currentParams(),
      meta: readMeta(),
      fps: Number(el.pFps.value),
    });
    project.wordmark = { ...project.wordmark, x, y };
    await requestFrame(Number(el.scrub.value));
    placeHandle();
    setStatus("Logo movido y guardado.", "ok");
  } catch (e) {
    setStatus(`No se pudo mover el logo: ${e}`, "error");
  }
});

window.addEventListener("resize", () => {
  if (adjustingLogo) placeHandle();
});

// Al cerrar la ventana no se pierde la última edición: si hay una escritura
// pendiente (los 400 ms del autoguardado), se guarda antes de cerrar.
const win = getCurrentWindow();
void win.onCloseRequested((event) => {
  if (saving === null) return;
  event.preventDefault();
  window.clearTimeout(saving);
  saving = null;
  void saveNow().then(() => {
    void win.close();
  });
});
