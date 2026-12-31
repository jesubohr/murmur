param(
    [Parameter(Mandatory)][string]$Serial,
    [string]$Clip
)
$ErrorActionPreference = "Stop"
if ($Serial -notmatch '^emulator-[0-9]+$') { throw "Use a disposable emulator." }

function Invoke-TestDevice {
    & adb -s $Serial @args
    if ($LASTEXITCODE) { throw "adb failed" }
}
$defaultClip = !$Clip
if ($defaultClip) { $Clip = "$PSScriptRoot/../tests/clip_10s.wav" }
$pcm = [IO.Path]::GetTempFileName()
try {
    $data = [IO.File]::ReadAllBytes($Clip)
    if ([BitConverter]::ToInt32($data,24) -ne 16000 -or [BitConverter]::ToInt16($data,22) -ne 1 -or
        [BitConverter]::ToInt16($data,34) -ne 16 -or [Text.Encoding]::ASCII.GetString($data,36,4) -ne 'data') {
        throw "Expected a 16 kHz mono PCM16 WAV with a 44-byte header."
    }
    [IO.File]::WriteAllBytes($pcm, $data[44..($data.Length-1)])
    Invoke-TestDevice shell run-as dev.murmur.keyboard mkdir -p files
    Invoke-TestDevice push $pcm /data/local/tmp/murmur.pcm
    Invoke-TestDevice shell 'cat /data/local/tmp/murmur.pcm | run-as dev.murmur.keyboard tee files/sample.pcm > /dev/null'
    $report = Invoke-TestDevice shell am instrument -w -r dev.murmur.keyboard/.SpeechCheck
    $report
    if ($defaultClip -and ($report -join " ") -notmatch "neural network") { throw "Missing expected phrase" }
    if ($report -notcontains "INSTRUMENTATION_CODE: -1") { throw "Recognition check failed" }
} finally {
    Remove-Item -LiteralPath $pcm
    Invoke-TestDevice shell rm -f /data/local/tmp/murmur.pcm
}




