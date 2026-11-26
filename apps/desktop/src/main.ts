import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openPath } from "@tauri-apps/plugin-opener";

type AudioSummary = {
  path: string;
  title: string | null;
  artist: string | null;
  duration_ms: number;
  bpm: number | null;
  stanzas: number;
  verses: number;
  synced: number;
  has_lyrics: boolean;
  first_line: string | null;
  last_wall_clock: string | null;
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
  facts: $<HTMLDListElement>("facts"),
  title: $<HTMLElement>("f-title"),
  artist: $<HTMLElement>("f-artist"),
  duration: $<HTMLElement>("f-duration"),
  bpm: $<HTMLElement>("f-bpm"),
  stanzas: $<HTMLElement>("f-stanzas"),
  verses: $<HTMLElement>("f-verses"),
  synced: $<HTMLElement>("f-synced"),
  last: $<HTMLElement>("f-last"),
  first: $<HTMLElement>("f-first"),
  from: $<HTMLInputElement>("from"),
  seconds: $<HTMLInputElement>("seconds"),
  export: $<HTMLButtonElement>("export"),
  status: $<HTMLParagraphElement>("status"),
  open: $<HTMLButtonElement>("open"),
};

let current: AudioSummary | null = null;
let lastOut: string | null = null;

const mmss = (ms: number) => {
  const total = Math.floor(ms / 1000);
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

function showFacts(a: AudioSummary) {
  el.facts.classList.remove("hidden");
  el.title.textContent = a.title ?? "—";
  el.artist.textContent = a.artist ?? "—";
  el.duration.textContent = mmss(a.duration_ms);
  el.bpm.textContent = a.bpm ? String(a.bpm) : "no declarado";
  el.stanzas.textContent = String(a.stanzas);
  el.verses.textContent = String(a.verses);
  el.synced.textContent = `${a.synced} de ${a.verses}`;
  el.last.textContent = a.last_wall_clock ?? "—";
  el.first.textContent = a.first_line ?? "—";
}

el.pick.addEventListener("click", async () => {
  const path = await open({
    multiple: false,
    directory: false,
    filters: [{ name: "Audio", extensions: ["mp3", "flac", "m4a", "wav"] }],
  });
  if (typeof path !== "string") return;

  el.file.textContent = path.split(/[\\/]/).pop() ?? path;
  el.export.disabled = true;
  setStatus("Leyendo el tag…");

  try {
    const summary = await invoke<AudioSummary>("load_audio", { path });
    current = summary;
    showFacts(summary);

    if (!summary.has_lyrics) {
      setStatus("Ese archivo no tiene letra en el tag.", "error");
      return;
    }

    // Arrancar unos segundos antes de la primera línea suele mostrar la entrada.
    const firstLine = summary.first_line ? "con letra" : "sin letra";
    setStatus(`Listo: ${summary.verses} versos, ${firstLine}.`);
    el.export.disabled = false;
  } catch (e) {
    setStatus(`Error: ${e}`, "error");
  }
});

el.export.addEventListener("click", async () => {
  if (!current) return;

  const out = await save({
    defaultPath: `${(current.title ?? "clip").replace(/[\\/:*?"<>|]/g, "_")}.mp4`,
    filters: [{ name: "Video", extensions: ["mp4"] }],
  });
  if (!out) return;

  const fromS = Number(el.from.value) || 0;
  const seconds = Number(el.seconds.value) || 10;

  el.export.disabled = true;
  el.open.classList.add("hidden");
  setStatus("Renderizando… puede tardar unos segundos.");

  try {
    const clip = await invoke<ClipSummary>("render_clip", {
      audio: current.path,
      fromS,
      seconds,
      out,
    });
    lastOut = clip.out;
    el.open.classList.remove("hidden");
    setStatus(
      `Listo: ${clip.frames} fotogramas en ${clip.elapsed_s.toFixed(1)} s ` +
        `(${clip.fps.toFixed(0)} fps), ${kb(clip.size_bytes)}.`,
      "ok",
    );
  } catch (e) {
    setStatus(`Error: ${e}`, "error");
  } finally {
    el.export.disabled = false;
  }
});

el.open.addEventListener("click", async () => {
  if (lastOut) await openPath(lastOut);
});
