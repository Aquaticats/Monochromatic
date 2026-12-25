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
sent as a critical notification on the Hardware errors channel,
which the desktop keeps on screen until it is dismissed:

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
- a pool health line that is not clean at the watcher's first reading or changes later,
  and a non-zero Btrfs device error count at its first reading or changing later (see "Pool health and Btrfs
  error counts").

Symptoms,
named `observed`,
sent as a normal notification on the Program crashes channel,
which starts without a pop-up,
and counted in the since-boot answer:

- a process's fatal signal,
  as systemd-coredump records it;
- a `segfault`,
  general protection fault,
  bad instruction,
  or kernel `BUG:`/`Oops`;
- a soft or hard lockup,
  an RCU stall,
  or the clocksource watchdog reporting a CPU that answered its handshake late
  (within 50 microseconds is the kernel's budget,
  and it prints the line once per boot at info level);
- storage I/O errors from the block layer or a SATA link;
- a compiler's internal error;
- a previous boot whose journal tail holds no line of systemd's shutdown writer,
  which is a symptom and never hard evidence because journald can return a short tail of a boot that ended in
  order (see "Reset and freeze detection");
- a pstore record systemd-pstore copied into the system journal at boot,
  which the kernel kept across a reset after a crash or fatal hardware error,
  reported with the message and with the file contents its `FILE=` field carries
  (see "pstore records in the journal").

A process's fatal signal is the one symptom that does not always take the screen:
what the watcher shows and what it only counts is what "What is shown and what is only counted" says.

Everything else that holds the vocabulary is counted as a lookalike and never alerted on:
a boot-info line saying `MCE: In-kernel MCE decoding enabled`,
a test name holding `oops` inside `loops`,
a passing suite printing `edac` inside `redacted`,
the first watcher's own positive-control line,
and systemd's record of a transient unit start,
whose text after `Started [systemd-run]` is the command line the caller asked to run.

## What reaches the owner

A finding the screen's rule sends becomes one desktop notification,
posted by [`@monochromatic-dev/desktop-notification-core`](../../desktop-notification/core/README.md)
on the session bus,
with `Hardware error watch` in its header and on one of two channels of its own,
which System Settings lists under notifications:

- hard evidence:
  title `Hardware error: <kind>`,
  urgency `critical`,
  stays until it is dismissed,
  on **Hardware errors** (`monochromatic-hardware-errors`),
  which pops up;
- a symptom:
  title `Symptom: <kind>`,
  urgency `normal`,
  goes by itself,
  on **Program crashes** (`monochromatic-program-crashes`),
  which starts without a pop-up,
  so it goes to the notification history until the owner switches the pop-up on
  ([the decision](../../../doc/decision/plain-notify-send-is-deprecated-everywhere.md)).

The channel follows the urgency the screen's rule gave,
so an ending of the previous boot that could not be judged is a symptom and goes on Program crashes:
the watcher attests no reset (see "Reset and freeze detection").

The body holds the line itself,
its time,
the unit or container journald named,
and the reason it was read that way,
cut at 400 characters.
Every finding is also appended to `matches.jsonl` in the state folder and logged on the watcher's own journal,
so a dismissed notification leaves a record.

A start records and sends none of the findings the log already holds,
however far back in it they are:
a start reads back the last two days of the journal and the whole of the kernel's ring buffer.

Posting never holds up the watch.
Recording a finding hands its notification to a queue and goes on;
one notification is posted at a time,
hard evidence first,
and at most 200 of each urgency wait (`MAX_WAITING_NOTIFICATIONS` in `src/constants.ts`).
The library bounds each step on the bus,
so a notification service that does not answer ends a post with an error.
A notification that was not shown is said once on the watcher's journal,
as `NOTIFY-FAILED <reason>` with its title and body,
and is not tried again:
the reason is one of the notification package's,
such as `no-service`,
`no-answer` or `library-unavailable`,
or `queue-full` or `watch-ending` for one that was never posted.

A finding can be posted before the desktop can show it:
the unit starts with the user manager's `default.target`,
and nothing makes it wait for Plasma.
A post that fails then is not tried again either,
and its finding is in the log and the journal only.

A state folder that refuses the append does not end the watch:
the finding is still sent,
the watcher's own journal carries a `RECORD-FAILED` line naming it and the error the write gave,
and the follower,
the counter poll and the heartbeat go on.
A later delivery of that same line tries the append again,
so a log that becomes writable is not left missing a finding the run already saw.

### pstore records in the journal

The owner enabled `systemd-pstore.service` on 2026-12-18 so a crashed kernel's pstore record reaches the
system journal instead of staying in root-only `/sys/fs/pstore`.
At each boot the service reads `/etc/systemd/pstore.conf` and its drop-ins.
With the default `Storage=external` it archives each pstore file under `/var/lib/systemd/pstore/` and writes
a journal record;
with `Storage=journal` it writes only the journal;
with the default `Unlink=yes` it removes the pstore file after archiving.
For each file systemd-pstore writes a journal record whose message begins `PStore <filename>`,
followed by ` moved to <path>` when it archived externally or by `.` when it only logged the journal,
and a `FILE=<contents>` field whenever the file has any content.
`move_file` in `src/pstore/pstore.c` at systemd v262 builds the message and `FILE` field (lines 113 to 129),
`sd_journal_sendv` adds `SYSLOG_IDENTIFIER=systemd-pstore` (lines 276 to 283 of
`src/libsystemd/sd-journal/journal-send.c` at v262),
and journald attaches `_SYSTEMD_UNIT=systemd-pstore.service` and `_TRANSPORT=journal`.

The watcher reads those journal records at every start and in the live follower.
A record whose unit is `systemd-pstore.service` or whose identifier is `systemd-pstore`,
and whose message begins `PStore `,
is recorded as an observed finding named `pstore-record`,
showing the message and the `FILE` contents for a person to read.
The source inventory names `pstore` as read by this account from the journal.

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
A finding on a line without a stamp would therefore be recorded again at every pass;
no such line has been met,
because the kernel here stamps each one.

### The kernel's ring buffer at every counter pass

At every start and every counter pass (every 60 seconds),
the watcher runs the command the unit named for the kernel's ring buffer,
with a deadline of 10 seconds (`KERNEL_BUFFER_COMMAND_DEADLINE_MS` in `src/constants.ts`).
A command that does not answer inside the deadline is ended,
said once on the watcher's own journal as `SOURCES-FAILED kernel-buffer` with its reason,
and never treated as a clean reading;
the next pass tries again.
The counter findings are recorded before this read runs,
so a buffer command that waits cannot delay them.

The deadline ends a command that is still running;
it does not throw away an answer that is there.
A busy machine can reach the deadline's timer before the watcher has read that the command ended,
so the watcher tells the command to die and waits for its end,
at most `COMMAND_DRAIN_AFTER_DEADLINE_MS` longer:
a command that had ended with status 0 has answered.
The same holds for `zpool status -x`.
A command that the watcher's own stop ends says nothing about its source:
nothing is warned,
and what the last pass knew stands.

Each pass reads the whole buffer and hands each line to the same stamp-and-text key as the journal's copies,
so a line both sources hold is one finding,
a line the kernel really wrote twice at two stamps stays two findings,
and a restart inside one boot does not record the buffer's lines again.
The kernel's ring buffer is a ring,
so a line pushed out by later lines between two passes is never read and only a line still in the buffer at the next pass is recorded.

The cost beside the 10 second bound:
measured with the tests' stand-in command on 2026-12-15,
ten runs printing one recorded ring line took 41.1 to 67.6 ms (worst 67.6 ms).
This workstation's real `sudo --non-interactive dmesg --color=never` took 10 to 36 ms,
from the line sudo logs for the command to the end of its session,
in the four reads after the installed watcher's restart of 2026-12-15T16:41:43-05:00.
Each read adds three lines of sudo's own to the system journal,
so about 4,300 a day.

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
  a CPU that answered the clocksource watchdog's handshake late and therefore a symptom,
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

What the classifier cannot tell apart:
a real process fault from a test that aborts on purpose.
The text of `Process N (comm) of user 100999 terminated abnormally with signal 6/ABRT` is the same either way,
and the container the tests run in is exactly what a repository test looks like.
That is why a signal is always a symptom:
it lands in the log and in the since-boot count.
The screen's rule reads the two facts such a record does name,
the signal and the account,
and what it shows and what it only counts is what "What is shown and what is only counted" says.
The owner's judgement decides what a symptom means,
not the watcher's.

## What is shown and what is only counted

Every finding is appended to the matches log and said on the watcher's own journal.
What differs is whether it is sent to the owner's desktop,
which the rest of this section calls shown or taking the screen.
A symptom that is shown goes on the Program crashes channel,
which starts without a pop-up,
so until the owner switches its pop-up on it is in the notification history and not on screen.

- hard evidence is shown at `critical` urgency,
  which the desktop keeps on screen until it is dismissed;
- a symptom that is not a process's fatal signal is shown at `normal` urgency,
  and the notification goes by itself;
- a process's fatal signal is shown at `normal` urgency only when the record could be a hardware fault,
  and is counted and shown to nobody otherwise.

The rule reads two facts in the record,
and either one is enough to keep the screen:

- the signal that ended the process.
  The kernel delivers `SIGILL`,
  `SIGTRAP`,
  `SIGBUS`,
  `SIGFPE` and `SIGSEGV` for a hardware exception
  (`signal(7)`,
  BUGS,
  which names those five and `SIGEMT`,
  absent on x86);
  every other signal arrives because a program asked for it
  (`abort(3)` raises `SIGABRT`) or because something sent it;
- the account it ran under.
  `/etc/subuid` on this machine reads `user:100000:65536`,
  and a rootless container's processes run at or above 100000,
  which is where this repository's tests abort processes on purpose.

A record that names no signal is shown.
The rule hides only what it can justify hiding,
and hiding a sign costs the owner more than one notification.

What the rule gives up,
and why that is acceptable:

- every fatal signal of a rootless container's account is counted,
  a real fault in a build that runs there included:
  that account is where every test that crashes on purpose runs,
  and a CPU or memory error that faults a container's process is likely to fault the owner's own work too,
  which is shown;
- every process that ends itself on a signal no hardware exception delivers,
  a program that finds its own heap corrupted by wrong memory and calls `abort(3)` included:
  that signal is what a passing suite leaves by the hundred,
  and the count keeps every one of them reachable,
  while a fault the CPU raised still takes the screen.

### Pool health and Btrfs error counts

At every counter pass (every 60 seconds),
the watcher reads two sources the first watcher's transient `hardware-error-watch-counters` unit used to read:

- the first line of `zpool status -x`,
  which is `all pools are healthy` only when no pool is degraded,
  faulted or unavailable;
- every non-zero line of the `error_stats` file under each Btrfs file system's `devinfo` folder.

A folder under `/sys/fs/btrfs` is a file system when it holds a `devinfo` folder.
The kernel creates `/sys/fs/btrfs/features` as an attribute group on the `btrfs` kset,
and `debug` with `CONFIG_BTRFS_DEBUG`,
beside each per-file-system kobject that `btrfs_sysfs_add_fsid()` gives `devices` and `devinfo` folders
(`fs/btrfs/sysfs.c`,
v7.3.8).
So a direct child folder without `devinfo`,
such as `features`,
is passed over silently,
and a `devinfo` or `error_stats` that is refused is an unreadable file system.
On 2026-12-15 this workstation's `/sys/fs/btrfs` held `features` beside one file system whose
`devinfo/1/error_stats` had five zero lines.
Each file system is read and compared on its own,
so one unreadable file system never hides another's reading;
a snapshot entry is keyed by an opaque short hash of the kernel's folder name,
and every finding and notice calls it `the file system` without writing the private identifier anywhere.

A first reading that is not clean is recorded as hard evidence (`zfs-pool-health` or `btrfs-error-stats`),
shown at critical urgency,
and counted by `since-boot`,
and so is every later change of either reading.
A pool command or a Btrfs file that cannot be read is said once on the watcher's own journal as
`SOURCES-FAILED` with its reason,
is never read as clean,
and keeps the last readable reading as the baseline
for the next readable one.
The source inventory names `zfs-pool-health` and `btrfs-error-stats` among the sources the watcher reads.

The counter rows,
machine-check block counters and PCIe AER counters are recorded before the pool and Btrfs reads run,
so a health read that waits cannot delay a counter finding.
`zpool status -x` gets a deadline of 10 seconds (`POOL_COMMAND_DEADLINE_MS` in `src/constants.ts`);
when it passes,
the command is killed,
the pass says once that the pool did not answer within 10 s,
keeps the last readable pool line as baseline,
and the next pass tries again.
The 10 seconds is about 1,400 times the worst of ten runs measured on this workstation on 2026-12-15:
each printed `all pools are healthy`,
exited 0,
and took 6,
6,
7,
7,
7,
7,
7,
7,
7,
7 ms (worst 7 ms);
it is also well under the 60 second counter interval.

### What a counted record is, and where its count is read

A counted record is not dropped.
It is appended to `matches.jsonl` with its verdict,
its `reason`,
`"screen":"counted"`,
and `screenWhy`,
the sentence naming the fact that kept the screen.
The watcher also says it on its own journal,
where the line begins `SYMPTOM-COUNTED`.

The count is read in the since-boot answer:

```bash
# Every finding since the boot began, counted by tier, kind and what the screen did with it.
pants --no-pantsd export-codegen //package/hardware-error/watch:since-boot
```

Its `findings since the boot began` block holds one line per group,
with the counted ones marked,
so fifty process aborts read as one line,
`50 observed fatal-signal (counted, not shown)`,
rather than as fifty notifications;
each of the fifty is listed under it with its own line.
The closing sentence gives the three numbers:
lines of hard evidence,
symptoms shown on the screen,
and symptoms counted and not shown,
with the path of the log that holds them.

A record the watcher wrote before it kept this answer carries no `screen` field,
and is read as what it was:
shown at the urgency its verdict takes.

## Reset and freeze detection

The watcher writes `heartbeat.json` every 30 seconds,
holding the boot id it runs in,
the time,
and the uptime at that moment.
The next start reads it,
reads the last 40 records of the previous boot from the journal twice when the first read holds no shutdown marker,
and says one of five things:

- `first-run`:
  no heartbeat yet,
  so a reset before the watcher was installed cannot be dated;
- `same-boot`:
  the watcher restarted inside this boot,
  and the start time is the gap;
- `previous-boot-clean`:
  the previous boot ended with `systemd-shutdown[1]:` and `Journal stopped`;
- `previous-boot-undetermined`:
  the previous boot's last records hold neither marker,
  so whether it ended cleanly could not be judged;
  the watcher records an observed symptom named `previous-boot-tail-without-shutdown-writer`,
  never an attested reset,
  and the heartbeat still dates the last moment it was watched;
- `previous-boot-unknown`:
  the journal no longer holds the previous boot,
  so only the heartbeat dates it.

A tail without the shutdown marker is not proof of a reset.
On 2026-12-15 this machine rebooted in order,
and its previous boot's journal ended with `systemd-shutdown[1]:` and `Journal stopped`,
but the watcher's read at 07:02 returned a short tail whose last line was a Wi-Fi driver's timeout;
by 10:18 the journal returned the shutdown lines (issue 6967).
A read that stops short cannot tell an orderly boot from an unclean one,
so the watcher attests no reset from it.
A real reset still leaves an observed symptom in `matches.jsonl` and dates the gap from the heartbeat.

`pants --no-pantsd export-codegen //package/hardware-error/watch:since-boot` checks the previous boot's journal again whenever a
recorded reset line falls since this boot began.
Once the journal returns `systemd-shutdown[1]:` or `Journal stopped` for that boot,
the answer says the line is no longer counted,
leaves it out of the count and of the exit status,
and prints one sentence saying how many recorded reset lines were superseded.
The line itself stays in `matches.jsonl` as the record of what the watcher saw at that start.
When the journal no longer holds that boot,
or its tail still lacks the shutdown marker,
the line stays counted because nothing returned can confirm the clean ending.

The window the heartbeat cannot explain is half a minute of work plus the write itself;
a machine frozen for longer than that leaves a gap the start reports with the verdict it reached.

On this machine on 2026-11-29,
boot -1 ended at 05:18:34 with `Sending SIGTERM to remaining processes...` followed by `Journal stopped`,
and boot 0 began at 05:19:17,
so a start today would say `previous-boot-clean` and name that 43 second gap as an ordinary shutdown.

## Anything so far?

```bash
# Reads the state the watcher left and every counter now; writes nothing.
pants --no-pantsd export-codegen //package/hardware-error/watch:since-boot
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
so a script reads the answer without parsing the text;
a recorded reset line the previous boot's clean ending supersedes is not counted and does not set the status.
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

The watcher needs one built file in the checkout the unit runs from,
the notification package's library.
Build it there before the first start,
and again after a change to the notification crates:

```bash
# From the checkout the unit runs from.
pants --no-pantsd export-codegen //package/desktop-notification/core:build
```

A watcher that is already running takes up new source,
and a rebuilt library,
at its next start (`systemctl --user restart hardware-error-watch.service`).
Without the library it watches and records as before,
and each notification is said on its journal as `NOTIFY-FAILED library-unavailable`.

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
  so it starts the file just copied with every drop-in beside it.
  That holds while the manager holds no unit of that name,
  which is the case here because the `stop` above ended the transient unit of the same name
  ([the `NeedDaemonReload` record][needdaemonreload]).
  For a unit the manager does hold,
  `start` and `restart` run the definition it loaded,
  and the file on disk waits for a reload.

[needdaemonreload]: doc/troubleshooting/systemctl-start-warns-that-a-unit-changed-on-disk-after-an-enable-set-needdaemonreload-manager-wide.md

`systemctl` says that its copy is stale when a drop-in was added while a unit of that name was loaded.
The line is `warn_unit_file_changed` in systemctl's own source (`src/systemctl/systemctl-util.c` in systemd),
which `start` prints when the unit's `NeedDaemonReload` property is set;
for this unit it reads:

```text
Warning: The unit file, source configuration file or drop-ins of hardware-error-watch.service changed on disk. Run 'systemctl --user daemon-reload' to reload units.
```

The warning is right that the manager's own copy is stale,
and wrong to leave the reader doubting the unit that runs:
`start` reads the file and the drop-ins from disk when the manager holds no unit of that name,
as `doc/runbook/hardware-error-watch-on-this-machine.md` records for the install of 2026-11-29,
where the unit that started carried a drop-in added while a unit of that name was loaded.
The property is not a fact about this unit alone:
any `enable`,
`disable` or `mask` that changed a symlink sets it for every loaded unit on the manager
until the next reload,
so this unit's warning can stand with its files untouched
([the `NeedDaemonReload` record][needdaemonreload]).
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

`pants --no-pantsd export-codegen //package/hardware-error/watch:check.installed-unit` compares the installed file with the one in
`systemd/` and fails,
naming both paths,
when they differ or when the installed file is a link,
and it prints the three commands above and the `show` line to confirm the running unit.

## What it cannot see

Each entry is measured on this machine;
the source document names the kernel page or command behind it.

- The kernel ring buffer without the optional command:
  `dmesg_restrict` is 1,
  so an account's `dmesg` answers `read kernel buffer failed: Operation not permitted`.
  The watcher reads the buffer only through the command the unit names
  (`HARDWARE_ERROR_WATCH_KERNEL_BUFFER_COMMAND`,
  `sudo --non-interactive dmesg --color=never` on this workstation),
  at every start and every counter pass;
  without that command it sees no line the journal never stored.
  The journal holds the kernel's lines from about twenty seconds after userspace starts onward,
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
- The ZFS pool's deeper counters and event log:
  `/dev/zfs` is readable and writable by every account on this workstation and `zpool status -x` answers an account,
  so the watcher reads the pool's health line at every counter pass (see "Pool health and Btrfs error counts").
  It does not decode the pool's event log or per-vdev counters;
  those go through an optional command.
  The watcher also reads the pool's kernel log lines and `/proc/spl/kstat/zfs/`,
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

The kernel-buffer command runs at every start and every counter pass;
the drive and pool commands run once at every start.
Whose output is read is decided by the file the command names,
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
At its first notification the watcher loads the notification library,
and Node prints one `ExperimentalWarning` for it on the unit's journal.
In three runs on rented machines on 2026-12-25,
over a log of 5,785 findings,
the process held between 103 and 107 MiB,
of which loading the library added about 2 MiB.

The watcher does the whole watch itself:
its counter pass reads the interrupt rows,
the machine-check counters,
the PCIe AER counters,
the kernel's ring buffer through the command the unit names,
the pool health line and the Btrfs error counts.
No second unit is shipped,
because the installed watcher already returns after a boot with no session starting it,
and leaving a transient or second unit outside the installed unit's lifecycle is what let the poll go unrun for three
hours on 2026-12-15 (issue 6968).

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
  every 60 seconds,
  including the kernel's ring buffer through its optional command,
  the pool health line and the Btrfs error counts;
  a counter does not depend on what the journal kept,
  so the poll is what still sees an error the retention dropped.
- Kernel-buffer command:
  a 10 second deadline at every start and counter pass;
  the command is killed when it passes the deadline,
  the failure is said once,
  and the next pass tries again.
- Heartbeat:
  every 30 seconds,
  which bounds the window a freeze leaves unexplained.
- Remembered findings:
  every one the log holds,
  so a start records and sends none of them again.
- Notifications waiting behind the one being posted:
  200 of each urgency;
  the most shown findings within any minute of this machine's log on 2026-12-25 was 180.
- Shown line:
  200 characters in the journal and in the state,
  400 in a notification body.

## Tests

```bash
pants --no-pantsd export-codegen //package/hardware-error/watch:test.unit
pants --no-pantsd export-codegen //package/hardware-error/watch:lint.types
pants --no-pantsd export-codegen //package/hardware-error/watch:lint.oxlint
```

The tests feed recorded text through the same readers the watcher runs,
inject a disposable home and a disposable state folder,
and never write under the real `~/.local/state` or put a notification on this machine's screen:
what posts a notification is passed in,
and the tests pass a collector,
except the one that runs `src/bin/watch.ts` itself on a private bus.

`src/watcher-posts-its-findings-on-a-private-bus.unit.test.ts` starts that entry point with a disposable home,
data and config folder,
a stand-in journalctl and a recorded host,
on a bus of the test's own with a recording notification service,
and reads what was posted:
the channel,
urgency and words of hard evidence and of a symptom,
the two channels as Plasma would find them,
nothing for a counted finding or one the log already holds,
the reason said when no bus answers,
and the process's memory.
It needs `dbus-daemon` and Cargo,
which builds the notification package's recording service.

The two controls of a log that refuses the write,
in `src/recorder.unit.test.ts` and `src/watch.unit.test.ts`,
need a user that file permissions bind:
as root the write goes through and they fail.
A rented machine runs commands as root,
so the suite runs there under
`setpriv --bounding-set=-dac_override,-dac_read_search --inh-caps=-dac_override,-dac_read_search`.
`src/notification-queue.unit.test.ts` holds the queue's controls:
one post at a time,
hard evidence first,
a full queue and an ending watch,
and a burst recorded while a post is unanswered.

Two of them control paths no reading of a file can reach.
`src/watch-stop.unit.test.ts` starts `src/fixtures/watcher-as-a-child.ts` as a process of its own,
sends that process `SIGTERM`,
and reads the last line it logged and the status it exited with;
it ends the process it started on every path,
including a failed assertion.
`src/watch.unit.test.ts` runs the watcher over a state folder whose `matches.jsonl` refuses the write,
with a finding from each reader,
and reads the `RECORD-FAILED` lines and the heartbeat the run goes on writing.

The screen's rule has controls of its own,
red before it was written:
`src/screen.unit.test.ts` holds one case per recorded shape the rule meets,
which are shown,
which are counted and not shown,
and the two facts each counted record's reason has to name;
`src/recorder.unit.test.ts` shows that a counted finding reaches the log and never the notifier,
and that a shown one reaches both;
`src/watch.unit.test.ts` runs the watcher over a container test's abort,
the `strace` a test aborts,
and the owner's own browser's abort,
and reads no notification at all and three counted records in the log;
`src/since-boot.unit.test.ts` reads the count the owner is left with,
its `(counted, not shown)` marking,
and the closing sentence that gives the number and the log's path.

The kernel buffer at every counter pass has controls red before issue 6970 was fixed,
in `src/kernel-buffer.unit.test.ts`:
a running watcher given a buffer line only the buffer holds records it at its next counter pass with no restart;
two kernel stamps of one text stay two findings;
a restart inside the boot does not record the buffer's lines again;
a line the journal and the buffer both hold stays one finding when the buffer line arrives at a later pass;
and a buffer command that never exits is ended at its deadline,
the rising counter is recorded before it,
the failure is said once,
and a later pass reads the buffer.
The stand-in command in `src/fixtures/kernel-buffer-stand-in.ts` says it is a stand-in,
and no claim about `dmesg` rests on it.

The reset verdict has controls red before issue 6967 was fixed:
`src/watch.unit.test.ts` gives the watcher a previous boot whose journal returns a short tail first and the
shutdown lines on a later read,
and asserts the start reads them and records no attested reset;
it also gives a tail that never holds the shutdown writer,
and asserts the start says it could not judge and records an observed symptom and no attested reset;
`src/since-boot.unit.test.ts` holds a recorded reset line and a journal that now returns the clean ending,
and asserts the answer stops counting it,
while a journal still holding a short tail keeps counting it.

The records are either captured from this machine's journal on 2026-11-29 or written the way the kernel source named in `src/classify.ts` and the systemd source named in `src/fixtures/journal-lines.ts` writes them,
and each stand-in says so where it is defined.

`src/pstore-record.unit.test.ts` feeds a stand-in systemd-pstore journal line,
shaped from systemd v262's `src/pstore/pstore.c` and `src/libsystemd/sd-journal/journal-send.c` and defined in
`src/fixtures/systemd-pstore-journal-entry.ts`,
through the journal parser,
the classifier,
the finding recorder and the source survey.
It was red before the reader existed:
`parseJournalLine` lost `SYSLOG_IDENTIFIER` and `FILE`,
`classifyRecord` answered the entry as nothing,
`handleJournalRecord` recorded no finding,
and `surveySources` named `pstore` as root-only.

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

The round that keeps a test's aborts off the screen and counts them instead
changed what a fatal signal does with the screen
and left every other kind of finding as it was.
It ran the package's unit tests and both linters,
and rendered this file;
it installed nothing,
started no unit,
restarted no unit,
read neither the installed unit's state folder nor its journal,
and put no notification on this machine's screen:
the notifier its controls pass is a collector.

The round for issue 6967 stopped attesting a reset from a previous-boot tail that holds no shutdown writer.
That tail is now a `previous-boot-undetermined` verdict and an observed symptom,
the start reads the tail once more before judging it,
and `since-boot` stops counting a recorded reset line once the journal shows the clean ending.
It ran the package's unit tests and both linters,
rendered this file,
read the watcher's own state folder and journal without writing to either,
installed nothing,
started no unit,
restarted no unit,
and put no notification on this machine's screen:
the notifier its controls pass is a collector.
Unapproved and non-final.

The round for issue 6968 gave the installed watcher's counter pass the pool health line and the Btrfs error counts,
so one installed unit does all of the watch and no transient unit has to be started after a reboot.
It ran the package's unit tests and linters,
rendered this file and the runbook,
installed nothing,
started no unit,
restarted no unit,
and put no notification on this machine's screen:
the notifier its controls pass is a collector.
The `/dev/zfs` and `zpool status -x` account-readable facts are from the runbook's measurement,
and the controls use a stand-in command and a recorded `/sys/fs/btrfs` tree.
Unapproved and non-final.

A follow-up round passed over `/sys/fs/btrfs/features`,
which is not a file system,
and reads each Btrfs file system separately so one unreadable file system never hides another's reading.
It ran the package's unit tests and linters,
read the workstation's `/sys/fs/btrfs` entries and `error_stats` files without writing the identifier anywhere,
installed nothing,
started no unit,
restarted no unit,
and put no notification on this machine's screen.
Unapproved and non-final.

The round for issue 6970 made the watcher read the kernel's ring buffer at every start and every counter pass,
under a 10 second deadline,
so a line journald never stored is recorded within one pass with no restart.
It ran the package's unit tests and both linters,
rendered this file and the runbook,
and measured the tests' stand-in buffer command in ten runs (worst 67.6 ms);
it installed nothing,
started no unit,
restarted no unit,
read neither the installed unit's state folder nor its journal,
put no notification on this machine's screen,
and ran no `sudo`,
so the real buffer command's cost and the installed restart remain for the coordinating session.
Unapproved and non-final.

The round that reads pstore records from the system journal made the watcher read the journal records
`systemd-pstore.service` writes for every pstore file at boot,
including the `FILE` contents,
and report each as an observed `pstore-record` finding;
it also removed pstore from the sources it cannot read and the probe of root-only `/sys/fs/pstore`.
It ran the package's unit tests and both linters and rendered this file and
`doc/sources-of-cpu-and-memory-error-signs.md`;
the pstore fixture is a stand-in in the shape systemd v262's source builds,
because this machine has had no pstore record since the service was enabled.
It installed nothing,
started no unit,
changed no journal setting,
ran no `sudo`,
and put no notification on this machine's screen:
the notifier its controls pass is a collector.
Unapproved and non-final.

The round that moved the watcher off `notify-send` connected its notifications,
gave them the two channels,
and made a start remember every finding the log holds.
On rented machines it ran the package's unit tests,
type check and linter,
and the `BUILD` tests of `package/monorepo-task/pants-build`.
The test of `src/bin/watch.ts` on a private bus failed before the change,
passes after it,
and failed again with a start that remembers only the last 1000 lines of the log.
It installed nothing,
started no unit,
restarted no unit,
and put no notification on this machine's screen,
so how the two channels look on this machine's Plasma is not seen.
Unapproved and non-final.
