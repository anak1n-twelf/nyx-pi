<#
.SYNOPSIS
  Build the Nyx-Pi web manager: Rune (Rust) -> WebAssembly, assembled into .\dist.

.DESCRIPTION
  1. cargo build --release --lib --target wasm32-unknown-unknown
  2. wasm-bindgen --target web (CLI 0.2.129) -> app.js, app_bg.wasm, snippets\
  3. copies the static page (static\index.html, app.css, main.js) and fonts\ into dist\
  4. writes a .gz next to each file larger than 2 KB
  5. prints the size of every file in dist\

.PARAMETER Offline
  Pass --offline to cargo (uses the local cargo cache; no network).

.EXAMPLE
  .\build.ps1

.NOTES
  Uses $env:CARGO_TARGET_DIR when set, otherwise .\target.
  Needs: rustup toolchain from rust-toolchain.toml (with the wasm32-unknown-unknown target),
  and wasm-bindgen 0.2.129 on PATH (cargo install wasm-bindgen-cli --version 0.2.129 --locked).
#>
[CmdletBinding()]
param(
    [switch]$Offline
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$dist = Join-Path $root 'dist'
$stage = Join-Path $root 'dist-bindgen'
$wasmSrc = Join-Path $targetDir 'wasm32-unknown-unknown\release\nyx_web.wasm'

function Invoke-Checked {
    param([string]$Label, [scriptblock]$Body)
    & $Body
    if ($LASTEXITCODE -ne 0) { throw "$Label failed (exit $LASTEXITCODE)" }
}

Write-Host '==> cargo build --release --lib --target wasm32-unknown-unknown'
$cargoArgs = @('build', '--release', '--lib', '--target', 'wasm32-unknown-unknown')
if ($Offline) { $cargoArgs += '--offline' }
Invoke-Checked 'cargo build' { cargo @cargoArgs }
if (-not (Test-Path $wasmSrc)) { throw "Missing build output: $wasmSrc" }

$bindgenVersion = (& wasm-bindgen --version)
if ($LASTEXITCODE -ne 0 -or $bindgenVersion -notmatch '0\.2\.129') {
    throw "wasm-bindgen 0.2.129 is required on PATH (found: $bindgenVersion). Install: cargo install wasm-bindgen-cli --version 0.2.129 --locked"
}

Write-Host '==> wasm-bindgen --target web'
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Path $stage | Out-Null
Invoke-Checked 'wasm-bindgen' { wasm-bindgen --target web --no-typescript --out-dir $stage --out-name app $wasmSrc }

Write-Host '==> assemble dist\'
if (Test-Path $dist) { Remove-Item $dist -Recurse -Force }
New-Item -ItemType Directory -Path $dist | Out-Null
New-Item -ItemType Directory -Path (Join-Path $dist 'fonts') | Out-Null

Copy-Item (Join-Path $stage 'app.js') $dist
Copy-Item (Join-Path $stage 'app_bg.wasm') $dist
if (Test-Path (Join-Path $stage 'snippets')) {
    Copy-Item (Join-Path $stage 'snippets') (Join-Path $dist 'snippets') -Recurse
}
foreach ($name in @('index.html', 'app.css', 'main.js')) {
    Copy-Item (Join-Path $root "static\$name") $dist
}
foreach ($font in @('OpenMono-Regular.ttf', 'OpenMono-Bold.ttf', 'OpenMono-Italic.ttf', 'OpenMono-Icons.ttf', 'OpenMono-OFL.txt', 'OpenMono-Icons-NOTICES.md')) {
    Copy-Item (Join-Path $root "fonts\$font") (Join-Path $dist 'fonts')
}
Remove-Item $stage -Recurse -Force

Write-Host '==> gzip large files'
Add-Type -AssemblyName System.IO.Compression
$files = Get-ChildItem $dist -Recurse -File
foreach ($f in $files) {
    if ($f.Length -le 2048) { continue }
    $out = "$($f.FullName).gz"
    $in = [System.IO.File]::OpenRead($f.FullName)
    try {
        $gz = [System.IO.File]::Create($out)
        try {
            $z = New-Object System.IO.Compression.GZipStream($gz, [System.IO.Compression.CompressionLevel]::Optimal)
            try { $in.CopyTo($z) } finally { $z.Dispose() }
        } finally { $gz.Dispose() }
    } finally { $in.Dispose() }
}

Write-Host '==> dist sizes'
$total = 0
$totalGz = 0
Get-ChildItem $dist -Recurse -File | Sort-Object FullName | ForEach-Object {
    $rel = $_.FullName.Substring($dist.Length + 1).Replace('\', '/')
    if ($_.Extension -ne '.gz') {
        $total += $_.Length
        $gzPath = "$($_.FullName).gz"
        $gzLen = if (Test-Path $gzPath) { (Get-Item $gzPath).Length } else { 0 }
        if ($gzLen -gt 0) { $totalGz += $gzLen } else { $totalGz += $_.Length }
        $gzText = if ($gzLen -gt 0) { '{0,10:N0}' -f $gzLen } else { '         -' }
        Write-Host ('{0,12:N0} raw {1} gz  {2}' -f $_.Length, $gzText, $rel)
    }
}
Write-Host ('Total: {0:N0} bytes raw, {1:N0} bytes gzipped' -f $total, $totalGz)
Write-Host "Done: $dist"
