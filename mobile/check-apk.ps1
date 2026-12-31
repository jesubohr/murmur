param([Parameter(Mandatory)][string]$Apk)
$ErrorActionPreference = "Stop"
$tools = "$env:ANDROID_HOME/build-tools/37.0.0"
& "$tools/apksigner.bat" verify --print-certs $Apk
if ($LASTEXITCODE) { throw "Invalid signature" }
& "$tools/zipalign.exe" -c -P 16 4 $Apk
if ($LASTEXITCODE) { throw "Invalid ZIP alignment" }
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::OpenRead((Resolve-Path $Apk))
$temp = [IO.Path]::GetTempFileName()
try {
    $libs = @($zip.Entries | Where-Object FullName -like 'lib/arm64-v8a/*.so')
    if ($libs.Name -notcontains 'libmurmur_asr.so') { throw "Missing ARM64 speech engine" }
    foreach ($lib in $libs) {
        [IO.Compression.ZipFileExtensions]::ExtractToFile($lib, $temp, $true)
        $headers = & "$env:ANDROID_HOME/ndk/27.1.12297006/toolchains/llvm/prebuilt/windows-x86_64/bin/llvm-readelf.exe" -lW $temp
        $segments = $headers -match '^\s*LOAD\s'
        if ($LASTEXITCODE -or !$segments) { throw "Cannot inspect $($lib.Name)" }
        foreach ($segment in $segments) {
            if ([Convert]::ToInt32(($segment.Trim() -split '\s+')[-1],16) -lt 16384) {
                throw "Insufficient alignment in $($lib.Name)"
            }
        }
    }
    Write-Output "Verified 16 KB alignment of $($libs.Count) ARM64 libraries."
} finally {
    $zip.Dispose()
    Remove-Item -LiteralPath $temp
}
