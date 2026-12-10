import type { EditorLine } from "./types";

/** Formato `m:ss` de un instante en milisegundos (reloj de transporte). */
export const mmss = (ms: number): string => {
  const total = Math.floor(Math.max(0, ms) / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
};

/** Formato `m:ss.cc` para marcas del editor (precisión de centésimas). */
export function mmssPrecise(ms: number): string {
  const value = Math.max(0, Math.round(ms));
  const total = Math.floor(value / 1000);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}.${String(
    Math.floor((value % 1000) / 10),
  ).padStart(2, "0")}`;
}

/** Una línea separadora convertida en marcador instrumental (`♪`). */
export function isNoteLine(line: EditorLine): boolean {
  return line.blank && line.text.trim() === "♪";
}

/** Una línea con texto cantable (o la nota instrumental). */
export function isContentLine(line: EditorLine): boolean {
  return line.text.trim() !== "" && (!line.blank || isNoteLine(line));
}

/** Texto plano del editor: separadores vacíos, notas como `♪`. */
export function plainTextFromLines(lines: EditorLine[]): string {
  return lines
    .map((line) => {
      if (line.blank) return isNoteLine(line) ? "♪\n" : "";
      return line.text;
    })
    .join("\n");
}

/** Recorta un texto largo a `max` caracteres con elipsis, colapsando espacios. */
export function truncateLine(text: string, max = 56): string {
  const clean = text.trim().replace(/\s+/g, " ");
  return clean.length > max ? `${clean.slice(0, max - 1)}…` : clean;
}
