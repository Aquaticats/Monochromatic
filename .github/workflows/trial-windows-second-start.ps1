param(
  [Parameter(Mandatory=$true)][string]$AfterBinary,
  [string]$BeforeBinary = '',
  [Parameter(Mandatory=$true)][string]$OutDir
)
$ErrorActionPreference = 'Continue'
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class StartTool {
  delegate bool EnumProc(IntPtr hwnd, IntPtr param);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr param);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr hwnd, StringBuilder buf, int max);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr hwnd, StringBuilder buf, int max);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
  public static string List(uint target) {
    StringBuilder sb = new StringBuilder();
    int index = 0;
    EnumWindows(delegate(IntPtr hwnd, IntPtr param) {
      uint pid;
      GetWindowThreadProcessId(hwnd, out pid);
      if (pid == target) {
        StringBuilder cls = new StringBuilder(256);
        StringBuilder title = new StringBuilder(512);
        GetClassNameW(hwnd, cls, 256);
        GetWindowTextW(hwnd, title, 512);
        sb.AppendLine(String.Format("  win[{0}] hwnd=0x{1:X} class='{2}' title='{3}' visible={4}",
          index, hwnd.ToInt64(), cls.ToString(), title.ToString(), IsWindowVisible(hwnd)));
        index++;
      }
      return true;
    }, IntPtr.Zero);
    return sb.ToString();
  }
  public static int MainWindowCount(uint target) {
    int count = 0;
    EnumWindows(delegate(IntPtr hwnd, IntPtr param) {
      uint pid;
      GetWindowThreadProcessId(hwnd, out pid);
      if (pid != target) return true;
      StringBuilder cls = new StringBuilder(256);
      StringBuilder title = new StringBuilder(512);
      GetClassNameW(hwnd, cls, 256);
      GetWindowTextW(hwnd, title, 512);
      if (IsWindowVisible(hwnd) && cls.ToString() == "Window Class" && title.Length > 0) count++;
      return true;
    }, IntPtr.Zero);
    return count;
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
function Start-Player([string]$binary, [AllowEmptyCollection()][string[]]$arguments, [string]$name) {
  $out = "$OutDir\logs\$name.out.log"
  $err = "$OutDir\logs\$name.err.log"
  Remove-Item -Force $out,$err -ErrorAction SilentlyContinue
  $env:RUST_LOG = 'debug'
  $common = @{ FilePath = $binary; RedirectStandardOutput = $out; RedirectStandardError = $err; PassThru = $true }
  if ($arguments.Count -gt 0) { $p = Start-Process @common -ArgumentList $arguments } else { $p = Start-Process @common }
  Trace "started $name pid=$($p.Id) args=$($arguments -join ' ')"
  return $p
}
function Wait-Text([string]$file, [string]$pattern, [int]$seconds) {
  return Wait-TextAfter $file 0 $pattern $seconds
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
function Count-Players {
  return @(Get-Process music-player -ErrorAction SilentlyContinue).Count
}
function Player-Pids {
  return @(Get-Process music-player -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
}
function Make-Songs([string]$folder, [int]$count) {
  New-Item -ItemType Directory -Force -Path $folder | Out-Null
  $rate = 8000; $channels = 1; $bits = 16; $seconds = 10
  $dataSize = [int64]($rate * $channels * ($bits / 8) * $seconds)
  for ($i = 0; $i -lt $count; $i++) {
    $name = 'song {0:D2}.wav' -f $i
    $path = Join-Path $folder $name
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
function Stop-Started([int[]]$ids) {
  foreach ($id in $ids) {
    Stop-Process -Id $id -Force -ErrorAction SilentlyContinue
  }
}
$oneDir = 'C:\trial-second-start\one'
Make-Songs $oneDir 1
$oneSong = Join-Path $oneDir 'song 00.wav'
$music = 'C:\trial-second-start\many'
Make-Songs $music 20
$songs = @(Get-ChildItem $music -Filter '*.wav' | Sort-Object Name | ForEach-Object { $_.FullName })
Trace "after binary version: $(& $AfterBinary --version 2>&1 | Out-String)"

Trace '=== AFTER: first start'
Reset-Config
$p1 = Start-Player $AfterBinary @() 'after-first'
$err1 = "$OutDir\logs\after-first.err.log"
Trace "after-first ui_state=$((Wait-Text $err1 'ui_state' 25))"
Start-Sleep -Seconds 2
$alive1 = -not $p1.HasExited
$main1 = [StartTool]::MainWindowCount([uint32]$p1.Id)
Trace "after-first alive=$alive1 count=$(Count-Players) mainWindows=$main1 pid=$($p1.Id)"
Trace 'after-first windows:'
[StartTool]::List([uint32]$p1.Id) -split "`n" | Where-Object { $_ -ne '' } | ForEach-Object { Trace $_ }

Trace '=== AFTER: second start without songs'
$beforeLines = @(Get-Content $err1 -ErrorAction SilentlyContinue).Count
$p2 = Start-Player $AfterBinary @() 'after-empty'
$exited2 = $p2.WaitForExit(15000)
$code2 = if ($exited2) { $p2.ExitCode } else { -999 }
$handed0 = Wait-TextAfter $err1 $beforeLines 'the running player was asked to come forward' 10
Trace "after-empty exited=$exited2 code=$code2 count=$(Count-Players) mainWindows=$([StartTool]::MainWindowCount([uint32]$p1.Id)) handed0=$handed0"
if (-not $exited2) { Stop-Started @($p2.Id) }

Trace '=== AFTER: second start with one song'
$beforeOne = @(Get-Content $err1 -ErrorAction SilentlyContinue).Count
$p3 = Start-Player $AfterBinary @($oneSong) 'after-one'
$exited3 = $p3.WaitForExit(15000)
$code3 = if ($exited3) { $p3.ExitCode } else { -999 }
$handed1 = Wait-TextAfter $err1 $beforeOne 'the running player took songs from a later start.*files=1' 10
$played0 = Wait-TextAfter $err1 $beforeOne 'now playing emitted name=song 00\.wav' 15
$queued1 = Wait-TextAfter $err1 $beforeOne 'queue applied; the library rows are projected next.*names=1' 15
Trace "after-one exited=$exited3 code=$code3 count=$(Count-Players) mainWindows=$([StartTool]::MainWindowCount([uint32]$p1.Id)) handed1=$handed1 played0=$played0 queued1=$queued1"
if (-not $exited3) { Stop-Started @($p3.Id) }
Select-String -Path $err1 -Pattern 'the running player took songs|now playing emitted|queue applied|ui_state' -ErrorAction SilentlyContinue | Select-Object -Last 8 | ForEach-Object { Trace "  log $($_.Line)" }

Trace '=== AFTER: twenty songs opened together as twenty processes'
$beforeTwenty = @(Get-Content $err1 -ErrorAction SilentlyContinue).Count
$started = @()
foreach ($song in $songs) {
  $started += Start-Player $AfterBinary @($song) ("after-many-" + [System.IO.Path]::GetFileNameWithoutExtension($song))
}
Start-Sleep -Seconds 1
$exitedAll = $true
foreach ($p in $started) {
  if (-not $p.HasExited) { $exitedAll = $false }
}
$handed20 = Wait-TextAfter $err1 $beforeTwenty 'the running player took songs from a later start.*files=20' 15
$played20 = Wait-TextAfter $err1 $beforeTwenty 'now playing emitted name=song 00\.wav' 10
$queued20 = Wait-TextAfter $err1 $beforeTwenty 'queue applied; the library rows are projected next.*names=20' 15
Trace "after-twenty exitedAll=$exitedAll count=$(Count-Players) mainWindows=$([StartTool]::MainWindowCount([uint32]$p1.Id)) handed20=$handed20 played20=$played20 queued20=$queued20"
foreach ($p in $started) { if (-not $p.HasExited) { Stop-Started @($p.Id) } }
Select-String -Path $err1 -Pattern 'the running player took songs|now playing emitted|queue applied|ui_state' -ErrorAction SilentlyContinue | Select-Object -Last 20 | ForEach-Object { Trace "  log $($_.Line)" }

if (-not $alive1 -or $main1 -lt 1 -or -not $exited2 -or $code2 -ne 0 -or -not $handed0 -or -not $exited3 -or $code3 -ne 0 -or -not $handed1 -or -not $played0 -or -not $queued1 -or -not $exitedAll -or -not $handed20 -or -not $played20 -or -not $queued20) {
  Trace 'AFTER RESULT: FAIL'
} else {
  Trace 'AFTER RESULT: PASS'
}
Stop-Started @($p1.Id)
Start-Sleep -Milliseconds 500

if ($BeforeBinary -ne '') {
  Trace "before binary version: $(& $BeforeBinary --version 2>&1 | Out-String)"
  Trace '=== BEFORE: first start and three later starts'
  Reset-Config
  $b1 = Start-Player $BeforeBinary @() 'before-first'
  $berr = "$OutDir\logs\before-first.err.log"
  (Wait-Text $berr 'ui_state' 25) | Out-Null
  Start-Sleep -Seconds 2
  $b2 = Start-Player $BeforeBinary @() 'before-empty'
  Start-Sleep -Seconds 2
  $b3 = Start-Player $BeforeBinary @($oneSong) 'before-one'
  Start-Sleep -Seconds 2
  $b4 = Start-Player $BeforeBinary @($songs[0]) 'before-two'
  Start-Sleep -Seconds 2
  $b5 = Start-Player $BeforeBinary @($songs[1]) 'before-three'
  Start-Sleep -Seconds 2
  $beforePids = Player-Pids
  Trace "before count=$($beforePids.Count) pids=$($beforePids -join ',') firstMain=$([StartTool]::MainWindowCount([uint32]$b1.Id))"
  if ($beforePids.Count -gt 1) { Trace 'BEFORE RESULT: RED (later starts made their own players)' } else { Trace 'BEFORE RESULT: UNEXPECTED' }
  Stop-Started @($b1.Id, $b2.Id, $b3.Id, $b4.Id, $b5.Id)
}
Write-Output 'trial done'
