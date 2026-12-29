param([switch]$Force)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$root = Split-Path $PSScriptRoot -Parent
$revision = 'ce75215bc6523349849b7a239e8759f66dda9e6b'
$sha = '743119ffba6e9eab1e3199cc2162e3c79ae71a23639933aefa2808474cbbd6bf'
$destination = Join-Path $root 'desktop/resources/kirinki'
$marker = Join-Path $destination "$revision.ready"
$compatibility = Join-Path $root 'desktop/native/kirinki'
$inputs = @($PSCommandPath) + (Get-ChildItem $compatibility -Recurse -File | Sort-Object FullName).FullName
$fingerprint = ((Get-FileHash -LiteralPath $inputs -Algorithm SHA256).Hash -join "`n")
if (!$Force -and (Test-Path $marker) -and (Test-Path "$destination/kirinki.dll") -and
    [IO.File]::ReadAllText($marker) -eq $fingerprint) {
    Write-Host 'Kirinki: already present'
    return
}
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
if (!(Test-Path $vswhere)) { throw 'Install Visual Studio C++ build tools to build Kirinki' }
$visualStudio = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (!$visualStudio) { throw 'Install the Visual Studio C++ x64 build tools to build Kirinki' }
$vcvars = Join-Path $visualStudio 'VC/Auxiliary/Build/vcvars64.bat'
$temporary = Join-Path ([IO.Path]::GetTempPath()) ('murmur-kirinki-' + [guid]::NewGuid())
New-Item -ItemType Directory $temporary | Out-Null
try {
    $archive = Join-Path $temporary 'source.zip'
    Invoke-WebRequest "https://codeload.github.com/Feanor-Labs/kirinki/zip/$revision" -OutFile $archive -UseBasicParsing
    if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $sha) { throw 'Kirinki source SHA256 mismatch' }
    Expand-Archive -LiteralPath $archive -DestinationPath $temporary
    $source = Join-Path $temporary "kirinki-$revision"
    $loader = Join-Path $source 'cpp/src/kbin_loader.cpp'
    $text = [IO.File]::ReadAllText($loader)
    $text = $text.Replace('std::free(', '_aligned_free(')
    $text = $text.Replace('::posix_memalign(&buf, KBIN_ALIGNMENT, static_cast<size_t>(byte_size)) != 0', '(buf = _aligned_malloc(static_cast<size_t>(byte_size), KBIN_ALIGNMENT)) == nullptr')
    [IO.File]::WriteAllText($loader, $text)
    $kernels = Join-Path $source 'cpp/src/lut_gemm.cpp'
    $text = [IO.File]::ReadAllText($kernels)
    $hook = '    linear_scalar_impl(x, weight, bias, bias_f32, y, M, pool, accumulate);'
    if (!$text.Contains($hook)) { throw 'Kirinki linear dispatch changed' }
    $text = $text.Replace($hook, @'
    if (!accumulate && murmur_gpu && murmur_gpu->run(x, weight, y, M)) {
        if (bias || bias_f32) {
            for (int m = 0; m < M; ++m)
                for (unsigned n = 0; n < weight.rows(); ++n)
                    y[m * weight.rows() + n] += load_bias_elem(bias, bias_f32, n);
        }
        return;
    }
    linear_scalar_impl(x, weight, bias, bias_f32, y, M, pool, accumulate);
'@)
    [IO.File]::WriteAllText($kernels, "#include `"gpu.h`"`n" + $text)
    $sources = (Get-ChildItem "$source/cpp/src/*.cpp").FullName | ForEach-Object { '"' + $_ + '"' }
    $response = @(
        '/nologo', '/LD', '/std:c++20', '/EHsc', '/O2', '/MT', '/utf-8', '/W3',
        '/DWIN32_LEAN_AND_MEAN', '/DNOMINMAX', '/D_CRT_SECURE_NO_WARNINGS', '/D_CRT_DECLARE_NONSTDC_NAMES=0',
        '/DKIRINKI_BUILD_SHARED=1', "/I`"$compatibility`"", "/I`"$source/cpp/include`""
    ) + $sources + @('/Fe:kirinki.dll', 'd3d11.lib', 'd3dcompiler.lib')
    [IO.File]::WriteAllLines((Join-Path $temporary 'compile.rsp'), $response)
    $batch = Join-Path $temporary 'build.cmd'
    $test = Join-Path $compatibility 'test_windows.cpp'
    [IO.File]::WriteAllLines($batch, @(
        '@echo off', "call `"$vcvars`" >nul", 'if errorlevel 1 exit /b %errorlevel%',
        'cl @compile.rsp', 'if errorlevel 1 exit /b %errorlevel%',
        "cl /nologo /std:c++20 /EHsc /MT /O2 /DWIN32_LEAN_AND_MEAN /DNOMINMAX /DKIRINKI_USE_SHARED /I`"$compatibility`" /I`"$source/cpp/include`" `"$test`" kirinki.lib /Fe:kirinki-test.exe",
        'if errorlevel 1 exit /b %errorlevel%', 'kirinki-test.exe'
    ))
    Push-Location $temporary
    try { & $env:ComSpec /c $batch; if ($LASTEXITCODE) { throw 'Kirinki native build failed' } }
    finally { Pop-Location }
    New-Item -ItemType Directory -Force $destination | Out-Null
    Copy-Item -LiteralPath "$temporary/kirinki.dll" -Destination $destination -Force
    Copy-Item -LiteralPath "$source/LICENSE" -Destination "$destination/LICENSE.txt" -Force
    if (Test-Path "$source/NOTICE") { Copy-Item -LiteralPath "$source/NOTICE" -Destination "$destination/NOTICE.txt" -Force }
    Copy-Item -Path "$compatibility/Kirinki-Global-*.txt" -Destination $destination -Force
    Copy-Item -LiteralPath "$compatibility/SOURCE.md" -Destination $destination -Force
    [IO.File]::WriteAllText($marker, $fingerprint)
    Write-Host "Kirinki: built $destination/kirinki.dll"
} finally {
    $fullTemporary = [IO.Path]::GetFullPath($temporary)
    $tempRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\') + '\'
    if (!$fullTemporary.StartsWith($tempRoot, [StringComparison]::OrdinalIgnoreCase) -or
        !(Split-Path $fullTemporary -Leaf).StartsWith('murmur-kirinki-')) {
        throw 'Refusing to remove an unexpected Kirinki build directory'
    }
    Remove-Item -LiteralPath $temporary -Recurse -Force
}
