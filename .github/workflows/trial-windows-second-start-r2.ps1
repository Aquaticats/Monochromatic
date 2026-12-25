param(
  [Parameter(Mandatory=$true)][string]$AfterBinary,
  [Parameter(Mandatory=$true)][string]$BeforeBinary,
  [Parameter(Mandatory=$true)][string]$OutDir
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class WinTool {
  delegate bool EnumProc(IntPtr hwnd, IntPtr param);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr param);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr hwnd, StringBuilder buf, int max);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr hwnd, StringBuilder buf, int max);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
  [DllImport("user32.dll")] static extern bool IsIconic(IntPtr hwnd);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr hwnd, int cmd);
  public static IntPtr MainHandle(uint target) {
    IntPtr found = IntPtr.Zero;
    EnumWindows(delegate(IntPtr hwnd, IntPtr param) {
      uint pid; GetWindowThreadProcessId(hwnd, out pid);
      if (pid != target) return true;
      StringBuilder cls = new StringBuilder(256);
      GetClassNameW(hwnd, cls, 256);
      StringBuilder title = new StringBuilder(512);
      GetWindowTextW(hwnd, title, 512);
      if (IsWindowVisible(hwnd) && cls.ToString() == "Window Class" && title.Length > 0) { found = hwnd; return false; }
      return true;
    }, IntPtr.Zero);
    return found;
  }
  public static string MainTitle(uint target) {
    IntPtr hwnd = MainHandle(target);
    if (hwnd == IntPtr.Zero) return "";
    StringBuilder title = new StringBuilder(512);
    GetWindowTextW(hwnd, title, 512);
    return title.ToString();
  }
  public static bool MainMinimized(uint target) {
    IntPtr hwnd = MainHandle(target);
    return hwnd != IntPtr.Zero && IsIconic(hwnd);
  }
  public static bool MainForeground(uint target) {
    IntPtr hwnd = MainHandle(target);
    return hwnd != IntPtr.Zero && GetForegroundWindow() == hwnd;
  }
  public static bool MinimizeMain(uint target) {
    IntPtr hwnd = MainHandle(target);
    if (hwnd == IntPtr.Zero) return false;
    ShowWindow(hwnd, 6);
    return true;
  }
}
"@
function Trace([string]$message) {
  $line = "$(Get-Date -Format 'HH:mm:ss.fff') $message"
  Write-Host $line
  Add-Content -Path "$OutDir\trace.txt" -Value $line -Encoding utf8
}
function Reset-Config {
  Remove-Item -Force -Recurse "$env:APPDATA\monochromatic\musicplayer" -ErrorAction SilentlyContinue
  New-Item -ItemType Directory -Force -Path "$OutDir\logs" | Out-Null
}
function Seed-PausedSession {
  $dir = "$env:APPDATA\monochromatic\musicplayer\config"
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  $json = '{"position_secs":0.0,"playback_mode":"in_order","auto_play_on_select":false}'
  [System.IO.File]::WriteAllText("$dir\session.json", $json)
}
function Start-Player([string]$binary, [AllowEmptyCollection()][string[]]$arguments, [string]$name) {
  $out = "$OutDir\logs\$name.out.log"
  $err = "$OutDir\logs\$name.err.log"
  Remove-Item -Force $out,$err -ErrorAction SilentlyContinue
  $env:RUST_LOG = 'debug'
  $common = @{ FilePath = $binary; RedirectStandardOutput = $out; RedirectStandardError = $err; PassThru = $true }
  $quoted = @()
  foreach ($arg in $arguments) {
    if ($arg -match '[\s"]') { $quoted += '"' + $arg.Replace('"', '\"') + '"' } else { $quoted += $arg }
  }
  if ($quoted.Count -gt 0) { $p = Start-Process @common -ArgumentList ($quoted -join ' ') } else { $p = Start-Process @common }
  Trace "started $name pid=$($p.Id) args=$($quoted -join ' ')"
  return $p
}
function Wait-TextAfter([string]$file, [int]$afterLine, [string]$pattern, [int]$seconds) {
  $until = (Get-Date).AddSeconds($seconds)
  while ((Get-Date) -lt $until) {
    if (Test-Path $file) {
      $hit = Select-String -Path $file -Pattern $pattern -ErrorAction SilentlyContinue | Where-Object { $_.LineNumber -gt $afterLine } | Select-Object -First 1
      if ($hit) { return $true }
    }
    Start-Sleep -Milliseconds 200
  }
  return $false
}
function LineCount([string]$file) {
  if (Test-Path $file) { return @(Get-Content $file -ErrorAction SilentlyContinue).Count }
  return 0
}
function Count-Players { return @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -like 'music-player-*' }).Count }
function Stop-Started([int[]]$ids) { foreach ($id in $ids) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue } }
function Make-Songs([string]$folder, [int]$count) {
  New-Item -ItemType Directory -Force -Path $folder | Out-Null
  $rate = 8000; $channels = 1; $bits = 16; $seconds = 8
  $dataSize = [int64]($rate * $channels * ($bits / 8) * $seconds)
  for ($i = 0; $i -lt $count; $i++) {
    $path = Join-Path $folder ('song {0:D2}.wav' -f $i)
    if (Test-Path $path) { continue }
    $fs = [System.IO.File]::Open($path, [System.IO.FileMode]::CreateNew, [System.IO.FileAccess]::Write)
    try {
      $bw = New-Object System.IO.BinaryWriter($fs)
      $bw.Write([System.Text.Encoding]::ASCII.GetBytes('RIFF')); $bw.Write([int32](36 + $dataSize))
      $bw.Write([System.Text.Encoding]::ASCII.GetBytes('WAVE')); $bw.Write([System.Text.Encoding]::ASCII.GetBytes('fmt '))
      $bw.Write([int32]16); $bw.Write([int16]1); $bw.Write([int16]$channels); $bw.Write([int32]$rate)
      $bw.Write([int32]($rate * $channels * ($bits / 8))); $bw.Write([int16]($channels * ($bits / 8))); $bw.Write([int16]$bits)
      $bw.Write([System.Text.Encoding]::ASCII.GetBytes('data')); $bw.Write([int32]$dataSize)
      $bw.Flush(); $fs.SetLength(44 + $dataSize)
    } finally { $fs.Close() }
  }
}
function Show-Log([string]$file, [string]$pattern, [int]$afterLine, [int]$count) {
  Select-String -Path $file -Pattern $pattern -ErrorAction SilentlyContinue | Where-Object { $_.LineNumber -gt $afterLine } | Select-Object -Last $count | ForEach-Object { Trace "  log $($_.Line)" }
}
$oneDir = 'C:\trial-r2\one'
$folderDir = 'C:\trial-r2\folder'
$manyDir = 'C:\trial-r2\many'
Make-Songs $oneDir 1
Make-Songs $folderDir 2
Make-Songs $manyDir 20
$oneSong = Join-Path $oneDir 'song 00.wav'
$songs = @(Get-ChildItem $manyDir -Filter '*.wav' | Sort-Object Name | ForEach-Object { $_.FullName })
$ok = $true
Trace "after version: $(& $AfterBinary --version 2>&1 | Out-String)"

Trace '=== AFTER: first start'
Reset-Config
$p1 = Start-Player $AfterBinary @() 'after-first'
$err1 = "$OutDir\logs\after-first.err.log"
$firstUi = Wait-TextAfter $err1 0 'ui_state' 25
Start-Sleep -Seconds 2
$title1 = [WinTool]::MainTitle([uint32]$p1.Id)
$alive1 = -not $p1.HasExited
Trace "after-first alive=$alive1 count=$(Count-Players) title='$title1' ui=$firstUi inFront=$([WinTool]::MainForeground([uint32]$p1.Id))"
if (-not $alive1 -or [string]::IsNullOrEmpty($title1) -or (Count-Players) -ne 1) { $ok = $false }

Trace '=== AFTER: second start without songs'
$before = LineCount $err1
$p2 = Start-Player $AfterBinary @() 'after-empty'
$exited2 = $p2.WaitForExit(15000); $code2 = if ($exited2) { $p2.ExitCode } else { -999 }
$handed0 = Wait-TextAfter $err1 $before 'the running player was asked to come forward' 10
Start-Sleep -Seconds 1
$title2 = [WinTool]::MainTitle([uint32]$p1.Id)
Trace "after-empty exited=$exited2 code=$code2 count=$(Count-Players) title='$title2' handed=$handed0 inFront=$([WinTool]::MainForeground([uint32]$p1.Id))"
Show-Log $err1 'the running player was asked to come forward|a later start handed' $before 4
if (-not $exited2 -or $code2 -ne 0 -or -not $handed0 -or (Count-Players) -ne 1 -or [string]::IsNullOrEmpty($title2)) { $ok = $false }
if (-not $exited2) { Stop-Started @($p2.Id) }

Trace '=== AFTER: second start with one song'
$before = LineCount $err1
$p3 = Start-Player $AfterBinary @($oneSong) 'after-one'
$exited3 = $p3.WaitForExit(15000); $code3 = if ($exited3) { $p3.ExitCode } else { -999 }
$handed1 = Wait-TextAfter $err1 $before 'the running player took songs from a later start.*files=1' 10
$queued1 = Wait-TextAfter $err1 $before 'queue applied; the library rows are projected next.*names=1' 15
$played1 = Wait-TextAfter $err1 $before 'now playing emitted name=song 00\.wav' 10
Start-Sleep -Milliseconds 500
$title3 = [WinTool]::MainTitle([uint32]$p1.Id)
Trace "after-one exited=$exited3 code=$code3 count=$(Count-Players) title='$title3' handed=$handed1 queued=$queued1 played=$played1 inFront=$([WinTool]::MainForeground([uint32]$p1.Id))"
Show-Log $err1 'the running player took songs|now playing emitted|queue applied' $before 5
if (-not $exited3 -or $code3 -ne 0 -or -not $handed1 -or -not $queued1 -or -not $played1 -or (Count-Players) -ne 1 -or [string]::IsNullOrEmpty($title3)) { $ok = $false }
if (-not $exited3) { Stop-Started @($p3.Id) }

Trace '=== AFTER: second start with a folder'
$before = LineCount $err1
$pFolder = Start-Player $AfterBinary @($folderDir) 'after-folder'
$exitedFolder = $pFolder.WaitForExit(15000); $codeFolder = if ($exitedFolder) { $pFolder.ExitCode } else { -999 }
$handedFolder = Wait-TextAfter $err1 $before 'the running player took songs from a later start.*files=1' 10
$queuedFolder = Wait-TextAfter $err1 $before 'queue applied; the library rows are projected next.*names=2' 15
Start-Sleep -Milliseconds 500
$titleFolder = [WinTool]::MainTitle([uint32]$p1.Id)
Trace "after-folder exited=$exitedFolder code=$codeFolder count=$(Count-Players) title='$titleFolder' handed=$handedFolder queued=$queuedFolder inFront=$([WinTool]::MainForeground([uint32]$p1.Id))"
Show-Log $err1 'the running player took songs|queue applied' $before 5
if (-not $exitedFolder -or $codeFolder -ne 0 -or -not $handedFolder -or -not $queuedFolder -or (Count-Players) -ne 1 -or [string]::IsNullOrEmpty($titleFolder)) { $ok = $false }
if (-not $exitedFolder) { Stop-Started @($pFolder.Id) }
Stop-Started @($p1.Id)
Start-Sleep -Milliseconds 500

Trace '=== AFTER: --start-playing alone on paused and playing deck'
Reset-Config
Seed-PausedSession
$p4 = Start-Player $AfterBinary @($oneSong) 'after-paused'
$err4 = "$OutDir\logs\after-paused.err.log"
$ui4 = Wait-TextAfter $err4 0 'ui_state' 25
$played4 = Wait-TextAfter $err4 0 'now playing emitted name=song 00\.wav' 15
$before = LineCount $err4
$p5 = Start-Player $AfterBinary @('--start-playing') 'after-play-alone'
$exited5 = $p5.WaitForExit(15000); $code5 = if ($exited5) { $p5.ExitCode } else { -999 }
$handed5 = Wait-TextAfter $err4 $before 'the running player was asked to come forward' 10
$playing5 = Wait-TextAfter $err4 $before 'ui_state .*"reason":"playing".*"playing":true' 10
$title4 = [WinTool]::MainTitle([uint32]$p4.Id)
Trace "after-paused ui=$ui4 played=$played4 title='$title4' inFront=$([WinTool]::MainForeground([uint32]$p4.Id)); play-alone exited=$exited5 code=$code5 count=$(Count-Players) handed=$handed5 playing=$playing5 inFront=$([WinTool]::MainForeground([uint32]$p4.Id))"
Show-Log $err4 'now playing emitted|ui_state|the running player was asked' $before 8
if (-not $ui4 -or -not $played4 -or -not $exited5 -or $code5 -ne 0 -or -not $handed5 -or -not $playing5 -or (Count-Players) -ne 1 -or [string]::IsNullOrEmpty($title4)) { $ok = $false }
if (-not $exited5) { Stop-Started @($p5.Id) }
$beforePlay = LineCount $err4
$p6 = Start-Player $AfterBinary @('--start-playing') 'after-play-again'
$exited6 = $p6.WaitForExit(15000); $code6 = if ($exited6) { $p6.ExitCode } else { -999 }
$handed6 = Wait-TextAfter $err4 $beforePlay 'the running player was asked to come forward' 10
Start-Sleep -Seconds 1
$playingAgain = Wait-TextAfter $err4 $beforePlay 'ui_state .*"reason":"playing".*"playing":true' 2
Trace "play-again exited=$exited6 code=$code6 count=$(Count-Players) handed=$handed6 newPlayingUpdate=$playingAgain inFront=$([WinTool]::MainForeground([uint32]$p4.Id))"
if (-not $exited6 -or $code6 -ne 0 -or -not $handed6 -or $playingAgain -or (Count-Players) -ne 1) { $ok = $false }
if (-not $exited6) { Stop-Started @($p6.Id) }

Trace '=== AFTER: minimized window comes back and front or attention'
[WinTool]::MinimizeMain([uint32]$p4.Id) | Out-Null
Start-Sleep -Milliseconds 700
$minBefore = [WinTool]::MainMinimized([uint32]$p4.Id)
$before = LineCount $err4
$p7 = Start-Player $AfterBinary @() 'after-restore'
$exited7 = $p7.WaitForExit(15000); $code7 = if ($exited7) { $p7.ExitCode } else { -999 }
$handed7 = Wait-TextAfter $err4 $before 'the running player was asked to come forward' 10
$front7 = Wait-TextAfter $err4 $before 'a later start asked the window to come forward' 10
Start-Sleep -Seconds 1
$minAfter = [WinTool]::MainMinimized([uint32]$p4.Id)
$inFront = [WinTool]::MainForeground([uint32]$p4.Id)
$attention = Wait-TextAfter $err4 $before 'the running window could not be brought forward; asked for taskbar attention' 3
$title7 = [WinTool]::MainTitle([uint32]$p4.Id)
Trace "restore minBefore=$minBefore minAfter=$minAfter inFront=$inFront attention=$attention frontAsked=$front7 exited=$exited7 code=$code7 count=$(Count-Players) title='$title7'"
Show-Log $err4 'asked the window to come forward|asked for taskbar attention' $before 4
if (-not $minBefore -or $minAfter -or -not $exited7 -or $code7 -ne 0 -or -not $handed7 -or -not $front7 -or (Count-Players) -ne 1 -or [string]::IsNullOrEmpty($title7) -or (-not $inFront -and -not $attention)) { $ok = $false }
if (-not $exited7) { Stop-Started @($p7.Id) }

Trace '=== AFTER: twenty songs started together as Explorer does'
$before = LineCount $err4
$started = @()
foreach ($song in $songs) {
  $started += Start-Player $AfterBinary @($song) ('after-many-' + [System.IO.Path]::GetFileNameWithoutExtension($song))
}
$exitedAll = $true
foreach ($p in $started) { if (-not $p.WaitForExit(20000)) { $exitedAll = $false } }
$handed20 = Wait-TextAfter $err4 $before 'the running player took songs from a later start.*files=20' 15
$queued20 = Wait-TextAfter $err4 $before 'queue applied; the library rows are projected next.*names=20' 20
$played20 = Wait-TextAfter $err4 $before 'now playing emitted name=song 00\.wav' 10
Start-Sleep -Milliseconds 500
$title20 = [WinTool]::MainTitle([uint32]$p4.Id)
Trace "after-twenty exitedAll=$exitedAll count=$(Count-Players) title='$title20' handed20=$handed20 queued20=$queued20 played20=$played20 inFront=$([WinTool]::MainForeground([uint32]$p4.Id))"
Show-Log $err4 'the running player took songs|queue applied|now playing emitted' $before 10
if (-not $exitedAll -or -not $handed20 -or -not $queued20 -or -not $played20 -or (Count-Players) -ne 1 -or [string]::IsNullOrEmpty($title20)) { $ok = $false }
foreach ($p in $started) { if (-not $p.HasExited) { Stop-Started @($p.Id) } }
Stop-Started @($p4.Id)
Start-Sleep -Milliseconds 500

Trace '=== BEFORE: main whole tree'
Reset-Config
$b1 = Start-Player $BeforeBinary @() 'before-first'
$berr = "$OutDir\logs\before-first.err.log"
$bUi = Wait-TextAfter $berr 0 'ui_state' 25
Start-Sleep -Seconds 1
$b2 = Start-Player $BeforeBinary @($oneSong) 'before-one'
Start-Sleep -Seconds 2
$b3 = Start-Player $BeforeBinary @() 'before-empty'
Start-Sleep -Seconds 1
$beforeCount = Count-Players
$beforeIds = @($b1.Id, $b2.Id, $b3.Id)
Trace "before ui=$bUi count=$beforeCount pids=$($beforeIds -join ',')"
if ($beforeCount -gt 1) { Trace 'BEFORE RESULT: RED (later starts are their own players)' } else { Trace 'BEFORE RESULT: UNEXPECTED'; $ok = $false }
Stop-Started $beforeIds
Start-Sleep -Milliseconds 500

if ($ok) { Trace 'TRIAL RESULT: PASS' } else { Trace 'TRIAL RESULT: FAIL' }
if (-not $ok) { exit 1 }
