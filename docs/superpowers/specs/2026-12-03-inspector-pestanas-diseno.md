# Diseño: inspector con pestañas por fase (2026-12-03)

> Especificación de trabajo acordada con el usuario. Alcance: **solo frontend**
> (`apps/desktop`); sin cambios de backend, modelo ni sidecar.

## Intención y por qué

El inspector derecho es hoy un acordeón de 9 secciones y más de 40 controles en
una sola columna de 330 px. Navegar exige scroll y abrir/cerrar, y el flujo de
producto ya tiene fases claras ([02 · Interfaz y flujo](../../producto/02-interfaz-y-flujo.md)).
La reorganización convierte el inspector en **pestañas por fase del flujo**,
elegida por el usuario entre tres alternativas, para que cualquier grupo quede
a un clic y la letra suba de nivel.

## Metas

1. Llegar a cualquier grupo de controles en **un clic** desde la pestaña.
2. La letra —lo único brillante del producto— con pestaña propia y acceso
   directo a su editor.
3. Ver **qué fases tienen cambios** sin recorrer controles.
4. Conservar el caso feliz: abrir → elegir plantilla → exportar.

## No-metas y anti-metas

- Sin backend, sin campo `family`, sin contrato de capacidades (queda para otra fase).
- Sin nuevos parámetros ni cambios en el autoguardado, el preview o la exportación.
- Sin rediseñar el modal de letra y sincronización (solo cambia dónde se abre).
- **Anti-meta**: perder WYSIWYG, romper los `id` de controles (los cachea
  `main.ts`) o dejar visibles controles sin efecto.

## Enfoque elegido

**Pestañas por fase** (decisión del usuario). Alternativas descartadas:

- **Acordeón mejorado**: más barato, familiar, pero no corta el scroll de una
  lista larga.
- **Rail de iconos**: el más compacto, pero con 9 grupos queda apretado en 330 px.

## Diseño

### Pestañas

`Canción · Diseño · Letra · Salida` en la cabecera del inspector, con roles
ARIA (`tablist`/`tab`/`tabpanel`) y flechas ←/→ para moverse con teclado. La
pestaña activa se recuerda mientras la app está abierta; no se persiste.

### Mapeo de secciones actuales

| Pestaña | Contenido (secciones actuales) |
|---|---|
| **Canción** | Canción (metadatos, nivel de ficha, texto sobre la foto) |
| **Diseño** | Identidad + Imagen + Pista + Color y fondo, como subgrupos |
| **Letra** | Letra (tipografía, color, resaltado) + botón **Editar y sincronizar…** que abre el modal existente |
| **Salida** | Salida (fps) + Cierre + Avanzado + nota de autoguardado |

- Dentro de cada pestaña, los subgrupos siguen siendo `<details>` **abiertos
  por defecto**; se pueden plegar varios a la vez (sin acordeón exclusivo).
- El botón **Letra…** del topbar **se muda** a la pestaña Letra con el nombre
  «Editar y sincronizar…»; el modal, su flujo y sus garantías no cambian.

### Comodidad

- **Punto ● en la pestaña** cuando algún control dentro difiere del valor de
  fábrica (los sliders ya exponen su diferencia; los `select` se comparan con
  los `default_*` de `TemplateOption`).
- Ancho del inspector: **330 → 360 px**. La media query de 900 px sigue
  colapsando a una sola columna.

### Sin cambios

Topbar (resto), escenario, transporte, barra de exportación, modales,
`syncFormatUi` y toda la lógica por familia: se mueven controles de lugar, no
comportamiento.

## Restricciones

- Solo `apps/desktop/index.html`, `src/styles.css` y `src/main.ts`.
- Los `id` de los controles se conservan tal cual.
- Interfaz y documentación en español.

## Verificación

1. `npm run build` (tsc) en verde dentro de `apps/desktop`.
2. Abrir la app con una canción real y recorrer los tres recorridos del
   [35 · §0.10](../../identidad/35-mapa-de-familias-y-panel.md): tema del canal,
   short del mismo tema, prueba de identidad.
3. Ningún control visible sin efecto en la plantilla activa (matriz §5.4).
4. Actualizar los documentos dueños: `docs/producto/02-interfaz-y-flujo.md`,
   `docs/identidad/35-mapa-de-familias-y-panel.md` (§5.10) y
   `docs/historial/52-cronologia.md`; commit y push.

## Decisiones del experto (reversibles)

1. Mover **Letra…** del topbar a la pestaña Letra.
2. Punto ● de cambios por pestaña.
3. Ancho 360 px en lugar de 330 px.
