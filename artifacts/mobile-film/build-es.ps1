$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
New-Item -ItemType Directory -Force -Path work | Out-Null
$python = 'work/env/Scripts/python.exe'
if (-not (Test-Path $python)) {
    uv venv work/env --python 3.11
    if ($LASTEXITCODE) { throw 'Python setup failed' }
}
uv pip install --python $python -r requirements.txt
if ($LASTEXITCODE) { throw 'Dependency setup failed' }
$song = '../murmur-film/media/liquid-flame.wav'
if ((Get-FileHash $song).Hash -ne 'E15447C6D689081890B6C27E7BE969DDF93587F91F4993CCBBD02C394A58996D') {
    throw 'Use the original WAV from the Murmur desktop showcase.'
}
& $python spanish.py
if ($LASTEXITCODE) { throw "Render failed" }
