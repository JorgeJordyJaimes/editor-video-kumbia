# Aplicaciones

## `desktop/` — Tauri 2 (TypeScript + Rust)

Llega en el **paso 6** del plan. No se scaffoldea antes a propósito: una app a medio armar es ruido, y hasta que el motor no produzca un video no hay nada que mostrar en una ventana.

### Por qué Tauri y no Electron

| | Tauri 2 | Electron |
|---|---|---|
| Runtime | WebView2 del sistema | Chromium empaquetado |
| Tamaño | ~10 MB | ~150 MB |
| Backend | Rust nativo | Node |
| Encaje con KumbiaTag | **el mismo stack** | otro más |

Ya tienes WebView2 instalado en las tres máquinas y el backend de tags en Rust. Tauri no añade una plataforma: reutiliza la que ya funciona.

### Reparto de responsabilidades

| Capa | Responsabilidad | Prohibido |
|---|---|---|
| **TypeScript** | pantallas, formularios, previsualización, atajos | lógica de negocio, IO de archivos |
| **Rust (`src-tauri`)** | comandos, orquestación, estado | dibujar la interfaz |
| **Crates** | todo el dominio y el render | conocer la UI |

La UI **no** implementa reglas: pide, muestra y espera. Si una regla aparece dos veces —en TS y en Rust— está en el lugar equivocado.

### Previsualización

El mismo `kumbia-paint` a media resolución, dibujando solo el fotograma del cabezal. No hay un motor de preview y otro de export: hay uno con dos resoluciones. Esa es la garantía de "lo que ves es lo que exportas".
