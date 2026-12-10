/**
 * Matemática compartida por todas las barras de parámetros del inspector.
 * Una sola implementación para que el valor escrito a mano, la lectura de
 * diferencia y el botón de restablecer se comporten igual en cada control.
 */

/** Decimales que implica un paso (`"0.05"` → 2, `"1"`/`"any"`/vacío → 0). */
export function decimalsFromStep(step: string): number {
  if (!step || step === "any") return 0;
  const dot = step.indexOf(".");
  return dot === -1 ? 0 : step.length - dot - 1;
}

/** Quita los ceros decimales sobrantes (`"1.25"` queda, `"1.00"` → `"1"`). */
export function trimZeros(value: string): string {
  return value.includes(".") ? value.replace(/\.?0+$/, "") : value;
}

/** Valor actual listo para mostrar, sin ceros de relleno. */
export function formatRangeValue(value: number, decimals: number): string {
  return trimZeros(value.toFixed(decimals));
}

/**
 * Ajusta un valor escrito a mano al rango y a la rejilla del paso,
 * anclada en el mínimo. Un valor no numérico cae al mínimo: la barra
 * nunca queda en un estado imposible de leer.
 */
export function snapRangeValue(value: number, min: number, max: number, step: number): number {
  if (!Number.isFinite(value)) return min;
  const clamped = Math.min(max, Math.max(min, value));
  if (!Number.isFinite(step) || step <= 0) return clamped;
  const snapped = min + Math.round((clamped - min) / step) * step;
  const decimals = decimalsFromStep(String(step));
  return Number(Math.min(max, Math.max(min, snapped)).toFixed(decimals));
}

/** Diferencia respecto al valor por defecto, con signo (`+0.15`, `−2`, `0`). */
export function formatDelta(value: number, base: number, decimals: number): string {
  const factor = 10 ** decimals;
  const delta = Math.round((value - base) * factor) / factor;
  if (delta === 0) return "0";
  const magnitude = trimZeros(Math.abs(delta).toFixed(decimals));
  return delta > 0 ? `+${magnitude}` : `−${magnitude}`;
}

/** ¿El valor está en fábrica, tolerando el redondeo al paso? */
export function isAtDefault(value: number, base: number, decimals: number): boolean {
  const factor = 10 ** decimals;
  return Math.round((value - base) * factor) === 0;
}
