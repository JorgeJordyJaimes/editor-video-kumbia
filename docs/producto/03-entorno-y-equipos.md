# 03 · Entorno y equipos

> Documento de entorno. Responde **dónde corre la app y en qué máquinas se mide**.
> Las cifras de velocidad viven en [41 · Rendimiento](../operacion/41-rendimiento.md); los requisitos normativos, en [11 · No funcionales](../especificacion/11-requerimientos-no-funcionales.md).

## Sistema soportado

| Cosa | Detalle |
|---|---|
| Sistema | **Windows 11 x64** (único objetivo; no macOS ni Linux) |
| FFmpeg | **Descargado por el instalador o la app** a `%LOCALAPPDATA%\Lyric Maker\bin`; si falta, la app ofrece instalarlo |
| Audio de entrada | MP3, FLAC, M4A o WAV |
| Letra | LRC en el tag estándar del audio (ver [12 · Contrato LRC](../especificacion/12-contrato-lrc.md)) |
| Salida | 1920×1080 (16:9) o 1080×1920 (9:16), H.264 + AAC de alta calidad (CRF 16, preset `medium`), 1080p fijo |

Sin FFmpeg se puede abrir y previsualizar, pero no exportar. La app lo descarga a los datos del usuario con un botón, verificando una versión fija por SHA-256.

## Para desarrollar

| Herramienta | Versión mínima |
|---|---|
| Rust | 1.80+ (target MSVC) |
| Node / npm | 20+ |
| Visual Studio Build Tools 2022 | para el linker `link.exe` |
| FFmpeg | descargado por la app o en el `PATH` |

- El puerto de desarrollo es **1430**, para convivir con **KumbiaTag**, que usa 1420.
- `npm run dev` (en la raíz) abre la app; `npm run vite` levanta solo el servidor; `npm run installer` genera el NSIS.
- El render siempre se mide con `--release`: en debug `resvg` y `tiny-skia` son ~100× más lentos y parece que el motor está roto.

Comandos de verificación antes de dar algo por terminado:

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Equipos objetivo

| | **EQ-D01** escritorio | **EQ-L01** laptop | **EQ-C01** colaborador (descartado) |
|---|---|---|---|
| CPU | Ryzen 5 5600X (6C/12T) | Ryzen 5 7520U (4C/8T, 15 W) | Ryzen 5 2600 (6C/12T Zen+) |
| GPU | RTX 3070 8 GB | Radeon 610M (2 CU) | RX 6500XT 4 GB |
| RAM | 32 GB DDR4 | 16 GB LPDDR5 (~13,8 GB útiles) | 12 GB DDR4 |
| Pantalla | 2560×1440 @ 100 % | 1920×1080 @ 125 % → **1536×864 lógicos** | — |
| SO | Windows 11 Pro x64 | Windows 11 Pro x64 | Windows (asumido) |
| Estado de medición | medido | medido | **descartado (2026-12-10)** |

**EQ-C01 se descartó como equipo objetivo el 2026-12-10 ([D-P18](../historial/50-decisiones-de-producto.md#d-p18))**: no se medirá ni define presupuestos. El techo de hardware vigente pasa a ser EQ-L01 (ver [41 · Rendimiento](../operacion/41-rendimiento.md)).

- **Biblioteca (DSK-01):** HDD externo 2,5" 5400 RPM por USB 3.0, 1 TB. Solo guarda originales; la lectura aleatoria de video no va ahí.
- **Equipo de desarrollo actual (EQ-LAP):** Lenovo 82YU, Ryzen 5 7520U, 13,8 GB útiles, Radeon 610M, SSD. Sus cifras son una **cota inferior**, no una validación de presupuestos (NFR-03 descartado, D-P18).

## Relacionado

- [11 · Requerimientos no funcionales](../especificacion/11-requerimientos-no-funcionales.md) — qué se exige a estas máquinas.
- [40 · Uso](../operacion/40-uso.md) — instalación y arranque.
- [41 · Rendimiento](../operacion/41-rendimiento.md) — qué se midió en cada una.
