# Fetch the native runtimes and build Kirinki for Windows.
param([switch]$Force)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
Add-Type -AssemblyName System.IO.Compression.FileSystem

$root = Split-Path $PSScriptRoot -Parent
$llamaDir = Join-Path $root "desktop\resources\llama"
$llamaUrl = "https://github.com/ggml-org/llama.cpp/releases/download/b11741/llama-b11741-bin-win-vulkan-x64.zip"
$llamaSha = "1981b9898b68dc6637077d6c618effaa350f5939ee75e9a4d803508708413ab5"
$llamaFiles = @(
    "ggml-base.dll", "ggml-cpu-alderlake.dll", "ggml-cpu-cannonlake.dll", "ggml-cpu-cascadelake.dll",
    "ggml-cpu-cooperlake.dll", "ggml-cpu-haswell.dll", "ggml-cpu-icelake.dll", "ggml-cpu-ivybridge.dll",
    "ggml-cpu-piledriver.dll", "ggml-cpu-sandybridge.dll", "ggml-cpu-sapphirerapids.dll",
    "ggml-cpu-skylakex.dll", "ggml-cpu-sse42.dll", "ggml-cpu-x64.dll", "ggml-cpu-zen4.dll",
    "ggml-vulkan.dll", "ggml.dll", "libomp.dll", "llama-common.dll", "llama-server-impl.dll",
    "llama-server.exe", "llama.dll", "mtmd.dll"
)
$transcribeDir = Join-Path $root "desktop\resources\transcribe"
$transcribeName = "transcribe-native-windows-x86_64-cpu-vulkan"
$transcribeUrl = "https://github.com/handy-computer/transcribe.cpp/releases/download/v0.6.0/transcribe-native-0.6.0-windows-x86_64-cpu-vulkan.tar.gz"
$transcribeSha = "d30604227513b5b6545544940806379b5d4e2349efd47265d4db6611cdab453f"
$eloqDir = Join-Path $root "desktop\resources\eloq"
$dmlDir = Join-Path $root "desktop\dml"

$revision = "4f0b555f4ec88e2888abc3a489063e1ecc18cc58"
$eloqSha = "c4c9b409b8d721780d0f18e972c995a209af466ecf30461e94a23270d5724463"
$pythonSha = "4acbed6dd1c744b0376e3b1cf57ce906f9dc9e95e68824584c8099a63025a3c3"

$dmlUrl = "https://www.nuget.org/api/v2/package/Microsoft.AI.DirectML/1.15.4"
$dmlSha = "4e7cb7ddce8cf837a7a75dc029209b520ca0101470fcdf275c1f49736a3615b9"
$dmlEntry = "bin/x64-win/DirectML.dll"

function Get-Archive($url, $sha, $tmp) {
    $file = Join-Path $tmp "archive.zip"
    Write-Host "Downloading $url"
    Invoke-WebRequest -Uri $url -OutFile $file -UseBasicParsing
    if ((Get-FileHash $file -Algorithm SHA256).Hash -ne $sha) { throw "SHA256 mismatch for $url" }
    $file
}

# Extracts the entries (name in the archive -> file path) from a zip file.
function Expand-Entries($zipPath, $entries) {
    $zip = [IO.Compression.ZipFile]::OpenRead($zipPath)
    try {
        foreach ($name in $entries.Keys) {
            $entry = $zip.GetEntry($name)
            if (-not $entry) { throw "$name not found in archive" }
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $entries[$name], $true)
        }
    } finally { $zip.Dispose() }
}

function Test-Present($dir, $names) {
    -not $Force -and -not ($names | Where-Object { -not (Test-Path (Join-Path $dir $_)) })
}

$tmp = Join-Path ([IO.Path]::GetTempPath()) ("murmur-fetch-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    & (Join-Path $PSScriptRoot 'build_kirinki.ps1') -Force:$Force
    if (Test-Present $llamaDir $llamaFiles) {
        Write-Host "llama.cpp: already present"
    } else {
        $zip = Get-Archive $llamaUrl $llamaSha $tmp
        New-Item -ItemType Directory -Force -Path $llamaDir | Out-Null
        $entries = @{}
        foreach ($f in $llamaFiles) { $entries[$f] = Join-Path $llamaDir $f }
        Expand-Entries $zip $entries
        Write-Host "llama.cpp: $($llamaFiles.Count) files in $llamaDir"
    }
    if (Test-Present (Join-Path $transcribeDir $transcribeName) @("transcribe.dll", "contract.json", "ggml.dll", "ggml-base.dll", "ggml-vulkan.dll", "ggml-cpu-x64.dll")) {
        Write-Host "transcribe.cpp: already present"
    } else {
        $archive = Get-Archive $transcribeUrl $transcribeSha $tmp
        New-Item -ItemType Directory -Force -Path $transcribeDir | Out-Null
        tar -xzf $archive -C $transcribeDir
        if ($LASTEXITCODE) { throw "transcribe.cpp extraction failed" }
        Write-Host "transcribe.cpp: extracted to $transcribeDir"
    }
    if ($Force -or !(Test-Path "$eloqDir\$revision.ready")) {
        $zip = Get-Archive "https://www.python.org/ftp/python/3.12.10/python-3.12.10-embed-amd64.zip" $pythonSha $tmp
        $runtime = Join-Path $tmp "runtime"
        [IO.Compression.ZipFile]::ExtractToDirectory($zip, $runtime)
        Add-Content "$runtime\python312._pth" "Lib" -Encoding ASCII
        $zip = Get-Archive "https://codeload.github.com/jesubohr/Eloq/zip/$revision" $eloqSha $tmp
        [IO.Compression.ZipFile]::ExtractToDirectory($zip, $tmp)
        $source = Join-Path $tmp "Eloq-$revision"
        python -m pip wheel --no-deps --wheel-dir $tmp $source
        if ($LASTEXITCODE) { throw "Eloq wheel build failed" }
        $wheel = (Get-ChildItem "$tmp\eloq-*.whl").FullName
        python -m pip install --target "$runtime\Lib" --no-compile --only-binary=:all: --platform win_amd64 --python-version 3.12 --implementation cp --abi cp312 $wheel numpy==2.2.6 onnxruntime==1.23.2
        if ($LASTEXITCODE) { throw "Eloq installation failed" }
        Copy-Item "$source\packs\es.zip" "$runtime\es-beac054a8fcb.zip"
        Copy-Item "$source\packs\NOTICE.md" "$runtime\Spanish-NOTICE.md"
        $env:ELOQ_PACK_DIR = $runtime
        & "$runtime\python.exe" -m eloq --language es "hola como estas"
        if ($LASTEXITCODE) { throw "Eloq smoke test failed" }
        New-Item -ItemType File -Path "$runtime\$revision.ready" | Out-Null
        if (Test-Path $eloqDir) { Remove-Item -LiteralPath $eloqDir -Recurse -Force }
        Move-Item -LiteralPath $runtime -Destination $eloqDir
    }

    if (Test-Present $dmlDir @("DirectML.dll")) {
        Write-Host "DirectML: already present"
    } else {
        $zip = Get-Archive $dmlUrl $dmlSha $tmp
        New-Item -ItemType Directory -Force -Path $dmlDir | Out-Null
        Expand-Entries $zip @{ $dmlEntry = (Join-Path $dmlDir "DirectML.dll") }
        Write-Host "DirectML: DirectML.dll in $dmlDir"
    }
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
