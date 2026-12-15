# Claude Code reaps idle background shells on memory-pressure stalls

## Symptom

A background Bash task that only waits
(`while kill -0 <pid>; do sleep 30; done; ...`) is stopped with "stopped because the system is running low on memory",
while `free` reports 20 GB or more available.
Seen four times on 2026-09-17 (02:15 to 03:33 UTC) on the 64 GB machine running the translation-repair passes,
each time within minutes of arming the waiter.

## Root cause

Claude Code 2.1.274 runs on Bun,
which installs a memory-pressure watcher backed by a PSI trigger on `/proc/pressure/memory`
(the bundle names `memoryPressurePsiTrigger` and `memoryPressureWatcherHasOsBackend`).
The harness listens for the runtime's `memoryPressure` event and,
when the session has been idle for 10 minutes (`uds=600000` in the bundle),
reaps running local shell tasks under the telemetry name `task_local_shell_pressure_reap`.
The kernel side was real but small:
the 16 GiB zram swap was full (15.4 GiB stored in 5.7 GiB),
so every further reclaim went to the 48 GiB disk swap file,
and `/proc/pressure/memory` showed short stalls
(`some avg10` up to about 2 percent) during those bursts.
The watcher treats any stall as critical.

## Verification

Version under test:
Claude Code 2.1.274,
whose bundle names `memoryPressurePsiTrigger`,
`memoryPressureWatcherHasOsBackend`,
`task_local_shell_pressure_reap`,
and `uds=600000`.

Harness:
live observation of the four waiters plus string extraction from the bundle.
No isolated reproduction harness and no controlled rerun of a waiter were recorded.

The failing catalog is the four background Bash waiters
(`while kill -0 <pid>; do sleep 30; done; ...`) stopped on 2026-09-17 between 02:15 and 03:33 UTC
while `free` reported 20 GB or more available.
The kernel state at those times was the 16 GiB zram swap full (15.4 GiB stored in 5.7 GiB),
the 48 GiB disk swap file in use,
and `/proc/pressure/memory` `some avg10` up to about 2 percent.

The working state is the resized zram device at 2026-09-17 03:48 UTC:
`swapon --show` lists `/dev/zram0` at 31.2 GiB with priority 100 above the disk file at priority 10.
No controlled rerun recorded whether a waiter still reaps after the environment switch or the zram widening.

## Verified workarounds

Start Claude Code with the switch named in the bundle's help text in its environment:

```sh
CLAUDE_CODE_DISABLE_BG_SHELL_PRESSURE_REAP=1
```

The bundle's own help text says setting it from a shell command inside the session has no effect,
so it needs a restart.
Until then a `CronCreate` job every 25 minutes is the wake that survives,
since cron jobs are not shell tasks.

Tradeoff:
the switch disables the reaper for every background shell in the session,
including its protection against a genuinely low-memory state,
and its name and startup-only scope come from the bundle's help text rather than published documentation.

Reducing the stalls themselves:
the zram was widened from `min(ram / 2, 16384)` to `min(ram / 2, 32768)` in `/etc/systemd/zram-generator.conf`
(zram-generator 1.2.1 on Fedora 44),
so at the measured 2.7 to 1 ratio 32 GiB of pages live in about 12 GiB of RAM instead of on disk.

Tradeoff:
the wider zram holds compressed pages in RAM that applications would otherwise have available,
and the swap file keeps priority 10 for pages that exceed it.

## What does not work

- Reading `free` available memory as proof that memory pressure is absent:
  the reap fired while `free` reported 20 GB or more available.
- Setting `CLAUDE_CODE_DISABLE_BG_SHELL_PRESSURE_REAP=1` inside a running session:
  the bundle's help text says it has no effect until a restart.
- Relying on the 16 GiB zram configuration to keep reclaim off disk:
  zram was full and the disk swap file absorbed further reclaim during the stalls.

## Upstream filing decision

`.out-of-scope/claude-code-upstream-bugs.md` exempts Claude Code defects from upstream issue filing,
and this record has no established upstream defect to file anyway.

Walking the six constraints:

1.  Is it really upstream's fault?
    Not established.
    The watcher reacts to real PSI memory stalls;
    whether the threshold or the idle reap is a defect is undocumented.
2.  Can upstream fix it?
    Possibly,
    by documenting the reap or changing the threshold;
    the bundle already exposes the environment switch.
3.  Are they supporting this use case?
    Unknown;
    background Bash waiters are ordinary,
    and no published support statement was found.
4.  Would the repo welcome our contribution?
    Not evaluated;
    the `.out-of-scope` exemption forbids filing.
5.  Will they likely fix it?
    Not evaluated;
    the exemption records upstream as unresponsive to reports.
6.  Have we prototyped a minimal upstream fix?
    No;
    no upstream patch was attempted.

Decision:
no upstream report.

## Resizing a live zram device

The setup unit's `ExecStop` resets the device,
so `systemctl restart systemd-zram-setup@zram0.service` after `swapoff /dev/zram0` recreates it at the new size.
Two traps met on the way:

- Starting `dev-zram0.swap` afterwards re-runs the setup on the already initialised device,
  which fails with `Failed to configure compression algorithm into /sys/block/zram0/comp_algorithm`
  and `Device or resource busy`.
  The restart of the setup unit alone is enough;
  the swap unit comes up as its dependent.
- `zramctl --reset /dev/zram0` on this kernel (7.2.0) removes the device node entirely,
  after which the setup unit fails on its `dev-zram0.device` dependency.
  Recreate it with `cat /sys/class/zram-control/hot_add` (as root),
  then `systemctl reset-failed` both units and `systemctl start dev-zram0.swap`.

Verified 2026-09-17 03:48 UTC:
`swapon --show` lists `/dev/zram0` at 31.2 GiB with priority 100 above the disk file at priority 10.

## Not reviewed

The reap logic and its threshold were read out of the Claude Code bundle's minified strings,
not from published documentation;
the env switch's name and its startup-only scope come from the bundle's own help text.
