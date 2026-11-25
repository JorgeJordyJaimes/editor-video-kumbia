# Convenciones de trabajo

Este archivo lo leen los agentes que trabajan en el repositorio. Si algo acá contradice una instrucción puntual del usuario, gana el usuario.

## Frases del usuario

| Frase | Significado |
|---|---|
| **"actualiza el proyecto"** | Traer los cambios que el usuario hizo desde **otra máquina**: `git fetch` y luego integrar `origin/main`. **No** significa actualizar dependencias. |
| "actualiza las dependencias" | `cargo update` y verificar que todo siga compilando y en verde. |

## Reglas del proyecto

1. **Nunca escribir en los archivos de audio del usuario sin confirmación explícita.** El módulo `kumbia-tags` es el único autorizado, y debe respaldar antes de escribir.
2. **Las decisiones de presentación no contaminan el archivo.** El LRC dice qué se canta y cuándo; el render decide qué se dibuja en los silencios. Nunca insertar `♪` en la letra.
3. **Cada dato aparece una sola vez por cuadro.**
4. **Renderizar siempre con `--release`.** En debug, `resvg` y `tiny-skia` son cien veces más lentos y parece que el motor está roto.
5. **`fixtures/` no se versiona.** Son medios del usuario.

## Comandos

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all

cargo run -p kumbia-cli -- lyrics "fixtures/cancion.mp3"
cargo run --release -p kumbia-cli -- render "fixtures/cancion.mp3" --from 26 --seconds 8
```

## Idioma

- Documentación, comentarios y mensajes al usuario: **español**.
- Identificadores de código: **inglés**.

## Antes de dar algo por terminado

- `cargo fmt --all --check`, `clippy -D warnings` y `cargo test --workspace` en verde.
- Si tocaste el render, mirá un fotograma real, no solo el resultado de las pruebas.
