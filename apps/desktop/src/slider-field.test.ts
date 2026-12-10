import { describe, expect, test } from "vitest";
import {
  decimalsFromStep,
  formatDelta,
  formatRangeValue,
  isAtDefault,
  snapRangeValue,
  trimZeros,
} from "./slider-field";

describe("snapRangeValue", () => {
  test("ajusta al paso y recorta en los extremos", () => {
    expect(snapRangeValue(1.234, 0.6, 1.6, 0.05)).toBe(1.25);
    expect(snapRangeValue(0, 0.6, 1.6, 0.05)).toBe(0.6);
    expect(snapRangeValue(99, 0.6, 1.6, 0.05)).toBe(1.6);
  });

  test("conserva valores sobre la rejilla del paso", () => {
    expect(snapRangeValue(0.4375, 0, 1, 0.01)).toBe(0.44);
    expect(snapRangeValue(-0.5, -0.5, 0.5, 0.01)).toBe(-0.5);
  });

  test("un valor no numérico cae al mínimo en vez de romper la barra", () => {
    expect(snapRangeValue(Number.NaN, 0.8, 1.3, 0.01)).toBe(0.8);
  });
});

describe("formato de valores", () => {
  test("decimalesFromStep lee los decimales del paso", () => {
    expect(decimalsFromStep("0.05")).toBe(2);
    expect(decimalsFromStep("1")).toBe(0);
    expect(decimalsFromStep("any")).toBe(0);
    expect(decimalsFromStep("")).toBe(0);
  });

  test("formatRangeValue recorta ceros sin perder el valor", () => {
    expect(formatRangeValue(1, 2)).toBe("1");
    expect(formatRangeValue(1.25, 2)).toBe("1.25");
    expect(formatRangeValue(0.5, 2)).toBe("0.5");
  });

  test("trimZeros deja intactos los enteros", () => {
    expect(trimZeros("2.00")).toBe("2");
    expect(trimZeros("2")).toBe("2");
  });
});

describe("diferencia respecto al valor por defecto", () => {
  test("formatDelta muestra 0 en fábrica y signo fuera de ella", () => {
    expect(formatDelta(1, 1, 2)).toBe("0");
    expect(formatDelta(1.15, 1, 2)).toBe("+0.15");
    expect(formatDelta(0.85, 1, 2)).toBe("−0.15");
  });

  test("isAtDefault tolera el redondeo al paso", () => {
    expect(isAtDefault(1.004, 1, 2)).toBe(true);
    expect(isAtDefault(1.01, 1, 2)).toBe(false);
  });
});
