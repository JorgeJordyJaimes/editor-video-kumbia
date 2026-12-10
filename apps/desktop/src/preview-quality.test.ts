import { describe, expect, it } from "vitest";

import {
  parsePreviewQuality,
  previewQualityNote,
  previewWidthFor,
} from "./preview-quality";

describe("previewWidthFor", () => {
  it("al reproducir con calidad fija manda el tope de 960", () => {
    const width = previewWidthFor({
      quality: "1",
      playing: true,
      nativeWidth: 1920,
      viewportWidth: 1400,
      dpr: 2,
    });
    expect(width).toBe(960);
  });

  it("al reproducir en automático usa el tope fluido de 960", () => {
    const width = previewWidthFor({
      quality: "auto",
      playing: true,
      nativeWidth: 1920,
      viewportWidth: 1400,
      dpr: 2,
    });
    expect(width).toBe(960);
  });

  it("al reproducir al 75 % también manda el tope de 960", () => {
    const width = previewWidthFor({
      quality: "0.75",
      playing: true,
      nativeWidth: 1920,
      viewportWidth: 1400,
      dpr: 2,
    });
    expect(width).toBe(960);
  });

  it("en pausa automática usa el ancho de pantalla con tope de 1600", () => {
    const width = previewWidthFor({
      quality: "auto",
      playing: false,
      nativeWidth: 1920,
      viewportWidth: 1400,
      dpr: 2,
    });
    expect(width).toBe(1600);
  });

  it("en pausa al 100 % usa la resolución nativa", () => {
    const width = previewWidthFor({
      quality: "1",
      playing: false,
      nativeWidth: 1920,
      viewportWidth: 900,
      dpr: 1,
    });
    expect(width).toBe(1920);
  });

  it("en vertical al 75 % usa 810 px", () => {
    const width = previewWidthFor({
      quality: "0.75",
      playing: false,
      nativeWidth: 1080,
      viewportWidth: 900,
      dpr: 1,
    });
    expect(width).toBe(810);
  });

  it("al 50 % en horizontal usa 960 px", () => {
    const width = previewWidthFor({
      quality: "0.5",
      playing: false,
      nativeWidth: 1920,
      viewportWidth: 1200,
      dpr: 1,
    });
    expect(width).toBe(960);
  });

  it("nunca baja de 400 px", () => {
    const width = previewWidthFor({
      quality: "0.5",
      playing: false,
      nativeWidth: 1080,
      viewportWidth: 300,
      dpr: 1,
    });
    expect(width).toBe(540);
  });
});

describe("parsePreviewQuality", () => {
  it("acepta los valores conocidos", () => {
    expect(parsePreviewQuality("1")).toBe("1");
    expect(parsePreviewQuality("0.75")).toBe("0.75");
    expect(parsePreviewQuality("0.5")).toBe("0.5");
    expect(parsePreviewQuality("auto")).toBe("auto");
  });

  it("cae a automática con basura o null", () => {
    expect(parsePreviewQuality(null)).toBe("auto");
    expect(parsePreviewQuality("100")).toBe("auto");
    expect(parsePreviewQuality("")).toBe("auto");
  });
});

describe("previewQualityNote", () => {
  it("describe la automática", () => {
    expect(previewQualityNote("auto", "landscape")).toContain("1600");
    expect(previewQualityNote("auto", "vertical")).toContain("960");
  });

  it("describe la resolución vertical al 75 %", () => {
    expect(previewQualityNote("0.75", "vertical")).toContain("810×1440");
  });
});
