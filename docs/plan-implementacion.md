# Plan de implementación — Fase 1

> Basado en `diseno-tecnico.md` v0.1. Alcance aprobado: **dos tipos de pieza con dos plantillas**.
> **Fase 1 = un tema 16:9 (T1) y un short 9:16 (T3)**, compartiendo el mismo modelo de contenido.
> No se construye rockola, ni mix multicámara, ni detección automática de letra, ni 4K.

## Principio rector

**Rebanadas verticales, cada una verificable sola.** Nada de "primero toda la UI y después el motor". Cada paso termina en algo que se puede mirar, medir o testear. Si un paso no se puede verificar, está mal definido.

## Puertas previas (bloquean el paso 4)

| # | Decisión | Recomendación | Si no se decide |
|---|---|---|---|
| G1 | Rotulación: fuente display transformada vs. arte SVG trazado | **Híbrido**: logo oficial para marca fija, Bungee para stickers y Sniglet para letra | ✅ decidido |
| G2 | Fuente de la letra | **Sniglet ExtraBold** (OFL), redonda y de peso alto | ✅ decidido |
| G3 | Assets chicha: set fijo vs. generados | **Set fijo** empaquetado en `templates/T1` | ✅ decidido |

## Paso 0 — Spike de viabilidad (medio día) — ✅ **HECHO**

Resultado en [`spike0-resultados.md`](spike0-resultados.md): **165 fps, 6 ms por fotograma, rockola de 45 min en ~8 min**. El pipeline elegido se confirma. El código vive en `spikes/spike0-pipeline` (excluido del workspace y del CI).

**Objetivo:** confirmar o desmentir el presupuesto de rendimiento antes de escribir arquitectura.

- Un SVG con una línea de letra: degradado, contorno, rotación.
- Rasterizar con `resvg` → componer con `tiny-skia` sobre un PNG de fondo → 60 segundos a 1080p30 por la tubería a FFmpeg.
- Medir: ms por fotograma, fps de codificación, tamaño de salida.

**Criterio de éxito:** 1 minuto de video en **≤90 segundos** con look aceptable, en EQ-D01.
**Criterio de fracaso:** más de 3 minutos, o el degradado y el contorno no se ven como la referencia.
Si falla: se replantea el pipeline (P4 como arquitectura, o bajar a libass y aceptar look plano). **Se decide acá, no en el mes tres.**

## Paso 1 — Núcleo de datos (2–3 días)

Sin video todavía. Todo testeable en consola.

- `project`: modelo versionado, carga y guardado.
- `lrc`: parser tolerante (los cinco formatos de marca) + estructura de estrofas + **parcheo in situ** al escribir.
- `tags`: lectura y escritura de `USLT` / `LYRICS` / `©lyr`, reutilizando KumbiaTag.
- Regla de activación (`start ≤ t + 150 ms`) como función pura.

**Verificación:**
1. **Ida y vuelta byte a byte:** abrir un LRC, guardarlo sin cambios y obtener **exactamente el mismo texto**. Es la prueba más importante de todo el plan: si esto falla, se corrompen las letras del usuario.
2. Línea en blanco → estrofa; verso sin corchete → `start: null`; `[ar:]` ignorado.
3. Test con 10 archivos reales del catálogo del usuario.

**Riesgo:** el parcheo in situ es más código que re-serializar, pero es la única forma de garantizar cero pérdida.

## Paso 2 — Un fotograma, después un segundo (3–4 días) — ✅ **HECHO**

- `paint`: SVG → bitmap con `resvg`; blit con alfa; transformaciones.
- `render`: bucle de fotogramas, un hilo, tubería a FFmpeg.
- `mux`: sonda del audio, codificación x264, audio AAC.

**Entregable:** un MP4 de 10 segundos, 1080p30, con fondo y **una línea de letra** apareciendo en su tiempo exacto.

**Verificación:** el fotograma del segundo 5 coincide con el esperado (±1 fotograma); el mismo render dos veces da el mismo hash de video.

## Paso 2.5 — Visor mínimo (1–2 días) · *adelantado por decisión del usuario* — ✅ **HECHO**

Ventana Tauri funcionando: elegir audio, leer el tag, ver el resumen de la letra, exportar un clip y abrir el resultado. Verificado en ejecución real (`Editor de Video Kumbia`, ventana respondiendo).

**Por qué existe:** el plan original ponía la primera ventana en el paso 6, y eso deja semanas sin nada que abrir. Un visor de dos días compra motivación y permite probar el motor con las manos, no solo con la consola. No es la UI del paso 6: no tiene edición de metadatos, ni gestión de plantillas, ni atajos.

## Paso 3 — Motor de letra completo (3–4 días) — ✅ **HECHO**

- Stack activa + siguiente atenuada.
- Entrada: fundido + 12 px en 200 ms; la anterior sube y se desvanece.
- **Pasajes sin letra (RF-42):** máquina de estados verso activo / hueco / cola.
  - Hueco 8–25 s: nota que late al BPM (seno determinista, escala 1.0 ↔ 1.06).
  - Cola final: nota hasta 8 s antes del final, luego wordmark grande al centro.
  - El wordmark de esquina se apaga durante el cierre: un dato, una vez.
- Instrumentales (`♪`) y versos sin tiempo.
- Paralelismo con anillo de buffers en orden.

**Entregable:** un tema completo de 3–5 minutos con letra sincronizada, fondo provisional y sin estilo chicha.

**Verificación:** reproducción junto al karaoke de KumbiaTag; la línea activa coincide en todo el tema, sin desfase acumulado.

> **Nota de alcance:** el paralelismo con anillo de buffers **no se implementó**. El motor rinde 87 fps en un núcleo, muy por encima del presupuesto (17 min por rockola de 45). Se añadirá solo si una medición futura lo exige; hoy sería complejidad sin problema que resolver.

## Paso 4 — Piel chicha — ✅ **HECHO** (2026-11-24)

**Entregable:** el mismo tema del paso 3, ahora con identidad propia.

### Lo que se hizo

- [x] Piel empaquetada en `templates/T1`: `layers/board.svg`, `layers/wordmark.png`
      (**logo oficial** con alfa), `layers/sticker-letra.svg`, `layers/note.svg`
      y `fonts/`.
- [x] El manifiesto declara las capas en `skin`; `Skin::load` resuelve rutas
      relativas a la carpeta de la plantilla. El renderizador ya no conoce
      nombres de archivo: una plantilla nueva no exige tocar código.
- [x] Fuentes empaquetadas con licencia OFL: **Bungee** (display) y **Sniglet
      ExtraBold** (letra). `Fonts::from_data` las carga desde la piel; nunca del
      sistema.
- [x] Rol A en la línea activa: degradado, contorno, sombra magenta, baseline y
      tamaño irregulares por palabra, rotación por glifo y trazo de pincel.
      Determinista, derivado del texto.
- [x] Rol B en las vecinas: plana, con contorno fino y sin rotación.
- [x] Logo oficial en la esquina y en el cierre; la etiqueta `LETRA` se ancla
      arriba de la región de letra y se apaga durante el cierre.
- [x] Textura de tiza, collage de papeles y borde pintado ajustados a las
      descripciones de E1–E4 de `estilo-chicha.md`.
- [x] Bug corregido: el verso anterior se duplicaba con el activo porque
      `previous_of` no retrocedía más allá de la anticipación de 150 ms.
- [x] Fondo opaco copiado con `Raster::copy_from` en vez de componerlo con alfa:
      el skin pasó de 35,5 a ~87–108 fps en la laptop de desarrollo.

**Verificado:** render de 30 s a 1080p30 con tres líneas (anterior, activa,
siguiente), hueco instrumental y cierre. La piel se carga desde el manifiesto,
las fuentes son las del paquete y el render es determinista. Hay pruebas del set
embebido, la carga desde T1, el fallback de T3, los PNG y el fotograma repetido.

**Legibilidad objetiva:** la línea activa usa 124 px de emé (11,5 % de la altura
del cuadro). En un televisor de 55" a 3 m, el bloque supera el 5 % de altura
recomendado para subtítulos; las vecinas son contexto secundario. La comprobación
visual final en un televisor queda como aceptación humana, no como código
pendiente.

> **Equipo de medición:** las cifras de fps son de la **laptop de desarrollo**
> (Lenovo 82YU, Ryzen 5 7520U, 13,8 GB), no de EQ-D01 ni EQ-C01. Ver
> [`bitacora.md`](bitacora.md). El presupuesto de 30 min para 45 min de rockola
> todavía debe validarse en las máquinas objetivo.

### Alcance reasignado

- **Título, artista y ficha:** su rotulación display necesita regiones y
  metadatos que el renderer todavía no recibe; va al **paso 5**.
- **Piel vertical:** el set es 16:9. T3 recibe su propio set en el **paso 7**;
  no se estira el horizontal.
- **Comparación con las cuatro capturas:** las imágenes de `referencias/` no
  están en disco. La piel se ajustó a sus descripciones; si se agregan las
  capturas, se revisa el estilo sin bloquear el paso 5.

**Riesgo materializado y resuelto:** la rotulación híbrida llegó con el logo
oficial para la marca fija y una fuente redonda para la letra. No hizo falta
reducir ambición ni trazar arte adicional.

## Paso 5 — Layout T1 (4–5 días) — ✅ **HECHO**

- Regiones: artwork, letra, ficha, barra con onda, wordmark.
- Onda generada desde los picos del audio; indicador de progreso + tiempos.
- Ficha tolerante a campos faltantes (reacomodo, nunca huecos).
- Parámetros: fondo quieto/deriva, nivel de ficha.

**Entregable:** un video 16:9 listo para subir.

## Paso 6 — Previsualización y proyecto (5–7 días) — ✅ **HECHO**

- Preview con el mismo `paint` a media resolución, siguiendo el cabezal.
- Pantalla de proyecto: audio, metadatos, elección de plantilla, parámetros.
- Autoguardado y recuperación.
- Exportación con barra de progreso y cancelación.

**Entregable:** el flujo completo en cinco acciones o menos.
**Verificación:** cronometrar el caso feliz de punta a punta. Si pasa de cinco acciones, se recorta.

## Paso 7 — T3 vertical y fragmento (3–4 días) — ✅ **HECHO**

- Regiones 9:16: imagen arriba, letra abajo, barra compacta.
- Selección de fragmento sobre la onda con previsualización vertical inmediata.
- Zonas seguras de Shorts respetadas.
- Opción de 60 fps.

**Entregable:** un short de 30–60 segundos listo para subir.

## Paso 8 — Cierre de fase (4-5 días)

- ✅ **Manejo de errores:** comprobación de FFmpeg al arrancar con aviso en la interfaz; sin letra, sin portada, sidecar corrupto y destino no escribible resueltos con mensajes legibles.
- ✅ **Documentación de uso:** `docs/uso.md`, con flujo, requisitos, tiempos y limitaciones.
- ✅ **Instalador para Windows (NSIS):** `Editor de Video Kumbia_0.1.0_x64-setup.exe`, 2,90 MB. El ejecutable de release arranca y responde.
- ⏳ **Probar en EQ-L01 y EQ-C01** — requiere acceso a esas máquinas.
- ⏳ **Verificación de presupuesto en EQ-C01** — ídem.

**Criterio de cierre de fase:** dos videos publicables (un tema y un short), renderizados en las tres máquinas, con el mismo resultado visual.

## Después de la fase 1

- **Fase 2:** rockola (R-A/B/C) + pasarela + arco + render múltiple para A/B.
- **Fase 3:** mix multicámara.
- **Fase 4:** detección automática de letra.

## Esfuerzo estimado

| Tramo | Días de trabajo enfocado |
|---|---|
| Pasos 0–3 (motor sin estilo) | 9–12 |
| Paso 2.5 (visor mínimo) | 1–2 |
| Paso 4 (piel chicha) | 5–8 |
| Pasos 5–8 (layout, UI, vertical, cierre) | 16–21 |
| **Total fase 1** | **31–43 días** |

Es una estimación de orden de magnitud, no un compromiso. La incógnita es el paso 4: el resto es ingeniería previsible; la piel es diseño y ahí el reloj no obedece.

## Lo que puede hacer fracasar esto

1. **El paso 0 sale mal y se ignora.** Sería el error más caro del proyecto.
2. **El paso 4 se come el calendario.** Mitigación: placeholders hasta el paso 6; el estilo no bloquea el flujo.
3. **Se agrega alcance a mitad de camino** (un efecto nuevo, la rockola "de paso", el mix "que es fácil"). La fase 1 son dos plantillas; todo lo demás espera.
