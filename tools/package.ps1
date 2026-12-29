param([string]$MakeNsis)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    $version = (Get-Content package.json -Raw | ConvertFrom-Json).version
    $cargo = Get-Content desktop/Cargo.toml -Raw
    if ($cargo -notmatch ('(?m)^version = "' + [regex]::Escape($version) + '"\r?$')) { throw 'Package and Cargo versions must match' }
    cargo build --release --locked --manifest-path desktop/Cargo.toml
    if ($LASTEXITCODE) { throw 'Release build failed' }
    if (!$MakeNsis) {
        $command = Get-Command makensis.exe -ErrorAction SilentlyContinue
        if ($command) { $MakeNsis = $command.Source }
        else { $MakeNsis = Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe' }
    }
    if (!(Test-Path -LiteralPath $MakeNsis)) { throw 'Install NSIS or pass -MakeNsis with the path to makensis.exe' }
    $release = (Resolve-Path desktop/target/release).Path
    foreach ($file in 'murmur.exe', 'DirectML.dll', 'llama/llama-server.exe', 'eloq/python.exe', 'transcribe/transcribe-native-windows-x86_64-cpu-vulkan/transcribe.dll', 'kirinki/kirinki.dll') {
        if (!(Test-Path -LiteralPath (Join-Path $release $file))) { throw "Missing runtime: $file" }
    }
    $output = Join-Path $release 'bundle/nsis'
    New-Item -ItemType Directory -Force -Path $output | Out-Null
    & $MakeNsis "/DVERSION=$version" "/DRELEASE=$release" "/DOUTPUT=$output" tools/installer.nsi
    if ($LASTEXITCODE) { throw 'Installer build failed' }
    $installer = "$output\Murmur_${version}_x64-setup.exe"
    Add-Type -AssemblyName System.Drawing
    function Get-ExecutableIcon([string]$Path) {
        $icon = [Drawing.Icon]::ExtractAssociatedIcon($Path)
        $bitmap = $icon.ToBitmap()
        $stream = [IO.MemoryStream]::new()
        try {
            $bitmap.Save($stream, [Drawing.Imaging.ImageFormat]::Png)
            [Convert]::ToBase64String($stream.ToArray())
        } finally {
            $stream.Dispose()
            $bitmap.Dispose()
            $icon.Dispose()
        }
    }
    if ((Get-ExecutableIcon $installer) -cne (Get-ExecutableIcon "$release\murmur.exe")) {
        throw 'Installer icon does not match Murmur'
    }
    Write-Host "Installer: $installer"
} finally { Pop-Location }
