import { describe, expect, it } from "vitest";

import {
  logoCenterFromBox,
  logoResetValues,
  logoSliderValues,
  usesLogoParams,
} from "./logo-layout";

const params = { scale: 1.3, x: 0.2, y: 0.3 };
const defaults = { scale: null, x: 0.921307, y: 0.1225 };

describe("usesLogoParams", () => {
  it("usa el manifiesto para un wordmark de fábrica", () => {
    expect(
      usesLogoParams({ customized: false, hasCustomPath: false, hasWordmark: true }),
    ).toBe(false);
  });

  it("usa el proyecto en cuanto el usuario ajusta o sube un logo", () => {
    expect(
      usesLogoParams({ customized: true, hasCustomPath: false, hasWordmark: true }),
    ).toBe(true);
    expect(
      usesLogoParams({ customized: false, hasCustomPath: true, hasWordmark: true }),
    ).toBe(true);
  });

  it("Editorial V siempre usa el proyecto porque no tiene wordmark", () => {
    expect(
      usesLogoParams({ customized: false, hasCustomPath: false, hasWordmark: false }),
    ).toBe(true);
  });
});

describe("logoSliderValues", () => {
  it("muestra la fábrica cuando el logo no se tocó", () => {
    expect(
      logoSliderValues(params, defaults, {
        customized: false,
        hasCustomPath: false,
        hasWordmark: true,
      }),
    ).toEqual({ scale: 1, x: 0.921307, y: 0.1225 });
  });

  it("muestra el proyecto cuando el usuario ajustó", () => {
    expect(
      logoSliderValues(params, defaults, {
        customized: true,
        hasCustomPath: false,
        hasWordmark: true,
      }),
    ).toEqual(params);
  });

  it("usa 0.11/0.08 si el manifiesto no declara posición", () => {
    expect(
      logoSliderValues(params, { scale: null, x: null, y: null }, {
        customized: false,
        hasCustomPath: false,
        hasWordmark: true,
      }),
    ).toEqual({ scale: 1, x: 0.11, y: 0.08 });
  });
});

describe("logoResetValues", () => {
  it("vuelve a escala 1 y a la posición del manifiesto", () => {
    expect(logoResetValues({ scale: 1.2, x: 0.4, y: 0.5 })).toEqual({
      scale: 1.2,
      x: 0.4,
      y: 0.5,
    });
    expect(logoResetValues(defaults)).toEqual({
      scale: 1,
      x: 0.921307,
      y: 0.1225,
    });
  });
});

describe("logoCenterFromBox", () => {
  it("calcula el centro de un rectángulo normalizado", () => {
    expect(logoCenterFromBox({ x: 0.1, y: 0.2, w: 0.2, h: 0.1 })).toEqual({
      x: 0.2,
      y: 0.25,
    });
  });
});
