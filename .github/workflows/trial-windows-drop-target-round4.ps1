param(
  [Parameter(Mandatory=$true)][string]$BranchSetup,
  [Parameter(Mandatory=$true)][string]$MainSetup,
  [Parameter(Mandatory=$true)][string]$OutDir
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path "$OutDir\logs","$OutDir\shots" | Out-Null
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public static class WinTool {
  delegate bool EnumProc(IntPtr hwnd, IntPtr param);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr param);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr hwnd, StringBuilder buf, int max);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr hwnd, StringBuilder buf, int max);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr hwnd, int cmd);
  [DllImport("user32.dll")] static extern bool IsIconic(IntPtr hwnd);
  [DllImport("shell32.dll")] static extern void SHChangeNotify(int eventId, uint flags, IntPtr item1, IntPtr item2);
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
  public static bool MainForeground(uint target) {
    IntPtr hwnd = MainHandle(target);
    return hwnd != IntPtr.Zero && GetForegroundWindow() == hwnd;
  }
  public static bool MainMinimized(uint target) {
    IntPtr hwnd = MainHandle(target);
    return hwnd != IntPtr.Zero && IsIconic(hwnd);
  }
  public static bool MinimizeMain(uint target) {
    IntPtr hwnd = MainHandle(target);
    if (hwnd == IntPtr.Zero) return false;
    ShowWindow(hwnd, 6);
    return true;
  }
  public static void NotifyAssocChanged() { SHChangeNotify(0x08000000, 0, IntPtr.Zero, IntPtr.Zero); }
}

public sealed class ProcTracker {
  readonly string name;
  readonly HashSet<int> baseline = new HashSet<int>();
  readonly HashSet<int> seen = new HashSet<int>();
  Thread thread;
  volatile bool stop;
  public ProcTracker(string processName) {
    name = processName;
    foreach (var p in Process.GetProcessesByName(name)) baseline.Add(p.Id);
  }
  public void Start() {
    stop = false;
    thread = new Thread(delegate() {
      while (!stop) {
        try {
          foreach (var p in Process.GetProcessesByName(name)) {
            if (!baseline.Contains(p.Id)) { lock (seen) { seen.Add(p.Id); } }
          }
        } catch {}
        Thread.Sleep(5);
      }
    });
    thread.IsBackground = true;
    thread.Start();
  }
  public void Stop() { stop = true; if (thread != null) thread.Join(); }
  public int Count { get { lock (seen) { return seen.Count; } } }
  public int[] Pids { get { lock (seen) { return seen.ToArray(); } } }
}
"@
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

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
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
  struct SHELLEXECUTEINFOW {
    public uint cbSize;
    public uint fMask;
    public IntPtr hwnd;
    public string lpVerb;
    public string lpFile;
    public string lpParameters;
    public string lpDirectory;
    public int nShow;
    public IntPtr hInstApp;
    public IntPtr lpIDList;
    public string lpClass;
    public IntPtr hkeyClass;
    public uint dwHotKey;
    public IntPtr hIcon;
    public IntPtr hProcess;
  }
  [StructLayout(LayoutKind.Sequential)]
  struct DEFCONTEXTMENU {
    public IntPtr hwnd;
    public IntPtr pcmcb;
    public IntPtr pidlFolder;
    public IntPtr psf;
    public uint cidl;
    public IntPtr apidl;
    public IntPtr punkAssociationInfo;
    public uint cKeys;
    public IntPtr aKeys;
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
  [DllImport("shell32.dll")] static extern int SHCreateDefaultContextMenu(ref DEFCONTEXTMENU pdcm, ref Guid riid, out IntPtr ppv);
  [DllImport("user32.dll")] static extern IntPtr CreatePopupMenu();
  [DllImport("user32.dll")] static extern bool DestroyMenu(IntPtr hmenu);
  [DllImport("user32.dll")] static extern int GetMenuItemCount(IntPtr hmenu);
  [DllImport("user32.dll")] static extern uint GetMenuItemID(IntPtr hmenu, int pos);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetMenuStringW(IntPtr hmenu, uint item, StringBuilder text, int max, uint flags);
  [DllImport("shell32.dll", CharSet=CharSet.Unicode)] static extern bool ShellExecuteExW(ref SHELLEXECUTEINFOW info);
  [DllImport("advapi32.dll", CharSet=CharSet.Unicode)] static extern int RegOpenKeyExW(IntPtr hKey, string lpSubKey, uint ulOptions, uint samDesired, out IntPtr phkResult);
  [DllImport("advapi32.dll")] static extern int RegCloseKey(IntPtr hKey);
  [DllImport("ole32.dll")] static extern int CoInitializeEx(IntPtr reserved, uint coinit);
  [DllImport("ole32.dll")] static extern void CoUninitialize();

  static string Hex(int hr) { return "0x" + ((uint)hr).ToString("X8"); }

  static string OpenSelectionSta(string[] files) {
    Guid iidFolder = new Guid("000214E6-0000-0000-C000-000000000046");
    List<IntPtr> keep = new List<IntPtr>();
    List<IntPtr> children = new List<IntPtr>();
    IShellFolder folder = null;
    IntPtr folderPidl = IntPtr.Zero;
    IntPtr folderPtr = IntPtr.Zero;
    IntPtr hkey = IntPtr.Zero;
    IntPtr menuPtr = IntPtr.Zero;
    GCHandle childrenHandle = default(GCHandle);
    GCHandle keysHandle = default(GCHandle);
    try {
      for (int i = 0; i < files.Length; i++) {
        IntPtr pidl = ILCreateFromPathW(files[i]);
        if (pidl == IntPtr.Zero) return "fail; ILCreateFromPathW=null path=" + files[i];
        keep.Add(pidl);
        IntPtr parentPtr;
        IntPtr child;
        int hrBind = SHBindToParent(pidl, ref iidFolder, out parentPtr, out child);
        if (hrBind < 0) return "fail; SHBindToParent=" + Hex(hrBind);
        if (folder == null) {
          folder = (IShellFolder)Marshal.GetObjectForIUnknown(parentPtr);
        } else {
          Marshal.Release(parentPtr);
        }
        children.Add(child);
      }
      string folderPath = Path.GetDirectoryName(files[0]);
      folderPidl = ILCreateFromPathW(folderPath);
      folderPtr = Marshal.GetComInterfaceForObject(folder, typeof(IShellFolder));
      IntPtr[] childArray = children.ToArray();
      childrenHandle = GCHandle.Alloc(childArray, GCHandleType.Pinned);
      IntPtr[] keyArray = new IntPtr[] { IntPtr.Zero };
      keysHandle = GCHandle.Alloc(keyArray, GCHandleType.Pinned);
      int hrKey = RegOpenKeyExW(new IntPtr(unchecked((int)0x80000001)), @"Software\Classes\Monochromatic.MusicPlayer.Song", 0, 0x20019, out hkey);
      if (hrKey != 0) return "fail; RegOpenKeyEx=" + hrKey;
      keyArray[0] = hkey;
      DEFCONTEXTMENU dcm = new DEFCONTEXTMENU();
      dcm.hwnd = IntPtr.Zero;
      dcm.pcmcb = IntPtr.Zero;
      dcm.pidlFolder = folderPidl;
      dcm.psf = folderPtr;
      dcm.cidl = (uint)children.Count;
      dcm.apidl = childrenHandle.AddrOfPinnedObject();
      dcm.punkAssociationInfo = IntPtr.Zero;
      dcm.cKeys = 1;
      dcm.aKeys = keysHandle.AddrOfPinnedObject();
      Guid iidMenu = new Guid("000214E4-0000-0000-C000-000000000046");
      int hrMenu = SHCreateDefaultContextMenu(ref dcm, ref iidMenu, out menuPtr);
      if (hrMenu < 0) return "fail; SHCreateDefaultContextMenu=" + Hex(hrMenu);
      IContextMenu menu = (IContextMenu)Marshal.GetObjectForIUnknown(menuPtr);
      try {
        IntPtr hmenu = CreatePopupMenu();
        int hrQuery = menu.QueryContextMenu(hmenu, 0, 1, 0x7fff, 0x00000004);
        string verbs = "";
        int count = GetMenuItemCount(hmenu);
        for (int i = 0; i < count; i++) {
          uint id = GetMenuItemID(hmenu, i);
          StringBuilder text = new StringBuilder(256);
          GetMenuStringW(hmenu, (uint)i, text, 255, 0x400);
          if (verbs != "") verbs += ",";
          verbs += text.ToString();
        }
        DestroyMenu(hmenu);
        if (hrQuery < 0) return "fail; QueryContextMenu=" + Hex(hrQuery) + "; verbs=" + verbs;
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
          if (hrInvoke < 0) return "fail; get=" + Hex(hrMenu) + "; query=" + Hex(hrQuery) + "; invoke=" + Hex(hrInvoke) + "; verbs=" + verbs;
          return "ok; get=" + Hex(hrMenu) + "; query=" + Hex(hrQuery) + "; invoke=" + Hex(hrInvoke) + "; verbs=" + verbs;
        } finally {
          Marshal.FreeHGlobal(verbAnsi);
          Marshal.FreeHGlobal(verbWide);
        }
      } finally {
        Marshal.ReleaseComObject(menu);
        if (menuPtr != IntPtr.Zero) Marshal.Release(menuPtr);
      }
    } finally {
      if (keysHandle.IsAllocated) keysHandle.Free();
      if (childrenHandle.IsAllocated) childrenHandle.Free();
      if (hkey != IntPtr.Zero) RegCloseKey(hkey);
      if (folderPtr != IntPtr.Zero) Marshal.Release(folderPtr);
      if (folderPidl != IntPtr.Zero) ILFree(folderPidl);
      if (folder != null) Marshal.ReleaseComObject(folder);
      foreach (IntPtr pidl in keep) ILFree(pidl);
    }
  }

  public static string OpenSelection(string[] files) {
    string result = "fail; not run";
    Exception error = null;
    Thread th = new Thread(delegate() {
      int hr = CoInitializeEx(IntPtr.Zero, 2);
      try {
        result = OpenSelectionSta(files);
      } catch (Exception ex) {
        error = ex;
        result = "fail; " + ex.GetType().Name + ": " + ex.Message;
      } finally {
        if (hr >= 0) CoUninitialize();
      }
    });
    th.SetApartmentState(ApartmentState.STA);
    th.Start();
    th.Join();
    if (error != null) return result;
    return result;
  }

  public static string OpenWithClass(string path, string verb, string cls) {
    SHELLEXECUTEINFOW info = new SHELLEXECUTEINFOW();
    info.cbSize = (uint)Marshal.SizeOf(typeof(SHELLEXECUTEINFOW));
    info.fMask = 0x00000100 | 0x00000001;
    info.lpVerb = verb;
    info.lpFile = path;
    info.lpClass = cls;
    info.nShow = 1;
    if (!ShellExecuteExW(ref info)) {
      return "fail; ShellExecuteEx=" + Marshal.GetLastWin32Error();
    }
    return "ok; ShellExecuteEx";
  }
}
"@
function Screenshot([string]$path) {
  try {
  $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bmp = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  try {
    $g.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
  } finally {
    $g.Dispose()
    $bmp.Dispose()
  }
  } catch { Trace "screenshot failed: $($_.Exception.Message)" }
}
function Trace([string]$message) {
  $line = "$(Get-Date -Format 'HH:mm:ss.fff') $message"
  Write-Host $line
  Add-Content -Path "$OutDir\trace.txt" -Value $line -Encoding utf8
}
function Reset-Config {
  Remove-Item -Force -Recurse "$env:APPDATA\monochromatic\musicplayer" -ErrorAction SilentlyContinue
  Remove-Item -Force -Recurse "$env:LOCALAPPDATA\monochromatic\musicplayer\cache" -ErrorAction SilentlyContinue
}
function Stop-Players {
  foreach ($p in @(Get-Process music-player -ErrorAction SilentlyContinue)) {
    Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
  }
  Start-Sleep -Milliseconds 300
}
function Make-Wav([string]$path) {
  $fspath = if ($path.StartsWith('\\?\')) { $path } else { $path }
  $dir = [System.IO.Path]::GetDirectoryName($path.Replace('\\?\',''))
  [System.IO.Directory]::CreateDirectory($dir) | Out-Null
  $rate = 8000; $channels = 1; $bits = 16; $seconds = 2
  $dataSize = [int64]($rate * $channels * ($bits / 8) * $seconds)
  $target = if ($path.Length -ge 250) { "\\?\" + $path } else { $path }
  $fs = [System.IO.File]::Open($target, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write)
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
function Make-Fixtures {
  $root = 'C:\trial-r4'
  New-Item -ItemType Directory -Force -Path $root | Out-Null
  $dir20 = Join-Path $root 'songs20'
  New-Item -ItemType Directory -Force -Path $dir20 | Out-Null
  $names20 = @('song 00.wav', 'song 01 with space.wav', 'song 02 ümlaut.wav')
  for ($i = 3; $i -lt 19; $i++) { $names20 += ('song {0:D2}.wav' -f $i) }
  $longName = 'song 19 ' + ('a' * 240) + '.wav'
  $names20 += $longName
  $paths20 = @()
  foreach ($n in $names20) {
    $p = Join-Path $dir20 $n
    Make-Wav $p
    $paths20 += $p
  }
  $oneDir = Join-Path $root 'one'
  $onePath = Join-Path $oneDir 'single song.wav'
  Make-Wav $onePath
  $dir120 = Join-Path $root 'songs120'
  New-Item -ItemType Directory -Force -Path $dir120 | Out-Null
  $paths120 = @()
  for ($i = 0; $i -lt 120; $i++) {
    $p = Join-Path $dir120 ('song {0:D3}.wav' -f $i)
    Make-Wav $p
    $paths120 += $p
  }
  $twoDir = Join-Path $root 'two'
  New-Item -ItemType Directory -Force -Path $twoDir | Out-Null
  $pathsA = @()
  for ($i = 0; $i -lt 20; $i++) {
    $p = Join-Path $twoDir ('alpha {0:D2}.wav' -f $i)
    Make-Wav $p
    $pathsA += $p
  }
  $pathsB = @()
  for ($i = 0; $i -lt 20; $i++) {
    $p = Join-Path $twoDir ('beta {0:D2}.wav' -f $i)
    Make-Wav $p
    $pathsB += $p
  }
  $folderDir = Join-Path $root 'a folder with space and ümlaut'
  New-Item -ItemType Directory -Force -Path $folderDir | Out-Null
  $folderSongs = @()
  for ($i = 0; $i -lt 3; $i++) {
    $p = Join-Path $folderDir ('inside {0:D2}.wav' -f $i)
    Make-Wav $p
    $folderSongs += $p
  }
  Trace "fixture songs20 folder order: $($names20 -join ' | ')"
  return @{ root=$root; songs20=$paths20; one=$onePath; songs120=$paths120; twoA=$pathsA; twoB=$pathsB; folder=$folderDir }
}
function Wait-LogMatch([string]$logPath, [int]$afterLine, [string]$pattern, [int]$seconds) {
  $until = (Get-Date).AddSeconds($seconds)
  while ((Get-Date) -lt $until) {
    if (Test-Path $logPath) {
      $lines = @(Get-Content -Path $logPath -ErrorAction SilentlyContinue)
      if ($lines.Count -gt $afterLine) {
        for ($i = $afterLine; $i -lt $lines.Count; $i++) {
          if ($lines[$i] -match $pattern) { return @{ line=$lines[$i]; index=$i; count=$lines.Count } }
        }
      }
    }
    Start-Sleep -Milliseconds 10
  }
  return $null
}
function LineCount([string]$file) {
  if (Test-Path $file) { return @(Get-Content -Path $file -ErrorAction SilentlyContinue).Count }
  return 0
}
function Start-InstalledPlayer([string]$logPath, [string]$name) {
  $exe = "$env:LOCALAPPDATA\Programs\Music Player\music-player.exe"
  $env:RUST_LOG = 'debug'
  $env:MUSIC_PLAYER_LOG_FILE = $logPath
  $out = "$OutDir\logs\$name.out.log"
  $p = Start-Process -FilePath $exe -RedirectStandardOutput $out -RedirectStandardError "$out.err" -PassThru
  $until = (Get-Date).AddSeconds(25)
  while ((Get-Date) -lt $until) {
    if (Test-Path $logPath) {
      if (Select-String -Path $logPath -Pattern 'ui_state' -ErrorAction SilentlyContinue) { break }
    }
    Start-Sleep -Milliseconds 50
  }
  Start-Sleep -Milliseconds 200
  return $p
}
function Install-Setup([string]$setup, [string]$label) {
  Stop-Players
  Start-Process -FilePath $setup -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/SP-' -Wait
  $exe = "$env:LOCALAPPDATA\Programs\Music Player\music-player.exe"
  if (-not (Test-Path $exe)) { throw "install of $label did not write $exe" }
  Trace "installed $label setup"
}
function Uninstall-Player {
  Stop-Players
  $unins = "$env:LOCALAPPDATA\Programs\Music Player\unins000.exe"
  if (Test-Path $unins) {
    Start-Process -FilePath $unins -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART' -Wait
    Start-Sleep -Milliseconds 800
  }
}
function Set-DefaultWav {
  & reg.exe add 'HKCU\Software\Classes\.wav' /ve /t REG_SZ /d 'Monochromatic.MusicPlayer.Song' /f | Out-Null
  Remove-Item -Force -Recurse 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.wav' -ErrorAction SilentlyContinue
  [WinTool]::NotifyAssocChanged()
  $q = (& reg.exe query 'HKCU\Software\Classes\.wav' /ve 2>&1 | Out-String).Trim()
  Trace "default .wav set: $q"
}
function Run-Case {
  param(
    [string]$name,
    [string[]]$paths,
    [string]$state = 'running',
    [bool]$minimized = $false,
    [int]$expectedRows = 0,
    [int]$waitRows = 25,
    [bool]$twoSelections = $false,
    [string[]]$secondPaths = @()
  )
  $result = [ordered]@{ case=$name; state=$state; invoked=$paths.Count; expectedRows=$expectedRows }
  Trace "=== CASE $name state=$state count=$($paths.Count) minimized=$minimized ==="
  Reset-Config
  $logPath = "$OutDir\logs\$name.log"
  Remove-Item -Force $logPath -ErrorAction SilentlyContinue
  $env:RUST_LOG = 'debug'
  $env:MUSIC_PLAYER_LOG_FILE = $logPath
  $playerPid = 0
  if ($state -eq 'running') {
    $p = Start-InstalledPlayer $logPath $name
    $playerPid = $p.Id
    Trace "started player pid=$playerPid title='$([WinTool]::MainTitle([uint32]$playerPid))'"
    if ($minimized) {
      [WinTool]::MinimizeMain([uint32]$playerPid) | Out-Null
      Start-Sleep -Milliseconds 500
      Trace "minimized=$([WinTool]::MainMinimized([uint32]$playerPid))"
    }
  }
  $before = LineCount $logPath
  $regDump = (& reg.exe query 'HKCU\Software\Classes\Monochromatic.MusicPlayer.Song' /s 2>&1 | Out-String).Trim()
  Trace "registry before ${name}: $($regDump -replace "`r?`n", ' | ')"
  $tracker = New-Object ProcTracker('music-player')
  $tracker.Start()
  $isFolder = ($paths.Count -eq 1 -and (Test-Path -LiteralPath $paths[0] -PathType Container))
  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  $invokeResult = 'ok'
  $invokeMethod = if ($isFolder) { 'SHELLEXECUTEINFO lpClass' } else { 'IContextMenu open' }
  try {
    if ($isFolder) {
      $invokeResult = [ShellInvoke]::OpenWithClass($paths[0], 'open', 'Monochromatic.MusicPlayer.Song')
    } else {
      $invokeResult = [ShellInvoke]::OpenSelection($paths)
    }
  } catch {
    $invokeResult = "ERROR: $($_.Exception.Message)"
  }
  $secondInvokeResult = 'not-run'
  $sw2 = [System.Diagnostics.Stopwatch]::StartNew()
  if ($twoSelections -and $invokeResult.StartsWith('ok')) {
    try {
      $secondInvokeResult = [ShellInvoke]::OpenSelection($secondPaths)
    } catch {
      $secondInvokeResult = "ERROR: $($_.Exception.Message)"
    }
  }
  $rowsPattern = if ($isFolder) { 'queue applied; the library rows are projected next names=(\d+)' } else { 'the library list was reconciled in the window rows=(\d+)' }
  $firstRows = $null
  $secondRows = $null
  if ($invokeResult.StartsWith('ok')) {
    $firstRows = Wait-LogMatch $logPath $before $rowsPattern $waitRows
    if ($firstRows -ne $null) { $sw.Stop() }
  }
  $firstMs = if ($firstRows -ne $null) { $sw.ElapsedMilliseconds } else { -1 }
  $secondMs = -1
  if ($twoSelections -and $secondInvokeResult.StartsWith('ok')) {
    $afterFirst = if ($firstRows -ne $null) { [int]$firstRows['index'] + 1 } else { $before }
    $secondRows = Wait-LogMatch $logPath $afterFirst $rowsPattern $waitRows
    $sw2.Stop()
    $secondMs = if ($secondRows -ne $null) { $sw2.ElapsedMilliseconds } else { -1 }
  } else {
    $sw2.Stop()
  }
  Start-Sleep -Milliseconds 800
  $tracker.Stop()
  $started = $tracker.Count
  $newPids = $tracker.Pids
  if ($state -eq 'closed' -and $playerPid -eq 0) {
    foreach ($p in @(Get-Process music-player -ErrorAction SilentlyContinue)) {
      if ([WinTool]::MainTitle([uint32]$p.Id) -ne '') { $playerPid = $p.Id; break }
    }
    if ($playerPid -eq 0) {
      $p = @(Get-Process music-player -ErrorAction SilentlyContinue) | Select-Object -First 1
      if ($p -ne $null) { $playerPid = $p.Id }
    }
  }
  $stay = @(Get-Process music-player -ErrorAction SilentlyContinue).Count
  $title = if ($playerPid -ne 0) { [WinTool]::MainTitle([uint32]$playerPid) } else { '' }
  $foreground = if ($playerPid -ne 0) { [WinTool]::MainForeground([uint32]$playerPid) } else { $false }
  $minAfter = if ($playerPid -ne 0) { [WinTool]::MainMinimized([uint32]$playerPid) } else { $false }
  $attention = $false
  if (Test-Path $logPath) {
    $attention = @(Select-String -Path $logPath -Pattern 'asked for taskbar attention' -ErrorAction SilentlyContinue).Count -gt 0
  }
  $rowsValue = -1
  if ($firstRows -ne $null -and $firstRows['line'] -match '(\d+)\s*$') { $rowsValue = [int]$Matches[1] }
  $secondRowsValue = -1
  if ($secondRows -ne $null -and $secondRows['line'] -match '(\d+)\s*$') { $secondRowsValue = [int]$Matches[1] }
  $screenshot = "$OutDir\shots\$name.png"
  Screenshot $screenshot
  $result.invoke = $invokeResult
  $result.invokeMethod = $invokeMethod
  $result.secondInvoke = $secondInvokeResult
  $result.started = $started
  $result.newPids = ($newPids -join ',')
  $result.stay = $stay
  $result.rows = $rowsValue
  $result.firstRowMs = $firstMs
  $result.secondRows = $secondRowsValue
  $result.secondRowMs = $secondMs
  $result.title = $title
  $result.foreground = $foreground
  $result.minimized = $minAfter
  $result.attention = $attention
  $result.screenshot = $screenshot
  $result.log = $logPath
  Trace ($result | ConvertTo-Json -Compress)
  Add-Content -Path "$OutDir\results.jsonl" -Value ($result | ConvertTo-Json -Compress) -Encoding utf8
  if (Test-Path $logPath) {
    Copy-Item -Force $logPath "$OutDir\logs\$name.copied.log"
  }
  Stop-Players
  Start-Sleep -Milliseconds 400
  return $result
}

$ok = $true
$exe = "$env:LOCALAPPDATA\Programs\Music Player\music-player.exe"
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = New-Object Security.Principal.WindowsPrincipal($identity)
$isElevated = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Trace "caller elevated=$isElevated user=$($identity.Name)"
Trace "branch setup: $BranchSetup"
Trace "main setup: $MainSetup"
& reg.exe add HKLM\SYSTEM\CurrentControlSet\Control\FileSystem /v LongPathsEnabled /t REG_DWORD /d 1 /f | Out-Null
$fixtures = Make-Fixtures
Install-Setup $BranchSetup 'branch'
Set-DefaultWav
$env:RUST_LOG = 'error'
$ver = try { & $exe --version 2>&1 | Out-String } catch { $_.Exception.Message }
Trace "installed version: $ver"

$r1 = Run-Case 'branch_closed_20' $fixtures.songs20 'closed' $false 20 30
if ($r1.rows -ne 20 -or $r1.stay -ne 1 -or $r1.started -lt 1) { $ok = $false }
$r2 = Run-Case 'branch_closed_1' @($fixtures.one) 'closed' $false 1 30
if ($r2.rows -ne 1 -or $r2.stay -ne 1 -or $r2.started -lt 1) { $ok = $false }
$r3 = Run-Case 'branch_running_20' $fixtures.songs20 'running' $false 20 15
if ($r3.rows -ne 20 -or $r3.stay -ne 1) { $ok = $false }
$r4 = Run-Case 'branch_running_minimized_20' $fixtures.songs20 'running' $true 20 15
if ($r4.rows -ne 20 -or $r4.stay -ne 1 -or $r4.minimized) { $ok = $false }
$r5 = Run-Case 'branch_running_120' $fixtures.songs120 'running' $false 120 25
if ($r5.rows -ne 120 -or $r5.stay -ne 1) { $ok = $false }
$r6 = Run-Case 'branch_closed_two_20' $fixtures.twoA 'closed' $false 20 30 $true $fixtures.twoB
if (-not (($r6.rows -eq 40) -or ($r6.rows -eq 20 -and $r6.secondRows -eq 20)) -or $r6.stay -ne 1) { $ok = $false }
$r6b = Run-Case branch_running_two_20 $fixtures.twoA running $false 20 15 $true $fixtures.twoB
if ($r6b.stay -ne 1) { $ok = $false }
$r7 = Run-Case 'branch_running_folder' @($fixtures.folder) 'running' $false 3 15
if ($r7.rows -ne 3 -or $r7.stay -ne 1) { $ok = $false }

Uninstall-Player
Install-Setup $MainSetup 'main'
Set-DefaultWav
$env:RUST_LOG = 'error'
$verMain = try { & $exe --version 2>&1 | Out-String } catch { $_.Exception.Message }
Trace "main version: $verMain"
$m1 = Run-Case 'main_closed_20' $fixtures.songs20 'closed' $false 20 30
$m2 = Run-Case 'main_running_20' $fixtures.songs20 'running' $false 20 15
$m3 = Run-Case 'main_closed_120' $fixtures.songs120 'closed' $false 120 25
$m4 = Run-Case 'main_running_120' $fixtures.songs120 'running' $false 120 25
Uninstall-Player

if ($ok) { Trace 'TRIAL RESULT: PASS' } else { Trace 'TRIAL RESULT: FAIL' }
if (-not $ok) { exit 1 }
