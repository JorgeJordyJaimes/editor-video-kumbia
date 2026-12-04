import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { confirm as confirmDialog, open, save } from "@tauri-apps/plugin-dialog";
import { openPath } from "@tauri-apps/plugin-opener";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { fontPreviewFamily, installFontPreviews } from "./font-preview";

type Meta = {
  title: string | null;
  artist: string | null;
  album: string | null;
  year: number | null;
  label: string | null;
  catalog: string | null;
  bpm: number | null;
};

type TypeProfile = {
  font: string;
  weight: string;
  size: number;
  color: string;
  align: string;
  lines: number;
  /** Aspecto por familia (contrato de familias); ausente en sidecas previos. */
  lyric_style?: string;
  palette?: string;
  underline?: string;
  backdrop_palette?: string;
  backdrop_color?: string;
  backdrop_glow?: string;
  backdrop_intensity?: number;
  backdrop_direction?: string;
};

type FamilyTypeProfiles = Partial<Record<string, TypeProfile>>;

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
  artwork_none: boolean;
  artwork_focus_x: number;
  artwork_focus_y: number;
  artwork_zoom: number;
  backdrop_palette: string;
  backdrop_color: string;
  backdrop_glow: string;
  backdrop_intensity: number;
  backdrop_direction: string;
  badge_path: string | null;
  editorial_logo_path: string | null;
  editorial_show_logo: boolean;
  editorial_logo_scale: number;
  editorial_logo_x: number;
  editorial_logo_y: number;
  logo_customized: boolean;
  editorial_lyric_offset: number;
  editorial_palette: string;
  editorial_bg: string;
  editorial_support: string;
  editorial_accent: string;
  editorial_show_artist: boolean;
  photo_text_enabled: boolean;
  photo_text_offset_x: number;
  photo_text_offset_y: number;
  editorial_photo_text: string;
  editorial_show_cover: boolean;
  editorial_cover_scale: number;
  editorial_cover_x: number;
  editorial_cover_y: number;
  editorial_title_scale: number;
  editorial_artist_scale: number;
  editorial_timeline_scale: number;
  editorial_meta_h_album: number;
  editorial_meta_h_label: number;
  editorial_meta_h_year: number;
  editorial_meta_v_album: number;
  editorial_meta_v_label: number;
  editorial_meta_v_year: number;
  meta_group_x: number;
  meta_group_y: number;
  end_screen_enabled: boolean;
  end_screen_duration: number;
  tiktok_end_screen_enabled: boolean;
  tiktok_end_screen_duration: number;
  end_screen_show_subscribe_video: boolean;
  end_screen_message: string;
  end_screen_cta: string;
  end_screen_show_logo: boolean;
  end_screen_show_message: boolean;
  end_screen_show_cta: boolean;
  end_screen_show_zones: boolean;
  end_screen_audio_fade: boolean;
  end_screen_transition: string;
  end_screen_bg: string;
  end_screen_text: string;
  end_screen_accent: string;
  end_screen_video_label: string;
  end_screen_playlist_label: string;
  lyric_size: number;
  lyric_weight: string;
  lyric_color: string;
  lyric_align: string;
  lyric_line_height: number;
  lyric_lines: number;
  lyric_gap: number;
  lyric_tracking: number;
  artwork_h_focus_x: number | null;
  artwork_h_focus_y: number | null;
  artwork_h_zoom: number | null;
  family_profiles: FamilyTypeProfiles;
  clip_from: number | null;
  clip_to: number | null;
};

type FormatSnapshot = {
  params: Params;
  fps: number;
};

type FormatProfiles = Record<string, FormatSnapshot>;

type TemplateOption = {
  id: string;
  name: string;
  format: string;
  family: string;
  has_ficha: boolean;
  counterpart: string;
  gradient: boolean;
  editorial: boolean;
  has_artwork: boolean;
  has_wordmark: boolean;
  has_cover: boolean;
  has_logo: boolean;
  hidden: boolean;
  framing: boolean;
  fonts: string[];
  default_font: string | null;
  default_lyric_style: string | null;
  default_palette: string | null;
  default_underline: string | null;
  default_ficha: string | null;
  default_highlight: string | null;
  default_backdrop_palette: string | null;
  default_editorial_palette: string | null;
  default_logo_scale: number | null;
  default_logo_x: number | null;
  default_logo_y: number | null;
  default_lyric_size: number | null;
  default_lyric_align: string | null;
  default_lyric_weight: string | null;
  default_lyric_line_height: number | null;
  default_lyric_lines: number | null;
  default_lyric_gap: number | null;
  default_lyric_tracking: number | null;
  default_lyric_color: string | null;
};

type EditorialPalette = {
  id: string;
  name: string;
  background: string;
  support: string;
  accent: string;
};

type FontOption = { id: string; label: string; base_weight: number; weights: number[] };
type FontCatalog = { bundled: FontOption[]; system: string[] };

type RegionBox = { x: number; y: number; w: number; h: number };
type EditorLine = {
  text: string;
  start_ms: number | null;
  end_ms: number | null;
  effective_end_ms?: number | null;
  blank: boolean;
};

type GapChange = {
  index: number;
  target: "start" | "end";
  from: number | null;
  to: number;
};

type GapPlan = {
  lines: EditorLine[];
  changes: GapChange[];
  large_gaps: number[];
  unresolved: number[];
};

type MarkAction =
  | { kind: "mark"; index: number; field: "start" | "end" }
  | { kind: "snapshot"; lines: EditorLine[] };
type LyricsState = {
  lines: EditorLine[];
  lyrics: string;
  source: "tag" | "manual";
  has_tag: boolean;
  has_manual: boolean;
  verses: number;
  synced: number;
  stanzas: number;
  first_line: string | null;
};
type ApplyResult = { wordmark: RegionBox; warnings: string[] };
type ResetResult = {
  meta: Meta;
  params: Params;
  fps: number;
  format_profiles: FormatProfiles;
  has_cover: boolean;
  has_badge: boolean;
  wordmark: RegionBox;
  warnings: string[];
};
type TagSaveResult = { state: LyricsState; backup: string; audio_cleared: boolean };

type ProjectView = {
  path: string;
  title: string | null;
  duration_ms: number;
  has_lyrics: boolean;
  has_cover: boolean;
  has_audio_cover: boolean;
  has_badge: boolean;
  verses: number;
  synced: number;
  stanzas: number;
  first_line: string | null;
  meta: Meta;
  params: Params;
  fps: number;
  format_profiles: FormatProfiles;
  audio_bpm: number | null;
  lyrics_source: "tag" | "manual";
  has_tag_lyrics: boolean;
  has_manual_lyrics: boolean;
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
  reset: $<HTMLButtonElement>("reset-defaults"),
  lyricsOpen: $<HTMLButtonElement>("lyrics-open"),
  lyricsModal: $<HTMLDivElement>("lyrics-modal"),
  lyricsClose: $<HTMLButtonElement>("lyrics-close"),
  lyricsSourceLabel: $<HTMLSpanElement>("lyrics-source-label"),
  lyricsTextarea: $<HTMLTextAreaElement>("lyrics-textarea"),
  lyricsPrepare: $<HTMLButtonElement>("lyrics-prepare"),
  lyricsLoad: $<HTMLButtonElement>("lyrics-load"),
  lyricsExport: $<HTMLButtonElement>("lyrics-export"),
  lyricsUseTag: $<HTMLButtonElement>("lyrics-use-tag"),
  lyricsUseManual: $<HTMLButtonElement>("lyrics-use-manual"),
  lyricsEditStatus: $<HTMLParagraphElement>("lyrics-edit-status"),
  lyricsPlay: $<HTMLButtonElement>("lyrics-play"),
  lyricsTime: $<HTMLSpanElement>("lyrics-time"),
  lyricsScrub: $<HTMLInputElement>("lyrics-scrub"),
  lyricsMute: $<HTMLButtonElement>("lyrics-mute"),
  lyricsVolume: $<HTMLInputElement>("lyrics-volume"),
  lyricsMark: $<HTMLButtonElement>("lyrics-mark"),
  lyricsMarkEnd: $<HTMLButtonElement>("lyrics-mark-end"),
  lyricsCloseGaps: $<HTMLButtonElement>("lyrics-close-gaps"),
  lyricsUndo: $<HTMLButtonElement>("lyrics-undo"),
  lyricsHint: $<HTMLParagraphElement>("lyrics-hint"),
  lyricsLines: $<HTMLDivElement>("lyrics-lines"),
  lyricsAdd: $<HTMLButtonElement>("lyrics-add"),
  closeGapsModal: $<HTMLDivElement>("close-gaps-modal"),
  closeGapsSummary: $<HTMLParagraphElement>("close-gaps-summary"),
  closeGapsList: $<HTMLDivElement>("close-gaps-list"),
  closeGapsLarge: $<HTMLParagraphElement>("close-gaps-large"),
  closeGapsUnresolved: $<HTMLParagraphElement>("close-gaps-unresolved"),
  closeGapsCancel: $<HTMLButtonElement>("close-gaps-cancel"),
  closeGapsApply: $<HTMLButtonElement>("close-gaps-apply"),
  lyricsUnsavedModal: $<HTMLDivElement>("lyrics-unsaved-modal"),
  lyricsUnsavedCancel: $<HTMLButtonElement>("lyrics-unsaved-cancel"),
  lyricsUnsavedDiscard: $<HTMLButtonElement>("lyrics-unsaved-discard"),
  lyricsUnsavedSave: $<HTMLButtonElement>("lyrics-unsaved-save"),
  lyricsClearTimes: $<HTMLButtonElement>("lyrics-clear-times"),
  lyricsToAudio: $<HTMLButtonElement>("lyrics-to-audio"),
  lyricsSave: $<HTMLButtonElement>("lyrics-save"),
  lyricsStatus: $<HTMLParagraphElement>("lyrics-status"),
  file: $<HTMLSpanElement>("file"),
  banner: $<HTMLDivElement>("env-banner"),
  preview: $<HTMLImageElement>("preview"),
  empty: $<HTMLParagraphElement>("empty"),
  frame: $<HTMLDivElement>("frame"),
  play: $<HTMLButtonElement>("play"),
  stop: $<HTMLButtonElement>("stop"),
  volumeValue: $<HTMLSpanElement>("volume-value"),
  lyricsStop: $<HTMLButtonElement>("lyrics-stop"),
  lyricsVolumeValue: $<HTMLSpanElement>("lyrics-volume-value"),
  scrub: $<HTMLInputElement>("scrub"),
  time: $<HTMLSpanElement>("time"),
  total: $<HTMLSpanElement>("total"),
  clipFields: $<HTMLElement>("clip-fields"),
  from: $<HTMLInputElement>("from"),
  fromNow: $<HTMLButtonElement>("from-now"),
  toNow: $<HTMLButtonElement>("to-now"),
  to: $<HTMLInputElement>("to"),
  export: $<HTMLButtonElement>("export"),
  cancel: $<HTMLButtonElement>("cancel"),
  open: $<HTMLButtonElement>("open"),
  progress: $<HTMLDivElement>("progress"),
  progressPct: $<HTMLSpanElement>("progress-pct"),
  progressEta: $<HTMLSpanElement>("progress-eta"),
  status: $<HTMLParagraphElement>("status"),
  mTitle: $<HTMLInputElement>("m-title"),
  mArtist: $<HTMLInputElement>("m-artist"),
  mAlbum: $<HTMLInputElement>("m-album"),
  mYear: $<HTMLInputElement>("m-year"),
  mLabel: $<HTMLInputElement>("m-label"),
  pFicha: $<HTMLSelectElement>("p-ficha"),
  fichaField: $<HTMLElement>("ficha-field"),
  editorialArtistField: $<HTMLElement>("editorial-artist-field"),
  familyBadge: $<HTMLSpanElement>("family-badge"),
  familyDesc: $<HTMLSpanElement>("family-desc"),
  formatNote: $<HTMLParagraphElement>("format-note"),
  pFps: $<HTMLSelectElement>("p-fps"),
  pPreviewQuality: $<HTMLSelectElement>("p-preview-quality"),
  previewQualityNote: $<HTMLParagraphElement>("preview-quality-note"),
  pStyle: $<HTMLSelectElement>("p-style"),
  pHighlight: $<HTMLSelectElement>("p-highlight"),
  pPalette: $<HTMLSelectElement>("p-palette"),
  pBackdrop: $<HTMLSelectElement>("p-backdrop"),
  backdropControls: $<HTMLDivElement>("backdrop-controls"),
  pBackdropColor: $<HTMLInputElement>("p-backdrop-color"),
  pBackdropGlow: $<HTMLInputElement>("p-backdrop-glow"),
  pBackdropIntensity: $<HTMLInputElement>("p-backdrop-intensity"),
  pBackdropDirection: $<HTMLSelectElement>("p-backdrop-direction"),
  pLyricSize: $<HTMLInputElement>("p-lyric-size"),
  pLyricWeight: $<HTMLSelectElement>("p-lyric-weight"),
  weightLegacy: $<HTMLParagraphElement>("weight-legacy"),
  pLyricColor: $<HTMLInputElement>("p-lyric-color"),
  lyricColorAuto: $<HTMLButtonElement>("lyric-color-auto"),
  pLyricAlign: $<HTMLSelectElement>("p-lyric-align"),
  pLyricLines: $<HTMLSelectElement>("p-lyric-lines"),
  pUnderline: $<HTMLSelectElement>("p-underline"),
  lyricColorControls: $<HTMLElement>("lyric-color-controls"),
  styleLegacy: $<HTMLParagraphElement>("style-legacy"),
  paletteLegacy: $<HTMLParagraphElement>("palette-legacy"),
  underlineLegacy: $<HTMLParagraphElement>("underline-legacy"),
  typeLegacy: $<HTMLParagraphElement>("type-legacy"),
  typeNote: $<HTMLParagraphElement>("type-note"),
  fontNote: $<HTMLParagraphElement>("font-note"),
  imageSection: $<HTMLElement>("image-section"),
  artworkGroup: $<HTMLElement>("artwork-group"),
  editorialMedia: $<HTMLElement>("editorial-media"),
  editorialLogo: $<HTMLElement>("editorial-logo"),
  editorialLyricLayout: $<HTMLElement>("editorial-lyric-layout"),
  pEditorialLogo: $<HTMLInputElement>("p-editorial-logo"),
  pEditorialLogoScale: $<HTMLInputElement>("p-editorial-logo-scale"),
  pEditorialLogoX: $<HTMLInputElement>("p-editorial-logo-x"),
  pEditorialLogoY: $<HTMLInputElement>("p-editorial-logo-y"),
  pEditorialLyricOffset: $<HTMLInputElement>("p-editorial-lyric-offset"),
  logoStatus: $<HTMLParagraphElement>("logo-status"),
  pickLogo: $<HTMLButtonElement>("pick-logo"),
  resetLogo: $<HTMLButtonElement>("reset-logo"),
  imageNote: $<HTMLParagraphElement>("image-note"),
  resetFamily: $<HTMLButtonElement>("reset-family"),
  pEndEnabled: $<HTMLInputElement>("p-end-enabled"),
  pEndDuration: $<HTMLInputElement>("p-end-duration"),
  pEndTiktok: $<HTMLInputElement>("p-end-tiktok"),
  pEndTiktokDuration: $<HTMLInputElement>("p-end-tiktok-duration"),
  pEndSubscribe: $<HTMLInputElement>("p-end-subscribe"),
  endMessageField: $<HTMLElement>("end-message-field"),
  endCtaField: $<HTMLElement>("end-cta-field"),
  endShowMessageField: $<HTMLElement>("end-show-message-field"),
  endShowCtaField: $<HTMLElement>("end-show-cta-field"),
  pEndTransition: $<HTMLSelectElement>("p-end-transition"),
  pEndFade: $<HTMLInputElement>("p-end-fade"),
  pEndMessage: $<HTMLTextAreaElement>("p-end-message"),
  pEndCta: $<HTMLInputElement>("p-end-cta"),
  pEndLogo: $<HTMLInputElement>("p-end-logo"),
  pEndShowMessage: $<HTMLInputElement>("p-end-show-message"),
  pEndShowCta: $<HTMLInputElement>("p-end-show-cta"),
  pEndZones: $<HTMLInputElement>("p-end-zones"),
  pEndVideoLabel: $<HTMLInputElement>("p-end-video-label"),
  pEndPlaylistLabel: $<HTMLInputElement>("p-end-playlist-label"),
  pEndBg: $<HTMLInputElement>("p-end-bg"),
  pEndText: $<HTMLInputElement>("p-end-text"),
  pEndAccent: $<HTMLInputElement>("p-end-accent"),
  endYoutubeFields: $<HTMLElement>("end-youtube-fields"),
  endTiktokFields: $<HTMLElement>("end-tiktok-fields"),
  endOverlay: $<HTMLDivElement>("end-overlay"),
  endSubscribeWrap: $<HTMLDivElement>("end-subscribe-wrap"),
  endSubscribeVideo: $<HTMLVideoElement>("end-subscribe-video"),
  endTiktokVideo: $<HTMLVideoElement>("end-tiktok-video"),
  logoAdjust: $<HTMLButtonElement>("logo-adjust"),
  pArtworkX: $<HTMLInputElement>("p-artwork-x"),
  pArtworkY: $<HTMLInputElement>("p-artwork-y"),
  pArtworkZoom: $<HTMLInputElement>("p-artwork-zoom"),
  artworkStatus: $<HTMLParagraphElement>("artwork-status"),
  artworkFraming: $<HTMLDivElement>("artwork-framing"),
  pickArtwork: $<HTMLButtonElement>("pick-artwork"),
  resetArtwork: $<HTMLButtonElement>("reset-artwork"),
  clearArtwork: $<HTMLButtonElement>("clear-artwork"),
  editorialControls: $<HTMLDivElement>("editorial-controls"),
  editorialPalettes: $<HTMLDivElement>("editorial-palettes"),
  pEditorialBg: $<HTMLInputElement>("p-editorial-bg"),
  pEditorialSupport: $<HTMLInputElement>("p-editorial-support"),
  pEditorialAccent: $<HTMLInputElement>("p-editorial-accent"),
  pEditorialArtist: $<HTMLInputElement>("p-editorial-artist"),
  pEditorialPhoto: $<HTMLInputElement>("p-editorial-photo"),
  pPhotoTextX: $<HTMLInputElement>("p-photo-text-x"),
  pPhotoTextY: $<HTMLInputElement>("p-photo-text-y"),
  pEditorialCover: $<HTMLInputElement>("p-editorial-cover"),
  pEditorialScale: $<HTMLInputElement>("p-editorial-cover-scale"),
  pEditorialCoverX: $<HTMLInputElement>("p-editorial-cover-x"),
  pEditorialCoverY: $<HTMLInputElement>("p-editorial-cover-y"),
  pEditorialTitleScale: $<HTMLInputElement>("p-editorial-title-scale"),
  pEditorialArtistScale: $<HTMLInputElement>("p-editorial-artist-scale"),
  pEditorialTimelineScale: $<HTMLInputElement>("p-editorial-timeline-scale"),
  pMetaGroupX: $<HTMLInputElement>("p-meta-group-x"),
  pMetaGroupY: $<HTMLInputElement>("p-meta-group-y"),
  pMetaAlbum: $<HTMLInputElement>("p-meta-album"),
  pMetaLabel: $<HTMLInputElement>("p-meta-label"),
  pMetaYear: $<HTMLInputElement>("p-meta-year"),
  trackSection: $<HTMLElement>("track-section"),
  badgeStatus: $<HTMLParagraphElement>("badge-status"),
  pickBadge: $<HTMLButtonElement>("pick-badge"),
  resetBadge: $<HTMLButtonElement>("reset-badge"),
  resetFraming: $<HTMLButtonElement>("reset-framing"),
  pFormat: $<HTMLSelectElement>("p-format"),
  pTemplate: $<HTMLSelectElement>("p-template"),
  pFont: $<HTMLSelectElement>("p-font"),
  fontLabel: $<HTMLElement>("font-label"),
  fontPreview: $<HTMLParagraphElement>("font-preview"),
  resetFamilyType: $<HTMLButtonElement>("reset-family-type"),
};

/* --- pestañas del inspector ----------------------------------------------- */

type TabName = "cancion" | "diseno" | "letra" | "salida";

const TAB_NAMES: readonly TabName[] = ["cancion", "diseno", "letra", "salida"];

const tabButtons = {
  cancion: $<HTMLButtonElement>("tab-cancion"),
  diseno: $<HTMLButtonElement>("tab-diseno"),
  letra: $<HTMLButtonElement>("tab-letra"),
  salida: $<HTMLButtonElement>("tab-salida"),
} as Record<TabName, HTMLButtonElement>;

const tabPanels = {
  cancion: $<HTMLElement>("panel-cancion"),
  diseno: $<HTMLElement>("panel-diseno"),
  letra: $<HTMLElement>("panel-letra"),
  salida: $<HTMLElement>("panel-salida"),
} as Record<TabName, HTMLElement>;

/** Pestaña activa: se recuerda durante la sesión y no se persiste. */
let activeTab: TabName = "cancion";

function showTab(name: TabName) {
  activeTab = name;
  for (const tab of TAB_NAMES) {
    const selected = tab === name;
    tabPanels[tab].classList.toggle("hidden", !selected);
    tabButtons[tab].setAttribute("aria-selected", selected ? "true" : "false");
    tabButtons[tab].tabIndex = selected ? 0 : -1;
  }
}

for (const tab of TAB_NAMES) {
  tabButtons[tab].addEventListener("click", () => showTab(tab));
}

/** Flechas ←/→: recorren las pestañas cíclicamente y las activan (roving tabindex).
 *
 * La barra espaciadora activa la pestaña enfocada (botón nativo) y no debe
 * llegar al handler global de reproducción: se corta aquí.
 */
document.querySelector<HTMLElement>(".tabs")?.addEventListener("keydown", (event) => {
  if (event.key === " ") {
    event.stopPropagation();
    return;
  }
  if (event.key !== "ArrowRight" && event.key !== "ArrowLeft") return;
  event.preventDefault();
  const step = event.key === "ArrowRight" ? 1 : -1;
  const index = TAB_NAMES.indexOf(activeTab);
  const next = TAB_NAMES[(index + step + TAB_NAMES.length) % TAB_NAMES.length];
  showTab(next);
  tabButtons[next].focus();
});

showTab("cancion");

const audio = new Audio();
audio.preload = "auto";
installFontPreviews();

let project: ProjectView | null = null;
let templates: TemplateOption[] = [];
let fontCatalog: FontCatalog = { bundled: [], system: [] };
let subscribeUrl: string | null = null;
let tiktokUrl: string | null = null;
let editorialPalettes: EditorialPalette[] = [];
type FamilyKey = string;
/** Familias declaradas en `templates/familias/`, cargadas con `list_families`. */
type FamilyInfo = {
  id: string;
  label: string;
  desc: string;
  font_note: string;
  fonts: string[];
  lyric_styles: string[];
  palettes: string[];
  underlines: string[];
};
let families: FamilyInfo[] = [];
let familyProfiles: FamilyTypeProfiles = {};
let activeFamily: FamilyKey = "chicha";
let lastOut: string | null = null;
let saving: number | null = null;
let frameRequest = 0;
let inFlight = false;
let pendingFrame: number | null = null;
let exporting = false;
let exportStartedAt = 0;
let exportAudioContext: AudioContext | null = null;

function ensureExportAudio(): AudioContext | null {
  try {
    exportAudioContext ??= new AudioContext();
    if (exportAudioContext.state === "suspended") void exportAudioContext.resume();
    return exportAudioContext;
  } catch {
    return null;
  }
}

/** Campana breve al terminar la exportación; vale para cualquier plantilla. */
function playExportDoneSound() {
  const ctx = ensureExportAudio();
  if (!ctx) return;
  const start = ctx.currentTime + 0.02;
  for (const [offset, frequency, duration] of [
    [0, 880, 0.16],
    [0.14, 1318.5, 0.34],
  ] as const) {
    const oscillator = ctx.createOscillator();
    const gain = ctx.createGain();
    oscillator.type = "sine";
    oscillator.frequency.value = frequency;
    const begin = start + offset;
    const end = begin + duration;
    gain.gain.setValueAtTime(0.0001, begin);
    gain.gain.exponentialRampToValueAtTime(0.16, begin + 0.02);
    gain.gain.exponentialRampToValueAtTime(0.0001, end);
    oscillator.connect(gain).connect(ctx.destination);
    oscillator.start(begin);
    oscillator.stop(end + 0.02);
  }
}

function formatEta(seconds: number): string {
  const total = Math.max(0, Math.ceil(seconds));
  if (total < 60) return `${total} s`;
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
}
let playing = false;
let lastFrameUrl: string | null = null;
let ffmpegOk = true;

let editorLines: EditorLine[] = [];
let editorSource: "tag" | "manual" = "tag";
let editorHasTag = false;
let editorHasManual = false;
let editorCurrent = -1;
let markHistory: MarkAction[] = [];
let pendingGapPlan: GapPlan | null = null;
let gapReturnFocus: HTMLElement | null = null;
let lyricsDirty = false;
let lyricsSaveChain: Promise<void> = Promise.resolve();
let lyricsClock: number | null = null;
let lyricsScrubbing = false;
/// Texto del panel izquierdo pendiente de convertir en líneas.
let linesSyncPending = false;
let linesSyncTimer: number | null = null;
/// Descarta lecturas viejas cuando el usuario sigue escribiendo.
let linesSyncToken = 0;

const mmss = (ms: number) => {
  const total = Math.floor(Math.max(0, ms) / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
};

const HEX_COLOR = /^#[0-9a-f]{6}$/i;
const hexOr = (value: string, fallback: string) =>
  HEX_COLOR.test(value) ? value : fallback;

/** Un color "auto" deja que la paleta del estilo mande en la letra. */
function setLyricColor(value: string) {
  const auto = !HEX_COLOR.test(value);
  el.pLyricColor.dataset.auto = auto ? "1" : "0";
  el.pLyricColor.value = auto ? "#ffffff" : value;
  el.lyricColorAuto.disabled = auto;
}

function familyOf(template: TemplateOption | undefined): FamilyKey {
  // La familia declarada en el manifiesto manda; los booleanos de backdrop
  // quedan como derivación de compatibilidad.
  if (template?.family) return template.family;
  if (template?.editorial) return "editorial";
  if (template?.gradient) return "lyrics";
  return "chicha";
}

/** Identidad de una familia, desde `templates/familias/<id>.json`. */
function familyInfo(family: FamilyKey): {
  label: string;
  desc: string;
  fontNote: string;
} {
  const f = families.find((x) => x.id === family);
  return f
    ? { label: f.label, desc: f.desc, fontNote: f.font_note }
    : { label: family, desc: "", fontNote: "" };
}

/** Menús de una familia: estilos, paletas y subrayados, desde sus datos.
 * Los tres vacíos = la familia no usa el sistema de color de letra.
 */
function familyMenus(family: FamilyKey): {
  styles: string[];
  palettes: string[];
  underlines: string[];
} {
  const f = families.find((x) => x.id === family);
  return {
    styles: f?.lyric_styles ?? [],
    palettes: f?.palettes ?? [],
    underlines: f?.underlines ?? [],
  };
}

const STYLE_LABELS: Record<string, string> = {
  gradient: "Degradado",
  solid: "Color plano",
  neon: "Neón",
  shadow: "Sombra dura",
};

const PALETTE_LABELS: Record<string, string> = {
  chicha: "Chicha",
  fuego: "Fuego",
  lima: "Lima",
  oceano: "Océano",
  violeta: "Violeta",
  dorado: "Dorado",
  cine: "Cine",
};

const UNDERLINE_LABELS: Record<string, string> = {
  brush: "Pincelada",
  thin: "Línea fina",
  none: "Sin subrayado",
};

/**
 * Rehace las opciones de un selector con las de la familia activa. Un valor
 * guardado fuera de la lista se conserva como «heredado» para no romper el
 * WYSIWYG de proyectos viejos.
 */
function setChoices(
  select: HTMLSelectElement,
  allowed: string[],
  labels: Record<string, string>,
): boolean {
  const current = select.value;
  const legacy = current !== "" && !allowed.includes(current);
  select.replaceChildren();
  for (const value of allowed) {
    const option = document.createElement("option");
    option.value = value;
    option.textContent = labels[value] ?? value;
    select.appendChild(option);
  }
  if (legacy) {
    const option = document.createElement("option");
    option.value = current;
    option.textContent = `${labels[current] ?? current} (heredado)`;
    select.appendChild(option);
  }
  if (current) select.value = current;
  return legacy;
}

/** Aviso discreto para un valor heredado que el render sigue respetando. */
function setLegacyNote(node: HTMLElement, value: string, labels: Record<string, string>, visible: boolean) {
  node.textContent = visible
    ? `«${labels[value] ?? value}» no pertenece a esta familia; se conserva para no cambiar el render. Restablecer esta familia lo corrige.`
    : "";
  node.classList.toggle("hidden", !visible);
}

/** Perfil inicial de una familia, derivado de los defaults de su manifiesto.
 * La fábrica de estilo/paleta/subrayado cuando el manifiesto no declara valor
 * es el primer ítem del menú de la familia (regla del contrato).
 */
function defaultTypeProfile(template: TemplateOption | undefined): TypeProfile {
  const menus = familyMenus(template ? familyOf(template) : "chicha");
  return {
    font: template?.default_font ?? "lilita_one",
    weight: template?.default_lyric_weight ?? "normal",
    size: template?.default_lyric_size ?? 1,
    color: template?.default_lyric_color ?? "auto",
    align: template?.default_lyric_align ?? "center",
    lines: template?.default_lyric_lines ?? 3,
    lyric_style: template?.default_lyric_style ?? menus.styles[0],
    palette: template?.default_palette ?? menus.palettes[0],
    underline: template?.default_underline ?? menus.underlines[0],
    backdrop_palette: template?.default_backdrop_palette ?? "auto",
    backdrop_color: "#1b0b33",
    backdrop_glow: "#7c3aed",
    backdrop_intensity: 0.6,
    backdrop_direction: "diagonal",
  };
}

function readTypeProfile(): TypeProfile {
  return {
    font: el.pFont.value,
    weight: el.pLyricWeight.value,
    size: Number(el.pLyricSize.value),
    color: el.pLyricColor.dataset.auto === "0" ? el.pLyricColor.value : "auto",
    align: el.pLyricAlign.value,
    lines: Number(el.pLyricLines.value),
    lyric_style: el.pStyle.value,
    palette: el.pPalette.value,
    underline: el.pUnderline.value,
    backdrop_palette: el.pBackdrop.value,
    backdrop_color: el.pBackdropColor.value,
    backdrop_glow: el.pBackdropGlow.value,
    backdrop_intensity: Number(el.pBackdropIntensity.value),
    backdrop_direction: el.pBackdropDirection.value,
  };
}

/** Aplica un perfil de familia a los controles.
 *
 * El bloque de fondo solo se aplica si la plantilla destino lo usa: el perfil
 * de Chicha o Editorial lo lleva guardado, pero restaurarlo no tendría efecto.
 */
function applyTypeProfile(profile: TypeProfile, template: TemplateOption | undefined) {
  populateFonts(profile.font);
  el.pFont.value = profile.font;
  populateWeights(profile.weight);
  el.pLyricWeight.value = profile.weight;
  el.pLyricSize.value = String(profile.size);
  setLyricColor(profile.color);
  el.pLyricAlign.value = profile.align;
  el.pLyricLines.value = String(profile.lines);
  if (profile.lyric_style) el.pStyle.value = profile.lyric_style;
  if (profile.palette) el.pPalette.value = profile.palette;
  if (profile.underline) el.pUnderline.value = profile.underline;
  if (template?.gradient) {
    if (profile.backdrop_palette) el.pBackdrop.value = profile.backdrop_palette;
    if (profile.backdrop_color) el.pBackdropColor.value = profile.backdrop_color;
    if (profile.backdrop_glow) el.pBackdropGlow.value = profile.backdrop_glow;
    if (profile.backdrop_intensity !== undefined) {
      el.pBackdropIntensity.value = String(profile.backdrop_intensity);
    }
    if (profile.backdrop_direction) el.pBackdropDirection.value = profile.backdrop_direction;
  }
}

/** Guarda en memoria el perfil de la familia activa antes de cambiar de plantilla. */
function captureActiveTypeProfile() {
  familyProfiles[activeFamily] = readTypeProfile();
}

/** Barras que muestran su diferencia respecto al valor por defecto. */
const RANGE_IDS = [
  "p-artwork-x",
  "p-artwork-y",
  "p-artwork-zoom",
  "p-editorial-cover-scale",
  "p-editorial-cover-x",
  "p-editorial-cover-y",
  "p-editorial-logo-scale",
  "p-editorial-logo-x",
  "p-editorial-logo-y",
  "p-editorial-title-scale",
  "p-photo-text-x",
  "p-photo-text-y",
  "p-editorial-artist-scale",
  "p-editorial-timeline-scale",
  "p-meta-group-x",
  "p-meta-group-y",
  "p-meta-album",
  "p-meta-label",
  "p-meta-year",
  "p-lyric-size",
  "p-backdrop-intensity",
] as const;

type RangeReadout = {
  input: HTMLInputElement;
  output: HTMLOutputElement;
  tick: HTMLSpanElement;
};

/** Añade a una barra su lectura de diferencia y la marca del valor por defecto. */
function enhanceRange(input: HTMLInputElement): RangeReadout {
  const label = input.closest("label");
  const head = document.createElement("span");
  head.className = "range-head";
  const name = document.createElement("span");
  name.className = "range-name";
  if (label) {
    while (label.firstChild && label.firstChild !== input) {
      name.appendChild(label.firstChild);
    }
  }
  head.appendChild(name);
  const output = document.createElement("output");
  output.className = "range-readout";
  output.setAttribute("for", input.id);
  output.textContent = "0";
  output.title = "Diferencia respecto al valor por defecto";
  head.appendChild(output);

  const wrap = document.createElement("span");
  wrap.className = "range-wrap";
  if (label) {
    label.insertBefore(head, input);
    label.insertBefore(wrap, input);
  }
  wrap.appendChild(input);
  const tick = document.createElement("span");
  tick.className = "range-tick";
  tick.setAttribute("aria-hidden", "true");
  wrap.appendChild(tick);
  return { input, output, tick };
}

const rangeReadouts = RANGE_IDS.map((id) => enhanceRange($<HTMLInputElement>(id)));

function activeTemplate(): TemplateOption | undefined {
  return templates.find((t) => t.id === el.pTemplate.value);
}

/** Valor de fábrica de una barra según la plantilla activa. */
function rangeDefault(input: HTMLInputElement): number {
  const template = activeTemplate();
  const profile = defaultTypeProfile(template);
  switch (input.id) {
    case "p-lyric-size":
      return profile.size;
    case "p-editorial-logo-scale":
      return template?.default_logo_scale ?? 1;
    case "p-editorial-logo-x":
      return template?.default_logo_x ?? (Number(input.defaultValue) || 0);
    case "p-editorial-logo-y":
      return template?.default_logo_y ?? (Number(input.defaultValue) || 0);
    default:
      return Number(input.defaultValue) || 0;
  }
}

function rangeDecimals(input: HTMLInputElement): number {
  const step = input.step;
  if (!step || step === "any") return 0;
  const dot = step.indexOf(".");
  return dot === -1 ? 0 : step.length - dot - 1;
}

function trimZeros(value: string): string {
  return value.includes(".") ? value.replace(/\.?0+$/, "") : value;
}

/** Pinta en cada barra cuánto se alejó del valor por defecto (+/−). */
function syncRangeReadouts() {
  for (const { input, output, tick } of rangeReadouts) {
    const base = rangeDefault(input);
    const decimals = rangeDecimals(input);
    const factor = 10 ** decimals;
    const delta = Math.round((Number(input.value) - base) * factor) / factor;
    const zero = delta === 0;
    const magnitude = trimZeros(Math.abs(delta).toFixed(decimals));
    const sign = zero ? "" : delta > 0 ? "+" : "−";
    output.textContent = `${sign}${magnitude}`;
    output.dataset.state = zero ? "default" : delta > 0 ? "up" : "down";

    const current = trimZeros(Number(input.value).toFixed(decimals));
    const defaultValue = trimZeros(base.toFixed(decimals));
    output.title = `Ahora ${current} · por defecto ${defaultValue}`;
    output.setAttribute(
      "aria-label",
      `Diferencia respecto al valor por defecto: ${sign}${magnitude}`,
    );

    const min = Number(input.min);
    const max = Number(input.max);
    const pct = max > min ? Math.round(((base - min) / (max - min)) * 1000) / 10 : 0;
    tick.style.left = `calc(8px + ${pct}% - ${(pct * 0.16).toFixed(2)}px)`;
    tick.title = `Valor por defecto: ${defaultValue}`;
  }
}
syncRangeReadouts();

/* --- punto de cambios por pestaña ----------------------------------------- */

type PanelControl = HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement;

/** Selects cuyo valor de fábrica viene del manifiesto de la plantilla activa. */
const SELECT_DEFAULT_FIELDS: Partial<Record<string, keyof TemplateOption>> = {
  "p-ficha": "default_ficha",
  "p-font": "default_font",
  "p-style": "default_lyric_style",
  "p-palette": "default_palette",
  "p-underline": "default_underline",
  "p-highlight": "default_highlight",
  "p-backdrop": "default_backdrop_palette",
  "p-lyric-weight": "default_lyric_weight",
  "p-lyric-align": "default_lyric_align",
  "p-lyric-lines": "default_lyric_lines",
};

/** Variación editorial activa: es la fábrica de sus tres colores. */
function editorialPaletteById(): EditorialPalette | null {
  const id = project?.params.editorial_palette;
  if (!id) return null;
  return editorialPalettes.find((p) => p.id === id) ?? null;
}

/** Valor de fábrica de un control; null = no rastreado. */
function controlDefault(c: PanelControl): string | null {
  if (c instanceof HTMLSelectElement) {
    // Fábricas fijas: no dependen de la plantilla ni del proyecto.
    if (c.id === "p-fps") return "30";
    if (c.id === "p-backdrop-direction") return "diagonal";
    if (c.id === "p-end-transition") return "fade";
    const field = SELECT_DEFAULT_FIELDS[c.id];
    if (!field) return null;
    const value = activeTemplate()?.[field];
    if (value !== null && value !== undefined) return String(value);
    // Sin default en el manifiesto: la fábrica es el primer ítem del menú de
    // la familia (p. ej. T2 o T3 sin estilo/paleta/subrayado declarados).
    // Coincide con los tres fallbacks que antes vivían aquí a mano. p-ficha
    // sin región queda deshabilitada y oculta en syncFormatUi.
    const family = familyOf(activeTemplate());
    if (c.id === "p-style") return familyMenus(family).styles[0] ?? null;
    if (c.id === "p-palette") return familyMenus(family).palettes[0] ?? null;
    if (c.id === "p-underline") return familyMenus(family).underlines[0] ?? null;
    return null;
  }
  if (c instanceof HTMLInputElement) {
    if (c.type === "range") return String(rangeDefault(c));
    if (c.type === "checkbox") return c.defaultChecked ? "checked" : "unchecked";
    if (c.type === "color") {
      const palette = editorialPaletteById();
      if (c.id === "p-editorial-bg" && palette) return palette.background.toLowerCase();
      if (c.id === "p-editorial-support" && palette) return palette.support.toLowerCase();
      if (c.id === "p-editorial-accent" && palette) return palette.accent.toLowerCase();
      return c.defaultValue.trim().toLowerCase();
    }
    return c.defaultValue.trim();
  }
  return c.defaultValue.trim();
}

/** Comparación con tolerancia al paso en las barras y a las mayúsculas en colores. */
function controlEquals(c: PanelControl, def: string): boolean {
  if (c instanceof HTMLInputElement && c.type === "range") {
    const factor = 10 ** rangeDecimals(c);
    return Math.round((Number(c.value) - Number(def)) * factor) === 0;
  }
  if (c instanceof HTMLInputElement && c.type === "checkbox") {
    return (c.checked ? "checked" : "unchecked") === def;
  }
  if (c instanceof HTMLInputElement && c.type === "color") {
    return c.value.toLowerCase() === def;
  }
  return c.value.trim() === def;
}

/** Cambios de medios: la fábrica es la portada del audio. Una imagen propia
 * (o quitarla), una insignia o un logo propio encienden el punto de Diseño
 * solo si su grupo está visible en la plantilla activa.
 */
function panelMediaDirty(tab: TabName): boolean {
  if (tab !== "diseno" || !project) return false;
  const params = project.params;
  const visible = (e: HTMLElement) => !e.classList.contains("hidden");
  if (visible(el.artworkGroup) && (!!params.artwork_path || params.artwork_none)) {
    return true;
  }
  if (visible(el.editorialMedia) && !!params.badge_path) return true;
  return visible(el.editorialLogo) && !!params.editorial_logo_path;
}

/** Pinta el punto ● de cada pestaña cuando algún control aplicable difiere de fábrica.
 *
 * Un control deshabilitado o dentro de un subgrupo oculto no tiene efecto en la
 * plantilla activa y no enciende el punto; la pestaña inactiva no cuenta como
 * subgrupo oculto porque su contenido sigue siendo el del usuario.
 */
function syncTabDots() {
  for (const tab of TAB_NAMES) {
    const controls = tabPanels[tab].querySelectorAll<PanelControl>("input, select, textarea");
    let dirty = false;
    for (const c of controls) {
      if (c.disabled || c.closest(".hidden:not(.tabpanel)")) continue;
      const def = controlDefault(c);
      if (def === null || controlEquals(c, def)) continue;
      dirty = true;
      break;
    }
    if (!dirty) dirty = panelMediaDirty(tab);
    tabButtons[tab].dataset.dirty = dirty ? "true" : "false";
  }
}

const kb = (bytes: number) =>
  bytes > 1_048_576
    ? `${(bytes / 1_048_576).toFixed(1)} MB`
    : `${Math.round(bytes / 1024)} KB`;

function setStatus(text: string, kind: "info" | "error" | "ok" = "info") {
  el.status.textContent = text;
  el.status.dataset.kind = kind;
}

function updateExportEnabled() {
  el.export.disabled =
    !project || !project.has_lyrics || project.synced === 0 || !ffmpegOk;
}

type PreviewQuality = "auto" | "1" | "0.75" | "0.5";

const PREVIEW_QUALITY_KEY = "kumbia.previewQuality";

function readPreviewQuality(): PreviewQuality {
  try {
    const value = localStorage.getItem(PREVIEW_QUALITY_KEY);
    if (value === "1" || value === "0.75" || value === "0.5") return value;
  } catch {
    // Sin localStorage se usa la automática.
  }
  return "auto";
}

let previewQuality: PreviewQuality = readPreviewQuality();

/** Ancho nativo del formato activo, el mismo del MP4. */
function nativePreviewWidth(): number {
  return el.pFormat.value === "vertical" ? 1080 : 1920;
}

/** Ancho real de la previsualización en píxeles. */
function previewWidth(): number {
  if (!playing && previewQuality !== "auto") {
    const native = nativePreviewWidth() * Number(previewQuality);
    return Math.min(1920, Math.max(400, Math.round(native)));
  }
  const dpr = window.devicePixelRatio || 1;
  const full = Math.round(el.frame.clientWidth * dpr);
  // Al reproducir se baja la resolución: el movimiento fluido importa más que
  // el detalle fino, y al pausar vuelve la nitidez completa.
  const cap = playing ? 960 : 1600;
  return Math.min(cap, Math.max(400, full));
}

function syncPreviewQualityNote() {
  const width = nativePreviewWidth();
  const height = el.pFormat.value === "vertical" ? width * (16 / 9) : width * (9 / 16);
  if (previewQuality === "auto") {
    el.previewQualityNote.textContent =
      "Automática: hasta 1600 px en pausa y 960 px al reproducir.";
    return;
  }
  const percent = Math.round(Number(previewQuality) * 100);
  el.previewQualityNote.textContent =
    `${percent} %: ${width}×${Math.round(height)} en pausa; ` +
    "al reproducir se usa la resolución fluida.";
}

el.pPreviewQuality.value = previewQuality;
syncPreviewQualityNote();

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

/** Ajusta el contenedor de videos al área real de la imagen de preview. */
function positionEndOverlay() {
  const img = el.preview.getBoundingClientRect();
  const frame = el.frame.getBoundingClientRect();
  if (img.width === 0 || img.height === 0) {
    el.endOverlay.classList.add("hidden");
    return;
  }
  el.endOverlay.style.left = `${img.left - frame.left}px`;
  el.endOverlay.style.top = `${img.top - frame.top}px`;
  el.endOverlay.style.width = `${img.width}px`;
  el.endOverlay.style.height = `${img.height}px`;
}

function syncOverlayVideo(
  video: HTMLVideoElement,
  show: boolean,
  relative: number,
  holdAt?: number,
  mediaStart = 0,
) {
  video.classList.toggle("hidden", !show);
  if (!show) {
    video.pause();
    return;
  }
  if (video.readyState < 1) return;
  const end = holdAt ?? Math.max(0, (video.duration || 0) - 0.04);
  const target = mediaStart + relative;
  if (target >= end) {
    video.pause();
    if (Math.abs(video.currentTime - end) > 0.05) video.currentTime = end;
    return;
  }
  if (playing) {
    if (Math.abs(video.currentTime - target) > 0.3) video.currentTime = target;
    if (video.paused) void video.play().catch(() => {});
  } else {
    video.pause();
    if (Math.abs(video.currentTime - target) > 0.05) video.currentTime = target;
  }
}

/** Muestra el video del cierre cuando el cabezal entra en su ventana. */
function syncEndScreenPreview(tMs: number) {
  const params = project?.params;
  if (!params || subscribeUrl === null && tiktokUrl === null) {
    el.endOverlay.classList.add("hidden");
    return;
  }
  positionEndOverlay();
  const vertical = el.pFormat.value === "vertical";
  const tiktok = vertical && params.tiktok_end_screen_enabled;
  const youtube = params.end_screen_enabled && !tiktok;
  const duration = Math.max(
    0,
    (tiktok ? params.tiktok_end_screen_duration : params.end_screen_duration) * 1000,
  );
  const toMs = project
    ? Math.max(
        0,
        Math.min(
          project.duration_ms,
          Math.round(Number(el.to.value) * 1000) || project.duration_ms,
        ),
      )
    : 0;
  const start = vertical ? toMs + 1000 : toMs - duration;
  const active = duration > 0 && tMs >= start && tMs < start + duration;
  const relative = (tMs - start) / 1000;

  const showTiktok = active && tiktok && tiktokUrl !== null;
  const showSubscribe =
    active && youtube && params.end_screen_show_subscribe_video && subscribeUrl !== null;
  const subDelay = params.end_screen_transition === "fade" && duration >= 3800 ? 0.4 : 0;
  const subRel = relative - subDelay;
  const subDuration = 3.34;
  const subActive = showSubscribe && subRel >= 0 && subRel < subDuration;
  el.endOverlay.classList.toggle("hidden", !showTiktok && !subActive);
  el.endTiktokVideo.classList.toggle("hidden", !showTiktok);
  el.endSubscribeWrap.classList.toggle("hidden", !subActive);

  if (showTiktok) {
    if (el.endTiktokVideo.dataset.src !== tiktokUrl) {
      el.endTiktokVideo.src = tiktokUrl!;
      el.endTiktokVideo.dataset.src = tiktokUrl!;
    }
    syncOverlayVideo(el.endTiktokVideo, true, relative);
  } else {
    syncOverlayVideo(el.endTiktokVideo, false, relative);
  }

  if (showSubscribe) {
    if (el.endSubscribeVideo.dataset.src !== subscribeUrl) {
      el.endSubscribeVideo.src = subscribeUrl!;
      el.endSubscribeVideo.dataset.src = subscribeUrl!;
    }
    const box = el.endOverlay.getBoundingClientRect();
    const cardW = (vertical ? 0.80 : 0.44) * box.width;
    const cardH = (cardW * 240) / 1040;
    const x = (box.width - cardW) / 2;
    const y = vertical ? box.height * 0.76 : box.height * 0.65;
    el.endSubscribeWrap.style.left = `${x}px`;
    el.endSubscribeWrap.style.top = `${y}px`;
    el.endSubscribeWrap.style.width = `${cardW}px`;
    el.endSubscribeWrap.style.height = `${cardH}px`;
    const scale = cardW / 1040;
    el.endSubscribeVideo.style.width = `${1920 * scale}px`;
    el.endSubscribeVideo.style.height = `${1080 * scale}px`;
    el.endSubscribeVideo.style.left = `${-440 * scale}px`;
    el.endSubscribeVideo.style.top = `${-790 * scale}px`;
    syncOverlayVideo(el.endSubscribeVideo, subActive, Math.max(0, subRel), subDuration, 0);
  } else {
    syncOverlayVideo(el.endSubscribeVideo, false, relative);
  }
}

el.preview.addEventListener("load", positionEndOverlay);

/** Pide el fotograma del cabezal. Si `force` es true y hay uno en vuelo, encola el último. */
async function requestFrame(t: number, force = false) {
  syncEndScreenPreview(t);
  if (inFlight) {
    if (force) pendingFrame = t;
    return;
  }
  inFlight = true;
  const token = ++frameRequest;
  try {
    // Llegan bytes PNG crudos, no una URL base64: menos peso por fotograma.
    const endMs = project
      ? Math.max(
          0,
          Math.min(
            project.duration_ms,
            Math.round(Number(el.to.value) * 1000) || project.duration_ms,
          ),
        )
      : 0;
    const bytes = await invoke<ArrayBuffer>("preview_frame", {
      tMs: Math.round(t),
      width: previewWidth(),
      endMs,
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
  const list = templates.filter(
    (t) => t.format === format && (!t.hidden || t.id === selectedId),
  );
  if (list.length === 0) return;

  el.pTemplate.replaceChildren();
  // Los grupos llegan de los datos: agregar una familia no toca este código.
  const groups: { key: FamilyKey; label: string }[] = families.map((f) => ({
    key: f.id,
    label: f.label,
  }));
  if (groups.length === 0) {
    // Sin catálogo de familias (arranque degradado) la lista queda plana.
    for (const t of list) {
      const opt = document.createElement("option");
      opt.value = t.id;
      opt.textContent = t.name;
      opt.disabled = t.hidden;
      el.pTemplate.appendChild(opt);
    }
  }
  for (const group of groups) {
    const items = list.filter((t) => familyOf(t) === group.key);
    if (items.length === 0) continue;
    const optgroup = document.createElement("optgroup");
    optgroup.label = group.label;
    for (const t of items) {
      const opt = document.createElement("option");
      opt.value = t.id;
      opt.textContent = t.name;
      opt.disabled = t.hidden;
      optgroup.appendChild(opt);
    }
    el.pTemplate.appendChild(optgroup);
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
  const family = familyOf(active);
  const info = familyInfo(family);
  const gradient = !!active?.gradient;
  const editorial = !!active?.editorial;
  const lyricFamily = gradient || editorial;
  const hasArtwork = !!active?.has_artwork;
  const hasLogo = !!active?.has_logo;

  // Identidad: la familia se entiende sin leer el nombre del diseño.
  el.familyBadge.textContent = info.label;
  el.familyDesc.textContent = info.desc;
  const other = format === "vertical" ? "16:9" : "9:16";
  const otherVersion = format === "vertical" ? "horizontal" : "vertical";
  el.formatNote.textContent =
    `Al cambiar a ${other} se usa la versión ${otherVersion} y se conserva la ` +
    "composición propia de cada formato. La canción, la letra y las imágenes " +
    "elegidas se comparten.";

  // Canción: nivel de ficha y nombre del artista viven junto a los metadatos.
  el.fichaField.classList.toggle("hidden", !active?.has_ficha);
  el.pFicha.disabled = active ? !active.has_ficha : format === "vertical";
  el.editorialArtistField.classList.toggle("hidden", !hasArtwork);
  el.trackSection.classList.remove("hidden");
  syncEndScreenUi();

  // Imagen: portada solo si la plantilla la usa; insignia y disco en Editorial.
  el.artworkGroup.classList.toggle("hidden", !hasArtwork);
  el.editorialMedia.classList.toggle("hidden", !editorial || !active?.has_cover);
  el.imageNote.classList.toggle("hidden", hasArtwork || editorial || hasLogo);
  el.imageSection.classList.toggle("hidden", !hasArtwork && !editorial && !hasLogo);
  el.logoAdjust.classList.toggle("hidden", !hasLogo);

  // Letra: etiquetas por familia y nota para la composición de chicha.
  el.fontLabel.textContent = gradient
    ? "Tipografía de la letra"
    : editorial
      ? "Tipografía de la familia"
      : "Tipografía de la letra";
  el.fontNote.textContent = info.fontNote;
  el.typeNote.classList.toggle("hidden", lyricFamily);
  const allowedFonts = active && active.fonts.length > 0 ? active.fonts : null;
  const fontValue = el.pFont.value;
  const fontLegacy = !!allowedFonts && !!fontValue && !allowedFonts.includes(fontValue);
  el.typeLegacy.textContent = fontLegacy
    ? `«${fontLabel(fontValue)}» no pertenece a esta familia; se conserva como heredada para no cambiar el render. Restablecer esta familia la corrige.`
    : "";
  el.typeLegacy.classList.toggle("hidden", !fontLegacy);

  // Color y fondo: un solo sistema por familia.
  el.backdropControls.classList.toggle("hidden", !gradient);
  el.pBackdrop.disabled = !gradient;
  el.pBackdropDirection.disabled = !gradient;
  el.pBackdropIntensity.disabled = !gradient;
  el.pBackdropColor.disabled = !gradient;
  el.pBackdropGlow.disabled = !gradient;

  // Color y fondo: un solo sistema por familia, leído de sus menús. Los tres
  // menús vacíos = la familia no usa el sistema de color de letra.
  const menus = familyMenus(family);
  const sinSistema =
    menus.styles.length === 0 &&
    menus.palettes.length === 0 &&
    menus.underlines.length === 0;
  el.lyricColorControls.classList.toggle("hidden", sinSistema);
  if (!sinSistema) {
    const styleLegacy = setChoices(el.pStyle, menus.styles, STYLE_LABELS);
    const paletteLegacy = setChoices(el.pPalette, menus.palettes, PALETTE_LABELS);
    const underlineLegacy = setChoices(
      el.pUnderline,
      menus.underlines,
      UNDERLINE_LABELS,
    );
    setLegacyNote(el.styleLegacy, el.pStyle.value, STYLE_LABELS, styleLegacy);
    setLegacyNote(el.paletteLegacy, el.pPalette.value, PALETTE_LABELS, paletteLegacy);
    setLegacyNote(el.underlineLegacy, el.pUnderline.value, UNDERLINE_LABELS, underlineLegacy);
  } else {
    for (const note of [el.styleLegacy, el.paletteLegacy, el.underlineLegacy]) {
      note.textContent = "";
      note.classList.add("hidden");
    }
  }
  // El botón automático habla del sistema de color del motor: en Editorial el
  // auto es el acento, no la paleta.
  el.lyricColorAuto.textContent = editorial ? "Usar el acento" : "Usar la paleta";

  // La tipografía a medida es de las familias Gradiente y Editorial: en las demás
  // plantillas el motor conserva su composición.
  el.pLyricSize.disabled = !lyricFamily;
  el.pLyricWeight.disabled = !lyricFamily;
  el.pLyricColor.disabled = !lyricFamily;
  el.lyricColorAuto.disabled = !lyricFamily || el.pLyricColor.dataset.auto !== "0";
  el.pLyricAlign.disabled = !lyricFamily;
  el.pLyricLines.disabled = !lyricFamily;
  el.resetFamilyType.classList.toggle("hidden", !lyricFamily);

  syncEditorialUi(false);
  const vertical = format === "vertical";
  el.clipFields.classList.toggle("hidden", !vertical);
  el.fromNow.classList.toggle("hidden", !vertical);
  el.fromNow.disabled = !project;
  el.toNow.classList.toggle("hidden", !vertical);
  el.toNow.disabled = !project;
  syncEndScreenUi();
  syncEndScreenPreview(currentTimeMs());
  syncArtworkUi(false);
  syncTabDots();
  syncPreviewQualityNote();
}

/** Punto focal y zoom del formato visible.
 *
 * Horizontal y vertical son independientes: acercar el rostro en 9:16 no
 * mueve la foto del 16:9. Los proyectos viejos caen al valor legado.
 */
function currentFraming() {
  const fallback = { x: 0.5, y: 0.5, zoom: 1 };
  if (!project) return fallback;
  const p = project.params;
  if (el.pFormat.value === "vertical") {
    return { x: p.artwork_focus_x, y: p.artwork_focus_y, zoom: p.artwork_zoom };
  }
  return {
    x: p.artwork_h_focus_x ?? p.artwork_focus_x,
    y: p.artwork_h_focus_y ?? p.artwork_focus_y,
    zoom: p.artwork_h_zoom ?? p.artwork_zoom,
  };
}

function syncArtworkUi(syncValues = true) {
  const hidden = !!project?.params.artwork_none;
  const custom = !hidden && !!(project?.params.artwork_path);
  const embedded = !hidden && !!project?.has_audio_cover;
  el.artworkStatus.textContent = hidden
    ? "Sin portada."
    : custom
      ? "Imagen personalizada."
      : embedded
        ? "Portada del audio."
        : "Sin portada; elige una imagen.";
  el.resetArtwork.disabled = !custom && !hidden;
  el.clearArtwork.disabled = hidden || (!custom && !embedded);
  const active = templates.find((t) => t.id === el.pTemplate.value);
  const supportsFraming = !!active?.framing || el.pFormat.value === "vertical";
  el.artworkFraming.classList.toggle("hidden", !supportsFraming);
  if (syncValues) {
    const framing = currentFraming();
    el.pArtworkX.value = String(framing.x);
    el.pArtworkY.value = String(framing.y);
    el.pArtworkZoom.value = String(framing.zoom);
  }
  syncRangeReadouts();
}

function updateTime(t: number) {
  el.time.textContent = mmss(t);
  el.lyricsTime.textContent = mmssPrecise(t);
  el.scrub.value = String(Math.round(t));
  if (!lyricsScrubbing) el.lyricsScrub.value = String(Math.round(t));
  audio.volume = effectiveVolume(t);
}

function scheduleSave(delay = 400) {
  if (!project) return;
  syncFormatUi();
  if (saving !== null) window.clearTimeout(saving);
  saving = window.setTimeout(() => {
    saving = null;
    void saveNow();
  }, delay);
}

/** Guarda el proyecto ya mismo. Devuelve si la escritura salió bien. */
async function saveNow(): Promise<boolean> {
  if (!project) return false;
  const params: Params = currentParams();
  const meta = readMeta();
  const fps = Number(el.pFps.value);
  const formatProfiles = captureFormatProfiles(params, fps);
  try {
    const result = await invoke<ApplyResult>("apply_params", {
      params,
      meta,
      fps,
      formatProfiles,
    });
    project.params = params;
    project.meta = meta;
    project.fps = fps;
    project.format_profiles = formatProfiles;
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

/** Vuelca un proyecto completo en los controles de la ventana. */
function fillParams(params: Params, fps: number) {
  el.pFicha.value = params.ficha;
  el.pFormat.value = params.format;
  const defaultId = params.format === "vertical" ? "T3" : "T1_POLAROID";
  populateTemplates(params.format, params.template ?? defaultId);
  familyProfiles = { ...(params.family_profiles ?? {}) };
  const active = templates.find((t) => t.id === el.pTemplate.value);
  activeFamily = familyOf(active);
  const profile =
    familyProfiles[activeFamily] ?? {
      font: params.font,
      weight: params.lyric_weight,
      size: params.lyric_size,
      color: params.lyric_color,
      align: params.lyric_align,
      lines: params.lyric_lines,
    };
  // Campos de aspecto del perfil: si el sidecar no los trae, se siembran desde
  // params — el snapshot por formato manda al abrir y al cambiar de formato.
  profile.lyric_style ??= params.lyric_style;
  profile.palette ??= params.palette;
  profile.underline ??= params.underline;
  profile.backdrop_palette ??= params.backdrop_palette;
  profile.backdrop_color ??= params.backdrop_color;
  profile.backdrop_glow ??= params.backdrop_glow;
  profile.backdrop_intensity ??= params.backdrop_intensity;
  profile.backdrop_direction ??= params.backdrop_direction;
  familyProfiles[activeFamily] = profile;
  applyTypeProfile(profile, active);
  el.pStyle.value = params.lyric_style;
  el.pHighlight.value = params.highlight;
  el.pPalette.value = params.palette;
  el.pBackdrop.value = params.backdrop_palette;
  el.pBackdropColor.value = hexOr(params.backdrop_color, "#1b0b33");
  el.pBackdropGlow.value = hexOr(params.backdrop_glow, "#7c3aed");
  el.pBackdropIntensity.value = String(params.backdrop_intensity);
  el.pBackdropDirection.value = params.backdrop_direction;
  el.pUnderline.value = params.underline;
  el.pFps.value = String(fps);
  const durationS = (project?.duration_ms ?? 0) / 1000;
  el.from.value = (params.clip_from ?? 0).toFixed(1);
  el.to.value = (params.clip_to ?? durationS).toFixed(1);
  fillEditorial(params);
  fillEndScreen(params);
  syncBadgeUi();
  syncFormatUi();
  syncArtworkUi();
}

let editorialChoice = "referencia";

function editorialPreset(id: string): EditorialPalette | undefined {
  return editorialPalettes.find((preset) => preset.id === id);
}

function fillEditorial(params: Params) {
  editorialChoice = params.editorial_palette;
  const preset = editorialPreset(editorialChoice);
  el.pEditorialBg.value = preset
    ? preset.background
    : hexOr(params.editorial_bg, "#e9713d");
  el.pEditorialSupport.value = preset
    ? preset.support
    : hexOr(params.editorial_support, "#f6f6f6");
  el.pEditorialAccent.value = preset
    ? preset.accent
    : hexOr(params.editorial_accent, "#101010");
  const editorial = !!activeTemplate()?.editorial;
  el.pEditorialArtist.checked = editorial
    ? params.editorial_show_artist
    : params.photo_text_enabled;
  el.pEditorialPhoto.value = params.editorial_photo_text;
  el.pPhotoTextX.value = String(params.photo_text_offset_x);
  el.pPhotoTextY.value = String(params.photo_text_offset_y);
  el.pEditorialCover.checked = params.editorial_show_cover;
  el.pEditorialScale.value = String(params.editorial_cover_scale);
  el.pEditorialCoverX.value = String(params.editorial_cover_x);
  el.pEditorialCoverY.value = String(params.editorial_cover_y);
  el.pEditorialLogo.checked = params.editorial_show_logo;
  const logo = activeTemplate();
  // Sin ajuste propio, los sliders muestran la fábrica del manifiesto. Un
  // proyecto viejo trae los `editorial_logo_*` anteriores y no debe mover el
  // logo al abrirse.
  const useLogoParams =
    params.logo_customized || !!params.editorial_logo_path || !logo?.has_wordmark;
  el.pEditorialLogoScale.value = String(
    useLogoParams ? params.editorial_logo_scale : (logo?.default_logo_scale ?? params.editorial_logo_scale),
  );
  el.pEditorialLogoX.value = String(
    useLogoParams ? params.editorial_logo_x : (logo?.default_logo_x ?? params.editorial_logo_x),
  );
  el.pEditorialLogoY.value = String(
    useLogoParams ? params.editorial_logo_y : (logo?.default_logo_y ?? params.editorial_logo_y),
  );
  el.pEditorialLyricOffset.value = String(params.editorial_lyric_offset);
  el.pEditorialTitleScale.value = String(params.editorial_title_scale);
  el.pEditorialArtistScale.value = String(params.editorial_artist_scale);
  el.pEditorialTimelineScale.value = String(params.editorial_timeline_scale);
  el.pMetaGroupX.value = String(params.meta_group_x);
  el.pMetaGroupY.value = String(params.meta_group_y);
  fillMetaScales(params);
  syncLogoUi();
  renderEditorialPalettes();
}

function readMetaScales(): [number, number, number] {
  return [
    Number(el.pMetaAlbum.value),
    Number(el.pMetaLabel.value),
    Number(el.pMetaYear.value),
  ];
}

function writeMetaScales(scales: [number, number, number]) {
  el.pMetaAlbum.value = String(scales[0]);
  el.pMetaLabel.value = String(scales[1]);
  el.pMetaYear.value = String(scales[2]);
  syncRangeReadouts();
}

function fillMetaScales(params: Params) {
  writeMetaScales(
    params.format === "vertical"
      ? [
          params.editorial_meta_v_album,
          params.editorial_meta_v_label,
          params.editorial_meta_v_year,
        ]
      : [
          params.editorial_meta_h_album,
          params.editorial_meta_h_label,
          params.editorial_meta_h_year,
        ],
  );
}

function fillEndScreen(params: Params) {
  el.pEndEnabled.checked = params.end_screen_enabled;
  el.pEndDuration.value = String(params.end_screen_duration);
  el.pEndTiktok.checked = params.tiktok_end_screen_enabled;
  el.pEndTiktokDuration.value = String(params.tiktok_end_screen_duration);
  el.pEndSubscribe.checked = params.end_screen_show_subscribe_video;
  el.pEndTransition.value = params.end_screen_transition;
  el.pEndFade.checked = params.end_screen_audio_fade;
  el.pEndMessage.value = params.end_screen_message;
  el.pEndCta.value = params.end_screen_cta;
  el.pEndLogo.checked = params.end_screen_show_logo;
  el.pEndShowMessage.checked = params.end_screen_show_message;
  el.pEndShowCta.checked = params.end_screen_show_cta;
  el.pEndZones.checked = params.end_screen_show_zones;
  el.pEndVideoLabel.value = params.end_screen_video_label;
  el.pEndPlaylistLabel.value = params.end_screen_playlist_label;
  el.pEndBg.value = hexOr(params.end_screen_bg, "#101010");
  el.pEndText.value = hexOr(params.end_screen_text, "#f4efe2");
  el.pEndAccent.value = hexOr(params.end_screen_accent, "#c6f24b");
  syncEndScreenUi();
}

function syncEndScreenUi() {
  if (!el.endYoutubeFields) return;
  const enabled = el.pEndEnabled.checked;
  const vertical = el.pFormat.value === "vertical";
  // El cierre horizontal solo usa logo y animación; mensaje, llamada y zonas
  // quedan para el cierre vertical.
  el.endYoutubeFields.classList.add("hidden");
  el.endTiktokFields.classList.toggle("hidden", !vertical);
  el.endMessageField.classList.toggle("hidden", !vertical);
  el.endCtaField.classList.toggle("hidden", !vertical);
  el.endShowMessageField.classList.toggle("hidden", !vertical);
  el.endShowCtaField.classList.toggle("hidden", !vertical);
  const controls: (HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement)[] = [
    el.pEndDuration,
    el.pEndSubscribe,
    el.pEndTransition,
    el.pEndFade,
    el.pEndMessage,
    el.pEndCta,
    el.pEndLogo,
    el.pEndShowMessage,
    el.pEndShowCta,
    el.pEndZones,
    el.pEndVideoLabel,
    el.pEndPlaylistLabel,
    el.pEndBg,
    el.pEndText,
    el.pEndAccent,
  ];
  for (const control of controls) control.disabled = !enabled;
  el.pEndTiktokDuration.disabled = !vertical || !el.pEndTiktok.checked;
}

function renderEditorialPalettes() {
  if (editorialPalettes.length === 0) return;
  el.editorialPalettes.replaceChildren();
  for (const preset of editorialPalettes) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "palette-swatch";
    if (preset.id === editorialChoice) button.classList.add("current");
    button.title = preset.name;
    button.setAttribute("aria-label", preset.name);
    for (const color of [preset.background, preset.support, preset.accent]) {
      const stripe = document.createElement("span");
      stripe.style.background = color;
      button.appendChild(stripe);
    }
    button.addEventListener("click", () => {
      editorialChoice = preset.id;
      if (project) project.params.editorial_palette = preset.id;
      el.pEditorialBg.value = preset.background;
      el.pEditorialSupport.value = preset.support;
      el.pEditorialAccent.value = preset.accent;
      renderEditorialPalettes();
      scheduleSave();
    });
    el.editorialPalettes.appendChild(button);
  }
}

function syncEditorialUi(updateColors = false) {
  const template = templates.find((t) => t.id === el.pTemplate.value);
  const editorial = !!template?.editorial;
  const hasLogo = !!template?.has_logo;
  const hasArtwork = !!template?.has_artwork;
  el.editorialControls.classList.toggle("hidden", !editorial);
  el.editorialLogo.classList.toggle("hidden", !hasLogo);
  el.editorialLyricLayout.classList.remove("hidden");
  el.editorialMedia.classList.toggle("hidden", !editorial || !template?.has_cover);
  const controls = [
    el.pEditorialBg,
    el.pEditorialSupport,
    el.pEditorialAccent,
    el.pEditorialCover,
    el.pEditorialScale,
    el.pEditorialLogo,
    el.pEditorialLogoScale,
    el.pEditorialCoverX,
    el.pEditorialCoverY,
    el.pickBadge,
    el.resetBadge,
    el.pickLogo,
    el.resetLogo,
  ];
  for (const control of controls) control.disabled = !editorial;
  el.pEditorialLyricOffset.disabled = false;
  el.pEditorialArtist.disabled = !hasArtwork;
  el.pEditorialPhoto.disabled = !hasArtwork || !el.pEditorialArtist.checked;
  el.pPhotoTextX.disabled = !hasArtwork || !el.pEditorialArtist.checked;
  el.pPhotoTextY.disabled = !hasArtwork || !el.pEditorialArtist.checked;
  const hasCover = editorial && !!template?.has_cover;
  el.pEditorialCover.disabled = !hasCover;
  el.pEditorialScale.disabled = !hasCover;
  el.pEditorialCoverX.disabled = !hasCover;
  el.pEditorialCoverY.disabled = !hasCover;
  el.pickBadge.disabled = !hasCover;
  el.resetBadge.disabled = !hasCover || !project?.params.badge_path;
  const customLogo = !!project?.params.editorial_logo_path;
  const canAdjustLogo = hasLogo;
  const useLogoParams =
    !!project?.params.logo_customized || customLogo || !template?.has_wordmark;
  if (!useLogoParams && template) {
    el.pEditorialLogoScale.value = String(
      template.default_logo_scale ?? el.pEditorialLogoScale.value,
    );
    el.pEditorialLogoX.value = String(template.default_logo_x ?? el.pEditorialLogoX.value);
    el.pEditorialLogoY.value = String(template.default_logo_y ?? el.pEditorialLogoY.value);
  }
  el.pEditorialLogo.disabled = !hasLogo;
  el.pEditorialLogoScale.disabled = !canAdjustLogo || !el.pEditorialLogo.checked;
  el.pEditorialLogoX.disabled = !canAdjustLogo || !el.pEditorialLogo.checked;
  el.pEditorialLogoY.disabled = !canAdjustLogo || !el.pEditorialLogo.checked;
  el.pickLogo.disabled = !hasLogo;
  // Siempre disponible: también limpia una posición global vieja de
  // `plantillas.json` que la UI no puede detectar por sí sola.
  el.resetLogo.disabled = !hasLogo;
  if (editorial && updateColors && project) {
    fillEditorial(project.params);
  }
  syncLogoUi();
}

function syncBadgeUi() {
  if (!project) return;
  const custom = !!project.params.badge_path;
  el.badgeStatus.textContent = custom
    ? "Imagen personalizada."
    : project.has_badge
      ? "Portada del audio."
      : "Sin imagen; el espacio queda vacío.";
  el.resetBadge.disabled = !custom;
}

function syncLogoUi() {
  if (!project) return;
  const template = templates.find((t) => t.id === el.pTemplate.value);
  const hasLogo = !!template?.has_logo;
  const custom = !!project.params.editorial_logo_path;
  if (custom) {
    el.logoStatus.textContent = "Logo personalizado.";
  } else if (template?.has_wordmark) {
    el.logoStatus.textContent = "Logo de la plantilla.";
  } else {
    el.logoStatus.textContent = "Logo del canal.";
  }
  el.resetLogo.textContent = template?.has_wordmark
    ? "Usar el de la plantilla"
    : "Usar el del canal";
  el.resetLogo.disabled = !hasLogo;
}

/** El logo dejó de estar de fábrica: sus valores pasan a mandar sobre el manifiesto. */
function markLogoCustomized() {
  if (project && !project.params.logo_customized) {
    project.params.logo_customized = true;
  }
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
  // Al pausar se recupera la resolución completa. `force` es obligatorio:
  // durante el play casi siempre hay un fotograma en vuelo y, sin él, la
  // petición se descarta y la pausa se queda en 960 px.
  void requestFrame(Number(el.scrub.value), true);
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
    if (!lyricsScrubbing) {
      el.lyricsScrub.value = String(Math.round(t));
    }
    el.time.textContent = mmss(t);
    el.lyricsTime.textContent = mmssPrecise(t);
    audio.volume = effectiveVolume(t);
    void requestFrame(t);

    if (playing) window.requestAnimationFrame(loop);
  };
  window.requestAnimationFrame(loop);
}

/** Detiene la reproducción y devuelve el cabezal al inicio. */
function stopAndRewind() {
  playing = false;
  audio.pause();
  audio.currentTime = 0;
  el.play.textContent = "▶";
  el.play.title = "Reproducir (espacio)";
  el.scrub.value = "0";
  el.lyricsScrub.value = "0";
  updateTime(0);
  el.lyricsTime.textContent = mmssPrecise(0);
  void requestFrame(0, true);
}

el.play.addEventListener("click", () => {
  if (playing) stopPlayback();
  else startPlayback();
});

el.stop.addEventListener("click", stopAndRewind);
el.lyricsStop.addEventListener("click", stopAndRewind);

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
  await openAudioFile(path);
});

async function openAudioFile(path: string) {
  stopPlayback();
  el.file.textContent = path.split(/[\\/]/).pop() ?? path;
  el.empty.textContent = "Leyendo…";
  el.empty.classList.remove("hidden");
  setStatus("Abriendo…");

  try {
    const view = await invoke<ProjectView>("open_audio", { path });
    project = view;

    fillMeta(view.meta);
    fillParams(view.params, view.fps);

    el.scrub.max = String(view.duration_ms);
    el.scrub.disabled = false;
    el.total.textContent = mmss(view.duration_ms);

    el.play.disabled = false;
    el.stop.disabled = false;
    el.reset.disabled = false;
    el.lyricsOpen.disabled = false;
    updateExportEnabled();

    // Fuente de audio de la previsualización.
    audio.src = convertFileSrc(path);

    if (!view.has_lyrics) {
      el.scrub.value = "0";
      audio.currentTime = 0;
      updateTime(0);
      el.empty.textContent =
        "Este audio no tiene letra. Usa «Editar y sincronizar…», en la pestaña Letra, para escribirla y sincronizarla.";
      el.empty.classList.remove("hidden");
      setStatus(
        "El archivo no tiene letra: puedes escribirla en «Editar y sincronizar…», en la pestaña Letra.",
        "info",
      );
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
}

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
  el.pFont,
  el.pStyle,
  el.pPalette,
  el.pBackdrop,
  el.pBackdropDirection,
  el.pUnderline,
  el.pHighlight,
  el.pLyricWeight,
  el.pLyricAlign,
  el.pLyricLines,
].forEach((input) => input.addEventListener("change", () => scheduleSave()));

el.pFont.addEventListener("change", () => {
  populateWeights(el.pLyricWeight.value, true);
  updateFontPreview();
  scheduleSave(80);
});
el.pLyricWeight.addEventListener("change", () => scheduleSave(80));

[
  el.pArtworkX,
  el.pArtworkY,
  el.pArtworkZoom,
  el.pBackdropIntensity,
  el.pEditorialTitleScale,
  el.pPhotoTextX,
  el.pPhotoTextY,
  el.pEditorialArtistScale,
  el.pEditorialTimelineScale,
  el.pMetaGroupX,
  el.pMetaGroupY,
  el.pMetaAlbum,
  el.pMetaLabel,
  el.pMetaYear,
  el.pLyricSize,
].forEach((input) =>
  input.addEventListener("input", () => {
    syncRangeReadouts();
    scheduleSave(150);
  }),
);

const manualBackdrop = () => {
  el.pBackdrop.value = "manual";
  scheduleSave();
};
el.pBackdropColor.addEventListener("input", manualBackdrop);
el.pBackdropGlow.addEventListener("input", manualBackdrop);

el.pLyricColor.addEventListener("input", () => {
  el.pLyricColor.dataset.auto = "0";
  el.lyricColorAuto.disabled = false;
  scheduleSave();
});
el.lyricColorAuto.addEventListener("click", () => {
  setLyricColor("auto");
  scheduleSave();
});

el.resetFamilyType.addEventListener("click", () => {
  const template = templates.find((t) => t.id === el.pTemplate.value);
  const family = familyOf(template);
  // Restaura SOLO tipografía. El estilo, la paleta, el subrayado y el fondo
  // son del usuario y se conservan, como antes del contrato de familias.
  const current = readTypeProfile();
  const profile: TypeProfile = {
    ...defaultTypeProfile(template),
    lyric_style: current.lyric_style,
    palette: current.palette,
    underline: current.underline,
    backdrop_palette: current.backdrop_palette,
    backdrop_color: current.backdrop_color,
    backdrop_glow: current.backdrop_glow,
    backdrop_intensity: current.backdrop_intensity,
    backdrop_direction: current.backdrop_direction,
  };
  familyProfiles[family] = profile;
  activeFamily = family;
  applyTypeProfile(profile, template);
  syncFormatUi();
  scheduleSave();
  setStatus("Tipografía de la familia restaurada.", "ok");
});

el.resetFamily.addEventListener("click", async () => {
  if (!project || exporting) return;
  const template = templates.find((t) => t.id === el.pTemplate.value);
  const family = familyOf(template);
  const info = familyInfo(family);
  let confirmed = false;
  try {
    confirmed = await confirmDialog(
      `Se reinician la tipografía y el color de la familia ${info.label}. ` +
        "No cambia la letra, la ficha, la portada ni la insignia.\n\n" +
        "Esta acción sobrescribe los ajustes guardados de esta canción en esa familia.",
      {
        title: `Restablecer ${info.label}`,
        kind: "warning",
        okLabel: "Restablecer",
        cancelLabel: "Cancelar",
      },
    );
  } catch (e) {
    setStatus(`No se pudo pedir confirmación: ${e}`, "error");
    return;
  }
  if (!confirmed) return;

  const profile = defaultTypeProfile(template);
  familyProfiles[family] = profile;
  activeFamily = family;
  applyTypeProfile(profile, template);

  // El resaltado y la variación editorial son de la plantilla: keyados por
  // los booleans del motor, no por nombre de familia. El resto del look ya
  // lo aplicó el perfil (con el bloque de fondo solo en plantillas gradient).
  if (!template?.editorial && template?.default_highlight) {
    el.pHighlight.value = template.default_highlight;
  }
  if (template?.editorial) {
    editorialChoice = template?.default_editorial_palette ?? "referencia";
    const preset = editorialPreset(editorialChoice);
    if (preset) {
      el.pEditorialBg.value = preset.background;
      el.pEditorialSupport.value = preset.support;
      el.pEditorialAccent.value = preset.accent;
    }
    el.pEditorialArtist.checked = true;
    el.pEditorialCover.checked = true;
    el.pEditorialScale.value = "1";
    renderEditorialPalettes();
  }

  syncFormatUi();
  scheduleSave();
  setStatus(`Familia ${info.label} restablecida.`, "ok");
});

const manualEditorial = () => {
  editorialChoice = "manual";
  if (project) project.params.editorial_palette = "manual";
  renderEditorialPalettes();
  scheduleSave();
};
for (const input of [
  el.pEditorialBg,
  el.pEditorialSupport,
  el.pEditorialAccent,
]) {
  input.addEventListener("input", manualEditorial);
}
el.pEditorialArtist.addEventListener("change", () => {
  syncEditorialUi();
  scheduleSave();
});
el.pEditorialPhoto.addEventListener("input", () => scheduleSave(400));
el.pEditorialCover.addEventListener("change", () => scheduleSave());
el.pEditorialScale.addEventListener("input", () => {
  syncRangeReadouts();
  scheduleSave(150);
});
el.pEditorialCoverX.addEventListener("input", () => {
  syncRangeReadouts();
  scheduleSave(150);
});
el.pEditorialCoverY.addEventListener("input", () => {
  syncRangeReadouts();
  scheduleSave(150);
});
el.pEditorialLogo.addEventListener("change", () => {
  syncEditorialUi();
  scheduleSave(120);
});
el.pEditorialLogoScale.addEventListener("input", () => {
  markLogoCustomized();
  syncRangeReadouts();
  scheduleSave(150);
});
el.pEditorialLogoX.addEventListener("input", () => {
  markLogoCustomized();
  syncRangeReadouts();
  scheduleSave(150);
});
el.pEditorialLogoY.addEventListener("input", () => {
  markLogoCustomized();
  syncRangeReadouts();
  scheduleSave(150);
});
el.pEditorialLyricOffset.addEventListener("input", () => scheduleSave(150));

el.pEndEnabled.addEventListener("change", () => {
  syncEndScreenUi();
  applyVolume(volumeLevel);
  scheduleSave(80);
});
el.pEndTiktok.addEventListener("change", () => {
  syncEndScreenUi();
  scheduleSave(80);
});
for (const control of [
  el.pEndDuration,
  el.pEndTiktokDuration,
  el.pEndSubscribe,
  el.pEndTransition,
  el.pEndFade,
  el.pEndLogo,
  el.pEndShowMessage,
  el.pEndShowCta,
  el.pEndZones,
]) {
  control.addEventListener("change", () => {
    applyVolume(volumeLevel);
    scheduleSave(120);
  });
}
for (const control of [el.pEndMessage, el.pEndCta, el.pEndVideoLabel, el.pEndPlaylistLabel]) {
  control.addEventListener("input", () => scheduleSave(300));
}
for (const control of [el.pEndBg, el.pEndText, el.pEndAccent]) {
  control.addEventListener("input", () => scheduleSave(150));
}

el.pickBadge.addEventListener("click", async () => {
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
  const previous = project.params.badge_path;
  project.params.badge_path = path;
  const ok = await saveNow();
  if (!ok) project.params.badge_path = previous;
  syncBadgeUi();
});
el.resetBadge.addEventListener("click", async () => {
  if (!project) return;
  const previous = project.params.badge_path;
  project.params.badge_path = null;
  const ok = await saveNow();
  if (!ok) project.params.badge_path = previous;
  syncBadgeUi();
});

el.pickLogo.addEventListener("click", async () => {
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
  const previous = project.params.editorial_logo_path;
  project.params.editorial_logo_path = path;
  const ok = await saveNow();
  if (!ok) project.params.editorial_logo_path = previous;
  syncLogoUi();
});

el.resetLogo.addEventListener("click", async () => {
  if (!project) return;
  const template = templates.find((t) => t.id === el.pTemplate.value);
  const previous = {
    path: project.params.editorial_logo_path,
    customized: project.params.logo_customized,
    scale: project.params.editorial_logo_scale,
    x: project.params.editorial_logo_x,
    y: project.params.editorial_logo_y,
  };
  try {
    await invoke("clear_wordmark", { template: el.pTemplate.value });
  } catch {
    // Si no había posición global vieja, no hay nada que limpiar.
  }
  project.params.editorial_logo_path = null;
  project.params.logo_customized = false;
  project.params.editorial_logo_scale = template?.default_logo_scale ?? 1;
  project.params.editorial_logo_x = template?.default_logo_x ?? 0.11;
  project.params.editorial_logo_y = template?.default_logo_y ?? 0.08;
  el.pEditorialLogoScale.value = String(project.params.editorial_logo_scale);
  el.pEditorialLogoX.value = String(project.params.editorial_logo_x);
  el.pEditorialLogoY.value = String(project.params.editorial_logo_y);
  const ok = await saveNow();
  if (!ok) {
    project.params.editorial_logo_path = previous.path;
    project.params.logo_customized = previous.customized;
    project.params.editorial_logo_scale = previous.scale;
    project.params.editorial_logo_x = previous.x;
    project.params.editorial_logo_y = previous.y;
  }
  syncEditorialUi();
  syncLogoUi();
});

// Al cambiar de formato se guarda la composición del saliente y se carga la del
// entrante. La canción, la letra, los metadatos y los archivos elegidos siguen
// siendo los mismos; tamaños, colores, posición, cierre y recorte no se copian.
el.pPreviewQuality.addEventListener("change", () => {
  previewQuality = el.pPreviewQuality.value as PreviewQuality;
  try {
    localStorage.setItem(PREVIEW_QUALITY_KEY, previewQuality);
  } catch {
    // La preferencia no se persiste, pero la sesión actual la respeta.
  }
  syncPreviewQualityNote();
  if (project) void requestFrame(Number(el.scrub.value), true);
});

el.pFormat.addEventListener("change", () => {
  if (!project) {
    syncFormatUi();
    return;
  }
  const nextFormat = el.pFormat.value;
  const previousFormat = project.params.format;
  if (nextFormat === previousFormat) return;

  const outgoing = currentParams({
    format: previousFormat,
    template: el.pTemplate.value || null,
  });
  const profiles: FormatProfiles = { ...project.format_profiles };
  profiles[previousFormat] = {
    params: outgoing,
    fps: Number(el.pFps.value),
  };
  const target = profiles[nextFormat];
  if (!target) {
    el.pFormat.value = previousFormat;
    setStatus("No se encontró la configuración de ese formato.", "error");
    return;
  }
  for (const snapshot of Object.values(profiles)) {
    syncSharedParams(snapshot.params, outgoing);
  }

  project.format_profiles = profiles;
  project.params = { ...target.params };
  project.fps = target.fps;
  fillParams(target.params, target.fps);
  if (saving !== null) {
    window.clearTimeout(saving);
    saving = null;
  }
  void saveNow();
});

el.pTemplate.addEventListener("change", () => {
  // El perfil de la familia anterior ya está en los controles: se guarda antes
  // de que el selector cambie de identidad. El perfil lleva tipografía y
  // aspecto: cruzar de familia restaura lo de la destino, cambiar de variante
  // dentro de la misma familia conserva lo que el usuario tenía.
  captureActiveTypeProfile();
  const template = templates.find((t) => t.id === el.pTemplate.value);
  const family = familyOf(template);
  const stored = project?.params;
  el.pEditorialArtist.checked = template?.editorial
    ? (stored?.editorial_show_artist ?? true)
    : (stored?.photo_text_enabled ?? false);
  // La ficha y el resaltado son de la plantilla, no del perfil de familia:
  // se aplican desde el manifiesto al saltar a Gradiente o Editorial, como hoy.
  if (template?.gradient || template?.editorial) {
    if (template.default_ficha) el.pFicha.value = template.default_ficha;
    if (template.default_highlight) el.pHighlight.value = template.default_highlight;
  }
  if (template?.editorial) {
    editorialChoice = template.default_editorial_palette ?? "referencia";
    const preset = editorialPreset(editorialChoice);
    if (preset) {
      el.pEditorialBg.value = preset.background;
      el.pEditorialSupport.value = preset.support;
      el.pEditorialAccent.value = preset.accent;
    }
    el.pEditorialArtist.checked = true;
    el.pEditorialCover.checked = true;
    el.pEditorialScale.value = "1";
    renderEditorialPalettes();
  }
  const profile = familyProfiles[family] ?? defaultTypeProfile(template);
  familyProfiles[family] = profile;
  activeFamily = family;
  applyTypeProfile(profile, template);
  // La visibilidad de los controles depende de la plantilla, no de que haya
  // una canción abierta: se refresca también en frío.
  syncFormatUi();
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
  const previousNone = project.params.artwork_none;
  project.params.artwork_path = path;
  project.params.artwork_none = false;
  const ok = await saveNow();
  if (!ok) {
    project.params.artwork_path = previous;
    project.params.artwork_none = previousNone;
  }
  syncArtworkUi();
});

el.resetArtwork.addEventListener("click", async () => {
  if (!project) return;
  const previous = project.params.artwork_path;
  const previousNone = project.params.artwork_none;
  project.params.artwork_path = null;
  project.params.artwork_none = false;
  const ok = await saveNow();
  if (!ok) {
    project.params.artwork_path = previous;
    project.params.artwork_none = previousNone;
  }
  syncArtworkUi();
});

el.clearArtwork.addEventListener("click", async () => {
  if (!project) return;
  const previous = project.params.artwork_path;
  const previousNone = project.params.artwork_none;
  project.params.artwork_path = null;
  project.params.artwork_none = true;
  const ok = await saveNow();
  if (!ok) {
    project.params.artwork_path = previous;
    project.params.artwork_none = previousNone;
  }
  syncArtworkUi();
});

el.resetFraming.addEventListener("click", () => {
  el.pArtworkX.value = "0.5";
  el.pArtworkY.value = "0.5";
  el.pArtworkZoom.value = "1";
  syncRangeReadouts();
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
  scheduleSave(120);
  setStatus(`Inicio del clip: ${mmss(rounded * 1000)}.`, "info");
});

el.toNow.addEventListener("click", () => {
  if (!project) return;
  const seconds = Math.max(
    0,
    Math.min(audio.currentTime, project.duration_ms / 1000),
  );
  const rounded = Math.round(seconds * 10) / 10;
  const from = Number(el.from.value);
  if (Number.isFinite(from) && rounded <= from) {
    setStatus("El final debe estar después del inicio.", "error");
    return;
  }
  el.to.value = rounded.toFixed(1);
  scheduleSave(120);
  setStatus(`Final del clip: ${mmss(rounded * 1000)}.`, "info");
});

for (const input of [el.from, el.to]) {
  input.addEventListener("input", () => {
    scheduleSave(250);
    if (project) void requestFrame(Number(el.scrub.value), true);
  });
}

el.export.addEventListener("click", async () => {
  if (!project || exporting) return;
  // El gesto de pulsar Exportar es la mejor ocasión para habilitar el audio
  // del aviso; después de los diálogos el navegador puede considerarlo perdido.
  ensureExportAudio();

  // Lo editado en los últimos 400 ms todavía no está guardado: sin este
  // flush, el MP4 salía con la configuración anterior sin que nadie avisara.
  await flushSave();

  const vertical = el.pFormat.value === "vertical";
  const fromS = vertical ? Number(el.from.value) : 0;
  const toS = vertical ? Number(el.to.value) : project.duration_ms / 1000;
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
  el.reset.disabled = true;
  el.lyricsOpen.disabled = true;
  el.export.disabled = true;
  el.cancel.classList.remove("hidden");
  el.open.classList.add("hidden");
  el.progress.style.width = "0%";
  el.progressPct.textContent = "0 %";
  el.progressEta.textContent = "Calculando…";
  exportStartedAt = performance.now();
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
    el.progressPct.textContent = "100 %";
    el.progressEta.textContent = "Listo";
    playExportDoneSound();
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
    el.progressPct.textContent = "0 %";
    el.progressEta.textContent = "";
  } finally {
    exporting = false;
    el.pick.disabled = false;
    el.reset.disabled = !project;
    el.lyricsOpen.disabled = !project;
    updateExportEnabled();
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
  el.progressPct.textContent = `${pct.toFixed(0)} %`;
  const elapsed = (performance.now() - exportStartedAt) / 1000;
  if (done <= 0) {
    el.progressEta.textContent = "Calculando…";
  } else if (done < total) {
    const remaining = ((total - done) * elapsed) / done;
    el.progressEta.textContent =
      elapsed > 0.2 && Number.isFinite(remaining)
        ? `· quedan ~${formatEta(remaining)}`
        : "";
  } else {
    el.progressEta.textContent = "· terminando";
  }
  setStatus(`Renderizando… ${pct.toFixed(0)} %`);
}).catch(() => {
  // Sin el canal de progreso el render igual avisa al terminar; no se
  // interrumpe nada por no poder dibujar la barra.
});

window.addEventListener("keydown", (event) => {
  if (!el.lyricsModal.classList.contains("hidden")) return;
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

function fontLabel(id: string): string {
  if (id.startsWith("system:")) return id.slice(7);
  return fontCatalog.bundled.find((f) => f.id === id)?.label ?? id;
}

type WeightChoice = { value: string; weight: number; label: string };

const WEIGHT_CHOICES: WeightChoice[] = [
  { value: "regular", weight: 400, label: "Regular (400)" },
  { value: "medium", weight: 500, label: "Medium (500)" },
  { value: "semibold", weight: 600, label: "SemiBold (600)" },
  { value: "bold", weight: 700, label: "Bold (700)" },
  { value: "extrabold", weight: 800, label: "ExtraBold (800)" },
  { value: "black", weight: 900, label: "Black (900)" },
];

const STATIC_WEIGHT_CHOICES: WeightChoice[] = [
  { value: "normal", weight: 0, label: "Normal" },
  ...WEIGHT_CHOICES,
];

const LEGACY_WEIGHT_LABELS: Record<string, string> = {
  normal: "Normal",
  regular: "Regular (400)",
  medium: "Medium (500)",
  semibold: "SemiBold (600)",
  bold: "Bold (700)",
  extrabold: "ExtraBold (800)",
  black: "Black (900)",
};

function weightNumber(value: string, font: FontOption | undefined): number {
  if (value === "normal") return font?.base_weight ?? 400;
  return WEIGHT_CHOICES.find((choice) => choice.value === value)?.weight ?? font?.base_weight ?? 400;
}

/**
 * El peso solo se filtra en las familias con catálogo cerrado. La chicha
 * conserva los pesos históricos porque sus fuentes de una cara usan refuerzo.
 * `clamp` elige el peso real más cercano al cambiar de fuente; al abrir un
 * proyecto se conserva el valor viejo como heredado.
 */
function populateWeights(selected?: string | null, clamp = false) {
  const current = selected ?? el.pLyricWeight.value;
  const family = familyOf(templates.find((t) => t.id === el.pTemplate.value));
  const font = fontCatalog.bundled.find((f) => f.id === el.pFont.value);
  const weights = font?.weights ?? [];
  // Filtra los pesos reales solo en familias con catálogo restringido:
  // la lista de fuentes de su archivo, no un nombre de familia.
  const familyFonts = families.find((f) => f.id === family)?.fonts ?? [];
  const filtered = familyFonts.length > 0 && !!font && weights.length > 0;
  const choices =
    filtered && font
      ? WEIGHT_CHOICES.filter((choice) => weights.includes(choice.weight))
      : STATIC_WEIGHT_CHOICES;

  el.pLyricWeight.replaceChildren();
  for (const choice of choices) {
    const option = document.createElement("option");
    option.value = choice.value;
    option.textContent = choice.label;
    el.pLyricWeight.appendChild(option);
  }

  let chosen = current;
  let legacy = !!current && !choices.some((choice) => choice.value === current);
  if (legacy && clamp && filtered && font && choices.length > 0) {
    const target = weightNumber(current, font);
    const nearest = choices.reduce((best, choice) =>
      Math.abs(choice.weight - target) < Math.abs(best.weight - target) ? choice : best,
    );
    chosen = nearest.value;
    legacy = false;
  }
  if (legacy) {
    const option = document.createElement("option");
    option.value = current;
    option.textContent = `${LEGACY_WEIGHT_LABELS[current] ?? current} (heredado)`;
    el.pLyricWeight.appendChild(option);
  }
  if (chosen) el.pLyricWeight.value = chosen;

  if (legacy && font) {
    const familyName = font.label.split(" — ")[0];
    el.weightLegacy.textContent =
      `«${LEGACY_WEIGHT_LABELS[current] ?? current}» no es un peso real de ${familyName}; ` +
      "se conserva para no cambiar el render. Elige uno de los pesos disponibles.";
    el.weightLegacy.classList.remove("hidden");
  } else {
    el.weightLegacy.textContent = "";
    el.weightLegacy.classList.add("hidden");
  }
}

/** Muestra el nombre de la familia en su propia tipografía. */
function updateFontPreview() {
  const css = fontPreviewFamily(el.pFont.value);
  const active = templates.find((t) => t.id === el.pTemplate.value);
  // La muestra vive en las familias con tipografía a medida: booleanos del
  // motor, no nombre de familia.
  const lyricFamily = !!active?.gradient || !!active?.editorial;
  if (!css || !lyricFamily) {
    el.fontPreview.classList.add("hidden");
    el.fontPreview.style.fontFamily = "";
    return;
  }
  const font = fontCatalog.bundled.find((f) => f.id === el.pFont.value);
  el.fontPreview.classList.remove("hidden");
  el.fontPreview.style.fontFamily = `${css}, sans-serif`;
  el.fontPreview.textContent = "Aa Kumbia 123";
  el.fontPreview.title = font?.label ?? "";
}

/**
 * Reconstruye el selector con las fuentes que permite la familia de la
 * plantilla activa. Una fuente guardada fuera de esa lista se conserva como
 * opción heredada para no romper proyectos viejos.
 */
function populateFonts(selected?: string | null) {
  const current = selected ?? el.pFont.value;
  const template = templates.find((t) => t.id === el.pTemplate.value);
  const allowed = template && template.fonts.length > 0 ? template.fonts : null;

  el.pFont.innerHTML = "";
  const recGroup = document.createElement("optgroup");
  recGroup.label = "Recomendadas (empaquetadas)";
  // El manifiesto manda en el orden; así cada familia muestra primero su
  // identidad base y después las alternativas.
  const bundled = allowed
    ? allowed
        .map((id) => fontCatalog.bundled.find((font) => font.id === id))
        .filter((font): font is FontOption => !!font)
    : fontCatalog.bundled;
  for (const f of bundled) {
    const opt = document.createElement("option");
    opt.value = f.id;
    opt.textContent = f.label;
    const css = fontPreviewFamily(f.id);
    if (css) opt.style.fontFamily = `${css}, sans-serif`;
    recGroup.appendChild(opt);
  }
  el.pFont.appendChild(recGroup);

  // Las fuentes del sistema siguen disponibles en chicha; en las familias
  // cerradas (Gradiente/Editorial) romperían la identidad determinista.
  if (!allowed && fontCatalog.system.length > 0) {
    const sysGroup = document.createElement("optgroup");
    sysGroup.label = "Fuentes de Windows";
    for (const family of fontCatalog.system) {
      const opt = document.createElement("option");
      opt.value = `system:${family}`;
      opt.textContent = family;
      sysGroup.appendChild(opt);
    }
    el.pFont.appendChild(sysGroup);
  }

  const exists = Array.from(el.pFont.options).some((opt) => opt.value === current);
  if (current && !exists) {
    const opt = document.createElement("option");
    opt.value = current;
    opt.textContent = `${fontLabel(current)} (heredada)`;
    el.pFont.appendChild(opt);
  }
  if (current) el.pFont.value = current;
  populateWeights();
  updateFontPreview();
}

/** Carga las plantillas disponibles al arrancar. */
(async () => {
  try {
    const [list, familyList, palettes] = await Promise.all([
      invoke<TemplateOption[]>("list_templates"),
      invoke<FamilyInfo[]>("list_families"),
      invoke<EditorialPalette[]>("list_editorial_palettes"),
    ]);
    templates = list;
    families = familyList;
    editorialPalettes = palettes;
    renderEditorialPalettes();
    const active = project as ProjectView | null;
    const format = active?.params.format ?? el.pFormat.value;
    const selected = active?.params.template ?? (format === "vertical" ? "T3" : "T1_POLAROID");
    populateTemplates(format, selected);
    populateFonts(el.pFont.value || active?.params.font);
    syncFormatUi();
  } catch {
    // Mantiene la opción por defecto si falla la carga.
  }
})();

/** Carga el catálogo de fuentes empaquetadas y del sistema al arrancar. */
(async () => {
  try {
    const catalog = await invoke<FontCatalog>("list_fonts");
    fontCatalog = catalog;
    const current =
      el.pFont.value || (project as ProjectView | null)?.params.font || "lilita_one";
    populateFonts(current);
  } catch {
    // Mantiene la opción por defecto si falla la enumeración.
  }
})();

/** Carga los videos del cierre para el preview. */
(async () => {
  try {
    const [subscribe, tiktok] = await Promise.all([
      invoke<ArrayBuffer>("end_screen_video", { kind: "subscribe" }),
      invoke<ArrayBuffer>("end_screen_video", { kind: "tiktok" }),
    ]);
    subscribeUrl = URL.createObjectURL(new Blob([subscribe], { type: "video/webm" }));
    tiktokUrl = URL.createObjectURL(new Blob([tiktok], { type: "video/mp4" }));
    el.endSubscribeVideo.src = subscribeUrl;
    el.endSubscribeVideo.dataset.src = subscribeUrl;
    el.endTiktokVideo.src = tiktokUrl;
    el.endTiktokVideo.dataset.src = tiktokUrl;
  } catch {
    // Sin assets el cierre sigue funcionando con su fondo estático.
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
// Se añade al final para no tocar el resto del módulo. Este volumen es solo
// del elemento Audio de la ventana: el export lee el archivo original.

const volumeInput = document.getElementById("volume") as HTMLInputElement | null;
const muteBtn = document.getElementById("mute") as HTMLButtonElement | null;
let lastVolume = 1;
let volumeLevel = 1;

/** Factor de fade de la pantalla final; no altera el volumen elegido. */
function endScreenFadeAt(tMs: number): number {
  const params = project?.params;
  if (!project || !params?.end_screen_audio_fade) return 1;
  const active = params.end_screen_enabled || (el.pFormat.value === "vertical" && params.tiktok_end_screen_enabled);
  if (!active) return 1;
  const end = Math.max(
    1,
    Math.min(
      project.duration_ms,
      Math.round(Number(el.to.value) * 1000) || project.duration_ms,
    ),
  );
  if (el.pFormat.value === "vertical") {
    if (tMs < end) return 1;
    return Math.max(0, 1 - (tMs - end) / 1000);
  }
  const duration = Math.max(1, params.end_screen_duration * 1000);
  const start = Math.max(0, end - duration);
  if (tMs < start) return 1;
  return Math.max(0, 1 - (tMs - start) / duration);
}

function effectiveVolume(tMs: number): number {
  return volumeLevel * endScreenFadeAt(tMs);
}

function paintVolumeIcon() {
  const icon =
    volumeLevel === 0 ? "🔇" : volumeLevel < 0.5 ? "🔉" : "🔊";
  if (muteBtn) muteBtn.textContent = icon;
  el.lyricsMute.textContent = icon;
}

function applyVolume(value: number) {
  volumeLevel = Math.max(0, Math.min(1, value));
  audio.volume = effectiveVolume(currentTimeMs());
  const percent = String(Math.round(volumeLevel * 100));
  if (volumeInput) volumeInput.value = percent;
  el.lyricsVolume.value = percent;
  el.volumeValue.textContent = `${percent}%`;
  el.lyricsVolumeValue.textContent = `${percent}%`;
  if (volumeLevel > 0) lastVolume = volumeLevel;
  paintVolumeIcon();
}

function toggleMute() {
  if (volumeLevel > 0) {
    lastVolume = volumeLevel;
    applyVolume(0);
  } else {
    applyVolume(lastVolume || 1);
  }
}

volumeInput?.addEventListener("input", () => {
  applyVolume(Number(volumeInput.value) / 100);
});

muteBtn?.addEventListener("click", toggleMute);
el.lyricsVolume.addEventListener("input", () => {
  applyVolume(Number(el.lyricsVolume.value) / 100);
});
el.lyricsMute.addEventListener("click", toggleMute);
applyVolume(1);

el.lyricsScrub.addEventListener("pointerdown", () => {
  lyricsScrubbing = true;
});
window.addEventListener("pointerup", () => {
  lyricsScrubbing = false;
});
el.lyricsScrub.addEventListener("input", () => {
  seekEditor(Number(el.lyricsScrub.value));
});

// --- posición manual del logo ---------------------------------------------

const logoBtn = document.getElementById("logo-adjust") as HTMLButtonElement | null;
const logoHandle = document.getElementById("logo-handle") as HTMLDivElement | null;

let adjustingLogo = false;
let drag: { x: number; y: number; left: number; top: number } | null = null;

function currentParams(override?: { format?: string; template?: string | null }): Params {
  // Debe llevar TODOS los campos de Params: el backend rellena los que falten
  // con sus valores por defecto y los persiste en el sidecar. Enviarlo
  // parcial hacía que mover el logo restableciera estilo, paleta y subrayado.
  const format = override?.format ?? el.pFormat.value;
  const template = override ? (override.template ?? null) : el.pTemplate.value || null;
  const vertical = format === "vertical";
  const templateForDefaults = templates.find((t) => t.id === el.pTemplate.value);
  const fx = Number(el.pArtworkX.value);
  const fy = Number(el.pArtworkY.value);
  const fz = Number(el.pArtworkZoom.value);
  const stored = project?.params;
  const editorialTemplate = !!templateForDefaults?.editorial;
  const lyricColorAuto = el.pLyricColor.dataset.auto !== "0";
  const meta = readMetaScales();
  // El perfil de la familia activa se actualiza con lo que hay en pantalla
  // antes de persistir el proyecto.
  captureActiveTypeProfile();
  return {
    ficha: el.pFicha.value,
    format,
    template,
    font: el.pFont.value,
    lyric_style: el.pStyle.value,
    palette: el.pPalette.value,
    backdrop_palette: el.pBackdrop.value,
    backdrop_color: el.pBackdropColor.value,
    backdrop_glow: el.pBackdropGlow.value,
    backdrop_intensity: Number(el.pBackdropIntensity.value),
    backdrop_direction: el.pBackdropDirection.value,
    lyric_size: Number(el.pLyricSize.value),
    lyric_weight: el.pLyricWeight.value,
    lyric_color: lyricColorAuto ? "auto" : el.pLyricColor.value,
    lyric_align: el.pLyricAlign.value,
    lyric_line_height: templateForDefaults?.default_lyric_line_height ?? 1,
    lyric_lines: Number(el.pLyricLines.value),
    lyric_gap: templateForDefaults?.default_lyric_gap ?? 1,
    lyric_tracking: templateForDefaults?.default_lyric_tracking ?? -1,
    badge_path: stored?.badge_path ?? null,
    editorial_logo_path: stored?.editorial_logo_path ?? null,
    editorial_show_logo: el.pEditorialLogo.checked,
    editorial_logo_scale: Number(el.pEditorialLogoScale.value),
    editorial_logo_x: Number(el.pEditorialLogoX.value),
    editorial_logo_y: Number(el.pEditorialLogoY.value),
    logo_customized: stored?.logo_customized ?? false,
    editorial_lyric_offset: Number(el.pEditorialLyricOffset.value),
    editorial_palette: editorialChoice,
    editorial_bg: editorialChoice === "manual" ? el.pEditorialBg.value : "auto",
    editorial_support: editorialChoice === "manual" ? el.pEditorialSupport.value : "auto",
    editorial_accent: editorialChoice === "manual" ? el.pEditorialAccent.value : "auto",
    editorial_show_artist: editorialTemplate
      ? el.pEditorialArtist.checked
      : (stored?.editorial_show_artist ?? true),
    photo_text_enabled: editorialTemplate
      ? (stored?.photo_text_enabled ?? false)
      : el.pEditorialArtist.checked,
    photo_text_offset_x: Number(el.pPhotoTextX.value),
    photo_text_offset_y: Number(el.pPhotoTextY.value),
    editorial_photo_text: el.pEditorialPhoto.value.trim(),
    editorial_show_cover: el.pEditorialCover.checked,
    editorial_cover_scale: Number(el.pEditorialScale.value),
    editorial_cover_x: Number(el.pEditorialCoverX.value),
    editorial_cover_y: Number(el.pEditorialCoverY.value),
    editorial_title_scale: Number(el.pEditorialTitleScale.value),
    editorial_artist_scale: Number(el.pEditorialArtistScale.value),
    editorial_timeline_scale: Number(el.pEditorialTimelineScale.value),
    meta_group_x: Number(el.pMetaGroupX.value),
    meta_group_y: Number(el.pMetaGroupY.value),
    editorial_meta_h_album: vertical
      ? (stored?.editorial_meta_h_album ?? 1)
      : meta[0],
    editorial_meta_h_label: vertical
      ? (stored?.editorial_meta_h_label ?? 1)
      : meta[1],
    editorial_meta_h_year: vertical
      ? (stored?.editorial_meta_h_year ?? 1)
      : meta[2],
    editorial_meta_v_album: vertical
      ? meta[0]
      : (stored?.editorial_meta_v_album ?? 1),
    editorial_meta_v_label: vertical
      ? meta[1]
      : (stored?.editorial_meta_v_label ?? 1),
    editorial_meta_v_year: vertical
      ? meta[2]
      : (stored?.editorial_meta_v_year ?? 1),
    underline: el.pUnderline.value,
    highlight: el.pHighlight.value,
    artwork_path: stored?.artwork_path ?? null,
    artwork_none: stored?.artwork_none ?? false,
    // El formato visible manda: el otro conserva lo que ya tenía guardado.
    artwork_focus_x: vertical ? fx : (stored?.artwork_focus_x ?? 0.5),
    artwork_focus_y: vertical ? fy : (stored?.artwork_focus_y ?? 0.5),
    artwork_zoom: vertical ? fz : (stored?.artwork_zoom ?? 1),
    artwork_h_focus_x: vertical ? (stored?.artwork_h_focus_x ?? null) : fx,
    artwork_h_focus_y: vertical ? (stored?.artwork_h_focus_y ?? null) : fy,
    artwork_h_zoom: vertical ? (stored?.artwork_h_zoom ?? null) : fz,
    end_screen_enabled: el.pEndEnabled.checked,
    end_screen_duration: Number(el.pEndDuration.value) || 6,
    tiktok_end_screen_enabled: el.pEndTiktok.checked,
    tiktok_end_screen_duration: Number(el.pEndTiktokDuration.value) || 6,
    end_screen_show_subscribe_video: el.pEndSubscribe.checked,
    end_screen_message: el.pEndMessage.value.trim(),
    end_screen_cta: el.pEndCta.value.trim(),
    end_screen_show_logo: el.pEndLogo.checked,
    end_screen_show_message: el.pEndShowMessage.checked,
    end_screen_show_cta: el.pEndShowCta.checked,
    end_screen_show_zones: el.pEndZones.checked,
    end_screen_audio_fade: el.pEndFade.checked,
    end_screen_transition: el.pEndTransition.value,
    end_screen_bg: el.pEndBg.value,
    end_screen_text: el.pEndText.value,
    end_screen_accent: el.pEndAccent.value,
    end_screen_video_label: el.pEndVideoLabel.value.trim(),
    end_screen_playlist_label: el.pEndPlaylistLabel.value.trim(),
    family_profiles: familyProfiles,
    clip_from: vertical ? Number(el.from.value) : 0,
    clip_to: vertical ? Number(el.to.value) : null,
  };
}

function syncSharedParams(target: Params, source: Params) {
  target.artwork_path = source.artwork_path;
  target.artwork_none = source.artwork_none;
  target.badge_path = source.badge_path;
  target.editorial_logo_path = source.editorial_logo_path;
  target.font = source.font;
  target.editorial_photo_text = source.editorial_photo_text;
  target.photo_text_enabled = source.photo_text_enabled;
  target.lyric_weight = source.lyric_weight;
  target.lyric_size = source.lyric_size;
  target.lyric_color = source.lyric_color;
  target.lyric_align = source.lyric_align;
  target.lyric_lines = source.lyric_lines;
  target.family_profiles = { ...source.family_profiles };
}

/** Guarda la composición visible y sincroniza lo que pertenece a la canción. */
function captureFormatProfiles(params: Params, fps: number): FormatProfiles {
  const profiles: FormatProfiles = { ...(project?.format_profiles ?? {}) };
  profiles[params.format] = { params: { ...params }, fps };
  for (const snapshot of Object.values(profiles)) {
    syncSharedParams(snapshot.params, params);
  }
  return profiles;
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
    setStatus("Arrastra el recuadro sobre el logo y suéltalo. Se guarda en esta canción y formato.");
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
  const centerX = (left + (project.wordmark.w * img.width) / 2) / img.width;
  const centerY = (top + (project.wordmark.h * img.height) / 2) / img.height;
  void requestWordmarkFrame(centerX, centerY);
});

logoHandle?.addEventListener("pointerup", async (event) => {
  if (!drag || !logoHandle || !project) return;
  logoHandle.releasePointerCapture(event.pointerId);
  drag = null;

  const img = el.preview.getBoundingClientRect();
  const frame = el.frame.getBoundingClientRect();
  const left = parseFloat(logoHandle.style.left || "0") - (img.left - frame.left);
  const top = parseFloat(logoHandle.style.top || "0") - (img.top - frame.top);
  const centerX = (left + (project.wordmark.w * img.width) / 2) / img.width;
  const centerY = (top + (project.wordmark.h * img.height) / 2) / img.height;

  try {
    markLogoCustomized();
    el.pEditorialLogoX.value = String(Math.max(0, Math.min(1, centerX)));
    el.pEditorialLogoY.value = String(Math.max(0, Math.min(1, centerY)));
    const ok = await saveNow();
    if (!ok) return;
    setStatus("Logo movido y guardado en esta canción y formato.", "ok");
  } catch (e) {
    setStatus(`No se pudo mover el logo: ${e}`, "error");
  }
});

window.addEventListener("resize", () => {
  if (adjustingLogo) placeHandle();
});

// --- editor de letra --------------------------------------------------------

function mmssPrecise(ms: number): string {
  const value = Math.max(0, Math.round(ms));
  const total = Math.floor(value / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}.${String(
    Math.floor((value % 1000) / 10),
  ).padStart(2, "0")}`;
}

function setLyricsStatus(text: string, kind: "info" | "error" | "ok" = "info") {
  el.lyricsStatus.textContent = text;
  el.lyricsStatus.dataset.kind = kind;
}

function plainTextFromLines(lines: EditorLine[]): string {
  return lines
    .map((line) => {
      if (line.blank) return isNoteLine(line) ? "♪\n" : "";
      return line.text;
    })
    .join("\n");
}

function isNoteLine(line: EditorLine): boolean {
  return line.blank && line.text.trim() === "♪";
}

function isContentLine(line: EditorLine): boolean {
  return line.text.trim() !== "" && (!line.blank || isNoteLine(line));
}

function orphanEndCount(): number {
  return editorLines.filter(
    (line) => isContentLine(line) && line.end_ms !== null && line.start_ms === null,
  ).length;
}

function orphanEndMessage(count: number): string {
  return count === 1
    ? "Hay 1 línea con final pero sin inicio. Usa «Cerrar huecos» o marca su inicio antes de guardar."
    : `Hay ${count} líneas con final pero sin inicio. Usa «Cerrar huecos» o marca su inicio antes de guardar.`;
}

function blockOrphanSave(): boolean {
  const count = orphanEndCount();
  if (count === 0) return false;
  const message = orphanEndMessage(count);
  setLyricsStatus(message, "error");
  el.lyricsEditStatus.textContent = "Sin guardar.";
  lyricsDirty = true;
  return true;
}

function currentLineIsContent(): boolean {
  const line = editorCurrent >= 0 ? editorLines[editorCurrent] : undefined;
  return line !== undefined && isContentLine(line);
}

function closeGapsAnchorReady(): boolean {
  const first = editorLines.find(isContentLine);
  return first !== undefined && first.start_ms !== null && first.end_ms !== null;
}

function firstPendingIndex(): number {
  const pending = editorLines.findIndex(
    (line) => isContentLine(line) && line.start_ms === null,
  );
  if (pending >= 0) return pending;
  return editorLines.findIndex(isContentLine);
}

function nextTextIndex(from: number, step: 1 | -1): number {
  let index = from + step;
  while (index >= 0 && index < editorLines.length) {
    if (!editorLines[index].blank && editorLines[index].text.trim() !== "") {
      return index;
    }
    index += step;
  }
  return -1;
}

function nextContentIndex(from: number, step: 1 | -1): number {
  let index = from + step;
  while (index >= 0 && index < editorLines.length) {
    if (isContentLine(editorLines[index])) return index;
    index += step;
  }
  return -1;
}

function markStartAt(index: number, advance = true) {
  const line = editorLines[index];
  if (!line || !isContentLine(line)) return;
  const at = Math.round(editorTimeMs());
  line.start_ms = at;
  if (line.end_ms !== null && line.end_ms <= at) line.end_ms = null;
  markHistory.push({ kind: "mark", index, field: "start" });
  editorCurrent = advance ? nextContentIndex(index, 1) : index;
  if (editorCurrent < 0) editorCurrent = index;
  renderEditorLines();
  updateLyricsAvailability();
  setLyricsStatus(`Inicio marcado en ${mmssPrecise(at)}.`, "ok");
  markLyricsDirty();
}

function markEndAt(index: number, advance = true) {
  const line = editorLines[index];
  if (!line || !isContentLine(line)) return;
  const at = Math.round(editorTimeMs());
  if (line.start_ms !== null && at <= line.start_ms) {
    setLyricsStatus("El fin debe ser posterior al inicio.", "error");
    return;
  }
  line.end_ms = at;
  markHistory.push({ kind: "mark", index, field: "end" });
  if (advance) {
    // El foco pasa a la línea siguiente para seguir marcando sin tocar el ratón.
    const next = nextContentIndex(index, 1);
    editorCurrent = next >= 0 ? next : index;
  } else {
    editorCurrent = index;
  }
  renderEditorLines();
  setLyricsStatus(`Fin marcado en ${mmssPrecise(at)}.`, "ok");
  markLyricsDirty();
}

function truncateLine(text: string, max = 56): string {
  const clean = text.trim().replace(/\s+/g, " ");
  return clean.length > max ? `${clean.slice(0, max - 1)}…` : clean;
}

function renderCloseGapsPreview(plan: GapPlan) {
  const starts = plan.changes.filter((change) => change.target === "start").length;
  const ends = plan.changes.length - starts;
  el.closeGapsSummary.textContent =
    starts === 0 && ends === 0
      ? "No hay cambios automáticos que aplicar."
      : `Se aplicarán ${starts} ${starts === 1 ? "inicio" : "inicios"} y ${ends} ${ends === 1 ? "final estirado" : "finales estirados"}.`;
  el.closeGapsList.replaceChildren();
  for (const change of plan.changes) {
    const line = plan.lines[change.index];
    const row = document.createElement("div");
    row.className = "close-gaps-row";
    const number = document.createElement("span");
    number.className = "close-gaps-num";
    number.textContent = `#${change.index + 1}`;
    const text = document.createElement("span");
    text.className = "close-gaps-text";
    text.textContent = truncateLine(line?.text ?? "");
    const kind = document.createElement("span");
    kind.className = "close-gaps-kind";
    kind.textContent = change.target === "start" ? "Inicio" : "Final";
    const values = document.createElement("span");
    values.className = "close-gaps-values mono";
    const from = change.from === null ? "—" : mmssPrecise(change.from);
    values.textContent = `${from} → ${mmssPrecise(change.to)}`;
    row.append(number, text, kind, values);
    el.closeGapsList.appendChild(row);
  }
  const large = plan.large_gaps
    .map((index) => `#${index + 1} «${truncateLine(plan.lines[index]?.text ?? "", 32)}»`)
    .join(" · ");
  el.closeGapsLarge.textContent = large
    ? `Huecos grandes sin tocar: ${large}.`
    : "";
  el.closeGapsLarge.classList.toggle("hidden", large === "");
  const unresolved = plan.unresolved
    .map((index) => `#${index + 1} «${truncateLine(plan.lines[index]?.text ?? "", 32)}»`)
    .join(" · ");
  el.closeGapsUnresolved.textContent = unresolved
    ? `Seguirán con final pero sin inicio: ${unresolved}.`
    : "";
  el.closeGapsUnresolved.classList.toggle("hidden", unresolved === "");
  el.closeGapsApply.disabled = plan.changes.length === 0;
}

async function openCloseGapsPreview() {
  if (!project) return;
  if (linesSyncPending) await flushLinesSync();
  if (!editorLines.some((line) => isContentLine(line) && line.end_ms !== null)) {
    setLyricsStatus("Marca al menos un final antes de cerrar huecos.", "info");
    return;
  }
  if (!closeGapsAnchorReady()) {
    setLyricsStatus(
      "Para cerrar huecos, marca el inicio y el final de la primera línea de la letra.",
      "error",
    );
    return;
  }
  try {
    const plan = await invoke<GapPlan>("plan_close_gaps", {
      lines: editorLines.map((line) => ({ ...line })),
    });
    if (plan.changes.length === 0 && plan.unresolved.length === 0) {
      setLyricsStatus("No hay huecos que cerrar.", "info");
      return;
    }
    pendingGapPlan = plan;
    renderCloseGapsPreview(plan);
    gapReturnFocus = document.activeElement as HTMLElement | null;
    el.closeGapsModal.classList.remove("hidden");
    el.closeGapsCancel.focus();
  } catch (e) {
    setLyricsStatus(`No se pudo calcular el cierre: ${e}`, "error");
  }
}

function closeCloseGapsPreview() {
  el.closeGapsModal.classList.add("hidden");
  pendingGapPlan = null;
  gapReturnFocus?.focus();
  gapReturnFocus = null;
}

function applyCloseGaps() {
  const plan = pendingGapPlan;
  if (!plan) return;
  markHistory.push({
    kind: "snapshot",
    lines: editorLines.map((line) => ({ ...line })),
  });
  editorLines = plan.lines.map((line) => ({ ...line }));
  editorCurrent = firstPendingIndex();
  el.lyricsTextarea.value = plainTextFromLines(editorLines);
  closeCloseGapsPreview();
  renderEditorLines();
  updateLyricsAvailability();
  const starts = plan.changes.filter((change) => change.target === "start").length;
  const ends = plan.changes.length - starts;
  setLyricsStatus(
    `Cierre aplicado: ${starts} ${starts === 1 ? "inicio" : "inicios"} y ${ends} ${ends === 1 ? "final" : "finales"}.`,
    "ok",
  );
  markLyricsDirty();
}

el.lyricsCloseGaps.addEventListener("click", () => void openCloseGapsPreview());
el.closeGapsCancel.addEventListener("click", () => closeCloseGapsPreview());
el.closeGapsApply.addEventListener("click", () => applyCloseGaps());

async function splitLineAt(index: number) {
  const line = editorLines[index];
  if (!line || line.blank) return;
  try {
    const parts = await invoke<[string, string] | null>("split_line_text", {
      text: line.text,
    });
    if (!parts) {
      setLyricsStatus("La línea es demasiado corta para dividirla.", "info");
      return;
    }
    const [first, second] = parts;
    editorLines.splice(
      index,
      1,
      {
        text: first,
        start_ms: line.start_ms,
        end_ms: null,
        effective_end_ms: null,
        blank: false,
      },
      {
        text: second,
        start_ms: null,
        end_ms: line.end_ms,
        effective_end_ms: null,
        blank: false,
      },
    );
    editorCurrent = index + 1;
    markHistory = [];
    el.lyricsTextarea.value = plainTextFromLines(editorLines);
    renderEditorLines();
    markLyricsDirty();
    setLyricsStatus("Línea dividida. Marca el inicio de la segunda.", "ok");
  } catch (e) {
    setLyricsStatus(`No se pudo dividir: ${e}`, "error");
  }
}

function insertNoteAt(index: number) {
  const line = editorLines[index];
  if (!line || !line.blank || isNoteLine(line)) return;
  markHistory.push({
    kind: "snapshot",
    lines: editorLines.map((item) => ({ ...item })),
  });
  // La misma fila pasa a ser nota y sigue siendo la frontera de estrofa:
  // no se agrega ni se quita ninguna línea.
  editorLines.splice(index, 1, {
    text: "♪",
    start_ms: null,
    end_ms: null,
    effective_end_ms: null,
    blank: true,
  });
  editorCurrent = index;
  el.lyricsTextarea.value = plainTextFromLines(editorLines);
  renderEditorLines();
  updateLyricsAvailability();
  markLyricsDirty();
  setLyricsStatus("Nota instrumental creada. Marca su inicio o final.", "ok");
}

function mergeWithNext(index: number) {
  const next = nextTextIndex(index, 1);
  if (next < 0) {
    setLyricsStatus("No hay una línea siguiente para unir.", "info");
    return;
  }
  const line = editorLines[index];
  const other = editorLines[next];
  line.text = `${line.text.trim()} ${other.text.trim()}`.trim();
  line.end_ms = other.end_ms ?? null;
  if (line.start_ms === null) line.start_ms = other.start_ms;
  editorLines.splice(next, 1);
  editorCurrent = index;
  markHistory = [];
  el.lyricsTextarea.value = plainTextFromLines(editorLines);
  renderEditorLines();
  markLyricsDirty();
  setLyricsStatus("Líneas unidas.", "ok");
}

function updateLyricsAvailability() {
  el.lyricsSourceLabel.textContent =
    !editorHasTag && !editorHasManual
      ? "Sin letra"
      : editorSource === "manual"
        ? "Letra manual"
        : "Letra del audio";
  el.lyricsUseTag.disabled = !editorHasTag || editorSource === "tag";
  el.lyricsUseManual.disabled = !editorHasManual || editorSource === "manual";
  el.lyricsMark.disabled = !project || !currentLineIsContent();
  el.lyricsMarkEnd.disabled = !project || !currentLineIsContent();
  const hasEnd = editorLines.some(
    (line) => isContentLine(line) && line.end_ms !== null,
  );
  const anchored = closeGapsAnchorReady();
  el.lyricsCloseGaps.disabled = !project || !hasEnd || !anchored;
  el.lyricsCloseGaps.title = anchored
    ? "Deriva los inicios que faltan desde los finales"
    : "Marca el inicio y el final de la primera línea para cerrar huecos";
  el.lyricsUndo.disabled = markHistory.length === 0;
  const hasText = editorLines.some(isContentLine);
  el.lyricsExport.disabled = !hasText;
  el.lyricsToAudio.disabled =
    !project ||
    !editorLines.some((line) => isContentLine(line) && line.start_ms !== null);
  el.lyricsAdd.disabled = !project;
  el.lyricsSave.disabled = !project;
  const hasTimedLyrics = editorLines.some(
    (line) => line.start_ms !== null || line.end_ms !== null,
  );
  el.lyricsClearTimes.disabled = !project || (!hasTimedLyrics && !editorHasTag);
  el.lyricsScrub.disabled = !project;
  el.lyricsVolume.disabled = !project;
  el.lyricsStop.disabled = !project;
}

function autoEndAt(index: number): number | null {
  const line = editorLines[index];
  if (!line || line.start_ms === null) return null;
  for (let i = index + 1; i < editorLines.length; i += 1) {
    const next = editorLines[i];
    if (isContentLine(next) && next.start_ms !== null) {
      return Math.max(line.start_ms + 1, next.start_ms - 40);
    }
  }
  return null;
}

function updateLyricsHint() {
  if (editorLines.length === 0) {
    el.lyricsHint.textContent = "Escribe o pega la letra para empezar.";
    return;
  }
  if (editorCurrent < 0) {
    el.lyricsHint.textContent =
      "Todas las líneas están marcadas. Puedes ajustar un tiempo o elegir otra línea.";
    return;
  }
  const line = editorLines[editorCurrent];
  el.lyricsHint.textContent = `Siguiente: «${line?.text ?? ""}»`;
}

function buildLineActions(
  line: EditorLine,
  index: number,
  textTools: boolean,
): HTMLDivElement {
  const actions = document.createElement("div");
  actions.className = "lyric-actions";

  const button = (
    text: string,
    title: string,
    onClick: () => void,
    disabled = false,
  ) => {
    const element = document.createElement("button");
    element.type = "button";
    element.textContent = text;
    element.title = title;
    element.disabled = disabled;
    element.addEventListener("click", onClick);
    return element;
  };

  const seek = button(
    "▶",
    "Ir a este tiempo",
    () => {
      editorCurrent = index;
      if (line.start_ms !== null) seekEditor(line.start_ms);
      renderEditorLines();
    },
    line.start_ms === null,
  );

  const earlier = button(
    "−50",
    "Adelantar 50 ms",
    () => {
      if (line.start_ms === null) return;
      line.start_ms = Math.max(0, line.start_ms - 50);
      editorCurrent = index;
      renderEditorLines();
      markLyricsDirty();
    },
    line.start_ms === null,
  );

  const later = button(
    "+50",
    "Atrasar 50 ms",
    () => {
      if (line.start_ms === null) return;
      const limit = project?.duration_ms ?? line.start_ms + 50;
      line.start_ms = Math.min(limit, line.start_ms + 50);
      editorCurrent = index;
      renderEditorLines();
      markLyricsDirty();
    },
    line.start_ms === null,
  );

  const start = button("Inicio", "Marcar el inicio de esta línea en el segundo actual", () =>
    markStartAt(index, false),
  );
  const end = button("Final", "Marcar el final de esta línea en el segundo actual", () =>
    markEndAt(index, false),
  );

  const auto = button(
    "Auto",
    "Quitar el fin manual y usar el automático",
    () => {
      line.end_ms = null;
      editorCurrent = index;
      renderEditorLines();
      markLyricsDirty();
    },
    line.end_ms === null,
  );

  actions.append(seek, earlier, later, start, end, auto);

  if (textTools) {
    actions.append(
      button("÷", "Dividir la línea en dos", () => void splitLineAt(index)),
      button("∪", "Unir con la línea siguiente", () => mergeWithNext(index)),
    );
  }

  if (isNoteLine(line)) {
    actions.appendChild(
      button("✕", "Quitar la nota y dejar el separador", () => {
        editorLines[index] = {
          text: "",
          start_ms: null,
          end_ms: null,
          effective_end_ms: null,
          blank: true,
        };
        editorCurrent = index;
        el.lyricsTextarea.value = plainTextFromLines(editorLines);
        renderEditorLines();
        markLyricsDirty();
      }),
    );
  } else {
    actions.appendChild(
      button("✕", "Eliminar esta línea", () => {
        editorLines.splice(index, 1);
        editorCurrent = firstPendingIndex();
        markHistory = [];
        el.lyricsTextarea.value = plainTextFromLines(editorLines);
        renderEditorLines();
        markLyricsDirty();
      }),
    );
  }

  return actions;
}

function renderEditorLines() {
  el.lyricsLines.replaceChildren();
  if (editorLines.length === 0) {
    const empty = document.createElement("p");
    empty.className = "note";
    empty.textContent =
      "Todavía no hay líneas. Escribe o pega la letra a la izquierda.";
    el.lyricsLines.appendChild(empty);
    updateLyricsHint();
    updateLyricsAvailability();
    return;
  }

  editorLines.forEach((line, index) => {
    const row = document.createElement("div");
    row.className = "lyric-row";
    if (line.blank) row.classList.add("blank");
    if (index === editorCurrent) row.classList.add("current");

    const time = document.createElement("span");
    time.className = "lyric-time";
    if (!isContentLine(line)) {
      time.textContent = "—";
    } else {
      const start = document.createElement("span");
      start.textContent =
        line.start_ms === null ? "Inicio —" : `Inicio ${mmssPrecise(line.start_ms)}`;
      const end = document.createElement("span");
      const manual = line.end_ms !== null;
      const effective = manual
        ? line.end_ms
        : (autoEndAt(index) ?? line.effective_end_ms ?? null);
      end.className = `end ${manual ? "manual" : "auto"}`;
      end.textContent =
        effective === null ? "Fin —" : `Fin ${mmssPrecise(effective)}`;
      end.title = manual ? "Fin manual" : "Fin automático";
      time.append(start, end);
    }

    if (line.blank) {
      const label = document.createElement("em");
      if (isNoteLine(line)) {
        label.textContent = "♪ nota instrumental · separador";
        row.classList.add("note");
        row.append(time, label, buildLineActions(line, index, false));
        row.addEventListener("click", (event) => {
          const target = event.target as HTMLElement;
          if (target.tagName === "BUTTON") return;
          editorCurrent = index;
          renderEditorLines();
        });
      } else {
        label.textContent = "separador / línea vacía";
        const actions = document.createElement("div");
        actions.className = "lyric-actions";
        const note = document.createElement("button");
        note.type = "button";
        note.textContent = "♪ Nota";
        note.title = "Convertir este espacio en una nota instrumental";
        note.setAttribute("aria-label", "Insertar nota instrumental en este espacio");
        note.addEventListener("click", () => insertNoteAt(index));
        const remove = document.createElement("button");
        remove.type = "button";
        remove.textContent = "✕";
        remove.title = "Eliminar esta línea";
        remove.addEventListener("click", () => {
          editorLines.splice(index, 1);
          editorCurrent = firstPendingIndex();
          markHistory = [];
          el.lyricsTextarea.value = plainTextFromLines(editorLines);
          renderEditorLines();
          markLyricsDirty();
        });
        actions.append(note, remove);
        row.append(time, label, actions);
      }
      el.lyricsLines.appendChild(row);
      return;
    }

    const input = document.createElement("input");
    input.className = "lyric-text";
    input.value = line.text;
    input.setAttribute("aria-label", `Texto de la línea ${index + 1}`);
    input.addEventListener("input", () => {
      line.text = input.value;
      el.lyricsTextarea.value = plainTextFromLines(editorLines);
      updateLyricsHint();
      markLyricsDirty();
    });

    row.append(time, input, buildLineActions(line, index, true));
    row.addEventListener("click", (event) => {
      const target = event.target as HTMLElement;
      if (target.tagName === "INPUT" || target.tagName === "BUTTON") return;
      editorCurrent = index;
      renderEditorLines();
    });
    el.lyricsLines.appendChild(row);
  });

  const current = el.lyricsLines.querySelector<HTMLElement>(".lyric-row.current");
  current?.scrollIntoView({ block: "nearest" });
  updateLyricsHint();
  updateLyricsAvailability();
}

function editorTimeMs(): number {
  if (!audio.paused && audio.readyState >= 2) return audio.currentTime * 1000;
  return Number(el.scrub.value);
}

function seekEditor(ms: number) {
  if (!project) return;
  const t = Math.max(0, Math.min(project.duration_ms, ms));
  audio.currentTime = t / 1000;
  el.scrub.value = String(Math.round(t));
  if (playing) {
    clockBaseMs = t;
    clockStart = performance.now();
  }
  updateTime(t);
  el.lyricsTime.textContent = mmssPrecise(t);
  void requestFrame(t, true);
}

function applyLyricsState(state: LyricsState, resetText = true) {
  if (linesSyncTimer !== null) {
    window.clearTimeout(linesSyncTimer);
    linesSyncTimer = null;
  }
  linesSyncPending = false;
  linesSyncToken += 1;
  editorLines = state.lines.map((line) => ({
    ...line,
    start_ms: line.start_ms !== null && line.start_ms >= 0 ? line.start_ms : null,
    end_ms: line.end_ms !== null && line.end_ms >= 0 ? line.end_ms : null,
  }));
  editorSource = state.source;
  editorHasTag = state.has_tag;
  editorHasManual = state.has_manual;
  editorCurrent = firstPendingIndex();
  markHistory = [];
  if (resetText) el.lyricsTextarea.value = plainTextFromLines(editorLines);
  if (project) {
    project.has_lyrics = state.verses > 0;
    project.synced = state.synced;
    project.stanzas = state.stanzas;
    project.first_line = state.first_line;
    project.lyrics_source = state.source;
    project.has_tag_lyrics = state.has_tag;
    project.has_manual_lyrics = state.has_manual;
  }
  updateExportEnabled();
  renderEditorLines();
  updateLyricsAvailability();
}

function needsLyricsSave(): boolean {
  return lyricsDirty || linesSyncPending;
}

/** Marca la letra como pendiente. Nada se persiste hasta pulsar «Guardar». */
function markLyricsDirty() {
  if (!project) return;
  lyricsDirty = true;
  el.lyricsEditStatus.textContent = "Cambios sin guardar.";
}

async function saveLyricsNow(): Promise<void> {
  if (linesSyncPending) await flushLinesSync();
  const current = project;
  if (!current) return;
  // Si el texto aún no se pudo convertir, no se guardan líneas viejas.
  if (linesSyncPending) return;
  if (blockOrphanSave()) return;
  lyricsDirty = false;
  const snapshot = editorLines.map((line) => ({ ...line }));
  const task = lyricsSaveChain.then(async () => {
    try {
      const state = await invoke<LyricsState>("apply_manual_lyrics", {
        lines: snapshot,
      });
      editorSource = state.source;
      editorHasTag = state.has_tag;
      editorHasManual = state.has_manual;
      current.has_lyrics = state.verses > 0;
      current.synced = state.synced;
      current.stanzas = state.stanzas;
      current.first_line = state.first_line;
      current.lyrics_source = state.source;
      current.has_tag_lyrics = state.has_tag;
      current.has_manual_lyrics = state.has_manual;
      // Si se vació la letra manual, el backend cae a la del tag: mostrarla.
      if (
        !snapshot.some(isContentLine) &&
        state.lines.length > 0
      ) {
        editorLines = state.lines.map((line) => ({
    ...line,
    start_ms: line.start_ms !== null && line.start_ms >= 0 ? line.start_ms : null,
    end_ms: line.end_ms !== null && line.end_ms >= 0 ? line.end_ms : null,
  }));
        editorCurrent = firstPendingIndex();
        el.lyricsTextarea.value = plainTextFromLines(editorLines);
        renderEditorLines();
      }
      updateLyricsAvailability();
      updateExportEnabled();
      await requestFrame(Number(el.scrub.value), true);
      el.lyricsEditStatus.textContent = "Guardado.";
      setLyricsStatus("Letra guardada.", "ok");
    } catch (e) {
      lyricsDirty = true;
      el.lyricsEditStatus.textContent = "Sin guardar.";
      setLyricsStatus(`No se pudo guardar la letra: ${e}`, "error");
    }
  });
  lyricsSaveChain = task;
  return task;
}

type TextSyncResult = { lines: number; timed: number };

/**
 * Convierte el texto del panel izquierdo en líneas del panel derecho.
 *
 * Conserva los tiempos de las líneas cuyo texto no cambió. La versión
 * automática no reescribe el textarea ni salta de línea: el cursor del usuario
 * se queda donde está.
 */
async function applyTextToLines(opts: {
  rewriteTextarea: boolean;
  keepCurrent: boolean;
}): Promise<TextSyncResult | null> {
  if (linesSyncTimer !== null) {
    window.clearTimeout(linesSyncTimer);
    linesSyncTimer = null;
  }
  const text = el.lyricsTextarea.value;
  const token = ++linesSyncToken;
  const parsed = await invoke<EditorLine[]>("parse_lyrics_text", { text });
  // Si el usuario siguió escribiendo mientras se leía, manda el texto nuevo.
  if (token !== linesSyncToken || el.lyricsTextarea.value !== text) return null;

  const previous = new Map<
    string,
    { start: number | null; end: number | null }[]
  >();
  for (const line of editorLines) {
    if (!isContentLine(line)) continue;
    const queue = previous.get(line.text) ?? [];
    queue.push({ start: line.start_ms, end: line.end_ms });
    previous.set(line.text, queue);
  }
  editorLines = parsed.map((line) => {
    if (!isContentLine(line)) return { ...line };
    const old = previous.get(line.text)?.shift();
    return {
      ...line,
      start_ms: line.start_ms ?? old?.start ?? null,
      end_ms: line.end_ms ?? old?.end ?? null,
    };
  });

  const keepCurrent =
    opts.keepCurrent &&
    editorCurrent >= 0 &&
    editorCurrent < editorLines.length &&
    isContentLine(editorLines[editorCurrent]);
  if (!keepCurrent) editorCurrent = firstPendingIndex();
  markHistory = [];
  linesSyncPending = false;
  if (opts.rewriteTextarea) {
    el.lyricsTextarea.value = plainTextFromLines(editorLines);
  }
  renderEditorLines();
  updateLyricsAvailability();

  const lines = editorLines.filter(isContentLine).length;
  const timed = editorLines.filter(
    (line) => isContentLine(line) && line.start_ms !== null,
  ).length;
  return { lines, timed };
}

/** Vuelca ya mismo el texto pendiente, sin pasar por el temporizador. */
async function flushLinesSync() {
  if (linesSyncTimer !== null) {
    window.clearTimeout(linesSyncTimer);
    linesSyncTimer = null;
  }
  try {
    await applyTextToLines({ rewriteTextarea: false, keepCurrent: true });
  } catch (e) {
    setLyricsStatus(`No se pudieron leer las líneas: ${e}`, "error");
  }
  // Si el texto cambió durante la lectura, queda pendiente: se reintenta.
  if (linesSyncPending) scheduleLinesSync();
}

function scheduleLinesSync() {
  linesSyncPending = true;
  if (linesSyncTimer !== null) window.clearTimeout(linesSyncTimer);
  // Un vaciado puede ser el paso previo a pegar otra letra: se espera algo
  // más para no borrar el panel derecho a mitad del reemplazo.
  const delay = el.lyricsTextarea.value.trim() === "" ? 900 : 350;
  linesSyncTimer = window.setTimeout(() => {
    linesSyncTimer = null;
    void autoSyncLines();
  }, delay);
}

async function autoSyncLines() {
  if (!project) return;
  try {
    const result = await applyTextToLines({
      rewriteTextarea: false,
      keepCurrent: true,
    });
    if (!result) return;
    if (result.lines === 0) {
      // No se guarda solo: el usuario puede estar reemplazando la letra.
      lyricsDirty = true;
      el.lyricsEditStatus.textContent = "Cambios sin guardar.";
      setLyricsStatus(
        "La letra está vacía. Pulsa «Guardar» para confirmarlo.",
        "info",
      );
      return;
    }
    markLyricsDirty();
    setLyricsStatus(
      `${result.lines} líneas listas; marca el inicio de la primera.`,
      "ok",
    );
  } catch (e) {
    setLyricsStatus(`No se pudieron leer las líneas: ${e}`, "error");
  }
}

async function prepareLyrics() {
  setLyricsStatus("Leyendo líneas…");
  try {
    const result = await applyTextToLines({
      rewriteTextarea: true,
      keepCurrent: false,
    });
    if (!result) return;
    setLyricsStatus(`${result.lines} líneas, ${result.timed} con tiempo.`, "ok");
    markLyricsDirty();
  } catch (e) {
    setLyricsStatus(`No se pudieron preparar las líneas: ${e}`, "error");
  }
}

async function openLyricsEditor() {
  if (!project) return;
  el.lyricsModal.classList.remove("hidden");
  setLyricsStatus("Cargando letra…");
  el.lyricsEditStatus.textContent = "";
  try {
    const state = await invoke<LyricsState>("lyrics_state");
    lyricsDirty = false;
    applyLyricsState(state);
    setLyricsStatus(
      state.verses === 0
        ? "Pega la letra y prepara las líneas."
        : `${state.verses} versos, ${state.synced} con tiempo.`,
      "info",
    );
  } catch (e) {
    setLyricsStatus(`No se pudo cargar la letra: ${e}`, "error");
  }

  if (project) {
    el.lyricsScrub.max = String(project.duration_ms);
    el.lyricsScrub.value = el.scrub.value;
  }
  el.lyricsVolume.value = String(Math.round(volumeLevel * 100));
  paintVolumeIcon();
  el.lyricsPlay.textContent = playing ? "❚❚" : "▶";

  if (lyricsClock !== null) window.clearInterval(lyricsClock);
  lyricsClock = window.setInterval(() => {
    const t = editorTimeMs();
    el.lyricsTime.textContent = mmssPrecise(t);
    if (!lyricsScrubbing) el.lyricsScrub.value = String(Math.round(t));
    el.lyricsPlay.textContent = playing ? "❚❚" : "▶";
  }, 100);

  if (el.lyricsTextarea.value.trim() === "") el.lyricsTextarea.focus();
  else el.lyricsMark.focus();
}

async function closeLyricsEditorNow() {
  if (lyricsClock !== null) {
    window.clearInterval(lyricsClock);
    lyricsClock = null;
  }
  el.lyricsUnsavedModal.classList.add("hidden");
  el.lyricsModal.classList.add("hidden");
  await requestFrame(Number(el.scrub.value), true);
}

async function discardLyricsChanges(): Promise<boolean> {
  try {
    const state = await invoke<LyricsState>("lyrics_state");
    lyricsDirty = false;
    applyLyricsState(state);
    return true;
  } catch (e) {
    setLyricsStatus(`No se pudieron descartar los cambios: ${e}`, "error");
    return false;
  }
}

function requestCloseLyricsEditor() {
  if (!needsLyricsSave()) {
    void closeLyricsEditorNow();
    return;
  }
  el.lyricsUnsavedModal.classList.remove("hidden");
  el.lyricsUnsavedCancel.focus();
}

function cancelUnsavedClose() {
  el.lyricsUnsavedModal.classList.add("hidden");
  el.lyricsClose.focus();
}

async function saveAndCloseLyrics() {
  el.lyricsUnsavedModal.classList.add("hidden");
  await saveLyricsNow();
  if (needsLyricsSave()) return;
  await closeLyricsEditorNow();
}

async function discardAndCloseLyrics() {
  el.lyricsUnsavedModal.classList.add("hidden");
  if (!(await discardLyricsChanges())) return;
  await closeLyricsEditorNow();
}

el.lyricsOpen.addEventListener("click", () => void openLyricsEditor());
el.lyricsClose.addEventListener("click", () => requestCloseLyricsEditor());
el.lyricsUnsavedCancel.addEventListener("click", cancelUnsavedClose);
el.lyricsUnsavedSave.addEventListener("click", () => void saveAndCloseLyrics());
el.lyricsUnsavedDiscard.addEventListener("click", () => void discardAndCloseLyrics());
el.lyricsSave.addEventListener("click", () => void saveLyricsNow());
el.lyricsPrepare.addEventListener("click", () => void prepareLyrics());
// Escribir o pegar en el panel izquierdo crea las líneas del panel derecho,
// conservando los tiempos de las líneas cuyo texto no cambió.
el.lyricsTextarea.addEventListener("input", () => {
  el.lyricsEditStatus.textContent = "Cambios sin guardar.";
  scheduleLinesSync();
});

el.lyricsLoad.addEventListener("click", async () => {
  let path: unknown;
  try {
    path = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "Letra LRC", extensions: ["lrc", "txt"] }],
    });
  } catch (e) {
    setLyricsStatus(`No se pudo abrir el diálogo: ${e}`, "error");
    return;
  }
  if (typeof path !== "string") return;
  try {
    el.lyricsTextarea.value = await invoke<string>("read_lrc_file", { path });
    await prepareLyrics();
  } catch (e) {
    setLyricsStatus(`No se pudo leer el LRC: ${e}`, "error");
  }
});

el.lyricsExport.addEventListener("click", async () => {
  if (!project) return;
  if (blockOrphanSave()) return;
  if (needsLyricsSave()) await saveLyricsNow();
  if (needsLyricsSave()) return;
  const base = (project.meta.title ?? project.title ?? "letra").replace(
    /[\\/:*?"<>|]/g,
    "_",
  );
  let path: string | null = null;
  try {
    path = await save({
      defaultPath: `${base}.lrc`,
      filters: [{ name: "Letra LRC", extensions: ["lrc"] }],
    });
  } catch (e) {
    setLyricsStatus(`No se pudo abrir el diálogo: ${e}`, "error");
    return;
  }
  if (!path) return;
  try {
    await invoke("export_lrc", { path });
    setLyricsStatus(`LRC exportado en ${path}.`, "ok");
  } catch (e) {
    setLyricsStatus(`No se pudo exportar: ${e}`, "error");
  }
});

el.lyricsToAudio.addEventListener("click", async () => {
  if (!project) return;
  if (blockOrphanSave()) return;
  if (needsLyricsSave()) await saveLyricsNow();
  if (needsLyricsSave()) return;

  const confirmed = await confirmDialog(
    "Se escribirán la letra y los tiempos en los metadatos del archivo de audio. " +
      "Antes se guardará una copia de respaldo junto al archivo. " +
      "Si el formato no admite estos campos, no se modificará.",
    {
      title: "Guardar letra en el audio",
      kind: "warning",
      okLabel: "Escribir en el audio",
      cancelLabel: "Cancelar",
    },
  );
  if (!confirmed) return;

  const position = Number(el.scrub.value);
  const source = convertFileSrc(project.path);
  stopPlayback();
  // Liberar el archivo para que Windows permita reescribir los tags.
  audio.removeAttribute("src");
  audio.load();
  setLyricsStatus("Escribiendo metadatos en el audio…");

  try {
    const result = await invoke<TagSaveResult>("write_audio_tags");
    applyLyricsState(result.state);
    audio.src = source;
    audio.currentTime = position / 1000;
    await requestFrame(position, true);
    setLyricsStatus(
      `Letra guardada en el audio. Respaldo: ${result.backup}`,
      "ok",
    );
  } catch (e) {
    audio.src = source;
    audio.currentTime = position / 1000;
    setLyricsStatus(`No se pudo escribir en el audio: ${e}`, "error");
  }
});

el.lyricsClearTimes.addEventListener("click", async () => {
  if (!project) return;
  const confirmed = await confirmDialog(
    "Se quitarán todos los tiempos de la letra activa. " +
      "Si el audio tiene marcas de tiempo en sus tags, también se borrarán. " +
      "El texto, los separadores y el resto de los metadatos no se modifican. " +
      "La copia de letra que no esté activa no se toca. " +
      "Si se modifica el audio, antes se guardará una copia de respaldo junto al archivo.",
    {
      title: "Borrar tiempos de la letra",
      kind: "warning",
      okLabel: "Borrar tiempos",
      cancelLabel: "Cancelar",
    },
  );
  if (!confirmed) return;

  const position = Number(el.scrub.value);
  const source = convertFileSrc(project.path);
  stopPlayback();
  // Liberar el archivo para que Windows permita reescribir los tags.
  audio.removeAttribute("src");
  audio.load();
  setLyricsStatus("Borrando los tiempos de la letra…");

  try {
    const result = await invoke<TagSaveResult>("clear_lyrics_timestamps");
    applyLyricsState(result.state);
    audio.src = source;
    audio.currentTime = position / 1000;
    await requestFrame(position, true);
    setLyricsStatus(
      result.audio_cleared
        ? `Tiempos borrados de la letra y del audio. Respaldo: ${result.backup}`
        : "Tiempos de la letra borrados. El audio no tenía tiempos.",
      "ok",
    );
  } catch (e) {
    audio.src = source;
    audio.currentTime = position / 1000;
    setLyricsStatus(`No se pudieron borrar los tiempos: ${e}`, "error");
  }
});

async function switchLyricsSource(source: "tag" | "manual") {
  if (needsLyricsSave()) await saveLyricsNow();
  if (needsLyricsSave()) return;
  try {
    const state = await invoke<LyricsState>("set_lyrics_source", { source });
    applyLyricsState(state);
    await requestFrame(Number(el.scrub.value), true);
    setLyricsStatus("Fuente de letra cambiada.", "ok");
  } catch (e) {
    setLyricsStatus(`No se pudo cambiar la letra: ${e}`, "error");
  }
}

el.lyricsUseTag.addEventListener("click", () => void switchLyricsSource("tag"));
el.lyricsUseManual.addEventListener("click", () =>
  void switchLyricsSource("manual"),
);

el.lyricsPlay.addEventListener("click", () => {
  if (playing) stopPlayback();
  else startPlayback();
  el.lyricsPlay.textContent = playing ? "❚❚" : "▶";
});

el.lyricsMark.addEventListener("click", () => {
  if (!project) return;
  if (editorCurrent < 0) editorCurrent = firstPendingIndex();
  if (!editorLines[editorCurrent]) {
    setLyricsStatus("No quedan líneas por marcar.", "info");
    return;
  }
  markStartAt(editorCurrent);
});

el.lyricsMarkEnd.addEventListener("click", () => {
  if (!project) return;
  if (editorCurrent < 0) editorCurrent = firstPendingIndex();
  const index = editorCurrent;
  if (!editorLines[index]) {
    setLyricsStatus("Elige una línea para marcar su final.", "info");
    return;
  }
  markEndAt(index, true);
});

el.lyricsUndo.addEventListener("click", () => {
  const action = markHistory.pop();
  if (!action) return;
  if (action.kind === "snapshot") {
    editorLines = action.lines.map((line) => ({ ...line }));
    editorCurrent = firstPendingIndex();
    el.lyricsTextarea.value = plainTextFromLines(editorLines);
    renderEditorLines();
    updateLyricsAvailability();
    markLyricsDirty();
    setLyricsStatus("Cierre de huecos deshecho.", "info");
    return;
  }
  const line = editorLines[action.index];
  if (!line) return;
  if (action.field === "start") {
    line.start_ms = null;
    line.end_ms = null;
  } else {
    line.end_ms = null;
  }
  editorCurrent = action.index;
  renderEditorLines();
  updateLyricsAvailability();
  markLyricsDirty();
  setLyricsStatus("Última marca deshecha.", "info");
});

el.lyricsAdd.addEventListener("click", () => {
  if (!project) return;
  const index = editorCurrent >= 0 ? editorCurrent + 1 : editorLines.length;
  editorLines.splice(index, 0, {
    text: "",
    start_ms: null,
    end_ms: null,
    effective_end_ms: null,
    blank: false,
  });
  editorCurrent = index;
  el.lyricsTextarea.value = plainTextFromLines(editorLines);
  renderEditorLines();
  updateLyricsAvailability();
  markLyricsDirty();
  const row = el.lyricsLines.children[index] as HTMLElement | undefined;
  row?.querySelector<HTMLInputElement>(".lyric-text")?.focus();
});

window.addEventListener("keydown", (event) => {
  if (!el.lyricsUnsavedModal.classList.contains("hidden")) {
    if (event.key === "Escape") {
      event.preventDefault();
      cancelUnsavedClose();
      return;
    }
    if (event.key === "Tab") {
      const focusable = Array.from(
        el.lyricsUnsavedModal.querySelectorAll<HTMLElement>(
          "button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])",
        ),
      ).filter((item) => !item.classList.contains("hidden"));
      if (focusable.length === 0) return;
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement as HTMLElement | null;
      const inside = active !== null && el.lyricsUnsavedModal.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        first.focus();
      }
    }
    return;
  }
  if (!el.closeGapsModal.classList.contains("hidden")) {
    if (event.key === "Escape") {
      event.preventDefault();
      closeCloseGapsPreview();
      return;
    }
    if (event.key === "Tab") {
      const focusable = Array.from(
        el.closeGapsModal.querySelectorAll<HTMLElement>(
          "button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])",
        ),
      ).filter((item) => !item.classList.contains("hidden"));
      if (focusable.length === 0) return;
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement as HTMLElement | null;
      const inside = active !== null && el.closeGapsModal.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        first.focus();
      }
    }
    return;
  }
  if (event.key !== "Escape") return;
  if (el.lyricsModal.classList.contains("hidden")) return;
  event.preventDefault();
  requestCloseLyricsEditor();
});

// --- valores por defecto ----------------------------------------------------

el.reset.addEventListener("click", async () => {
  if (!project || exporting) return;

  const message =
    "Se reinician el estilo y tamaño de la letra, la tipografía, los colores, " +
    "el fondo, la ficha, la portada, el encuadre, los fps y la posición del " +
    "logo de esta plantilla. Los datos de la ficha vuelven a los del archivo " +
    "de audio.\n\n" +
    "Se conservan la canción, la letra, el formato y la plantilla elegida.\n\n" +
    "Esta acción sobrescribe los ajustes guardados de esta canción.";
  let confirmed = false;
  try {
    confirmed = await confirmDialog(message, {
      title: "Volver a los valores por defecto",
      kind: "warning",
      okLabel: "Restablecer",
      cancelLabel: "Cancelar",
    });
  } catch (e) {
    setStatus(`No se pudo pedir confirmación: ${e}`, "error");
    return;
  }
  if (!confirmed) return;

  // Un autoguardado pendiente escribiría los valores viejos después del
  // reinicio: primero se vacía, y el reinicio manda.
  await flushSave();
  if (saving !== null) {
    window.clearTimeout(saving);
    saving = null;
  }
  setStatus("Restableciendo valores…");

  try {
    const result = await invoke<ResetResult>("reset_project");
    project.meta = result.meta;
    project.params = result.params;
    project.fps = result.fps;
    project.format_profiles = result.format_profiles;
    project.wordmark = result.wordmark;
    project.has_cover = result.has_cover;
    project.has_audio_cover = result.has_cover;
    project.has_badge = result.has_badge;

    fillMeta(result.meta);
    fillParams(result.params, result.fps);

    if (adjustingLogo) {
      adjustingLogo = false;
      logoHandle?.classList.add("hidden");
      if (logoBtn) logoBtn.textContent = "Ajustar logo…";
    }

    await requestFrame(Number(el.scrub.value), true);
    if (result.warnings.length > 0) {
      setStatus(
        `Valores restablecidos con avisos: ${result.warnings.join("; ")}`,
        "info",
      );
    } else {
      setStatus("Valores restablecidos.", "ok");
    }
  } catch (e) {
    setStatus(`No se pudo restablecer: ${e}`, "error");
  }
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
