# 01 · Qué es el Editor de Video Kumbia

> Documento de producto. Responde **qué es, para quién y qué no es**.
> El estado real de implementación vive en [04 · Fases y estado](04-fases-y-estado.md); los controles concretos, en [02 · Interfaz y flujo](02-interfaz-y-flujo.md).

## En una línea

Una aplicación de escritorio para Windows que convierte **una canción con su letra sincronizada** en un video terminado, con la identidad visual del canal **Kumbia Sound**, en pocos pasos y sin servicios en la nube.

## Qué es

- Un **renderizador de plantillas**. Entra un audio con su LRC —o con una letra manual creada en la app—, salen fotogramas y un MP4. El usuario elige canción, plantilla y unos pocos parámetros; el motor dibuja el resto.
- Un **motor determinista**. Mismo proyecto + misma versión = mismo video. Las fuentes viajan empaquetadas y no hay reloj, azar ni rutas absolutas en la composición.
- Una **herramienta personal**. Un usuario principal (el dueño del canal) y, ocasionalmente, un colaborador que arma videos desde cero en su máquina.
- Un programa **local**. Sin cuentas, sin telemetría, sin suscripciones y sin subir el audio a ninguna parte.

## Qué no es

- **No es un editor de video.** No hay timeline libre, ni tijeras, ni efectos por clip, ni capas manuales. La estructura la decide la plantilla.
- **No es un editor de letras completo.** Importa el LRC del tag y, si falta, permite escribir una letra manual con sus tiempos; **nunca inventa tiempos** ni reescribe el audio.
- **No es una app de catálogo.** No gestiona una biblioteca de miles de temas: trabaja de una canción a la vez.
- **No es multiplataforma ni 4K.** Solo Windows 11 x64, 1080p. Ver [03 · Entorno](03-entorno-y-equipos.md).
- **No escribe en los archivos de música.** El audio y sus etiquetas se leen; la letra manual vive en el sidecar. La escritura de tags existe como capacidad de la capa `kumbia-tags`, pero no está implementada ni expuesta. Ver [23 · Integridad](../arquitectura/23-integridad-y-errores.md).

## Usuario y salidas

| | |
|---|---|
| **Usuario** | Dueño del canal **Kumbia Sound**; cumbia y chicha, ~80 % del material digitalizado de vinilos. |
| **Salida 1** | Tema con letra, 16:9, 3–5 min, para YouTube. |
| **Salida 2** | Short / reel, 9:16, fragmento de 30–60 s, elegido a mano. |
| **Salida 3** | Rockola, 16:9, 30–45 min, 10–15 temas. **Fase 2, no implementada.** |
| **Salida 4** | Mix de DJ, 16:9, multicámara, sin letra. **Fase 3, no implementada.** |

El detalle de qué está hecho y qué no está en [04 · Fases y estado](04-fases-y-estado.md).

## Objetivos

1. Convertir **audio + letra sincronizada + plantilla** en un MP4 publicable en pocos pasos.
2. Que la identidad visual no dependa del criterio de quien edita: las plantillas son de solo lectura y la paleta no se negocia por video.
3. Soportar piezas largas (hasta 45 min) sin que el rendimiento sea el problema.
4. Reproducir el resultado de forma determinista, para que una comparación A/B signifique algo.

## Anti-objetivos

- Timeline multipista libre y herramientas de corte manual.
- Códecs de entrada exóticos: audio MP3/FLAC/M4A/WAV, imagen PNG/JPG, video H.264.
- 4K, macOS, Linux o proyectos portables entre máquinas.
- Depender de una GPU o de un encoder de fabricante.
- Escribir en el archivo de audio del usuario sin confirmación explícita.

## Principios de diseño

Estos principios explican casi todas las decisiones de [50 · Decisiones de producto](../historial/50-decisiones-de-producto.md):

1. **Una sola identidad visual: cartel chicha.** Lo que cambia entre videos es la densidad y el layout, no el estilo.
2. **Cada dato aparece una sola vez por cuadro.** Ni el título ni el artista se repiten en dos rincones.
3. **La letra es lo único brillante.** Ficha, índice y pasarela van atenuados y quietos.
4. **Diseñar para el contexto de uso:** 9:16 a 30 cm; 16:9 corto a 1 m; rockola a 3 m en televisor.
5. **Plantilla = valores fijos + pocos parámetros.** Si un parámetro no cambia la identidad, no se expone.
6. **La presentación no contamina el archivo.** El LRC dice qué se canta y cuándo; el render decide qué se dibuja en los silencios.

## El problema que resuelve

Las herramientas actuales no tienen letra sincronizada ni visual de audio, y están pensadas para piezas cortas. Un tema de tres minutos con letra y una portada de vinilo exige hoy pegar piezas de varias aplicaciones. Acá hay **un solo documento** (el proyecto) y **un solo motor** que lo dibuja, con la estética del canal ya resuelta.

## Relacionado

- [02 · Interfaz y flujo](02-interfaz-y-flujo.md) — cómo se ve ese flujo.
- [10 · Requerimientos funcionales](../especificacion/10-requerimientos-funcionales.md) — el detalle normativo.
- [30 · Estilo chicha](../identidad/30-estilo-chicha.md) — de qué identidad se habla.
- [50 · Decisiones de producto](../historial/50-decisiones-de-producto.md) — qué se descartó y por qué.
