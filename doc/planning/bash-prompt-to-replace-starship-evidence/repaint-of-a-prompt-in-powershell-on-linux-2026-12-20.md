# Repaint of a prompt's segments in PowerShell on Linux (2026-12-20)

State on 2026-12-20T12:30:00-05:00:
unapproved and non-final.
This file records one throwaway prototype's answer to one design question;
it makes no recommendation and changes no configuration.
Only the project declares work complete (rule `SGO`).

## Question

In PowerShell (`pwsh`) on Linux,
can a prompt be shown at once and each of its segments be painted when its own result arrives,
while the user types,
using what PowerShell itself offers for drawing its prompt again,
and what breaks it?

The owner's requirements in [the prompt planning record][planning],
section `What the owner requires`,
accept a broken display for asynchronous rendering,
require independent asynchronous segments,
keep bash and also support `pwsh`,
and expect a segment that does not fit to move as a whole.
The owner chose `Windows too` for `pwsh`,
which is another task on a Windows machine;
no Windows machine was used in this run.

## What was done and checked

- Built a container image from Microsoft's published image `mcr.microsoft.com/powershell:lts-debian-12`,
  repository digest `sha256:e75ff986fb35d9b24d6684ad50c60959e9def194756d26a2bea698608ae2e38d`,
  image ID `806a1773e115194ded95c62b5d4000287bed91160f0528384787fd72453cafe7`.
  The Microsoft image was used because it is Microsoft's own `pwsh` build;
  installing `pwsh` from an official package inside another base image was not tried.
  The derived image added `tmux` with `apt-get`,
  because only `tmux` was missing from the published image.
- Ran every case in its own `podman run` with `--rm`,
  `--cpus=1`,
  `--memory=1g` and `--pids-limit=256`,
  a throwaway `HOME` under `/work`,
  and a new `tmux` server and pane for that case.
- Recorded inside the container:
  `pwsh 7.4.7` (`GitCommitId 7.4.7`),
  `.NET 8.0.12`,
  `PSReadLine 2.3.6`,
  `tmux 3.3a` (`tmux 3.3a-3`),
  Debian GNU/Linux 12 (bookworm),
  and `TERM=screen-256color`.
- Drove each pane with `tmux send-keys` and read it with `tmux capture-pane -p`,
  plus the pane cursor from `tmux display-message`.
  Capture times are offsets from the prototype's `timers-started` log line.
  Quoted screen excerpts come from those captures,
  not from an expectation.
  Blank rows are omitted from excerpt blocks and row numbers still show.
  `tmux capture-pane` trims trailing spaces,
  so the prompt `PS> ` appears as `PS>` in captures.
- Took every segment text as made-up fixture input,
  not as another program's output.
  Command output in the captures came from real commands run in that shell:
  `Write-Output "done"`,
  `Write-Output history-target-one`,
  `1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }`,
  `1..20`,
  and `echo ok!`.
- Read the upstream `PSReadLine` source at tag `v2.3.6`
  and the .NET runtime source at tag `v8.0.7`
  (the container reports .NET 8.0.12),
  and checked the source readings against the captures:
  event actions ran while `PSReadLine` waited for a key,
  `InvokePrompt()` redrew the prompt function's current text,
  normal typing preserved the current input,
  and `InvokePrompt()` called from an event action blocked at the end of `Render()` until a key arrived.
- Touched no host shell file,
  installed nothing on the host,
  ran no interactive shell in the owner's session,
  and used no `git` inside the container.
- Removed the derived image and the pulled base image after the runs.
  Each container removed itself with `--rm`;
  no prototype process or `tmux` session was left running.
- Who wrote and checked:
  this Pi run wrote and checked this file;
  no second reviewer or independent check ran.

## Limits

- `tmux` capture shows what tmux 3.3a held in its screen buffer,
  not what the terminal OdyTTY draws.
  OdyTTY was not probed.
  tmux answers the terminal cursor position report used by .NET's console reader.
  Another terminal may differ on that report,
  on autowrap,
  on reflow,
  and on resize;
  the resize result in section `Change of window size` is especially tied to tmux 3.3a.
- Only `pwsh 7.4.7`,
  `PSReadLine 2.3.6` and `.NET 8.0.12` were run.
  Other PowerShell or PSReadLine releases and a bundled or modified build were not run.
- Width was counted with `[Console]::WindowWidth` and `.Length` in characters.
  Every fixture is ASCII;
  wide characters,
  combining characters and `unicode-width` were not tested.
- Each segment's result was a one-shot `System.Timers.Timer` event action in the shell process,
  standing for a result that arrives at its own time.
  A real segment that starts a child process or reads a file was not run;
  its event path would be the same PSReadLine event loop only if it ends in a PowerShell event action.
- The prototype keeps result files in one state directory and starts its timers once at profile load.
  It does not cancel anything or clear results at Enter,
  and it does not start new segment timers for later prompts.
  A later prompt therefore shows previous values as placeholders,
  and a late result from a previous prompt can repaint a later prompt.
  Nothing in this prototype implements the adopted rule that what a prompt starts ends with that prompt.
- The prototype calls the public `[Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()` with no arguments.
  Its reflection signature is `InvokePrompt(ConsoleKeyInfo? key = null, object arg = null)`;
  the zero-argument call worked in PowerShell 7.4.7 and is the only form used here.
- The `before-enter` hook was not run,
  and overriding Enter was not run.
  No direct raw writer was tried beside `InvokePrompt`.
- Timings are container measurements under a `--cpus=1` cap,
  and event-action start times were quantized by the idle wait loop.
  They are observations,
  not a throughput claim.

## What PowerShell offers and what it does

PowerShell draws its prompt by calling the function `prompt`.
PSReadLine 2.3.6 offers two relevant pieces for repainting:

- `Set-PSReadLineOption -ExtraPromptLineCount N`
  tells PSReadLine how many rows sit over the row that carries the cursor.
- `[Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()`
  blanks `ExtraPromptLineCount + 1` rows starting at `_initialY - ExtraPromptLineCount`,
  calls `GetPrompt()`,
  which invokes the PowerShell `prompt` function in the current runspace,
  writes the new prompt text,
  updates the render coordinates,
  calls `Render()`,
  and restores the cursor.
  The source read was `PSReadLine/ReadLine.cs` at tag `v2.3.6`,
  lines 997 to 1034.

`prompt` is evaluated again on every `InvokePrompt()` call,
so a background result can be turned into prompt text by making `prompt` read the result
and asking PSReadLine to redraw.
No separate writer process writes to the terminal in this prototype.

### Event actions run while PSReadLine waits for a key

The first thing tested was whether a PowerShell event action runs while PSReadLine waits for a key.
It does,
because PSReadLine's `ReadKey` waits for a key with a 300 ms timeout and,
when there is an event subscriber,
runs a small pipeline to process events
(`PSReadLine/ReadLine.cs` at tag `v2.3.6`,
lines 189 to 245).

A timer event action fired at an idle prompt with no key sent:

```text
# experiment: timer event action at idle
script start 17:10:36.601032987
first seen at 17:10:38.865729669 poll 22:
timer action at 17:10:38.782 thread 12
PS>
```

A `PowerShell.OnIdle` event subscriber also fired at an idle prompt with no key sent:

```text
# experiment: OnIdle event action at idle
script start 17:10:46.914723884
first seen at 17:10:47.870902669 poll 10:
idle action at 17:10:47.742 thread 12
PS>
```

For a subscriber other than `PowerShell.OnIdle`,
the source runs the event-processing pipeline even while the input buffer is non-empty;
for `PowerShell.OnIdle`,
the source skips generation when `_buffer.Length > 0`.
The case captures with typed text in sections `Segments finishing at different times while typing`
and `A typed line long enough to wrap` show timer actions redrawing while text was in the buffer.

### InvokePrompt from an event action blocks at the end of Render until a key

Calling `InvokePrompt()` from a timer event action redraws the screen,
then does not return until the next key arrives.
A log of one timer action with no key sent until a later time:

```text
# experiment: InvokePrompt in a timer event action
=== 17:11:02.346 after 1.5s, no keys ===
17:11:00.737 profile loaded thread=11
17:11:00.785 timers started thread=11
17:11:00.787 prompt called foo=initial thread=11
17:11:02.020 t1 action start thread=11
17:11:02.022 prompt called foo=first thread=11
first PS>
=== 17:11:04.355 after 3.5s, no keys ===
17:11:02.020 t1 action start thread=11
17:11:02.022 prompt called foo=first thread=11
first PS>
=== send key x at 17:11:04.362 ===
17:11:04.366 t1 after invoke thread=11
17:11:04.366 t2 action start thread=11
first PS> x
```

The screen held `first PS>` while the action was still blocked,
so the drawing had happened;
the action returned when the key was pressed,
and the second timer action,
which had been waiting,
started in the same millisecond.

The block is a console cursor-position read.
`Render()` ends by setting the cursor,
setting `CursorVisible = true`,
and calling `_previousRender.UpdateConsoleInfo(_console)`,
which reads `console.CursorLeft` and `console.CursorTop`
(`PSReadLine/Render.cs` at tag `v2.3.6`,
lines 928 to 938).
On Linux,
reading the cursor position sends the terminal a cursor position report
and reads the reply from standard input
(`ConsolePal.Unix.cs` in the .NET runtime at tag `v8.0.7`,
`TryGetCursorPosition`).
PSReadLine's own `ReadKey` thread is blocked reading a key while holding the standard input reader's lock
(`SyncTextReader.Unix.cs` at tag `v8.0.7`,
`ReadKey`),
so the cursor read waits for the next key.
A direct `[Console]::CursorLeft` read from the event action blocked the same way:

```text
# experiment: console cursor read from a timer action
=== 17:10:51.099 after 2s, no keys ===
17:10:49.034 timer started
17:10:50.279 step 1 start
17:10:50.280 step 2 set CursorVisible false returned
17:10:50.280 step 3 got WindowWidth=80 WindowHeight=24
PS>
=== send key x at 17:10:51.108 ===
17:10:51.110 step 4 got CursorLeft=4 CursorTop=0
17:10:51.113 step 5 SetCursorPosition returned
17:10:51.114 step 6 Write returned
17:10:51.114 step 7 set CursorVisible true returned
17:10:51.119 step 8 InvokePrompt returned
PS> x
```

Replaying the console steps of `InvokePrompt` without its final `Render()` returned without a key,
while the private `Render()` call and then the public `InvokePrompt()` both returned only when a key arrived:

```text
# experiment: manual InvokePrompt steps, then public InvokePrompt
17:11:13.880 step 1 start
17:11:13.881 step 2 cursor hidden
17:11:13.882 step 3 80 spaces written
17:11:13.885 step 4 SetCursorPosition 0,0 returned
17:11:13.885 step 5 prompt text written
17:11:13.886 step 6 CursorLeft=10
17:11:13.886 step 7 CursorTop=0
17:11:13.886 step 8 cursor shown
=== send key x at 17:11:14.932 ===
17:11:14.935 step 9 InvokePrompt returned
```

```text
# experiment: private Render called from a timer action
17:12:12.772 step 9 CursorTop=0
first PS>
=== send key x at 17:12:13.776 ===
17:12:13.779 step 10 private Render returned
17:12:13.779 step 11 cursor shown
first PS> x
```

Consequences seen in the cases:

- While the user is idle,
  the first arriving result redraws the prompt immediately,
  then event processing stalls until a key.
  A second result that arrives while idle stays queued until a key,
  and one key releases the queued actions together.
- While the user types,
  each key releases the blocked action quickly,
  so results paint while typing continues.
- In an idle wait,
  timer event actions started at the next 300 ms poll after their due time,
  not at their exact due time.
  Measured starts included:
  case 01's segments due at 0.6,
  1.1 and 1.6 s started at 0.620,
  1.158 and 2.108 s;
  case 02's segment due at 2.0 s started at 2.174 s;
  case 04's segment due at 1.5 s started at 2.121 s,
  after a key;
  case 09's segment due at 1.9 s started at 2.616 s.
  Some waits were longer than the poll interval because another action was blocked
  or because an idle cursor-position read was waiting for a key.

### Clear screen redraws the prompt through the prompt function

PSReadLine's `ClearScreen` writes the clear-screen sequence and calls `InvokePrompt(null, console.WindowTop)`
(`PSReadLine/Movement.cs` at tag `v2.3.6`,
`ClearScreen`),
so Ctrl+L re-evaluates `prompt` and redraws the whole prompt.
The capture in section `Clear screen (Ctrl+L)` kept the segment row through Ctrl+L.

## Prototype code

The container image:

```dockerfile
# prototype/Containerfile
FROM mcr.microsoft.com/powershell:lts-debian-12
RUN apt-get update \
 && apt-get install --yes --no-install-recommends tmux \
 && rm --recursive --force /var/lib/apt/lists/*
```

The profile:

```powershell
# prototype/profile.ps1
# Prototype profile: async prompt segments repainted with PSReadLine InvokePrompt.
# Each segment's timer stands for a result that arrives on its own schedule.
Import-Module PSReadLine

$global:ProtoCaseDir = $env:PROTO_CASE
if (-not $global:ProtoCaseDir) { throw 'PROTO_CASE is not set' }
$global:ProtoTruncate = $false
$global:ProtoOverflowExtra = $false
$global:ProtoSep = ' | '
. (Join-Path $global:ProtoCaseDir 'config.ps1')

$global:ProtoStateDir = Join-Path $global:ProtoCaseDir 'state'
$null = New-Item -ItemType Directory -Force -Path $global:ProtoStateDir
$global:ProtoEventLog = Join-Path $global:ProtoCaseDir 'events.log'

function Write-PrototypeLog([string]$message) {
  $line = "$([DateTimeOffset]::Now.ToUnixTimeMilliseconds()) $([DateTime]::Now.ToString('HH:mm:ss.fff')) $message`n"
  [System.IO.File]::AppendAllText($global:ProtoEventLog, $line)
}

Set-PSReadLineOption -ExtraPromptLineCount $global:ProtoReservedRows

function Get-PrototypeWidth {
  try {
    $width = [Console]::WindowWidth
    if ($width -gt 0) { return $width }
  } catch {
  }
  return 80
}

function Get-PrototypeSegmentRows {
  $values = New-Object System.Collections.Generic.List[string]
  foreach ($segment in $global:ProtoSegments) {
    $path = Join-Path $global:ProtoStateDir $segment.Id
    if (Test-Path -LiteralPath $path) {
      $values.Add([System.IO.File]::ReadAllText($path))
    }
  }
  if ($values.Count -eq 0) {
    return @('')
  }
  if ($global:ProtoLayout -eq 'single') {
    return @($values -join $global:ProtoSep)
  }
  $width = Get-PrototypeWidth
  $limit = [Math]::Max(1, $width - 1)
  $rows = New-Object System.Collections.Generic.List[string]
  $current = ''
  foreach ($text in $values) {
    $text = $text -replace "`n", ' '
    if ($current.Length -eq 0) {
      $current = $text
    } elseif (($current.Length + $global:ProtoSep.Length + $text.Length) -le $limit) {
      $current = $current + $global:ProtoSep + $text
    } else {
      $rows.Add($current)
      $current = $text
    }
  }
  if ($current.Length -gt 0 -or $rows.Count -eq 0) {
    $rows.Add($current)
  }
  return $rows.ToArray()
}

function prompt {
  $rows = @(Get-PrototypeSegmentRows)
  $width = Get-PrototypeWidth
  $lines = New-Object System.Collections.Generic.List[string]
  $rowCount = $global:ProtoReservedRows
  if ($global:ProtoOverflowExtra -and $rows.Count -gt $rowCount) {
    $rowCount = $rows.Count
  }
  for ($index = 0; $index -lt $rowCount; $index++) {
    if ($index -lt $rows.Count) {
      $line = $rows[$index]
    } else {
      $line = ''
    }
    if ($global:ProtoLayout -eq 'wrap' -and $global:ProtoTruncate -and $line.Length -gt ($width - 1)) {
      $line = $line.Substring(0, [Math]::Max(0, $width - 1))
    }
    $lines.Add($line)
  }
  $lines.Add($global:ProtoPromptText)
  return ($lines -join "`n")
}

$global:ProtoTimers = New-Object System.Collections.Generic.List[object]
foreach ($segment in $global:ProtoSegments) {
  $timer = New-Object System.Timers.Timer
  $timer.Interval = [double]$segment.Delay * 1000
  $timer.AutoReset = $false
  $global:ProtoTimers.Add($timer)
  $messageData = @{
    Id = $segment.Id
    Text = $segment.Text
    StatePath = (Join-Path $global:ProtoStateDir $segment.Id)
  }
  Register-ObjectEvent -InputObject $timer -EventName Elapsed -MessageData $messageData -Action {
    $data = $Event.MessageData
    Write-PrototypeLog "timer-fire $($data.Id)"
    [System.IO.File]::WriteAllText($data.StatePath, $data.Text)
    Write-PrototypeLog "before-invoke $($data.Id)"
    try {
      [Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()
      Write-PrototypeLog "after-invoke $($data.Id)"
    } catch {
      Write-PrototypeLog "invoke-threw $($data.Id) $($_.Exception.GetType().FullName): $($_.Exception.Message)"
    }
  } | Out-Null
}

Write-PrototypeLog "profile-loaded width=$(Get-PrototypeWidth) rows=$global:ProtoReservedRows layout=$global:ProtoLayout"
foreach ($timer in $global:ProtoTimers) { $timer.Start() }
Write-PrototypeLog 'timers-started'
```

The case driver helpers:

```bash
# prototype/lib.sh
#!/bin/bash
# Helpers for the PowerShell prompt repaint prototype cases.
# Sourced by each case driver inside the container.
# The case driver removes its own run folder with a literal path before sourcing this.
set -u
export LC_ALL=C.UTF-8 LANG=C.UTF-8

CASE_NAME="${CASE_NAME:?set CASE_NAME}"
CASE_SOURCE="/work/cases/$CASE_NAME"
RUN_DIR="/work/run/$CASE_NAME"
HOME_DIR="$RUN_DIR/home"
SOCK="$RUN_DIR/tmux.sock"
T0=""

now_ms() { date +%s%3N; }

start_case() {
  local cols="${1:-80}" rows="${2:-24}"
  mkdir -p "$RUN_DIR/work" "$RUN_DIR/case" "$RUN_DIR/captures" "$HOME_DIR/.config/powershell"
  cp "$CASE_SOURCE/config.ps1" "$RUN_DIR/case/config.ps1"
  cp /work/prototype/profile.ps1 "$HOME_DIR/.config/powershell/Microsoft.PowerShell_profile.ps1"
  tmux -S "$SOCK" new-session -d -s main -x "$cols" -y "$rows" -c "$RUN_DIR/work" \
    "exec env -i HOME=$HOME_DIR TERM=screen-256color LANG=C.UTF-8 PROTO_CASE=$RUN_DIR/case PATH=/opt/microsoft/powershell/7-lts:/usr/bin:/bin pwsh -NoLogo"
  local waited=0
  while [ "$waited" -lt 20000 ]; do
    if [ -f "$RUN_DIR/case/events.log" ] && grep -q 'timers-started' "$RUN_DIR/case/events.log" 2>/dev/null; then
      break
    fi
    sleep 0.05
    waited=$((waited + 50))
  done
  waited=0
  while [ "$waited" -lt 10000 ]; do
    if tmux -S "$SOCK" capture-pane -p -t main 2>/dev/null | grep -q 'PS>'; then
      break
    fi
    sleep 0.05
    waited=$((waited + 50))
  done
  T0=$(awk '/timers-started/ {print $1; exit}' "$RUN_DIR/case/events.log" 2>/dev/null)
  if [ -z "$T0" ]; then
    echo "ERROR: timers-started not found in events.log"
    cat "$RUN_DIR/case/events.log" 2>/dev/null
    T0=$(now_ms)
  fi
  echo "case=$CASE_NAME pane=${cols}x${rows} t0_epoch_ms=$T0 prompt_ready_at_t=$(( $(now_ms) - T0 ))ms"
}

at_ms() {
  local target=$1
  local now
  now=$(now_ms)
  local wait=$(( T0 + target - now ))
  if [ "$wait" -gt 0 ]; then
    sleep "$(awk -v ms="$wait" 'BEGIN { printf "%.3f", ms / 1000 }')"
  fi
}

elapsed_ms() { echo $(( $(now_ms) - T0 )); }

type_text() {
  tmux -S "$SOCK" send-keys -t main -l "$1"
}

press_key() {
  tmux -S "$SOCK" send-keys -t main "$1"
}

cursor_pos() {
  tmux -S "$SOCK" display-message -p -t main '#{cursor_x},#{cursor_y}'
}

# capture LABEL: save raw capture and print numbered non-blank rows.
capture() {
  local label=$1
  local t
  t=$(elapsed_ms)
  tmux -S "$SOCK" capture-pane -p -t main > "$RUN_DIR/captures/$label.raw"
  echo "=== capture $label t+${t}ms cursor=$(cursor_pos) ==="
  tmux -S "$SOCK" capture-pane -p -t main | awk '{ n++; if ($0 ~ /^[ \t]*$/) next; printf "%2d|%s\n", n, $0 }'
}

at_capture() { at_ms "$1"; capture "$2"; }
at_type() { at_ms "$1"; type_text "$2"; }
at_key() { at_ms "$1"; press_key "$2"; }

finish_case() {
  if [ -f "$RUN_DIR/case/events.log" ]; then
    echo "=== events.log (epoch_ms time event) ==="
    cat "$RUN_DIR/case/events.log"
  fi
  tmux -S "$SOCK" kill-server 2>/dev/null || true
}
```

The configuration and timeline for section `Segments finishing at different times while typing`:

```powershell
# cases/01-segments-typing/config.ps1
$global:ProtoPromptText = 'PS> '
$global:ProtoReservedRows = 1
$global:ProtoLayout = 'single'
$global:ProtoSep = ' | '
$global:ProtoTruncate = $false
$global:ProtoSegments = @(
  @{ Id = 's1'; Delay = 0.6; Text = 'CLOCK 12:00' },
  @{ Id = 's2'; Delay = 1.1; Text = 'GIT main' },
  @{ Id = 's3'; Delay = 1.6; Text = 'USER me' }
)
```

```bash
# cases/01-segments-typing/run.sh
#!/bin/bash
CASE_NAME=01-segments-typing
rm -rf /work/run/01-segments-typing
mkdir -p /work/run/01-segments-typing
. /work/prototype/lib.sh
start_case 80 24
capture initial
at_type 300 'echo '
at_capture 750 after-s1-scheduled-600
at_type 850 'hel'
at_capture 1250 after-s2-scheduled-1100
at_type 1250 'lo'
at_capture 1720 after-s3-scheduled-1600
at_type 1800 ' world'
at_capture 2000 after-all-segments-and-typing
at_type 2150 '!'
at_capture 2350 after-later-key
at_key 2500 Enter
at_capture 2850 after-enter
finish_case
```

The commands that build the image and run one case:

```bash
# commands run on the host
podman build --tag localhost/pwsh-repaint-prototype:2026-12-20 \
  --file work/Containerfile work
podman run --rm --cpus=1 --memory=1g --pids-limit=256 \
  -v "$SCRATCH/work:/work" --workdir /work \
  localhost/pwsh-repaint-prototype:2026-12-20 \
  bash /work/run-one.sh 01-segments-typing
```

`run-one.sh` only runs `bash /work/cases/<name>/run.sh`.
Every case in section `Case results` differs from the quoted example in its `config.ps1` values,
its pane size,
and the key,
resize and capture calls in its `run.sh`;
each case's `Done` paragraph states those values.

## Case results

### Segments finishing at different times while typing

Done:
80 by 24 pane,
`ProtoReservedRows = 1`,
single layout with separator ` | `,
and segments at 0.6,
1.1 and 1.6 s with texts `CLOCK 12:00`,
`GIT main` and `USER me`.
Typed `echo `,
`hel`,
`lo`,
` world` and `!` at 300,
850,
1250,
1800 and 2150 ms,
then Enter at 2500 ms.
The segment timers fired at 0.620,
1.158 and 2.108 s.

```text
# screen capture: segments-typing, 80x24
initial:
 2|PS>
after s1, t+757:
 1|CLOCK 12:00
 2|PS> echo
after s2, t+1256:
 1|CLOCK 12:00 | GIT main
 2|PS> echo hel
after s3 is due but its action has not started, t+1726:
 1|CLOCK 12:00 | GIT main
 2|PS> echo hello
after a later key, t+2356:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world!
after Enter, t+2898:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world!
 3|hello
 4|world!
 5|CLOCK 12:00 | GIT main | USER me
 6|PS>
```

Outcome:
right for display and typing.
Each segment appeared in its own reserved row position when its timer action ran,
the typed text and cursor stayed intact,
and typing continued.
The third segment's action started at 2.108 s rather than at its 1.6 s due time,
drawn before its action returned and completed when the next key arrived.
The new prompt kept the previous segment values because the prototype never clears its result files.

### A segment finishing after Enter

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.4 s with `OLD-SEGMENT` and s2 at 2.0 s with `LATE-OLD`.
Typed `Write-Output "done"` at 100 ms and pressed Enter at 950 ms.
Captured the new prompt at 1406 ms,
then waited without keys for s2,
typed `x` at 2800 ms,
then Ctrl+U and Enter at 3200 and 3300 ms.

```text
# screen capture: segment-after-enter, 80x24
before Enter, t+756:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
new prompt before s2, t+1406:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT
 5|PS>
late s2 with no key, t+2611:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS>
after typing x, t+3006:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS> x
next prompt after Ctrl+U and Enter, t+3706:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS>
 6|OLD-SEGMENT | LATE-OLD
 7|PS>
```

Outcome:
right for placement and typing.
The new prompt had already shown the old segment value `OLD-SEGMENT` on its reserved row
because the prototype keeps its result files.
The late segment painted on the active new prompt's reserved row,
which is the row over `PS>`,
and the typed `x` went to the prompt row.
The late event action blocked from the start of its redraw until the `x` key,
which is the blocking described in section `InvokePrompt from an event action blocks at the end of Render until a key`.
The stale value stayed across the next prompt.

### A segment finishing while a command prints output

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.4 s with `BEFORE` and s2 at 1.0 s with `DURING-OUTPUT`.
Typed `1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }` at 150 ms
and pressed Enter at 850 ms.
Captured before Enter at 750 ms,
during output at 1450 ms,
later at 1900 ms and 2700 ms,
then typed `1` and pressed Enter at 3050 ms.
The s2 action ran at 1.121 s and returned in 2 ms while the command was printing.

```text
# screen capture: segment-during-command-output, 80x24
before Enter, t+757:
 1|BEFORE
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
during output after s2, t+1458:
 1|BEFORE | DURING-OUTPUT
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }out-3
 3|out-1
 4|out-2
still printing, t+1906:
 1|BEFORE | DURING-OUTPUT
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }out-3
 3|out-4
 4|out-5
after command returned, t+2709:
 1|BEFORE | DURING-OUTPUT
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }out-3
 3|out-4
 4|out-5
 5|out-6
 6|BEFORE | DURING-OUTPUT
 7|PS>
next prompt, t+3408:
 1|BEFORE | DURING-OUTPUT
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }out-3
 3|out-4
 4|out-5
 5|out-6
 6|BEFORE | DURING-OUTPUT
 7|PS> 1
 8|1
 9|BEFORE | DURING-OUTPUT
10|PS>
```

Outcome:
wrong,
and mending at the next prompt for the prompt layout while the damaged output stayed.
`InvokePrompt` drew the prompt rows over the command's output
while the command was printing:
`out-3` was glued to the command line on row 2,
`out-4` and `out-5` overwrote `out-1` and `out-2` on rows 3 and 4,
and `out-3` and `out-4` were lost from the output.
The new prompt on rows 6 and 7 had the correct layout.
The next prompt on rows 9 and 10 had the correct layout.

### Clear screen (Ctrl+L)

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.5 s with `LEFT` and s2 at 1.5 s with `RIGHT`.
Pressed Ctrl+L at 800 ms,
captured before and after,
waited without keys past s2's due time,
typed `x` at 2100 ms,
then Ctrl+U and Enter at 2500 and 2600 ms.

```text
# screen capture: clear-screen, 80x24
after s1, t+706:
 1|LEFT
 2|PS>
after Ctrl+L, t+917:
 1|LEFT
 2|PS>
after s2 was due, before a key, t+1917:
 1|LEFT
 2|PS>
after typing x, t+2312:
 1|LEFT | RIGHT
 2|PS> x
next prompt, t+2959:
 1|LEFT | RIGHT
 2|PS>
 3|LEFT | RIGHT
 4|PS>
```

Outcome:
right for clear screen,
and right after the next key.
Ctrl+L cleared the screen and PSReadLine called the prompt function again,
so the reserved row `LEFT` reappeared immediately rather than waiting for a segment result.
The s2 action did not start until after the `x` key at 2100 ms,
even though its timer was due at 1.5 s;
its log line `timer-fire s2` appeared at t+2121 ms.
After the key,
both rows were redrawn with `LEFT | RIGHT` and the typed `x`.

### Completion listing (Tab twice)

Done:
80 by 24 pane,
one reserved row,
single layout,
working directory holding `alpha-1` through `alpha-8`,
s1 at 0.4 s with `LEFT` and s2 at 1.4 s with `RIGHT`.
Typed `Get-ChildItem alpha-` at 900 ms,
pressed Tab at 1050 ms and 1200 ms,
captured the listing at 1350 ms,
waited without keys for s2,
pressed Right at 2150 ms,
then Ctrl+C at 2500 ms and Enter at 2850 ms.

```text
# screen capture: completion-listing, 80x24
listing shown, t+1357:
 1|LEFT
 2|PS> Get-ChildItem ./alpha-
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 4|LEFT
 5|PS> Get-ChildItem ./alpha-
after key Right, t+2358:
 1|LEFT
 2|PS> Get-ChildItem ./alpha-
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 4|LEFT | RIGHT
 5|PS> Get-ChildItem ./alpha-
after Ctrl+C, t+2710:
 1|LEFT
 2|PS> Get-ChildItem ./alpha-
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 4|LEFT | RIGHT
 5|PS> Get-ChildItem ./alpha-^C
 6|LEFT | RIGHT
 7|PS>
next prompt, t+3209:
 1|LEFT
 2|PS> Get-ChildItem ./alpha-
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 4|LEFT | RIGHT
 5|PS> Get-ChildItem ./alpha-^C
 6|LEFT | RIGHT
 7|PS>
 8|LEFT | RIGHT
 9|PS>
```

Outcome:
right.
Tab completion printed the listing between the old prompt rows and a reprinted prompt block,
putting the current prompt at rows 4 and 5.
When s2 painted,
it updated the reserved row of the current prompt block to `LEFT | RIGHT` on row 4,
which is the row over the current `PS>` at row 5,
and left the listing on row 3 intact.
The old `LEFT` on row 1 and the old prompt on row 2 stayed in scrollback.
Ctrl+C cancelled the line and drew a clean current prompt block.

### History search (Ctrl+R)

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.3 s with `LEFT` and s2 at 2.8 s with `RIGHT`.
Ran `Write-Output history-target-one` at 1000 ms
and `Write-Output another-entry` at 1500 ms,
pressed Ctrl+R at 2100 ms,
typed `target` at 2400 ms,
waited without keys for s2,
then pressed Enter at 3500 ms and again at 4000 ms.

```text
# screen capture: history-search, 80x24
reverse search open, t+2306:
 1|LEFT
 2|PS> Write-Output history-target-one
 3|history-target-one
 4|LEFT
 5|PS> Write-Output another-entry
 6|another-entry
 7|LEFT
 8|PS>
 9|bck-i-search: _
after typing target, t+2607:
 1|LEFT
 2|PS> Write-Output history-target-one
 3|history-target-one
 4|LEFT
 5|PS> Write-Output another-entry
 6|another-entry
 7|LEFT
 8|PS> Write-Output history-target-one
 9|bck-i-search: target_
after s2 was due, no key, t+3306:
 1|LEFT
 2|PS> Write-Output history-target-one
 3|history-target-one
 4|LEFT
 5|PS> Write-Output another-entry
 6|another-entry
 7|LEFT | RIGHT
 8|PS> Write-Output history-target-one
 9|bck-i-search: target_
after accepting the search, t+3806:
 1|LEFT
 2|PS> Write-Output history-target-one
 3|history-target-one
 4|LEFT
 5|PS> Write-Output another-entry
 6|another-entry
 7|LEFT | RIGHT
 8|PS> Write-Output history-target-one
 9|history-target-one
10|LEFT | RIGHT
11|PS>
next prompt, t+4308:
 1|LEFT
 2|PS> Write-Output history-target-one
 3|history-target-one
 4|LEFT
 5|PS> Write-Output another-entry
 6|another-entry
 7|LEFT | RIGHT
 8|PS> Write-Output history-target-one
 9|history-target-one
10|LEFT | RIGHT
11|PS>
12|LEFT | RIGHT
13|PS>
```

Outcome:
right.
PowerShell's reverse search shows `bck-i-search: target_` on a status row under the prompt row,
not in place of the prompt row.
When s2 painted while the search was open,
it updated row 7 to `LEFT | RIGHT` and left rows 8 and 9 intact.
Accepting the search ran the found command,
printed `history-target-one` on row 9,
and drew a clean prompt block on rows 10 and 11.

### A typed line long enough to wrap

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.5 s with `LEFT` and s2 at 1.1 s with `LATE-SEGMENT`.
Typed `Write-Output ` followed by 90 `x` characters at 200 ms,
so the cursor moved to the continuation row.
Captured at 450 ms,
then after s1 drew at 900 ms,
then after s2's due time with no key at 1800 ms.
Typed `Z` at 1900 ms,
then Ctrl+U at 2350 ms,
then `1` and Enter at 2700 and 2850 ms.

```text
# screen capture: long-typed-line-wrap, 80x24
before s1, t+456:
 2|PS> Write-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxx
after s1, t+907:
 1|LEFT
 2|PS> Write-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxx
after s2 was due, no key, t+1807:
 1|LEFT
 2|PS> Write-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxx
after typing Z, t+2156:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxxZ
after Ctrl+U, t+2555:
 1|LEFT | LATE-SEGMENT
 2|PS>
next prompt, t+3209:
 1|LEFT | LATE-SEGMENT
 2|PS> 1
 3|1
 4|LEFT | LATE-SEGMENT
 5|PS>
```

Outcome:
right for the wrapped typed line,
and the second segment waited for the next key.
s1 drew `LEFT` on row 1 and kept the wrapped line on rows 2 and 3,
including the cursor on row 3.
s2's action was queued behind s1's blocked action and did not draw until `Z` was typed.
Once `Z` was typed,
both segments appeared on row 1 and `Z` appeared at the end of the wrapped line on row 3.
The cursor stayed on the continuation row until Ctrl+U cleared the line.
No segment text overwrote the typed line.

### A command of several lines

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 1.0 s with `LEFT` and s2 at 1.8 s with `LATE-SEGMENT`.
Typed `Write-Output "one` at 200 ms and pressed Enter at 450 ms to reach PowerShell's `>>` continuation prompt.
Captured at 800 ms,
then after s1 at 1600 ms,
then after s2's due time with no key at 2400 ms.
Typed `two"` at 2600 ms,
pressed Enter at 3100 ms,
then Enter again at 3700 ms.

```text
# screen capture: multiline-command, 80x24
at continuation before s1, t+845:
 2|PS> Write-Output "one
 3|>>
after s1, t+1650:
 1|LEFT
 2|PS> Write-Output "one
 3|>>
after s2 was due, no key, t+2547:
 1|LEFT
 2|PS> Write-Output "one
 3|>>
after typing two", t+2925:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output "one
 3|>> two"
after Enter, t+3552:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output "one
 3|>> two"
 4|one
 5|two
 6|LEFT | LATE-SEGMENT
 7|PS>
next prompt, t+4195:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output "one
 3|>> two"
 4|one
 5|two
 6|LEFT | LATE-SEGMENT
 7|PS>
 8|LEFT | LATE-SEGMENT
 9|PS>
```

Outcome:
right for display and continuation.
s1 drew row 1 and left the typed command on row 2 and `>>` on row 3 intact.
s2 waited behind s1's blocked action until `two"` was typed.
After the key,
both segments appeared on row 1 and `two"` was added to the continuation row on row 3.
Enter ran the command,
printed `one` on row 4 and `two` on row 5,
and drew a clean prompt block on rows 6 and 7.

### Change of window size

Done:
80 by 24 pane until a resize to 30 by 24,
one reserved row,
single layout,
s1 at 0.4 s with `ALPHA-123456789` and s2 at 1.9 s with `BETA-123456789`.
Typed `typed` at 150 ms,
captured after s1 at 800 ms,
pressed Right at 950 ms to release s1's blocked action,
resized to 30 columns at 1300 ms,
captured at 1550 ms and 2400 ms without keys,
typed `!` at 2600 ms,
then Ctrl+U and Enter at 3050 and 3200 ms.

```text
# screen capture: window-resize, 80x24 then 30x24
after s1 at 80 columns, t+813:
 1|ALPHA-123456789
 2|PS> typed
before resize, t+1159:
 1|ALPHA-123456789
 2|PS> typed
after resize to 30 columns, before s2, t+1559:
 (no non-blank row; cursor 0,0)
after s2 was due, no key, t+2408:
 (no non-blank row; cursor 0,0)
after key !, t+2988:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|PS> typed!
next prompt, t+3829:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|PS>
 4|ALPHA-123456789 | BETA-1234567
 5|89
 6|PS>
```

Outcome:
wrong and staying for a repaint after a resize in this terminal.
The resize blanked the pane until the next key.
Two control runs in the same container and tmux kept the pane through the same 80 to 30 column resize:
a plain `pwsh` prompt,
and a two-line prototype-style prompt with no repaint.
The blank appeared after an `InvokePrompt` repaint had written the rows.
After the `!` key,
the prompt was redrawn at 30 columns:
the raw joined row of 32 characters wrapped so `89` landed on row 2
and `PS> typed!` moved to row 3.
The next prompt reproduced the same wrapped layout on rows 4 to 6.
`ExtraPromptLineCount` stayed at 1 while the row occupied two physical rows,
so another repaint at 30 columns would clear the wrong rows.

### Prompt at the bottom row

Done:
80 by 8 pane,
one reserved row,
single layout,
s1 at 0.9 s with `SHORT`,
s2 at 1.6 s with `WIDE-` plus 90 `x` characters,
and s3 at 2.3 s with `HUGE-` plus 200 `y` characters.
Ran `1..20` at 150 ms and pressed Enter at 300 ms so the prompt sat at the bottom rows.
Pressed Right at 1500 and 2150 ms to release the blocked actions,
typed `ok` at 2900 ms,
then Ctrl+C at 3300 ms and Enter at 3650 ms.

```text
# screen capture: bottom-row-scroll, 80x8
prompt at bottom before s1, t+836:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 8|PS>
after short s1, t+1421:
 7|SHORT
 8|PS>
after wide s2, t+2150:
 1|16
 2|17
 3|18
 4|19
 5|20
 6|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 7|xxxxxxxxxxxxxxxxxxxxxxx
 8|PS>
after huge s3, t+2807:
 1|19
 2|20
 3|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
after typing ok, t+3168:
 1|19
 2|20
 3|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS> ok
after Ctrl+C, t+3519:
 1|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 2|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 3|PS> ok^C
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
next prompt, t+4028:
 1|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 2|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 3|PS>
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
```

Outcome:
wrong and staying.
The short segment painted on row 7 over the prompt row without scrolling,
which looked right.
The wide segment wrapped across rows 6 and 7 and scrolled the pane up one row,
while the prompt stayed on row 8.
The huge segment repeated the old `SHORT | WIDE` row on rows 3 and 4,
wrapped its own text over rows 5 to 7,
and left `PS>` on row 8;
the prompt still worked for typing `ok` on row 8,
but the rows over it held stale duplicated segment text.
Ctrl+C and Enter drew another prompt with the same overlong rows over row 8,
so the damaged rows stayed.

### First line wider than the window, whole-segment wrap with two reserved rows

Done:
60 by 12 pane,
`ProtoReservedRows = 2`,
wrap layout with width 60 and separator ` | `,
s1 at 0.4 s with `USER masked-***`,
s2 at 1.2 s with `GIT branch main`,
and s3 at 1.8 s with `CLOCK 2026-12-20 12:34:56`.
The joined width with separators is 61 characters,
over the 59-column limit used by the wrap layout.
Typed `echo ` at 200 ms,
`o` at 1050 ms,
`k` at 1800 ms and `!` at 2550 ms,
then pressed Enter at 3000 ms.

```text
# screen capture: wide-whole-wrap-two-reserved, 60x12
after s1, t+856:
 1|USER masked-***
 3|PS> echo
after s2, t+1656:
 1|USER masked-*** | GIT branch main
 3|PS> echo o
after s3, t+2418:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok
after the later key, t+2834:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
after Enter, t+3358:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|CLOCK 2026-12-20 12:34:56
 7|PS>
```

Outcome:
right.
The layout kept each segment whole:
row 1 held `USER` and `GIT`,
and row 2 held the entire clock segment on a line of its own.
The prompt row on row 3 and the typed text `echo ok` stayed intact.
After Enter,
the new prompt reserved rows 5 and 6 and placed `PS>` at row 7.
`ProtoReservedRows = 2` gave PSReadLine the two rows it needed to clear and redraw.

### First line wider than the window, whole-segment wrap with one reserved row

Done:
60 by 12 pane,
`ProtoReservedRows = 1`,
wrap layout with width 60,
`ProtoOverflowExtra = $true` so the prompt emitted the second layout row anyway,
the same three segments and timings as the two-row case,
and a fourth segment at 3.4 s with `LATER`.
Typed `echo `,
`o`,
`k` and `!` at 200,
1050,
1800 and 2550 ms,
pressed Enter at 3000 ms,
then waited without keys for `LATER` and captured at 4200 ms,
then typed `z` at 4400 ms and pressed Ctrl+U and Enter at 4800 and 4950 ms.

```text
# screen capture: wide-whole-wrap-one-reserved, 60x12
after s3, t+2409:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok
after the new prompt, t+3508:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|CLOCK 2026-12-20 12:34:56
 7|PS>
after s4 was due, no key, t+4205:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|USER masked-*** | GIT branch main
 7|CLOCK 2026-12-20 12:34:56 | LATER
 8|PS>
after typing z, t+4656:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|USER masked-*** | GIT branch main
 7|CLOCK 2026-12-20 12:34:56 | LATER
 8|PS> z
next prompt, t+5307:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|USER masked-*** | GIT branch main
 7|CLOCK 2026-12-20 12:34:56 | LATER
 8|PS>
 9|USER masked-*** | GIT branch main
10|CLOCK 2026-12-20 12:34:56 | LATER
11|PS>
```

Outcome:
wrong,
and mending only for a freshly drawn prompt.
The first paint with three prompt rows looked right on rows 1 to 3
even though only one row was reserved and `ExtraPromptLineCount` was 1,
because PSReadLine wrote the three prompt rows over the old prompt block.
The next repaint,
when `LATER` arrived at 3.4 s,
cleared only `ExtraPromptLineCount + 1` rows from `_initialY - 1`,
leaving the stale first line on row 5,
duplicating the first line on row 6,
and moving the prompt down to row 8.
A fresh prompt from Enter drew rows 9 to 11 correctly,
but a later repaint would again start one row too low.

### First line wider than the window, raw single layout

Done:
40 by 12 pane,
one reserved row,
single layout,
s1 at 0.4 s with `SEG1-` plus 15 `a` characters,
s2 at 0.9 s with `SEG2-` plus 15 `b` characters,
and s3 at 1.4 s with `SEG3-` plus 15 `c` characters.
Each segment is 20 characters and the joined results exceed the 40-column pane.
Typed `c` at 1000 ms,
`m` at 1800 ms and `d` at 2550 ms,
then Ctrl+C at 3000 ms and Enter at 3400 ms.

```text
# screen capture: wide-raw-one-row, 40x12
after s1, t+857:
 1|SEG1-aaaaaaaaaaaaaaa
 2|PS>
after s2 and s3 drew, t+1656:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 3|bbb | SEG3-ccccccccccccccc
 4|PS>
after typing cmd, t+2807:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 3|bbb | SEG3-ccccccccccccccc
 4|PS> cmd
after Ctrl+C, t+3259:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 3|bbb | SEG3-ccccccccccccccc
 4|PS> cmd^C
 5|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 6|bbb | SEG3-ccccccccccccccc
 7|PS>
next prompt, t+3756:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 3|bbb | SEG3-ccccccccccccccc
 4|PS> cmd^C
 5|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 6|bbb | SEG3-ccccccccccccccc
 7|PS>
 8|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 9|bbb | SEG3-ccccccccccccccc
10|PS>
```

Outcome:
wrong and staying.
The screen held the first physical line twice on rows 1 and 2,
the rest of the wrapped row on row 3,
and `PS>` pushed to row 4.
The prompt row still accepted typed `cmd` on row 4,
but the layout carried a duplicate line and the prompt height no longer matched `ExtraPromptLineCount`.
Fresh prompts from Ctrl+C and Enter showed the 66-character joined line wrapped over two rows
and `PS>` on the row under them,
yet another repaint would again clear too few rows.

### A single segment wider than the window

Done:
40 by 12 pane,
`ProtoReservedRows = 2`,
wrap layout with width 40 and `ProtoTruncate = $true`,
and one segment at 0.4 s:
`LONG-SEGMENT-` plus 45 `z` characters,
58 characters total.
Captured at 850 ms,
pressed Right at 1000 ms,
then typed `1` and pressed Enter at 1500 and 1650 ms.

```text
# screen capture: segment-wider-than-window, 40x12
after the 58-character segment, t+855:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|PS>
after Right released the blocked action, t+1305:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|PS>
next prompt, t+2007:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|PS> 1
 4|1
 5|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 7|PS>
```

Outcome:
wrong and staying.
The prototype truncated the row to width minus one,
39 characters,
so the last 19 `z` characters were lost from the screen.
A whole-segment layout cannot fit a segment wider than a row;
without truncation it wraps and breaks rows as in section `First line wider than the window, raw single layout`.
The next prompt kept the same truncated row and kept `PS>` on the third row.

### Late result arriving at the Enter transition

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.4 s with `OLD-SEGMENT` and s2 at 1.5 s with `LATE-OLD`.
Typed `Write-Output "done"` at 100 ms.
s1's action drew the prompt and blocked until the Enter key sent at 2600 ms.
Pressed Enter while it was blocked,
so s1 returned at 2607 ms and the queued s2 action ran at the same millisecond.
Captured at 1100 ms before Enter,
at 3306 ms after Enter and s2,
typed `x` at 3500 ms,
then Ctrl+U and Enter at 3900 and 4050 ms.

```text
# screen capture: late-result-after-enter, 80x24
before s1, t+606:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
while s1 was blocked, t+1107:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
after Enter and s2, t+3306:
 1|OLD-SEGMENT | LATE-OLD
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS>
after typing x, t+3705:
 1|OLD-SEGMENT | LATE-OLD
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS> x
next prompt, t+4406:
 1|OLD-SEGMENT | LATE-OLD
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS>
 6|OLD-SEGMENT | LATE-OLD
 7|PS>
```

Outcome:
right for the prompt block and typed line;
the previous prompt's reserved row changed after Enter.
The queued s2 action redrew the old prompt block on rows 1 and 2
while the command was finishing,
so row 1 changed from `OLD-SEGMENT` to `OLD-SEGMENT | LATE-OLD` after Enter.
The new prompt on rows 4 and 5 also showed `OLD-SEGMENT | LATE-OLD` and accepted `x` on row 5.
No command output was damaged in this case,
unlike section `A segment finishing while a command prints output`.

## Answer

Yes,
PowerShell on Linux can show its prompt at once and repaint segments while the user types,
using a `prompt` function that reads each result
and the PSReadLine public method `[Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()`
with `Set-PSReadLineOption -ExtraPromptLineCount` set to the number of segment rows over the prompt row.
In the recorded runs:
the prompt appeared at once,
each arriving result called `prompt` again and painted its segment into the reserved row area
while the user typed,
typed text and cursor kept their place including a wrapped typed line and a `>>` continuation,
history search kept its status row,
completion listings stayed attached to the updated prompt,
Ctrl+L redrew the whole prompt with segment rows,
and whole-segment wrapping to a second reserved row moved the clock segment as a whole.

What breaks it:

- Event actions do run while PSReadLine waits for a key,
  through PSReadLine's 300 ms idle wait loop.
  But after an event action paints with `InvokePrompt()`,
  `Render()` ends by reading `[Console]::CursorLeft` and `[Console]::CursorTop`;
  on Linux that cursor report blocks on the syntax input reader lock held by PSReadLine's waiting `ReadKey` thread until the next key.
  So while the user is idle,
  the first arriving result paints immediately and later results queue until a key;
  one key releases the queued actions together.
  When the user keeps typing,
  keys release each repaint.
- A timer action started at the next 300 ms poll,
  so displayed arrival lagged the scheduled due time by up to about 0.7 s in these runs,
  and could lag longer behind a blocked action or after Ctrl+L.
- An event action that runs while a command prints output calls `InvokePrompt()` with the prompt row in the wrong place,
  overwriting output lines and gluing output to the command line.
- `InvokePrompt()` clears and redraws only `ExtraPromptLineCount + 1` rows from `_initialY - ExtraPromptLineCount`.
  Any wrapped row beyond the reserved count duplicates lines and shifts rows on a later repaint.
  Whole-segment wrapping works when the configured reserved rows cover the layout rows;
  a single segment wider than a row cannot move whole to any row,
  and truncating it loses text.
- At the bottom row,
  overlong rows wrap and scroll,
  leaving stale duplicated segment rows while `PS>` stays usable on the bottom row.
- After an `InvokePrompt` repaint,
  resizing the tmux 3.3a pane blanked the screen until the next key;
  a plain PowerShell prompt and a multiline prompt without a repaint kept their content through the same resize.
- Segment state persisted across prompts,
  so old values appeared as placeholders,
  a late result painted on a later prompt,
  and a queued result at the Enter transition also changed the previous prompt's reserved row.
  Stopping what a prompt starts at Enter and resetting each prompt's results were not implemented in this prototype.

All wrong prompt displays in the cases either stayed wrong by design
(raw overflow,
truncation,
bottom-row wrapping,
one reserved row for a wrapped layout) or mended at a fresh prompt while the damaged rows stayed in scrollback.
The command-output case damaged output permanently.

## What differs from bash

Compared with [the bash repaint record][bash-repaint]:

- Bash painted with a separate writer process writing escape sequences to the terminal,
  with no way for bash to redraw its prompt on request.
  PowerShell repainted through PSReadLine's `InvokePrompt()` and its prompt function,
  with no separate writer process.
- Bash's forced repaint and normal redisplay shifted or detached the first line in wrapped-line,
  `PS2`,
  completion and clear-screen cases.
  PowerShell's `InvokePrompt()` preserved the wrapped typed line,
  the `>>` continuation rows and the completion listing position,
  and Ctrl+L redrew the reserved segment row instead of losing it until the next result.
- In bash,
  a completion listing pushed the prompt down and detached the first line until the next segment repaint.
  In PowerShell the current prompt block with its reserved row sat under the listing and updated in place,
  although the old prompt rows stayed in scrollback.
- In bash,
  history search replaced the prompt row with `(reverse-i-search)`.
  In PowerShell the reverse search text was a status row under the prompt row,
  so `InvokePrompt()` updated the prompt row without touching the search row.
- Both share the same class of late-result and command-output failures:
  a bash writer painted over a command's output rows,
  and a PowerShell event action called `InvokePrompt()` over a printing command's output.
  Both lost or glued output lines.
- In bash,
  Ctrl+L cleared the first line and readline redrew only its last line.
  In PowerShell,
  Ctrl+L kept the segment row because PSReadLine's clear-screen path calls the prompt function again.
- In bash,
  the writer had to be anchored by cursor save and restore and reserved newline rows.
  In PowerShell,
  the row count is declared once with `ExtraPromptLineCount` and the prompt function returns all rows of the prompt;
  adding an unpredicted wrapped row breaks the same way in both.
- PowerShell ties the repaint to the event loop and the standard input reader lock,
  adding the key-dependent blocking and the 300 ms idle quantization that bash's separate writer did not have.

## What rests on Linux and would have to be shown again on Windows

These parts of the result are from Linux and would need their own Windows run:

- The terminal protocol:
  tmux 3.3a screen capture,
  its handling of cursor position reports and reflow,
  and the fact that the resize blanking appeared after `InvokePrompt`.
  OdyTTY was not probed even on Linux.
- How a process is started and ended:
  the prototype ran one `pwsh` process per container with `podman run`,
  a throwaway `HOME`,
  and `tmux` panes.
- The .NET cursor-position read and the standard input reader lock that make `InvokePrompt()` block until a key:
  `TryGetCursorPosition` and `SyncTextReader` are Unix implementations.
  The Windows console has its own cursor API and input path,
  so whether `InvokePrompt()` from an event action blocks there,
  and whether it blocks differently,
  was not measured.
- Signals and terminal-size changes:
  the SIGWINCH behavior behind the resize case and the container's process start and stop are Linux behavior.
- The shell startup path:
  `$HOME/.config/powershell/Microsoft.PowerShell_profile.ps1`,
  `TERM=screen-256color` and `/opt/microsoft/powershell/7-lts` are Linux paths and settings.

[planning]: ../bash-prompt-to-replace-starship.md
[bash-repaint]: repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md
