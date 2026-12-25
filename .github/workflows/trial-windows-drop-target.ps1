param(
  [Parameter(Mandatory=$true)][string]$AfterBinary,
  [Parameter(Mandatory=$true)][string]$OutDir
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class WinTool {
  delegate bool EnumProc(IntPtr hwnd, IntPtr param);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr param);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr hwnd, StringBuilder buf, int max);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr hwnd, StringBuilder buf, int max);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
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
  public static bool HasVisibleWindow(uint target) {
    bool found = false;
    EnumWindows(delegate(IntPtr hwnd, IntPtr param) {
      uint pid; GetWindowThreadProcessId(hwnd, out pid);
      if (pid == target && IsWindowVisible(hwnd)) { found = true; return false; }
      return true;
    }, IntPtr.Zero);
    return found;
  }
}
"@
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class ShellInvoke {
  [ComImport, InterfaceType(ComInterfaceType.InterfaceIsIUnknown), Guid("000214E6-0000-0000-C000-000000000046")]
  interface IShellFolder {
    [PreserveSig] int ParseDisplayName(IntPtr hwnd, IntPtr pbc, IntPtr pszDisplayName, IntPtr pchEaten, out IntPtr ppidl, ref uint pdwAttributes);
    [PreserveSig] int EnumObjects(IntPtr hwnd, uint grfFlags, out IntPtr ppenumIDList);
    [PreserveSig] int BindToObject(IntPtr pidl, IntPtr pbc, ref Guid riid, out IntPtr ppv);
    [PreserveSig] int BindToStorage(IntPtr pidl, IntPtr pbc, ref Guid riid, out IntPtr ppv);
    [PreserveSig] int CompareIDs(IntPtr lParam, IntPtr pidl1, IntPtr pidl2);
    [PreserveSig] int CreateViewObject(IntPtr hwndOwner, ref Guid riid, out IntPtr ppv);
    [PreserveSig] int GetAttributesOf(uint cidl, IntPtr apidl, ref uint rgfInOut);
    [PreserveSig] int GetUIObjectOf(IntPtr hwndOwner, uint cidl, [MarshalAs(UnmanagedType.LPArray, SizeParamIndex=1)] IntPtr[] apidl, ref Guid riid, IntPtr rgfReserved, out IntPtr ppv);
    [PreserveSig] int GetDisplayNameOf(IntPtr pidl, uint uFlags, out IntPtr pName);
    [PreserveSig] int SetNameOf(IntPtr hwnd, IntPtr pidl, IntPtr pszName, uint uFlags, out IntPtr ppidlOut);
  }
  [StructLayout(LayoutKind.Sequential)]
  struct POINT { public int X; public int Y; }
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
  struct CMINVOKECOMMANDINFOEX {
    public uint cbSize;
    public uint fMask;
    public IntPtr hwnd;
    public IntPtr lpVerb;
    public IntPtr lpParameters;
    public IntPtr lpDirectory;
    public int nShow;
    public uint dwHotKey;
    public IntPtr hIcon;
    public IntPtr lpTitle;
    public IntPtr lpVerbW;
    public IntPtr lpParametersW;
    public IntPtr lpDirectoryW;
    public IntPtr lpTitleW;
    public POINT ptInvoke;
  }
  [ComImport, InterfaceType(ComInterfaceType.InterfaceIsIUnknown), Guid("000214E4-0000-0000-C000-000000000046")]
  interface IContextMenu {
    [PreserveSig] int QueryContextMenu(IntPtr hmenu, uint indexMenu, uint idCmdFirst, uint idCmdLast, uint uFlags);
    [PreserveSig] int InvokeCommand(ref CMINVOKECOMMANDINFOEX pici);
    [PreserveSig] int GetCommandString(UIntPtr idCmd, uint uType, IntPtr pReserved, IntPtr pszName, uint cchMax);
  }
  [DllImport("shell32.dll", CharSet=CharSet.Unicode)] static extern IntPtr ILCreateFromPathW(string path);
  [DllImport("shell32.dll")] static extern void ILFree(IntPtr pidl);
  [DllImport("shell32.dll")] static extern int SHBindToParent(IntPtr pidl, ref Guid riid, out IntPtr ppv, out IntPtr ppidlLast);
  [DllImport("user32.dll")] static extern IntPtr CreatePopupMenu();
  [DllImport("user32.dll")] static extern bool DestroyMenu(IntPtr hmenu);

  public static void OpenMany(string[] files) {
    Guid iidFolder = new Guid("000214E6-0000-0000-C000-000000000046");
    List<IntPtr> keep = new List<IntPtr>();
    List<IntPtr> children = new List<IntPtr>();
    IShellFolder folder = null;
    try {
      for (int i = 0; i < files.Length; i++) {
        IntPtr pidl = ILCreateFromPathW(files[i]);
        if (pidl == IntPtr.Zero) throw new Exception("ILCreateFromPathW failed: " + files[i]);
        keep.Add(pidl);
        IntPtr parentPtr;
        IntPtr child;
        int hr = SHBindToParent(pidl, ref iidFolder, out parentPtr, out child);
        if (hr < 0) Marshal.ThrowExceptionForHR(hr);
        if (folder == null) {
          folder = (IShellFolder)Marshal.GetObjectForIUnknown(parentPtr);
        } else {
          Marshal.Release(parentPtr);
        }
        children.Add(child);
      }
      Guid iidMenu = new Guid("000214E4-0000-0000-C000-000000000046");
      IntPtr menuPtr;
      int hrGet = folder.GetUIObjectOf(IntPtr.Zero, (uint)children.Count, children.ToArray(), ref iidMenu, IntPtr.Zero, out menuPtr);
      if (hrGet < 0) Marshal.ThrowExceptionForHR(hrGet);
      IContextMenu menu = (IContextMenu)Marshal.GetObjectForIUnknown(menuPtr);
      try {
        IntPtr hmenu = CreatePopupMenu();
        int hrQuery = menu.QueryContextMenu(hmenu, 0, 1, 0x7fff, 0x00000004);
        DestroyMenu(hmenu);
        if (hrQuery < 0) Marshal.ThrowExceptionForHR(hrQuery);
        CMINVOKECOMMANDINFOEX info = new CMINVOKECOMMANDINFOEX();
        info.cbSize = (uint)Marshal.SizeOf(typeof(CMINVOKECOMMANDINFOEX));
        info.fMask = 0x00004000;
        info.nShow = 1;
        IntPtr verbAnsi = Marshal.StringToHGlobalAnsi("open");
        IntPtr verbWide = Marshal.StringToHGlobalUni("open");
        try {
          info.lpVerb = verbAnsi;
          info.lpVerbW = verbWide;
          int hrInvoke = menu.InvokeCommand(ref info);
          if (hrInvoke < 0) Marshal.ThrowExceptionForHR(hrInvoke);
        } finally {
          Marshal.FreeHGlobal(verbAnsi);
          Marshal.FreeHGlobal(verbWide);
        }
      } finally {
        Marshal.ReleaseComObject(menu);
      }
    } finally {
      if (folder != null) Marshal.ReleaseComObject(folder);
      foreach (IntPtr pidl in keep) ILFree(pidl);
    }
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
}
function Seed-Session([bool]$autoPlay) {
  $dir = "$env:APPDATA\monochromatic\musicplayer\config"
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  $auto = if ($autoPlay) { 'true' } else { 'false' }
  $json = '{"position_secs":0.0,"playback_mode":"in_order","auto_play_on_select":' + $auto + '}'
  [System.IO.File]::WriteAllText("$dir\session.json", $json)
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
function Wait-TextAfter([string]$file, [int]$afterLine, [string]$pattern, [int]$seconds) {
  $until = (Get-Date).AddSeconds($seconds)
  while ((Get-Date) -lt $until) {
    if (Test-Path $file) {
      $hit = Select-String -Path $file -Pattern $pattern -ErrorAction SilentlyContinue | Where-Object { $_.LineNumber -gt $afterLine } | Select-Object -First 1
      if ($hit) { return $true }
    }
    Start-Sleep -Milliseconds 20
  }
  return $false
}
function LineCount([string]$file) {
  if (Test-Path $file) { return @(Get-Content $file -ErrorAction SilentlyContinue).Count }
  return 0
}
function Count-Players { return @(Get-Process music-player -ErrorAction SilentlyContinue).Count }
function Stop-Started([int[]]$ids) { foreach ($id in $ids) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue } }
function Make-Songs([string]$folder, [int]$count) {
  New-Item -ItemType Directory -Force -Path $folder | Out-Null
  $rate = 8000; $channels = 1; $bits = 16; $seconds = 2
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
function Register-Player([string]$binary) {
  $clsid = '{8F3B0F9E-6A5C-4D7E-9B35-2C4A7D1E6F20}'
  $base = 'HKCU:\Software\Classes'
  $prog = "$base\Monochromatic.MusicPlayer.Song"
  New-Item -Force -Path "$base\CLSID\$clsid" | Out-Null
  Set-ItemProperty -Path "$base\CLSID\$clsid" -Name '(default)' -Value 'Music Player Drop Target'
  New-Item -Force -Path "$base\CLSID\$clsid\LocalServer32" | Out-Null
  Set-ItemProperty -Path "$base\CLSID\$clsid\LocalServer32" -Name '(default)' -Value "`"$binary`" -Embedding"
  New-Item -Force -Path $prog | Out-Null
  Set-ItemProperty -Path $prog -Name '(default)' -Value 'Song'
  New-Item -Force -Path "$prog\shell\open\command" | Out-Null
  Set-ItemProperty -Path "$prog\shell\open\command" -Name '(default)' -Value "`"$binary`" `"%1`""
  New-Item -Force -Path "$prog\shell\open\DropTarget" | Out-Null
  Set-ItemProperty -Path "$prog\shell\open\DropTarget" -Name 'CLSID' -Value $clsid
  New-Item -Force -Path "$base\.wav" | Out-Null
  Set-ItemProperty -Path "$base\.wav" -Name '(default)' -Value 'Monochromatic.MusicPlayer.Song'
  Remove-Item -Force -Recurse 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.wav\UserChoice' -ErrorAction SilentlyContinue
  Trace "registered $clsid -> `"$binary`" -Embedding"
}
function Names-In-Line([string]$line) {
  $found = [regex]::Matches($line, 'song \d\d\.wav')
  return @($found | ForEach-Object { $_.Value })
}

$songsDir = 'C:\trial-drop\songs'
Make-Songs $songsDir 20
$ordered = @(19..0 | ForEach-Object { Join-Path $songsDir ('song {0:D2}.wav' -f $_) })
$expectedNames = @(19..0 | ForEach-Object { 'song {0:D2}.wav' -f $_ })
$ok = $true
Trace "after version: $(& $AfterBinary --version 2>&1 | Out-String)"
Register-Player $AfterBinary
New-Item -ItemType Directory -Force -Path "$OutDir\logs" | Out-Null

Trace '=== AFTER: -Embedding with nobody calling ends and opens no window'
Reset-Config
$emb = Start-Player $AfterBinary @('-Embedding') 'embedding-nobody'
$windowSeen = $false
$waitUntil = (Get-Date).AddSeconds(40)
while ((Get-Date) -lt $waitUntil) {
  if (-not $emb.HasExited) {
    if ([WinTool]::HasVisibleWindow([uint32]$emb.Id)) { $windowSeen = $true }
  }
  if ($emb.HasExited) { break }
  Start-Sleep -Milliseconds 100
}
$exitedEmb = $emb.HasExited
$codeEmb = if ($exitedEmb) { $emb.ExitCode } else { -999 }
Trace "embedding-nobody exited=$exitedEmb code=$codeEmb windowSeen=$windowSeen"
if (-not $exitedEmb -or $codeEmb -ne 0 -or $windowSeen) { $ok = $false }
if (-not $exitedEmb) { Stop-Started @($emb.Id) }

Trace '=== AFTER: DropTarget with player closed'
Reset-Config
Seed-Session $true
$sw = [System.Diagnostics.Stopwatch]::StartNew()
[ShellInvoke]::OpenMany($ordered)
$title = ''
$pidClosed = 0
$until = (Get-Date).AddSeconds(30)
while ((Get-Date) -lt $until) {
  $procs = @(Get-Process music-player -ErrorAction SilentlyContinue)
  if ($procs.Count -ge 1 -and $pidClosed -eq 0) { $pidClosed = $procs[0].Id }
  if ($pidClosed -ne 0) {
    $t = [WinTool]::MainTitle([uint32]$pidClosed)
    if ($t -ne '' -and $t -ne 'Music Player') { $title = $t; break }
  }
  Start-Sleep -Milliseconds 20
}
$sw.Stop()
$closedMs = $sw.ElapsedMilliseconds
Start-Sleep -Milliseconds 500
$closedCount = Count-Players
Trace "drop-target-closed count=$closedCount pid=$pidClosed title='$title' firstSongMs=$closedMs"
if ($closedCount -ne 1 -or $title -notmatch '19') { $ok = $false }
Stop-Started @($pidClosed)
Start-Sleep -Milliseconds 500

Trace '=== AFTER: DropTarget with player running'
Reset-Config
Seed-Session $false
$run = Start-Player $AfterBinary @() 'after-running'
$errRun = "$OutDir\logs\after-running.err.log"
$uiRun = Wait-TextAfter $errRun 0 'ui_state' 25
$served = Wait-TextAfter $errRun 0 'the running player serves the drop target class' 10
Start-Sleep -Milliseconds 300
$before = LineCount $errRun
$sw = [System.Diagnostics.Stopwatch]::StartNew()
[ShellInvoke]::OpenMany($ordered)
$nowPlaying = $false
$until = (Get-Date).AddSeconds(20)
while ((Get-Date) -lt $until) {
  if (Test-Path $errRun) {
    $hit = Select-String -Path $errRun -Pattern 'now playing emitted name=song 19\.wav' -ErrorAction SilentlyContinue | Where-Object { $_.LineNumber -gt $before } | Select-Object -First 1
    if ($hit) { $nowPlaying = $true; break }
  }
  Start-Sleep -Milliseconds 10
}
$sw.Stop()
$runningMs = $sw.ElapsedMilliseconds
$received = Wait-TextAfter $errRun $before 'the running player took songs from a later start.*files=20' 5
$droppedLine = Select-String -Path $errRun -Pattern 'a dropped selection arrived in one call' -ErrorAction SilentlyContinue | Where-Object { $_.LineNumber -gt $before }
$listLine = Select-String -Path $errRun -Pattern 'the running player took songs from a later start.*files=20' -ErrorAction SilentlyContinue | Where-Object { $_.LineNumber -gt $before } | Select-Object -First 1
$names = if ($listLine) { Names-In-Line $listLine.Line } else { @() }
$orderOk = ($names.Count -eq $expectedNames.Count)
if ($orderOk) { for ($i = 0; $i -lt $names.Count; $i++) { if ($names[$i] -ne $expectedNames[$i]) { $orderOk = $false } } }
$runningCount = Count-Players
Trace "drop-target-running count=$runningCount ui=$uiRun served=$served droppedCalls=$($droppedLine.Count) received=$received orderOk=$orderOk nowPlaying=$nowPlaying firstSongMs=$runningMs"
Show-Log $errRun 'a dropped selection arrived in one call|the running player took songs|now playing emitted' $before 6
if ($runningCount -ne 1 -or -not $served -or $droppedLine.Count -ne 1 -or -not $received -or -not $orderOk -or -not $nowPlaying) { $ok = $false }

Trace '=== AFTER: plain command with player running, twenty processes'
$before = LineCount $errRun
$sw = [System.Diagnostics.Stopwatch]::StartNew()
$started = @()
foreach ($song in $ordered) { $started += Start-Player $AfterBinary @($song) ('plain-run-' + [System.IO.Path]::GetFileNameWithoutExtension($song)) }
$plainRunPlaying = $false
$until = (Get-Date).AddSeconds(25)
while ((Get-Date) -lt $until) {
  if (Test-Path $errRun) {
    $hit = Select-String -Path $errRun -Pattern 'now playing emitted' -ErrorAction SilentlyContinue | Where-Object { $_.LineNumber -gt $before } | Select-Object -First 1
    if ($hit) { $plainRunPlaying = $true; break }
  }
  Start-Sleep -Milliseconds 10
}
$sw.Stop()
$plainRunMs = $sw.ElapsedMilliseconds
foreach ($p in $started) { if (-not $p.WaitForExit(20000)) { Stop-Started @($p.Id) } }
Start-Sleep -Milliseconds 500
$plainRunLists = @(Select-String -Path $errRun -Pattern 'the running player took songs from a later start' -ErrorAction SilentlyContinue | Where-Object { $_.LineNumber -gt $before })
$plainRunCount = Count-Players
Trace "plain-run count=$plainRunCount lists=$($plainRunLists.Count) nowPlaying=$plainRunPlaying firstSongMs=$plainRunMs"
Show-Log $errRun 'the running player took songs|now playing emitted' $before 4
if ($plainRunCount -ne 1 -or -not $plainRunPlaying) { $ok = $false }
Stop-Started @($run.Id)
Start-Sleep -Milliseconds 500

Trace '=== AFTER: plain command with player closed, twenty processes'
Reset-Config
Seed-Session $true
$sw = [System.Diagnostics.Stopwatch]::StartNew()
$started = @()
foreach ($song in $ordered) { $started += Start-Player $AfterBinary @($song) ('plain-closed-' + [System.IO.Path]::GetFileNameWithoutExtension($song)) }
$plainClosedTitle = ''
$plainClosedPid = 0
$until = (Get-Date).AddSeconds(40)
while ((Get-Date) -lt $until) {
  foreach ($p in $started) {
    if (-not $p.HasExited) {
      $t = [WinTool]::MainTitle([uint32]$p.Id)
      if ($t -ne '' -and $t -ne 'Music Player') { $plainClosedTitle = $t; $plainClosedPid = $p.Id; break }
    }
  }
  if ($plainClosedTitle -ne '') { break }
  Start-Sleep -Milliseconds 20
}
$sw.Stop()
$plainClosedMs = $sw.ElapsedMilliseconds
$counts = @()
foreach ($p in $started) {
  if (-not $p.WaitForExit(20000)) { $counts += $p.Id }
}
$plainClosedCount = Count-Players
Trace "plain-closed count=$plainClosedCount pid=$plainClosedPid title='$plainClosedTitle' firstSongMs=$plainClosedMs"
if ($plainClosedCount -ne 1 -or $plainClosedTitle -eq '') { $ok = $false }
Stop-Started @($plainClosedPid)

Trace '=== AFTER: plain command start still works with one song'
Reset-Config
$plain = Start-Player $AfterBinary @($ordered[0]) 'plain-one'
$errPlain = "$OutDir\logs\plain-one.err.log"
$plainUi = Wait-TextAfter $errPlain 0 'ui_state' 25
$plainPlayed = Wait-TextAfter $errPlain 0 'now playing emitted name=song 19\.wav' 15
Trace "plain-one ui=$plainUi played=$plainPlayed"
if (-not $plainUi -or -not $plainPlayed) { $ok = $false }
Stop-Started @($plain.Id)

if ($ok) { Trace 'TRIAL RESULT: PASS' } else { Trace 'TRIAL RESULT: FAIL' }
if (-not $ok) { exit 1 }
