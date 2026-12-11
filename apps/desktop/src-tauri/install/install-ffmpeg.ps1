param(
  [Parameter(Mandatory = $true)][string]$Destination,
  [Parameter(Mandatory = $true)][string]$Url,
  [Parameter(Mandatory = $true)][string]$Sha256
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

function Say([string]$Line) {
  [Console]::Out.WriteLine($Line)
  [Console]::Out.Flush()
}

Add-Type -AssemblyName System.Net.Http
Add-Type -AssemblyName System.IO.Compression.FileSystem

$destDir = Split-Path -Parent $Destination
New-Item -ItemType Directory -Force -Path $destDir | Out-Null
$work = Join-Path $env:TEMP ("kumbia-ffmpeg-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $work | Out-Null
$zip = Join-Path $work 'ffmpeg.zip'

try {
  Say 'PHASE Descargando FFmpeg'
  $client = New-Object System.Net.Http.HttpClient
  $client.Timeout = [TimeSpan]::FromMinutes(30)
  try {
    $response = $client.GetAsync($Url, [System.Net.Http.HttpCompletionOption]::ResponseHeadersRead).GetAwaiter().GetResult()
    $response.EnsureSuccessStatusCode() | Out-Null
    $total = $response.Content.Headers.ContentLength
    $stream = $response.Content.ReadAsStreamAsync().GetAwaiter().GetResult()
    $output = [System.IO.File]::Create($zip)
    try {
      $buffer = New-Object byte[] 1048576
      $done = 0
      $last = -1
      while (($read = $stream.Read($buffer, 0, $buffer.Length)) -gt 0) {
        $output.Write($buffer, 0, $read)
        $done += $read
        if ($total -and $total -gt 0) {
          $pct = [int][Math]::Floor(100 * $done / $total)
          if ($pct -ne $last) {
            Say "PROGRESS $pct"
            $last = $pct
          }
        }
      }
    }
    finally {
      $output.Dispose()
      $stream.Dispose()
      $response.Dispose()
    }
  }
  finally {
    $client.Dispose()
  }

  Say 'PHASE Verificando descarga'
  $actual = (Get-FileHash -Algorithm SHA256 -Path $zip).Hash.ToLowerInvariant()
  if ($actual -ne $Sha256.ToLowerInvariant()) {
    throw 'La descarga no coincide con la huella SHA-256 esperada.'
  }

  Say 'PHASE Extrayendo FFmpeg'
  $archive = [System.IO.Compression.ZipFile]::OpenRead($zip)
  try {
    $entry = $archive.Entries |
      Where-Object { $_.FullName -match '(^|/)bin/ffmpeg\.exe$' } |
      Select-Object -First 1
    if (-not $entry) {
      throw 'El paquete descargado no contiene ffmpeg.exe.'
    }
    [System.IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $Destination, $true)
  }
  finally {
    $archive.Dispose()
  }

  Say 'PHASE Comprobando FFmpeg'
  & $Destination -version *> $null
  if ($LASTEXITCODE -ne 0) {
    throw 'ffmpeg.exe se copió pero no pudo ejecutarse.'
  }

  Say 'PROGRESS 100'
  Say 'OK'
  exit 0
}
catch {
  Say "ERROR $($_.Exception.Message)"
  exit 1
}
finally {
  Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
