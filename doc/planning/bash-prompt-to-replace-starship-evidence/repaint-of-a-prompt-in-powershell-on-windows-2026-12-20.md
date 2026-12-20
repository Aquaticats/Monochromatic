# Repaint of a prompt's segments in PowerShell on Windows (2026-12-20)

State on 2026-12-20T12:35:00-05:00:
unapproved and non-final.
This file records one throwaway prototype's answer to one design question;
it makes no recommendation and changes no configuration.
Only the project declares work complete (rule `SGO`).

## Question

In PowerShell (`pwsh`) on Windows,
can a prompt be shown at once and each of its segments be painted when its own result arrives,
while the user types,
using what PowerShell itself offers for drawing its prompt again,
and what breaks it?

The owner's requirements in [the prompt planning record][planning],
section `What the owner requires`,
accept a broken display for asynchronous rendering,
require independent asynchronous segments,
keep bash and also support `pwsh` on Linux and Windows,
and expect a segment that does not fit to move as a whole.
The adopted rule from precedent says nothing a prompt starts stays running between prompts.
The same question was run on Linux;
[the Linux PowerShell record][linux-repaint] answers it there,
and its closing list names what that run left to Windows.

## What was done and checked

- Ran two local `libvirt` guests of Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0,
  made with the default size of 4 vCPUs and 8 GiB of memory.
  Each guest was destroyed after its runs and `mvm --backend libvirt list` no longer showed it.
- Installed Microsoft's `pwsh` 7.7.1 from the publisher's own release,
  `PowerShell-7.7.1-win-x64.zip`.
  Its SHA-256 was `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  which matches the line for that file in the release's `hashes.sha256`
  (that file is UTF-16LE).
- Recorded inside the guest:
  PowerShell `7.7.1`,
  PSReadLine `2.4.5` (bundled with that PowerShell),
  .NET `11.0.1`,
  Python `3.13.11`,
  pywinpty `3.1.2`,
  pyte `0.8.2`,
  and wcwidth `0.9.6`.
- Installed Python 3.13.11 from `python-3.13.11-amd64.exe`;
  its SHA-256 was `30d4654b3eac7ddfdf2682db4c8dcb490f3055f4f33c6906d6b828f680152101`,
  matching the `PACKAGE-cpython` checksum in the publisher's `python-3.13.11-amd64.exe.spdx.json`.
  The three wheel files came from PyPI under the versions `pypi.org` answered;
  each SHA-256 matched the digest the PyPI JSON gave for that file:
  pywinpty `d968dc4300b497f048318387781ed9931dc0038815f25b4f642a1749448769cb`,
  pyte `85db42a35798a5aafa96ac4d8da78b090b2c933248819157fc0e6f78876a0135`,
  wcwidth `a1e564ff7fc57c735e8d798048c2be7ccad6f6e8caa5e2e44979ec56b98aa85c`.
- Downloaded those files on the Linux host and pushed them into the guest.
  The guest could not read the large pushed files from the shared folder
  (`Error performing inpage operation`),
  so the guest downloaded the same URLs with `curl.exe`;
  both SHA-256 values inside the guest matched the host ones recorded there.
  Small harness files moved through the shared folder without error.
- Ran each case as a fresh `pwsh.exe -NoLogo` process inside a ConPTY created by pywinpty,
  with a throwaway `USERPROFILE`,
  `HOME`,
  `APPDATA` and `LOCALAPPDATA` under that case's folder,
  a throwaway working folder,
  and its profile at `Documents\PowerShell\Microsoft.PowerShell_profile.ps1`.
- The Python harness sent text,
  keys and window-size changes on a timeline;
  a reader thread fed the ConPTY output to a `pyte.Screen`;
  each capture printed the non-blank screen rows and the cursor from that screen.
  Quoted screen excerpts come from those captures,
  not from an expectation.
  Blank rows are omitted from excerpt blocks and row numbers still show.
  Trailing spaces are trimmed,
  so `PS> ` appears as `PS>`.
- Took every segment text as made-up fixture input,
  not as another program's output.
  Command output in the captures came from real commands run in that shell:
  `Write-Output "done"`,
  `Write-Output history-target-one`,
  `1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }`,
  `1..20`,
  `echo ok!`,
  and `1`.
- Read the upstream PSReadLine source at tag `v2.4.5`,
  `PSReadLine/ReadLine.cs` and `PSReadLine/Render.cs`,
  and checked its event loop and `InvokePrompt` against the captures.
  For the second run,
  `PSReadLine/BasicEditing.cs` and `PSReadLine/PublicAPI.cs` were read too,
  for the `AcceptLine` incomplete-input path and the parse-error `GetBufferState` overload.
- Ran a second guest of the same release and sizes,
  again verified against the same SHA-256 values,
  for the external-worker cases.
  In that run a Python worker process outside the shell started one child per segment,
  and the worker either wrote each result as a line on its standard output
  or replaced a result file in a watched folder.
  The shell registered `Process.OutputDataReceived` or `FileSystemWatcher` events with `Register-ObjectEvent`;
  each event action recorded the result and called `InvokePrompt()`.
  A `Set-PSReadLineKeyHandler -Key Enter` handler stopped the worker's Win32 job object,
  checked a process listing before and after,
  noted the command's start time,
  and called `AcceptLine`.
  The second run's cases were three results with no key on both routes,
  results while typing,
  Enter while results were pending followed by a command that printed for a second,
  a command of several lines,
  and `Ctrl+C` at the prompt.
  In the second run's event log excerpts in section `Case results`,
  the leading epoch column and trailing `thread=12` are omitted,
  and `...` shortens a path or the long typed line.
- Touched no host shell file,
  installed nothing on the host,
  and used no `git` inside the guest.
- Left no `pwsh` process running in the guest.
- Who wrote and checked:
  this Pi run wrote and checked this file;
  no second reviewer or independent check ran.

## Limits

- A pyte 0.8.2 screen fed by ConPTY shows what pyte held,
  not what Windows Terminal,
  the console host,
  or OdyTTY draws.
  None of those terminals was probed.
  ConPTY's own translation and pyte's autowrap,
  scroll and resize behavior are in the capture.
- Only `pwsh 7.7.1`,
  `PSReadLine 2.4.5`,
  `.NET 11.0.1` and Windows Server 2025 were run.
  The Linux record used `pwsh 7.4.7` and `PSReadLine 2.3.6`,
  so version differences are mixed with platform differences.
  In `PSReadLine 2.4.5` the default key-handler list had no `Ctrl+U` binding,
  and `Tab` was `TabCompleteNext`;
  recovery here used `Ctrl+C` (`CopyOrCancelLine`) and the completion listing used `Ctrl+Space` (`MenuComplete`).
  A raw `0x15` byte appeared on the screen as `^U` and did not clear the line.
- Width was counted with `[Console]::WindowWidth` and `.Length` in characters.
  Every fixture is ASCII;
  wide characters,
  combining characters and `unicode-width` were not tested.
- In the first run,
  each segment's result was a one-shot `System.Timers.Timer` event action in the shell process,
  standing for a result that arrives at its own time.
  Only its two worker cases started a real child process,
  with `Start-Process` and `Stop-Process`.
- The first prototype starts its timers once at profile load and keeps result files across prompts.
  It does not cancel work or clear results at Enter,
  and it does not start fresh timers for later prompts.
  A later prompt therefore shows previous values as placeholders,
  and a late result from a previous prompt can repaint a later prompt.
- In the second run,
  the worker was a Python script standing for the Rust program,
  and one worker process started at profile load for the whole shell session,
  not one for each prompt.
  Its children and grandchildren were real Python processes,
  used by the two process-listing cases;
  the worker's `hold` flag made a child start a sleeping grandchild.
  The job object was created and the worker assigned immediately after `Start`;
  a child created before that assignment would escape the job,
  though the process listings showed every child and grandchild present before Enter
  and none after it.
  The Enter key handler checked PSReadLine's parse errors for `IncompleteInput` before deciding to stop the worker;
  that check was tested on one multiline command.
  `Ctrl+C` at the prompt did not invoke the Enter handler,
  and the single worker went on painting the new prompt;
  starting a fresh worker for each prompt was not implemented.
- The `before-enter` hook was not run,
  and overriding Enter beyond checking parse errors,
  stopping the job object and calling `AcceptLine` was not run on other PSReadLine keys.
- Timings are observations from one guest and one run of each case,
  not a throughput claim.
  Event actions started on PSReadLine's 300 ms idle poll,
  so their start lagged their due time by up to about 0.3 s.
- The harness sends raw control bytes and escape sequences to ConPTY,
  not Windows Terminal key events.
  A real Windows Terminal or console host was not driven.
- The PSReadLine source was read,
  but the .NET runtime's Windows console implementation was not.
  The conclusion that the Windows cursor-position read does not block on input
  rests on measured `InvokePrompt` return times and the PSReadLine source.
- Each wrong case ended with a fresh prompt from `Ctrl+C`,
  or from Enter where noted.
  Corrupted rows stayed in scrollback;
  nothing rewrote scrollback history.

## What PowerShell offers and what it does

PowerShell draws its prompt by calling the function `prompt`.
PSReadLine 2.4.5 offers the pieces the Linux run found:

- `Set-PSReadLineOption -ExtraPromptLineCount N`
  tells PSReadLine how many rows sit over the row that carries the cursor.
- `[Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()`
  blanks `ExtraPromptLineCount + 1` rows from `_initialY - ExtraPromptLineCount`,
  calls `GetPrompt()`,
  which invokes the PowerShell `prompt` function,
  writes the new prompt text,
  updates `_initialX` and `_initialY`,
  calls `Render()`,
  and restores the cursor.
  The source read was `PSReadLine/ReadLine.cs` at tag `v2.4.5`,
  lines 1066 to 1114.

`prompt` is evaluated again on every `InvokePrompt()` call,
so a background result can be turned into prompt text by making `prompt` read the result
and asking PSReadLine to redraw.
No separate writer process wrote to the terminal in this prototype.

### Event actions run while PSReadLine waits for a key

They do.
PSReadLine 2.4.5 reads keys on a separate thread and its pipeline thread waits on handles
with `WaitHandle.WaitAny(..., 300)`;
on a timeout with event subscribers it runs a small PowerShell pipeline to process events
(`PSReadLine/ReadLine.cs` at tag `v2.4.5`,
lines 169 to 245).

A timer event action with logging only and no `InvokePrompt` fired at an idle prompt with no key sent:
due at 1.0 s it fired at 1.306 s,
and due at 2.0 s it fired at 2.256 s.

```text
# screen capture: probe-event-at-idle, 80x24
after s1, no key:
 2|PS>
after s2, no key:
 2|PS>
after typing x:
 2|PS> x
```

The timer actions ran while PSReadLine waited,
but they did not change the screen because no repaint was called.

A `Register-EngineEvent -SourceIdentifier PowerShell.OnIdle` subscriber
fired repeatedly at an idle prompt with no key sent:
four actions at 0.36,
0.68,
0.98 and 1.30 s after timers started,
then no more while `x` sat in the buffer.
That matches PSReadLine skipping OnIdle when the buffer is not empty
(`PSReadLine/ReadLine.cs`,
the `bufferLen > 0` branch over the OnIdle subscriber).

### InvokePrompt from an event action returns without a key

On Windows,
calling `InvokePrompt()` from a timer event action drew the prompt and returned at once without any key.
A log of two timer actions with no keys sent:

```text
# events.log excerpt: probe-invoke-at-idle
17:32:42.417 timer-fire s1
17:32:42.420 before-invoke s1
17:32:42.429 prompt-called
17:32:42.443 after-invoke s1
17:32:43.386 timer-fire s2
17:32:43.387 before-invoke s2
17:32:43.391 prompt-called
17:32:43.398 after-invoke s2
```

The screen held `FIRST` after the first action and `FIRST | SECOND` after the second,
with no key sent:

```text
# screen capture: probe-invoke-at-idle, 80x24
after s1, no key:
 1|FIRST
 2|PS>
after s2, no key:
 1|FIRST | SECOND
 2|PS>
after typing x:
 1|FIRST | SECOND
 2|PS> x
```

This differs from the Linux record,
where `InvokePrompt()` from an event action blocked at the end of `Render()`
until the next key because the cursor-position read waited on the input reader lock.
On Windows the measured return took 4 to 12 ms with no key.
The PSReadLine 2.4.5 source shows the read is `console.CursorLeft` and `console.CursorTop`
(`PSReadLine/ReadLine.cs` lines 1107 to 1108;
`RenderData.UpdateConsoleInfo` in `PSReadLine/Render.cs` lines 117 to 123),
and the Windows console answered it while PSReadLine waited for a key.

Consequences seen in the cases:

- While the user is idle,
  every arriving result painted at the next 300 ms poll and returned;
  results did not queue behind a blocked action.
- While the user typed,
  each key and event released promptly,
  and results painted while typing continued.
- `Ctrl+L` called the prompt function again,
  and the reserved row came back with the same segment value.
- Calling `InvokePrompt()` while a command printed output
  still used the old prompt coordinates and wrote over the command's output.
- Calling `InvokePrompt()` after a prompt block from Enter used that new block's coordinates,
  so a late result painted on the current prompt's reserved row,
  not on the old one.

### A result from a process outside the shell

The second run tested two routes for a result written by a process outside the shell,
with three results arriving at 0.5,
1.1 and 1.7 s and no key sent at all:

- The worker's standard output:
  the profile started the worker as a `System.Diagnostics.Process` with redirected standard output,
  registered `Register-ObjectEvent -InputObject $proc -EventName OutputDataReceived`,
  and called `BeginOutputReadLine()`.
  Each event action read `$Event.SourceEventArgs.Data`,
  which is one complete stdout line `id|text`,
  wrote the text into the prompt's result folder,
  and called `InvokePrompt()`.
- A folder the worker wrote:
  the worker wrote each result to `id.tmp` and replaced it with `id.txt`,
  a `System.IO.FileSystemWatcher` watched the folder with `Filter = '*'`,
  and `Register-ObjectEvent` registered `Created`,
  `Changed` and `Renamed`.
  The action ignored non-`.txt` paths,
  read the file once,
  skipped a segment id it had already seen,
  wrote nothing itself,
  and called `InvokePrompt()`.

Both routes delivered all three results with no key pressed,
so the case decided on the stdout route for the later cases:
one event per result,
no temporary files,
and no duplicate events.
The FileSystemWatcher route worked,
but its log showed duplicate events for each `.tmp` write and `.txt` replacement,
and its results painted later:
`FIRST` appeared at 1.043 s after t0 (due at 0.5 s),
`SECOND` at 1.376 s (due at 1.1 s),
and `THIRD` at 2.353 s (due at 1.7 s),
while the stdout route painted `FIRST` at 0.757 s,
`SECOND` at 1.409 s and `THIRD` at 2.052 s.
In both routes the visibility lag is the 300 ms PSReadLine poll;
FileSystemWatcher's extra temporary-file events took extra polls.

### Ending the worker tree from the Enter handler

PSReadLine 2.4.5's `AcceptLineImpl` parses the buffer and,
when any parse error has `IncompleteInput`,
inserts a newline and returns without accepting the line
(`PSReadLine/BasicEditing.cs` at tag `v2.4.5`,
lines 315 to 326).
The Enter key handler therefore called the `GetBufferState` overload that returns
`parseErrors` (`PSReadLine/PublicAPI.cs`,
lines 180 to 187),
checked `IncompleteInput`,
and only stopped the worker when the line was complete.
It then called `AcceptLine()` for both the incomplete and complete cases.

To end the worker and every process it started,
the profile called Win32 job object functions through `Add-Type`:
`CreateJobObject`,
`SetInformationJobObject` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
`AssignProcessToJobObject`,
`TerminateJobObject` and `CloseHandle`.
The worker process was assigned to the job immediately after `Start`,
and its children and grandchildren inherited the job.
Before stopping,
the handler listed matching processes with
`Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*proto\worker*' }`;
stopped the job;
listed again until the count was zero or two seconds passed;
recorded `$global:ProtoCommandStart = [DateTimeOffset]::Now.ToUnixTimeMilliseconds()`
as `command-start` in the log for the duration segment;
and called `AcceptLine()`.

## Prototype code

The profile,
which sets PSReadLine's reserved-row count,
returns the reserved rows plus `PS> ` from `prompt`,
starts one timer event action per segment,
and optionally starts a real child worker and a custom Enter handler:

```powershell
# C:\proto\harness\profile.ps1
# C:\proto\harness\profile.ps1
# Prototype profile: async prompt segments repainted with PSReadLine InvokePrompt.
# Each segment's timer stands for a result that arrives on its own schedule.
Import-Module PSReadLine

$global:ProtoCaseDir = $env:PROTO_CASE
if (-not $global:ProtoCaseDir) { throw 'PROTO_CASE is not set' }
$global:ProtoTruncate = $false
$global:ProtoOverflowExtra = $false
$global:ProtoSep = ' | '
$global:ProtoInvoke = $true
$global:ProtoLogOnly = $false
$global:ProtoOnIdle = $false
$global:ProtoWorkerDelay = 0
$global:ProtoStopOnEnter = $false
. (Join-Path $global:ProtoCaseDir 'config.ps1')

$global:ProtoStateDir = Join-Path $global:ProtoCaseDir 'state'
$null = New-Item -ItemType Directory -Force -Path $global:ProtoStateDir
$global:ProtoEventLog = Join-Path $global:ProtoCaseDir 'events.log'

function Write-PrototypeLog([string]$message) {
  $thread = [System.Threading.Thread]::CurrentThread.ManagedThreadId
  $line = "$([DateTimeOffset]::Now.ToUnixTimeMilliseconds()) $([DateTime]::Now.ToString('HH:mm:ss.fff')) $message thread=$thread`n"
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
  if ($global:ProtoWorkerDelay -gt 0) {
    $workerPath = Join-Path $global:ProtoStateDir 'w'
    if (Test-Path -LiteralPath $workerPath) {
      $values.Add([System.IO.File]::ReadAllText($workerPath))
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
  Write-PrototypeLog 'prompt-called'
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

# Work the prompt starts: a real child pwsh process, stopped at Enter through
# PSReadLine's Enter key handler when the case asks for it.
if ($global:ProtoWorkerDelay -gt 0) {
  $global:ProtoWorkerResult = Join-Path $global:ProtoStateDir 'worker'
  $workerText = 'Start-Sleep -Milliseconds ' + [int]($global:ProtoWorkerDelay * 1000) +
    '; [System.IO.File]::WriteAllText(' + "'" + $global:ProtoWorkerResult + "'" +
    ", 'LATE-PROCESS')"
  $global:ProtoWorker = Start-Process -FilePath 'C:\proto\pwsh\pwsh.exe' `
    -ArgumentList '-NoProfile', '-Command', $workerText -PassThru -WindowStyle Hidden
  Write-PrototypeLog "worker-started pid=$($global:ProtoWorker.Id)"
  $global:ProtoWorkerTimer = New-Object System.Timers.Timer
  $global:ProtoWorkerTimer.Interval = [double]($global:ProtoWorkerDelay + 0.5) * 1000
  $global:ProtoWorkerTimer.AutoReset = $false
  Register-ObjectEvent -InputObject $global:ProtoWorkerTimer -EventName Elapsed -Action {
    if (Test-Path -LiteralPath $global:ProtoWorkerResult) {
      Write-PrototypeLog 'worker-result-arrived'
      [System.IO.File]::WriteAllText((Join-Path $global:ProtoStateDir 'w'),
        [System.IO.File]::ReadAllText($global:ProtoWorkerResult))
      if (-not $global:ProtoLogOnly) {
        Write-PrototypeLog 'before-invoke w'
        [Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()
        Write-PrototypeLog 'after-invoke w'
      }
    } else {
      Write-PrototypeLog 'worker-result-absent'
    }
  } | Out-Null
  if ($global:ProtoStopOnEnter) {
    Set-PSReadLineKeyHandler -Key Enter -ScriptBlock {
      if ($global:ProtoWorker -and -not $global:ProtoWorker.HasExited) {
        Write-PrototypeLog "enter-stopping-worker pid=$($global:ProtoWorker.Id)"
        Stop-Process -Id $global:ProtoWorker.Id -Force
        $null = $global:ProtoWorker.WaitForExit(2000)
        Write-PrototypeLog "enter-stopped-worker exited=$($global:ProtoWorker.HasExited)"
      } else {
        Write-PrototypeLog 'enter-worker-not-running'
      }
      [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine()
    }
  }
}

if ($global:ProtoOnIdle) {
  $global:ProtoOnIdleCount = 0
  Register-EngineEvent -SourceIdentifier PowerShell.OnIdle -Action {
    if ($global:ProtoOnIdleCount -lt 30) {
      $global:ProtoOnIdleCount++
      Write-PrototypeLog "onidle-action count=$($global:ProtoOnIdleCount)"
    }
  } | Out-Null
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
    if ($global:ProtoLogOnly) {
      Write-PrototypeLog "logonly-done $($data.Id)"
      return
    }
    if ($global:ProtoInvoke) {
      Write-PrototypeLog "before-invoke $($data.Id)"
      try {
        [Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()
        Write-PrototypeLog "after-invoke $($data.Id)"
      } catch {
        Write-PrototypeLog "invoke-threw $($data.Id) $($_.Exception.GetType().FullName): $($_.Exception.Message)"
      }
    }
  } | Out-Null
}

Write-PrototypeLog "profile-loaded width=$(Get-PrototypeWidth) rows=$global:ProtoReservedRows layout=$global:ProtoLayout"
foreach ($timer in $global:ProtoTimers) { $timer.Start() }
if ($global:ProtoWorkerTimer) { $global:ProtoWorkerTimer.Start() }
Write-PrototypeLog 'timers-started'
```

The Python harness,
which spawns `pwsh` under ConPTY,
feeds a `pyte.Screen`,
and runs each case's timeline of typing,
keys,
resizes and captures:

```python
# C:\proto\harness\harness.py
# C:\proto\harness\harness.py
# Throwaway prototype harness: drives pwsh in a ConPTY and captures a pyte screen.
import os
import shutil
import sys
import threading
import time

import pyte
import winpty

PWSH = r'C:\proto\pwsh\pwsh.exe'
BASE = r'C:\proto\run'
PROFILE_SOURCE = r'C:\proto\harness\profile.ps1'

KEYS = {
    'Enter': '\r',
    'Tab': '\t',
    'Right': '\x1b[C',
    'Left': '\x1b[D',
    'Up': '\x1b[A',
    'Down': '\x1b[B',
    'CtrlU': '\x15',
    'CtrlC': '\x03',
    'CtrlL': '\x0c',
    'CtrlR': '\x12',
    'CtrlA': '\x01',
    'CtrlE': '\x05',
    'Escape': '\x1b',
    'Backspace': '\x7f',
    'CtrlSpace': '\x00',
}

LONG_LINE = 'Write-Output ' + 'x' * 90
CMD_OUTPUT = '1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }'

CASES = {
    # Experiments on how a result reaches the prompt while PSReadLine waits.
    'probe-event-at-idle': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'log_only': True},
        'segments': [
            {'id': 's1', 'delay': 1.0, 'text': 'FIRST'},
            {'id': 's2', 'delay': 2.0, 'text': 'SECOND'},
        ],
        'timeline': [
            (1500, 'capture', 'after-s1-no-key'),
            (2800, 'capture', 'after-s2-no-key'),
            (3000, 'type', 'x'),
            (3500, 'capture', 'after-key'),
        ],
    },
    'probe-invoke-at-idle': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single'},
        'segments': [
            {'id': 's1', 'delay': 1.0, 'text': 'FIRST'},
            {'id': 's2', 'delay': 2.0, 'text': 'SECOND'},
        ],
        'timeline': [
            (1500, 'capture', 'after-s1-no-key'),
            (2800, 'capture', 'after-s2-no-key'),
            (3000, 'type', 'x'),
            (3500, 'capture', 'after-key'),
        ],
    },
    'probe-onidle': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'log_only': True, 'onidle': True},
        'segments': [],
        'timeline': [
            (1200, 'capture', 'idle-no-key'),
            (1500, 'type', 'x'),
            (2600, 'capture', 'after-key'),
            (3600, 'capture', 'idle-with-buffer'),
        ],
    },

    # Required cases.
    '01-segments-typing': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'sep': ' | '},
        'segments': [
            {'id': 's1', 'delay': 0.6, 'text': 'CLOCK 12:00'},
            {'id': 's2', 'delay': 1.6, 'text': 'GIT main'},
            {'id': 's3', 'delay': 2.6, 'text': 'USER me'},
        ],
        'timeline': [
            (100, 'capture', 'initial'),
            (300, 'type', 'echo '),
            (800, 'type', 'hel'),
            (1200, 'capture', 'after-s1'),
            (1400, 'type', 'lo'),
            (2200, 'capture', 'after-s2'),
            (2400, 'type', ' world'),
            (3200, 'capture', 'after-s3'),
            (3300, 'type', '!'),
            (3600, 'capture', 'after-later-key'),
            (3800, 'key', 'Enter'),
            (4300, 'capture', 'after-enter'),
        ],
    },
    '02-late-after-enter': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single'},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'OLD-SEGMENT'},
            {'id': 's2', 'delay': 2.5, 'text': 'LATE-OLD'},
        ],
        'timeline': [
            (100, 'type', 'Write-Output "done"'),
            (900, 'capture', 'before-enter'),
            (950, 'key', 'Enter'),
            (1800, 'capture', 'new-prompt'),
            (3300, 'capture', 'after-late-no-key'),
            (3600, 'type', 'x'),
            (3900, 'capture', 'after-typing-x'),
            (4200, 'key', 'CtrlC'),
            (4600, 'capture', 'next-prompt'),
            (4800, 'key', 'Enter'),
            (5200, 'capture', 'following-prompt'),
        ],
    },
    '03-during-command-output': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single'},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'BEFORE'},
            {'id': 's2', 'delay': 1.0, 'text': 'DURING-OUTPUT'},
        ],
        'timeline': [
            (150, 'type', CMD_OUTPUT),
            (700, 'capture', 'before-enter'),
            (850, 'key', 'Enter'),
            (1500, 'capture', 'during-output'),
            (2200, 'capture', 'still-printing'),
            (3200, 'capture', 'after-command'),
            (3500, 'type', '1'),
            (3700, 'key', 'Enter'),
            (4200, 'capture', 'next-prompt'),
        ],
    },
    '04-clear-screen': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single'},
        'segments': [
            {'id': 's1', 'delay': 0.5, 'text': 'LEFT'},
            {'id': 's2', 'delay': 1.8, 'text': 'RIGHT'},
        ],
        'timeline': [
            (1100, 'capture', 'after-s1'),
            (1300, 'key', 'CtrlL'),
            (1600, 'capture', 'after-ctrl-l'),
            (2600, 'capture', 'after-s2-no-key'),
            (2900, 'type', 'x'),
            (3200, 'capture', 'after-typing-x'),
            (3500, 'key', 'CtrlC'),
            (3800, 'capture', 'next-prompt'),
            (4000, 'key', 'Enter'),
            (4400, 'capture', 'following-prompt'),
        ],
    },
    '05-completion': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single'},
        'files': ['alpha-1', 'alpha-2', 'alpha-3', 'alpha-4',
                  'alpha-5', 'alpha-6', 'alpha-7', 'alpha-8'],
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'LEFT'},
            {'id': 's2', 'delay': 1.8, 'text': 'RIGHT'},
        ],
        'timeline': [
            (900, 'type', 'Get-ChildItem alpha-'),
            (1100, 'key', 'CtrlSpace'),
            (1600, 'capture', 'listing'),
            (2400, 'capture', 'after-s2-no-key'),
            (2700, 'key', 'Escape'),
            (3000, 'capture', 'after-escape'),
            (3200, 'key', 'CtrlC'),
            (3500, 'capture', 'after-ctrl-c'),
            (3700, 'key', 'Enter'),
            (4100, 'capture', 'next-prompt'),
        ],
    },
    '06-history-search': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single'},
        'history': ['Write-Output history-target-one', 'Write-Output another-entry'],
        'segments': [
            {'id': 's1', 'delay': 0.3, 'text': 'LEFT'},
            {'id': 's2', 'delay': 2.8, 'text': 'RIGHT'},
        ],
        'timeline': [
            (800, 'type', 'Write-Output history-target-one'),
            (1000, 'key', 'Enter'),
            (1400, 'type', 'Write-Output another-entry'),
            (1600, 'key', 'Enter'),
            (2100, 'key', 'CtrlR'),
            (2400, 'type', 'target'),
            (2700, 'capture', 'search-open'),
            (3400, 'capture', 'after-s2-no-key'),
            (3700, 'key', 'Enter'),
            (4200, 'capture', 'after-accept'),
            (4500, 'key', 'Enter'),
            (4900, 'capture', 'next-prompt'),
        ],
    },
    '07-long-typed-line': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single'},
        'segments': [
            {'id': 's1', 'delay': 0.5, 'text': 'LEFT'},
            {'id': 's2', 'delay': 1.5, 'text': 'LATE-SEGMENT'},
        ],
        'timeline': [
            (200, 'type', LONG_LINE),
            (1000, 'capture', 'after-s1'),
            (2200, 'capture', 'after-s2-no-key'),
            (2400, 'type', 'Z'),
            (2800, 'capture', 'after-typing-z'),
            (3000, 'key', 'CtrlC'),
            (3300, 'capture', 'after-ctrl-c'),
            (3500, 'type', '1'),
            (3700, 'key', 'Enter'),
            (4200, 'capture', 'next-prompt'),
        ],
    },
    '08-multiline-command': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single'},
        'segments': [
            {'id': 's1', 'delay': 0.5, 'text': 'LEFT'},
            {'id': 's2', 'delay': 1.8, 'text': 'LATE-SEGMENT'},
        ],
        'timeline': [
            (200, 'type', 'Write-Output "one'),
            (450, 'key', 'Enter'),
            (1100, 'capture', 'continuation-after-s1'),
            (2400, 'capture', 'after-s2-no-key'),
            (2600, 'type', 'two"'),
            (2900, 'capture', 'after-typing-two'),
            (3100, 'key', 'Enter'),
            (3600, 'capture', 'after-command'),
            (3800, 'key', 'Enter'),
            (4200, 'capture', 'next-prompt'),
        ],
    },
    '09-window-resize': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single'},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'ALPHA-123456789'},
            {'id': 's2', 'delay': 1.9, 'text': 'BETA-123456789'},
        ],
        'timeline': [
            (150, 'type', 'typed'),
            (1000, 'capture', 'after-s1-80cols'),
            (1300, 'resize', (30, 24)),
            (1700, 'capture', 'after-resize-before-s2'),
            (2600, 'capture', 'after-s2-no-key'),
            (2900, 'type', '!'),
            (3200, 'capture', 'after-typing-bang'),
            (3400, 'key', 'CtrlC'),
            (3700, 'capture', 'next-prompt'),
        ],
    },
    '09b-resize-control-plain': {
        'cols': 80, 'rows': 24, 'reserved': 0,
        'config': {'layout': 'single', 'log_only': True},
        'segments': [],
        'timeline': [
            (150, 'type', 'typed'),
            (1000, 'capture', 'before-resize'),
            (1300, 'resize', (30, 24)),
            (1700, 'capture', 'after-resize'),
            (2600, 'capture', 'after-wait'),
            (2900, 'type', '!'),
            (3600, 'capture', 'after-typing-bang'),
            (3800, 'key', 'CtrlC'),
            (4200, 'capture', 'after-ctrl-c'),
        ],
    },
    '09c-resize-control-multiline-no-repaint': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'log_only': True},
        'segments': [],
        'timeline': [
            (150, 'type', 'typed'),
            (1000, 'capture', 'before-resize'),
            (1300, 'resize', (30, 24)),
            (1700, 'capture', 'after-resize'),
            (2600, 'capture', 'after-wait'),
            (2900, 'type', '!'),
            (3600, 'capture', 'after-typing-bang'),
            (3800, 'key', 'CtrlC'),
            (4200, 'capture', 'after-ctrl-c'),
        ],
    },
    '10-bottom-row': {
        'cols': 80, 'rows': 8, 'reserved': 1,
        'config': {'layout': 'single'},
        'segments': [
            {'id': 's1', 'delay': 0.8, 'text': 'SHORT'},
            {'id': 's2', 'delay': 1.8, 'text': 'WIDE-' + 'x' * 90},
            {'id': 's3', 'delay': 2.8, 'text': 'HUGE-' + 'y' * 200},
        ],
        'timeline': [
            (150, 'type', '1..20'),
            (300, 'key', 'Enter'),
            (700, 'capture', 'prompt-at-bottom'),
            (1600, 'capture', 'after-s1'),
            (2700, 'capture', 'after-s2'),
            (3800, 'capture', 'after-s3'),
            (4000, 'type', 'ok'),
            (4300, 'capture', 'after-typing-ok'),
            (4600, 'key', 'CtrlC'),
            (4900, 'capture', 'after-ctrl-c'),
            (5100, 'key', 'Enter'),
            (5500, 'capture', 'next-prompt'),
        ],
    },
    '11-wide-wrap-two-rows': {
        'cols': 60, 'rows': 12, 'reserved': 2,
        'config': {'layout': 'wrap', 'sep': ' | '},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'USER masked-***'},
            {'id': 's2', 'delay': 1.4, 'text': 'GIT branch main'},
            {'id': 's3', 'delay': 2.4, 'text': 'CLOCK 2026-12-20 12:34:56'},
        ],
        'timeline': [
            (200, 'type', 'echo '),
            (800, 'type', 'o'),
            (1000, 'capture', 'after-s1'),
            (1600, 'type', 'k'),
            (2000, 'capture', 'after-s2'),
            (2600, 'type', '!'),
            (3000, 'capture', 'after-s3'),
            (3200, 'capture', 'after-later-key'),
            (3500, 'key', 'Enter'),
            (4000, 'capture', 'next-prompt'),
        ],
    },
    '11b-wide-wrap-one-row': {
        'cols': 60, 'rows': 12, 'reserved': 1,
        'config': {'layout': 'wrap', 'sep': ' | ', 'overflow_extra': True},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'USER masked-***'},
            {'id': 's2', 'delay': 1.4, 'text': 'GIT branch main'},
            {'id': 's3', 'delay': 2.4, 'text': 'CLOCK 2026-12-20 12:34:56'},
            {'id': 's4', 'delay': 4.2, 'text': 'LATER'},
        ],
        'timeline': [
            (200, 'type', 'echo '),
            (800, 'type', 'o'),
            (1600, 'type', 'k'),
            (2600, 'type', '!'),
            (3000, 'capture', 'after-s3'),
            (3500, 'key', 'Enter'),
            (4000, 'capture', 'new-prompt'),
            (5000, 'capture', 'after-s4-no-key'),
            (5200, 'type', 'z'),
            (5500, 'capture', 'after-typing-z'),
            (5700, 'key', 'CtrlC'),
            (6000, 'capture', 'next-prompt'),
        ],
    },
    '12-wide-raw-one-row': {
        'cols': 40, 'rows': 12, 'reserved': 1,
        'config': {'layout': 'single', 'sep': ' | '},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'SEG1-' + 'a' * 15},
            {'id': 's2', 'delay': 1.4, 'text': 'SEG2-' + 'b' * 15},
            {'id': 's3', 'delay': 2.4, 'text': 'SEG3-' + 'c' * 15},
        ],
        'timeline': [
            (1000, 'capture', 'after-s1'),
            (1100, 'type', 'c'),
            (2000, 'capture', 'after-s2'),
            (2100, 'type', 'm'),
            (3000, 'capture', 'after-s3'),
            (3100, 'type', 'd'),
            (3400, 'capture', 'after-typing-cmd'),
            (3600, 'key', 'CtrlC'),
            (3900, 'capture', 'after-ctrl-c'),
            (4100, 'key', 'Enter'),
            (4500, 'capture', 'next-prompt'),
        ],
    },
    '13-single-segment-wider': {
        'cols': 40, 'rows': 12, 'reserved': 2,
        'config': {'layout': 'wrap', 'sep': ' | ', 'truncate': True},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'LONG-SEGMENT-' + 'z' * 45},
        ],
        'timeline': [
            (1000, 'capture', 'after-segment'),
            (1300, 'type', '1'),
            (1500, 'key', 'Enter'),
            (2000, 'capture', 'next-prompt'),
        ],
    },
    '14-late-enter-transition': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single'},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'OLD-SEGMENT'},
            {'id': 's2', 'delay': 1.5, 'text': 'LATE-OLD'},
        ],
        'timeline': [
            (100, 'type', 'Write-Output "done"'),
            (800, 'capture', 'before-enter'),
            (1100, 'key', 'Enter'),
            (2500, 'capture', 'after-enter-and-s2'),
            (2800, 'type', 'x'),
            (3100, 'capture', 'after-typing-x'),
            (3300, 'key', 'CtrlC'),
            (3600, 'capture', 'next-prompt'),
        ],
    },
    '15-enter-stops-worker': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'worker_delay': 3.0,
                   'stop_on_enter': True},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'EARLY'},
        ],
        'timeline': [
            (100, 'type', 'Write-Output "done"'),
            (900, 'capture', 'before-enter'),
            (1100, 'key', 'Enter'),
            (1700, 'capture', 'new-prompt'),
            (4200, 'capture', 'after-worker-would-finish'),
            (4500, 'type', 'x'),
            (4800, 'capture', 'after-typing-x'),
        ],
    },
    '16-worker-without-stop': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'worker_delay': 3.0,
                   'stop_on_enter': False},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'EARLY'},
        ],
        'timeline': [
            (100, 'type', 'Write-Output "done"'),
            (900, 'capture', 'before-enter'),
            (1100, 'key', 'Enter'),
            (1700, 'capture', 'new-prompt'),
            (4200, 'capture', 'after-worker-result-and-repaint'),
            (4500, 'type', 'x'),
            (4800, 'capture', 'after-typing-x'),
        ],
    },
    'probe-resize-keys': {
        'cols': 80, 'rows': 24, 'reserved': 0,
        'config': {'layout': 'single', 'log_only': True},
        'segments': [],
        'timeline': [
            (200, 'type', 'ab'),
            (900, 'capture', 'before-resize'),
            (1200, 'resize', (30, 24)),
            (1500, 'capture', 'after-resize'),
            (1800, 'type', 'cd'),
            (2300, 'capture', 'after-typing-cd-300ms'),
            (3000, 'capture', 'after-typing-cd-1s'),
            (3200, 'type', 'ef'),
            (3600, 'capture', 'after-typing-ef'),
            (3800, 'key', 'CtrlC'),
            (4200, 'capture', 'after-ctrl-c'),
        ],
    },
}


def ps_quote(value):
    return "'" + str(value).replace("'", "''") + "'"


def write_config(case_dir, case):
    cfg = case['config']
    segments = case.get('segments', [])
    lines = []
    lines.append('$global:ProtoPromptText = ' + ps_quote(cfg.get('prompt', 'PS> ')))
    lines.append('$global:ProtoReservedRows = ' + str(case['reserved']))
    lines.append('$global:ProtoLayout = ' + ps_quote(cfg.get('layout', 'single')))
    lines.append('$global:ProtoSep = ' + ps_quote(cfg.get('sep', ' | ')))
    lines.append('$global:ProtoTruncate = $' + ('true' if cfg.get('truncate') else 'false'))
    lines.append('$global:ProtoOverflowExtra = $' + ('true' if cfg.get('overflow_extra') else 'false'))
    lines.append('$global:ProtoInvoke = $' + ('false' if cfg.get('invoke') is False else 'true'))
    lines.append('$global:ProtoLogOnly = $' + ('true' if cfg.get('log_only') else 'false'))
    lines.append('$global:ProtoOnIdle = $' + ('true' if cfg.get('onidle') else 'false'))
    lines.append('$global:ProtoWorkerDelay = ' + repr(float(cfg.get('worker_delay', 0))))
    lines.append('$global:ProtoStopOnEnter = $' + ('true' if cfg.get('stop_on_enter') else 'false'))
    lines.append('$global:ProtoSegments = @(')
    for index, seg in enumerate(segments):
        suffix = ',' if index < len(segments) - 1 else ''
        lines.append(
            '  @{ Id = %s; Delay = %s; Text = %s }%s'
            % (ps_quote(seg['id']), repr(float(seg['delay'])), ps_quote(seg['text']), suffix)
        )
    lines.append(')')
    with open(os.path.join(case_dir, 'config.ps1'), 'w', encoding='utf-8') as f:
        f.write('\n'.join(lines) + '\n')


def run_case(name):
    case = CASES[name]
    cols = case['cols']
    rows = case['rows']
    run_dir = os.path.join(BASE, name)
    if os.path.exists(run_dir):
        shutil.rmtree(run_dir)
    home = os.path.join(run_dir, 'home')
    case_dir = os.path.join(run_dir, 'case')
    work = os.path.join(run_dir, 'work')
    profile_dir = os.path.join(home, 'Documents', 'PowerShell')
    for path in (home, case_dir, work, profile_dir,
                 os.path.join(home, 'AppData', 'Roaming'),
                 os.path.join(home, 'AppData', 'Local')):
        os.makedirs(path, exist_ok=True)
    write_config(case_dir, case)
    shutil.copyfile(PROFILE_SOURCE, os.path.join(profile_dir, 'Microsoft.PowerShell_profile.ps1'))
    for fname in case.get('files', []):
        with open(os.path.join(work, fname), 'w', encoding='utf-8') as f:
            f.write('')
    if case.get('history'):
        history_dir = os.path.join(home, 'AppData', 'Roaming', 'Microsoft',
                                   'Windows', 'PowerShell', 'PSReadLine')
        os.makedirs(history_dir, exist_ok=True)
        with open(os.path.join(history_dir, 'ConsoleHost_history.txt'), 'w',
                  encoding='utf-8') as f:
            f.write('\n'.join(case['history']) + '\n')

    env = os.environ.copy()
    env['USERPROFILE'] = home
    env['HOME'] = home
    env['APPDATA'] = os.path.join(home, 'AppData', 'Roaming')
    env['LOCALAPPDATA'] = os.path.join(home, 'AppData', 'Local')
    env['HOMEDRIVE'] = 'C:'
    env['HOMEPATH'] = home[2:]
    env['PROTO_CASE'] = case_dir
    env['TERM'] = 'xterm-256color'

    proc = winpty.PtyProcess.spawn(
        [PWSH, '-NoLogo'], cwd=work, env=env, dimensions=(rows, cols))

    screen = pyte.Screen(cols, rows)
    stream = pyte.Stream(screen)
    lock = threading.Lock()
    state = {'last': time.time(), 'stop': False, 'bytes': 0}

    def reader():
        while not state['stop']:
            try:
                data = proc.read(4096)
            except EOFError:
                break
            except Exception:
                break
            if not data:
                continue
            with lock:
                stream.feed(data)
                state['last'] = time.time()
                state['bytes'] += len(data)

    thread = threading.Thread(target=reader, daemon=True)
    thread.start()

    events_path = os.path.join(case_dir, 'events.log')

    def read_events():
        try:
            with open(events_path, encoding='utf-8', errors='replace') as f:
                return f.read()
        except FileNotFoundError:
            return ''

    def settle(idle=0.04, maxwait=0.5):
        deadline = time.time() + maxwait
        while time.time() < deadline:
            with lock:
                since = time.time() - state['last']
            if since >= idle:
                return
            time.sleep(0.01)

    def elapsed_ms():
        return int(round((time.time() - t0) * 1000))

    def capture(label):
        settle()
        with lock:
            lines = list(screen.display)
            cx = screen.cursor.x
            cy = screen.cursor.y
        t = elapsed_ms()
        print('=== capture %s t+%dms cursor=(%d,%d) ===' % (label, t, cx, cy))
        printed = False
        for i, line in enumerate(lines):
            text = line.rstrip()
            if text:
                print('%2d|%s' % (i + 1, text))
                printed = True
        if not printed:
            print('(no non-blank row)')
        sys.stdout.flush()

    # Wait for profile timers-started and the first prompt.
    deadline = time.time() + 25
    t0 = None
    while time.time() < deadline:
        ev = read_events()
        if 'timers-started' in ev:
            for line in ev.splitlines():
                if 'timers-started' in line:
                    t0 = int(line.split()[0]) / 1000.0
                    break
            if t0 is not None:
                break
        time.sleep(0.02)
    if t0 is None:
        print('ERROR: timers-started not found')
        print(read_events())
        proc.close(force=True)
        return
    prompt_text = case['config'].get('prompt', 'PS> ').strip()
    deadline = time.time() + 10
    while time.time() < deadline:
        with lock:
            shown = prompt_text in '\n'.join(screen.display)
        if shown:
            break
        time.sleep(0.02)
    settle()
    print('case=%s size=%sx%s t0_epoch_ms=%d prompt_ready_at_t=%dms'
          % (name, cols, rows, int(t0 * 1000), elapsed_ms()))

    for event in case.get('timeline', []):
        target_ms, action, arg = event
        target = t0 + target_ms / 1000.0
        now = time.time()
        if target > now:
            time.sleep(target - now)
        if action == 'capture':
            capture(arg)
        elif action == 'type':
            proc.write(arg)
        elif action == 'key':
            proc.write(KEYS[arg])
        elif action == 'resize':
            new_cols, new_rows = arg
            with lock:
                screen.resize(new_rows, new_cols)
            proc.setwinsize(new_rows, new_cols)
            print('=== resized to %sx%s t+%dms ==='
                  % (new_cols, new_rows, elapsed_ms()))
            sys.stdout.flush()
        else:
            raise ValueError('unknown action ' + action)

    settle()
    worker_path = os.path.join(case_dir, 'state', 'worker')
    print('=== worker-result-present: %s ===' % os.path.exists(worker_path))
    print('=== events.log ===')
    print(read_events().rstrip())
    sys.stdout.flush()
    state['stop'] = True
    try:
        proc.close(force=True)
    except Exception:
        pass


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8')
    run_case(sys.argv[1])
```

The commands that installed the harness in the guest and ran one case:

```powershell
# guest command through mvm exec
Expand-Archive -Path C:\proto\downloads\PowerShell-7.7.1-win-x64.zip -DestinationPath C:\proto\pwsh -Force
Start-Process -FilePath C:\proto\downloads\python-3.13.11-amd64.exe -ArgumentList "/quiet","InstallAllUsers=1","TargetDir=C:\proto\python","Include_test=0","Include_launcher=1","AssociateFiles=0","PrependPath=0" -Wait
C:\proto\python\python.exe -m pip install --no-index --find-links C:\proto\downloads pywinpty pyte
C:\proto\python\python.exe C:\proto\harness\harness.py 01-segments-typing
```

Each case in section `Case results` is a named entry in `CASES`;
its `Done` paragraph states its pane size,
reserved rows,
layout,
segment times and texts,
and key and capture timeline.
Every key action sends the corresponding raw byte or escape sequence from `KEYS`,
and `CtrlSpace` sends NUL.

### External worker run

The second run used `C:\proto\worker\worker.py` as the external worker,
`child.py` as one segment's command,
and `grandchild.py` as a sleeping process under a child when `hold` is set.
The worker goes by a child's exit status:
only a zero exit status and a complete `id|text` line become a result.

```python
# C:\proto\worker\worker.py
# C:\proto\worker\worker.py
# Prototype external worker: starts one child process per segment, emits each
# result on stdout or writes it to a file, and exits when all children finish.
import os
import subprocess
import sys
import threading

mode = sys.argv[1]
out_dir = sys.argv[2]
args = sys.argv[3:]
hold = False
if args and args[0] == 'hold':
    hold = True
    args = args[1:]

children = []
for spec in args:
    seg_id, delay, text = spec.split('|', 2)
    child_args = [sys.executable, r'C:\proto\worker\child.py', seg_id, delay, text]
    if hold:
        child_args.append('hold')
    child = subprocess.Popen(child_args, stdout=subprocess.PIPE, text=True)
    children.append((seg_id, child))

lock = threading.Lock()


def finish_segment(seg_id, child):
    line = child.stdout.readline().rstrip('\n')
    code = child.wait()
    if code != 0 or not line.startswith(seg_id + '|'):
        return
    text = line.split('|', 1)[1]
    with lock:
        if mode == 'stdout':
            sys.stdout.write(seg_id + '|' + text + '\n')
            sys.stdout.flush()
        else:
            temp_path = os.path.join(out_dir, seg_id + '.tmp')
            final_path = os.path.join(out_dir, seg_id + '.txt')
            with open(temp_path, 'w', encoding='utf-8') as handle:
                handle.write(text)
            os.replace(temp_path, final_path)


threads = []
for seg_id, child in children:
    thread = threading.Thread(target=finish_segment, args=(seg_id, child))
    thread.start()
    threads.append(thread)
for thread in threads:
    thread.join()
```

```python
# C:\proto\worker\child.py
# C:\proto\worker\child.py
# One segment's command: sleeps, then writes its result on stdout.
import subprocess
import sys
import time

seg_id = sys.argv[1]
delay = float(sys.argv[2])
text = sys.argv[3]
if len(sys.argv) > 4 and sys.argv[4] == 'hold':
    subprocess.Popen([sys.executable, r'C:\proto\worker\grandchild.py'])
time.sleep(delay)
sys.stdout.write(seg_id + '|' + text + '\n')
sys.stdout.flush()
```

```python
# C:\proto\worker\grandchild.py
# C:\proto\worker\grandchild.py
# A process the worker's child starts, to show the job object ends a whole tree.
import time

time.sleep(60)
```

The second run's profile starts that worker through a .NET `Process`,
registers `OutputDataReceived` or a `FileSystemWatcher` event,
and installs the Win32 job object Enter key handler:

```powershell
# C:\proto\harness\profile.ps1
# C:\proto\harness\profile.ps1
# Prototype profile: an external worker's results repaint the prompt, and a
# PSReadLine Enter key handler ends the worker's job object.
Import-Module PSReadLine

$global:ProtoCaseDir = $env:PROTO_CASE
if (-not $global:ProtoCaseDir) { throw 'PROTO_CASE is not set' }
$global:ProtoTruncate = $false
$global:ProtoOverflowExtra = $false
$global:ProtoSep = ' | '
$global:ProtoRoute = 'stdout'
$global:ProtoHold = $false
$global:ProtoEnterHandler = $true
$global:ProtoPromptText = 'PS> '
. (Join-Path $global:ProtoCaseDir 'config.ps1')

$global:ProtoStateDir = Join-Path $global:ProtoCaseDir 'state'
$null = New-Item -ItemType Directory -Force -Path $global:ProtoStateDir
$global:ProtoEventLog = Join-Path $global:ProtoCaseDir 'events.log'

function Write-PrototypeLog([string]$message) {
  $thread = [System.Threading.Thread]::CurrentThread.ManagedThreadId
  $line = "$([DateTimeOffset]::Now.ToUnixTimeMilliseconds()) $([DateTime]::Now.ToString('HH:mm:ss.fff')) $message thread=$thread`n"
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
    $path = Join-Path $global:ProtoStateDir ($segment.Id + '.txt')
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
  Write-PrototypeLog 'prompt-called'
  $rows = @(Get-PrototypeSegmentRows)
  $lines = New-Object System.Collections.Generic.List[string]
  for ($index = 0; $index -lt $global:ProtoReservedRows; $index++) {
    if ($index -lt $rows.Count) {
      $line = $rows[$index]
    } else {
      $line = ''
    }
    $lines.Add($line)
  }
  $lines.Add($global:ProtoPromptText)
  return ($lines -join "`n")
}

# Win32 job object with kill-on-close, so ending the job ends the worker and
# every child and grandchild it started.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class PrototypeJob
{
    [StructLayout(LayoutKind.Sequential)]
    public struct JOBOBJECT_BASIC_LIMIT_INFORMATION
    {
        public long PerProcessUserTimeLimit;
        public long PerJobUserTimeLimit;
        public uint LimitFlags;
        public UIntPtr MinimumWorkingSetSize;
        public UIntPtr MaximumWorkingSetSize;
        public uint ActiveProcessLimit;
        public UIntPtr Affinity;
        public uint PriorityClass;
        public uint SchedulingClass;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct IO_COUNTERS
    {
        public ulong ReadOperationCount;
        public ulong WriteOperationCount;
        public ulong OtherOperationCount;
        public ulong ReadTransferCount;
        public ulong WriteTransferCount;
        public ulong OtherTransferCount;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct JOBOBJECT_EXTENDED_LIMIT_INFORMATION
    {
        public JOBOBJECT_BASIC_LIMIT_INFORMATION BasicLimitInformation;
        public IO_COUNTERS IoInfo;
        public UIntPtr ProcessMemoryLimit;
        public UIntPtr JobMemoryLimit;
        public UIntPtr PeakProcessMemoryUsed;
        public UIntPtr PeakJobMemoryUsed;
    }

    private const int JobObjectExtendedLimitInformation = 9;
    private const uint JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x2000;

    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern IntPtr CreateJobObject(IntPtr lpJobAttributes, string lpName);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool SetInformationJobObject(IntPtr hJob, int infoClass,
        ref JOBOBJECT_EXTENDED_LIMIT_INFORMATION lpJobObjectInfo, uint cbJobObjectInfoLength);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool AssignProcessToJobObject(IntPtr hJob, IntPtr hProcess);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool TerminateJobObject(IntPtr hJob, uint uExitCode);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool CloseHandle(IntPtr hObject);

    public static IntPtr CreateKillOnClose()
    {
        IntPtr job = CreateJobObject(IntPtr.Zero, null);
        if (job == IntPtr.Zero) throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
        var info = new JOBOBJECT_EXTENDED_LIMIT_INFORMATION();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if (!SetInformationJobObject(job, JobObjectExtendedLimitInformation, ref info,
            (uint)Marshal.SizeOf(typeof(JOBOBJECT_EXTENDED_LIMIT_INFORMATION))))
        {
            int err = Marshal.GetLastWin32Error();
            CloseHandle(job);
            throw new System.ComponentModel.Win32Exception(err);
        }
        return job;
    }

    public static bool Assign(IntPtr job, IntPtr processHandle)
    {
        return AssignProcessToJobObject(job, processHandle);
    }

    public static bool Terminate(IntPtr job)
    {
        return TerminateJobObject(job, 1);
    }

    public static bool Close(IntPtr job)
    {
        return CloseHandle(job);
    }
}
'@

$global:ProtoJob = [PrototypeJob]::CreateKillOnClose()
$global:ProtoJobActive = $true

$workerMode = 'stdout'
if ($global:ProtoRoute -eq 'fsw') {
  $workerMode = 'files'
}
$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = 'C:\proto\python\python.exe'
$psi.UseShellExecute = $false
$psi.RedirectStandardOutput = $true
$psi.RedirectStandardError = $true
$psi.CreateNoWindow = $true
$psi.WorkingDirectory = $global:ProtoCaseDir
$psi.ArgumentList.Add('C:\proto\worker\worker.py')
$psi.ArgumentList.Add($workerMode)
$psi.ArgumentList.Add($global:ProtoStateDir)
if ($global:ProtoHold) {
  $psi.ArgumentList.Add('hold')
}
foreach ($segment in $global:ProtoSegments) {
  $psi.ArgumentList.Add("$($segment.Id)|$($segment.Delay)|$($segment.Text)")
}

$global:ProtoWorkerProc = New-Object System.Diagnostics.Process
$global:ProtoWorkerProc.StartInfo = $psi
$null = $global:ProtoWorkerProc.Start()
Write-PrototypeLog "worker-started pid=$($global:ProtoWorkerProc.Id) mode=$workerMode route=$($global:ProtoRoute)"
$assigned = [PrototypeJob]::Assign($global:ProtoJob, $global:ProtoWorkerProc.Handle)
Write-PrototypeLog "job-assigned result=$assigned pid=$($global:ProtoWorkerProc.Id)"

if ($global:ProtoRoute -eq 'stdout') {
  Register-ObjectEvent -InputObject $global:ProtoWorkerProc -EventName OutputDataReceived -Action {
    $line = $Event.SourceEventArgs.Data
    if ([string]::IsNullOrEmpty($line)) { return }
    Write-PrototypeLog "worker-stdout [$line]"
    $parts = $line -split '\|', 2
    if ($parts.Count -lt 2) { return }
    $id = $parts[0]
    $text = $parts[1]
    [System.IO.File]::WriteAllText((Join-Path $global:ProtoStateDir ($id + '.txt')), $text)
    Write-PrototypeLog "before-invoke $id"
    try {
      [Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()
      Write-PrototypeLog "after-invoke $id"
    } catch {
      Write-PrototypeLog "invoke-threw $id $($_.Exception.GetType().FullName): $($_.Exception.Message)"
    }
  } | Out-Null
  Register-ObjectEvent -InputObject $global:ProtoWorkerProc -EventName ErrorDataReceived -Action {
    $line = $Event.SourceEventArgs.Data
    if (-not [string]::IsNullOrEmpty($line)) {
      Write-PrototypeLog "worker-stderr [$line]"
    }
  } | Out-Null
  $global:ProtoWorkerProc.BeginOutputReadLine()
  $global:ProtoWorkerProc.BeginErrorReadLine()
}

if ($global:ProtoRoute -eq 'fsw') {
  $global:ProtoSeen = @{}
  $global:ProtoFswAction = {
    $path = $Event.SourceEventArgs.FullPath
    Write-PrototypeLog "fsw-event $($Event.SourceIdentifier) path=$path"
    if ($path -notlike '*.txt') { return }
    if (-not (Test-Path -LiteralPath $path)) { return }
    $id = [System.IO.Path]::GetFileNameWithoutExtension($path)
    if ($global:ProtoSeen.ContainsKey($id)) { return }
    try {
      $text = [System.IO.File]::ReadAllText($path)
    } catch {
      Write-PrototypeLog "fsw-read-error $id $($_.Exception.Message)"
      return
    }
    if ([string]::IsNullOrEmpty($text)) { return }
    $global:ProtoSeen[$id] = $true
    Write-PrototypeLog "fsw-result $id [$text]"
    Write-PrototypeLog "before-invoke $id"
    try {
      [Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()
      Write-PrototypeLog "after-invoke $id"
    } catch {
      Write-PrototypeLog "invoke-threw $id $($_.Exception.GetType().FullName): $($_.Exception.Message)"
    }
  }
  $global:ProtoFsw = New-Object System.IO.FileSystemWatcher
  $global:ProtoFsw.Path = $global:ProtoStateDir
  $global:ProtoFsw.Filter = '*'
  $global:ProtoFsw.NotifyFilter = [System.IO.NotifyFilters]'FileName, LastWrite'
  $global:ProtoFsw.IncludeSubdirectories = $false
  $global:ProtoFsw.EnableRaisingEvents = $true
  Register-ObjectEvent -InputObject $global:ProtoFsw -EventName Created -Action $global:ProtoFswAction | Out-Null
  Register-ObjectEvent -InputObject $global:ProtoFsw -EventName Changed -Action $global:ProtoFswAction | Out-Null
  Register-ObjectEvent -InputObject $global:ProtoFsw -EventName Renamed -Action $global:ProtoFswAction | Out-Null
}

if ($global:ProtoEnterHandler) {
  Set-PSReadLineKeyHandler -Key Enter -ScriptBlock {
    $line = ''
    $cursor = 0
    [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$line, [ref]$cursor)
    $ast = $null
    $tokens = $null
    $parseErrors = $null
    $cursor2 = 0
    [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$ast, [ref]$tokens, [ref]$parseErrors, [ref]$cursor2)
    $incomplete = @($parseErrors | Where-Object { $_.IncompleteInput }).Count -gt 0
    $flat = $line -replace "`n", '<LF>'
    Write-PrototypeLog "enter line=[$flat] incomplete=$incomplete errors=$($parseErrors.Count)"
    if ($incomplete) {
      Write-PrototypeLog 'enter-incomplete'
      [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine()
      return
    }
    Write-PrototypeLog 'enter-complete'
    if ($global:ProtoJobActive) {
      $before = @(Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*proto\worker*' })
      Write-PrototypeLog "worker-processes-before count=$($before.Count)"
      foreach ($p in $before) {
        Write-PrototypeLog "worker-process pid=$($p.ProcessId) ppid=$($p.ParentProcessId) name=$($p.Name) cmd=$($p.CommandLine)"
      }
      $term = [PrototypeJob]::Terminate($global:ProtoJob)
      $close = [PrototypeJob]::Close($global:ProtoJob)
      $global:ProtoJobActive = $false
      Write-PrototypeLog "job-terminate result=$term close=$close"
      $after = @()
      $deadline = [DateTime]::UtcNow.AddSeconds(2)
      do {
        $after = @(Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*proto\worker*' })
        if ($after.Count -eq 0) { break }
        Start-Sleep -Milliseconds 50
      } while ([DateTime]::UtcNow -lt $deadline)
      Write-PrototypeLog "worker-processes-after count=$($after.Count)"
      foreach ($p in $after) {
        Write-PrototypeLog "worker-process-after pid=$($p.ProcessId) ppid=$($p.ParentProcessId) name=$($p.Name) cmd=$($p.CommandLine)"
      }
    } else {
      Write-PrototypeLog 'job-already-stopped'
    }
    $global:ProtoCommandStart = [DateTimeOffset]::Now.ToUnixTimeMilliseconds()
    Write-PrototypeLog "command-start epoch=$($global:ProtoCommandStart)"
    [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine()
  }
}

Write-PrototypeLog "profile-loaded width=$(Get-PrototypeWidth) rows=$global:ProtoReservedRows layout=$global:ProtoLayout"
Write-PrototypeLog 'ready'
```

The second run's harness,
whose `CASES` entries are the cases in section `Case results`
that follow:

```python
# C:\proto\harness\harness.py
# C:\proto\harness\harness.py
# Throwaway prototype harness: drives pwsh in a ConPTY and captures a pyte screen.
import os
import shutil
import sys
import threading
import time

import pyte
import winpty

PWSH = r'C:\proto\pwsh\pwsh.exe'
BASE = r'C:\proto\run'
PROFILE_SOURCE = r'C:\proto\harness\profile.ps1'

KEYS = {
    'Enter': '\r',
    'Tab': '\t',
    'Right': '\x1b[C',
    'Left': '\x1b[D',
    'Up': '\x1b[A',
    'Down': '\x1b[B',
    'CtrlU': '\x15',
    'CtrlC': '\x03',
    'CtrlL': '\x0c',
    'CtrlR': '\x12',
    'CtrlA': '\x01',
    'CtrlE': '\x05',
    'Escape': '\x1b',
    'Backspace': '\x7f',
    'CtrlSpace': '\x00',
}

OUTPUT_COMMAND = (
    '1..10 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 100 }; '
    '"worker-listing:"; '
    'Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like \'*proto\\worker*\' } '
    '| Select-Object ProcessId,ParentProcessId,Name | Format-Table -AutoSize; '
    '"worker-count=" + @(Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like \'*proto\\worker*\' }).Count'
)

CASES = {
    'route-fsw-three-no-key': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'route': 'fsw', 'enter_handler': True},
        'segments': [
            {'id': 's1', 'delay': 0.5, 'text': 'FIRST'},
            {'id': 's2', 'delay': 1.1, 'text': 'SECOND'},
            {'id': 's3', 'delay': 1.7, 'text': 'THIRD'},
        ],
        'timeline': [
            (100, 'capture', 'initial'),
            (1000, 'capture', 'after-s1'),
            (1600, 'capture', 'after-s2'),
            (2300, 'capture', 'after-s3'),
            (3200, 'capture', 'after-s3-later'),
        ],
    },
    'route-stdout-three-no-key': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'route': 'stdout', 'enter_handler': True},
        'segments': [
            {'id': 's1', 'delay': 0.5, 'text': 'FIRST'},
            {'id': 's2', 'delay': 1.1, 'text': 'SECOND'},
            {'id': 's3', 'delay': 1.7, 'text': 'THIRD'},
        ],
        'timeline': [
            (100, 'capture', 'initial'),
            (1000, 'capture', 'after-s1'),
            (1600, 'capture', 'after-s2'),
            (2300, 'capture', 'after-s3'),
            (3200, 'capture', 'after-s3-later'),
        ],
    },
    'control-typing': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'route': 'stdout', 'enter_handler': True},
        'segments': [
            {'id': 's1', 'delay': 0.6, 'text': 'CLOCK 12:00'},
            {'id': 's2', 'delay': 1.6, 'text': 'GIT main'},
            {'id': 's3', 'delay': 2.6, 'text': 'USER me'},
        ],
        'timeline': [
            (100, 'capture', 'initial'),
            (300, 'type', 'echo '),
            (800, 'type', 'hel'),
            (1200, 'capture', 'after-s1'),
            (1400, 'type', 'lo'),
            (2200, 'capture', 'after-s2'),
            (2400, 'type', ' world'),
            (3200, 'capture', 'after-s3'),
            (3300, 'type', '!'),
            (3600, 'capture', 'after-later-key'),
            (3800, 'key', 'Enter'),
            (4300, 'capture', 'after-enter'),
        ],
    },
    'enter-during-results-and-output': {
        'cols': 80, 'rows': 30, 'reserved': 1,
        'config': {'layout': 'single', 'route': 'stdout', 'hold': True,
                   'enter_handler': True},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'EARLY1'},
            {'id': 's2', 'delay': 0.9, 'text': 'EARLY2'},
            {'id': 's3', 'delay': 1.5, 'text': 'PENDING'},
            {'id': 's4', 'delay': 3.0, 'text': 'LATER'},
        ],
        'timeline': [
            (100, 'type', OUTPUT_COMMAND),
            (800, 'capture', 'before-enter'),
            (1000, 'key', 'Enter'),
            (1500, 'capture', 'during-output-1'),
            (2000, 'capture', 'during-output-2'),
            (2500, 'capture', 'during-output-3'),
            (3600, 'capture', 'after-command'),
            (3900, 'type', 'x'),
            (4200, 'capture', 'after-typing-x'),
        ],
    },
    'multiline-command': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'route': 'stdout', 'hold': True,
                   'enter_handler': True},
        'segments': [
            {'id': 's1', 'delay': 0.4, 'text': 'EARLY'},
            {'id': 's2', 'delay': 1.8, 'text': 'PENDING'},
            {'id': 's3', 'delay': 5.0, 'text': 'LATER'},
        ],
        'timeline': [
            (200, 'type', 'Write-Output "one'),
            (450, 'key', 'Enter'),
            (1000, 'capture', 'continuation-after-s1'),
            (2400, 'capture', 'after-s2-during-continuation'),
            (2600, 'type', 'two"'),
            (2900, 'capture', 'after-typing-two'),
            (3100, 'key', 'Enter'),
            (3700, 'capture', 'after-command'),
            (5600, 'capture', 'after-later-would-be-due'),
        ],
    },
    'ctrlc-at-prompt': {
        'cols': 80, 'rows': 24, 'reserved': 1,
        'config': {'layout': 'single', 'route': 'stdout', 'enter_handler': True},
        'segments': [
            {'id': 's1', 'delay': 0.3, 'text': 'EARLY'},
            {'id': 's2', 'delay': 1.8, 'text': 'LATE'},
            {'id': 's3', 'delay': 3.0, 'text': 'LAST'},
        ],
        'timeline': [
            (600, 'type', 'abc'),
            (950, 'capture', 'before-ctrl-c'),
            (1200, 'key', 'CtrlC'),
            (1600, 'capture', 'after-ctrl-c'),
            (2400, 'capture', 'after-s2-on-new-prompt'),
            (2600, 'type', 'x'),
            (2900, 'capture', 'after-typing-x'),
            (3800, 'capture', 'after-s3-on-new-prompt'),
        ],
    },
}


def ps_quote(value):
    return "'" + str(value).replace("'", "''") + "'"


def write_config(case_dir, case):
    cfg = case['config']
    segments = case.get('segments', [])
    lines = []
    lines.append('$global:ProtoPromptText = ' + ps_quote(cfg.get('prompt', 'PS> ')))
    lines.append('$global:ProtoReservedRows = ' + str(case['reserved']))
    lines.append('$global:ProtoLayout = ' + ps_quote(cfg.get('layout', 'single')))
    lines.append('$global:ProtoSep = ' + ps_quote(cfg.get('sep', ' | ')))
    lines.append('$global:ProtoRoute = ' + ps_quote(cfg.get('route', 'stdout')))
    lines.append('$global:ProtoHold = $' + ('true' if cfg.get('hold') else 'false'))
    lines.append('$global:ProtoEnterHandler = $' + ('false' if cfg.get('enter_handler') is False else 'true'))
    lines.append('$global:ProtoSegments = @(')
    for index, seg in enumerate(segments):
        suffix = ',' if index < len(segments) - 1 else ''
        lines.append(
            '  @{ Id = %s; Delay = %s; Text = %s }%s'
            % (ps_quote(seg['id']), repr(float(seg['delay'])), ps_quote(seg['text']), suffix)
        )
    lines.append(')')
    with open(os.path.join(case_dir, 'config.ps1'), 'w', encoding='utf-8') as f:
        f.write('\n'.join(lines) + '\n')


def run_case(name):
    case = CASES[name]
    cols = case['cols']
    rows = case['rows']
    run_dir = os.path.join(BASE, name)
    if os.path.exists(run_dir):
        shutil.rmtree(run_dir)
    home = os.path.join(run_dir, 'home')
    case_dir = os.path.join(run_dir, 'case')
    work = os.path.join(run_dir, 'work')
    profile_dir = os.path.join(home, 'Documents', 'PowerShell')
    for path in (home, case_dir, work, profile_dir,
                 os.path.join(home, 'AppData', 'Roaming'),
                 os.path.join(home, 'AppData', 'Local')):
        os.makedirs(path, exist_ok=True)
    write_config(case_dir, case)
    shutil.copyfile(PROFILE_SOURCE, os.path.join(profile_dir, 'Microsoft.PowerShell_profile.ps1'))

    env = os.environ.copy()
    env['USERPROFILE'] = home
    env['HOME'] = home
    env['APPDATA'] = os.path.join(home, 'AppData', 'Roaming')
    env['LOCALAPPDATA'] = os.path.join(home, 'AppData', 'Local')
    env['HOMEDRIVE'] = 'C:'
    env['HOMEPATH'] = home[2:]
    env['PROTO_CASE'] = case_dir
    env['TERM'] = 'xterm-256color'

    proc = winpty.PtyProcess.spawn(
        [PWSH, '-NoLogo'], cwd=work, env=env, dimensions=(rows, cols))

    screen = pyte.Screen(cols, rows)
    stream = pyte.Stream(screen)
    lock = threading.Lock()
    state = {'last': time.time(), 'stop': False}

    def reader():
        while not state['stop']:
            try:
                data = proc.read(4096)
            except EOFError:
                break
            except Exception:
                break
            if not data:
                continue
            with lock:
                stream.feed(data)
                state['last'] = time.time()

    thread = threading.Thread(target=reader, daemon=True)
    thread.start()

    events_path = os.path.join(case_dir, 'events.log')

    def read_events():
        try:
            with open(events_path, encoding='utf-8', errors='replace') as f:
                return f.read()
        except FileNotFoundError:
            return ''

    def settle(idle=0.04, maxwait=0.5):
        deadline = time.time() + maxwait
        while time.time() < deadline:
            with lock:
                since = time.time() - state['last']
            if since >= idle:
                return
            time.sleep(0.01)

    def elapsed_ms():
        return int(round((time.time() - t0) * 1000))

    def capture(label):
        settle()
        with lock:
            lines = list(screen.display)
            cx = screen.cursor.x
            cy = screen.cursor.y
        t = elapsed_ms()
        print('=== capture %s t+%dms cursor=(%d,%d) ===' % (label, t, cx, cy))
        printed = False
        for i, line in enumerate(lines):
            text = line.rstrip()
            if text:
                print('%2d|%s' % (i + 1, text))
                printed = True
        if not printed:
            print('(no non-blank row)')
        sys.stdout.flush()

    deadline = time.time() + 25
    t0 = None
    while time.time() < deadline:
        ev = read_events()
        for line in ev.splitlines():
            if ' ready ' in (' ' + line + ' '):
                t0 = int(line.split()[0]) / 1000.0
                break
        if t0 is not None:
            break
        time.sleep(0.02)
    if t0 is None:
        print('ERROR: ready not found')
        print(read_events())
        proc.close(force=True)
        return
    prompt_text = case['config'].get('prompt', 'PS> ').strip()
    deadline = time.time() + 10
    while time.time() < deadline:
        with lock:
            shown = prompt_text in '\n'.join(screen.display)
        if shown:
            break
        time.sleep(0.02)
    settle()
    print('case=%s size=%sx%s t0_epoch_ms=%d prompt_ready_at_t=%dms'
          % (name, cols, rows, int(t0 * 1000), elapsed_ms()))

    for event in case.get('timeline', []):
        target_ms, action, arg = event
        target = t0 + target_ms / 1000.0
        now = time.time()
        if target > now:
            time.sleep(target - now)
        if action == 'capture':
            capture(arg)
        elif action == 'type':
            proc.write(arg)
        elif action == 'key':
            proc.write(KEYS[arg])
        elif action == 'resize':
            new_cols, new_rows = arg
            with lock:
                screen.resize(new_rows, new_cols)
            proc.setwinsize(new_rows, new_cols)
            print('=== resized to %sx%s t+%dms ==='
                  % (new_cols, new_rows, elapsed_ms()))
            sys.stdout.flush()
        else:
            raise ValueError('unknown action ' + action)

    settle()
    print('=== state files ===')
    for seg in case.get('segments', []):
        path = os.path.join(case_dir, 'state', seg['id'] + '.txt')
        if os.path.exists(path):
            with open(path, encoding='utf-8', errors='replace') as f:
                print('state %s=%s' % (seg['id'], f.read()))
        else:
            print('state %s=absent' % seg['id'])
    print('=== events.log ===')
    print(read_events().rstrip())
    sys.stdout.flush()
    state['stop'] = True
    try:
        proc.close(force=True)
    except Exception:
        pass


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8')
    run_case(sys.argv[1])
```

## Case results

### Segments finishing at different times while typing

Done:
80 by 24 pane,
`ProtoReservedRows = 1`,
single layout with separator ` | `,
and segments at 0.6,
1.6 and 2.6 s with texts `CLOCK 12:00`,
`GIT main` and `USER me`.
Typed `echo `,
`hel`,
`lo`,
` world` and `!` at 300,
800,
1400,
2400 and 3300 ms,
then Enter at 3800 ms.
The timer actions fired at 0.634,
1.725 and 2.712 s.

```text
# screen capture: segments-typing, 80x24
initial:
 2|PS>
after s1, t+1201:
 1|CLOCK 12:00
 2|PS> echo hel
after s2, t+2201:
 1|CLOCK 12:00 | GIT main
 2|PS> echo hello
after s3, t+3201:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world
after a later key, t+3601:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world!
after Enter, t+4301:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world!
 3|hello
 4|world!
 5|CLOCK 12:00 | GIT main | USER me
 6|PS>
```

Outcome:
right.
Each segment appeared in its reserved row when its own timer action ran,
the typed text and cursor stayed intact,
and typing continued.
The new prompt kept the previous segment values because the prototype never clears its result files.

### A segment finishing after Enter

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.4 s with `OLD-SEGMENT` and s2 at 2.5 s with `LATE-OLD`.
Typed `Write-Output "done"` at 100 ms and pressed Enter at 950 ms.
Captured the new prompt at 1800 ms,
then waited without keys for s2,
typed `x` at 3600 ms,
then `Ctrl+C` at 4200 ms and Enter at 4800 ms.

```text
# screen capture: segment-after-enter, 80x24
before Enter, t+901:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
new prompt before s2, t+1801:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT
 5|PS>
late s2 with no key, t+3301:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS>
after typing x, t+3902:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS> x
next prompt after Ctrl+C, t+4601:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS> x^C
 6|OLD-SEGMENT | LATE-OLD
 7|PS>
next prompt after Enter, t+5201:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS> x^C
 6|OLD-SEGMENT | LATE-OLD
 7|PS>
 8|OLD-SEGMENT | LATE-OLD
 9|PS>
```

Outcome:
right for placement and typing;
wrong for freshness and staying.
The new prompt had already shown `OLD-SEGMENT` because the prototype keeps its result files.
s2's action ran at 2.601 s on the active new prompt and painted row 4,
which is the row over the new `PS>` at row 5,
without touching the old prompt rows 1 and 2.
Typing `x` went to the prompt row.
The stale value stayed across the following prompts.

### A segment finishing while a command prints output

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.4 s with `BEFORE` and s2 at 1.0 s with `DURING-OUTPUT`.
Typed `1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }` at 150 ms
and pressed Enter at 850 ms.
Captured before Enter at 700 ms,
during output at 1500 and 2200 ms,
after the command at 3200 ms,
then typed `1` and pressed Enter at 3500 and 3700 ms.

```text
# screen capture: segment-during-command-output, 80x24
before Enter, t+701:
 1|BEFORE
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
during output after s2, t+1503:
 1|BEFORE | DURING-OUTPUT
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }out-3
 3|out-1
 4|out-2
still printing, t+2222:
 1|BEFORE | DURING-OUTPUT
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }out-3
 3|out-4
 4|out-5
 5|out-6
after command returned, t+3202:
 1|BEFORE | DURING-OUTPUT
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }out-3
 3|out-4
 4|out-5
 5|out-6
 6|BEFORE | DURING-OUTPUT
 7|PS>
next prompt, t+4201:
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
s2's action ran at 1.153 s and called `InvokePrompt()` while the command was printing.
It wrote the prompt rows over the command's output:
`out-3` was glued to the command line on row 2,
and `out-4` and `out-5` overwrote `out-1` and `out-2` on rows 3 and 4.
The new prompt on rows 6 and 7 had the correct layout.

### Clear screen (Ctrl+L)

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.5 s with `LEFT` and s2 at 1.8 s with `RIGHT`.
Captured after s1 at 1100 ms,
pressed `Ctrl+L` at 1300 ms,
captured at 1600 ms,
waited without keys past s2's due time,
typed `x` at 2900 ms,
then `Ctrl+C` at 3500 ms and Enter at 4000 ms.

```text
# screen capture: clear-screen, 80x24
after s1, t+1101:
 1|LEFT
 2|PS>
after Ctrl+L, t+1601:
 1|LEFT
 2|PS>
after s2 was due, no key, t+2601:
 1|LEFT | RIGHT
 2|PS>
after typing x, t+3201:
 1|LEFT | RIGHT
 2|PS> x
next prompt after Ctrl+C, t+3801:
 1|LEFT | RIGHT
 2|PS> x^C
 3|LEFT | RIGHT
 4|PS>
next prompt after Enter, t+4401:
 1|LEFT | RIGHT
 2|PS> x^C
 3|LEFT | RIGHT
 4|PS>
 5|LEFT | RIGHT
 6|PS>
```

Outcome:
right.
`Ctrl+L` cleared the screen and called the prompt function again at 1.305 s,
so the reserved row `LEFT` reappeared immediately.
s2's action fired at 1.943 s with no key and painted `LEFT | RIGHT` on row 1.

### Completion listing (Ctrl+Space MenuComplete)

Done:
80 by 24 pane,
one reserved row,
single layout,
working directory holding `alpha-1` through `alpha-8`,
s1 at 0.4 s with `LEFT` and s2 at 1.8 s with `RIGHT`.
Typed `Get-ChildItem alpha-` at 900 ms,
pressed `Ctrl+Space` at 1100 ms to open PSReadLine's completion menu,
captured the listing at 1600 ms,
waited without keys for s2,
pressed `Escape` at 2700 ms,
then `Ctrl+C` at 3200 ms and Enter at 3700 ms.

```text
# screen capture: completion-listing, 80x24
listing shown, t+1602:
 1|LEFT
 2|PS> Get-ChildItem .\alpha-1
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 5|C:\proto\run\05-completion\work\alpha-1
after s2 with no key, t+2401:
 1|LEFT | RIGHT
 2|PS> Get-ChildItem .\alpha-1
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 5|C:\proto\run\05-completion\work\alpha-1
after Escape, t+3001:
 1|LEFT | RIGHT
 2|PS> Get-ChildItem alpha-
after Ctrl+C, t+3501:
 1|LEFT | RIGHT
 2|PS> Get-ChildItem alpha-^C
 3|LEFT | RIGHT
 4|PS>
next prompt, t+4101:
 1|LEFT | RIGHT
 2|PS> Get-ChildItem alpha-^C
 3|LEFT | RIGHT
 4|PS>
 5|LEFT | RIGHT
 6|PS>
```

Outcome:
right.
The completion menu listed the matches on row 3 and the selected item's path on row 5.
When s2 fired at 2.107 s with no key,
`InvokePrompt()` updated the reserved row to `LEFT | RIGHT` on row 1
and left the listing on row 3 intact.
`Escape` closed the menu and restored the typed text `Get-ChildItem alpha-`.
`Ctrl+C` drew a clean prompt block.

### History search (Ctrl+R)

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.3 s with `LEFT` and s2 at 2.8 s with `RIGHT`.
History held `Write-Output history-target-one` and `Write-Output another-entry`.
Typed and ran them at 800 and 1400 ms,
pressed `Ctrl+R` at 2100 ms,
typed `target` at 2400 ms,
waited without keys for s2,
pressed Enter at 3700 ms and again at 4500 ms.

```text
# screen capture: history-search, 80x24
reverse search open, t+2701:
 1|LEFT
 2|PS> Write-Output history-target-one
 3|history-target-one
 4|LEFT
 5|PS> Write-Output another-entry
 6|another-entry
 7|LEFT
 8|PS> Write-Output history-target-one
 9|bck-i-search: target_
after s2 with no key, t+3401:
 1|LEFT
 2|PS> Write-Output history-target-one
 3|history-target-one
 4|LEFT
 5|PS> Write-Output another-entry
 6|another-entry
 7|LEFT | RIGHT
 8|PS> Write-Output history-target-one
 9|bck-i-search: target_
after accepting the search, t+4201:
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
next prompt, t+4901:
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
PowerShell's reverse search showed `bck-i-search: target_` on a status row under the prompt row.
When s2 fired at 3.032 s with no key,
row 7 changed to `LEFT | RIGHT` while rows 8 and 9 stayed intact.
Accepting the search ran the found command,
printed `history-target-one` on row 9,
and drew a clean prompt block on rows 10 and 11.

### A typed line long enough to wrap

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.5 s with `LEFT` and s2 at 1.5 s with `LATE-SEGMENT`.
Typed `Write-Output ` followed by 90 `x` characters at 200 ms,
so the cursor moved to the continuation row.
Captured after s1 at 1000 ms and after s2 with no key at 2200 ms,
typed `Z` at 2400 ms,
then `Ctrl+C` at 3000 ms,
then `1` and Enter at 3500 and 3700 ms.

```text
# screen capture: long-typed-line-wrap, 80x24
after s1, t+1001:
 1|LEFT
 2|PS> Write-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxx
after s2 with no key, t+2201:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxx
after typing Z, t+2801:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxxZ
after Ctrl+C, t+3301:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxxZ^C
 4|LEFT | LATE-SEGMENT
 5|PS>
next prompt, t+4201:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxxZ^C
 4|LEFT | LATE-SEGMENT
 5|PS> 1
 6|1
 7|LEFT | LATE-SEGMENT
 8|PS>
```

Outcome:
right.
s1 drew `LEFT` on row 1 and kept the wrapped line on rows 2 and 3,
including the cursor on row 3.
s2 painted row 1 to `LEFT | LATE-SEGMENT` while the cursor stayed on the continuation row;
`Z` appeared at the end of the wrapped line.
No segment text overwrote the typed line.

### A command of several lines

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.5 s with `LEFT` and s2 at 1.8 s with `LATE-SEGMENT`.
Typed `Write-Output "one` at 200 ms and pressed Enter at 450 ms to reach the `>>` line.
Captured at 1100 ms and after s2 with no key at 2400 ms,
typed `two"` at 2600 ms,
pressed Enter at 3100 ms and again at 3800 ms.

```text
# screen capture: multiline-command, 80x24
at continuation after s1, t+1102:
 1|LEFT
 2|PS> Write-Output "one
 3|>>
after s2 with no key, t+2402:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output "one
 3|>>
after typing two", t+2901:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output "one
 3|>> two"
after Enter, t+3602:
 1|LEFT | LATE-SEGMENT
 2|PS> Write-Output "one
 3|>> two"
 4|one
 5|two
 6|LEFT | LATE-SEGMENT
 7|PS>
next prompt, t+4201:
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
right.
s1 drew row 1 and left the typed command and `>>` rows intact.
s2 updated row 1 while the continuation was open.
After the second Enter,
`two"` ran and printed `one` and `two`,
and the new prompt never duplicated a row.

### Change of window size

Done:
80 by 24 pane until a resize to 30 by 24,
one reserved row,
single layout,
s1 at 0.4 s with `ALPHA-123456789` and s2 at 1.9 s with `BETA-123456789`.
Typed `typed` at 150 ms,
captured after s1 at 1000 ms,
resized at 1300 ms,
captured at 1700 and 2600 ms without keys,
typed `!` at 2900 ms,
then `Ctrl+C` at 3400 ms.

```text
# screen capture: window-resize, 80x24 then 30x24
after s1 at 80 columns, t+1001:
 1|ALPHA-123456789
 2|PS> typed
resized to 30x24 at t+1301
after resize before s2, t+1701:
 1|ALPHA-123456789
 2|PS> typed
after s2 with no key, t+2601:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|PS> typed
after typing !, t+3201:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|PS> typed!
next prompt after Ctrl+C, t+3703:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|PS> typed!^C
 4|ALPHA-123456789 | BETA-1234567
 5|89
 6|PS>
```

Outcome:
wrong and staying for a repaint after a resize in this terminal.
The resize itself kept both rows intact at 30 columns,
unlike the Linux capture where the pane blanked.
s2 fired at 2.001 s and called `InvokePrompt()` at 30 columns:
the raw joined row of 32 characters wrapped so `89` landed on row 2,
and `PS> typed` moved to row 3.
`ExtraPromptLineCount` stayed at 1 while the row occupied two physical rows,
so another repaint would clear the wrong rows.
The next prompt reproduced the same wrapped layout.

Two control runs kept their content through the same resize:
a plain prompt with no reserved rows,
and a two-line prompt with no repaint.
In the no-repaint probe,
`cd` sent at 1.8 s was still absent at the 2.3 s capture
and had appeared by the 3.0 s capture,
and `ef` sent at 3.2 s appeared by the 3.6 s capture;
the resize itself did not blank the screen.

```text
# screen capture: probe-resize-keys, 80x24 then 30x24
before resize, t+902:
 1|PS> ab
after resize, t+1501:
 1|PS> ab
after typing cd at 1800, capture t+2301:
 1|PS> ab
after typing cd, capture t+3001:
 1|PS> abcd
after typing ef at 3200, capture t+3601:
 1|PS> abcdef
```

### Prompt at the bottom row

Done:
80 by 8 pane,
one reserved row,
single layout,
s1 at 0.8 s with `SHORT`,
s2 at 1.8 s with `WIDE-` plus 90 `x` characters,
and s3 at 2.8 s with `HUGE-` plus 200 `y` characters.
Ran `1..20` at 150 ms and pressed Enter at 300 ms so the prompt sat at the bottom rows.
Captured before s1 at 700 ms,
after each segment at 1600,
2700 and 3800 ms,
typed `ok` at 4000 ms,
then `Ctrl+C` at 4600 ms and Enter at 5100 ms.

```text
# screen capture: bottom-row-scroll, 80x8
prompt at bottom before s1, t+700:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 8|PS>
after short s1, t+1601:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|SHORT
 8|PS>
after wide s2, t+2702:
 1|16
 2|17
 3|18
 4|19
 5|20
 6|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 7|xxxxxxxxxxxxxxxxxxxxxxx
 8|PS>
after huge s3, t+3801:
 1|19
 2|20
 3|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
after typing ok, t+4301:
 1|19
 2|20
 3|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS> ok
after Ctrl+C, t+4901:
 1|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 2|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 3|PS> ok^C
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
next prompt, t+5501:
 1|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 2|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 3|PS>
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
```

Outcome:
wrong and staying.
The short segment painted on row 7 over the prompt row without scrolling.
The wide segment wrapped across rows 6 and 7 and scrolled the pane up one row,
while the prompt stayed on row 8.
The huge segment repeated the old `SHORT | WIDE` row on rows 3 and 4,
wrapped its own text over rows 5 to 7,
and left `PS>` on row 8.
Typing `ok` worked on row 8.
`Ctrl+C` and Enter drew another prompt with the same overlong rows over row 8,
so the damaged rows stayed.

### First line wider than the window, whole-segment wrap with two reserved rows

Done:
60 by 12 pane,
`ProtoReservedRows = 2`,
wrap layout with width 60 and separator ` | `,
s1 at 0.4 s with `USER masked-***`,
s2 at 1.4 s with `GIT branch main`,
and s3 at 2.4 s with `CLOCK 2026-12-20 12:34:56`.
The joined width with separators is 61 characters,
over the 59-column limit used by the wrap layout.
Typed `echo `,
`o`,
`k` and `!` at 200,
800,
1600 and 2600 ms,
then pressed Enter at 3500 ms.

```text
# screen capture: wide-whole-wrap-two-reserved, 60x12
after s1, t+1002:
 1|USER masked-***
 3|PS> echo o
after s2, t+2002:
 1|USER masked-*** | GIT branch main
 3|PS> echo ok
after s3, t+3001:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
after the later key, t+3200:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
after Enter, t+4001:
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
and row 2 held the entire clock segment on its own line.
The prompt row on row 3 and the typed text stayed intact.
After Enter,
the new prompt reserved rows 5 and 6 and placed `PS>` at row 7.

### First line wider than the window, whole-segment wrap with one reserved row

Done:
60 by 12 pane,
`ProtoReservedRows = 1`,
wrap layout with width 60 and separator ` | `,
`ProtoOverflowExtra = $true` so the prompt emitted the second layout row anyway,
the same three segments and timings as the two-row case,
and a fourth segment at 4.2 s with `LATER`.
Typed `echo `,
`o`,
`k` and `!` at 200,
800,
1600 and 2600 ms,
pressed Enter at 3500 ms,
then waited without keys for `LATER`,
typed `z` at 5200 ms,
then `Ctrl+C` at 5700 ms.

```text
# screen capture: wide-whole-wrap-one-reserved, 60x12
after s3, t+3000:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
after the new prompt, t+4001:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|CLOCK 2026-12-20 12:34:56
 7|PS>
after s4 with no key, t+5001:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|USER masked-*** | GIT branch main
 7|CLOCK 2026-12-20 12:34:56 | LATER
 8|PS>
after typing z, t+5501:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|USER masked-*** | GIT branch main
 7|CLOCK 2026-12-20 12:34:56 | LATER
 8|PS> z
next prompt after Ctrl+C, t+6001:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|USER masked-*** | GIT branch main
 7|CLOCK 2026-12-20 12:34:56 | LATER
 8|PS> z^C
 9|USER masked-*** | GIT branch main
10|CLOCK 2026-12-20 12:34:56 | LATER
11|PS>
```

Outcome:
wrong,
and mending only for a freshly drawn prompt.
The first paint with three prompt rows looked right on rows 1 to 3
even though only one row was reserved and `ExtraPromptLineCount` was 1.
When `LATER` arrived at 4.470 s and called `InvokePrompt()`,
it cleared only `ExtraPromptLineCount + 1` rows from `_initialY - 1`,
leaving the stale first line on row 5,
duplicating the first line on row 6,
and moving the prompt down to row 8.
A fresh prompt after `Ctrl+C` drew rows 9 to 11 correctly,
but a later repaint would again start one row too low.

### First line wider than the window, raw single layout

Done:
40 by 12 pane,
one reserved row,
single layout with separator ` | `,
s1 at 0.4 s with `SEG1-` plus 15 `a` characters,
s2 at 1.4 s with `SEG2-` plus 15 `b` characters,
and s3 at 2.4 s with `SEG3-` plus 15 `c` characters.
Each segment is 20 characters and the joined results exceed the 40-column pane.
Typed `c`,
`m` and `d` at 1100,
2100 and 3100 ms,
then `Ctrl+C` at 3600 ms and Enter at 4100 ms.

```text
# screen capture: wide-raw-one-row, 40x12
after s1, t+1001:
 1|SEG1-aaaaaaaaaaaaaaa
 2|PS>
after s2, t+2009:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|bbb
 3|PS> c
after s3, t+3001:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 3|bbb | SEG3-ccccccccccccccc
 4|PS> cm
after typing cmd, t+3401:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 3|bbb | SEG3-ccccccccccccccc
 4|PS> cmd
after Ctrl+C, t+3906:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 3|bbb | SEG3-ccccccccccccccc
 4|PS> cmd^C
 5|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 6|bbb | SEG3-ccccccccccccccc
 7|PS>
next prompt, t+4501:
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
The raw first line wrapped onto the next physical row,
so `InvokePrompt()`'s row calculation duplicated the first line on row 2
and placed the rest on row 3,
with `PS>` pushed to row 4.
The prompt row still accepted typed `cmd` on row 4.
Fresh prompts from `Ctrl+C` and Enter showed the joined 66-character line wrapped over two rows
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
Captured at 1000 ms,
typed `1` and pressed Enter at 1300 and 1500 ms.

```text
# screen capture: segment-wider-than-window, 40x12
after the 58-character segment, t+1001:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|PS>
next prompt, t+2001:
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
A whole-segment layout cannot fit a segment wider than a row.
The next prompt kept the same truncated row and kept `PS>` on the third row.

### Late result arriving at the Enter transition

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.4 s with `OLD-SEGMENT` and s2 at 1.5 s with `LATE-OLD`.
Typed `Write-Output "done"` at 100 ms,
captured before Enter at 800 ms,
pressed Enter at 1100 ms,
captured after Enter and s2 at 2500 ms,
typed `x` at 2800 ms,
then `Ctrl+C` at 3300 ms.

```text
# screen capture: late-result-after-enter, 80x24
before Enter, t+801:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
after Enter and s2, t+2501:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS>
after typing x, t+3101:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS> x
next prompt after Ctrl+C, t+3601:
 1|OLD-SEGMENT
 2|PS> Write-Output "done"
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|PS> x^C
 6|OLD-SEGMENT | LATE-OLD
 7|PS>
```

Outcome:
right for the prompt block and typed line;
wrong for stale state on the next prompt.
The new prompt was drawn before s2's action ran at 1.753 s,
so `InvokePrompt()` used the new prompt's coordinates and updated row 4.
The old prompt's row 1 stayed `OLD-SEGMENT`.
The new prompt on rows 4 and 5 showed `OLD-SEGMENT | LATE-OLD` and accepted `x` on row 5.
No command output was damaged in this case,
unlike section `A segment finishing while a command prints output`.

### Work a prompt started ended when Enter is pressed

Done:
80 by 24 pane,
one reserved row,
single layout,
s1 at 0.4 s with `EARLY`,
and a real child `pwsh` worker started at profile load by `Start-Process -PassThru`,
which sleeps 3.0 s and then writes `LATE-PROCESS` to the state folder.
A second timer at 3.5 s reads that file if present and calls `InvokePrompt()`.
Two runs were made:
one with a `Set-PSReadLineKeyHandler -Key Enter` handler that stops the worker with `Stop-Process`
and then calls `AcceptLine`,
and one with no Enter override.
Both typed `Write-Output "done"` at 100 ms and pressed Enter at 1100 ms,
captured the new prompt at 1700 ms,
waited without keys past the worker's 3.0 s,
and captured at 4200 ms.

With the Enter handler:

```text
# screen capture: enter-stops-worker, 80x24
before Enter, t+901:
 1|EARLY
 2|PS> Write-Output "done"
new prompt, t+1702:
 1|EARLY
 2|PS> Write-Output "done"
 3|done
 4|EARLY
 5|PS>
after the worker would have finished, t+4201:
 1|EARLY
 2|PS> Write-Output "done"
 3|done
 4|EARLY
 5|PS>
after typing x, t+4801:
 1|EARLY
 2|PS> Write-Output "done"
 3|done
 4|EARLY
 5|PS> x
```

```text
# events.log excerpt: enter-stops-worker
17:31:06.197 worker-started pid=2264
17:31:07.373 enter-stopping-worker pid=2264
17:31:07.388 enter-stopped-worker exited=True
17:31:09.971 worker-result-absent
```

The worker's result file was absent at the end.

Without the Enter handler:

```text
# screen capture: worker-without-stop, 80x24
before Enter, t+901:
 1|EARLY
 2|PS> Write-Output "done"
new prompt, t+1701:
 1|EARLY
 2|PS> Write-Output "done"
 3|done
 4|EARLY
 5|PS>
after the worker result and repaint, t+4202:
 1|EARLY
 2|PS> Write-Output "done"
 3|done
 4|EARLY | LATE-PROCESS
 5|PS>
after typing x, t+4801:
 1|EARLY
 2|PS> Write-Output "done"
 3|done
 4|EARLY | LATE-PROCESS
 5|PS> x
```

```text
# events.log excerpt: worker-without-stop
17:31:13.585 worker-started pid=5100
17:31:17.384 worker-result-arrived
17:31:17.387 before-invoke w
17:31:17.398 after-invoke w
```

The worker's result file was present at the end.

Outcome:
with the Enter handler,
right:
the child process was stopped at 1.118 s,
`WaitForExit` reported it exited,
the result never appeared,
and the new prompt stayed `EARLY`.
Without the handler,
wrong and staying for the adopted rule:
the worker kept running past Enter,
wrote its result at 3.740 s,
and the timer's `InvokePrompt()` painted `EARLY | LATE-PROCESS` onto the active new prompt's row 4.

### Three results arriving with no key, and which route decides

Done:
second guest,
80 by 24 pane,
one reserved row,
single layout,
three segments `FIRST`,
`SECOND` and `THIRD` due at 0.5,
1.1 and 1.7 s,
and no key sent at all.
Two runs were made:
first with the worker writing each result as a line on its standard output
and the shell registering `Process.OutputDataReceived` with `Register-ObjectEvent`;
second with the worker replacing a `.txt` file in the state folder
and the shell watching it with `FileSystemWatcher` and `Register-ObjectEvent`.

With the worker's standard output:

```text
# screen capture: route-stdout-three-no-key, 80x24
initial:
 2|PS>
after s1, t+1001:
 1|FIRST
 2|PS>
after s2, t+1601:
 1|FIRST | SECOND
 2|PS>
after s3, t+2301:
 1|FIRST | SECOND | THIRD
 2|PS>
after a later capture, t+3201:
 1|FIRST | SECOND | THIRD
 2|PS>
```

```text
# events.log excerpt: route-stdout-three-no-key
22:04:08.139 worker-stdout [s1|FIRST]
22:04:08.146 before-invoke s1
22:04:08.150 prompt-called
22:04:08.170 after-invoke s1
22:04:08.791 worker-stdout [s2|SECOND]
22:04:08.793 before-invoke s2
22:04:08.794 prompt-called
22:04:08.798 after-invoke s2
22:04:09.434 worker-stdout [s3|THIRD]
22:04:09.437 before-invoke s3
22:04:09.438 prompt-called
22:04:09.443 after-invoke s3
```

With the watched folder:

```text
# screen capture: route-fsw-three-no-key, 80x24
initial:
 2|PS>
after s1, t+1002:
 2|PS>
after s2, t+1602:
 1|FIRST | SECOND
 2|PS>
after s3, t+2301:
 1|FIRST | SECOND
 2|PS>
after a later capture, t+3201:
 1|FIRST | SECOND | THIRD
 2|PS>
```

```text
# events.log excerpt: route-fsw-three-no-key
22:02:50.636 fsw-event path=...\s1.tmp
22:02:50.637 fsw-event path=...\s1.tmp
22:02:50.953 fsw-event path=...\s1.txt
22:02:50.965 fsw-result s1 [FIRST]
22:02:51.295 fsw-event path=...\s2.tmp
22:02:51.296 fsw-event path=...\s2.tmp
22:02:51.296 fsw-event path=...\s2.txt
22:02:51.298 fsw-result s2 [SECOND]
22:02:51.942 fsw-event path=...\s3.tmp
22:02:51.942 fsw-event path=...\s3.tmp
22:02:52.271 fsw-event path=...\s3.txt
22:02:52.275 fsw-result s3 [THIRD]
```

Outcome:
right on both routes for delivery with no key.
The stdout route delivered one event per result:
`FIRST` painted at 0.757 s after t0 (due at 0.5 s),
`SECOND` at 1.409 s (due at 1.1 s),
and `THIRD` at 2.052 s (due at 1.7 s).
The FileSystemWatcher route also delivered all three,
but showed duplicate events for each `.tmp` write and `.txt` replacement,
and painted `FIRST` at 1.043 s,
`SECOND` at 1.376 s and `THIRD` at 2.353 s,
so the 2.301 s capture still lacked `THIRD`.
Both routes left all three state files.
The stdout route was chosen for the remaining cases:
it had one event per result,
no temporary files,
no duplicate events,
and painted sooner.
The visibility lag on both routes is PSReadLine's 300 ms event poll.

### Results arriving while typing (control)

Done:
second guest,
80 by 24 pane,
one reserved row,
single layout with separator ` | `,
stdout route,
and segments at 0.6,
1.6 and 2.6 s with texts `CLOCK 12:00`,
`GIT main` and `USER me`.
Typed `echo `,
`hel`,
`lo`,
` world` and `!` at 300,
800,
1400,
2400 and 3300 ms,
then Enter at 3800 ms.

```text
# screen capture: control-typing, 80x24
initial:
 2|PS>
after s1, t+1211:
 1|CLOCK 12:00
 2|PS> echo hel
after s2, t+2201:
 1|CLOCK 12:00 | GIT main
 2|PS> echo hello
after s3, t+3201:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world
after a later key, t+3601:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world!
after Enter, t+4301:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world!
 3|hello
 4|world!
 5|CLOCK 12:00 | GIT main | USER me
 6|PS>
```

```text
# events.log excerpt: control-typing
22:03:05.799 worker-stdout [s1|CLOCK 12:00]
22:03:05.809 before-invoke s1
22:03:05.831 after-invoke s1
22:03:06.391 worker-stdout [s2|GIT main]
22:03:06.394 before-invoke s2
22:03:06.413 after-invoke s2
22:03:07.382 worker-stdout [s3|USER me]
22:03:07.383 before-invoke s3
22:03:07.394 after-invoke s3
22:03:08.508 enter line=[echo hello world!] incomplete=False errors=0
22:03:08.778 worker-processes-before count=0
22:03:08.830 command-start epoch=1797804188829
```

Outcome:
right.
Each worker result painted in its reserved row while the user typed,
the typed text and cursor stayed intact,
and the Enter handler ran on the complete line,
found no worker process left (the worker had finished after the last result),
recorded `command-start`,
and accepted the command.

### Enter while results are still coming, then a command printing output for a second

Done:
second guest,
80 by 30 pane,
one reserved row,
single layout,
stdout route with `hold` set,
and segments s1 at 0.4 s with `EARLY1`,
s2 at 0.9 s with `EARLY2`,
s3 at 1.5 s with `PENDING`,
and s4 at 3.0 s with `LATER`.
Typed this command at 100 ms:

```powershell
# typed command: enter-during-results-and-output
1..10 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 100 }; "worker-listing:"; Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*proto\worker*' } | Select-Object ProcessId,ParentProcessId,Name | Format-Table -AutoSize; "worker-count=" + @(Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*proto\worker*' }).Count
```

Captured before Enter at 800 ms,
pressed Enter at 1000 ms,
captured during output at 1500,
2000 and 2500 ms,
captured after the command at 3600 ms,
typed `x` at 3900 ms,
and captured at 4200 ms.

```text
# screen capture: enter-during-results-and-output, 80x30
before Enter, t+802:
 1|EARLY1
 2|PS> 1..10 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 100 }; "worker-
 3|listing:"; Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '
 4|*proto\worker*' } | Select-Object ProcessId,ParentProcessId,Name | Format-Table
 5|-AutoSize; "worker-count=" + @(Get-CimInstance Win32_Process | Where-Object { $_
 6|.CommandLine -like '*proto\worker*' }).Count
during output, t+1517:
 1|EARLY1 | EARLY2
 2|PS> 1..10 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 100 }; "worker-
 3|listing:"; Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '
 4|*proto\worker*' } | Select-Object ProcessId,ParentProcessId,Name | Format-Table
 5|-AutoSize; "worker-count=" + @(Get-CimInstance Win32_Process | Where-Object { $_
 6|.CommandLine -like '*proto\worker*' }).Count
 7|out-1
 8|out-2
 9|out-3
during output, t+2001:
 1|EARLY1 | EARLY2
 2|PS> 1..10 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 100 }; "worker-
 3|listing:"; Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '
 4|*proto\worker*' } | Select-Object ProcessId,ParentProcessId,Name | Format-Table
 5|-AutoSize; "worker-count=" + @(Get-CimInstance Win32_Process | Where-Object { $_
 6|.CommandLine -like '*proto\worker*' }).Count
 7|out-1
 8|out-2
 9|out-3
10|out-4
11|out-5
12|out-6
13|out-7
after the command, t+2501:
 1|EARLY1 | EARLY2
 2|PS> 1..10 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 100 }; "worker-
 3|listing:"; Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '
 4|*proto\worker*' } | Select-Object ProcessId,ParentProcessId,Name | Format-Table
 5|-AutoSize; "worker-count=" + @(Get-CimInstance Win32_Process | Where-Object { $_
 6|.CommandLine -like '*proto\worker*' }).Count
 7|out-1
 8|out-2
 9|out-3
10|out-4
11|out-5
12|out-6
13|out-7
14|out-8
15|out-9
16|out-10
17|worker-listing:
18|worker-count=0
19|EARLY1 | EARLY2
20|PS>
after typing x, t+4201:
 1|EARLY1 | EARLY2
 2|PS> 1..10 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 100 }; "worker-
 3|listing:"; Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '
 4|*proto\worker*' } | Select-Object ProcessId,ParentProcessId,Name | Format-Table
 5|-AutoSize; "worker-count=" + @(Get-CimInstance Win32_Process | Where-Object { $_
 6|.CommandLine -like '*proto\worker*' }).Count
 7|out-1
 8|out-2
 9|out-3
10|out-4
11|out-5
12|out-6
13|out-7
14|out-8
15|out-9
16|out-10
17|worker-listing:
18|worker-count=0
19|EARLY1 | EARLY2
20|PS> x
```

```text
# events.log excerpt: enter-during-results-and-output
22:03:13.219 worker-stdout [s1|EARLY1]
22:03:13.250 after-invoke s1
22:03:13.729 worker-stdout [s2|EARLY2]
22:03:13.746 after-invoke s2
22:03:13.754 enter line=[1..10 | ... ] incomplete=False errors=0
22:03:13.755 enter-complete
22:03:13.807 worker-processes-before count=7
22:03:13.810 worker-process pid=4696 ppid=3760 name=python.exe cmd=...\worker.py stdout ... hold s1|0.4|EARLY1 s2|0.9|EARLY2 s3|1.5|PENDING s4|3|LATER
22:03:13.811 worker-process pid=3684 ppid=4696 name=python.exe cmd=...\child.py s3 1.5 PENDING hold
22:03:13.811 worker-process pid=576 ppid=4696 name=python.exe cmd=...\child.py s4 3 LATER hold
22:03:13.811 worker-process pid=1172 ppid=5848 name=python.exe cmd=...\grandchild.py
22:03:13.812 worker-process pid=4924 ppid=4504 name=python.exe cmd=...\grandchild.py
22:03:13.812 worker-process pid=2224 ppid=576 name=python.exe cmd=...\grandchild.py
22:03:13.812 worker-process pid=4480 ppid=3684 name=python.exe cmd=...\grandchild.py
22:03:13.818 job-terminate result=True close=True
22:03:13.892 worker-processes-after count=0
22:03:13.893 command-start epoch=1797804193892
22:03:15.112 prompt-called
```

Outcome:
right.
Enter ran while `s3` and `s4` were still pending:
s1 and s2 had painted,
and s3 and s4 were the children still running.
The handler listed 7 worker processes before stopping,
including the worker,
two children and four grandchildren,
stopped the job object,
and listed 0 after.
The command then printed `out-1` through `out-10` over a second;
no output row was overwritten,
no `PENDING` or `LATER` result arrived,
the command's own process listing printed `worker-listing:` and `worker-count=0`,
and the state files for s3 and s4 stayed absent.
The handler recorded `command-start` before `AcceptLine`.

### A command of several lines with the Enter key handler

Done:
second guest,
80 by 24 pane,
one reserved row,
single layout,
stdout route with `hold` set,
and segments s1 at 0.4 s with `EARLY`,
s2 at 1.8 s with `PENDING`,
and s3 at 5.0 s with `LATER`.
Typed `Write-Output "one` at 200 ms and pressed Enter at 450 ms to reach the `>>` line,
captured at 1000 ms,
captured again at 2400 ms after s2,
typed `two"` at 2600 ms,
captured at 2900 ms,
pressed Enter at 3100 ms,
captured at 3700 ms,
and captured at 5600 ms after s3's due time.

```text
# screen capture: multiline-command, 80x24
continuation after s1, t+1001:
 1|EARLY
 2|PS> Write-Output "one
 3|>>
after s2 during continuation, t+2401:
 1|EARLY | PENDING
 2|PS> Write-Output "one
 3|>>
after typing two", t+2901:
 1|EARLY | PENDING
 2|PS> Write-Output "one
 3|>> two"
after Enter, t+3701:
 1|EARLY | PENDING
 2|PS> Write-Output "one
 3|>> two"
 4|one
 5|two
 6|EARLY | PENDING
 7|PS>
after s3 would be due, t+5601:
 1|EARLY | PENDING
 2|PS> Write-Output "one
 3|>> two"
 4|one
 5|two
 6|EARLY | PENDING
 7|PS>
```

```text
# events.log excerpt: multiline-command
22:03:21.481 enter line=[Write-Output "one] incomplete=True errors=1
22:03:21.481 enter-incomplete
22:03:23.061 worker-stdout [s2|PENDING]
22:03:23.077 after-invoke s2
22:03:24.062 enter line=[Write-Output "one<LF>two"] incomplete=False errors=0
22:03:24.063 enter-complete
22:03:24.166 worker-processes-before count=5
22:03:24.170 worker-process pid=436 ppid=3764 name=python.exe cmd=...\worker.py stdout ... hold s1|0.4|EARLY s2|1.8|PENDING s3|5|LATER
22:03:24.171 worker-process pid=4508 ppid=436 name=python.exe cmd=...\child.py s3 5 LATER hold
22:03:24.171 worker-process pid=5940 ppid=5268 name=python.exe cmd=...\grandchild.py
22:03:24.173 worker-process pid=2016 ppid=4620 name=python.exe cmd=...\grandchild.py
22:03:24.174 worker-process pid=2972 ppid=4508 name=python.exe cmd=...\grandchild.py
22:03:24.178 job-terminate result=True close=True
22:03:24.283 worker-processes-after count=0
22:03:24.307 command-start epoch=1797804204306
22:03:24.357 prompt-called
```

Outcome:
right.
The first Enter reported `incomplete=True errors=1` and `enter-incomplete`,
did not stop the worker,
and PSReadLine showed `>>`;
the worker's `PENDING` result still painted row 1 while the continuation was open.
The second Enter reported the whole buffer as `incomplete=False errors=0`,
stopped the job object after listing 5 processes,
listed 0 after,
recorded `command-start`,
and accepted the command;
`Write-Output` printed `one` and `two`,
s3 never arrived,
and the new prompt had the correct rows.

### Ctrl+C at the prompt

Done:
second guest,
80 by 24 pane,
one reserved row,
single layout,
stdout route,
and segments s1 at 0.3 s with `EARLY`,
s2 at 1.8 s with `LATE`,
and s3 at 3.0 s with `LAST`.
Typed `abc` at 600 ms,
captured before `Ctrl+C` at 950 ms,
pressed `Ctrl+C` at 1200 ms,
captured at 1600 and 2400 ms,
typed `x` at 2600 ms,
captured at 2900 ms,
and captured at 3800 ms.

```text
# screen capture: ctrlc-at-prompt, 80x24
before Ctrl+C, t+951:
 1|EARLY
 2|PS> abc
after Ctrl+C, t+1601:
 1|EARLY
 2|PS> abc^C
 3|EARLY
 4|PS>
after s2 on the new prompt, t+2401:
 1|EARLY
 2|PS> abc^C
 3|EARLY | LATE
 4|PS>
after typing x, t+2901:
 1|EARLY
 2|PS> abc^C
 3|EARLY | LATE
 4|PS> x
after s3 on the new prompt, t+3801:
 1|EARLY
 2|PS> abc^C
 3|EARLY | LATE | LAST
 4|PS> x
```

```text
# events.log excerpt: ctrlc-at-prompt
22:04:14.656 worker-stdout [s1|EARLY]
22:04:14.668 prompt-called
22:04:14.679 after-invoke s1
22:04:15.442 prompt-called
22:04:16.398 worker-stdout [s2|LATE]
22:04:16.403 prompt-called
22:04:16.412 after-invoke s2
22:04:17.474 worker-stdout [s3|LAST]
22:04:17.476 prompt-called
22:04:17.481 after-invoke s3
```

Outcome:
right for `Ctrl+C` not breaking the prompt or the worker.
`Ctrl+C` cancelled the line,
drew a new prompt block on rows 3 and 4 through the prompt function,
and did not invoke the Enter key handler:
the log had no `enter` line.
The worker went on and painted `LATE` and then `LAST` on row 3,
the reserved row over the new `PS>` at row 4,
while `x` typed on row 4 stayed intact.
In the full design one worker per prompt would make the new prompt's hook decide
whether to keep or replace the old worker;
this prototype started its single worker once at profile load.

## Answer

Yes:
PowerShell on Windows can show its prompt at once and repaint each segment when its own result arrives,
while the user types,
through a `prompt` function that reads each result
and PSReadLine's public `[Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()`
with `Set-PSReadLineOption -ExtraPromptLineCount` set to the number of segment rows over the prompt row.
In the recorded runs:
the prompt appeared at once,
each timer event action ran while PSReadLine waited for a key and repainted through `prompt` and `InvokePrompt()`,
on Windows `InvokePrompt()` returned without any key,
so results painted while idle and while typing without queueing,
typed text and cursor kept their place including a wrapped typed line and a `>>` continuation,
history search kept its status row,
the completion menu stayed attached under the updated prompt,
Ctrl+L redrew the prompt row with its segment,
and whole-segment wrapping to a second reserved row moved the clock segment as a whole.

A process outside the shell can also reach the prompt with no key pressed.
The worker's standard output through a .NET `Process` object's `OutputDataReceived` event,
registered with `Register-ObjectEvent` and read with `BeginOutputReadLine()`,
carried three results with distinct ids and texts to `prompt` and `InvokePrompt()`;
each painted in the reserved row,
and the route was chosen over `FileSystemWatcher`
because it had one event per result and painted sooner.
`FileSystemWatcher` with `Register-ObjectEvent` also delivered all three with no key,
but the worker's write-temp-then-replace pattern produced duplicate events and delayed its paints.
An Enter key handler that checks PSReadLine's `IncompleteInput` parse errors,
stops a Win32 kill-on-close job object,
lists the worker's processes,
notes the command start time,
and calls `AcceptLine()`:
kept a command of several lines working while still ending the worker's whole tree at the final Enter,
and when Enter ran during pending results,
the command's one second of output stayed intact,
no pending result painted,
and the process listing went from seven worker processes to zero.
`Ctrl+C` at the prompt did not run the Enter handler,
drew a new prompt,
and the worker's later results painted on that new prompt's reserved row.

What breaks it:

- Event actions run while PSReadLine waits,
  through its 300 ms idle wait and a small pipeline that processes events.
  Timer displays therefore lagged their due time by up to about 0.3 s,
  and OnIdle fired only while the buffer was empty.
  The worker's stdout results also painted on that 300 ms poll,
  and `FileSystemWatcher` took extra polls behind its temporary-file events.
- Calling `InvokePrompt()` while a command prints output uses the old prompt coordinates,
  writes over the command's output lines,
  and loses output.
  Ending the worker and its child processes at Enter from a key handler prevented that
  in the recorded command-output case.
- `InvokePrompt()` clears and redraws only `ExtraPromptLineCount + 1` rows from `_initialY - ExtraPromptLineCount`.
  A wrapped row beyond the reserved count duplicates lines and shifts rows on a later repaint.
  Whole-segment wrapping works only when the configured reserved rows cover the layout rows;
  a single segment wider than a row cannot move whole to any row,
  and truncating it loses text.
- At the bottom row,
  overlong rows wrap and scroll,
  leaving stale duplicated segment rows while `PS>` stays usable on the bottom row.
- After a resize and an `InvokePrompt()` repaint at the new width,
  a joined row that becomes wider than the new pane wraps onto the prompt row
  and breaks the row count.
  Without a repaint the rows stayed intact through the resize,
  but a key sent 0.5 s after the resize was not yet on screen at a capture 0.5 s after sending.
- Segment state persisted across prompts,
  so old values appeared as placeholders,
  a late result painted on a later prompt,
  and the same stale value stayed across following prompts.
- Nothing ended the work a prompt started unless an Enter key handler stopped it;
  in the first run's control one child process kept running past Enter and painted its result on the next prompt.
  A kill-on-close job object stopped the worker,
  its children and its grandchildren,
  and a process listing before and after showed 7 and 0.
  A handler that stopped the worker on every Enter without checking `IncompleteInput`
  would end it at the first Enter of a multiline command;
  checking parse errors kept the worker painting during the `>>` continuation.
- `PSReadLine 2.4.5`'s default key handlers did not bind `Ctrl+U`,
  so a raw `0x15` byte appeared as `^U` and did not clear the line;
  recovery here used `Ctrl+C`,
  and the completion listing used `Ctrl+Space` (`MenuComplete`).

All wrong prompt displays in the cases either stayed wrong by design
(raw overflow,
truncation,
bottom-row wrapping,
one reserved row for a wrapped layout,
resize wrapping) or mended at a fresh prompt while the damaged rows stayed in scrollback.
The command-output case damaged output permanently when the worker was not ended;
ending the worker and its tree at Enter prevented it.
The worker-without-stop case showed the stale-value rule on a fresh prompt,
and the `Ctrl+C` case showed the prototype's single worker continuing across a new prompt.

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
  Ctrl+L kept the segment row because PSReadLine's clear-screen path called the prompt function again.
- In bash,
  the writer had to be anchored by cursor save and restore and reserved newline rows.
  In PowerShell,
  the row count is declared once with `ExtraPromptLineCount` and the prompt function returns all rows of the prompt;
  adding an unpredicted wrapped row breaks the same way in both.
- PowerShell ties the repaint to the event loop and its 300 ms idle poll,
  adding that quantization that bash's separate writer did not have.

## What differs from PowerShell on Linux

Compared with [the Linux PowerShell record][linux-repaint]:

- Linux ran `pwsh 7.4.7` and `PSReadLine 2.3.6` with .NET 8.0.12 under `tmux 3.3a`;
  Windows ran `pwsh 7.7.1` and `PSReadLine 2.4.5` with .NET 11.0.1 under pywinpty ConPTY and pyte 0.8.2.
- The largest behavioral difference:
  on Linux `InvokePrompt()` from an event action blocked at the end of `Render()`
  until the next key,
  so only the first idle result painted and later ones queued.
  On Windows `InvokePrompt()` returned in 4 to 12 ms with no key,
  and the second idle result painted without a key:
  `FIRST` after s1 and `FIRST | SECOND` after s2.
- Because Windows did not block,
  idle results painted on their own schedule,
  and a queued action did not change the previous prompt's row after Enter.
  On Linux a late result at the Enter transition also changed the old prompt's row;
  here it changed only the active new prompt's row.
- On Linux a resize after an `InvokePrompt()` repaint blanked the pane until the next key,
  while plain and multiline prompts without a repaint kept their content.
  On Windows the pane did not blank in any of those runs:
  both controls kept their rows,
  and the repaint after resize redrew at the new width,
  where a joined row wrapped onto the prompt row.
- Linux showed a completion listing after two Tabs and cleared lines with `Ctrl+U`;
  in `PSReadLine 2.4.5` on Windows `Tab` was `TabCompleteNext` and `Ctrl+U` was not bound,
  so these runs used `Ctrl+Space` (`MenuComplete`) and `Ctrl+C` (`CopyOrCancelLine`).
- On Windows a real child process started by `Start-Process` was stopped at Enter
  with `Stop-Process` inside a PSReadLine Enter key handler,
  and the result never arrived;
  the control without the handler kept the process running past Enter and painted its late result on the new prompt.
  Linux did not run such a handler.
- Both left segment state across prompts,
  painted over a printing command's output,
  broke raw overflow,
  one-reserved-row wrap,
  truncation,
  bottom-row wrapping,
  and a single segment wider than the window in the same ways.

## What the Linux record's closing list asked Windows to show

- Terminal protocol:
  Linux used `tmux 3.3a` capture;
  Windows used ConPTY created by pywinpty 3.1.2 and a `pyte 0.8.2` screen buffer,
  as stated in `Limits`.
  The resize result differed:
  no blanking on Windows after `InvokePrompt`,
  and a wrapped joined row after the resize.
- Starting and ending processes:
  Linux used one `pwsh` per `podman run` container and `tmux`;
  Windows used one `pwsh` per ConPTY with a throwaway `USERPROFILE`,
  and `Start-Process` and `Stop-Process` for the worker cases.
- Cursor-position read and input reader lock:
  the Linux record said `TryGetCursorPosition` and `SyncTextReader` are Unix code paths
  and `InvokePrompt()` from an event action blocked until a key.
  On Windows it did not block;
  the measured return times and PSReadLine 2.4.5 source are in
  section `InvokePrompt from an event action returns without a key`.
- Signals and terminal-size changes:
  no signal was used on Windows.
  Resize went through `PtyProcess.setwinsize` and `pyte.Screen.resize`,
  and its results are in section `Change of window size` and the resize probe.
- Shell startup path:
  Windows used `USERPROFILE\Documents\PowerShell\Microsoft.PowerShell_profile.ps1` under a throwaway `USERPROFILE`,
  `C:\proto\pwsh\pwsh.exe`,
  and Windows paths under `C:\proto`.

[planning]: ../bash-prompt-to-replace-starship.md
[bash-repaint]: repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md
[linux-repaint]: repaint-of-a-prompt-in-powershell-on-linux-2026-12-20.md
