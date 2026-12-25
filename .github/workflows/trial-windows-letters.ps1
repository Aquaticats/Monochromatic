param(
  [Parameter(Mandatory=$true)][string]$AfterBinary,
  [Parameter(Mandatory=$true)][string]$BeforeBinary,
  [Parameter(Mandatory=$true)][string]$OutDir
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$work = 'C:\trial-letters'
New-Item -ItemType Directory -Force -Path $work | Out-Null
function Trace([string]$m) {
  $line = "$(Get-Date -Format 'HH:mm:ss.fff') $m"
  Write-Host $line
  Add-Content -Path "$OutDir\trace.txt" -Value $line -Encoding utf8
}
function Fail([string]$m) {
  Trace "ERROR $m"
  throw $m
}
function Must([bool]$cond, [string]$m) {
  if (-not $cond) { Fail $m }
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
function Start-Player([string]$bin, [AllowEmptyCollection()][string[]]$arguments, [string]$name) {
  $out = "$OutDir\$name.out.log"
  $err = "$OutDir\$name.err.log"
  Remove-Item -Force $out,$err -ErrorAction SilentlyContinue
  $env:RUST_LOG = 'debug'
  $common = @{ FilePath = $bin; RedirectStandardOutput = $out; RedirectStandardError = $err; PassThru = $true }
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
function Close-Main($p) {
  if ($null -eq $p) { return }
  if ($p.HasExited) { Trace "already exited pid=$($p.Id) code=$($p.ExitCode)"; return }
  Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class MainClose {
  delegate bool EnumProc(IntPtr hwnd, IntPtr param);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr param);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr hwnd, StringBuilder buf, int max);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr hwnd, StringBuilder buf, int max);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
  public static int Close(uint target) {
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
}
"@ -ErrorAction SilentlyContinue
  $sent = [MainClose]::Close([uint32]$p.Id)
  Trace "close main sent=$sent pid=$($p.Id)"
  if ($p.WaitForExit(12000)) { Trace "player exited code=$($p.ExitCode)"; return }
  Trace "player did not exit in 12 s; killing"
  Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
}
function Detach-Disk([string]$path) {
  $img = Get-DiskImage -ImagePath $path -ErrorAction Stop
  if ($img.Attached) { Dismount-DiskImage -ImagePath $path -ErrorAction Stop | Out-Null }
  Start-Sleep -Seconds 1
  $img = Get-DiskImage -ImagePath $path
  Must (-not $img.Attached) "disk still attached after detach: $path"
  Trace "detach ok $path attached=$($img.Attached)"
}
function Attach-Disk([string]$path, [char]$letter) {
  $img = Get-DiskImage -ImagePath $path -ErrorAction Stop
  if (-not $img.Attached) {
    Mount-DiskImage -ImagePath $path -ErrorAction Stop | Out-Null
    Start-Sleep -Seconds 2
  }
  $disk = Get-DiskImage -ImagePath $path -ErrorAction Stop | Get-Disk -ErrorAction Stop
  $part = $disk | Get-Partition -ErrorAction SilentlyContinue | Where-Object { $_.Size -gt 500MB } | Select-Object -First 1
  if (-not $part) { $part = $disk | Get-Partition -ErrorAction SilentlyContinue | Select-Object -First 1 }
  Must ($null -ne $part -and $part.PartitionNumber -gt 0) "no partition on $path"
  if ($part.DriveLetter -ne $letter) {
    Set-Partition -DiskNumber $disk.Number -PartitionNumber $part.PartitionNumber -NewDriveLetter $letter -Confirm:$false -ErrorAction Stop | Out-Null
    Start-Sleep -Seconds 1
  }
  $now = (Get-Partition -DiskNumber $disk.Number -PartitionNumber $part.PartitionNumber).DriveLetter
  $root = "${now}:\"
  Must ($now -eq $letter) "partition letter is '$now', wanted '$letter' for $path"
  Must (Test-Path $root) "drive root not there: $root"
  $listing = @(Get-ChildItem $root -ErrorAction Stop)
  Trace "attach ok $path letter=$now root=$root entries=$($listing.Count) disk=$($disk.Number) part=$($part.PartitionNumber)"
}
function Make-Disk([string]$path, [char]$letter) {
  if (Test-Path $path) { Remove-Item -Force $path -ErrorAction Stop }
  New-VHD -Path $path -SizeBytes 1GB -Dynamic -ErrorAction Stop | Out-Null
  Must (Test-Path $path) "VHD file was not created: $path"
  $size = (Get-Item $path).Length
  Trace "New-VHD ok $path size=$size"
  Mount-DiskImage -ImagePath $path -ErrorAction Stop | Out-Null
  Start-Sleep -Seconds 2
  $disk = Get-DiskImage -ImagePath $path -ErrorAction Stop | Get-Disk -ErrorAction Stop
  Must ($null -ne $disk) "no disk after mount $path"
  Initialize-Disk -Number $disk.Number -PartitionStyle MBR -Confirm:$false -ErrorAction Stop | Out-Null
  $part = New-Partition -DiskNumber $disk.Number -UseMaximumSize -AssignDriveLetter -Confirm:$false -ErrorAction Stop
  Format-Volume -Partition $part -FileSystem NTFS -NewFileSystemLabel 'DriveTrial' -Confirm:$false -ErrorAction Stop | Out-Null
  Start-Sleep -Seconds 2
  $part = Get-Partition -DiskNumber $disk.Number -PartitionNumber $part.PartitionNumber -ErrorAction Stop
  if ($part.DriveLetter -ne $letter) {
    Set-Partition -DiskNumber $disk.Number -PartitionNumber $part.PartitionNumber -NewDriveLetter $letter -ErrorAction Stop | Out-Null
    Start-Sleep -Seconds 1
  }
  $now = (Get-Partition -DiskNumber $disk.Number -PartitionNumber $part.PartitionNumber).DriveLetter
  Must ($now -eq $letter) "made disk letter '$now' wanted '$letter'"
  Must (Test-Path "${letter}:\") "made drive root missing ${letter}:\"
  Trace "format ok $path letter=$letter"
  Detach-Disk $path
}
function Make-Songs([string]$root, [string]$tag) {
  $dir = "$root\Music"
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  $rate = 8000; $channels = 1; $bits = 16; $seconds = 30
  $dataSize = [int64]($rate * $channels * ($bits / 8) * $seconds)
  foreach ($song in @('01 Alpha tide.wav','02 Bravo meadow.wav','03 Copper harbor.wav')) {
    $path = Join-Path $dir $song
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
  $count = @(Get-ChildItem $dir -Filter '*.wav').Count
  Must ($count -eq 3) "expected 3 songs in $dir, got $count"
  Trace "songs ok $dir count=$count tag=$tag"
}
function Snapshot([string]$letter, [string]$name) {
  $src = "${letter}:\Music\.monochromatic-music-player"
  $dest = "$OutDir\$name"
  Remove-Item -Force -Recurse $dest -ErrorAction SilentlyContinue
  if (Test-Path $src) {
    Copy-Item -Recurse $src $dest
    Get-ChildItem $dest -File | ForEach-Object { "$($_.Name) $($_.Length) $((Get-FileHash $_.FullName).Hash)" } | Set-Content "$OutDir\$name-files.txt" -Encoding utf8
  } else {
    "no hidden folder $src" | Set-Content "$OutDir\$name-files.txt" -Encoding utf8
  }
}
function Tail([string]$file, [string]$pattern, [int]$count) {
  if (-not (Test-Path $file)) { return }
  Select-String -Path $file -Pattern $pattern -ErrorAction SilentlyContinue | Select-Object -Last $count | ForEach-Object { Trace "  $($_.Line)" }
}
function Check-After([string]$log, [string]$label, [string]$expectRoot) {
  Must (Test-Path $log) "missing log $log"
  $found = Select-String -Path $log -Pattern 'back under another path' -ErrorAction SilentlyContinue | Select-Object -First 1
  Must ($null -ne $found) "$label did not find the folder under another path"
  Tail $log 'back under another path|now playing emitted|warming sweep|skip: already exact|measured; upsert queued' 15
  $whole = Get-Content $log -Raw
  $after = ''
  if ($whole -match '(?s)back under another path.*') { $after = $Matches[0] }
  $measured = ([regex]::Matches($after, 'measured; upsert queued')).Count
  $skipped = ([regex]::Matches($after, 'skip: already exact')).Count
  Trace "$label after-return measured=$measured skipped=$skipped"
  Must ($measured -eq 0) "$label measured tracks again after returning"
  $ui = ($after -split "`n" | Select-String -Pattern '"ui_state"' | Select-Object -Last 1)
  if ($ui) { Trace "  $label ui $($ui.Line)" }
  $session = Get-Content "$env:APPDATA\monochromatic\musicplayer\config\session.json" -Raw -ErrorAction SilentlyContinue
  Trace "$label session: $session"
  Must ($session -match ([regex]::Escape($expectRoot))) "$label session does not name $expectRoot"
}
function Make-Letters([string]$letterOld, [string]$letterNew, [string]$bin, [string]$tag) {
  # Fresh player setup on the old letter with a saved place and levels.
  Reset-Config
  Seed-Session "${letterOld}:\Music" '01 Alpha tide.wav'
  Attach-Disk $musicVhd $letterOld
  $setup = Start-Player $bin @("${letterOld}:\Music","--start-playing") "$tag-setup"
  Must (Wait-Text "$OutDir\$tag-setup.err.log" 'warming sweep finished' 30) "$tag setup did not measure"
  Start-Sleep -Seconds 3
  Close-Main $setup
  Snapshot $letterOld "$tag-hidden"
  Copy-Item -Force "$env:APPDATA\monochromatic\musicplayer\config\session.json" "$OutDir\$tag-session.json" -ErrorAction SilentlyContinue
  Detach-Disk $musicVhd
}
$musicVhd = "$work\music.vhdx"
$otherVhd = "$work\other.vhdx"
foreach ($dev in @('M:', 'N:', 'O:', 'P:')) {
  if (Test-Path $dev) { Fail "letter $dev is already in use before the trial" }
}
Trace "letters M N O P free; binary after=$AfterBinary before=$BeforeBinary"
Make-Disk $musicVhd 'M'
Attach-Disk $musicVhd 'M'
Make-Songs 'M:' 'music'
Attach-Disk $musicVhd 'M' | Out-Null
Detach-Disk $musicVhd
Make-Disk $otherVhd 'N'
Attach-Disk $otherVhd 'N'
Make-Songs 'N:' 'other'
# Give the other disk a different mark so it cannot pass for the saved library.
New-Item -ItemType Directory -Force -Path 'N:\Music\.monochromatic-music-player' | Out-Null
'11111111111111111111111111111111' | Set-Content 'N:\Music\.monochromatic-music-player\library-mark' -Encoding ascii
Detach-Disk $otherVhd

Trace '=== CASE 1a: disk leaves while running, other takes M, music comes back at N'
Make-Letters 'M' 'N' $AfterBinary 'case1a'
# setup left music detached; attach music M, start playing, then move
Attach-Disk $musicVhd 'M'
$p = Start-Player $AfterBinary @('M:\Music','--start-playing') 'case1a-run'
Must (Wait-Text "$OutDir\case1a-run.err.log" 'now playing emitted' 40) 'case1a did not start playing'
Start-Sleep -Seconds 3
Detach-Disk $musicVhd
Must (Wait-Text "$OutDir\case1a-run.err.log" 'opened folder is gone' 20) 'case1a did not see folder gone'
Attach-Disk $otherVhd 'M'
Start-Sleep -Seconds 3
Trace 'case1a after other disk at M:'
Tail "$OutDir\case1a-run.err.log" 'now playing emitted|folder walk started|warming sweep started|back under another path' 8
Must (-not (Select-String -Path "$OutDir\case1a-run.err.log" -Pattern 'back under another path' -ErrorAction SilentlyContinue)) 'case1a opened the other disk already'
Attach-Disk $musicVhd 'N'
Must (Wait-Text "$OutDir\case1a-run.err.log" 'back under another path' 60) 'case1a did not find the music folder at N'
Start-Sleep -Seconds 5
Check-After "$OutDir\case1a-run.err.log" 'case1a' 'N:\\Music'
Close-Main $p
Detach-Disk $musicVhd
Detach-Disk $otherVhd

Trace '=== CASE 1b: player closed while letters change, started afterwards'
Make-Letters 'M' 'N' $AfterBinary 'case1b'
Detach-Disk $musicVhd
Detach-Disk $otherVhd
Attach-Disk $otherVhd 'M'
Attach-Disk $musicVhd 'N'
$p = Start-Player $AfterBinary @() 'case1b-run'
Must (Wait-Text "$OutDir\case1b-run.err.log" 'back under another path' 60) 'case1b did not find the music folder at N'
Start-Sleep -Seconds 5
Check-After "$OutDir\case1b-run.err.log" 'case1b' 'N:\\Music'
Close-Main $p
Detach-Disk $musicVhd
Detach-Disk $otherVhd

Trace '=== CASE 3: another disk with the same names gets the saved letter'
Make-Letters 'M' 'N' $AfterBinary 'case3'
Detach-Disk $musicVhd
Attach-Disk $otherVhd 'M'
$p = Start-Player $AfterBinary @() 'case3-run'
Start-Sleep -Seconds 20
$lines = @(Select-String -Path "$OutDir\case3-run.err.log" -Pattern 'now playing emitted|folder walk started|warming sweep started|back under another path' -ErrorAction SilentlyContinue)
Trace "case3 opened lines=$($lines.Count)"
$lines | ForEach-Object { Trace "  case3 line $($_.Line)" }
Tail "$OutDir\case3-run.err.log" 'opened folder is gone|drive is leaving|folder is gone|back under another path' 10
Close-Main $p
Detach-Disk $otherVhd
Detach-Disk $musicVhd

function Case2([string]$bin, [string]$tag, [string]$mode) {
  Trace "=== CASE 2 $tag $mode"
  Reset-Config
  Seed-Session 'M:\Music' '01 Alpha tide.wav'
  Attach-Disk $musicVhd 'M'
  if ($mode -eq 'playing') {
    $p = Start-Player $bin @('M:\Music','--start-playing') "$tag-run"
  } else {
    $p = Start-Player $bin @() "$tag-run"
  }
  Must (Wait-Text "$OutDir\$tag-run.err.log" 'now playing emitted' 40) "$tag did not start"
  Start-Sleep -Seconds 3
  Tail "$OutDir\$tag-run.err.log" '"ui_state"' 1
  $disk = Get-DiskImage -ImagePath $musicVhd | Get-Disk
  $part = $disk | Get-Partition | Where-Object { $_.Size -gt 500MB } | Select-Object -First 1
  if (-not $part) { $part = $disk | Get-Partition | Select-Object -First 1 }
  Set-Partition -DiskNumber $disk.Number -PartitionNumber $part.PartitionNumber -NewDriveLetter 'N' -ErrorAction Stop | Out-Null
  Start-Sleep -Seconds 8
  Trace "$tag after 8s: D_exists=$(Test-Path 'M:\Music') N_exists=$(Test-Path 'N:\Music')"
  Tail "$OutDir\$tag-run.err.log" 'UnmountRequested|Removed|Mounted|back under another path|folder is gone|drive stays|warming sweep' 12
  $found = Wait-Text "$OutDir\$tag-run.err.log" 'back under another path' 70
  Trace "$tag found under another path=$found"
  Tail "$OutDir\$tag-run.err.log" 'back under another path|now playing emitted|warming sweep|folder is gone' 10
  $session = Get-Content "$env:APPDATA\monochromatic\musicplayer\config\session.json" -Raw -ErrorAction SilentlyContinue
  Trace "$tag session: $session"
  Close-Main $p
  # Put the disk back at M for the next run.
  $disk = Get-DiskImage -ImagePath $musicVhd | Get-Disk
  $part = $disk | Get-Partition | Where-Object { $_.Size -gt 500MB } | Select-Object -First 1
  if (-not $part) { $part = $disk | Get-Partition | Select-Object -First 1 }
  if ($part.DriveLetter -ne 'M') { Set-Partition -DiskNumber $disk.Number -PartitionNumber $part.PartitionNumber -NewDriveLetter 'M' | Out-Null; Start-Sleep -Seconds 1 }
  Detach-Disk $musicVhd
}
Case2 $BeforeBinary 'case2-before-paused' 'paused'
Case2 $AfterBinary 'case2-after-paused' 'paused'
Case2 $BeforeBinary 'case2-before-playing' 'playing'
Case2 $AfterBinary 'case2-after-playing' 'playing'
Trace 'letters done'
Write-Output 'letters done'
