# @monochromatic-dev/hardware-error-watch

Tells the owner of every sign of a CPU or memory error this machine can show,
says which signs it cannot see,
and answers "anything so far?"
in one command.

The machine's own sources are enumerated in `doc/sources-of-cpu-and-memory-error-signs.md`,
with the kernel page or kernel source that prints each sign,
what reads it,
whether an account or only root may read it,
and what this machine offered on 2026-11-29.
The measurement of what a naive pattern would have matched on this machine's real journal is in the same file.

## What it watches

Two kinds of finding,
kept apart everywhere,
because one is the fault and the other is an effect any bug can cause.

Hard evidence,
named `attested`,
sent as a critical notification that the desktop keeps on screen until it is dismissed:

- `mce: [Hardware Error]` records,
  which only the kernel transport may supply,
  decoded or bare;
- `Machine Check` panic lines;
- `Memory failure:` records and `Bad page state` records from the kernel's page handling;
- EDAC's own record lines;
- firmware record lines from APEI (`GHES: `,
  `BERT: `,
  `ERST: `);
- PCIe AER lines and rising AER counters,
  corrected and uncorrectable;
- Btrfs checksum and tree-block failures,
  and ZFS events the daemon already classifies as a fault;
- a counter rising:
  the `MCE`,
  `THR` and `DFR` rows of `/proc/interrupts`,
  any machine-check block counter including the memory controller's,
  and any PCIe AER counter;
- a boot that ended without systemd's shutdown writer,
  reported at the next start.

Symptoms,
named `observed`,
sent as a normal notification that fades,
and counted in the since-boot answer:

- a process's fatal signal,
  as systemd-coredump records it;
- a `segfault`,
  general protection fault,
  bad instruction,
  or kernel `BUG:`/`Oops`;
- a soft or hard lockup,
  an RCU stall,
  or the clocksource watchdog reporting a CPU that did not answer;
- storage I/O errors from the block layer or a SATA link;
- a compiler's internal error.

Everything else that holds the vocabulary is counted as a lookalike and never alerted on:
a boot-info line saying `MCE: In-kernel MCE decoding enabled`,
a test name holding `oops` inside `loops`,
a passing suite printing `edac` inside `redacted`,
the first watcher's own positive-control line,
and systemd's record of a transient unit start,
whose text after `Started [systemd-run]` is the command line the caller asked to run.

## What reaches the owner

A finding reaches the screen as one notification,
from `notify-send`,
titled `Hardware error watch`:

- hard evidence:
  summary `Hardware error: <kind>`,
  urgency `critical`;
- a symptom:
  summary `Symptom: <kind>`,
  urgency `normal`.

The body holds the line itself,
its time,
the unit or container journald named,
and the reason it was read that way,
cut at 400 characters.
Every finding is also appended to `matches.jsonl` in the state folder and logged on the watcher's own journal,
so a dismissed notification leaves a record.

A state folder that refuses the append does not end the watch:
the finding is still shown,
the watcher's own journal carries a `RECORD-FAILED` line naming it and the error the write gave,
and the follower,
the counter poll and the heartbeat go on.
A later delivery of that same line tries the append again,
so a log that becomes writable is not left missing a finding the run already saw.

### One kernel line is one record

The journal's kernel records and the kernel's ring buffer hold the same lines,
and the watcher reads both,
so a line both hold is one finding and not two.

Two copies are the same line when two things match:

- the text,
  which the buffer's copy carries after its own stamp:
  the kernel starts each line of the buffer with `[ seconds.microseconds ]`,
  printed by `print_time` in `kernel/printk/printk.c` from the record's own timestamp;
- the time,
  which the two sources give in different clocks:
  journald copies the record's `/dev/kmsg` header stamp,
  in microseconds,
  into `_SOURCE_MONOTONIC_TIMESTAMP`,
  and the buffer's `[ seconds.microseconds ]` prefix is that same number;
  see `Documentation/ABI/testing/dev-kmsg` and `dev_kmsg_record` in `src/journal/journald-kmsg.c`.

The watcher keys a kernel line on that stamp and its text,
so the journal's copy and the buffer's copy of one record are one entry in `matches.jsonl` and one notification.
Two lines of one text stamped at two different times stay two findings.
A line this watcher recorded before it read that stamp is held by its time and text instead,
which is the key it was written with,
so an upgrade does not record the log's last two days again.

A buffer line is dated by its own stamp,
not by the moment the watcher ran the command:
`btime` in `/proc/stat` is the wall-clock second the kernel's clock started at,
so a line printed hours before this start reads as the hours-earlier time it was printed at.
`btime` is whole seconds,
so that time can be up to a second earlier than the moment,
and a buffer line the command prints without a stamp is dated by the read instead.

### The measurement behind that split (2026-11-29, this machine)

The measurement runs this machine's real journal through the watcher's own reader beside the pattern a person would grep for,
case-insensitively:

```text
mce|machine check|hardware error|hardware failure|edac|dumped core|segfault|segmentation fault|BUG:|Oops|bad page|memory failure|watchdog|AER
```

- This boot's system journal,
  2529 journald records:
  the pattern matched three lines.
  Two are the first watcher's own positive-control lines,
  printed by a userspace unit to see the pattern fire,
  and the third is `clocksource: Watchdog remote CPU 2 read timed out`,
  a CPU that did not answer the clocksource watchdog and therefore a symptom,
  not evidence.
  The watcher recorded no hard evidence and one symptom.
- The user journal since 2026-11-28,
  217692 records:
  the pattern matched 57 lines,
  and none was evidence.
  Six were chrome processes dumping core (symptoms),
  three quoted the vocabulary without being a record,
  and 49 were not signs at all:
  libinput's `client bug: timer button-debounce ... is in the past`,
  and test names from passing suites (`..._read_from_what_would_be_staged` holds `edac` inside `redacted`).

How the watcher tells them apart,
in order:

- the transport journald stamps on the record:
  a kernel record needs `_TRANSPORT=kernel`,
  so a userspace line spelling `mce: [Hardware Error]:` becomes a lookalike named `<kind>-from-<transport>`;
- the wording:
  the kernel's own record forms,
  each named with the source that prints it,
  and a bare word never suffices (`edac` inside `redacted` is not a record);
- systemd's `Started [systemd-run]` lines are answered as nothing at all,
  because everything after them is a quoted command line and this machine's sessions start thousands of transient units a day;
- systemd-coredump's companion lines are counted once,
  not twice.

What it cannot tell apart:
a real process fault from a test that aborts on purpose.
The text of `Process N (comm) of user 100999 terminated abnormally with signal 6/ABRT` is the same either way,
and the container the tests run in is exactly what a repository test looks like.
That is why a signal is always a symptom:
it lands in the log and in the since-boot count,
and it never takes the screen the way a machine check does.
The owner's judgement decides what a symptom means,
not the watcher's.

## Reset and freeze detection

The watcher writes `heartbeat.json` every 30 seconds,
holding the boot id it runs in,
the time,
and the uptime at that moment.
The next start reads it,
reads the last 40 records of the previous boot from the journal,
and says one of five things:

- `first-run`:
  no heartbeat yet,
  so a reset before the watcher was installed cannot be dated;
- `same-boot`:
  the watcher restarted inside this boot,
  and the start time is the gap;
- `previous-boot-clean`:
  the previous boot ended with `systemd-shutdown[1]:` and `Journal stopped`;
- `previous-boot-unclean`:
  the previous boot's last records hold neither marker,
  so the machine went down without a clean shutdown,
  and the heartbeat dates the last moment it was watched;
- `previous-boot-unknown`:
  the journal no longer holds the previous boot,
  so only the heartbeat dates it.

The window the heartbeat cannot explain is half a minute of work plus the write itself;
a machine frozen for longer than that is reported as a reset at the next start.

On this machine on 2026-11-29,
boot -1 ended at 05:18:34 with `Sending SIGTERM to remaining processes...` followed by `Journal stopped`,
and boot 0 began at 05:19:17,
so a start today would say `previous-boot-clean` and name that 43 second gap as an ordinary shutdown.

## Anything so far?

```bash
# Reads the state the watcher left and every counter now; writes nothing.
mise run //package/hardware-error/watch:since-boot
```

It prints,
in this order:
when the boot began,
when the watcher started and what it concluded about the boot before,
every counter with its value at the boot baseline beside its value now (every interrupt row,
every machine-check block counter,
every PCIe corrected and uncorrectable counter,
with `MCP` labelled as the polling timer),
the machine-check switches,
every finding since the boot began grouped by tier and kind,
every lookalike count,
every source in each of the states the start found (read,
whose command failed,
not given,
absent,
refused,
with nothing to read),
with the reason beside every one that was not read,
and one closing sentence.

It exits 1 when at least one finding was recorded and 0 when none was,
so a script reads the answer without parsing the text.
Run without a state file it says so and prints the counters alone,
which is what it did on this machine before the watcher was ever started.

## Install

The unit file in `~/.config/systemd/user/` is a regular copy of `systemd/hardware-error-watch.service`,
not a link into the checkout:
the user manager reads the file while loading units,
and a symlink into a worktree that later moves dangles and stops loading.

```bash
# Copy the unit beside the user's other units, then enable it and start it, without reloading the service manager.
install -Dm644 \
  "${HOME}/Monochromatic/package/hardware-error/watch/systemd/hardware-error-watch.service" \
  "${HOME}/.config/systemd/user/hardware-error-watch.service"
systemctl --user enable --no-reload hardware-error-watch.service
systemctl --user start hardware-error-watch.service

# Read the first lines: what was read, what failed and why, what was withheld, and what the boot before looks like.
systemctl --user status hardware-error-watch.service
journalctl --user --unit hardware-error-watch.service --lines 40
```

Three commands,
and no reload of the service manager anywhere in them:

- `install` copies the file,
  and a hand-placed unit file is the administrator's to load.
- `systemctl --user enable --no-reload` makes the link under `default.target.wants`,
  so the unit starts by itself at the next boot.
  `--no-reload` is `systemctl --help`'s "Don't reload daemon after en-/dis-abling unit files":
  plain `enable` reloads the manager instead,
  which `systemctl(1)` describes for `enable` as "the system manager configuration is reloaded (in a way
  equivalent to `daemon-reload`)",
  and a session on this machine never reloads or re-executes the service manager.
- `systemctl --user start` loads the unit from the files on disk as they now stand,
  so it starts the file just copied with every drop-in beside it,
  although the manager's own copy of the unit is still the one it loaded before.

`systemctl` says that its copy is stale when a drop-in was added while a unit of that name was loaded.
The line is `warn_unit_file_changed` in systemctl's own source (`src/systemctl/systemctl-util.c` in systemd),
which `start` prints when the unit's `NeedDaemonReload` property is set;
for this unit it reads:

```text
Warning: The unit file, source configuration file or drop-ins of hardware-error-watch.service changed on disk. Run 'systemctl --user daemon-reload' to reload units.
```

The warning is right that the manager's own copy is stale,
and wrong to leave the reader doubting the unit that runs:
`start` reads the file and the drop-ins from disk,
as `doc/runbook/hardware-error-watch-on-this-machine.md` records for the install of 2026-11-29,
where the unit that started carried a drop-in added while a unit of that name was loaded.
So the warning stays until the next boot or until the owner runs `systemctl --user daemon-reload`;
the watcher does not depend on it.

To confirm that the running unit carries the installed file and its drop-ins:

```bash
systemctl --user show hardware-error-watch.service --property=FragmentPath,DropInPaths
```

`FragmentPath` names `${HOME}/.config/systemd/user/hardware-error-watch.service`,
and `DropInPaths` lists the files in `~/.config/systemd/user/hardware-error-watch.service.d/`.

After editing the file in `systemd/`,
copy it again with the same `install` line,
`enable --no-reload` it again when the link is not there,
and run `systemctl --user restart hardware-error-watch.service`:
`restart` loads the unit's files as they now stand,
and it is not a reload of the manager either.
A `start` of a unit that is already running does nothing.

`mise run //package/hardware-error/watch:check:installed-unit` compares the installed file with the one in
`systemd/` and fails,
naming both paths,
when they differ or when the installed file is a link,
and it prints the three commands above and the `show` line to confirm the running unit.

## What it cannot see

Each entry is measured on this machine;
the source document names the kernel page or command behind it.

- A crashed kernel's last words in pstore:
  `/sys/fs/pstore` is `drwxr-x--- root`,
  so an account gets Permission denied,
  and this kernel keeps pstore in RAM only (`PSTORE_RAM=m`,
  and EFI pstore is disabled by default).
- The kernel ring buffer:
  `dmesg_restrict` is 1,
  so `dmesg` answers `read kernel buffer failed: Operation not permitted`.
  The journal holds the kernel's lines instead,
  from about twenty seconds after userspace starts onward,
  capped at the journal's own 50 MB.
- The firmware error tables:
  the ACPI tables folder lists 33 tables on this machine and none of them is BERT,
  ERST,
  HEST or EINJ,
  so there is no firmware error record to read even as root.
  A board that provides BERT would put the previous boot's errors there,
  and this watcher would need root for it.
- A drive's own error log and media-error count:
  `smartctl` is installed and needs root to open the device,
  so a SATA or NVMe error the drive records privately is not read.
- The ZFS pool's counters and event log:
  `libzfs` opens `/dev/zfs`,
  which an account cannot open.
  The watcher does read the pool's kernel log lines and `/proc/spl/kstat/zfs/`,
  and `zed` is not running here.
- `mcelog` and `rasdaemon`:
  this kernel is built without `CONFIG_X86_MCELOG_LEGACY`,
  so `/dev/mcelog` does not exist,
  and neither tool is installed.
- EDAC's corrected and uncorrected counts:
  no memory controller is registered under `/sys/devices/system/edac`,
  so the kernel exposes no ECC count at all.
  A memory error on this machine can only be seen by its effects,
  which is why the symptoms above matter as much as the evidence.
- A memory error in a page that is never read again:
  without ECC and without a machine check,
  nothing in the machine notices it.
- Corrected errors the kernel was told not to report:
  `check_interval` and `ignore_ce` decide that,
  and the start repeats their values at every run (`check_interval=300` in hex,
  so 768 seconds,
  `ignore_ce=0` here).

## Giving the watcher a root-only source

Three optional commands,
each unset by default and each named by an environment variable the unit carries:

```bash
# In ~/.config/systemd/user/hardware-error-watch.service, under [Service], uncomment and edit one line:
Environment=HARDWARE_ERROR_WATCH_KERNEL_BUFFER_COMMAND=dmesg --color=never
Environment=HARDWARE_ERROR_WATCH_DRIVE_ERROR_LOG_COMMAND=smartctl --quietmode=silent --xall /dev/nvme0
Environment=HARDWARE_ERROR_WATCH_POOL_ERROR_COUNTERS_COMMAND=zpool status --x zpcachyos
```

- The kernel-buffer command's output is classified by the same rules as the journal's kernel records,
  with the transport forced to `kernel`,
  because the caller has vouched that it reads the kernel's buffer.
  Each line keeps the kernel's own stamp,
  so a line the journal also holds is one finding and not two.
- The drive and pool commands' output is recorded verbatim in `matches.jsonl` as one finding each,
  for a person to read;
  no rule reads them,
  because every drive and pool prints its own format.

A command named here runs once at every start;
whose output is read is decided by the file the command names,
never by the watcher's privileges.
Since the commands are for root-only files,
they only work when something the watcher runs can read those files,
which is the owner's decision and not this package's.

## The unit

`systemd/hardware-error-watch.service` runs `/usr/bin/env node %h/Monochromatic/package/hardware-error/watch/src/bin/watch.ts`,
finds `node` on the user manager's `PATH` (which `~/.config/environment.d/` can extend),
restarts after a failure thirty seconds later,
and carries `StartLimitIntervalSec=0` so no sequence of failures ends in a failed state.
`MemoryMax=256M` bounds the reader,
which holds one journal follower and one counter pass.

## State

`${XDG_STATE_HOME:-$HOME/.local/state}/hardware-error-watch/`,
mode 0700:

- `state.json`:
  the boot id,
  the boot's start,
  when the watcher started,
  the counter baseline,
  the last counters,
  the lookalike counts,
  the source inventory and the reset verdict.
- `heartbeat.json`:
  which boot was watched,
  when it was last alive,
  and the uptime then.
- `matches.jsonl`:
  one JSON object per finding,
  in the order they were recorded.

Deleting the folder is safe:
the next start re-baselines,
and the only thing lost is the ability to date a reset before that start.

## Limits chosen here

- Journal lookback at start:
  48 hours,
  read once before the follower starts,
  so a machine check that happened before the watcher started is still recorded;
  a crash the machine takes a day to come back from is still worth reading,
  and a whole retention is not.
- One journal read:
  5000 lines,
  so a boot storm or a recursive fault costs seconds rather than minutes.
- Counters:
  every 60 seconds;
  a counter does not depend on what the journal kept,
  so the poll is what still sees an error the retention dropped.
- Heartbeat:
  every 30 seconds,
  which bounds the window a freeze leaves unexplained.
- Remembered findings:
  1000,
  so a restart inside a boot neither repeats a finding nor stalls on a long log.
- Shown line:
  200 characters in the journal and in the state,
  400 in a notification body.

## Tests

```bash
mise run //package/hardware-error/watch:test:unit
mise run //package/hardware-error/watch:lint:types
mise run //package/hardware-error/watch:lint:oxlint
```

The tests feed recorded text through the same readers the watcher runs,
inject a disposable home and a disposable state folder,
and never write under the real `~/.local/state` or put a notification on this machine's screen:
the program that sends one is passed in,
and the tests pass a collector.

Two of them control paths no reading of a file can reach.
`src/watch-stop.unit.test.ts` starts `src/fixtures/watcher-as-a-child.ts` as a process of its own,
sends that process `SIGTERM`,
and reads the last line it logged and the status it exited with;
it ends the process it started on every path,
including a failed assertion.
`src/watch.unit.test.ts` runs the watcher over a state folder whose `matches.jsonl` refuses the write,
with a finding from each reader,
and reads the `RECORD-FAILED` lines and the heartbeat the run goes on writing.
The records are either captured from this machine's journal on 2026-11-29 or written the way the kernel source named in `src/classify.ts` writes them,
and each stand-in says so where it is defined.

## Status

Not approved and not final:
the owner declares completion.
This agent installed nothing,
started no unit,
and left the first watcher alone.
What has been run on this machine:
one foreground probe of the watcher with a disposable state folder and a notification collector,
which read 40 lines of the previous boot and sent nothing;
and the since-boot command,
which printed the counters above.
The round that made the sources line true,
made one kernel line one record,
gave the stop and the refused append their controls,
and rewrote the install steps,
ran the package's unit tests and both linters,
rendered this file and `doc/sources-of-cpu-and-memory-error-signs.md`,
and read the since-boot answer from `src/bin/since-boot.ts` under a throwaway state folder;
it installed nothing,
started no unit,
and touched no unit of the owner's.
