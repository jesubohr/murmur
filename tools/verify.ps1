param([ValidateSet("cpu","gpu")][string]$Device = "cpu", [switch]$Models, [switch]$Benchmark, [string]$SpeechModel = "parakeet", [ValidateSet("eloq","qwen","gemma")][string]$CleanupModel = "eloq")
$ErrorActionPreference = "Stop"
$created = $false
$lock = [Threading.Mutex]::new($false, "Local\MurmurVerification", [ref]$created)
if (!$created) { throw "Another Murmur verification is running" }
Set-Location (Join-Path $PSScriptRoot "..")
cargo build --locked --manifest-path src-tauri/Cargo.toml
if ($LASTEXITCODE) { throw "Build failed" }

$exe = (Resolve-Path src-tauri/target/debug/murmur.exe).Path
$run = Join-Path $PWD "src-tauri\target\verification\$([guid]::NewGuid())"
New-Item -ItemType Directory -Path $run | Out-Null
Write-Host "Artifacts in $run"
$env:MURMUR_TEST_DIR = $run
$env:MURMUR_FAKE_WAV = (Resolve-Path tests/audio/04_question.wav).Path
$settings = @{ hotkey="F24"; sttDevice=$Device; speechModel=$SpeechModel; cleanupModel=$CleanupModel; sounds=$false }
$settings | ConvertTo-Json | Set-Content "$run/settings.json" -Encoding Ascii
$log = "$run/logs/murmur.log"

function Wait-EventLogEntry([string]$Pattern, [int]$Timeout = 60) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt $Timeout) {
        if ($app.HasExited) { throw "Murmur exited with code $($app.ExitCode)" }
        if (Test-Path $log) {
            $text = Get-Content $log -Raw -Encoding UTF8
            if ($text -match '(?m)^.*(\[ERROR\]|Could not register|trying the CPU).*$') { throw $Matches[0] }
            if ($text -and $text.Substring($script:offset) -match $Pattern) { return }
        }
        Start-Sleep -Milliseconds 50
    }
    throw "Timed out waiting for $Pattern"
}

function Send-TestKey([byte]$Key, [int]$Duration = 90) {
    [TestKeys]::keybd_event($Key, 0, 0, [UIntPtr]::Zero)
    try { Start-Sleep -Milliseconds $Duration }
    finally { [TestKeys]::keybd_event($Key, 0, 2, [UIntPtr]::Zero) }
}

function Test-Desktop {
    Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @"
using System;
using System.Drawing;
using System.Runtime.InteropServices;
public class TestKeys {
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr window, out Rectangle rect);
    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr window, IntPtr dc, uint flags);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
    public static void Capture(IntPtr window, string path) {
        Rectangle rect;
        if (!IsWindowVisible(window) || !GetClientRect(window, out rect)) throw new Exception("Overlay unavailable");
        using (var image = new Bitmap(rect.Width, rect.Height))
        using (var graphics = Graphics.FromImage(image)) {
            var dc = graphics.GetHdc();
            try {
                if (!PrintWindow(window, dc, 3)) throw new Exception("Cannot capture overlay");
            } finally { graphics.ReleaseHdc(dc); }
            image.Save(path, System.Drawing.Imaging.ImageFormat.Png);
            for (int y = 0; y < image.Height; y++)
                for (int x = 0; x < image.Width; x++)
                    if (image.GetPixel(x, y).GetBrightness() > 0.5) return;
            throw new Exception("Blank overlay: " + path);
        }
    }
}
"@
    $start = [Diagnostics.ProcessStartInfo]::new($exe)
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $app = [Diagnostics.Process]::Start($start)
    try {
        $script:offset = 0
        Wait-EventLogEntry 'Hotkey F24 registered'
        $expected = if ($Device -eq "cpu") { "CPU" } elseif ($SpeechModel -eq "parakeet") { "DirectML" } else { "Vulkan" }
        Wait-EventLogEntry "STT ready on $expected" 120
        Wait-EventLogEntry 'LLM ready,' 180
        if ((Get-Content $log -Raw -Encoding UTF8) -notmatch 'Overlay HWND (\d+)') { throw "Missing overlay handle" }
        $overlay = [IntPtr]([long]$Matches[1])
        Write-Host "PASS startup"
        $f24 = 0x87
        $count = 0
        foreach ($mode in "cancel","hold","toggle") {
            $script:offset = (Get-Content $log -Raw -Encoding UTF8).Length
            if ($mode -eq "hold") {
                Send-TestKey $f24 800
            } else {
                Send-TestKey $f24
                Wait-EventLogEntry 'Pipeline listening toggle' 5
                if ($mode -eq "cancel") {
                    Send-TestKey 0x1B
                    Wait-EventLogEntry 'Pipeline cancelled' 5
                    Wait-EventLogEntry 'Pipeline idle' 5
                    if ((Test-Path "$run/history.jsonl") -or (Test-Path "$run/delivery.txt")) { throw "Cancel delivered text" }
                    Write-Host "PASS cancel"
                    continue
                }
                Start-Sleep -Milliseconds 400
                [TestKeys]::Capture($overlay, "$run/listening.png")
                Send-TestKey $f24
                Wait-EventLogEntry 'Pipeline polishing'
                [TestKeys]::Capture($overlay, "$run/processing.png")
            }
            Wait-EventLogEntry '(?s)Pipeline listening hold.*Pipeline transcribing.*Pipeline polishing.*Pipeline done.*Pipeline idle'
            if ($mode -eq "hold" -and (Get-Content $log -Raw -Encoding UTF8).Substring($script:offset) -match 'listening toggle') {
                throw "Hold entered toggle mode"
            }
            $entries = @(Get-Content "$run/history.jsonl" -Encoding UTF8 | ConvertFrom-Json)
            $count++
            $last = $entries[-1]
            $text = Get-Content "$run/delivery.txt" -Raw -Encoding UTF8
            if ($entries.Count -ne $count -or !$last.cleanupUsed -or $last.cleaned -cne $text -or
                $text -notmatch 'capital of France' -or $text -match 'Paris') { throw "Unexpected $mode output: $text" }
            Remove-Item -LiteralPath "$run/delivery.txt"
            Write-Host "PASS $mode ($($last.totalMs) ms) $text"
        }
        $start.Arguments = "--quit"
        $quit = [Diagnostics.Process]::Start($start)
        if (!$quit.WaitForExit(10000) -or !$app.WaitForExit(10000) -or $app.ExitCode -ne 0) {
            throw "Shutdown failed (app exit $($app.ExitCode), quit exit $($quit.ExitCode))"
        }
        Write-Host "PASS shutdown"
    } finally {
        if ($quit -and !$quit.HasExited) { $quit.Kill() }
        if (!$app.HasExited) {
            $app.Kill()
            $app.WaitForExit()
        }
    }
}

try {
    if ($Benchmark) {
        & $exe --bench tests/clip_10s.wav --out "$run/bench.json" > $null
        if ($LASTEXITCODE) { throw "Benchmark failed" }
        $results = Get-Content "$run/bench.json" -Raw -Encoding UTF8 | ConvertFrom-Json
        foreach ($result in $results) {
            if (!$result.text -or $result.warm_runs_ms.Count -ne 5) { throw "Incomplete benchmark" }
            $median = ($result.warm_runs_ms | Sort-Object)[2]
            Write-Host "$($result.device) first $($result.first_run_ms) ms, warm median $median ms"
        }
        if ($results[1].device -notlike "DirectML*") { throw "GPU benchmark requires a discrete GPU" }
    } elseif ($Models) {
        $files = (Get-ChildItem tests/audio/*.wav).FullName
        $spanish = "Eh, ¿cuál es la capital de España?"
        & $exe --test --stt $Device @files $spanish --out "$run/report.json" > $null
        if ($LASTEXITCODE) { throw "Model run failed" }
        node tools/check-models.mjs "$run/report.json" $Device
        if ($LASTEXITCODE) { throw "Model checks failed" }
    } else {
        Test-Desktop
    }
} finally {
    $lock.Dispose()
    $cache = Join-Path $run "cache"
    if ((Test-Path -LiteralPath $cache) -and (Resolve-Path -LiteralPath $cache).Path -eq "$run\cache") {
        Remove-Item -LiteralPath $cache -Recurse -Force
    }
}
