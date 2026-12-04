# Logo precargado personalizable

## Intención

Que el logo que la app ya trae —el wordmark de la plantilla o el logo oficial del
canal— se pueda ajustar con los mismos controles que un logo propio: tamaño,
posición horizontal y posición vertical. Hoy esos controles solo se activan si el
usuario elige un archivo, aunque el logo ya esté en pantalla.

Aplica a toda plantilla con región `wordmark` o `logo`. `EDITORIAL_H` no declara
ninguna de las dos y sigue sin bloque de logo.

## Decisión

La personalización es **por canción y por formato**, igual que los sliders de
Editorial hoy. Un solo dueño del dato: `Params` (`editorial_logo_scale`,
`editorial_logo_x`, `editorial_logo_y`) dentro del sidecar y de
`format_profiles`. El archivo global `plantillas.json` deja de escribirse.

Se descartó la alternativa global por plantilla porque convivirían dos
mecanismos: sliders por canción y arrastre global, con dos videos distintos para
la misma canción según la puerta de salida.

## Cómo queda

- **Logo propio ausente:** se usa el wordmark de la plantilla; si la plantilla no
  tiene wordmark pero sí región `logo`, se usa el logo oficial del canal.
- **Renderer:** el logo precargado pasa por la misma ruta de composición que el
  logo propio (`build_editorial_logo`), de modo que tamaño y centro salen de
  `EditorialStyle`. Se retira `build_wordmark` como ruta de posición del logo
  por defecto.
- **Arrastre:** el recuadro de «Ajustar logo» deja de representar la región y
  pasa a representar el rectángulo real del logo. Al soltar, escribe el centro
  en `editorial_logo_x/y`, marca el logo como personalizado y guarda el
  proyecto. Ya no llama a `set_wordmark` ni escribe `plantillas.json`.
- **Controles:** tamaño y posición se habilitan para cualquier logo visible, no
  solo para uno propio. «Mostrar logotipo» sigue ocultando el logo completo.
- **Restablecer:** «Usar el del canal» o «Usar el de la plantilla» limpia la ruta
  propia y devuelve tamaño y posición a los defaults del manifiesto de la
  plantilla activa.

## Compatibilidad

`Params` gana `logo_customized: bool` con `serde(default)`. Sin bump de esquema.

- `false` = el logo está de fábrica. El render usa los defaults del manifiesto y
  no los `editorial_logo_*` viejos del sidecar, así un proyecto anterior no se
  mueve al abrirse.
- `true` = el usuario movió o redimensionó el logo. El render usa
  `editorial_logo_scale/x/y` del proyecto.
- Los defaults `editorial_logo_x/y` de los manifiestos se recalculan para que el
  centro coincida con la posición actual del wordmark. Así fábrica y
  personalización arrancan en el mismo sitio.
- Las posiciones globales ya guardadas en `plantillas.json` se siguen leyendo
  como respaldo para la CLI; al ajustar desde la ventana, el valor pasa al
  sidecar y esa plantilla deja de depender del archivo global.

## Calidad del logo

El logo precargado no se ve pixelado por falta de resolución: el wordmark mide
1024×983 y el logo oficial 4280×4112, de sobra para 1080p y 1920 vertical. La
causa es el filtro de escalado.

`Raster::draw_centered` usa `PixmapPaint::default()`, que en `tiny-skia` es
`FilterQuality::Nearest`. Ese camino lo usan el logo oficial, el logo propio y
el cierre: al reducirlos a ~100 px, cada píxel de origen cae en un bloque sin
interpolar. El wordmark de Chicha y Gradiente usa `Raster::resized`, que sí es
bicúbico, por eso no siempre se nota.

En esta ronda, los logos se escalan con `Raster::resized` (bicúbico) antes de
colocarlos; el resto de usos de `draw_centered` no cambia. La previsualización
en reproducción trabaja a 960 px de ancho y el navegador la estira: eso puede
verse algo más suave, pero no produce los bordes en bloque del filtro Nearest.
Al pausar se recompone hasta 1600 px.

Los logos propios se siguen aceptando como PNG, JPG/JPEG o WebP. Un SVG no se
puede cargar hoy porque el motor decodifica ráster; para este problema no hace
falta, porque el logo oficial ya tiene resolución de sobra. Agregar SVG sería
una mejora aparte.

## Validación

- El wordmark de fábrica no cambia de sitio ni de tamaño al abrir proyectos
  viejos.
- Tamaño, posición horizontal y vertical modifican el logo precargado en
  preview y export.
- Ocultar el logo sigue funcionando en las tres familias.
- Un logo propio conserva el comportamiento actual.
- Un sidecar sin `logo_customized` abre y renderiza igual que antes.
- El logo oficial y el propio se reducen con filtro bicúbico, sin bordes en
  bloque.
- Revisión de un fotograma real con el logo movido y escalado.
- `cargo fmt --all --check`, `clippy -D warnings`, `cargo test --workspace` y
  `npm run build` en verde.

## Documentos a actualizar

- `docs/especificacion/13-modelo-de-datos.md`: el logo deja de ser global por
  plantilla y pasa a ser un ajuste del proyecto por formato.
- `docs/especificacion/14-contrato-de-plantilla.md`: el ajuste manual ya no
  salta la validación global; el recuadro usa el rectángulo real.
- `docs/identidad/35-mapa-de-familias-y-panel.md`: el bloque de logo se activa
  para el logo precargado.
- `docs/historial/51-decisiones-tecnicas.md` y `52-cronologia.md`: decisión y
  cambio.
