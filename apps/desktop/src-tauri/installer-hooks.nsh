; Descarga FFmpeg al finalizar la instalación.
;
; Es best-effort: si falla la red, el proxy o el hash, la instalación termina
; igual y la app ofrece el mismo instalador desde su aviso de arranque.
!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Comprobando FFmpeg..."
  ; Reutiliza la descarga de la versión anterior tras el rename.
  ${IfNot} ${FileExists} "$LOCALAPPDATA\Lyric Maker\bin\ffmpeg.exe"
    ${If} ${FileExists} "$LOCALAPPDATA\Editor de Video Kumbia\bin\ffmpeg.exe"
      CreateDirectory "$LOCALAPPDATA\Lyric Maker\bin"
      CopyFiles /SILENT "$LOCALAPPDATA\Editor de Video Kumbia\bin\ffmpeg.exe" "$LOCALAPPDATA\Lyric Maker\bin\ffmpeg.exe"
      DetailPrint "FFmpeg reutilizado de la instalación anterior."
    ${EndIf}
  ${EndIf}

  ${IfNot} ${FileExists} "$LOCALAPPDATA\Lyric Maker\bin\ffmpeg.exe"
    ${If} ${FileExists} "$INSTDIR\install\install-ffmpeg.ps1"
      DetailPrint "Descargando FFmpeg (puede tardar varios minutos)..."
      nsExec::ExecToLog 'powershell.exe -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File "$INSTDIR\install\install-ffmpeg.ps1" -Destination "$LOCALAPPDATA\Lyric Maker\bin\ffmpeg.exe" -Url "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/autobuild-2026-12-09-12-43/ffmpeg-N-129746-g840e827cc0-win64-gpl.zip" -Sha256 "f1bfd24b6396e5a0ca00d2eb6740aee2d742a63dd10b7e96eb193be449bb2d78"'
      Pop $0
      ${If} $0 != 0
        DetailPrint "No se pudo descargar FFmpeg; la app ofrecerá reintentarlo."
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend
