export type LogoParams = { scale: number; x: number; y: number };

export type LogoDefaults = {
  scale: number | null;
  x: number | null;
  y: number | null;
};

export type LogoState = {
  customized: boolean;
  hasCustomPath: boolean;
  hasWordmark: boolean;
};

/** ¿Los sliders muestran el proyecto o la posición de fábrica? */
export function usesLogoParams(state: LogoState): boolean {
  return state.customized || state.hasCustomPath || !state.hasWordmark;
}

export function logoSliderValues(
  params: LogoParams,
  defaults: LogoDefaults,
  state: LogoState,
): LogoParams {
  if (usesLogoParams(state)) return params;
  return {
    scale: defaults.scale ?? 1,
    x: defaults.x ?? 0.11,
    y: defaults.y ?? 0.08,
  };
}

export function logoResetValues(defaults: LogoDefaults): LogoParams {
  return {
    scale: defaults.scale ?? 1,
    x: defaults.x ?? 0.11,
    y: defaults.y ?? 0.08,
  };
}

export function logoCenterFromBox(box: { x: number; y: number; w: number; h: number }): {
  x: number;
  y: number;
} {
  return { x: box.x + box.w / 2, y: box.y + box.h / 2 };
}
