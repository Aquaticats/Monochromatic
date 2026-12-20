# Repaint of a prompt's segments in PowerShell on Linux (2026-12-20)

State on 2026-12-20T17:06:55-05:00:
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
- Recorded inside the first container:
  `pwsh 7.4.7` (`GitCommitId 7.4.7`),
  `.NET 8.0.12`,
  `PSReadLine 2.3.6`,
  `tmux 3.3a` (`tmux 3.3a-3`),
  Debian GNU/Linux 12 (bookworm),
  and `TERM=screen-256color`.
- Ran again on 2026-12-20 on the current stable releases:
  installed `pwsh 7.7.1` from Microsoft's release archive
  `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/powershell-7.7.1-linux-x64.tar.gz`
  in a derived image from the locally cached `docker.io/library/ubuntu:24.04`
  (image ID `2b147973fd863c93ced60f325461fe0e262b91317b008e6a2d961f13e81af0e4`,
  used with `--pull=never`),
  and verified the archive's SHA-256 `a65a8c81e51dbc4d4f492c737b0a0c635444107748bfb470b04819932dde79eb`
  from the release asset `hashes.sha256` inside the build.
  The derived image ID was `8e9c6d041e0cfc1d4855394ae611d117161c84b1e5b0960021c6f36df0334ee9`.
  Inside it:
  `pwsh 7.7.1` (`GitCommitId 7.7.1`),
  `.NET 11.0.1`,
  `PSReadLine 2.4.5`
  (the newest stable `PSReadLine` release on 2026-12-20 and the version `pwsh 7.7.1` ships),
  `tmux 3.4` (`tmux 3.4-1ubuntu0.3`),
  Ubuntu 24.04.5 LTS.
  Because `pwsh 7.7.1` already ships `PSReadLine 2.4.5`,
  there was no different newest stable `PSReadLine` to install for a second pass.
  On that release I ran again the blocking experiment,
  the six cases recorded as wrong or wrong and staying,
  and the control case `Segments finishing at different times while typing`.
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
  (the older container reports .NET 8.0.12),
  and checked the source readings against the captures:
  event actions ran while `PSReadLine` waited for a key,
  `InvokePrompt()` redrew the prompt function's current text,
  normal typing preserved the current input,
  and on 7.4.7 `InvokePrompt()` called from an event action blocked at the end of `Render()` until a key arrived.
- Read the `PSReadLine` source at tag `v2.4.5` as well:
  `InvokePrompt` is `PSReadLine/ReadLine.cs` lines 1066 to 1111,
  its end-of-`Render` update is `PSReadLine/Render.cs` line 1113,
  and the idle wait loop reads `_console.CursorTop` at `PSReadLine/ReadLine.cs` lines 263 and 283.
  The current container's `.NET 11.0.1` console behavior was checked by invocation,
  not by reading a matching runtime source tag.
- Ran a third pass on the same current stable releases,
  `pwsh 7.7.1`,
  `.NET 11.0.1`,
  `PSReadLine 2.4.5`,
  `tmux 3.4` and Ubuntu 24.04.5,
  with the same image recipe and verified SHA-256;
  the derived image ID was `d9113025011beef7bbeda6759e8045299c15b50db6aff533b21cf428d02d7f30`.
  That pass tried two direct writers beside the line editor:
  an external `pwsh` process in the pane that owned result arrival times
  and painted the reserved rows with cursor save and restore,
  and an event-action writer inside the shell that painted the same way;
  neither called `InvokePrompt()` nor read any cursor position.
  It ran the deciding three-result no-key case and the listed writer cases on `pwsh 7.7.1`,
  and read `PSReadLine 2.4.5` source for other drawing paths.
- Ran a fourth pass on the same current releases,
  `pwsh 7.7.1`,
  `.NET 11.0.1`,
  `PSReadLine 2.4.5`,
  `tmux 3.4` and Ubuntu 24.04.5,
  with `procps` added to the same image recipe for `ps`;
  the derived image ID was `f5a452521ff75d7ace28ad6b252ded1974d0a7795233d233702f588577e78052`.
  It added a PSReadLine Enter key handler that ended the writer's process group
  before `AcceptLine()` ran,
  and made the prompt function read the writer's result files so far.
  The writer ran in its own process group through `setsid` and held a child `sleep 600`
  as a stand-in for a slow segment child.
  It ran the Enter-with-results-coming case with a process listing,
  the command-of-several-lines case,
  the Ctrl+C-at-prompt case,
  the clear-screen-after-two-results case,
  and the three-results-no-key control.
- The first run's captures remain under each section as the `pwsh 7.4.7` result;
  the second run's captures are under `On pwsh 7.7.1 with PSReadLine 2.4.5`
  in the experiment and in each case that was run again,
  the third run's captures are under the two direct writer route sections,
  and the fourth run's captures are under section `Enter handler and prompt reading the writer results`.
- Touched no host shell file,
  installed nothing on the host,
  ran no interactive shell in the owner's session,
  and used no `git` inside the container.
- Removed the first run's derived image and the pulled base image after its runs,
  and removed the later runs' derived image `localhost/pwsh-repaint-prototype-current:2026-12-20`
  (image IDs `8e9c6d041e0cfc1d4855394ae611d117161c84b1e5b0960021c6f36df0334ee9`,
  `d9113025011beef7bbeda6759e8045299c15b50db6aff533b21cf428d02d7f30`
  and `f5a452521ff75d7ace28ad6b252ded1974d0a7795233d233702f588577e78052`) before finishing.
  The later runs used the locally cached `ubuntu:24.04` base image with `--pull=never`,
  so they pulled no base image.
  Each container removed itself with `--rm`;
  no prototype process or `tmux` session was left running.
- Who wrote and checked:
  this Pi run wrote and checked this file;
  no second reviewer or independent check ran.

## Limits

- `tmux` capture shows what tmux held in its screen buffer,
  not what the terminal OdyTTY draws.
  OdyTTY was not probed.
  The older run used tmux 3.3a and the later runs used tmux 3.4.
  Both blanked the pane after an `InvokePrompt` repaint on resize,
  while the plain and no-repaint controls kept the pane on both.
  On the external direct writer route the resize itself kept the pane on tmux 3.4;
  the writer's repaint after the resize wrapped the raw row over the prompt row.
  tmux answers the terminal cursor position report used by .NET's console reader.
  Another terminal may differ on that report,
  on autowrap,
  on reflow,
  and on resize;
  the resize result in section `Change of window size` is tied to these two tmux versions.
- Two releases were run:
  `pwsh 7.4.7` with `PSReadLine 2.3.6`,
  `.NET 8.0.12`,
  tmux 3.3a and Debian 12;
  and on the next three passes `pwsh 7.7.1` with `PSReadLine 2.4.5`,
  `.NET 11.0.1`,
  tmux 3.4 and Ubuntu 24.04.5.
  The fourth pass added `procps` to the image for its `ps` process listing.
  `PSReadLine 2.4.5` was both the newest stable release on 2026-12-20
  and the version `pwsh 7.7.1` ships,
  so no other `PSReadLine` release was installed.
  Other PowerShell or PSReadLine releases and a bundled or modified build were not run.
- The blocking experiment
  (with its cursor-read check and the two resize controls),
  the six cases recorded as wrong or wrong and staying
  (`A segment finishing while a command prints output`,
  `Change of window size`,
  `Prompt at the bottom row`,
  `First line wider than the window, whole-segment wrap with one reserved row`,
  `First line wider than the window, raw single layout`,
  and `A single segment wider than the window`),
  and the control `Segments finishing at different times while typing` were run on `pwsh 7.7.1` with `InvokePrompt`.
  The direct writer cases were run only on `pwsh 7.7.1` with `PSReadLine 2.4.5`,
  and the event-action direct writer was run only on the deciding three-result no-key case
  because it failed that case.
  The fourth pass's Enter-handler and prompt-reading cases were run only on `pwsh 7.7.1` with `PSReadLine 2.4.5`
  and the external writer.
  The other `InvokePrompt` cases and the `before-enter` hook stand at the `pwsh 7.4.7` result.
- Width was counted with `[Console]::WindowWidth` and `.Length` in characters.
  Every fixture is ASCII;
  wide characters,
  combining characters and `unicode-width` were not tested.
- Each segment's result was a one-shot `System.Timers.Timer` event action in the shell process
  on the `InvokePrompt` route and the event-action writer route,
  standing for a result that arrives at its own time.
  On the external writer route the writer process itself wrote each result file at its due time
  and held a child `/usr/bin/sleep 600` as a stand-in for a slow segment child.
  A real segment that starts a child process writing a result file was not run.
- The prototype keeps result files in one state directory and starts its timers once at profile load.
  The fourth pass's Enter handler stops the external writer's process group before `AcceptLine()`
  and logs `enter-key` and `enter-ready` timestamps just before `AcceptLine()`,
  not the exact first instruction of the command;
  the command's output began within the same millisecond range.
  It also ends the writer at the first Enter of a command of several lines,
  while the command is still being typed;
  later results due during that continuation are cancelled.
  It does not clear result files at Enter or start new segment timers for later prompts,
  so a later prompt shows previous values as placeholders.
  The `before-enter` hook was not run.
- Direct writers beside the line editor were tried in the third pass:
  an external process and an event-action writer,
  both writing ANSI cursor save and restore sequences (`ESC 7` and `ESC 8`) to the pane's stdout.
  Neither called `InvokePrompt()` nor read `[Console]::CursorLeft` or `[Console]::CursorTop`.
  Other terminals and OdyTTY were not probed with the external writer;
  tmux 3.4 was the only screen capture.
  The other `PSReadLine 2.4.5` drawing paths in section `Other PSReadLine 2.4.5 drawing paths` were read from source,
  not run.
- The fourth pass's Enter handler relied on Linux process groups and `setsid`,
  `/bin/bash`,
  `kill` against `-$pgid`,
  and `ps -eo pgid=,stat=` from `procps-ng 4.0.4` to notice when the group was gone.
  The writer's parent was the pane's bash process,
  which reaped the writer so the process listing held no row after the stop;
  with a pane launcher that ran `exec pwsh` instead of running pwsh as a child,
  the killed writer stayed as a `<defunct>` row until its parent exited.
  Whether Windows can stop a process tree from a PSReadLine Enter key handler the same way was not run;
  the Windows record used `Stop-Process` on a child it had started with `Start-Process`.
- The prototype calls the public `[Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()` with no arguments.
  Its reflection signature is `InvokePrompt(ConsoleKeyInfo? key = null, object arg = null)`;
  the zero-argument call worked in PowerShell 7.4.7 and 7.7.1 and is the only form used here.
- The `before-enter` hook was not run.
  Overriding Enter was run only by the fourth pass's prototype key handler;
  the real `before-enter` hook beside it was not run.
- Timings are container measurements under a `--cpus=1` cap,
  and event-action start times were quantized by the idle wait loop.
  They are observations,
  not a throughput claim.

## What PowerShell offers and what it does

PowerShell draws its prompt by calling the function `prompt`.
Both `PSReadLine 2.3.6` and `PSReadLine 2.4.5` offer two relevant pieces for repainting:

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

On `pwsh 7.4.7` with `PSReadLine 2.3.6`,
calling `InvokePrompt()` from a timer event action redrew the screen,
then did not return until the next key arrived.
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

Consequences seen in the cases on `pwsh 7.4.7`:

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

#### On pwsh 7.7.1 with PSReadLine 2.4.5

On the current release the short-prompt experiment no longer blocked at the end of `Render()`.
The first timer action returned 10 ms after it started with no key sent,
and the screen held `first PS>`.
The second timer action,
due at 2.5 s,
did not start after 3.0 s with no keys,
nor after one key `x`;
it started at 46.504 right after the second key `y` at 46.500:

```text
# experiment: InvokePrompt in a timer action on pwsh 7.7.1
shell start 17:34:39.461
prompt drawn at 17:34:42.459
=== 17:34:45.465 after 3.0s, no keys ===
17:34:42.213 profile loaded thread=12
17:34:42.349 timers started thread=12
17:34:42.352 prompt called foo=initial thread=12
17:34:43.612 t1 action start thread=12
17:34:43.616 prompt called foo=first thread=12
17:34:43.622 t1 after invoke thread=12
first PS>
=== send key x at 17:34:45.484 ===
=== 17:34:46.493 after key x ===
17:34:42.213 profile loaded thread=12
17:34:42.349 timers started thread=12
17:34:42.352 prompt called foo=initial thread=12
17:34:43.612 t1 action start thread=12
17:34:43.616 prompt called foo=first thread=12
17:34:43.622 t1 after invoke thread=12
first PS> x
=== send key y at 17:34:46.500 ===
=== 17:34:47.509 after key y ===
17:34:42.213 profile loaded thread=12
17:34:42.349 timers started thread=12
17:34:42.352 prompt called foo=initial thread=12
17:34:43.612 t1 action start thread=12
17:34:43.616 prompt called foo=first thread=12
17:34:43.622 t1 after invoke thread=12
17:34:46.504 t2 action start thread=12
first PS> xy
```

A direct `[Console]::CursorLeft` read from the timer action still blocked until a key:

```text
# experiment: console cursor read from a timer action on pwsh 7.7.1
=== 17:31:57.107 after 2s, no keys ===
17:31:55.077 timer started
17:31:56.329 step 1 start
17:31:56.330 step 2 set CursorVisible false returned
17:31:56.331 step 3 got WindowWidth=80 WindowHeight=24
PS>
=== send key x at 17:31:57.117 ===
=== 17:31:57.925 after key ===
17:31:55.077 timer started
17:31:56.329 step 1 start
17:31:56.330 step 2 set CursorVisible false returned
17:31:56.331 step 3 got WindowWidth=80 WindowHeight=24
17:31:57.121 step 4 got CursorLeft=4
17:31:57.121 step 5 got CursorTop=0
17:31:57.124 step 6 SetCursorPosition returned
17:31:57.126 step 7 Write returned
17:31:57.126 step 8 set CursorVisible true returned
17:31:57.131 step 9 InvokePrompt returned
PS> x
```

In `PSReadLine 2.4.5`,
`Render()` now ends with `_previousRender.UpdateConsoleInfo(bufferWidth, bufferHeight, point.X, point.Y)`
(`PSReadLine/Render.cs` line 1113) instead of reading `console.CursorLeft` and `console.CursorTop` at the end
(`v2.3.6` `PSReadLine/Render.cs` lines 928 to 938),
so the short-prompt `InvokePrompt()` returned without a key.
`InvokePrompt` still reads `console.CursorLeft` and `console.CursorTop`
after writing the prompt text
(`PSReadLine/ReadLine.cs` lines 1107 and 1108).
When the prompt write leaves .NET's cached cursor position valid,
those reads return without a terminal query;
when the prompt wraps and invalidates the cache,
they send a cursor position report and wait for a key.
The current log in section `Prompt at the bottom row` shows that block:
the second timer action had `before-invoke` at t+1821 ms and `after-invoke` at t+2157 ms,
right after the Right key at 2150 ms,
and the third had `before-invoke` at t+2461 ms and `after-invoke` at t+2907 ms,
right after typing `ok` at 2900 ms.

`PSReadLine 2.4.5`'s idle wait loop also reads `_console.CursorTop`
before and after the event-processing pipeline
(`PSReadLine/ReadLine.cs` lines 263 and 283).
After a repaint's `CursorVisible = true` write invalidates the cached cursor position,
those reads wait on the standard input reader lock until keys arrive.
That matches the two-key log:
the first key `x` did not let the queued second timer action run,
and the second key `y` did.
The manual `InvokePrompt` steps and private `Render` experiments in this section remain `pwsh 7.4.7` results;
I did not obtain a 7.7.1 result for those two shapes.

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

The current-release container image used this Containerfile,
which installed `pwsh 7.7.1` from the release archive and verified its SHA-256:

```dockerfile
# prototype-current/Containerfile
FROM docker.io/library/ubuntu:24.04
ARG PWSH_VERSION=7.7.1
ARG PWSH_SHA256=a65a8c81e51dbc4d4f492c737b0a0c635444107748bfb470b04819932dde79eb
RUN apt-get update \
 && apt-get install --yes --no-install-recommends \
      ca-certificates \
      curl \
      tmux \
      libicu74 \
      libssl3t64 \
      zlib1g \
      libgcc-s1 \
      libstdc++6 \
 && curl --fail --silent --show-error --location \
      --output /tmp/pwsh.tar.gz \
      "https://github.com/PowerShell/PowerShell/releases/download/v${PWSH_VERSION}/powershell-${PWSH_VERSION}-linux-x64.tar.gz" \
 && echo "${PWSH_SHA256}  /tmp/pwsh.tar.gz" | sha256sum --check - \
 && mkdir --parents /opt/microsoft/powershell/7 \
 && tar --extract --gzip --file /tmp/pwsh.tar.gz --directory /opt/microsoft/powershell/7 \
 && chmod +x /opt/microsoft/powershell/7/pwsh \
 && ln --symbolic /opt/microsoft/powershell/7/pwsh /usr/bin/pwsh \
 && rm --recursive --force /tmp/pwsh.tar.gz /var/lib/apt/lists/*
```

For the current run,
`lib.sh` used `PATH=/opt/microsoft/powershell/7:/usr/bin:/bin`
instead of the older path `/opt/microsoft/powershell/7-lts`;
the profile and case configuration were unchanged.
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

### Direct writer prototype code

The third pass kept the same prompt function and case config files.
For the external writer route the shell profile started no timers;
its only change from the quoted profile was removing the timer block and logging `no-shell-timers`.
The writer process owned result arrival times and painted the reserved rows:

```powershell
# prototype-writer/writer.ps1
param([string]$CaseDir)
. (Join-Path $CaseDir 'config.ps1')
$stateDir = Join-Path $CaseDir 'state'
$null = New-Item -ItemType Directory -Force -Path $stateDir
$logPath = Join-Path $CaseDir 'writer.log'
$goPath = Join-Path $CaseDir 'go'
$quitPath = Join-Path $CaseDir 'quit'

function Write-WriterLog([string]$message) {
  $line = "$([DateTimeOffset]::Now.ToUnixTimeMilliseconds()) $([DateTime]::Now.ToString('HH:mm:ss.fff')) $message`n"
  [System.IO.File]::AppendAllText($logPath, $line)
}

function Get-Width {
  try {
    $width = [Console]::WindowWidth
    if ($width -gt 0) { return $width }
  } catch {
  }
  return 80
}

function Get-Rows([int]$width) {
  $values = New-Object System.Collections.Generic.List[string]
  foreach ($segment in $global:ProtoSegments) {
    $path = Join-Path $stateDir $segment.Id
    if (Test-Path -LiteralPath $path) {
      $values.Add([System.IO.File]::ReadAllText($path))
    }
  }
  if ($values.Count -eq 0) {
    return @{ ValueCount = 0; Rows = @('') }
  }
  if ($global:ProtoLayout -eq 'single') {
    return @{ ValueCount = $values.Count; Rows = @($values -join $global:ProtoSep) }
  }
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
  return @{ ValueCount = $values.Count; Rows = $rows.ToArray() }
}

function Get-PaintSequence([string[]]$rows, [int]$width) {
  $sequence = "`e7"
  if ($global:ProtoReservedRows -gt 0) {
    $sequence += "`e[$($global:ProtoReservedRows)A"
  }
  for ($index = 0; $index -lt $global:ProtoReservedRows; $index++) {
    $line = ''
    if ($index -lt $rows.Count) {
      $line = $rows[$index]
    }
    if ($global:ProtoLayout -eq 'wrap' -and $global:ProtoTruncate -and $line.Length -gt ($width - 1)) {
      $line = $line.Substring(0, [Math]::Max(0, $width - 1))
    }
    $sequence += "`r" + $line + "`e[K"
    if ($index -lt $global:ProtoReservedRows - 1) {
      $sequence += "`e[1B`r"
    }
  }
  $sequence += "`e8"
  return $sequence
}

while (-not (Test-Path -LiteralPath $goPath)) {
  Start-Sleep -Milliseconds 5
}
$startMs = [DateTimeOffset]::Now.ToUnixTimeMilliseconds()
Write-WriterLog 'go seen'
$written = @{}
$lastSignature = ''
while (-not (Test-Path -LiteralPath $quitPath)) {
  $nowMs = [DateTimeOffset]::Now.ToUnixTimeMilliseconds()
  foreach ($segment in $global:ProtoSegments) {
    if (-not $written.ContainsKey($segment.Id)) {
      $dueMs = $startMs + [int]([double]$segment.Delay * 1000)
      if ($nowMs -ge $dueMs) {
        [System.IO.File]::WriteAllText((Join-Path $stateDir $segment.Id), $segment.Text)
        $written[$segment.Id] = $true
        Write-WriterLog "result-write $($segment.Id)"
      }
    }
  }
  $width = Get-Width
  $result = Get-Rows $width
  if ($result.ValueCount -gt 0) {
    $rows = @($result.Rows)
    $signature = "$width`n" + ($rows -join "`n")
    if ($signature -ne $lastSignature) {
      $sequence = Get-PaintSequence $rows $width
      $bytes = [System.Text.Encoding]::UTF8.GetBytes($sequence)
      $stream = [Console]::OpenStandardOutput()
      $stream.Write($bytes, 0, $bytes.Length)
      $stream.Flush()
      $stream.Dispose()
      $lastSignature = $signature
      Write-WriterLog "paint width=$width rows=$($rows -join ' / ')"
    }
  }
  Start-Sleep -Milliseconds 10
}
Write-WriterLog 'quit'
```

The pane launcher started that writer before replacing itself with the interactive shell:

```bash
# prototype-writer/pane.sh
#!/bin/bash
set -u
MODE="$1"
CASE_DIR="$2"
HOME_DIR="$3"
if [ "$MODE" = "external" ]; then
  /usr/bin/pwsh -NoLogo -NoProfile -File /work/writer/writer.ps1 "$CASE_DIR" < /dev/null &
fi
exec env -i HOME="$HOME_DIR" TERM=screen-256color LANG=C.UTF-8 PROTO_CASE="$CASE_DIR" PROTO_WRITER_MODE="${PROTO_WRITER_MODE:-stream}" PATH=/opt/microsoft/powershell/7:/usr/bin:/bin pwsh -NoLogo
```

For the event-action writer route the shell profile kept its timer block,
and each timer action wrote its result file and called this painting function instead of `InvokePrompt()`:

```powershell
# prototype-writer/profile-eventwriter.ps1, painting function
function Write-PrototypePaint {
  $rows = @(Get-PrototypeSegmentRows)
  $width = Get-PrototypeWidth
  $sequence = Get-PrototypePaintSequence $rows $width
  $bytes = [System.Text.Encoding]::UTF8.GetBytes($sequence)
  if ($global:ProtoWriterMode -eq 'stream') {
    $stream = [Console]::OpenStandardOutput()
    $stream.Write($bytes, 0, $bytes.Length)
    $stream.Flush()
    $stream.Dispose()
  } else {
    [Console]::Out.Write($sequence)
    [Console]::Out.Flush()
  }
}
```

`Get-PrototypePaintSequence` was the same `ESC 7`,
up N rows,
`\r` text `ESC [K`,
`ESC 8` sequence as `Get-PaintSequence` in the external writer.
The third pass's driver ran cases through
`bash /work/run-one3.sh <case> external` or `bash /work/run-one3.sh <case> event console`,
with the same `podman run --rm --cpus=1 --memory=1g --pids-limit=256` image and a fresh run folder per invocation.

For the fourth pass,
the external writer ran in its own process group,
its prompt function read the result files on every call,
and the profile added this Enter key handler:

```powershell
# prototype-enter/profile-externalwriter4.ps1, Enter key handler
Set-PSReadLineKeyHandler -Key Enter -ScriptBlock {
  param($key, $arg)
  $caseDir = $env:PROTO_CASE
  $enterLog = Join-Path $caseDir 'enter.log'
  $enterMs = [DateTimeOffset]::Now.ToUnixTimeMilliseconds()
  [System.IO.File]::AppendAllText($enterLog, "$enterMs $([DateTime]::Now.ToString('HH:mm:ss.fff')) enter-key`n")
  $pgid = ''
  $pgidPath = Join-Path $caseDir 'writer.pgid'
  if (Test-Path -LiteralPath $pgidPath) {
    $pgid = ([System.IO.File]::ReadAllText($pgidPath)).Trim()
  }
  $stopExit = -1
  if ($pgid -match '^\d+$') {
    & /bin/bash /work/writer/stop-group.sh $pgid
    $stopExit = $LASTEXITCODE
  }
  $readyMs = [DateTimeOffset]::Now.ToUnixTimeMilliseconds()
  [System.IO.File]::AppendAllText($enterLog, "$readyMs $([DateTime]::Now.ToString('HH:mm:ss.fff')) enter-ready stop-exit=$stopExit pgid=$pgid`n")
  [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine()
}
```

The group stop script and pane launcher:

```bash
# prototype-enter/stop-group.sh
#!/bin/bash
set -u
pgid="$1"
group_alive() {
  ps -eo pgid=,stat= | awk -v g="$pgid" '$1 == g && $2 !~ /^Z/ { found = 1 } END { exit found ? 0 : 1 }'
}
kill -TERM -- "-$pgid" 2>/dev/null || true
for i in $(seq 1 20); do
  if ! group_alive; then exit 0; fi
  sleep 0.01
done
kill -KILL -- "-$pgid" 2>/dev/null || true
for i in $(seq 1 20); do
  if ! group_alive; then exit 0; fi
  sleep 0.01
done
exit 1
```

```bash
# prototype-enter/pane.sh
#!/bin/bash
set -u
MODE="$1"
CASE_DIR="$2"
HOME_DIR="$3"
if [ "$MODE" = "external" ]; then
  setsid /usr/bin/pwsh -NoLogo -NoProfile -File /work/writer/writer.ps1 "$CASE_DIR" < /dev/null &
  writer_pid=$!
  pgid=$(ps -o pgid= -p "$writer_pid" | tr -d ' ')
  echo "$pgid" > "$CASE_DIR/writer.pgid"
  echo "$writer_pid" > "$CASE_DIR/writer.pid"
fi
env -i HOME="$HOME_DIR" TERM=screen-256color LANG=C.UTF-8 PROTO_CASE="$CASE_DIR" PATH=/opt/microsoft/powershell/7:/usr/bin:/bin pwsh -NoLogo
```

The writer started one child process in its group at startup
(`[System.Diagnostics.Process]::Start('/usr/bin/sleep', '600')`) and logged its PID as `child-pid` in `writer.log`;
the process listing named it beside the writer before Enter.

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

Outcome on pwsh 7.4.7 and PSReadLine 2.3.6:
right for display and typing.
Each segment appeared in its own reserved row position when its timer action ran,
the typed text and cursor stayed intact,
and typing continued.
The third segment's action started at 2.108 s rather than at its 1.6 s due time,
drawn before its action returned and completed when the next key arrived.
The new prompt kept the previous segment values because the prototype never clears its result files.

#### On pwsh 7.7.1 with PSReadLine 2.4.5

Same pane,
configuration and timeline.
The segment actions started at t+863,
t+1276 and t+1807 ms,
returned in 2 to 5 ms each,
and painted the same final screens:

```text
# screen capture: segments-typing on pwsh 7.7.1, 80x24
initial, t+51:
 2|PS>
after s1 scheduled at 600 ms, t+757:
 2|PS> echo
after s2 scheduled at 1100 ms, t+1258:
 1|CLOCK 12:00
 2|PS> echo hel
after s3 scheduled at 1600 ms, t+1727:
 1|CLOCK 12:00 | GIT main
 2|PS> echo hello
after all segments and typing, t+2007:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world
after a later key, t+2356:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world!
after Enter, t+2856:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world!
 3|hello
 4|world!
 5|CLOCK 12:00 | GIT main | USER me
 6|PS>
```

Outcome on pwsh 7.7.1 and PSReadLine 2.4.5:
right for display and typing.
The final segment row,
typed text,
cursor and command output matched the older result.
The timing differed:
at t+757 the first segment had not painted yet
because its action started at t+863,
right after the key `hel` at 850 ms;
the second and third actions likewise started right after keys at 1250 and 1800 ms,
and each action returned in 2 to 5 ms instead of blocking inside `InvokePrompt`.
The new prompt kept the previous segment values.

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

Outcome on pwsh 7.4.7 and PSReadLine 2.3.6:
wrong,
and mending at the next prompt for the prompt layout while the damaged output stayed.
`InvokePrompt` drew the prompt rows over the command's output
while the command was printing:
`out-3` was glued to the command line on row 2,
`out-4` and `out-5` overwrote `out-1` and `out-2` on rows 3 and 4,
and `out-3` and `out-4` were lost from the output.
The new prompt on rows 6 and 7 had the correct layout.
The next prompt on rows 9 and 10 had the correct layout.

#### On pwsh 7.7.1 with PSReadLine 2.4.5

Same pane,
configuration and timeline.
The s1 action started at t+862 ms,
right after Enter at 850 ms,
and s2 started at t+1143 ms and returned in 1 ms while the command printed output:

```text
# screen capture: segment-during-command-output on pwsh 7.7.1, 80x24
before Enter, t+769:
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
during output after s2, t+1458:
 1|BEFORE | DURING-OUTPUT
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }out-3
 3|out-1
 4|out-2
still printing, t+1908:
 1|BEFORE | DURING-OUTPUT
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }out-3
 3|out-4
 4|out-5
after command returned, t+2714:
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

Outcome on pwsh 7.7.1 and PSReadLine 2.4.5:
wrong,
and mending at the next prompt for the prompt layout while the damaged output stayed.
The damaged output matched the older result:
`out-3` was glued to the command line on row 2,
`out-4` and `out-5` overwrote `out-1` and `out-2` on rows 3 and 4,
and `out-3` and `out-4` were lost.
The new prompt on rows 6 and 7 and the next prompt on rows 9 and 10 had the correct layout.
The visible difference was before Enter:
`BEFORE` had not painted at t+769 `before Enter`
because its action started after Enter during command startup.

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

Outcome on pwsh 7.4.7 and PSReadLine 2.3.6:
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

#### On pwsh 7.7.1 with PSReadLine 2.4.5

Same pane,
configuration and timeline.
The s1 action started at t+963 ms,
after the Right key at 950 ms,
so the t+808 capture still showed only `PS> typed`;
s2 started at t+2611 ms after the `!` key at 2600 ms.
The screen went blank on resize and matched the older result after the key:

```text
# screen capture: window-resize on pwsh 7.7.1, 80x24 then 30x24
after s1 at 80 columns, t+808:
 2|PS> typed
before resize, t+1158:
 1|ALPHA-123456789
 2|PS> typed
after resize to 30 columns, before s2, t+1570:
 (no non-blank row; cursor 0,0)
after s2 was due, no key, t+2425:
 (no non-blank row; cursor 0,0)
after key !, t+2873:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|PS> typed!
next prompt, t+3563:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|PS>
 4|ALPHA-123456789 | BETA-1234567
 5|89
 6|PS>
```

Outcome on pwsh 7.7.1 and PSReadLine 2.4.5:
wrong and staying for a repaint after a resize in this terminal.
The resize blanked the pane on tmux 3.4 as it had on tmux 3.3a.
The controls on tmux 3.4 and `pwsh 7.7.1` kept the pane through the same resize:
plain `pwsh` kept `PS /work/exp15/work> typed` on row 1 after resize to 30
and `PS /work/exp15/work> typed!` after the key;
the two-line no-repaint variants kept `ALPHA-123456789` on row 1 and `PS>` on row 2
after resize and `PS> x` after the key.
After the `!` key the screen held the same wrapped rows as on 7.4.7,
with `89` on row 2 and `PS> typed!` on row 3,
and the next prompt repeated the same wrapped layout on rows 4 to 6.
`ExtraPromptLineCount` stayed at 1 while the row occupied two physical rows.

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

Outcome on pwsh 7.4.7 and PSReadLine 2.3.6:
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

#### On pwsh 7.7.1 with PSReadLine 2.4.5

Same pane,
configuration and timeline.
The s1 action returned in 6 ms at t+945 ms;
the s2 action had `before-invoke` at t+1821 ms and `after-invoke` at t+2157 ms,
right after the Right key at 2150 ms;
the s3 action had `before-invoke` at t+2461 ms and `after-invoke` at t+2907 ms,
right after typing `ok` at 2900 ms.
The captures matched the older result row for row:

```text
# screen capture: bottom-row-scroll on pwsh 7.7.1, 80x8
prompt at bottom before s1, t+819:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 8|PS>
after short s1, t+1415:
 7|SHORT
 8|PS>
after wide s2, t+2064:
 1|16
 2|17
 3|18
 4|19
 5|20
 6|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 7|xxxxxxxxxxxxxxxxxxxxxxx
 8|PS>
after huge s3, t+2796:
 1|19
 2|20
 3|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
after typing ok, t+3163:
 1|19
 2|20
 3|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS> ok
after Ctrl+C, t+3511:
 1|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 2|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 3|PS> ok^C
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
next prompt, t+4009:
 1|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 2|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 3|PS>
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
```

Outcome on pwsh 7.7.1 and PSReadLine 2.4.5:
wrong and staying.
Every captured row matched the older result:
the wide and huge rows wrapped and scrolled,
the old `SHORT | WIDE` row appeared twice on rows 3 and 4,
and `PS>` stayed usable on row 8 while Ctrl+C and Enter drew the same overlong rows over it.
The s2 and s3 actions blocked inside `InvokePrompt` until keys because writing the wrapped prompt invalidated the cursor cache before the `CursorLeft` read at `PSReadLine/ReadLine.cs` lines 1107 and 1108.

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

Outcome on pwsh 7.4.7 and PSReadLine 2.3.6:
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

#### On pwsh 7.7.1 with PSReadLine 2.4.5

Same pane,
configuration and timeline.
The segment actions started at t+1062,
t+1932,
t+1954 and t+3585 ms and returned in 3 to 40 ms;
the `LATER` action returned at t+3588 ms without waiting for the `z` key.
The captures showed the same duplicate first line and shifted prompt:

```text
# screen capture: wide-whole-wrap-one-reserved on pwsh 7.7.1, 60x12
after s1, t+856:
 2|PS> echo
after s2, t+1664:
 1|USER masked-***
 2|PS> echo o
after s3, t+2521:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok
after the later key, t+2829:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
after the new prompt and s4, t+3619:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|USER masked-*** | GIT branch main
 7|CLOCK 2026-12-20 12:34:56 | LATER
 8|PS>
after s4 was due, no key, t+4357:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|USER masked-*** | GIT branch main
 7|CLOCK 2026-12-20 12:34:56 | LATER
 8|PS>
after typing z, t+4909:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|PS> echo ok!
 4|ok!
 5|USER masked-*** | GIT branch main
 6|USER masked-*** | GIT branch main
 7|CLOCK 2026-12-20 12:34:56 | LATER
 8|PS> z
next prompt, t+5367:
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

Outcome on pwsh 7.7.1 and PSReadLine 2.4.5:
wrong,
and mending only for a freshly drawn prompt.
The `LATER` repaint left the stale first line on row 5,
duplicated it on row 6,
put `CLOCK | LATER` on row 7,
and moved the prompt to row 8;
the fresh prompt from Enter drew rows 9 to 11 correctly.
The damaged rows matched the older result.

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

Outcome on pwsh 7.4.7 and PSReadLine 2.3.6:
wrong and staying.
The screen held the first physical line twice on rows 1 and 2,
the rest of the wrapped row on row 3,
and `PS>` pushed to row 4.
The prompt row still accepted typed `cmd` on row 4,
but the layout carried a duplicate line and the prompt height no longer matched `ExtraPromptLineCount`.
Fresh prompts from Ctrl+C and Enter showed the 66-character joined line wrapped over two rows
and `PS>` on the row under them,
yet another repaint would again clear too few rows.

#### On pwsh 7.7.1 with PSReadLine 2.4.5

Same pane,
configuration and timeline.
The segment actions started at t+623,
t+2491 and t+2500 ms and returned in 4 to 14 ms.
The captures matched the older broken rows:

```text
# screen capture: wide-raw-one-row on pwsh 7.7.1, 40x12
after s1, t+962:
 1|SEG1-aaaaaaaaaaaaaaa
 2|PS>
after s2, t+1844:
 1|SEG1-aaaaaaaaaaaaaaa
 2|PS> c
after s3, t+2597:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 3|bbb | SEG3-ccccccccccccccc
 4|PS> cm
after typing cmd, t+3564:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 3|bbb | SEG3-ccccccccccccccc
 4|PS> cmd
after Ctrl+C, t+4239:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 3|bbb | SEG3-ccccccccccccccc
 4|PS> cmd^C
 5|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 6|bbb | SEG3-ccccccccccccccc
 7|PS>
next prompt, t+4495:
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

Outcome on pwsh 7.7.1 and PSReadLine 2.4.5:
wrong and staying.
The screen held the first physical line twice on rows 1 and 2,
the wrapped rest on row 3,
and `PS>` on row 4;
the prompt row still accepted `cmd`,
and the fresh prompts from Ctrl+C and Enter showed the 66-character line wrapped over two rows with `PS>` under it.
The wrapped layout still did not match `ExtraPromptLineCount = 1`,
so another repaint would clear too few rows.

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

Outcome on pwsh 7.4.7 and PSReadLine 2.3.6:
wrong and staying.
The prototype truncated the row to width minus one,
39 characters,
so the last 19 `z` characters were lost from the screen.
A whole-segment layout cannot fit a segment wider than a row;
without truncation it wraps and breaks rows as in section `First line wider than the window, raw single layout`.
The next prompt kept the same truncated row and kept `PS>` on the third row.

#### On pwsh 7.7.1 with PSReadLine 2.4.5

Same pane,
configuration and timeline.
The s1 action started at t+490 ms,
had `before-invoke` at t+494 ms and `after-invoke` at t+651 ms,
returning 157 ms later before the Right key at 1000 ms.
The captures matched the older result:

```text
# screen capture: segment-wider-than-window on pwsh 7.7.1, 40x12
after the 58-character segment, t+900:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|PS>
after key Right, t+1531:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|PS>
next prompt, t+2046:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|PS> 1
 4|1
 5|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 7|PS>
```

Outcome on pwsh 7.7.1 and PSReadLine 2.4.5:
wrong and staying.
The segment was truncated to width minus one,
39 characters,
so the last 19 `z` characters were lost from the screen;
the next prompt kept the same truncated row and kept `PS>` on the third row.
This matched the older result.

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

### Direct writer route: a process outside the shell

What was done:
for this route the prompt profile started no shell timers (it logged `no-shell-timers`)
and the external writer process owned result arrival times.
The writer was started in the same tmux pane before the interactive shell,
shared its standard output,
wrote each result file at its segment's delay after `go`,
and wrote the reserved rows with `ESC 7`,
up by `ProtoReservedRows`,
`\r` text `ESC [K`,
`ESC [1B \r` between rows,
and `ESC 8`.
It never called `InvokePrompt()` and never read `[Console]::CursorLeft` or `[Console]::CursorTop`.
The prompt function still rendered the initial prompt and new prompts from the same result files.
Every case in this route used the same 80 by 24 pane unless stated,
and no key was pressed before the stated time.

#### Three results arriving with no key at all

Done:
80 by 24 pane,
one reserved row,
single layout with separator ` | `,
and three writer results at 0.5,
1.0 and 1.5 s from `go` with texts `FIRST`,
`SECOND` and `THIRD`.
No key was sent before t+2300 ms.

```text
# screen capture: direct-writer three-results-no-key, 80x24
before first result, t+90:
 2|PS>
after first result, t+857:
 1|FIRST
 2|PS>
after second result, t+1356:
 1|FIRST | SECOND
 2|PS>
after third result, t+2108:
 1|FIRST | SECOND | THIRD
 2|PS>
after key x, t+2507:
 1|FIRST | SECOND | THIRD
 2|PS> x
next prompt, t+3014:
 1|FIRST | SECOND | THIRD
 2|PS> x
 3|x: The term 'x' is not recognized as a name of a cmdlet, function, script file,
 4|or executable program.
 5|Check the spelling of the name, or if a path was included, verify that the path
 6|is correct and try again.
 8|[General Feedback]
 9|  The most similar commands are:
10|    ➤ %, ?, h, r, [
12|FIRST | SECOND | THIRD
13|PS>
```

Writer log:
`result-write s1` 21:18:01.425 and `paint` 21:18:01.442 with `FIRST`;
`result-write s2` 21:18:01.913 and `paint` 21:18:01.914 with `FIRST | SECOND`;
`result-write s3` 21:18:02.421 and `paint` 21:18:02.423 with `FIRST | SECOND | THIRD`.

Outcome:
right.
Every result painted on its own arrival with no key pressed,
the cursor stayed at column 4 on the prompt row (cursor `4,1`),
typing `x` later landed on the prompt row,
and the next prompt showed all three values.

#### Segments finishing at different times while typing

Done:
80 by 24 pane,
one reserved row,
single layout with separator ` | `,
results `CLOCK 12:00`,
`GIT main` and `USER me` at 0.6,
1.1 and 1.6 s from `go`,
and the same typing timeline as the first `Segments finishing at different times while typing` case:
`echo `,
`hel`,
`lo`,
` world` and `!` at 300,
850,
1250,
1800 and 2150 ms,
Enter at 2500 ms.

```text
# screen capture: direct-writer segments-typing, 80x24
initial, t+88:
 2|PS>
after s1, t+758:
 1|CLOCK 12:00
 2|PS> echo
after s2, t+1256:
 1|CLOCK 12:00 | GIT main
 2|PS> echo hel
after s3, t+1730:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello
after all typing, t+2086:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world
after a later key, t+2370:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world!
after Enter, t+2902:
 1|CLOCK 12:00 | GIT main | USER me
 2|PS> echo hello world!
 3|hello
 4|world!
 5|CLOCK 12:00 | GIT main | USER me
 6|PS>
```

Outcome:
right.
The three results painted while the typed text and cursor stayed intact,
and command output and the new prompt matched the first `Segments finishing at different times while typing` case.

#### A typed line long enough to wrap

Done:
80 by 24 pane,
one reserved row,
single layout,
results `LEFT` and `LATE-SEGMENT` at 0.5 and 1.1 s,
typed `Write-Output ` plus 90 `x` characters at 200 ms,
captured at 450 ms and after each result,
typed `Z` at 1900 ms,
Ctrl+U at 2350 ms,
then `1` and Enter at 2700 and 2850 ms.

```text
# screen capture: direct-writer long-typed-line-wrap, 80x24
before s1, t+467:
 2|PS> Write-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxx
after s1, t+906:
 2|LEFT
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxx
after s2, t+1809:
 2|LEFT | LATE-SEGMENT
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxx
after typing Z, t+2157:
 2|LEFTWrite-Output xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxxxxxxZ
after Ctrl+U, t+2563:
 2|LEFT
next prompt, t+3210:
 2|LEFT1
 3|1
 4|LEFT | LATE-SEGMENT
 5|PS>
```

Outcome:
wrong,
and mending at the next prompt.
The cursor sat on continuation row 3,
so the writer's move up one row painted reserved row 2 over the prompt row,
erasing `PS> Write-Output` and leaving the reserved row 1 blank.
The wrapped typed text on row 3 stayed but its prompt row was gone;
typing `Z` redrew a merged `LEFTWrite-Output` row,
and Ctrl+U left `LEFT` on row 2 without a `PS>` prompt.
The fresh prompt on rows 4 and 5 had the right layout.

#### Completion listing (Tab twice)

Done:
80 by 24 pane,
one reserved row,
single layout,
files `alpha-1` through `alpha-8` in the working directory,
results `LEFT` and `RIGHT` at 0.4 and 1.4 s,
typed `Get-ChildItem alpha-` at 900 ms,
Tab at 1050 and 1200 ms,
captured at 1350 ms and again at 1950 ms with no key,
Right at 2150 ms,
Ctrl+C at 2500 ms,
Enter at 2850 ms.

```text
# screen capture: direct-writer completion-listing, 80x24
listing shown, t+1357:
 1|LEFT
 2|PS> Get-ChildItem ./alpha-
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 4|LEFT
 5|PS> Get-ChildItem ./alpha-
after s2 painted with no key, t+1969:
 1|LEFT
 2|PS> Get-ChildItem ./alpha-
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 4|LEFT | RIGHT
 5|PS> Get-ChildItem ./alpha-
after Ctrl+C, t+2708:
 1|LEFT
 2|PS> Get-ChildItem ./alpha-
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 4|LEFT | RIGHT
 5|PS> Get-ChildItem ./alpha-^C
 6|LEFT | RIGHT
 7|PS>
next prompt, t+3207:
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
The writer painted the reserved row of the current prompt block on row 4 while the listing stayed on row 3,
and the current prompt row on row 5 and its typed text stayed intact.
Ctrl+C drew a clean prompt block.

#### History search (Ctrl+R)

Done:
80 by 24 pane,
one reserved row,
single layout,
results `LEFT` and `RIGHT` at 0.4 and 2.8 s,
ran `Write-Output history-target-one` and `Write-Output another-entry`,
Ctrl+R at 2100 ms,
typed `target` at 2400 ms,
captured at 2600 and 3300 ms with no key,
Enter at 3500 ms and again at 4000 ms.

```text
# screen capture: direct-writer history-search, 80x24
search typed before s2, t+2606:
 1|LEFT
 2|PS> Write-Output history-target-one
 3|history-target-one
 4|LEFT
 5|PS> Write-Output another-entry
 6|another-entry
 7|LEFT
 8|PS> Write-Output history-target-one
 9|bck-i-search: target_
after s2 painted with no key, t+3306:
 1|LEFT
 2|PS> Write-Output history-target-one
 3|history-target-one
 4|LEFT
 5|PS> Write-Output another-entry
 6|another-entry
 7|LEFT | RIGHT
 8|PS> Write-Output history-target-one
 9|bck-i-search: target_
after accepting the search, t+3807:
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
next prompt, t+4305:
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
The writer updated row 7 of the current prompt block to `LEFT | RIGHT`
while the search row 9 and the matched line on row 8 stayed intact;
accepting the search ran the command and drew a clean prompt block.

#### A command of several lines

Done:
80 by 24 pane,
one reserved row,
single layout,
results `LEFT` and `LATE-SEGMENT` at 1.0 and 1.8 s,
typed `Write-Output "one` at 200 ms,
Enter at 450 ms,
captured at 800 ms,
1600 ms and 2400 ms,
typed `two"` at 2600 ms,
Enter at 3100 ms and Enter again at 3700 ms.

```text
# screen capture: direct-writer multiline-command, 80x24
at continuation before s1, t+806:
 2|PS> Write-Output "one
 3|>>
after s1, t+1605:
 2|LEFT
 3|>>
after s2, t+2406:
 2|LEFT | LATE-SEGMENT
 3|>>
after typing two", t+2905:
 2|LEFT | LATE-SEGMENT
 3|>> two"
after Enter, t+3505:
 2|LEFT | LATE-SEGMENT
 3|>> two"
 4|one
 5|two
 6|LEFT | LATE-SEGMENT
 7|PS>
next prompt, t+4055:
 2|LEFT | LATE-SEGMENT
 3|>> two"
 4|one
 5|two
 6|LEFT | LATE-SEGMENT
 7|PS>
 8|LEFT | LATE-SEGMENT
 9|PS>
```

Outcome:
wrong,
and mending at the next prompt.
The cursor sat on continuation row 3,
so the writer painted row 2 over `PS> Write-Output "one` with `LEFT` and then `LEFT | LATE-SEGMENT`.
The typed continuation `two"` on row 3 and the command's output stayed;
the fresh prompt on rows 6 and 7 and the next prompt were clean.

#### Clear screen (Ctrl+L)

Done:
80 by 24 pane,
one reserved row,
single layout,
results `LEFT` and `RIGHT` at 0.5 and 1.5 s,
Ctrl+L at 800 ms,
captured at 700,
900 and 1900 ms,
typed `x` at 2100 ms,
Ctrl+U and Enter at 2500 and 2600 ms.

```text
# screen capture: direct-writer clear-screen, 80x24
after s1, t+720:
 1|LEFT
 2|PS>
after Ctrl+L, t+909:
 1|LEFT
 2|PS>
after s2 painted with no key, t+1906:
 1|LEFT | RIGHT
 2|PS>
after key x, t+2305:
 1|LEFT | RIGHT
 2|PS> x
next prompt, t+2955:
 1|LEFT | RIGHT
 2|PS>
 3|LEFT | RIGHT
 4|PS>
```

Outcome:
right.
Ctrl+L cleared the screen and PSReadLine's clear-screen path called the prompt function again,
which redrew `LEFT` from its result file;
s2 then painted `LEFT | RIGHT` on row 1 with no key while the prompt row stayed on row 2,
and typing `x` landed on the prompt row.

#### Change of window size

Done:
80 by 24 pane until a resize to 30 by 24,
one reserved row,
single layout,
results `ALPHA-123456789` and `BETA-123456789` at 0.4 and 1.9 s,
typed `typed` at 150 ms,
resized to 30 columns at 1300 ms,
captured at 800,
1150,
1550 and 2400 ms,
typed `!` at 2600 ms,
Ctrl+U and Enter at 3050 and 3200 ms.

```text
# screen capture: direct-writer window-resize, 80x24 then 30x24
after s1 at 80 columns, t+807:
 1|ALPHA-123456789
 2|PS> typed
before resize, t+1157:
 1|ALPHA-123456789
 2|PS> typed
after resize to 30 columns, before s2, t+1564:
 1|ALPHA-123456789
 2|PS> typed
after s2 painted with no key, t+2409:
 1|ALPHA-123456789 | BETA-1234567
 2|89
after key !, t+2856:
 1|ALPHA-123456789 | BETA-1234567
 2|89  typed!
next prompt, t+3556:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|ALPHA-123456789 | BETA-1234567
 4|89
 5|PS>
```

Outcome:
wrong,
and staying for a repaint at 30 columns.
The resize itself kept the content on tmux 3.4;
the writer's s2 paint at 30 columns wrote the raw 32-character joined row without truncation,
so `89` wrapped into prompt row 2 and erased `PS> typed`,
and typing `!` landed in the wrapped row as `89  typed!`.
The next prompt drew its two wrapped segment rows on rows 3 and 4 and `PS>` on row 5,
while `ExtraPromptLineCount` was still 1;
a later writer paint would move up one row from row 5 to row 4 instead of the top reserved row.

#### A result arriving while a command prints output

Done:
80 by 24 pane,
one reserved row,
single layout,
results `BEFORE` and `DURING-OUTPUT` at 0.4 and 1.0 s,
typed `1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }` at 150 ms,
Enter at 850 ms,
captured at 750,
1450,
1900 and 2700 ms,
typed `1` at 2900 ms and Enter at 3050 ms.

```text
# screen capture: direct-writer segment-during-command-output, 80x24
before Enter, t+760:
 1|BEFORE
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
during output after s2 painted, t+1455:
 1|BEFORE
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
 3|BEFORE | DURING-OUTPUT
 4|out-2
 5|out-3
still printing, t+1912:
 1|BEFORE
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
 3|BEFORE | DURING-OUTPUT
 4|out-2
 5|out-3
 6|out-4
 7|out-5
after command returned, t+2745:
 1|BEFORE
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
 3|BEFORE | DURING-OUTPUT
 4|out-2
 5|out-3
 6|out-4
 7|out-5
 8|out-6
 9|BEFORE | DURING-OUTPUT
10|PS>
next prompt, t+3407:
 1|BEFORE
 2|PS> 1..6 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
 3|BEFORE | DURING-OUTPUT
 4|out-2
 5|out-3
 6|out-4
 7|out-5
 8|out-6
 9|BEFORE | DURING-OUTPUT
10|PS> 1
11|1
12|BEFORE | DURING-OUTPUT
13|PS>
```

Outcome:
wrong,
and mending at the next prompt for the prompt layout while the damaged output stayed.
The writer anchored to the cursor in the output area,
moved up one row,
and overwrote `out-1` with `BEFORE | DURING-OUTPUT` on row 3;
`out-1` was lost,
`BEFORE` on row 1 became stale,
and the command line on row 2 stayed.
Output resumed on the rows under it with `out-2` through `out-6`,
and the new prompt on rows 9 and 10 had the right layout.

#### Prompt at the bottom row

Done:
80 by 8 pane,
one reserved row,
single layout,
results `SHORT`,
`WIDE-` plus 90 `x` characters and `HUGE-` plus 200 `y` characters at 0.9,
1.6 and 2.3 s,
ran `1..20` at 150 ms and pressed Enter at 300 ms,
captured at 800,
1400,
2050 and 2750 ms,
typed `ok` at 2900 ms,
Ctrl+C at 3300 ms,
Enter at 3650 ms.

```text
# screen capture: direct-writer bottom-row-scroll, 80x8
before s1, t+816:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 8|PS>
after short s1, t+1406:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|SHORT
 8|PS>
after wide s2, t+2055:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 8|xxxxxxxxxxxxxxxxxxxxxxx
after huge s3, t+2755:
 1|17
 2|18
 3|19
 4|20
 5|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 6|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
after typing ok, t+3155:
 1|17
 2|18
 3|19
 4|20
 5|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 6|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|yyyyokyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
after Ctrl+C, t+3505:
 1|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 2|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 3|yyyyok^Cyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
next prompt, t+4005:
 1|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 2|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 3|PS>
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|PS>
```

Outcome:
wrong and staying.
The short result painted row 7 with `PS>` still on row 8,
which looked right.
The wide result wrapped rows 7 and 8 and erased `PS>`,
and the huge result wrapped and scrolled rows 5 to 8 with no prompt left;
typing `ok` wrote into the wrapped `y` row on row 8 as `yyyokyyyy...`.
Ctrl+C and Enter drew a fresh prompt whose four overlong rows stayed on rows 4 to 7 with `PS>` on row 8,
so the damaged rows stayed.

### Direct writer route: the event action itself

What was done:
for this route the prompt profile registered its timers in the shell as before,
and each timer action wrote its result file and painted the reserved rows itself with the same `ESC 7`,
up one row,
`\r` text `ESC [K`,
`ESC 8` sequence,
using either `[Console]::Out.Write` and `[Console]::Out.Flush` or the standard output stream from `[Console]::OpenStandardOutput()`.
It never called `InvokePrompt()` and never read a cursor position.

Deciding case,
with three results due at 0.5,
1.0 and 1.5 s and no key before t+3400 ms:

```text
# screen capture: event-action writer three-results-no-key on pwsh 7.7.1, 80x24
before first result, t+41:
 2|PS>
after s1 due at 500 ms, t+856:
 1|FIRST
 2|PS>
after s2 due at 1000 ms, t+1407:
 1|FIRST
 2|PS>
after s3 due at 1500 ms, t+2206:
 1|FIRST
 2|PS>
still no key, t+3210:
 1|FIRST
 2|PS>
after first key x, t+3709:
 1|FIRST
 2|PS> x
after second key y, t+4312:
 1|FIRST | SECOND | THIRD
 2|PS> xy
```

Event log with the console writer:
`timer-write s1` 21:19:37.639 and `paint-after s1` 21:19:37.651;
`timer-write s2` 21:19:40.904 and `paint-after s2` 21:19:40.907;
`timer-write s3` 21:19:40.908 and `paint-after s3` 21:19:40.909.
The second and third timer actions ran only after the second key `y` at 3.9 s.
The standard-output stream run gave the same captures
(`timer-write s2` 21:20:01.036 and `paint-after s2` 21:20:01.039 after `y`).

Outcome:
wrong.
With no key at all only `FIRST` painted and stayed through 3.2 s;
the first key `x` did not release the second result,
and only the second key `y` let the second and third timer actions run and paint together.
The direct writer did not meet the deciding case when result arrival itself was a PowerShell event action.
The block is the same `PSReadLine 2.4.5` idle-loop cursor reads described in section
`On pwsh 7.7.1 with PSReadLine 2.4.5`:
after the first action's console write,
`_console.CursorTop` in the idle loop waits for keys before the next pipeline processes the queued timers.

### Other PSReadLine 2.4.5 drawing paths

Source reading only;
none of these was run as a prompt repaint:

- `InvokePrompt` is the only public prompt-redraw method,
  and it reads `console.CursorLeft` and `console.CursorTop` after writing the prompt
  (`PSReadLine/ReadLine.cs` at tag `v2.4.5`,
  lines 1066 to 1111,
  reads at lines 1107 and 1108).
- `ClearScreen` writes the clear-screen sequence and calls `InvokePrompt(null, console.WindowTop)`
  (`PSReadLine/Movement.cs` lines 506 to 511),
  so it reaches the same cursor reads.
- `Insert(char)`,
  `Insert(string)`,
  `Delete`,
  `Replace` and `SetCursorPosition`
  (`PSReadLine/PublicAPI.cs` lines 72,
  93,
  116,
  129 and 210) change the input buffer or cursor and call `Render()` (`PublicAPI.cs` lines 86,
  108 and 164);
  `Render()` calls `ForceRender()` and `ReallyRender()`
  (`PSReadLine/Render.cs` lines 221 to 262 and 905),
  and `ReallyRender` calls `RecomputeInitialCoords`
  (`Render.cs` line 921),
  which reads `_console.CursorLeft` and `_console.CursorTop`
  (`Render.cs` lines 1218 and 1219) unless `_handlePotentialResizing` is false;
  that flag is cleared only by the private recent-render check
  (`Render.cs` lines 247 to 250).
  None of these is a public prompt-drawing call that avoids a cursor read and keeps the input buffer untouched.

Outcome:
no other public drawing path without a cursor read was found in the `PSReadLine 2.4.5` source;
this is a source reading,
not a run.

### Enter handler and prompt reading the writer results

These cases ran on `pwsh 7.7.1` with `PSReadLine 2.4.5`,
`tmux 3.4` and Ubuntu 24.04.5,
with the external writer in its own process group
and the prompt function reading the result files.

#### Enter while results are still coming and a one-second command

Done:
80 by 24 pane,
one reserved row,
single layout,
results `FIRST`,
`SECOND` and `THIRD` at 0.4,
0.9 and 1.4 s from the writer's `go`,
typed `1..5 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }` at 100 ms,
captured and listed the writer group at 650 ms,
pressed Enter at 750 ms,
listed and captured at 800,
1100,
1600 and 2300 ms.
The writer held a child `sleep 600` in its process group.

```text
# screen capture: enter-stops-writer before Enter, 80x24
before Enter, t+658:
 1|FIRST
 2|PS> 1..5 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
```

```text
# process listing: writer group before Enter, t+694
    PID    PPID    PGID COMMAND         COMMAND
     14      11      14 pwsh            /usr/bin/pwsh -NoLogo -NoProfile -File /work/writer/writer.ps1 /work/run/30-enter-stops-writer-results-coming/case
     66      14      14 sleep           /usr/bin/sleep 600
```

Enter log after Enter at 750 ms:

```text
# enter.log, case 30
1797804118300 22:01:58.301 enter-key
1797804118331 22:01:58.331 enter-ready stop-exit=0 pgid=14
```

```text
# process listing: writer group after Enter, t+808
    PID    PPID    PGID COMMAND         COMMAND
```

```text
# screen capture: enter-stops-writer during output, 80x24
during output, t+1105:
 1|FIRST
 2|PS> 1..5 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
 3|out-1
 4|out-2
during output, t+1606:
 1|FIRST
 2|PS> 1..5 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
 3|out-1
 4|out-2
 5|out-3
 6|out-4
after the command returned, t+2305:
 1|FIRST
 2|PS> 1..5 | ForEach-Object { "out-$_"; Start-Sleep -Milliseconds 250 }
 3|out-1
 4|out-2
 5|out-3
 6|out-4
 7|out-5
 8|FIRST
 9|PS>
```

```text
# process listing: writer group during and after command
t+1626:
    PID    PPID    PGID COMMAND         COMMAND
t+2319:
    PID    PPID    PGID COMMAND         COMMAND
```

Writer log:
`child-pid 66` 22:01:57.475,
`go seen` 22:01:57.626,
`result-write s1` 22:01:58.036 and `paint` 22:01:58.062 with `FIRST`;
no `s2` or `s3` write followed.

Outcome:
right.
The Enter handler logged `enter-key` at 58.301 and `enter-ready` at 58.331,
then `stop-exit=0`,
and the group listing held no row at t+808,
t+1626 or t+2319.
The command printed `out-1` through `out-5` with none of its output rows overwritten,
and the new prompt on rows 8 and 9 showed the last result `FIRST` and `PS>`.
The later results due at 58.526 and 59.026 never arrived because the writer had ended.

#### A command of several lines

Done:
80 by 24 pane,
one reserved row,
single layout,
results `FIRST`,
`SECOND` and `THIRD` at 0.3,
0.8 and 1.3 s,
typed `Write-Output "one` at 100 ms,
captured at 450 ms,
Enter at 550 ms,
listed at 600 ms,
captured at 750 ms,
typed `two"` at 850 ms,
captured at 1000 ms,
Enter at 1150 ms,
captured and listed at 1450 ms.

```text
# screen capture: enter-handler multiline-command, 80x24
before Enter, t+455:
 1|FIRST
 2|PS> Write-Output "one
```

```text
# process listing: writer group after first Enter, t+609
    PID    PPID    PGID COMMAND         COMMAND
```

```text
# screen capture: enter-handler multiline-command, 80x24
at continuation, t+757:
 1|FIRST
 2|PS> Write-Output "one
 3|>>
after typing two", t+1016:
 1|FIRST
 2|PS> Write-Output "one
 3|>> two"
after command returned, t+1456:
 1|FIRST
 2|PS> Write-Output "one
 3|>> two"
 4|one
 5|two
 6|FIRST
 7|PS>
```

Enter log:

```text
# enter.log, case 31
1797804129141 22:02:09.141 enter-key
1797804129159 22:02:09.159 enter-ready stop-exit=0 pgid=14
1797804129745 22:02:09.745 enter-key
1797804129755 22:02:09.755 enter-ready stop-exit=0 pgid=14
```

Writer log:
`result-write s1` 22:02:09.003 and `paint` 22:02:09.031 with `FIRST`;
no `s2` or `s3` write followed.

Outcome:
right for the command and process cleanup,
with the writer ended at the first Enter.
The key handler ran on the incomplete first line at 09.141 and ended the group at 09.159,
before `>>` appeared;
the continuation prompt and typed `two"` stayed on rows 3,
Enter ran the command and printed `one` and `two` on rows 4 and 5,
and the new prompt on rows 6 and 7 showed `FIRST` and `PS>`.
The writer group was empty at t+609 and t+1475.
Results due at 09.493 and 09.993 during the continuation never arrived because the writer had already ended at the first Enter.

#### Ctrl+C at the prompt

Done:
80 by 24 pane,
one reserved row,
single layout,
results `FIRST`,
`SECOND` and `THIRD` at 0.4,
1.1 and 1.7 s,
typed `abc` at 100 ms,
captured at 800 ms,
Ctrl+C at 950 ms,
captured at 1150 ms,
listed at 1150 ms,
captured at 1550 and 2250 ms,
listed at 2250 ms.

```text
# screen capture: enter-handler ctrl-c-at-prompt, 80x24
after s1, t+813:
 1|FIRST
 2|PS> abc
after Ctrl+C, t+1165:
 1|FIRST
 2|PS> abc^C
 3|FIRST
 4|PS>
after s2, t+1559:
 1|FIRST
 2|PS> abc^C
 3|FIRST | SECOND
 4|PS>
after s3, t+2267:
 1|FIRST
 2|PS> abc^C
 3|FIRST | SECOND | THIRD
 4|PS>
```

```text
# process listing: writer group after Ctrl+C and after s3
t+1191:
    PID    PPID    PGID COMMAND         COMMAND
     14      11      14 pwsh            /usr/bin/pwsh -NoLogo -NoProfile -File /work/writer/writer.ps1 /work/run/32-ctrl-c-at-prompt/case
     69      14      14 sleep           /usr/bin/sleep 600
t+2295:
    PID    PPID    PGID COMMAND         COMMAND
     14      11      14 pwsh            /usr/bin/pwsh -NoLogo -NoProfile -File /work/writer/writer.ps1 /work/run/32-ctrl-c-at-prompt/case
     69      14      14 sleep           /usr/bin/sleep 600
```

Writer log:
`result-write` and `paint` at 16.061/16.078 (`FIRST`),
16.749/16.751 (`FIRST | SECOND`),
17.361/17.391 (`FIRST | SECOND | THIRD`).
Enter log was empty.

Outcome:
right for keeping the writer painting after Ctrl+C.
Ctrl+C did not run the Enter handler and did not end the writer;
the group listing still held the writer and its `sleep 600` child after s3.
PSReadLine drew the old prompt block on rows 1 and 2 with `PS> abc^C`,
then a new prompt block on rows 3 and 4;
its prompt function read the writer's first result and drew `FIRST` on row 3 and `PS>` on row 4.
The writer then updated row 3 to `FIRST | SECOND` and `FIRST | SECOND | THIRD` with no key,
while the old `abc^C` block stayed in scrollback.

#### Clear screen after two of three results

Done:
80 by 24 pane,
one reserved row,
single layout,
results `FIRST`,
`SECOND` and `THIRD` at 0.3,
0.8 and 1.8 s,
captured at 600 and 1050 ms,
Ctrl+L at 1200 ms,
captured at 1350 and 2100 ms.

```text
# screen capture: enter-handler clear-screen-two-of-three, 80x24
after s1, t+612:
 1|FIRST
 2|PS>
after s2, t+1064:
 1|FIRST | SECOND
 2|PS>
after Ctrl+L, t+1359:
 1|FIRST | SECOND
 2|PS>
after s3, t+2109:
 1|FIRST | SECOND | THIRD
 2|PS>
```

Writer log:
`result-write` and `paint` at 58.546/58.562 (`FIRST`),
59.040/59.041 (`FIRST | SECOND`),
60.027/60.028 (`FIRST | SECOND | THIRD`).

Outcome:
right.
Ctrl+L ran after two results had arrived and before the third at 60.028.
PSReadLine's clear-screen path called the prompt function,
which read the writer's two result files and drew `FIRST | SECOND` on row 1 and `PS>` on row 2.
The third result then painted `FIRST | SECOND | THIRD` on row 1 with no key.

#### Three results with no key (control)

Done:
80 by 24 pane,
one reserved row,
single layout,
results `FIRST`,
`SECOND` and `THIRD` at 0.5,
1.0 and 1.5 s,
captured at 96,
859,
1356 and 2107 ms,
with no key sent.

```text
# screen capture: enter-handler three-results-no-key, 80x24
before first, t+96:
 2|PS>
after s1, t+859:
 1|FIRST
 2|PS>
after s2, t+1356:
 1|FIRST | SECOND
 2|PS>
after s3, t+2107:
 1|FIRST | SECOND | THIRD
 2|PS>
```

Outcome:
right.
The external writer route still painted all three results with no key pressed,
with `PS>` and the cursor staying on the prompt row.

## Answer

Yes,
PowerShell on Linux can show its prompt at once and repaint segments while the user types,
using a `prompt` function that reads each result
and the PSReadLine public method `[Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()`
with `Set-PSReadLineOption -ExtraPromptLineCount` set to the number of segment rows over the prompt row.
In the recorded runs on `pwsh 7.4.7` with `PSReadLine 2.3.6`:
the prompt appeared at once,
each arriving result called `prompt` again and painted its segment into the reserved row area
while the user typed,
typed text and cursor kept their place including a wrapped typed line and a `>>` continuation,
history search kept its status row,
completion listings stayed attached to the updated prompt,
Ctrl+L redrew the whole prompt with segment rows,
and whole-segment wrapping to a second reserved row moved the clock segment as a whole.

The current stable releases on 2026-12-20 were `pwsh 7.7.1` with `PSReadLine 2.4.5`,
and `PSReadLine 2.4.5` was also the newest stable `PSReadLine` release,
so both current requirements were met by that one run.
Its results against the older run:

- The short-prompt blocking experiment changed:
  `InvokePrompt()` from the timer action returned in 10 ms without a key,
  instead of waiting until the next key.
  The screen still showed the new prompt `first PS>`.
- A direct `[Console]::CursorLeft` read from the timer action still blocked until a key,
  and `PSReadLine 2.4.5`'s idle wait loop still blocked on `_console.CursorTop` reads
  before and after event processing;
  in the two-key experiment the queued second timer action did not run after one key `x`
  and ran right after the second key `y`.
- All six cases recorded as wrong or wrong and staying still produced the same wrong screens:
  command output was still overwritten and glued to the command line,
  resize after a repaint still blanked the pane on tmux 3.4 until a key,
  bottom-row wrapping still duplicated stale rows and scrolled,
  one reserved row for a three-row wrap still duplicated the first line and shifted the prompt,
  raw single layout still duplicated the first line and pushed `PS>` down,
  and a single segment wider than a row was still truncated with its tail lost.
- The control `Segments finishing at different times while typing` still showed the correct final prompt rows,
  typed text,
  cursor and command output,
  though the first segment painted at t+863 ms just after the `hel` key instead of before it,
  and each event action returned in 2 to 5 ms.
- When a wrapped prompt invalidated the cursor cache,
  `InvokePrompt` still blocked inside itself until a key:
  the bottom-row case's second and third actions had `after-invoke` right after the Right key and the typed `ok`.

On the deciding requirement,
a route was found that paints every late result while nothing is typed:
the external direct writer process on `pwsh 7.7.1` with `PSReadLine 2.4.5`.
Its three results due at 0.5,
1.0 and 1.5 s painted `FIRST`,
then `FIRST | SECOND`,
then `FIRST | SECOND | THIRD` on the reserved row with no key pressed,
while `PS>` and the cursor stayed on the prompt row.
The same writer kept typing,
the completion listing,
history search and clear screen right.
Without an Enter handler it broke a result arriving while a command printed output;
the fourth pass's Enter handler ended the writer's process group before `AcceptLine()`
and kept `out-1` through `out-5` intact.
It still broke a wrapped typed line,
a command of several lines while it was being typed,
a resize to 30 columns and the bottom row:
its row anchor moves up from the cursor row,
so a cursor on a wrapped continuation or a `>>` continuation moves onto the prompt or command row,
and raw wrapped rows overwrite the prompt row.
No route was found that both paints every idle result and keeps all those cases right.

The event-action direct writer did not meet the deciding case:
only the first result painted while idle through 3.2 s;
the second and third timer actions ran only after two keys,
because the idle loop's `_console.CursorTop` reads still wait after the write invalidates the cursor cache.
The `PSReadLine 2.4.5` source offered no other public drawing method that draws the prompt without reading the cursor;
that is a source reading,
not a run.

As a reading for Windows and not a result:
[the Windows PowerShell record][windows-repaint] shows `InvokePrompt()` returning in 4 to 12 ms with no key
and the second idle result painting without a key,
so Windows may meet the idle requirement with its `InvokePrompt` route already.
Whether the external writer's `ESC 7` and `ESC 8` bytes and raw row writes behave the same in ConPTY or a Windows console,
and whether a Windows event-action writer would need keys,
were not run.

The fourth pass showed on `pwsh 7.7.1` with `PSReadLine 2.4.5` and the external writer:

- A PSReadLine Enter key handler ended the writer and its `sleep 600` child before `AcceptLine()`.
  In the Enter-while-results-come case,
  `enter-key` was logged at 58.301 and `enter-ready` at 58.331 with `stop-exit=0`;
  the process listing held the writer and child before Enter and no row after Enter,
  during output or after the command.
  The one-second command's `out-1` through `out-5` rows were untouched,
  the writer logged only `s1` and never `s2` or `s3`,
  and the new prompt showed `FIRST` and `PS>`.
- The prompt function reading the writer's result files showed the latest values when PSReadLine redrew by itself:
  after Ctrl+L with two of three results,
  it drew `FIRST | SECOND` and `PS>`,
  and the third result painted `FIRST | SECOND | THIRD` with no key.
- Ctrl+C at the prompt did not run the Enter handler and did not end the writer:
  the writer and its child stayed in the process listing,
  PSReadLine drew a new prompt block on the rows under `PS> abc^C`,
  and the writer updated that block to `FIRST | SECOND | THIRD`.
- A command of several lines showed the cost of the key handler ending the writer at Enter:
  the handler ran on the incomplete first line and ended the writer before `>>` appeared,
  so results due during the continuation never arrived;
  the continuation prompt,
  typed `two"`,
  the command's output and the new prompt were intact.
- The three-results-no-key control still painted all three with no key.

What breaks it:

- Event actions do run while PSReadLine waits for a key,
  through PSReadLine's 300 ms idle wait loop in both releases.
  On `pwsh 7.4.7` with `PSReadLine 2.3.6`,
  after an event action painted with `InvokePrompt()`,
  `Render()` ended by reading `[Console]::CursorLeft` and `[Console]::CursorTop`;
  on Linux that cursor report blocked on the standard input reader lock held by PSReadLine's waiting `ReadKey` thread until the next key.
  On `pwsh 7.7.1` with `PSReadLine 2.4.5`,
  the end of `Render()` no longer reads the cursor (`Render.cs` line 1113),
  so a short plain prompt returned without a key;
  the block moved to the idle loop's `_console.CursorTop` reads (`ReadLine.cs` lines 263 and 283) and to `InvokePrompt`'s own `CursorLeft`/`CursorTop` reads after writing the prompt (`ReadLine.cs` lines 1107 and 1108) when the prompt write invalidates the cursor cache.
  So while the user is idle,
  the first arriving result paints immediately and later results wait for keys;
  on `7.4.7` one key released the queued actions together,
  while on `7.7.1` the two-key experiment needed two keys for the next queued action.
  When the user keeps typing,
  keys release each repaint in both releases.
- A timer action started at the next 300 ms poll,
  so displayed arrival lagged the scheduled due time by up to about 0.7 s in the older runs,
  and could lag longer behind a blocked action or after Ctrl+L;
  on `7.7.1` a due action waited with idle event processing for keys,
  and case 12's second segment due at 0.9 s started at 2.491 s.
- An event action that runs while a command prints output calls `InvokePrompt()` with the prompt row in the wrong place,
  overwriting output lines and gluing output to the command line;
  this was the same on `7.7.1`.
- `InvokePrompt()` clears and redraws only `ExtraPromptLineCount + 1` rows from `_initialY - ExtraPromptLineCount`.
  Any wrapped row beyond the reserved count duplicates lines and shifts rows on a later repaint.
  Whole-segment wrapping works when the configured reserved rows cover the layout rows;
  a single segment wider than a row cannot move whole to any row,
  and truncating it loses text.
  These failures were the same on `7.7.1`.
- At the bottom row,
  overlong rows wrap and scroll,
  leaving stale duplicated segment rows while `PS>` stays usable on the bottom row;
  the same on `7.7.1`.
- After an `InvokePrompt` repaint,
  resizing the tmux pane blanked the screen until the next key on both tmux 3.3a and tmux 3.4;
  a plain PowerShell prompt and a multiline prompt without a repaint kept their content through the same resize on both.
- Segment state persisted across prompts,
  so old values appeared as placeholders,
  and a late result painted on a later prompt.
  The fourth pass stopped the external writer's process group in an Enter key handler;
  it did not clear result files at Enter or start new segment timers for later prompts.
  The handler ends the writer at the first Enter of a command of several lines,
  before the command runs,
  so results due during that continuation are cancelled.
  Ctrl+C at the prompt does not end the writer and leaves the old prompt block visible in scrollback.

All wrong prompt displays in the cases either stayed wrong by design
(raw overflow,
truncation,
bottom-row wrapping,
one reserved row for a wrapped layout) or mended at a fresh prompt while the damaged rows stayed in scrollback.
The command-output case damaged output permanently when the writer ran past Enter;
the fourth pass's Enter handler kept that command's output rows intact.
The current release reproduced all of those wrong screens in the cases run again;
the change from `PSReadLine 2.3.6` to `2.4.5` moved which cursor read blocks,
not the visible failures.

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
- In bash,
  the worker ends when `PS0` expands as a command is about to run,
  so a command of several lines keeps the worker while it is typed.
  In the PowerShell on Linux prototype,
  Enter itself is the trigger:
  an incomplete first line ended the writer before `>>` appeared,
  so results due during the continuation were cancelled,
  while the continuation,
  typed text and command still worked.
- PowerShell ties the `InvokePrompt` repaint to the event loop and the standard input reader lock,
  adding the key-dependent blocking and the 300 ms idle quantization that bash's separate writer did not have.
  On `pwsh 7.7.1` with `PSReadLine 2.4.5` the six cases run again showed the same wrong screens as on `pwsh 7.4.7`;
  the release changed which cursor read blocks,
  not the visible failures.
- The external direct writer route on `pwsh 7.7.1` met the no-key idle case that `InvokePrompt` alone missed,
  and repeated the bash writer's class of failures:
  it lost `out-1` to a late result during command output,
  overwrote the command row on a `>>` continuation and the prompt row on a wrapped line,
  and duplicated or truncated overlong rows at 30 columns and the bottom row.
  Its Enter key handler did end the writer group before `AcceptLine()` and kept a printing command's output intact.

## What rests on Linux and would have to be shown again on Windows

These parts of the result are from Linux and would need their own Windows run:

- The terminal protocol:
  tmux 3.3a screen capture on the older run and tmux 3.4 on the current run,
  their handling of cursor position reports and reflow,
  and the fact that the resize blanking appeared after `InvokePrompt` on both.
  OdyTTY was not probed even on Linux.
- How a process is started and ended:
  the prototype ran one `pwsh` process per container with `podman run`,
  a throwaway `HOME`,
  `tmux` panes,
  and an external writer process in its own process group.
- The Enter handler's process-group stop:
  `setsid`,
  negative-PID `TERM` and `KILL`,
  `/bin/bash` `kill` and `ps` from `procps` are Linux and POSIX tools,
  and the pane's parent bash reaped the writer so the process listing held no row.
  Windows would need its own process-tree stop;
  the Windows record used `Stop-Process` on a child it had started with `Start-Process`,
  a reading and not this run.
- The .NET cursor-position read and the standard input reader lock that make a cursor read block until a key:
  `TryGetCursorPosition` and `SyncTextReader` are Unix implementations.
  Both releases showed the block on Linux,
  and `PSReadLine 2.4.5`'s `InvokePrompt` and idle loop still read `console.CursorLeft` and `console.CursorTop`.
  The Windows console has its own cursor API and input path,
  so whether those reads block there,
  and whether they block differently,
  was not measured.
  The Windows record showed `InvokePrompt()` returning without a key;
  an event-action direct writer was not run on Windows.
- The external direct writer route:
  its `ESC 7` and `ESC 8` save and restore,
  `\r`,
  `ESC [K` and `ESC [1B` sequences,
  and raw row writes were run only through tmux 3.4 on Linux.
  Whether the same bytes and writer anchoring work through a Windows ConPTY or console,
  and how they interact with its cursor save and restore,
  were not run;
  the Windows record measured only its `InvokePrompt` route.
- Signals and terminal-size changes:
  the SIGWINCH behavior behind the resize case and the container's process start and stop are Linux behavior.
- The shell startup path:
  `$HOME/.config/powershell/Microsoft.PowerShell_profile.ps1`,
  `TERM=screen-256color`,
  `/opt/microsoft/powershell/7-lts` on the older run and `/opt/microsoft/powershell/7` on the current run are Linux paths and settings.

[planning]: ../bash-prompt-to-replace-starship.md
[bash-repaint]: repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md
[windows-repaint]: repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md
