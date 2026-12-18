param([ValidateSet("cpu","gpu")][string]$Device = "cpu", [switch]$Models, [switch]$Benchmark, [string]$SpeechModel = "cohere-transcribe-2.0-nano", [ValidateSet("eloq","qwen","gemma")][string]$CleanupModel = "qwen")
$ErrorActionPreference = "Stop"
$created = $false
$lock = [Threading.Mutex]::new($false, "Local\MurmurVerification", [ref]$created)
if (!$created) { throw "Another Murmur verification is running" }
Set-Location (Join-Path $PSScriptRoot "..")
cargo build --locked --manifest-path desktop/Cargo.toml
if ($LASTEXITCODE) { throw "Build failed" }

$exe = (Resolve-Path desktop/target/debug/murmur.exe).Path
$run = Join-Path $PWD "desktop\target\verification\$([guid]::NewGuid())"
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

function Get-OverlayBounds([string]$Path) {
    $image = [Drawing.Bitmap]::new($Path)
    try {
        $left = $image.Width
        $right = -1
        $y = [int]($image.Height / 2)
        for ($x = 0; $x -lt $image.Width; $x++) {
            $pixel = $image.GetPixel($x, $y)
            if ($pixel.R + $pixel.G + $pixel.B -gt 15) {
                $left = [Math]::Min($left, $x)
                $right = $x
            }
        }
        if ($right -lt $left) { throw "Recording bar is missing" }
        return "$left,$right"
    } finally { $image.Dispose() }
}

function Test-Desktop {
    foreach ($stage in @(
        @{ At=0.25; Key="onboarding-start-downloads"; Name="models" },
        @{ At=0.55; Key="onboarding-next"; Name="dictionary" },
        @{ At=0.85; Key="onboarding-finish"; Name="ready" },
        @{ At=1.3; Key="nav-General"; Name="finished" }
    )) {
        $prefix = "$run/onboarding-$($stage.Name)"
        & $exe --preview --scene onboarding --script tests/onboarding.json --at $stage.At --tree "$prefix.json" --snap "$prefix.png"
        if ($LASTEXITCODE) { throw "Onboarding preview failed at $($stage.Name)" }
        $elements = (Get-Content "$prefix.json" -Raw -Encoding UTF8 | ConvertFrom-Json).elements
        if (!($elements | Where-Object { $_.key -eq $stage.Key })) {
            throw "Onboarding did not reach $($stage.Name)"
        }
    }
    foreach ($at in @(0.61, 0.90)) {
        $prefix = "$run/onboarding-progress-$at"
        & $exe --preview --scene onboarding-downloads --script tests/onboarding-downloads.json --at $at --tree "$prefix.json" --snap "$prefix.png"
        if ($LASTEXITCODE) { throw "Onboarding download preview failed" }
        $elements = (Get-Content "$prefix.json" -Raw -Encoding UTF8 | ConvertFrom-Json).elements
        foreach ($key in @("onboarding-speech-download", "onboarding-cleanup-download")) {
            if (!($elements | Where-Object { $_.key -eq $key -and $_.role -eq "progressbar" })) {
                throw "Missing download progress at $at"
            }
        }
    }
    & $exe --preview --scene onboarding-downloads --script tests/onboarding-downloads.json --at 0.69 --tree "$run/onboarding-dismissed.json" --snap "$run/onboarding-dismissed.png"
    if ($LASTEXITCODE) { throw "Download dismissal preview failed" }
    $dismissed = (Get-Content "$run/onboarding-dismissed.json" -Raw -Encoding UTF8 | ConvertFrom-Json).elements
    if (!($dismissed | Where-Object { $_.key -eq "onboarding-download-toggle" -and !$_.expanded -and $_.focused })) {
        throw "Escape did not close downloads and restore focus"
    }
    if ($dismissed | Where-Object { $_.key -eq "onboarding-download-panel" -and !$_.inert }) {
        throw "Download panel is still active after Escape"
    }
    Write-Host "PASS onboarding model choice, dictionary, and completion"
    & $exe --preview --script tests/settings.json --at 1.6 --tree "$run/dictionary.json" --snap "$run/dictionary.png"
    if ($LASTEXITCODE) { throw "Rune dictionary preview failed" }
    $dictionary = (Get-Content "$run/dictionary.json" -Raw -Encoding UTF8 | ConvertFrom-Json).elements
    if (!($dictionary | Where-Object { $_.key -eq 'remove-term-0' -and $_.label -eq 'Remove Rune' })) {
        throw "Adding a vocabulary term failed"
    }
    & $exe --preview --script tests/settings.json --at 2.5 --tree "$run/general.json" --snap "$run/general.png"
    if ($LASTEXITCODE) { throw "Rune settings preview failed" }
    $general = (Get-Content "$run/general.json" -Raw -Encoding UTF8 | ConvertFrom-Json).elements
    if (!($general | Where-Object { $_.key -eq 'shortcut-keys' -and $_.label -eq 'Ctrl Shift K' })) {
        throw "Shortcut capture failed"
    }
    foreach ($scene in @("delete-speech", "delete-cleanup")) {
        & $exe --preview --scene $scene --script tests/delete-model.json --at 0.2 --tree "$run/$scene.json" --snap "$run/$scene.png"
        if ($LASTEXITCODE) { throw "Model deletion dialog preview failed" }
        $dialog = (Get-Content "$run/$scene.json" -Raw -Encoding UTF8 | ConvertFrom-Json).elements
        if (!($dialog | Where-Object { $_.key -eq 'delete-model-dialog' -and $_.role -eq 'dialog' }) -or
            !($dialog | Where-Object { $_.key -eq 'delete-model-confirm' })) {
            throw "Missing model deletion confirmation"
        }
        & $exe --preview --scene $scene --script tests/delete-model.json --at 0.7 --tree "$run/$scene-cancel.json" --snap "$run/$scene-cancel.png"
        if ($LASTEXITCODE) { throw "Model deletion cancellation preview failed" }
        $cancelled = (Get-Content "$run/$scene-cancel.json" -Raw -Encoding UTF8 | ConvertFrom-Json).elements
        if ($cancelled | Where-Object { $_.key -eq 'delete-model-dialog' -and !$_.inert }) { throw "Cancel did not dismiss the model deletion dialog" }
    }
    Write-Host "PASS speech and cleanup deletion dialogs and cancellation"
    Write-Host "PASS Rune navigation, shortcut capture, and vocabulary"
    & $exe --preview --scene update --tree "$run/update.json" --snap "$run/update.png"
    if ($LASTEXITCODE) { throw "Rune update preview failed" }
    $update = (Get-Content "$run/update.json" -Raw -Encoding UTF8 | ConvertFrom-Json).elements
    if (!($update | Where-Object { $_.key -eq 'download-update' -and $_.role -eq 'link' }) -or
        !($update | Where-Object { $_.key -eq 'history-export' })) {
        throw "Missing update link or CSV export button"
    }
    Write-Host "PASS update banner and History export control"
    Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @"
using System;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Text;
public class TestKeys {
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr window, out Rectangle rect);
    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr window, IntPtr dc, uint flags);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out int pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] private static extern int GetWindowText(IntPtr window, StringBuilder title, int count);
    [DllImport("user32.dll")] private static extern bool EnumWindows(Visit visit, IntPtr data);
    [DllImport("user32.dll")] private static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr window, uint message, IntPtr w, IntPtr l);
    private delegate bool Visit(IntPtr window, IntPtr data);
    public static IntPtr Settings(int appId) {
        IntPtr result = IntPtr.Zero;
        EnumWindows(delegate(IntPtr window, IntPtr data) {
            int pid;
            GetWindowThreadProcessId(window, out pid);
            if (pid != appId || !IsWindowVisible(window)) return true;
            var title = new StringBuilder(64);
            GetWindowText(window, title, title.Capacity);
            if (title.ToString() != "Murmur") return true;
            result = window;
            return false;
        }, IntPtr.Zero);
        return result;
    }
    public static bool Close(IntPtr window) {
        return PostMessage(window, 0x0010, IntPtr.Zero, IntPtr.Zero);
    }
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
                    Send-TestKey 0x1B 20
                    Wait-EventLogEntry 'Pipeline cancelled' 5
                    [TestKeys]::Capture($overlay, "$run/cancelling.png")
                    Start-Sleep -Milliseconds 230
                    [TestKeys]::Capture($overlay, "$run/cancelled.png")
                    Wait-EventLogEntry 'Pipeline idle' 5
                    if ((Test-Path "$run/history.jsonl") -or (Test-Path "$run/delivery.txt")) { throw "Cancel delivered text" }
                    Write-Host "PASS cancel"
                    continue
                }
                Start-Sleep -Milliseconds 400
                [TestKeys]::Capture($overlay, "$run/listening.png")
                $bounds = Get-OverlayBounds "$run/listening.png"
                foreach ($second in 1..2) {
                    Start-Sleep -Milliseconds 1000
                    $frame = "$run/listening-$second.png"
                    [TestKeys]::Capture($overlay, $frame)
                    if ((Get-OverlayBounds $frame) -ne $bounds) {
                        throw "Recording bar changed size at second $second"
                    }
                }
                Write-Host "PASS recording bar width across timer updates"
                Send-TestKey $f24
                Wait-EventLogEntry 'Pipeline transcribing'
                [TestKeys]::Capture($overlay, "$run/processing.png")
                Wait-EventLogEntry 'Pipeline polishing'
                Start-Sleep -Milliseconds 240
                [TestKeys]::Capture($overlay, "$run/polishing.png")
                if ((Get-OverlayBounds "$run/polishing.png") -eq $bounds) {
                    throw "Recording bar did not resize for polishing"
                }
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
        foreach ($action in "open","reopen") {
            $second = [Diagnostics.Process]::Start($start)
            if (!$second.WaitForExit(10000) -or $second.ExitCode) { throw "Secondary launch failed" }
            $timer = [Diagnostics.Stopwatch]::StartNew()
            while (!($window = [TestKeys]::Settings($app.Id)).ToInt64()) {
                if ($timer.Elapsed.TotalSeconds -gt 10) { throw "Settings did not $action" }
                Start-Sleep -Milliseconds 100
            }
            Start-Sleep -Milliseconds 700
            # WM_GETICON with ICON_SMALL checks the title bar on each new window.
            if ([TestKeys]::SendMessageW($window, 0x7F, [IntPtr]::Zero, [IntPtr]::Zero) -eq [IntPtr]::Zero) {
                throw "Settings has no title bar icon"
            }
            [TestKeys]::Capture($window, "$run/settings-$action.png")
            if (![TestKeys]::Close($window)) { throw "Cannot close Settings" }
            $timer.Restart()
            while ([TestKeys]::IsWindowVisible($window)) {
                if ($timer.Elapsed.TotalSeconds -gt 5) { throw "Settings stayed open" }
                Start-Sleep -Milliseconds 100
            }
            if ($app.HasExited) { throw "Closing Settings stopped Murmur" }
            Write-Host "PASS Settings $action and close"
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
