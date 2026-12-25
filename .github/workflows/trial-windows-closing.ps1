param(
  [Parameter(Mandatory=$true)][string]$Binary,
  [Parameter(Mandatory=$true)][string]$OutDir
)
$ErrorActionPreference = 'Continue'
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
  [DllImport("user32.dll")] static extern bool IsWindowEnabled(IntPtr hwnd);
  [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr hwnd, uint cmd);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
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
        IntPtr owner = GetWindow(hwnd, 4);
        sb.AppendLine(String.Format("  win[{0}] hwnd=0x{1:X} class='{2}' title='{3}' visible={4} enabled={5} owner=0x{6:X}",
          index, hwnd.ToInt64(), cls.ToString(), title.ToString(), IsWindowVisible(hwnd), IsWindowEnabled(hwnd), owner.ToInt64()));
        index++;
      }
      return true;
    }, IntPtr.Zero);
    return sb.ToString();
  }
  public static int CloseMain(uint target) {
    int count = 0;
    EnumWindows(delegate(IntPtr hwnd, IntPtr param) {
      uint pid;
      GetWindowThreadProcessId(hwnd, out pid);
      if (pid != target) return true;
      StringBuilder cls = new StringBuilder(256);
      StringBuilder title = new StringBuilder(512);
      GetClassNameW(hwnd, cls, 256);
      GetWindowTextW(hwnd, title, 512);
      if (IsWindowVisible(hwnd) && cls.ToString() == "Window Class" && title.Length > 0) {
        PostMessageW(hwnd, 0x0010, IntPtr.Zero, IntPtr.Zero);
        count++;
      }
      return true;
    }, IntPtr.Zero);
    return count;
  }
  public static int CloseAll(uint target) {
    int count = 0;
    EnumWindows(delegate(IntPtr hwnd, IntPtr param) {
      uint pid;
      GetWindowThreadProcessId(hwnd, out pid);
      if (pid == target) {
        PostMessageW(hwnd, 0x0010, IntPtr.Zero, IntPtr.Zero);
        count++;
      }
      return true;
    }, IntPtr.Zero);
    return count;
  }
}
"@
function Trace([string]$m) {
  $line = "$(Get-Date -Format 'HH:mm:ss.fff') $m"
  Write-Host $line
  Add-Content -Path "$OutDir\trace.txt" -Value $line -Encoding utf8
}
function Reset-Config {
  Get-Process music-player -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
  Start-Sleep -Milliseconds 500
  Remove-Item -Force -Recurse "$env:APPDATA\monochromatic\musicplayer" -ErrorAction SilentlyContinue
}
function Seed-Session([string]$root, [string]$selected) {
  $dir = "$env:APPDATA\monochromatic\musicplayer\config"
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  $escaped = $root -replace '\\','\\'
  if ([string]::IsNullOrEmpty($selected)) {
    $json = '{"source_root":"' + $escaped + '","position_secs":0.0,"playback_mode":"InOrder","auto_play_on_select":true}'
  } else {
    $sel = $selected -replace '\\','\\'
    $json = '{"source_root":"' + $escaped + '","selected":"' + $sel + '","position_secs":0.0,"playback_mode":"InOrder","auto_play_on_select":true}'
  }
  $json | Set-Content "$dir\session.json" -Encoding ascii
}
function Start-Player([AllowEmptyCollection()][string[]]$arguments, [string]$name) {
  $out = "$OutDir\$name.out.log"
  $err = "$OutDir\$name.err.log"
  Remove-Item -Force $out,$err -ErrorAction SilentlyContinue
  $env:RUST_LOG = 'debug'
  $common = @{ FilePath = $Binary; RedirectStandardOutput = $out; RedirectStandardError = $err; PassThru = $true }
  if ($arguments.Count -gt 0) { $p = Start-Process @common -ArgumentList $arguments } else { $p = Start-Process @common }
  Trace "started $name pid=$($p.Id) args=$($arguments -join ' ')"
  return $p
}
function Wait-Text([string]$file, [string]$pattern, [int]$seconds) {
  $until = (Get-Date).AddSeconds($seconds)
  while ((Get-Date) -lt $until) {
    if (Test-Path $file) {
      $hit = Select-String -Path $file -Pattern $pattern -ErrorAction SilentlyContinue | Select-Object -First 1
      if ($hit) { return $true }
    }
    Start-Sleep -Milliseconds 300
  }
  return $false
}
function Last-Lines([string]$file, [int]$count) {
  if (-not (Test-Path $file)) { return }
  Get-Content $file -Tail $count -ErrorAction SilentlyContinue | ForEach-Object { Trace "  log $_" }
}
function Run-Scenario([string]$name, [AllowEmptyCollection()][string[]]$arguments, [string]$seedRoot, [string]$seedSelected, [bool]$fresh, [string]$closeMode) {
  Trace "=== scenario $name fresh=$fresh args=$($arguments -join ' ') close=$closeMode"
  if ($fresh) { Reset-Config } else { Get-Process music-player -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 500 }
  if (-not [string]::IsNullOrEmpty($seedRoot)) { Seed-Session $seedRoot $seedSelected }
  $err = "$OutDir\$name.err.log"
  $p = Start-Player $arguments $name
  Wait-Text $err 'ui_state' 20 | Out-Null
  Start-Sleep -Seconds 4
  $dead = $p.HasExited
  Trace "$name before-close exited=$dead"
  Trace "$name windows before:"
  [WinTool]::List([uint32]$p.Id) -split "`n" | Where-Object { $_ -ne '' } | ForEach-Object { Trace $_ }
  Trace "$name notification lines:"
  Select-String -Path $err -Pattern 'windows_notification_registration|state_and_event_notification::worker|controller_lost_output|"playing":' -ErrorAction SilentlyContinue | Select-Object -Last 5 | ForEach-Object { Trace "  nl $($_.Line)" }
  if (-not $dead) {
    if ($closeMode -eq 'main') {
      $sent = [WinTool]::CloseMain([uint32]$p.Id)
      Trace "$name closed main sent=$sent"
    } else {
      $sent = [WinTool]::CloseAll([uint32]$p.Id)
      Trace "$name closed all sent=$sent"
    }
    if ($p.WaitForExit(12000)) {
      Trace "$name RESULT exited code=$($p.ExitCode)"
    } else {
      Trace "$name RESULT still-alive after 12s"
      Trace "$name windows after close:"
      [WinTool]::List([uint32]$p.Id) -split "`n" | Where-Object { $_ -ne '' } | ForEach-Object { Trace $_ }
      Trace "$name last log lines:"
      Last-Lines $err 12
      Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
      Start-Sleep -Milliseconds 500
    }
  }
}
$work = 'C:\trial'
$music = "$work\music"
New-Item -ItemType Directory -Force -Path $music | Out-Null
$rate = 8000; $channels = 1; $bits = 16; $seconds = 30
$dataSize = [int64]($rate * $channels * ($bits / 8) * $seconds)
foreach ($song in @('01 Alpha tide.wav','02 Bravo meadow.wav','03 Copper harbor.wav')) {
  $path = Join-Path $music $song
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
Trace "binary version: $(& $Binary --version 2>&1 | Out-String)"
Run-Scenario '1-fresh-playing-main' @($music,'--start-playing') $music '' $true 'main'
Run-Scenario '2-kept-playing-main' @($music,'--start-playing') '' '' $false 'main'
Run-Scenario '3-fresh-playing-all' @($music,'--start-playing') $music '' $true 'all'
Run-Scenario '4-kept-playing-all' @($music,'--start-playing') '' '' $false 'all'
Run-Scenario '5-fresh-folder-only-main' @($music) $music '' $true 'main'
Run-Scenario '6-kept-folder-only-main' @($music) '' '' $false 'main'
Run-Scenario '7-paused-restored-main' @() $music '01 Alpha tide.wav' $true 'main'
Run-Scenario '8-no-folder-main' @() '' '' $true 'main'
Write-Output 'closing done'
