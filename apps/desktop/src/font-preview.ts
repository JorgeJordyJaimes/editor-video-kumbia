// Previsualización de las familias del selector. Se carga solo la cara
// Regular de cada familia para identificar la tipografía; el fotograma real
// sigue usando todas las caras desde el motor Rust.
const PREVIEW_FACES: Record<string, string> = {
  montserrat: new URL(
    "../../../templates/EDITORIAL_BASE/fonts/Montserrat-Regular.ttf",
    import.meta.url,
  ).href,
  archivo_black: new URL(
    "../../../assets/fonts/ArchivoBlack-Regular.ttf",
    import.meta.url,
  ).href,
  sora: new URL(
    "../../../templates/LYRICS_BASE/fonts/Sora-Regular.ttf",
    import.meta.url,
  ).href,
  league_spartan: new URL(
    "../../../assets/fonts/LeagueSpartan-Regular.ttf",
    import.meta.url,
  ).href,
  manrope: new URL(
    "../../../templates/LYRICS_BASE/fonts/Manrope-Regular.ttf",
    import.meta.url,
  ).href,
  space_grotesk: new URL(
    "../../../templates/LYRICS_BASE/fonts/SpaceGrotesk-Regular.ttf",
    import.meta.url,
  ).href,
  dmsans: new URL(
    "../../../templates/LYRICS_BASE/fonts/DMSans-Regular.ttf",
    import.meta.url,
  ).href,
  inter: new URL(
    "../../../assets/fonts/Inter-Regular.ttf",
    import.meta.url,
  ).href,
  roboto: new URL(
    "../../../assets/fonts/Roboto-Regular.ttf",
    import.meta.url,
  ).href,
  source_sans_3: new URL(
    "../../../assets/fonts/SourceSans3-Regular.ttf",
    import.meta.url,
  ).href,
};

const CSS_FAMILIES: Record<string, string> = {
  montserrat: "KumbiaPreview-Montserrat",
  archivo_black: "KumbiaPreview-ArchivoBlack",
  sora: "KumbiaPreview-Sora",
  league_spartan: "KumbiaPreview-LeagueSpartan",
  manrope: "KumbiaPreview-Manrope",
  space_grotesk: "KumbiaPreview-SpaceGrotesk",
  dmsans: "KumbiaPreview-DMSans",
  inter: "KumbiaPreview-Inter",
  roboto: "KumbiaPreview-Roboto",
  source_sans_3: "KumbiaPreview-SourceSans3",
};

export function installFontPreviews() {
  if (document.getElementById("kumbia-font-previews")) return;
  const style = document.createElement("style");
  style.id = "kumbia-font-previews";
  style.textContent = Object.entries(PREVIEW_FACES)
    .map(
      ([id, url]) =>
        `@font-face{font-family:"${CSS_FAMILIES[id]}";src:url("${url}") format("truetype");` +
        "font-style:normal;font-weight:400;font-display:swap;}",
    )
    .join("\n");
  document.head.appendChild(style);
}

/** Familia CSS para la muestra; `null` si la fuente no tiene archivo de vista previa. */
export function fontPreviewFamily(id: string): string | null {
  if (id === "system:Helvetica Neue") {
    // Si Windows no la tiene, la muestra usa Inter, igual que el motor.
    return `"Helvetica Neue", "KumbiaPreview-Inter", sans-serif`;
  }
  if (id.startsWith("system:")) return `"${id.slice(7)}", sans-serif`;
  return CSS_FAMILIES[id] ? `"${CSS_FAMILIES[id]}"` : null;
}
