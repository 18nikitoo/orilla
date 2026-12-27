# Compila Orilla y arma dist\Orilla-Instalador-<versión>.exe.
# Usa NSIS y los complementos que electron-builder deja en su caché; para otros, dar $env:NSIS
# (carpeta con makensis.exe) y $env:NSIS_COMPLEMENTOS (con WinShell.dll y SpiderBanner.dll).
# Para pruebas: -Programa <exe ya compilado> -Prueba <carpeta donde se instala> -Salida <exe>.
param([string]$Programa, [string]$Prueba, [string]$Salida)
$ErrorActionPreference = 'Stop'
$raiz = Split-Path $PSScriptRoot
$cache = "$env:LOCALAPPDATA\electron-builder\Cache"
function Find-Archivo($nombre, $filtro) {
  Get-ChildItem $cache -Recurse -Filter $nombre -ErrorAction SilentlyContinue | Where-Object FullName -like $filtro | Select-Object -First 1 -ExpandProperty DirectoryName
}
$nsis = if ($env:NSIS) { $env:NSIS } else { Find-Archivo 'makensis.exe' '*\nsis-3*\Bin\*' }
$complementos = if ($env:NSIS_COMPLEMENTOS) { $env:NSIS_COMPLEMENTOS } else { Find-Archivo 'WinShell.dll' '*x86-unicode*' }
if (-not $nsis -or -not $complementos) { throw 'No encontré NSIS o sus complementos.' }

$version = [regex]::Match((Get-Content "$raiz\Cargo.toml" -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
if (-not $Programa) {
  Push-Location $raiz
  try { cargo build --release } finally { Pop-Location }
  if ($LASTEXITCODE) { throw 'No compiló.' }
  $destino = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$raiz\target" }
  $Programa = "$destino\release\orilla.exe"
}
if (-not $Salida) {
  New-Item -ItemType Directory -Force "$raiz\dist" | Out-Null
  $Salida = "$raiz\dist\Orilla-Instalador-$version.exe"
}
$opciones = @('/V2', "/X!addplugindir /x86-unicode `"$complementos`"", "/DVERSION=$version", "/DPROGRAMA=$(Resolve-Path $Programa)", "/DSALIDA=$Salida")
if ($Prueba) { $opciones += "/DPRUEBA=$Prueba" }
$env:NSISDIR = if ($nsis -like '*\Bin') { Split-Path $nsis } else { $nsis }
& "$nsis\makensis.exe" @opciones "$PSScriptRoot\orilla.nsi"
if ($LASTEXITCODE) { throw 'No se armó el instalador.' }
Get-Item $Salida | Select-Object Name, @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 2) } }, @{ n = 'SHA256'; e = { (Get-FileHash $_.FullName).Hash.ToLower() } } | Format-List
