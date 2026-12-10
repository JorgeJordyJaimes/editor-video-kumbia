# 50 · Decisiones de producto

> Documento de decisiones. Registra **qué se eligió, por qué y dónde se hace cumplir**. Las decisiones técnicas —bugs y correcciones— están en [51](51-decisiones-tecnicas.md).
> Cada decisión tiene un ancla `#d-pNN` para poder citarla desde el resto de la documentación.

## Índice

| ID | Decisión |
|---|---|
| [D-P01](#d-p01) | Identidad fija: la paleta no se deriva de la portada |
| [D-P02](#d-p02) | Sin banner; cada dato, una vez |
| [D-P03](#d-p03) | T3 es player vertical, no cartel |
| [D-P04](#d-p04) | La letra vive en su panel |
| [D-P05](#d-p05) | Sin deriva de fondo: el movimiento debe *performar* |
| [D-P06](#d-p06) | La ficha tolera datos faltantes |
| [D-P07](#d-p07) | El logo se mueve a mano, global por plantilla |
| [D-P08](#d-p08) | Sin controles dibujados ni mockup de teléfono |
| [D-P09](#d-p09) | La nota solo en huecos reales; nunca en la intro |
| [D-P10](#d-p10) | `[offset:]` se reconoce pero no se aplica |
| [D-P11](#d-p11) | `checksum` reservado para la fase 2 |
| [D-P12](#d-p12) | Sin paralelismo en el render |
| [D-P13](#d-p13) | Fase 1 = dos familias; lo demás espera |
| [D-P14](#d-p14) | El fragmento se elige a mano |
| [D-P15](#d-p15) | La app no escribe en el audio sin confirmación |
| [D-P16](#d-p16) | Rockola en «modo TV», sin espectro |
| [D-P17](#d-p17) | Fuentes empaquetadas; `system:` es una excepción |

---

<a id="d-p01"></a>
## D-P01 · Identidad fija: la paleta no se deriva de la portada

**Decisión:** la paleta sale de la plantilla, no del color dominante del artwork. La extracción de color queda fuera del alcance; sobrevive, como mucho, la mancha de color opcional en shorts.

**Por qué:** la identidad del canal no puede cambiar según la portada de turno. Además, derivar color obliga a analizar la imagen, abre variabilidad y hace que dos canciones no se parezcan. Una paleta fija y seis variantes curadas dan cohesión sin perder variedad.

**Dónde se cumple:** [30 · Estilo](../identidad/30-estilo-chicha.md), `PALETTES` en el renderer, [10 · Fuera de alcance](../especificacion/10-requerimientos-funcionales.md#fuera-de-alcance-decidido).

---

<a id="d-p02"></a>
## D-P02 · Sin banner; cada dato, una vez

**Decisión:** no hay banner permanente en ningún tipo de pieza. Tampoco se exportan SRT/ASS ni se dibujan controles de transporte: son mentiras de interfaz.

**Por qué:** el índice o el panel ya dicen qué suena; un banner repetiría información. La regla «cada dato aparece una sola vez por cuadro» es la que mantiene la pantalla legible a 3 m.

**Dónde se cumple:** [01 §Principios](../producto/01-que-es.md), [34 · Rockola](../identidad/34-rockola.md), [10 · Fuera de alcance](../especificacion/10-requerimientos-funcionales.md#fuera-de-alcance-decidido).

---

<a id="d-p03"></a>
## D-P03 · T3 es player vertical, no cartel

**Decisión:** el short es una tercera familia —player vertical— y no una adaptación del cartel T2. La estructura sale de las referencias S1–S3.

**Por qué:** las referencias muestran que el reproductor vertical funciona y es lo que el usuario prefiere. Un cartel vertical habría sido una apuesta propia contra la evidencia.

**Dónde se cumple:** [33 · Referencias 9:16](../identidad/33-referencias-9x16.md), [31 · Catálogo](../identidad/31-catalogo-de-plantillas.md).

---

<a id="d-p04"></a>
## D-P04 · La letra vive en su panel

**Decisión:** la letra nunca se superpone al artwork ni cruza el límite de su panel. La transgresión de R3 se descarta.

**Por qué:** la letra es lo único que el espectador tiene que leer; si compite con una imagen de alto contraste, pierde. El panel le da fondo estable y contraste.

**Dónde se cumple:** regiones de [14](../especificacion/14-contrato-de-plantilla.md), validación de solapes, [32 · R3](../identidad/32-referencias-16x9.md).

---

<a id="d-p05"></a>
## D-P05 · Sin deriva de fondo: el movimiento debe *performar*

**Decisión:** el fondo no se mueve. El parámetro `background: drift` desapareció. El cuadro no está muerto: la letra late, la nota respira y la onda avanza.

**Por qué:** mover la pizarra revela el borde del collage, obliga a recomponer el fondo por fotograma y contradice la regla de que el movimiento debe cumplir una función, no decorar. Además ahorra el costo de recomponer.

**Dónde se cumple:** [21 · Motor](../arquitectura/21-motor-de-render.md), `background` ausente del manifiesto.

---

<a id="d-p06"></a>
## D-P06 · La ficha tolera datos faltantes

**Decisión:** el campo ausente se omite y el layout se reacomoda. Nunca se dibuja «Año: —» ni una fila vacía.

**Por qué:** los tags de vinilos digitalizados vienen incompletos; una ficha con huecos se ve rota. Omitir es más honesto y más limpio.

**Dónde se cumple:** RF-17 en [10](../especificacion/10-requerimientos-funcionales.md), composición de la ficha en `kumbia-render`.

---

<a id="d-p07"></a>
## D-P07 · El logo se ajusta a mano por canción y formato

**Decisión:** además de la posición del manifiesto, el usuario puede arrastrar y redimensionar el logo. El ajuste vive en el proyecto, por canción y formato, igual que el tamaño y la posición del resto de la composición. `plantillas.json` queda solo como compatibilidad para proyectos viejos.

**Por qué:** cada plantilla tiene su borde a una altura distinta y el disco del logo es casi del mismo negro que la pizarra; a ojo no se acierta. Al principio el ajuste era global por plantilla para no repetirlo, pero convivía con sliders por canción y producía dos videos distintos según la puerta. La decisión vigente es [D-T71](51-decisiones-tecnicas.md#d-t71).

**Dónde se cumple:** [13 · Modelo de datos](../especificacion/13-modelo-de-datos.md), `kumbia_render::overrides` (solo lectura legado).

---

<a id="d-p08"></a>
## D-P08 · Sin controles dibujados ni mockup de teléfono

**Decisión:** no se dibujan play, skip, shuffle, corazón ni marcos de teléfono. La composición se conserva; el mockup, no.

**Por qué:** en un video no son funcionales, ocupan zona segura y envejecen rápido. Un control falso es una mentira que ocupa el 10 % del cuadro.

**Dónde se cumple:** [33 · Descartado](../identidad/33-referencias-9x16.md), [32 · R1/R2](../identidad/32-referencias-16x9.md).

---

<a id="d-p09"></a>
## D-P09 · La nota solo en huecos reales; nunca en la intro

**Decisión:** la nota instrumental entra cuando el hueco **real** supera `max(8 s, 2,5 × mediana)`; no entra antes del primer verso; en la cola hay nota hasta los últimos 8 s y después va el cierre.

**Por qué:** medir entre inicios hacía parpadear la nota en frases largas. La intro es de la ficha y la portada: una nota ahí compite con la apertura. Ambas reglas están fijadas por prueba.

**Dónde se cumple:** [21 · Estados](../arquitectura/21-motor-de-render.md), `timeline.rs`, [D-T07](51-decisiones-tecnicas.md#d-t07).

---

<a id="d-p10"></a>
## D-P10 · `[offset:]` se reconoce pero no se aplica

**Decisión:** el encabezado `[offset:]` se descarta del modelo (no se canta), pero **no desplaza** los tiempos.

**Por qué:** las convenciones de signo varían entre herramientas. Aplicarlo sin la referencia de KumbiaTag rompería la regla «misma activación en ambas apps» (RF-10). Si aparece, el LRC viene de afuera y hay que re-sincronizarlo.

**Dónde se cumple:** [12 · Contrato LRC](../especificacion/12-contrato-lrc.md), `lrc.rs`.

---

<a id="d-p11"></a>
## D-P11 · `checksum` reservado para la fase 2

**Decisión:** el campo `checksum` existe en el manifiesto pero queda vacío mientras las plantillas viajen compiladas en el binario.

**Por qué:** el binario ya es la fuente de integridad; un checksum declarado a mano no protege nada. Cobra sentido cuando las plantillas se compartan como carpeta (NFR-16, fase 2).

**Dónde se cumple:** [14 · Manifiesto](../especificacion/14-contrato-de-plantilla.md).

---

<a id="d-p12"></a>
## D-P12 · Sin paralelismo en el render

**Decisión:** el render es de un solo hilo. No se implementó el anillo de buffers del diseño original.

**Por qué:** medido, un hilo rinde por encima del presupuesto (87 fps en el paso 3; 111–140 fps con piel). Paralelizar sería complejidad sin problema que resolver. Si una medición futura lo exige, se añade.

**Dónde se cumple:** [21 · Tubería](../arquitectura/21-motor-de-render.md), [41 · Rendimiento](../operacion/41-rendimiento.md).

---

<a id="d-p13"></a>
## D-P13 · Fase 1 = dos familias; lo demás espera

**Decisión:** la fase 1 construye tema 16:9 y short 9:16. Rockola, mix, detección automática y 4K esperan.

**Por qué:** agregar alcance a mitad de camino es la forma más segura de no cerrar nada. Las fases 2–4 están diseñadas para no reescribir `core`.

**Dónde se cumple:** [04 · Fases](../producto/04-fases-y-estado.md), [20 · Escalado](../arquitectura/20-repositorio.md).

---

<a id="d-p14"></a>
## D-P14 · El fragmento se elige a mano

**Decisión:** no hay detección automática del «coro pegajoso». El usuario marca entrada y salida.

**Por qué:** la parte pegajosa es conocimiento del género, no una propiedad acústica. Automatizarlo fallaría justo en el material de vinilo, que es el 80 % del catálogo.

**Dónde se cumple:** [02 · Flujo](../producto/02-interfaz-y-flujo.md), [33 · Dudas resueltas](../identidad/33-referencias-9x16.md).

---

<a id="d-p15"></a>
## D-P15 · La app no escribe en el audio sin confirmación

**Decisión original (fase 1):** la interfaz solo lee el audio y sus tags. El escritor de `kumbia-tags` no está implementado. El LRC se edita en KumbiaTag.

**Por qué:** el audio original es irrecuperable si se corrompe. Añadir escritura de tags sin necesidad sería el peor riesgo posible.

**Actualización 2026-11-29 (RF-44/RF-46):** se agregó una **letra manual** para audios sin tag. Vive en el sidecar por defecto y solo se escribe en el audio desde **Guardar en el audio…**, con confirmación y copia `.kumbia-bak`. La regla ya no es «no escribir», sino **«no escribir sin una orden explícita y sin respaldo»**.

**Dónde se cumple:** [23 · Integridad](../arquitectura/23-integridad-y-errores.md), [12 · Letra manual](../especificacion/12-contrato-lrc.md#letra-manual-para-audios-sin-tag).

---

<a id="d-p16"></a>
## D-P16 · Rockola en «modo TV», sin espectro

**Decisión:** la rockola usa el mismo sistema chicha con menos densidad y más escala; el espectro de barras queda fuera.

**Por qué:** a 3 m el espectro es ruido y compite con la letra o el visual principal. La lectura manda sobre el adorno.

**Dónde se cumple:** [34 · Rockola](../identidad/34-rockola.md), RF-31 en [10](../especificacion/10-requerimientos-funcionales.md).

---

<a id="d-p17"></a>
## D-P17 · Fuentes empaquetadas; `system:` es una excepción

**Decisión:** el motor usa fuentes empaquetadas por defecto. El selector permite familias de Windows con `system:`, pero eso se documenta como excepción al determinismo.

**Por qué:** NFR-08 exige que dos máquinas produzcan el mismo video. Una fuente del sistema puede faltar o tener otra versión. Se conserva la opción por flexibilidad, con el costo explícito.

**Dónde se cumple:** [30 · Tipografía](../identidad/30-estilo-chicha.md), [05 §7](../producto/05-deuda-tecnica.md).

---

<a id="d-p18"></a>
## D-P18 · EQ-C01 y NFR-03 se descartan como objetivo y criterio de aceptación

**Decisión:** EQ-C01 (Ryzen 5 2600, 12 GB) deja de ser equipo objetivo y NFR-03 deja de ser un requisito vigente. No se medirá ese equipo ni se persigue cerrar NFR-03; las cifras de rendimiento vigentes son las de EQ-D01/EQ-LAP en [41 · Rendimiento](../operacion/41-rendimiento.md).

**Por qué:** el propietario descarta por completo ese equipo como destino. Mantenerlo como «techo de hardware» pendiente condicionaba presupuestos y aceptación a una máquina que nunca será objetivo real; es preferible cerrar la partida que arrastrarla como deuda permanente.

**Dónde se refleja:** [11 · NFR-03/NFR-14 marcados como descartados](../especificacion/11-requerimientos-no-funcionales.md), [03 · Entorno y equipos sin techo en EQ-C01](../producto/03-entorno-y-equipos.md), [04 · Aceptación sin EQ-C01](../producto/04-fases-y-estado.md) y [41 · Rendimiento sin presupuesto normativo](../operacion/41-rendimiento.md).

---

## Relacionado

- [51 · Decisiones técnicas](51-decisiones-tecnicas.md) — bugs y correcciones.
- [52 · Cronología](52-cronologia.md) — cuándo se decidió cada cosa.
- [10 · Requerimientos](../especificacion/10-requerimientos-funcionales.md) — el contrato que estas decisiones explican.
