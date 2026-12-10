import { describe, expect, test } from "vitest";
import {
  isContentLine,
  isNoteLine,
  mmss,
  mmssPrecise,
  plainTextFromLines,
  truncateLine,
} from "./lyrics-text";
import type { EditorLine } from "./types";

const line = (overrides: Partial<EditorLine>): EditorLine => ({
  text: "",
  start_ms: null,
  end_ms: null,
  blank: false,
  ...overrides,
});

describe("formatos de tiempo", () => {
  test("mmss formatea minutos y segundos con piso en cero", () => {
    expect(mmss(0)).toBe("0:00");
    expect(mmss(61_000)).toBe("1:01");
    expect(mmss(-5_000)).toBe("0:00");
  });

  test("mmssPrecise agrega centésimas redondeadas", () => {
    expect(mmssPrecise(61_500)).toBe("1:01.50");
    expect(mmssPrecise(61_504)).toBe("1:01.50");
    expect(mmssPrecise(61_510)).toBe("1:01.51");
  });
});

describe("clasificación de líneas", () => {
  test("la nota es una línea en blanco con ♪, ni el separador vacío ni el texto", () => {
    expect(isNoteLine(line({ blank: true, text: "♪" }))).toBe(true);
    expect(isNoteLine(line({ blank: true, text: "" }))).toBe(false);
    expect(isNoteLine(line({ blank: false, text: "♪" }))).toBe(false);
  });

  test("contenido = texto cantable o nota; separador vacío no", () => {
    expect(isContentLine(line({ text: "Hola" }))).toBe(true);
    expect(isContentLine(line({ blank: true, text: "" }))).toBe(false);
    expect(isContentLine(line({ blank: true, text: "♪" }))).toBe(true);
    expect(isContentLine(line({ text: "  " }))).toBe(false);
  });
});

describe("plainTextFromLines", () => {
  test("reconstruye el texto con separadores y notas", () => {
    const lines = [
      line({ text: "Uno" }),
      line({ blank: true, text: "" }),
      line({ blank: true, text: "♪" }),
      line({ text: "Dos" }),
    ];
    expect(plainTextFromLines(lines)).toBe("Uno\n\n♪\n\nDos");
  });
});

describe("truncateLine", () => {
  test("deja el texto corto intacto y colapsa espacios", () => {
    expect(truncateLine("  hola   mundo  ")).toBe("hola mundo");
  });

  test("recorta al máximo con elipsis", () => {
    const out = truncateLine("a".repeat(100), 56);
    expect(out).toHaveLength(56);
    expect(out.endsWith("…")).toBe(true);
  });
});
