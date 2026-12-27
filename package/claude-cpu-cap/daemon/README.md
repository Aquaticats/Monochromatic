# @monochromatic-dev/claude-cpu-cap-daemon

Caps the CPU use of Claude Code tool commands,
lowers their disk I/O weight so the desktop wins under contention,
records CPU temperature,
power and fan samples on this host,
and watches every Claude Code session's descendants and the host's memory.
The operating notes (what the limits mean,
how to tone the cap down or up) are in `doc/runbook/claude-cpu-cap.md`;
the evidence behind the settings is in `doc/handover/claude-cpu-cap-and-thermal-watch.md`.

## What is in the package

- `src/cpu-watch.ts`:
  the watcher entry point,
  built into `dist/final/node/cpu-watch.mjs` and installed as the user unit `claude-cpu-watch.service`.
- `src/install.ts`,
  `src/install-command.ts`,
  `src/installed-daemon-paths.ts`,
  `src/installed-daemon-releases.ts`,
  `src/installed-daemon-start-check.ts`,
  `src/installed-daemon-copy.ts`:
  the install command that places a built copy in its own release folder and switches `current` after the copy starts.
- `rolldown.node.config.ts`:
  builds the library entry the tests import and the self-contained watcher and install bundles.
- `src/run-pass.ts`:
  one watcher pass (cap,
  power,
  pressure,
  thermal,
  the session watch,
  burst mode,
  sample row).
- `src/cap.ts`,
  `src/power.ts`,
  `src/pressure.ts`,
  `src/hwmon.ts`,
  `src/files.ts`,
  `src/samples.ts`,
  `src/streak.ts`:
  the pieces a pass uses.
- `src/hook-run-watch.ts`:
  the test for a hook run that makes no progress,
  the two signals that end it,
  and the one line each writes.
- `src/hook-run-counters.ts`:
  one member of a run,
  the set a run is,
  whether the set moved since the last reading,
  and the start-time check a signal waits for.
- `src/hook-run-ending.ts`:
  the word that chooses between reporting and ending (`CPU_WATCH_HOOK_RUN_MODE`),
  and the one boundary a signal leaves through.
- `src/pantsd-idle-stop.ts`:
  the Pants daemon watch:
  reads each `pantsd`'s children and TCP sockets from the pass's process table and ends a daemon
  that has stayed idle for ten minutes through the same ending.
- `src/io-weight.ts`:
  re-applies the cgroup's default IO weight (10,
  against the kernel default of 100) every pass,
  into `io.bfq.weight` and `io.weight` (see the "IO weight" section).
  A weight is a share against sibling cgroups and costs nothing on an idle disk.
- `src/io-weight-error.ts`:
  the error `src/io-weight.ts` throws when the cgroup has no weight file or a file refuses.
- `src/paths.ts`:
  every location and limit,
  each overridable by environment variable.
- `src/process-table.ts`:
  one walk of the process table under the watcher's own `/proc` root,
  in two parts:
  one `stat` read per process,
  then the memory,
  cgroup and executable of the descendants of a session only.
- `src/memory-taken.ts`:
  how much of the host's memory is in use,
  counted as the repository counts it (`MemAvailable` plus the ZFS ARC above its `c_min`).
- `src/session-watch.ts`:
  the limits one Claude Code session's descendants and the host's memory are judged by,
  the alert lines and the one notification an episode sends.
- `src/desktop-notification.ts`:
  that notification,
  posted through `@monochromatic-dev/desktop-notification-core` on the channel of its kind and never awaited,
  and the opening of the package's library when the watcher starts.
- `src/days-back-argument.ts`:
  the optional days-back argument `src/summarize-samples.ts` reads,
  refusing blank or non-positive text instead of treating it as no cutoff.
- `src/summarize-samples.ts`:
  Tctl per package-power bucket from the sample log.
- `src/analyze-episode.ts`:
  medians,
  minima and maxima of the sample columns named in its `COLUMNS` list between two UTC times,
  leaving out empty fields and any column with no finite value in that range.
- `systemd/claude-cpu-watch.service`:
  the unit;
  `ExecStart` runs `~/.local/share/claude-cpu-cap/daemon/current/cpu-watch.mjs` with `node`,
  which systemd finds by name in its fixed search path.

## Overrides

`CPU_WATCH_LIMIT_CPU_SOME`,
`_MEMORY_SOME`,
`_THROTTLE_MHZ`,
`_LAG`,
`_TEMP`,
`_BOOST_OFF_MHZ` and `_BURST_STEP_W`
(all prefixed `CPU_WATCH_LIMIT_`) change the limits,
and so do `_SESSION_PROCESSES`,
`_SESSION_RESIDENT_MIB`,
`_SESSION_HOOK_RUN_AGE_S` and `_MEMORY_TAKEN_PERCENT`
for the session watch.
`CPU_WATCH_CAP_FILE`,
`_CGROUP_FILE`,
`_IO_WEIGHT_FILE`,
`_IO_BFQ_WEIGHT_FILE`,
`_HWMON_ROOT`,
`_PROC_ROOT`,
`_SAMPLE_DIR`,
`_HOOK_CLAIMS_DIR` point the watcher at other locations,
which is how the tests run it on a disposable host.
An override must be a finite number;
blank or non-numeric text is rejected when the watcher starts with an error naming the variable and its value.
A limit of 0,
for example `CPU_WATCH_LIMIT_CPU_SOME=0`,
is the positive control that makes an alert fire.

## The session watch

Every pass reads the process table and judges each Claude Code session,
and the host's memory,
against four limits.
Nothing has to remember it and no process is started per tool call:
the same user unit that applies the cap does this every 2 seconds.

The incident it answers is
`doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`:
164 runs of one hook stood under four Claude Code sessions on 2026-12-02 and held 101 GiB of memory and swap between them,
every run of them outside the `claude-code-bash` cgroup that Claude Code caps a session's tool commands in,
and the only watcher that noticed logged one line into a journal nobody was reading.

### What a pass samples

- The process table under `<procRoot>`,
  which is `/proc` unless `CPU_WATCH_PROC_ROOT` points it at a fixture:
  one `stat` read per process gives the parent,
  the program name the kernel holds,
  the start time,
  the POSIX session and the controlling terminal.
- The memory,
  cgroup and executable of the descendants of every session only,
  which are a handful:
  measuring one pass on this host at 2026-12-03T05:09:32Z took 29.3 ms at the median against a control arm of one read per
  process at 19.7 ms,
  which is 1.46 percent of the 2 second interval
  (the first shape,
  four reads for every one of 1 069 processes,
  took 172.6 ms a pass,
  which is why it is split).
- `<procRoot>/meminfo`,
  `<procRoot>/spl/kstat/zfs/arcstats` and,
  for the alert text,
  nothing else.
  Room is `MemAvailable` plus the ZFS ARC above its `c_min`,
  because `MemAvailable` leaves the ARC out
  (`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`).
- No command line and no environment is read,
  so nothing a pass keeps can hold a credential.

### What a hook run is, and what a pass does when it cannot tell

Claude Code starts a command hook in a session of its own,
with no controlling terminal.
The hooks reference says both things,
and its own words are:

> command hooks run in their own session without a controlling terminal

> Shell form runs when `args` is absent.
> The command string is passed to a shell:
> `sh -c` on macOS and Linux,
> Git Bash on Windows,
> or PowerShell when Git Bash isn't installed.

> Source:
> `https://code.claude.com/docs/en/hooks`,
> the page titled "Hooks reference - Claude Code Docs",
> read 2026-12-04 with `agent-browser` (the quotes are in
> `doc/measurement-of-the-progress-real-hook-runs-make-2026-12-04.md`).

So the hook program itself is a direct child of the session,
it leads a POSIX session of its own,
and its controlling terminal is 0.
Every other child of a session inherits the session's own session and its terminal:
the two standing servers,
and the shell of a tool command (which leads a session of its own too,
as a hook does,
and is told from one by its cgroup).

A pass therefore judges a direct child of a session a hook run when all three hold:

- `stat` field 6,
  the POSIX session,
  is the child's own process id;
- `stat` field 7,
  the controlling terminal,
  is 0;
- the child is outside the `claude-code-bash` cgroup,
  where Claude Code caps a session's tool commands.
  The whole cgroup path is compared by component,
  not its last,
  so a cgroup nested below the tool cgroup stays inside it.

No age is read,
and no command line:
the two fields come from the one `stat` read a pass already makes for every process.

What cannot be told is never judged a hook run and never alerts:

- a child whose `cgroup` line cannot be read;
- every child on a host whose tool cgroup directory does not exist,
  which is a host where a tool command would itself read as a hook run.
  The pass says so once with `SESSION-WATCH-CANNOT-TELL`.

A session's alert line names which of those states left it without a judged run,
and says `no hook run open` when every child was judged and none was one;
the three clauses stand in "What the owner sees".

What the test still misses,
and what it can take that is not a hook,
measured on this host on 2026-12-04:

- a hook run that Claude Code ever starts inside the session's own session is not told and is left alone;
  no run of this host had that shape.
- a helper Claude Code starts for its own purposes the same way is judged a hook run.
  Seven processes of the `claude` program itself had the shape in the measurement below,
  the longest of them 129 ms old;
  no run judged there lived past 2.9 seconds,
  so a window of 3 seconds or more ends none of them.
- a session whose `comm` is not `claude` is not seen at all,
  which every session of this host is.

### The limits

Each stands in `src/paths.ts` beside the measurement or the record that set it and can be overridden,
and a limit of 0 is the positive control that makes it fire.

- `session-processes` 600:
  descendants of one session,
  of every depth.
  The most one session held in 464 samples at 1 second was 15,
  and the tool cgroup's `pids.peak` read 612 for every session together since it was made
  (read 2026-12-03T01:47:51-05:00).
- `session-resident-mib` 8192:
  summed resident memory of one session's descendants.
  The most measured was 253 MiB,
  and the tool cgroup's `memory.peak` read 3,622,117,376 bytes (3.4 GiB).
  The pile of 2026-12-02 was about 34 GiB for each of four sessions if every run of 850 MiB had stayed resident,
  and most of its 101 GiB was swap,
  so resident memory under-reads such a pile.
- `session-hook-run-age-s` 30:
  the age of the oldest hook run of one session.
  No hook run lived longer than the 50 ms poll of a 150 second watch,
  the slowest run of the incident took 0.65 seconds on a quiet host,
  and the pile lived minutes.
  A later measurement of 2026-12-04 saw the same:
  of the runs it watched,
  the median lived tens of milliseconds and the
  longest lived seconds (`doc/measurement-of-the-progress-real-hook-runs-make-2026-12-04.md`).
- `memory-taken-percent` 85:
  percent of the host's memory not available.
  The measurement above saw at most 52.9 percent taken (29.7 GiB of room of 61.7 GiB),
  and during the guest stall of 2026-11-30T05:50:15-05:00 `MemAvailable` moved between 4.0 GB and 9.8 GB,
  which is 84 to 93.5 percent taken.

### What the owner sees

One `ALERT` line per session that newly passes a limit,
naming the session's process id,
each kind that passed with its value and its limit,
the descendant count,
the summed resident memory,
how many of them are outside the tool cgroup,
and the hook runs:
the oldest run judged with its program,
or,
when no run was judged,
which of three states left it unjudged.
Those three read `no hook run open`,
`no hook run told: this host has no claude-code-bash cgroup, so a hook run cannot be told from a tool command`,
and `no hook run told: the cgroup line of <n> children could not be read`.
The lines below were produced by a pass of this package on this host at 2026-12-03T05:19:52Z with every limit at 0,
which is the positive control;
its last clause is the wording before the change of 2026-12-03 that split those three states apart
(commit `6fa32ccdcd`),
and a pass of the code since that change reads one of the three clauses above in its place.

```text
ALERT session 2028283 session-processes=16 (limit 0), session-resident-mib=226 (limit 0), session-hook-run-age-s=0.0 (limit 0); 16 descendants, 226 MiB resident, 2 of them outside the tool cgroup, no hook run could be told
ALERT memory-taken-percent=49.2 (limit 0), 31.4 GiB of room in 61.7 GiB, MemAvailable 22.9 GiB plus 8.5 GiB of ZFS ARC above its minimum
```

Every line goes through the tagged logger,
which puts its level,
its timestamp and the tag in front of the event name;
the alert itself starts at `ALERT`.

A kind that stops passing its limit logs `CLEAR`,
a session that ends while alerting logs `CLEAR session <pid> ended while alerting`,
and a `limit` of 0 makes every session and the memory fire on the first three passes.

Beside the lines,
**one desktop notification per episode**,
not one per pass:
it is sent when a kind newly alerts,
carries every line that newly alerted in that pass as its body,
and is not sent again while the alert stands.
A clear followed by a new alert is a new episode and sends one more.
Its header says `Claude Code watch`.
Its title is `Claude Code session over its limits`,
`Host memory running short`,
or `Claude Code session over its limits and host memory short` when both newly alerted in the same pass.
It has normal urgency and goes away by the desktop's own rule.

Each kind of notification has a channel of its own,
with switches of its own in System Settings under notifications:

- `Claude Code over limits`
  (`monochromatic-claude-code-over-limits`):
  sessions alone over their limits.
  It starts without a pop-up,
  so it goes to the notification history and not on the screen,
  which is what the owner wants of it.
- `Host memory short`
  (`monochromatic-host-memory-short`):
  the host's memory is short,
  alone or beside a session over its limits.
  It pops up.

`package/desktop-notification/core-rust` creates a channel at its first notification,
so no machine needs a setup step,
and what a person chose for a channel stands
([what it writes and when](../../desktop-notification/core-rust/README.md#channel-linux-only)).
The owner's decision is in `doc/decision/plain-notify-send-is-deprecated-everywhere.md`.

The library that posts is a file of its own,
`desktop-notification-linux-<processor>.so`,
which the watcher looks for beside its own bundle.
It opens the library when it starts,
so it still posts after an install removed the release it runs from.
Where the file is missing or cannot be opened,
the watcher logs `NOTIFICATION-LIBRARY-NOT-OPENED` with the reason and watches as before.
A watcher run from `src` or `dist` has no library beside it and so shows nothing.

A notification that could not be shown,
as with no desktop session,
no notification server or no library,
leaves the alert lines in the journal,
does not delay the pass,
and logs one line `NOTIFICATION-NOT-SENT` with the reason.
The package gives each step on the bus a time of its own and ends the wait itself.

### A hook run that makes no progress

The owner's answer of 2026-12-04 makes this watcher the program that ends a hook run which makes no progress
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Three answers of the owner,
recorded at 2026-12-04T05:48:50-05:00"),
and the test below is the session's determination from the measurement that answer asked for
(the same page,
"A hook run makes no progress when nothing of it moved across two of the watcher's own intervals").
The ending writes one line that names the session,
the process and why,
and it ends the run's descendants with it.

#### When a run makes no progress

A run is judged as the set it is ended as:
the hook's own process and every descendant of it alive at the reading,
each named by its process number and its start time,
because a number alone is given back to a later process.
The set made progress when any member's counters moved or when the set's members changed,
and it made none when the same members show the same counters.

The counters are the kernel's own,
read from the files that own them:
`rchar` plus `wchar` of `/proc/<pid>/io`,
the bytes the process asked the kernel to read and write,
and `utime` plus `stime` of `/proc/<pid>/stat`,
the ticks it was scheduled for.
The time a process inherits is kept in its own fields,
`cutime` and `cstime`,
and the watcher reads neither:
`utime` and `stime` are the process's own,
so a child that works moves the child's ticks and never its parent's.
The bytes are not separable that way:
`/proc/<pid>/io` is the thread group's file,
and it holds the bytes of its waited-for children too
([the read-counters note](../../../doc/troubleshooting/the-read-counters-of-a-linux-process-hold-what-its-ended-children-read.md#root-cause)).
So a parent's byte counters jump by a child's bytes when that child is waited for;
that is movement of the set,
which is progress,
and the watcher never compares a living process's own ticks against the `c*` fields,
where a dead child's work would stand in for it.

The test is an equality of two readings of counters the kernel keeps,
across two of the watcher's own intervals in a row,
so the only clock is the watcher's own interval
(`HOOK_RUN_QUIET_INTERVALS` in `src/constants.ts`).
[The session's determination](../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md#a-hook-run-makes-no-progress-when-nothing-of-it-moved-across-two-of-the-watchers-own-intervals)
records why no threshold is typed and the one real run one interval would have ended,
and [the measurement](doc/measurement-of-the-progress-real-hook-runs-make-2026-12-04.md)
records the real hook runs behind the count of two.

#### How it ends

- The pass that judged the run sends the ordinary end signal,
  `SIGTERM`,
  to every member of the set.
- The watcher's next pass sends the signal that cannot be refused,
  `SIGKILL`,
  to each member that is still the same process.
  It decides that from the record it kept and not from a fresh reading of the session,
  so a program the hook started and left behind is still killed after the run's own process has gone.
  There is no wait of the watcher's own between the two and no number of seconds.
- The pass that judged it writes one line at `warn`:
  `HOOK-RUN-ENDED session <pid> run <pid> (<program>) made no progress for 2 intervals of 2000 ms; sent SIGTERM to 3 processes: <pid> (<program>), ...`,
  and the pass that could not be refused writes `HOOK-RUN-KILLED` in the same shape.
  A signal the kernel refused is named in that same line as refused,
  with the system's own reason,
  and is never counted as sent.
- A run one of whose processes cannot be read is never judged and never ended,
  and one line `HOOK-RUN-CANNOT-TELL` names it and the file that refused.
- Each signal is sent only after the member's start time has been read again and found to be the one the run
  was judged by,
  so a process number the kernel gave to another process in between is not signalled.
  The number was first judged a member of this run by the pass's own process table,
  so a descendant table entry and a reading that disagree about a start time leave the run one the watcher
  cannot tell rather than one it ends.
  What that leaves open is the time between that read and the kernel taking the signal,
  and node offers no handle on a process that closes that gap.

#### The two modes, and what the test gives up

One word where the unit starts the watcher chooses what happens,
`Environment=CPU_WATCH_HOOK_RUN_MODE` in `systemd/claude-cpu-watch.service`:

- `end`,
  the mode the repository's unit file names,
  ends the run as described above.
- `report` names a run it would end and signals nothing:
  it writes the line it would write,
  `HOOK-RUN-WOULD-END` at `info` and then `HOOK-RUN-WOULD-KILL`.
  It is still a mode this watcher has,
  and `DEFAULT_HOOK_RUN_MODE` in `src/hook-run-ending.ts` is `report`,
  so a watcher started with no word starts in it.

The word is `end` because the day of lines that was waited for has been read.
The unit was active from 2026-12-04 16:34:31 EST,
and a bounded read of its journal at 2026-12-06T07:28:26-05:00 held 73 lines,
with one hook run that made no progress in it:
`HOOK-RUN-WOULD-END` for session 2033084,
run 1809553 (`node-MainThread`),
at 2026-12-05T04:42:15.640Z,
and the `HOOK-RUN-WOULD-KILL` line the pass after it wrote at 2026-12-05T04:42:17.643Z.
The run was named and left alone.
The owner switched the ending on at 2026-12-06T07:48:51-05:00,
after the session named the two hooks this can cut,
each with the file and line of its wait in `doc/hooks-that-wait-by-design-2026-12-04.md`:
`ccssh`,
whose notice is dropped when a read stands still for 4 seconds instead of waiting its 40,
and `ccsr`,
whose check is dropped at 4 seconds of its 5
(the same decision page,
"The owner told which hooks wait by design").

Two limits the test gives up,
both named in the determination:

- A run that moves even one byte or uses even one tick of processor time in each interval is never ended.
  It is not established that the runs of 2026-12-02 ever stood still,
  so this test does not promise that pile would have been ended.
- A hook that waits longer than two intervals for something outside its own processes is ended,
  unless it claims its own bound as "A deciding hook run and its own bound" says:
  a network answer,
  a person's answer,
  or a lock another program holds.
  None of the 1,011 measured runs did.
  `doc/hooks-that-wait-by-design-2026-12-04.md` lists the hook commands this repository's plugins
  register and the ones in this workstation's settings that can wait that long on purpose,
  each with the file and line that shows the wait.

The unit is not restarted by a change to this package;
the coordinating session runs the install task and restarts `claude-cpu-watch.service` after a merge,
and `doc/runbook/claude-cpu-cap.md` says how to plant the positive control once.

### A deciding hook run and its own bound

A hook that decides whether a call may run passes `deadlineAnswer` to the hook runtime
(`package/claude-code-plugin/source/src/runtime/handler-runtime.ts`),
so its silence would let the call run unjudged.
A hook that by design waits on something outside its own processes passes `waitsOutsideItsProcesses`,
so the watcher would otherwise end it while it waits;
the session-start housekeeping entry does,
because its `file-enforcer` client waits on the `file-enforcer` daemon's answer over a socket.
For either,
the runtime writes one claim file in the background while its handler works,
at `<XDG_RUNTIME_DIR>/monochromatic/hook-run-claims/<pid>.json` when `XDG_RUNTIME_DIR` names a folder,
and under `~/.local/state/monochromatic/hook-run-claims/<pid>.json` only when that variable is unset or empty
(or at `MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR` when overridden),
holding `pid`,
`startTicks` and `deadlineMs`,
and removes it when the run ends.
The watcher reads that file through `CPU_WATCH_HOOK_CLAIMS_DIR`,
defaulting to the same runtime folder
and the same home fallback.

When the claim names the run the process table judged (same process id and start time),
the watcher leaves the run alone while its process has lived less than the claimed bound plus one of the watcher's own
intervals.
That interval lets a hook that answers when its bound ends write its refusal and be seen gone before the watcher
would end it.
Every other run,
and one whose claim file is absent,
unreadable,
malformed or names another start time,
is ended after two quiet intervals as before.

A deciding run still standing past its bound and one watcher interval is ended as today,
and its line adds
`; the run stood past its own <deadline> ms bound, so a call went through unjudged by it` in `end` mode or
`a call would go through unjudged by it` in `report` mode.
The claimed bound is the one the hook runtime owns;
the watcher types no second copy.

What this way gives up:
any process of the session's own user can write a claim file,
which is the same trust boundary as the session;
a hook that calls its own deadline without passing `deadlineAnswer` or `waitsOutsideItsProcesses` writes no claim and is ended as before;
and a hook that crashes before writing its claim is ended as before.
A name typed into the watcher was rejected because it goes
stale when a second deciding hook arrives and because it would not carry the hook's own bound.

## Idle Pants daemons

Pants 2.34.0 has no idle exit:
`pantsd` stays until its pidfile changes,
its memory bound passes,
or it is killed.
The pilot measured about 143 to 147 MiB PSS per idle daemon (160.6 MiB PSS on Beam) and 33 CPU-seconds per idle hour
spending lease extensions,
so twenty idle checkouts would hold about 3.1 GiB until the machine restarts
(`doc/decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md`,
"The move begins").
No Pants option ends an idle daemon,
so the pass that already reads the process table watches each `pantsd`:

- a daemon is busy while a descendant process is alive,
  while a TCP socket it holds is not only its listening socket,
  or while its descriptors or TCP tables cannot be read;
- a daemon seen idle is recorded by process id and start time in the watcher's state;
- once it has been idle for ten minutes,
  the pass reads its start time again and sends `SIGTERM` through the same signal boundary the hook-run watch uses,
  logging `PANTSD-IDLE-STOPPED pid=<pid> checkout=<path> idle_ms=<ms>`;
- a refused signal logs `PANTSD-IDLE-SIGNAL-REFUSED` with the kernel's reason;
  a signal to a process that has already gone logs nothing.

The ten minutes let consecutive agent steps reuse a warm daemon while a checkout left open does not hold its memory for
an entire session;
a daemon that was running a task between two passes is recorded as busy and starts its idle ten minutes again.
The signal is the one `pantsd` handles by exiting;
`PANTSD-IDLE-STOPPED` names the checkout whose working directory the daemon reported.

## IO weight

The `claude-code-bash` cgroup has two weight files,
and each is read by a different part of the kernel.
The watcher writes the same default weight into both,
every pass,
and clamps it to each file's range.

### Which file each scheduler reads

- `io.bfq.weight` is read by the BFQ scheduler.
  The range is 1 to 1000 and the kernel default is 100
  (`Documentation/block/bfq-iosched.rst` and `block/bfq-iosched.h`,
  `BFQ_MIN_WEIGHT` and `BFQ_MAX_WEIGHT`,
  Linux v7.2.11).
  The file exists once BFQ is built in or loaded and the kernel has `CONFIG_BFQ_GROUP_IOSCHED`
  (`bfq_init` in `block/bfq-iosched.c` registers the cgroup policy),
  whichever scheduler a disk uses,
  but a disk obeys it only while BFQ is that disk's scheduler.
  A write outside the range fails with `ERANGE` (`block/bfq-cgroup.c`).
- `io.weight` is read by the iocost controller,
  not by BFQ.
  The range is 1 to 10000 and the kernel default is 100
  (`Documentation/admin-guide/cgroup-v2.rst` and `block/blk-iocost.c`,
  `CGROUP_WEIGHT_MIN` and `CGROUP_WEIGHT_MAX`,
  Linux v7.2.11).
  iocost is off until `io.cost.qos` sets `enable=1` for a disk,
  so on a host that never configured it
  (empty `/sys/fs/cgroup/io.cost.qos` and `io.cost.model`) `io.weight` changes nothing.
  A write outside the range fails with `EINVAL`.
- `none`,
  `mq-deadline` and `kyber` read neither file:
  their sources (`block/kyber-iosched.c`,
  `block/mq-deadline.c`,
  Linux v7.2.11) contain no cgroup code.
  iocost is the exception that does not depend on the scheduler:
  `block/blk-iocost.c` mentions no scheduler,
  and `io.cost.qos` turns it on for one disk at a time.
- systemd's `IOWeight=` sets both files,
  which is why a unit with `IOWeight=10` showed the weight in `io.bfq.weight`.

The introduction of the IO section in `cgroup-v2.rst` still says weights need `cfq-iosched` and are unavailable for
blk-mq devices.
That paragraph is stale next to the file descriptions,
so this package follows the file descriptions and the C sources.

### What the watcher does per pass

- Both files exist:
  each is read,
  and rewritten with `default <weight>` when its default line differs.
  `IO-WEIGHT-APPLIED claude-code-bash <file> default <old> -> <new>` is logged per rewrite.
- Only one file exists (a kernel without BFQ cgroup support,
  or one without iocost):
  that file is written,
  and the absent one is skipped without a log line.
- The wanted weight is outside a file's range:
  it is moved to the nearest bound,
  and `IO-WEIGHT-CLAMPED` is logged at `warn` when the file is rewritten.
  The clamped value counts as correct afterwards,
  so the line is not repeated while the file holds it.
- The cgroup directory does not exist yet (Claude Code creates it in every boot):
  nothing happens (a `debug` line).
- The cgroup directory exists but holds neither file (its io controller is off):
  `IO-WEIGHT-UNAVAILABLE` is logged at `warn`,
  naming both paths and where to look.
- A file cannot be read or written:
  the other file is still tried,
  and `IO-WEIGHT-FAILED` is logged at `error`,
  naming the file and the system error.
- The two failure lines repeat on every pass (every 2 seconds) while the condition lasts,
  like `CAP-FILE-INVALID`.
  A weight failure never stops the CPU cap,
  the alerts or the sample row of the same pass.

### The measurement behind this (2026-11-01, this host)

- The watcher used to write only `io.weight`.
  The live cgroup then showed `io.weight` `default 10` and `io.bfq.weight` `default 100`.
- `/var/home` is on LUKS over `nvme0n1p6`,
  and `/sys/block/nvme0n1/queue/scheduler` reads `none mq-deadline kyber [bfq]`,
  so the disk obeys `io.bfq.weight` only.
  `/sys/fs/cgroup/io.cost.qos` and `io.cost.model` are empty,
  so iocost is not configured.
  The weight the watcher wrote therefore had no effect on that disk.
- Positive control:
  `systemd-run --user --scope --property=IOWeight=10` followed by a read of the scope's
  `io.bfq.weight` printed `default 10`,
  so a write to `io.bfq.weight` is the one that takes effect.

### When the weight files exist

`claude-code-bash` sits in the user manager's `app.slice`,
and its weight files exist only while `app.slice/cgroup.subtree_control` lists `io`.
In the measurement below,
systemd listed `io` there while a unit in `app.slice` set `IOWeight=`,
and took it away when that unit stopped;
other IO properties were not tried.
On the owner's workstation that unit is the terminal:
drop-ins named `app-<terminal app ID>-.scope.d/10-io-weight.conf`,
`app-<terminal app ID>-.service.d/10-io-weight.conf` and `app-<terminal app ID>@.service.d/10-io-weight.conf`
under `~/.config/systemd/user/` set `IOWeight=1` for each terminal.
With odytty,
whose app ID had no drop-in,
`io` stayed off,
and the watcher logged `IO-WEIGHT-UNAVAILABLE` every pass.
The drop-ins are host configuration,
not part of this package.

The measurement behind this,
on the CachyOS install of 2026-11-17T12:33:47-05:00,
where odytty's app ID had become `io.unfinished_works.odytty` and no drop-in matched it:

- `app.slice/cgroup.subtree_control` read `cpu memory pids dmem`,
  and the watcher logged `IO-WEIGHT-UNAVAILABLE` every pass.
- `systemd-run --user --scope --property=IOWeight=1 sleep 15` added `io` to that file,
  both weight files appeared in `claude-code-bash`,
  and the watcher logged `IO-WEIGHT-APPLIED` for each.
- When the scope ended,
  `io` left the file and `IO-WEIGHT-UNAVAILABLE` came back.
- A drop-in for `app-io.unfinished_works.odytty@.service` put `io` back for as long as the terminal runs.

### Disks this does not cover

`sda` uses `kyber` (`none mq-deadline [kyber] bfq`),
which reads neither weight file,
so with iocost off no cgroup weight limits I/O to that disk.
Two changes would make a weight work there:
switching its scheduler to `bfq` (a udev rule like `/etc/udev/rules.d/61-nvme-bfq.rules`),
or enabling iocost for it with `enable=1` in `io.cost.qos`.
Both need root,
and both change how every cgroup shares the disk,
so they are out of scope for this package.

## Installed copy

The service runs a built copy,
never repository source.
`pants --no-pantsd export-codegen //package/claude-cpu-cap/daemon:build` writes `dist/final/node/cpu-watch.mjs`,
a self-contained bundle that
imports only node built-ins,
and builds `@monochromatic-dev/desktop-notification-core`,
whose library needs Cargo.
`pants --no-pantsd export-codegen //package/claude-cpu-cap/daemon:install` copies the bundle and that library into
`~/.local/share/claude-cpu-cap/daemon/releases/<sha256>/` and points the symbolic link
`~/.local/share/claude-cpu-cap/daemon/current` at that release.
The release folder is named by the SHA-256 digest of the two files' SHA-256 digests,
so a change of either makes another release.

Before the link moves,
the copied bundle runs once with `--check-start` under a disposable `.probe-*` folder inside the
installed daemon folder.
That run resolves paths,
sensors,
limits and inputs,
opens the notification library beside the bundle,
writes the `WATCHER-STARTED` line and exits zero.
A copy that cannot open the library exits nonzero.
Its `CPU_WATCH_CAP_FILE`,
`CPU_WATCH_CGROUP_FILE`,
`CPU_WATCH_IO_WEIGHT_FILE`,
`CPU_WATCH_IO_BFQ_WEIGHT_FILE`,
`CPU_WATCH_PROC_ROOT`,
`CPU_WATCH_SAMPLE_DIR` and `CPU_WATCH_HOOK_CLAIMS_DIR` all point inside that probe folder,
so even a copy that ignored `--check-start` could not write the live cgroup,
sample log or hook claims before a ten
second deadline kills it.
Its bus address names a socket that is not there,
and its data and config folders are inside the probe folder,
so it can show nothing on the desktop.

A copy that does not start is removed and the install command exits one,
naming the failure,
its output and the copy
that remains current.
The `current` link is replaced with a sibling link renamed over it in one step,
so a running watcher keeps the release
it started from.
After a successful switch the older release folders are removed;
a release folder that cannot be removed is reported
as a warning and kept.

The `install` task never restarts the unit;
it prints the `systemctl --user restart claude-cpu-watch.service` line
for the coordinating session to run after the merge.

## Install

The unit file in `~/.config/systemd/user/` is a regular copy of the file in `systemd/`,
not a link into the repository:
the user manager reads it while loading units,
and a copy stays loadable whatever happens to the checkout.
`ExecStart` runs `%h/.local/share/claude-cpu-cap/daemon/current/cpu-watch.mjs` with `node`,
which systemd resolves by name in its fixed search path.
`Restart=on-failure` with `RestartSec=30` and no start limit starts the watcher again after it fails,
so it never ends in a failed state.
Until the 2026-11-17 move to CachyOS the unit also ran the repository link check before each start,
because the repository lived on the 860 drive and could be unmounted when the manager started;
the repository now lives on the home volume.

Install the built copy and the unit once per computer,
and after each edit of the unit file:

```bash
# Install the built watcher copy before restarting the unit.
pants --no-pantsd export-codegen //package/claude-cpu-cap/daemon:install
# systemd/claude-cpu-watch.service is the single source of the unit; the installed file is a copy of it.
cp "${HOME}/Monochromatic/package/claude-cpu-cap/daemon/systemd/claude-cpu-watch.service" \
  "${HOME}/.config/systemd/user/claude-cpu-watch.service.new"
mv --no-target-directory "${HOME}/.config/systemd/user/claude-cpu-watch.service.new" \
  "${HOME}/.config/systemd/user/claude-cpu-watch.service"
systemctl --user daemon-reload
systemctl --user restart claude-cpu-watch.service
```

`pants --no-pantsd export-codegen //package/claude-cpu-cap/daemon:check.installed-unit` compares the installed unit with the one in `systemd/`,
checks that `current` points at a release whose bundle and library match the digest in its folder name,
and fails with the difference.

## State that stays on the host

These files hold machine state,
not source,
so they are not in the repo:

- `~/.config/claude-cpu-cap/threads`:
  the current thread cap,
  one integer from 1 to 32.
  When it is absent or holds anything else,
  the cap is all of the machine's threads but two,
  and at least one.
- `~/.local/share/claude-cpu-cap/samples/`:
  the CSV sample log,
  14 days kept.
- `~/.local/share/claude-cpu-cap/daemon/`:
  the installed release folders and the `current` link the service runs.
