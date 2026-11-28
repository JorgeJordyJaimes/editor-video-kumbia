# Aplicaciones

## `desktop/` — Editor de Video Kumbia (Tauri 2 + TypeScript)

**Estado: paso 2.5, la vista mínima.** Abre una canción, muestra lo que el motor entendió de su letra y exporta un clip. No edita metadatos, no gestiona plantillas: eso llega en el paso 6.

### Cómo se ejecuta

```powershell
npm run app:install   # solo la primera vez, desde la raíz
npm run dev           # abre la aplicación
```

`npm run dev` funciona desde la raíz **y** desde `apps/desktop`: en los dos lados abre la ventana. Si alguna vez necesitas solo el servidor de Vite, sin la ventana, es `npm run vite`.

La primera compilación de Rust tarda unos minutos; después arranca en segundos. Para generar un instalador:

```powershell
npm run installer     # desde la raíz
```

**Puerto de desarrollo: 1430.** KumbiaTag usa el 1420 por defecto, así que las dos aplicaciones pueden estar abiertas a la vez sin pelearse por el servidor de Vite. Si algún día cambia, hay que tocar dos sitios: `vite.config.ts` y `build.devUrl` en `tauri.conf.json`.

### Qué hace hoy

| Acción | Comando |
|---|---|
| Elegir un audio | diálogo nativo, MP3 / FLAC / M4A / WAV |
| Leer la letra | `load_audio` → tag → LRC parseado |
| Mostrar el resumen | título, artista, duración, BPM, estrofas, versos, sincronizados, última marca |
| Exportar un clip | `render_clip` → motor completo, 1080p30 |
| Abrir el resultado | abre el MP4 con el reproductor del sistema |

### Reparto de responsabilidades

| Capa | Responsabilidad | Prohibido |
|---|---|---|
| **TypeScript** | pantallas, formularios, estado de la vista | lógica de negocio, IO de archivos |
| **Rust (`src-tauri`)** | comandos, orquestación | dibujar la interfaz |
| **Crates** | dominio y render | conocer la UI |

La plantilla T1 viaja **dentro del binario** (`include_str!`): una ventana mínima no puede depender de que exista una carpeta `templates/` al lado del ejecutable. Cuando haya gestión de plantillas, se cargarán desde disco con respaldo embebido.

### Por qué Tauri

| | Tauri 2 | Electron |
|---|---|---|
| Runtime | WebView2 del sistema | Chromium empaquetado |
| Tamaño | ~10 MB | ~150 MB |
| Backend | Rust nativo | Node |
| Encaje con KumbiaTag | **el mismo stack** | otro más |
