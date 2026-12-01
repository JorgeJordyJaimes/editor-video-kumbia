# Cierres de video

## `tiktok/`

Composición HyperFrames 1080×1920 que promociona el canal de YouTube al final de un Short de TikTok.

- Logotipo: `tiktok/assets/kumbia-logo.png`.
- Usuario: `@Kumbia_Sound`.
- Salida usada por la app: `tiktok-end.mp4` (6 s, 30 fps).

Para regenerar el video después de editar `tiktok/index.html`:

```powershell
cd assets/end-screen/tiktok
npx hyperframes render --format mp4 --quality delivery -o ../../../assets/end-screen/tiktok-end.mp4
```

El MP4 se embebe en `kumbia-render`; la app no necesita el proyecto de HyperFrames en tiempo de ejecución.

## Suscripción de YouTube

La animación original vive en `recursos canal/Animación Suscribirse.webm` y también se embebe en el motor. No se reemplaza por una animación genérica.
