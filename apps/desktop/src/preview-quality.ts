export type PreviewQuality = "auto" | "1" | "0.75" | "0.5";

export const PREVIEW_QUALITY_KEY = "kumbia.previewQuality";

const QUALITIES: readonly PreviewQuality[] = ["auto", "1", "0.75", "0.5"];

export function parsePreviewQuality(value: string | null | undefined): PreviewQuality {
  return QUALITIES.includes(value as PreviewQuality) ? (value as PreviewQuality) : "auto";
}

type WidthInput = {
  quality: PreviewQuality;
  playing: boolean;
  nativeWidth: number;
  viewportWidth: number;
  dpr: number;
};

/**
 * Ancho de la previsualización. La calidad elegida manda en pausa; al
 * reproducir manda el tope de fluidez (960 px) también con calidad manual:
 * a 1920 el encode por fotograma hacía la reproducción inusable en equipos
 * modestos, y el marco en pantalla rara vez supera ese ancho útil.
 */
export function previewWidthFor({
  quality,
  playing,
  nativeWidth,
  viewportWidth,
  dpr,
}: WidthInput): number {
  if (quality !== "auto") {
    const width = Math.round(nativeWidth * Number(quality));
    const capped = playing ? Math.min(width, 960) : width;
    return Math.min(1920, Math.max(400, capped));
  }
  const full = Math.round(viewportWidth * dpr);
  const cap = playing ? 960 : 1600;
  return Math.min(cap, Math.max(400, full));
}

export function previewQualityNote(
  quality: PreviewQuality,
  format: "landscape" | "vertical",
): string {
  if (quality === "auto") {
    return "Automática: hasta 1600 px en pausa y 960 px al reproducir. La imagen se amplía al marco.";
  }
  const native = format === "vertical" ? 1080 : 1920;
  const width = Math.round(native * Number(quality));
  const height = Math.round(format === "vertical" ? width * (16 / 9) : width * (9 / 16));
  const playingWidth = Math.min(width, 960);
  const playingHeight = Math.round(
    format === "vertical" ? playingWidth * (16 / 9) : playingWidth * (9 / 16),
  );
  const percent = Math.round(Number(quality) * 100);
  return `${percent} %: ${width}×${height} en pausa; al reproducir, hasta ${playingWidth}×${playingHeight}. Si se entrecorta, bajá la calidad.`;
}
