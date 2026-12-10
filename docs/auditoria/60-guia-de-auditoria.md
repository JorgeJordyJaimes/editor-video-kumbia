# 60 · Guía de auditoría

> Documento para un auditor externo. Dice **qué revisar, en qué orden y cómo comprobarlo**. No repite la especificación: enlaza al documento dueño de cada tema.

## Antes de empezar

1. Lee [01 · Qué es](../producto/01-que-es.md) y [02 · Interfaz](../producto/02-interfaz-y-flujo.md) para saber qué debería hacer la app.
2. Lee [10](../especificacion/10-requerimientos-funcionales.md) y [11](../especificacion/11-requerimientos-no-funcionales.md) para saber qué se prometió.
3. Lee [05 · Deuda](../producto/05-deuda-tecnica.md): ahí está lo que **ya se sabe** flojo. No gastes el tiempo redescubriéndolo; verifica si sigue vigente y si falta algo.
4. Contrasta cada afirmación con el código. **Este árbol describe intención y estado declarado; no certifica.**

## Los ocho frentes, por impacto

### 1. Integridad de los archivos del usuario

**Preguntas**

- ¿La única escritura al audio está detrás de **Guardar en el audio…**, con confirmación y copia `.kumbia-bak`?
- ¿La escritura del sidecar es atómica? ¿Se respalda antes de pisar un archivo dañado?
- ¿La letra manual queda en el sidecar por defecto y el tag solo cambia cuando se ordena escribirlo?
- ¿El parcheo del LRC preserva bytes, incluidos BOM, multi-marca y espacios?

**Cómo comprobarlo**

```powershell
cargo test --workspace
cargo run -p kumbia-cli -- lyrics "fixtures/cancion.mp3"   # ida y vuelta
cargo run -p kumbia-cli -- check "ruta\a\un.lrc"           # LRC suelto
```

- Crea un `.lrc` temporal con BOM, una línea multi-marca y un corchete malformado; pásalo por `check`.
- Copia un audio y su sidecar a una carpeta temporal, corrompe el sidecar y ábrelo. No toques los originales.

**Dónde mirar:** [12](../especificacion/12-contrato-lrc.md), [13](../especificacion/13-modelo-de-datos.md), [23](../arquitectura/23-integridad-y-errores.md), `crates/kumbia-core/src/lrc.rs`, `apps/desktop/src-tauri/src/lib.rs`.

### 2. Determinismo

**Preguntas**

- ¿Hay fuentes del sistema, azar, reloj o rutas absolutas que cambien el resultado?
- ¿Dos renders del mismo proyecto producen los mismos fotogramas?
- ¿La CLI y la ventana producen el mismo video?

**Cómo comprobarlo**

```powershell
cargo run --release -p kumbia-cli -- render "fixtures/cancion.mp3" --from 30 --seconds 10 --out out/a.mp4
cargo run --release -p kumbia-cli -- render "fixtures/cancion.mp3" --from 30 --seconds 10 --out out/b.mp4
ffmpeg -v error -i out/a.mp4 -f framemd5 out/a.md5
ffmpeg -v error -i out/b.mp4 -f framemd5 out/b.md5
Compare-Object (Get-Content out/a.md5) (Get-Content out/b.md5)
```

- Compara **fotogramas decodificados**, no el hash del contenedor: el MP4 puede llevar metadatos de tiempo.
- Elige una fuente empaquetada y repite con `system:`. La segunda es una excepción conocida ([D-P17](../historial/50-decisiones-de-producto.md#d-p17)).
- Repite el render por la ventana con el mismo sidecar y compara.

**Dónde mirar:** [21](../arquitectura/21-motor-de-render.md), [22](../arquitectura/22-previsualizacion.md), `fonts.rs`, `renderer.rs`.

### 3. Corrección temporal

**Preguntas**

- ¿La línea activa coincide con KumbiaTag en todo el tema, sin desfase acumulado?
- ¿La duración estimada del verso respeta el texto y el siguiente verso?
- ¿La nota entra solo en huecos reales y nunca en la intro? ¿El cierre empieza a los 8 s del final?

**Cómo comprobarlo**

- Reproduce un tema junto al karaoke de KumbiaTag y compara en varios puntos (inicio, coro, final).
- Usa `kumbia preview --t <seg>` para fotogramas dudosos.
- Revisa los tests de `timeline.rs`: hueco largo, hueco corto, frase larga, intro, cierre.

**Dónde mirar:** [21 · Estados](../arquitectura/21-motor-de-render.md), `crates/kumbia-core/src/timeline.rs`, [D-T07](../historial/51-decisiones-tecnicas.md#d-t07).

### 4. Layout y plantillas

**Preguntas**

- ¿Alguna región se sale del cuadro? ¿El logo tapa ficha, letra, título o barra?
- ¿La letra toca el borde de la pizarra? ¿El stack se desborda sobre el logo?
- ¿Los datos aparecen una sola vez? ¿La ficha omite campos ausentes sin dejar huecos?
- ¿Las verticales respetan la zona segura de Shorts?
- ¿El barrido de dos renglones completa el superior antes de empezar el inferior?
- ¿El logo manual se guarda y aparece movido en el preview, aunque salga de la zona segura?
- ¿Subir el tamaño o el grosor de la letra invade la foto o la ficha? ¿Los bloques sobrantes se omiten con aviso?
- ¿El fondo manual cambia con los dos colores, la dirección y la intensidad, y el automático sigue a la foto?
- ¿El encuadre del 16:9 y el del 9:16 se mueven por separado?
- ¿La variación editorial cambia fondo, apoyo y acento sin mover la composición? ¿El preset sigue intacto tras editar un color?
- ¿Artista y disco se ocultan sin dejar marcos vacíos? ¿La insignia se reemplaza y vuelve a la portada del audio?
- ¿La vertical editorial deja la barra por encima del 15 % inferior y el 10 % derecho?
- ¿La portada elegida reemplaza a la del audio y el encuadre vertical desplaza la imagen?
- ¿Las tres plantillas Gradiente comparten foto, letra y metadatos y solo cambia la composición?
- ¿El fondo automático cambia con una foto de otro color y el preset manual lo corrige?

**Cómo comprobarlo**

```powershell
cargo test --workspace          # incluye la validación de las 14
cargo run -p kumbia-cli -- preview "fixtures/cancion.mp3" --t 42 --template "templates/T3_PIZARRA/manifest.json" --out out/p.png
$env:KUMBIA_DEBUG=1
cargo run -p kumbia-cli -- preview "fixtures/cancion.mp3" --t 42 --template "templates/T2/manifest.json" --out out/t2.png
```

- Mira los PNG, no solo el resultado de los tests.
- Prueba una línea larga (más de 40 caracteres) para ver el corte en dos renglones y el aviso si no cabe.

**Dónde mirar:** [14](../especificacion/14-contrato-de-plantilla.md), [31](../identidad/31-catalogo-de-plantillas.md), [D-T10](../historial/51-decisiones-tecnicas.md#d-t10), [D-T12](../historial/51-decisiones-tecnicas.md#d-t12).

### 5. Errores no controlados

**Preguntas**

- ¿Qué pasa con un sidecar corrupto, un `schema` futuro, un `fps` imposible?
- ¿Y con un destino no escribible, un nombre que empieza por `-`, un rango que pide más audio del disponible?
- ¿La cancelación borra el archivo a medias? ¿FFmpeg colgado bloquea para siempre?

**Cómo comprobarlo**

- Copia un audio y su sidecar a una carpeta temporal; edita el `fps` a `4000000000`; ábrelo y exporta.
- Exporta a una carpeta de solo lectura y a un nombre `-clip.mp4`.
- Pide `--from` cerca del final con `--seconds 60` y verifica con `ffprobe` que el MP4 es válido y más corto.
- Cancela a mitad y comprueba que no queda un `.mp4` a medias.

**Dónde mirar:** [23](../arquitectura/23-integridad-y-errores.md), `pipeline.rs`, `lib.rs`, [D-T04](../historial/51-decisiones-tecnicas.md#d-t04), [D-T05](../historial/51-decisiones-tecnicas.md#d-t05).

### 6. Seguridad y superficie

**Preguntas**

- ¿La app abre más de lo necesario? (`opener:default` sin acotar, `withGlobalTauri`, scope de assets amplio).
- ¿Los comandos Tauri validan lo que reciben?
- ¿La app hace red, telemetría o actualizaciones automáticas? (No.)

**Cómo comprobarlo**

- Revisa `apps/desktop/src-tauri/capabilities/default.json` y `tauri.conf.json`.
- Busca `invoke(` en `main.ts` y verifica que cada comando tenga validación en el borde.
- Para una app local de un solo usuario, el riesgo es acotado; el informe debe decir si el scope es aceptable o no.

**Dónde mirar:** [05 §14](../producto/05-deuda-tecnica.md), `lib.rs`, `capabilities/default.json`.

### 7. Accesibilidad y UX de escritorio

**Preguntas**

- ¿Se puede usar con teclado? ¿El foco vuelve al cerrar el diálogo?
- ¿Los controles tienen nombre accesible? ¿El contraste alcanza?
- ¿Al maximizar se recorta la imagen? ¿La ventana es usable a 1536×864?

**Cómo comprobarlo**

- Recorre la app solo con Tab y espacio; usa el reproductor, «Ajustar logo» y los deslizadores de portada.
- Inspecciona `aria-label` en los deslizadores y el botón de play.
- Maximiza, achica y vuelve a maximizar.

**Dónde mirar:** [02](../producto/02-interfaz-y-flujo.md), [22](../arquitectura/22-previsualizacion.md), `index.html`, `styles.css`.

### 8. Escalabilidad del modelo

**Preguntas**

- ¿El manifiesto soporta rockola y mix sin romper contratos?
- ¿La falta de caché y de paralelismo aguanta 45 min?
- ¿El modelo de proyecto guarda lo necesario para 15 canciones?

**Cómo comprobarlo**

- Lee [34 · Rockola](../identidad/34-rockola.md) y contrasta con `Template`, `PieceKind` y `RenderPlan`.
- Multiplica las mediciones de [41](../operacion/41-rendimiento.md) por 81.000 fotogramas; identifica qué falta (caché, portadas, índice).
- Pregunta qué se rompe primero: memoria, tiempo o modelo de datos.

**Dónde mirar:** [20](../arquitectura/20-repositorio.md), [34](../identidad/34-rockola.md), [11 · NFR-03](../especificacion/11-requerimientos-no-funcionales.md).

## Evidencia que debería existir

| Afirmación | Evidencia |
|---|---|
| El LRC no pierde bytes | tests de ida y vuelta + `kumbia check` |
| El audio no se toca por defecto | revisar que solo `write_audio_tags` escriba y que respalde antes |
| Los fines por línea se conservan | sidecar v3 + comentario `KUMBIA_EDITOR:` |
| El render es determinista | `framemd5` de dos renders |
| La geometría se cumple | test del catálogo + PNG reales |
| El render rinde en los equipos vigentes | [41](../operacion/41-rendimiento.md) en EQ-D01/EQ-LAP (EQ-C01 y NFR-03 descartados el 2026-12-10, D-P18) |
| La app no escribe tags por defecto | revisar que solo `write_audio_tags` escriba, con confirmación y respaldo |

## Lo que el auditor no debería asumir

- Que las cifras de la laptop son las del escritorio.
- Que «hay un test» significa que el caso real está cubierto.
- Que la documentación y el código coinciden: la sección [05](../producto/05-deuda-tecnica.md) existe justamente porque no siempre coinciden.
- Que la app está cerrada para la fase 2: la rockola y el mix son diseño, no código.

## Relacionado

- [AUDITORIA.md](../../AUDITORIA.md) — puerta de entrada.
- [05 · Deuda](../producto/05-deuda-tecnica.md) — lo conocido.
- [11 · No funcionales](../especificacion/11-requerimientos-no-funcionales.md) — qué se exige.
- [23 · Integridad](../arquitectura/23-integridad-y-errores.md) — qué se garantiza.
