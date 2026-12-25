# Claude CPU cap and degradation watch

This runbook records how Claude sessions on the 16 core,
32 thread host are limited and watched,
and how to tone the limit down or up.
The user decided on 2026-10-13:
the whole account may use all 32 threads,
and Claude tool commands (including gate jobs run through `gate-slot.ts`) share one cap,
currently 30 threads (lowered to 28 by the tone-down rule,
then raised back by the user).

## What enforces the limits

Whole account:
`AllowedCPUs=0-31` on `user.slice` and `user-1000.slice`,
persisted by `systemctl set-property` into `/etc/systemd/system.control`.
Before 2026-10-13 a drop-in from 2026-02-22 held `0-15`,
which left the SMT siblings (threads 16 to 31) idle.

Claude tool commands:
the `claude-code-bash` cgroup under `/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/`.
Claude Code creates it anew in each boot (it exists because `CLAUDE_CODE_TOOL_MEMORY_LIMIT` is set)
and has no CPU limit setting,
so a user service re-applies `cpu.max` to it.

The service is `claude-cpu-watch.service` (enabled,
linger on);
its unit file in `~/.config/systemd/user/` is a regular copy of
`package/claude-cpu-cap/daemon/systemd/claude-cpu-watch.service`,
which runs the installed bundle at `~/.local/share/claude-cpu-cap/daemon/current/cpu-watch.mjs`
with `node`,
which systemd resolves by name in its fixed search path.
The package README (`package/claude-cpu-cap/daemon/README.md`,
"Installed copy" and "Install") has the install commands and the checks.
It reads the thread count from `~/.config/claude-cpu-cap/threads` every 2 seconds
and writes `<threads * 100000> 100000` into the cgroup's `cpu.max` when the value differs.

## Disk I/O weight

The same service writes `default 10` into the cgroup's `io.bfq.weight` and `io.weight` (the kernel default is 100 in
both) whenever either differs.
The weight is a share against sibling cgroups,
so it costs nothing on an idle disk and only matters while the NVMe is contended.
`io.bfq.weight` is the file the BFQ scheduler reads,
and `/etc/udev/rules.d/61-nvme-bfq.rules` sets BFQ on `nvme0n1`;
`io.weight` is read only by the iocost controller,
which is not configured here,
so before 2026-11-01 (when the service wrote `io.weight` alone) the weight had no effect on the NVMe.
Under `kyber` (the scheduler of `sda`) both files are accepted but ignored.
The package README (`package/claude-cpu-cap/daemon/README.md`,
"IO weight") has the kernel sources,
the ranges
and the log lines (`IO-WEIGHT-APPLIED`,
`IO-WEIGHT-CLAMPED`,
`IO-WEIGHT-UNAVAILABLE`,
`IO-WEIGHT-FAILED`).
To check the live cgroup,
read both files;
each starts with `default 10` once the service has run:

```bash
# claude-code-bash cgroup of user 1000.
cd /sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash && cat io.bfq.weight io.weight
```
Terminal scopes get the same weight from
`~/.config/systemd/user/app-ghostty-surface-transient-.scope.d/10-io-weight.conf` (`IOWeight=10`),
which covers other agent harnesses,
builds and commits run from a terminal.
Since the interim OdyTTY switch on 2026-11-02,
the host also has `app-odytty@.service.d/10-io-weight.conf` and `app-odytty-.scope.d/10-io-weight.conf`
under `~/.config/systemd/user/`.
The former sets `IOWeight=10` in `[Service]` for desktop-entry launches;
the latter sets it in `[Scope]` for AppImage scope launches.
Disposable service and scope launches inherited `10`,
and the running OdyTTY service's `io.weight` and `io.bfq.weight` both read `default 10` after the live update.
The Ghostty drop-in remains available for explicit Ghostty launches.

### Installed terminal coverage at 2026-11-03T01:00:12-05:00

The user requested the existing Ghostty `IOWeight=10` policy for all terminals.
The host's installed `TerminalEmulator` desktop entries now have persistent drop-ins under `~/.config/systemd/user/`:

- Ghostty:
  `com.mitchellh.ghostty`.
- OdyTTY:
  `odytty`.
- Konsole:
  `org.kde.konsole`.
- Kitty:
  `kitty` and its URL launcher `kitty-open`.
- Rio:
  `rio`.
- Contour:
  `org.contourterminal.Contour`.
- Monochromatic Terminal:
  `monochromatic.terminal`.
- The Konsole-based VSCodium launcher:
  `vscodium-pod-shell`.

For each desktop ID after `systemd-escape`,
`app-<id>@.service.d/10-io-weight.conf` and `app-<id>-.service.d/10-io-weight.conf` set `IOWeight=10` in `[Service]`;
`app-<id>-.scope.d/10-io-weight.conf` sets it in `[Scope]`.
The existing Ghostty surface-scope drop-in remains in place.
The change added 25 files,
retained the existing OdyTTY files,
and reloaded the user manager without restarting terminals.
Only OdyTTY was running during the process inventory;
its unit property and both kernel weight files already reported `10`.

Verification used disposable units in `app.slice` with systemd `262.1-1.fc45`.
Before installation,
Rio template-service,
dash-service,
and scope fixtures each reported `default 100` in both weight files.
After installation,
all 28 fixtures across the desktop entries and Ghostty's surface prefix reported `default 10`.
The fixture commands did not explicitly pass `IOWeight`,
so these checks exercised drop-in inheritance.
Scope processes moved by the existing network-exemption service retained both weights at `10`.
No fixture units remained after verification.
The discarded initial fixture omitted `--slice=app.slice` and read an unavailable `io.weight` file
in its automatically created template slice;
the corrected fixture matched the desktop launch layout.
This verifies configuration,
not a disk-performance improvement or each emulator's graphical startup.

Coverage follows the installed desktop IDs.
Future installations with different IDs need corresponding drop-ins.
Direct process launches inherit their parent's cgroup unless a launcher creates another unit;
these drop-ins do not match arbitrary executable names or separately created job units.
The host files remain local configuration,
like the original Ghostty policy.
The installation manifest and disposable probe scripts are in `${HOME}/temp/agent/terminal-io-weight*`.

### Policy evidence and reversal

Evidence and measurements:
`doc/planning/agent-search-io-throttle.md`.
To undo:
delete the applicable terminal drop-ins and run `systemctl --user daemon-reload`,
and set `DEFAULT_IO_WEIGHT` in `package/claude-cpu-cap/daemon/src/constants.ts` to 100.

## Tone the cap down or up

Write the new thread count to the file;
the service applies it within seconds:

```bash
# ~/.config/claude-cpu-cap/threads holds one integer from 1 to 32.
echo 28 > ~/.config/claude-cpu-cap/threads
```

Tone down 2 threads at a time while the user explores the CPU,
as they asked.
`nproc` inside a new shell reports the cap.

## What the watch reports

The service logs a line only for an event,
never for routine samples.
Every line goes through the tagged logger,
so it starts with `[level] [timestamp] [tag]` before the event name;
alerts are `warn`,
recoveries and starts are `info`.
Read them with `journalctl --user --unit=claude-cpu-watch --follow --lines=0 --output=cat`.

- `ALERT <metric>=<value>`:
  the metric stayed at or above its limit for 3 samples (6 seconds).
- `CLEAR <metric>`:
  it stayed below for 5 samples.
- `ALERT session <pid> <metric>=<value> (limit <n>), ...`:
  one Claude Code session's descendants passed a limit in number,
  in summed resident memory or in the age of a hook run.
  The same line names the descendant count,
  the summed resident memory,
  how many descendants are outside the `claude-code-bash` cgroup (which is where the memory limit over tool commands sits)
  and the hook runs:
  the oldest run judged with the program it is,
  or,
  when no run was judged,
  which of three states left it unjudged.
  Those three read `no hook run open` (every direct child was judged and none met the test),
  `no hook run told: this host has no claude-code-bash cgroup, so a hook run cannot be told from a tool command`,
  and `no hook run told: the cgroup line of <n> children could not be read`
  (a child in a session of its own,
  the way Claude Code starts a command hook,
  whose `cgroup` file could not be read,
  which happens to a process that ended while the pass read the table).
  A hook run is told by the shape of its `stat` line and by its cgroup,
  never by its age and never by its command line:
  the package README's "What a hook run is,
  and what a pass does when it cannot tell" says which fields.
  The clause's value is 0 when no run was judged,
  so a limit of 0 fires on such a session too,
  and the words after the clause say which state that 0 is;
  the line is enough to act on.
- `ALERT memory-taken-percent=<value> (limit 85)`:
  the host's memory is short,
  with the room left,
  `MemAvailable` and the ZFS ARC above its `c_min` in the same line.
- `CLEAR session <pid> ended while alerting`:
  the session ended with an alert standing;
  its streaks are dropped and a restarted session is a new episode.
- `SESSION-WATCH-CANNOT-TELL`:
  this host has no `claude-code-bash` cgroup,
  so no hook run is judged by its age;
  said once,
  not every pass.
- `SESSION-WATCH-FAILED`:
  a pass could not read the process table or `/proc/meminfo`.
  The cap,
  the IO weight,
  the other alerts and the sample row of that pass still happen.
- `NOTIFICATION-NOT-SENT`:
  the alert lines are in the journal but the desktop did not take the notification,
  with what the executable reported.
- `CAP-APPLIED`:
  the quota was rewritten (the cgroup is new,
  or the file changed).
- `WATCHER-STOPPED` or a systemd stop line:
  nothing is watching until the unit restarts.
- `HOOK-RUN-WOULD-END session <pid> run <pid> (<program>) made no progress for 2 intervals of 2000 ms; would send SIGTERM to <n> process(es): ...`:
  the watcher is in the `report` mode and names a run it would end,
  and a deciding run past its own bound says `a call would go through unjudged by it`;
  because nothing of the run or of its descendants moved across two of the watcher's own intervals;
  the line names the session,
  the process and why,
  and every member the signal would go to,
  and nothing is signalled.
- `HOOK-RUN-WOULD-KILL` in the same shape,
  still at `info`:
  the pass after the end signal names the signal that cannot be refused
  and the members that were still the same process,
  and signals nothing.
- `HOOK-RUN-ENDED` in that shape,
  at `warn` instead of `info`:
  the pass that judged the run ended it with the end signal,
  and a deciding run that stood past its own bound adds
  `the run stood past its own <deadline> ms bound, so a call went through unjudged by it`,
  and a signal the kernel refused is named in the same line as refused with the kernel's own reason.
- `HOOK-RUN-KILLED` in the same shape,
  at `warn`:
  the pass after the end signal sent the signal that cannot be refused to each member that was still the same process,
  so a program the hook started and left behind is killed after the run's own process has gone.
- `HOOK-RUN-CANNOT-TELL session <pid> run <pid> (<program>): <reason>; its progress cannot be told, so it is not ended`:
  a run one of whose processes could not be read is never judged and never ended,
  and the line names the file that refused.
- `PANTSD-IDLE-STOPPED pid=<pid> checkout=<path> idle_ms=<ms>`:
  a Pants daemon had no child process,
  no connected client socket and no unreadable socket state for ten minutes,
  and the pass sent it `SIGTERM`;
  `checkout` is the daemon's working directory,
  or `unknown` when that link could not be read.
- `PANTSD-IDLE-SIGNAL-REFUSED pid=<pid> checkout=<path>: <reason>`:
  the kernel refused that signal,
  with its own reason;
  a daemon that already ended logs nothing.
  The package README's "Idle Pants daemons" section gives the test and the ten-minute bound.

### Telling the owner on the desktop

Each episode of a session or host-memory alert is one desktop notification,
not one per pass:
it goes out when a kind newly passes its limit,
its body is every line that newly alerted in that pass,
and nothing more is sent while the alert stands.
A clear and then a new alert is a new episode and sends one more.
The notification is one `notify-send --app-name=Claude Code watch` with one attempt,
killed at 6 seconds,
started and never awaited,
the way `package/pi-shared/subagent-driver` tells the desktop about a tool call that stayed open too long.
On a machine with no desktop session the executable fails,
the pass is not delayed,
and `NOTIFICATION-NOT-SENT` says why;
everything else in the journal stands.

A notification about sessions alone goes to the history only.
Plasma needs two things for that on each machine,
set once:

```sh
# from the repository root: the channel's file, its pop-up switched off, and the word to a running Plasma to read that
install -D --mode=644 --target-directory="${HOME}/.local/share/knotifications6" \
  package/claude-cpu-cap/daemon/notification-channel/monochromatic-claude-code-over-limits.notifyrc
kwriteconfig6 --file plasmanotifyrc --group Services \
  --group monochromatic-claude-code-over-limits --key ShowPopups --type bool false
gdbus emit --session --object-path /plasmanotifyrc --signal org.kde.kconfig.notify.ConfigChanged \
  "@a{saay} {'Services\u001dmonochromatic-claude-code-over-limits': [b'ShowPopups']}"
```

To see them on the screen again,
switch the pop-up on for `Claude Code over limits` in System Settings under notifications,
and do not run the last two commands again.

`kwriteconfig6 --notify` would do the last two in one,
and lost its signal in 16 of 120 tries
([why](../troubleshooting/kwriteconfig6-notify-sometimes-loses-its-change-signal.md)).

The unit is not restarted by a change to the package.
After a merge that changes the watcher,
install the built copy and restart the unit once:

```bash
pants --no-pantsd export-codegen //package/claude-cpu-cap/daemon:install
systemctl --user restart claude-cpu-watch.service
```
The install task checks that the new copy starts before switching `current`;
a failed check leaves the old copy running and prints why.

To plant the positive control once,
stop the unit and start one pass with a limit of 0,
so every session and the host's memory fire:

```bash
systemctl --user stop claude-cpu-watch.service
CPU_WATCH_LIMIT_SESSION_HOOK_RUN_AGE_S=0 CPU_WATCH_LIMIT_MEMORY_TAKEN_PERCENT=0 \
  node package/claude-cpu-cap/daemon/src/cpu-watch.ts
# Ctrl-C after the first ALERT lines; then start the unit again.
systemctl --user start claude-cpu-watch.service
```

Limits:
CPU pressure `some avg10` 40,
memory pressure `some avg10` 10,
`session-processes` 600 descendants of one session,
`session-resident-mib` 8192 MiB summed over one session's descendants,
`session-hook-run-age-s` 30 seconds for the oldest hook run of one session,
`memory-taken-percent` 85 percent of the host's memory not available,
each overridable by a `CPU_WATCH_LIMIT_*` variable
(`src/paths.ts` holds each value beside the measurement or the record that set it);
an override that is not a finite number is rejected at start with the variable and its value named,
and any of them at 0 is the positive control that makes it fire,

a thermal throttle shortfall of 300 MHz (the user chose a throttling alert on 2026-10-13,
then asked for a better value:
Tctl at or above 95 degrees Celsius AND the average clock at least 300 MHz below the boost-off clock of 4490 MHz;
Zen 4 sits at 95 degrees by design,
and 125 samples at 95 degrees showed a shortfall of at most 255 MHz),
scheduler lag 250 ms.
IO pressure is not watched on purpose:
the user's drives are slow,
and the user decided on 2026-10-13
that IO pressure is non-actionable.

## Sample log for judging temperatures

Every 10 seconds the service appends one CSV line to
`~/.local/share/claude-cpu-cap/samples/<local date>.csv` and keeps 14 days.
The columns are UTC time,
Tctl,
Tccd1,
Tccd2,
package watts,
average clock,
CPU pressure,
one-minute load and the cap,
then seven columns that held the Corsair fan RPMs and the Corsair temperature reading (`fan1_rpm` to
`corsair_probe_c`).
Those seven are empty in rows from 2026-10-18 on:
the user moved every fan from the Corsair controller to motherboard headers,
and the watcher no longer reads CoolerControl or its access token.
In rows from 2026-10-13 to 2026-10-17 the last of them is the controller's temperature probe,
which the user attached to the top of the air cooler (CoolerControl labels it `temp1`),
so it was expected to follow the air leaving the heatsink.
In the first 33 minutes of data it stayed between 25.5 and 26.2 degrees from 42 to 149 W,
so it behaves like a room-temperature reading;
the cause is not found (see the handover).
The remaining columns judge how well the CPU hands heat to the cooler:
package watts split between the first chiplet (cores 0 to 7) and the second (cores 8 to 15),
the six motherboard readings of the `gigabyte_wmi` driver,
the ACPI zone,
the NVMe temperature,
a `burst` flag,
and,
from 20:55 EDT on 2026-10-13,
the discrete graphics card and the integrated graphics (temperature and watts each;
older rows of that day lack these four columns).
From 2026-10-18 the last eleven columns hold the motherboard's `nct6687` readings:
the eight fan speeds (`cpu_fan_rpm`,
`pump_fan_rpm`,
`sys_fan1_rpm` to `sys_fan6_rpm`,
named after the chip's labels;
a header with no fan plugged in reads 0) and the System,
VRM MOS and PCH temperatures
(`mb_system_c`,
`mb_vrm_c`,
`mb_pch_c`).
They come last in the header,
so every older row keeps its column positions.
No source names what the six motherboard readings measure on the B650 GAMING X AX (the driver reads six numbered
firmware channels),
so they are logged raw;
the third one (`board3_c`) follows the CPU temperature,
the fifth moves by about 3 degrees with load,
and the rest stay within 2 degrees.
The ACPI zone is constant at 16.8 degrees.
The six motherboard readings are empty from 2026-10-18,
because the new MSI board has no `gigabyte_wmi` driver.
The core split assumes the first eight cores form the first chiplet;
251 of 253 clear rows agree with it
(the chiplet drawing more watts is the one with the hotter CCD).
While package power steps by more than 25 watts between two 2-second passes,
the service logs every pass for 90 seconds
(`burst` is 1),
because the first seconds after a load step show the die-to-heatsink path best.
Alert lines carry package watts and the average clock,
but not fan speed;
read fan speeds from the sample rows.

Read the settled temperature per power bucket with
`node package/claude-cpu-cap/daemon/src/summarize-samples.ts <days>`.
A sample counts as settled when the previous 2 minutes stayed in the same 20 watt bucket,
so alert-time spikes do not hide the steady state.
No stress test is run for this;
it only records what the machine does under real work (user decision,
2026-10-13).

## Known gaps

- The session watch tells a hook run from every other direct child of a session by the POSIX session and the controlling
  terminal the kernel started it in,
  not by its age,
  so the false positive the owner recorded (a server that starts late reading as a hook run) is gone;
  what the test can still take for a hook run,
  and what it misses,
  is the package README's list.
- A hook run that makes no progress is ended by the session watch,
  with its descendants,
  once nothing of it moved across two of the watcher's own intervals;
  which word the unit starts the watcher with decides whether it ends,
  `Environment=CPU_WATCH_HOOK_RUN_MODE` in `systemd/claude-cpu-watch.service`,
  and the unit in the repository says `end`,
  which the owner switched on at 2026-12-06T07:48:51-05:00 once the day of report lines was read:
  a bounded read of the unit's journal from its start,
  2026-12-04 16:34:31 EST,
  taken at 2026-12-06T07:53-05:00,
  held 79 lines and one hook run that made no progress,
  at 2026-12-05T04:42:15.640Z,
  which the watcher named and left alone.
  A watcher started with no word still starts in `report`,
  which writes the line it would write and signals nothing.
  The package README,
  "A hook run that makes no progress",
  gives the test,
  the two signals and what the test gives up,
  and `package/claude-cpu-cap/daemon/doc/hooks-that-wait-by-design-2026-12-04.md` lists the two hooks this can cut,
  each with the file and line of its wait:
  `ccssh`,
  whose notice is dropped when a read stands still for 4 seconds instead of waiting its 40,
  and `ccsr`,
  whose check is dropped at 4 seconds of its 5.
- A session whose process name (`comm`) is not `claude` is not seen by the session watch.
  Every session on this host is `claude` (measured 2026-12-02T23:44:57-05:00).
- The session watch counts a process that a tool command started through `systemd-run --scope` as outside the
  `claude-code-bash` cgroup,
  which it is:
  such a scope sits beside it and no memory limit of Claude Code's stands over it.
- Units started with `systemd-run --user` (`ide7-gate*`,
  `tr-gate-*`) get their own cgroup in `app.slice`
  and are outside the cap.
- The cap is shared by all sessions,
  not per session.
- Processes started under the old `0-15` limit kept a narrowed affinity;
  a reboot clears that.
