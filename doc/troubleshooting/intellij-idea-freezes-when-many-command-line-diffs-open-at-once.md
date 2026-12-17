# IntelliJ IDEA 2026.3 (`IU-263.8311.19`): opening 14 diffs from the command line in a row freezes the interface

## Symptom

On 2026-12-17 a Claude Code session ran `idea diff <before> <after>` for 14 pairs of small Markdown files,
about 1.7 seconds apart,
against an IDEA that had been running for 33 hours.
The user reported the whole machine slow and asked for IDEA to be closed,
then reported it "much faster" once it was.
Each `idea diff` command also stayed running while its diff was open,
as a launcher script and a child process:
28 processes for 14 diffs.

## Evidence

`idea.log` of that run,
counted by minute from 00:00 to 01:36.
No minute before 01:29 has a line about waiting for the interface thread.

- 01:29,
   when the diffs opened:
   658 such lines,
   the longest wait 22713 ms,
   and `PerformanceWatcherImpl - UI was frozen for 5694ms`.
- 01:30:
   117 lines,
   the longest 3257 ms.
- 01:32:
   191 lines,
   the longest 26066 ms.

The lines name the toolbar of each diff window:

```text
WARN - #c.i.o.a.i.ActionUpdater - 3257 ms total to grab EDT 10 times to expand
DefaultActionGroup#expandGroup@DiffToolbar (DefaultActionGroup). Use `ActionUpdateThread.BGT`.
```

`ps` did not show it:
its CPU column averages over the life of the process,
so it read 2% for IDEA.
Read `idea.log` before saying IDEA is idle.

## Root cause

The log ties the stalls to the toolbars of the diff windows.
IDEA's source was not read,
so why they hold the interface thread that long is not known,
and neither is how IDEA slowed the rest of the machine.

## Workarounds

- Open one diff at a time,
   and the next when the user is done with it.
   It costs a step per pair.
- Put many small pairs in one file for a viewer that shows a single diff.
   The pairs then share one scroll position.

Neither was tried in IDEA after the freeze,
because the user had it closed and chose to use another viewer.

## What does not work

Opening every pair at once.

## Upstream filing decision

Not filed and no draft kept:
the freeze was seen once,
on a machine that was also running builds and a virtual machine,
and the source was not traced.
Whoever files it would first reproduce it on an otherwise idle IDEA.
