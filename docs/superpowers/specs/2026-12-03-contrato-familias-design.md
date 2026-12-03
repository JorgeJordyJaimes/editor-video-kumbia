# Diseño: contrato de familias (2026-12-03)

> Especificación de trabajo acordada con el usuario. Enfoque elegido: **A — archivo
> de familia por identidad** (decisión del usuario entre tres caminos), con
> **perfiles de aspecto por familia** incluidos.
> Motivación declarada por el usuario: **sumar familias nuevas y ampliar las
> existentes sin romper nada**.

## Intención y por qué

Hoy «familia» es una convención repartida en cinco lugares sin dueño: (1) el
`backdrop` del manifiesto usado como bandera, (2) IDs hardcodeados en
`skin.rs::embedded_for` y `HIDDEN`, (3) los booleanos `gradient`/`editorial` de
`TemplateOption`, (4) ~15 switches en `main.ts` (`FamilyKey`, `familyOf`,
`FAMILY_INFO`, `familyChoices`, optgroups), y (5) las tres claves fijas de
`FamilyTypeProfiles` en el sidecar. Agregar una familia exige tocar los cinco;
ampliar una (p. ej. una paleta más en Chicha) exige reeditar 6 manifiestos y no
olvidar ninguna regla del frontend.

El contrato convierte a la familia en **datos con un único dueño**: un archivo
por familia; las plantillas la referencian; la ventana la consume y deja de
tener familias escritas en su código.

## Metas

1. **Una familia = un archivo** con identidad (rótulo, descripción, nota de
   tipografía) y menús (estilos, paletas, subrayados, fuentes).
2. **La ventana renderiza desde datos**: optgroups, desplegables filtrados,
   insignia y nota de familia salen de `list_families()`; ninguna familia queda
   escrita en `main.ts`.
3. **Perfiles de aspecto por familia**: al cambiar de familia se guardan
   estilo, paleta, subrayado y el bloque de fondo (los cinco campos
   `backdrop_*`) en el perfil de la origen y se restauran los de la destino
   (hoy solo la tipografía se recuerda; hay una regla provisional de reset al
   volver a Chicha, que muere acá). Incluye el fondo por decisión expresa del
   usuario.
4. **Sidecar abierto a N familias**: `FamilyTypeProfiles` pasa de struct con
   tres claves a mapa abierto; la cuarta familia persiste sin tocar el modelo.
5. **Validación que blinda la ampliación**: pruebas que fallan si un manifiesto
   apunta a una familia inexistente, si un default no pertenece al menú, o si
   una plantilla nueva no declara familia.

## No-metas y anti-metas

- **Cero cambio visual o de comportamiento fuera de la función aprobada**: los
  menús *congellan en datos* lo que hoy filtra `familyChoices` (p. ej.
  Gradiente con solo `solid`/`gradient`). Ampliar un menú es una decisión
  posterior del usuario, editando el archivo. Los perfiles de aspecto son la
  única función nueva y sus dos únicos deltas son: (a) al volver a una familia
  se recupera su estilo/paleta/subrayado/fondo, y (b) al cambiar de variante
  dentro de una familia esos ajustes se conservan (hoy se restablecen a
  defaults en cada salto a Gradiente/Editorial); en ambos casos, igual que la
  tipografía ya se comporta (D‑T38).
- Sin modos nuevos de `BackdropMode`, sin trabajo en el compositor: una
  familia nueva que reutilice los modos existentes no toca el motor. (Una
  familia que necesite un fondo nuevo es otro proyecto.)
- Sin plantillas nuevas (RA/RB/RC rockola siguen pendientes).
- Sin tocar el editor de letra, la exportación ni `skin.rs` (las familias nuevas
  declaran su piel en el manifiesto, como ya lo hacen Gradiente y Editorial;
  `embedded_for` queda documentado como legado de las chicha).
- **Anti-meta**: romper la apertura de sidecars viejos, cambiar el render de
  proyectos existentes o dejar una plantilla sin familia resoluble.

## Contrato

### Archivo de familia — `templates/familias/<id>.json`

```json
{
  "schema": 1,
  "id": "chicha",
  "label": "Chicha",
  "desc": "pizarra y collage del canal",
  "font_note": "El título y la ficha usan la piel de la plantilla; la fuente elegida viste el rótulo de la letra.",
  "fonts": [],
  "lyric_styles": ["gradient", "solid", "neon", "shadow"],
  "palettes": ["chicha", "fuego", "lima", "oceano", "violeta", "dorado", "cine"],
  "underlines": ["brush", "thin", "none"]
}
```

- `fonts` vacío = catálogo completo (regla actual de Chicha, ya documentada en
  `TemplateOption`). El menú de fuentes por plantilla sigue viniendo del param
  `font` del manifiesto; el archivo de familia lo declara para el contrato y la
  validación cruza que las plantillas de la familia no ofrezcan una fuente
  fuera de él.
- **Menús congelados = comportamiento actual de `familyChoices`**, incluido el
  orden (Gradiente: estilos `["solid", "gradient"]`, paletas
  `["cine", "violeta", "oceano"]`, subrayados `["none", "thin"]`).
- **Tres menús vacíos = la familia no usa el sistema de color de letra** y la
  ventana oculta el bloque (exactamente el caso Editorial de hoy).
- `label`, `desc` y `font_note` reemplazan a `FAMILY_INFO` en `main.ts`.

### Enfoques considerados

- **A — archivo de familia (elegido)**: datos con dueño único; agregar/ampliar
  no toca el código de la ventana. Coste: archivo nuevo, comando nuevo, mapa
  en el sidecar.
- **B — todo en el manifiesto de plantilla**: sin archivos nuevos, pero las
  listas se repiten en cada plantilla de la familia y la ampliación exige
  reeditar todas sin olvidar ninguna. Descartado por duplicación; además los
  manifiestos ya demuestran deriva real: el param `palette` de T1 declara 6
  opciones cuando la ventana ofrece 7 (`cine` no está en el manifiesto).
- **C — solo consolidar Rust**: un solo lugar en código. Descartado porque
  agregar una familia seguiría siendo editar código y recompilar, no escribir
  datos.

### Cambios por capa

**Manifiestos (14):** cada `manifest.json` gana `"family": "<id>"` (una línea).
Regla de compatibilidad: sin el campo, se deriva como hoy (`backdrop`
`Gradient` → `lyrics`, `Editorial` → `editorial`, si no → `chicha`), para que
proyectos y manifiestos externos sigan resolviendo.

**Rust (`kumbia-core`):** `Template` gana `#[serde(default)] pub family: String`.
Sin bump de `TEMPLATE_SCHEMA` ni de `PROJECT_FILE_SCHEMA` (precedente:
`family_profiles` se añadió con `#[serde(default)]` sin bumpar).

**Rust (`kumbia-render`):** nuevo módulo `families.rs` con `FamilySpec`
(deserializa el archivo de familia) y `family_specs()`; los tres archivos se
embeben con `include_str!`. `template_catalog()` resuelve la familia (campo o
derivación) y `TemplateOption` gana `family: String`. Validación: id único,
rótulo no vacío, defaults de las plantillas ∈ menús de su familia, toda
plantilla del catálogo resuelve a una familia existente.

**Comando nuevo:** `list_families() -> Vec<FamilySpec>` en el backend Tauri.

**Ventana (`main.ts`):**
- `FamilyKey` pasa de union cerrada a `string`; `familyOf` usa `t.family`.
- `FAMILY_INFO`, `familyChoices` y los optgroups fijos de `populateTemplates`
  se reemplazan por los datos de `list_families()`.
- El bloque de color de letra se oculta cuando los tres menús llegan vacíos.
- Los switches que son de **motor**, no de menú, se quedan pero keyados por
  `backdrop`/booleans existentes (fondo degradado solo en modo `gradient`;
  paletas editoriales solo con param `editorial_palette`), no por nombre de
  familia: así una familia nueva que reuse esos modos hereda los controles.
- **Perfiles de aspecto**: `TypeProfile` gana `lyric_style`, `palette`,
  `underline` y el bloque de fondo (`backdrop_palette`, `backdrop_color`,
  `backdrop_glow`, `backdrop_intensity`, `backdrop_direction`, con
  `#[serde(default)]`); `captureActiveTypeProfile`/restauración los capturan y
  aplican; la regla provisional «al volver a chicha se restablecen estilo,
  paleta y subrayado» se elimina (el perfil de cada familia manda). La
  restauración aplica del perfil solo lo que el modo de fondo de la plantilla
  destino usa (Chicha/Editorial ignoran el bloque sin borrarlo).

### Reglas de decisión (respuestas del builder check)

1. **Semántica del perfil — igual que la tipografía de hoy** (D‑T38): cruce de
   familias → se captura el perfil de la origen y se restaura el de la destino
   (o los defaults si no existe). Cambio de variante **dentro** de una misma
   familia → se conserva el ajuste del usuario; el handler actual que aplica
   defaults de manifiesto en cada salto a una plantilla Gradiente/Editorial se
   retira también para saltos intra-familia. `ficha` y `highlight` siguen
   viniendo del manifiesto en cada cambio de plantilla, como hoy: no son
   aspecto de familia.
2. **Precedencia al abrir un proyecto o cambiar de formato**: manda `params`
   (el snapshot por formato, que es lo que renderiza). El perfil de la familia
   se **siembra** desde `params` cuando le faltan los campos nuevos — el mismo
   mecanismo que ya usa `fillParams` con la tipografía. Así ningún proyecto
   existente cambia su primer render y el cambio 16:9↔9:16 sigue siendo dueño
   de su propio aspecto (D‑T51).
3. **Fábrica por familia sin default en manifiesto**: el **primer ítem de cada
   menú** del archivo de familia. Coincide exacto con los tres fallbacks
   hardcodeados de hoy (chicha → `gradient`/`chicha`/`brush`, resto →
   `solid`/`cine`/`none`); una prueba lo fija. La familia falsa de la
   verificación gana fábrica sin tocar `main.ts`.
4. **Punto ●**: sigue comparando contra los defaults de plantilla
   (`default_*` del manifiesto; si faltan, el primer ítem del menú — regla
   anterior). **Nunca** contra el perfil vivo, que se sincroniza en cada
   autoguardado y haría el punto imposible de encender.

**Sidecar:** `FamilyTypeProfiles` pasa de struct con tres claves a
`BTreeMap<String, TypeProfile>` con `#[serde(default)]`. Los sidecars viejos
abren sin cambios: sus claves `lyrics`/`editorial`/`chicha` caen en el mapa tal
cual. Sin bump de esquema; prueba nueva de tolerancia.

### Migración y compatibilidad

- Sidecars viejos: abren (mapa acepta las claves existentes; campos nuevos del
  perfil con defaults).
- Manifiestos con `family` ausente: derivación actual, sin error.
- Plantillas ocultas (T1, T5_SPLIT, T6_ASIMETRICA): reciben `family: "chicha"`
  y siguen ocultas; `HIDDEN` no cambia.
- Valores guardados fuera de menú: mecanismo **(heredado)** vigente, sin
  reescritura silenciosa (regla del doc 35 §6.5 confirmada).

## Restricciones

- WYSIWYG intacto: preview y export usan el mismo `Renderer`; nada del contrato
  crea un camino paralelo.
- Determinismo: los archivos de familia viajan embebidos en el binario, como
  los manifiestos.
- Idioma: datos y documentación en español; identificadores en inglés.
- Documentación dueña: el contrato de familia vive en
  `docs/especificacion/14` (plantilla); el modelo del perfil, en `13` (modelo
  de datos); `docs/identidad/35` cita por referencia y marca su §6.3 como
  implementado; entrada en `52-cronologia.md` y decisión técnica nueva en
  `51-decisiones-tecnicas.md`.

## Verificación

1. `cargo test --workspace` con las pruebas nuevas de contrato (familia
   existe, defaults ∈ menú, opciones de plantilla ⊆ familia, catálogo completo
   resuelve) y de tolerancia de sidecar viejo.
2. `npm run build` y recorrido en la app: insignia, desplegables y optgroups
   idénticos a hoy (congelados); cambio de familia ida y vuelta recupera
   estilo/paleta/subrayado; punto ● recalcula con el perfil.
3. Prueba de "no se rompe": crear en el repo de trabajo una familia falsa con
   menú ampliado y una plantilla de prueba que la apunte → la ventana la
   muestra sin tocar `main.ts`; se descarta antes del commit.

## Lo que queda a criterio del constructor

- Estructura exacta de `FamilySpec` en Rust y nombres de las pruebas.
- Detalles del refactor de `main.ts` (orden de funciones, extracción de
  helpers) mientras no cambie comportamiento.
- Cómo repartir la validación entre `template_catalog()` y las pruebas.
