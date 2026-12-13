$ErrorActionPreference = 'Stop'
$output = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
Push-Location (Join-Path $PSScriptRoot '..')
try {
    pnpm run tauri icon tools/app-icon.png -o $output
    if ($LASTEXITCODE -ne 0) { throw 'Tauri icon generation failed.' }

    foreach ($name in '32x32.png', '64x64.png', '128x128.png', '128x128@2x.png', 'icon.png', 'icon.ico') {
        Copy-Item (Join-Path $output $name) src-tauri/icons/
    }
    Copy-Item src-tauri/icons/32x32.png web/img/icon-32.png
    Copy-Item src-tauri/icons/128x128.png web/img/icon-128.png
} finally {
    Pop-Location
    if (Test-Path -LiteralPath $output) {
        Remove-Item -LiteralPath $output -Recurse -Force
    }
}
