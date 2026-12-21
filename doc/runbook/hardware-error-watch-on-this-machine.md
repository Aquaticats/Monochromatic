# Hardware error watch on this machine

This runbook records what watches this machine for CPU and memory errors,
what it can and cannot see,
and how to start it again after a reboot.
Unapproved and non-final:
written by the coordinating session of the Git wrapper work on 2026-11-29,
checked by the positive controls it names and by nobody else.

## Why it exists

The owner changed the firmware settings on 2026-11-29 and wrote:

> I've changed my BIOS config.
> If you see (or see signs,
> or can monitor) CPU and memory errors,
> tell me.

and,
once a first watcher ran:

> Also your hardware error monitoring thingy could be made more comprehensive.

## What this machine can report

Each line is a command's output of 2026-11-29.

- The CPU is an AMD Ryzen 9 7950X with 32 threads,
  and the kernel's log holds `MCE: In-kernel MCE decoding enabled.`,
  so a machine check is logged decoded.
- The memory is two 32 GiB DDR5 modules whose firmware table says `Error Correction Type: None`.
  The kernel registers no EDAC memory controller,
  so a memory error is seen only by a symptom:
  a process that faults,
  a compiler that crashes,
  a kernel oops,
  or a checksum a file system catches.
  An error that crashes nothing and trips no checksum is not seen at all.
- `/proc/sys/kernel/dmesg_restrict` is 1,
  so the kernel's own buffer is root's to read,
  and the account reads the kernel's lines through `journalctl --system`.
- The system journal is capped at 50M by `/usr/lib/systemd/journald.conf.d/00-journal-size.conf`,
  and this boot's kernel lines in it begin about twenty seconds after userspace began.
  Early boot was therefore read once by hand with `sudo dmesg`.
  Why the journal starts late is an open task of the same session.
- `rasdaemon` is not in this machine's package database,
  and no `mcelog` or `edac-utils` is installed.
- `memtester` `4.7.1` and `memtest86+-efi` `9.00` are in the package database and not installed.
  No memory or CPU stress test was run:
  `AGENTS.md` bans synthetic host load,
  and the owner,
  asked on 2026-11-29 whether one test is an exception,
  answered "Neither - I would do real memory test runs myself."
  So no tester is installed by a session,
  and the owner's own runs are the only memory test.

## What runs now

Two transient user units,
neither of which survives a reboot.
Both append to `~/.local/state/hardware-error-watch/matches.log`
and send one critical desktop notification for each line they append.

`hardware-error-watch.service` follows the system journal for one case-insensitive pattern.
It was shown to fire by a test line at 2026-11-29T05:28:58-05:00,
which the owner confirmed seeing on the desktop.
A second test line at 2026-11-29T06:23:46-05:00 reached the log again,
after two whole gates and the start of nineteen rounds,
so the empty log across that hour was a follower that was reading.

`hardware-error-watch-counters.service`,
started at 2026-11-29T05:53:07-05:00,
reads once a minute:
the `MCE`,
`THR` and `DFR` rows of `/proc/interrupts` summed over the CPUs,
the first line of `zpool status -x`,
and every non-zero line of `/sys/fs/btrfs/*/devinfo/*/error_stats`.
It reports a first reading that is not clean and every later change.
Its comparison was shown to report three planted earlier states
(a machine check counted,
a pool named as unhealthy,
a Btrfs corruption counted) and to stay silent on the live one.

## What was read by hand, and when

- At about 05:27 on 2026-11-29,
  some eight minutes after the boot:
  no machine-check,
  hardware-error or EDAC line in `sudo dmesg` beyond the two that announce the decoders;
  no core dump this boot;
  `zpool status -x` answered that all pools are healthy;
  `btrfs device stats /var/mnt/encrypted` was all zero.
- Between 05:38:51 and 05:46:08:
  the interrupt rows `NMI`,
  `MCE`,
  `THR`,
  `DFR` and `TRM` summed to 0 each,
  and `MCP`,
  the periodic poll that finds nothing,
  to 160.
- The Git wrapper's whole container gate ran under the new settings from 05:29:51 to 05:50:13:
  `12931 tests run: 12930 passed (6 slow), 1 failed, 52 skipped`.
  Its one failure is a control that asked for a machine identifier the gate's container does not have,
  which is a defect of the control and no sign of the hardware.
  The watch's log was empty when the gate ended,
  so the tests that abort on purpose inside containers did not trip its pattern.

## Start it again after a reboot

Each unit runs one shell text.
The two texts are quoted here as the service manager printed them for the running units
(`systemctl --user show <unit> --property=ExecStart`) on 2026-11-29.
Save each to a file of its own and start it as the account,
from any folder;
neither needs `systemctl --user daemon-reload`.

```sh
# doc/runbook/hardware-error-watch-on-this-machine.md: start one of the two units from its saved text
mkdir --parents "$HOME/.local/state/hardware-error-watch"
systemd-run --user --unit=<the unit's name without .service> --collect --expand-environment=no \
  --property=Restart=always --property=MemoryMax=256M --property=CPUQuota=20% \
  --setenv=PATH="$PATH" --setenv=HOME="$HOME" /usr/bin/bash -c "$(cat <the file that holds its text>)"
```

The text of `hardware-error-watch`,
the journal follower:

```sh
# doc/runbook/hardware-error-watch-on-this-machine.md: the journal follower's text, one line
journalctl --system --follow --lines=0 --output=short-iso | grep --line-buffered --ignore-case --extended-regexp "mce: |machine check|hardware error|edac|segfault at|general protection fault|traps: |invalid opcode|illegal instruction|internal compiler error|BUG: |oops|kernel panic|soft lockup|hard lockup|rcu.*stall|watchdog: |dumped core|class=(checksum|data|io)|csum failed|btrfs (error|critical)|zfs has detected" | grep --line-buffered --invert-match --extended-regexp " sudo\[[0-9]+\]: | systemd\[[0-9]+\]: hardware-error-watch" | while IFS= read -r line; do printf "%s\n" "$line" >> $HOME/.local/state/hardware-error-watch/matches.log; notify-send --urgency=critical --app-name="Hardware error watch" "Possible CPU or memory error" "${line:0:400}"; done
```

The text of `hardware-error-watch-counters`,
the counter poll:

```sh
# doc/runbook/hardware-error-watch-on-this-machine.md: the counter poll's text, one line
log=$HOME/.local/state/hardware-error-watch/matches.log; clean="THR:0 DFR:0 MCE:0 | all pools are healthy | "; previous=""; while :; do counters=$(awk '$1 ~ /^(MCE|THR|DFR):$/ { s=0; for (i=2;i<=NF;i++) if ($i ~ /^[0-9]+$/) s+=$i; printf "%s%s ", $1, s }' /proc/interrupts); pool=$(zpool status -x 2>&1 | head --lines=1); btrfs=$(cat /sys/fs/btrfs/*/devinfo/*/error_stats 2>/dev/null | awk '$2 != 0' | tr "\n" " "); state="$counters| $pool | $btrfs"; if [ -z "$previous" ]; then if [ "$state" != "$clean" ]; then line="$(date --iso-8601=seconds) counter poll: not clean at its start: [$state]"; printf "%s\n" "$line" >> "$log"; notify-send --urgency=critical --app-name="Hardware error watch" "Hardware counters not clean" "${line:0:400}"; fi; elif [ "$state" != "$previous" ]; then line="$(date --iso-8601=seconds) counter poll: changed from [$previous] to [$state]"; printf "%s\n" "$line" >> "$log"; notify-send --urgency=critical --app-name="Hardware error watch" "Hardware counters changed" "${line:0:400}"; fi; previous="$state"; sleep 60; done
```

After a reboot,
read `sudo dmesg` once for the follower's pattern before trusting the journal,
because the journal misses early boot.

## The repository's watcher, installed 2026-11-29T13:04:06-05:00

Unapproved and non-final.
Written 2026-11-29T13:05:10-05:00 by the session that installed it.

`package/hardware-error/watch` is the watcher as code of this repository,
with tests;
its README says what it reads,
what it cannot see,
and how hard evidence is told from a symptom.
Its round installed nothing.
The coordinating session read the round's report whole,
merged it,
and installed it:

```sh
# doc/runbook/hardware-error-watch-on-this-machine.md: the install as it ran, with no reload of the service manager
install -D --mode=644 package/hardware-error/watch/systemd/hardware-error-watch.service \
  "$HOME/.config/systemd/user/hardware-error-watch.service"
systemctl --user stop hardware-error-watch.service
systemctl --user enable --no-reload hardware-error-watch.service
systemctl --user start hardware-error-watch.service
```

The `stop` ends the first watcher's journal follower,
a transient unit of the same name,
which the new unit replaces.
`enable --no-reload` only makes the link under `default.target.wants`,
so the unit starts by itself at the next boot,
and `start` loaded the new file without `systemctl --user daemon-reload`.
`systemctl` printed that the unit's files had changed on disk and named `daemon-reload`;
the unit that started is the installed file with its drop-in all the same
(`systemctl --user show hardware-error-watch.service --property=FragmentPath,DropInPaths`).

One drop-in,
`~/.config/systemd/user/hardware-error-watch.service.d/kernel-buffer-through-sudo.conf`,
gives it the kernel ring buffer,
which is root-only here:
`HARDWARE_ERROR_WATCH_KERNEL_BUFFER_COMMAND=sudo --non-interactive dmesg --color=never`.
The watcher runs that once at every start,
which covers the first seconds of a boot the journal misses.
The drive and pool commands are not given:
the watcher records their whole output as a finding at every start,
which no rule reads.

What still runs from the first watcher:
`hardware-error-watch-counters`,
the counter poll,
because it reads the pools' health at every pass and the new watcher reads a pool only at a start.
After a reboot it is started again from its text in "Start it again after a reboot";
the journal follower's text there is history.

What the first start recorded,
read from `~/.local/state/hardware-error-watch/matches.jsonl` and from
`mise run //package/hardware-error/watch:since-boot` (exit 1,
because something was recorded):
no line of hard evidence,
and 126 symptoms.
124 are `fatal-signal`,
processes of the containers' account ended by an abort signal,
which is what the Git wrapper's tests that abort on purpose leave.
Two are `stall`,
both the one kernel line `clocksource: Watchdog remote CPU 2 read timed out` of 2026-11-29T06:01:25-05:00,
once from the journal and once from the kernel buffer.
`MCE`,
`THR` and `DFR` were 0 at the start.
`mise run //package/hardware-error/watch:check:installed-unit` answers that the installed unit is a copy of the repository's.

Two defects of the watcher seen at that start,
both for a round:
its `SOURCES-NOT-GIVEN` line names `kernel-buffer` although a command for it was given and ran,
and one kernel line read from both the journal and the buffer is recorded twice.

## The watcher restarted on its merged fixes, 2026-11-29T17:22:59-05:00

Unapproved and non-final.
Written 2026-11-29T18:02:25-05:00 by the session that ran it.

The round that fixed the watcher's sources line,
its doubled kernel line,
its stop control and its refused append merged into `main` as `c2620bcc48`.
The installed unit file was already the repository's
(`cmp` of `package/hardware-error/watch/systemd/hardware-error-watch.service` against
`~/.config/systemd/user/hardware-error-watch.service` answered equal),
so the one step was:

```sh
systemctl --user restart hardware-error-watch.service
```

`systemctl` printed its warning that the unit's files changed on disk;
the package's README says what that warning leaves true.
The old process logged `WATCHER-STOPPED received SIGTERM; nothing is watching until it restarts`,
and the new one's first lines read:

```text
SOURCES-READ journal-kernel,journal-coredump,interrupts,machine-check-sysfs,pcie-aer,reset-heartbeat,kernel-buffer,acpi-error-tables
SOURCES-NOT-GIVEN drive-error-log,zfs-pool-errors
SOURCES-ABSENT edac,mcelog-device,rasdaemon
SOURCES-NOT-PERMITTED pstore
RESET same-boot: the watcher restarted inside boot ...: its last heartbeat was 2026-11-29T22:22:55.344Z, 4 s before the restart
```

So `kernel-buffer` is now named as read,
which the drop-in's `sudo --non-interactive dmesg` gives it,
and the sources it lacks are the two it was given no command for.
`matches.jsonl` held 127 lines after the restart,
none with `"verdict":"attested"`:
the restart's look back added no line for a kernel record it already held.

## The watcher restarted on the rule for what takes the screen, 2026-11-29T18:41:11-05:00

The round that wrote the rule merged as `1d933464f2`,
and `systemctl --user restart hardware-error-watch.service` ran at 18:41:11;
the unit was `active` six seconds later,
and its log held 177 records before and after.
Its own lines after the start named the same sources as the start of 17:22:59,
and `RESET same-boot`.

From this start on,
a process's fatal signal is shown only when the signal is one a hardware exception delivers
and the account is below this machine's subordinate range;
every other one is counted,
written with `"screen":"counted"`,
and said on the unit's journal as `SYMPTOM-COUNTED`
(`package/hardware-error/watch/README.md`,
"What is shown and what is only counted").
The count is read with `mise run //package/hardware-error/watch:since-boot`.
The rule is a pick with the owner's veto open
(`doc/handover/questions-for-the-owner.md`,
"Veto open:
what the hardware-error watcher shows of a process's fatal signal").

Read at 2026-11-29T19:02:40-05:00,
while the wrapper's gate that started at 18:42:59 ran:
the log held 225 records,
48 more than at the restart,
and every one of the 48 carries `"screen":"counted"`;
none carries `normal` or `critical`,
and no record is hard evidence.
The unit's journal since the restart holds 48 `SYMPTOM-COUNTED` lines and no `SYMPTOM` line,
so nothing was handed to the notifier.

## Read after the boot of 2026-12-15T07:01:25-05:00

Read at 2026-12-15T10:16:28-05:00 by the Claude Code session that installed the watcher.
Unapproved and non-final.

`hardware-error-watch.service` came back by itself at 07:01:59,
as its installed unit file makes it.
`mise run //package/hardware-error/watch:since-boot` exited 1 with one line of hard evidence and no symptom:
`attested reset-without-clean-shutdown`.
The watcher's last heartbeat of the boot before was at 07:00:35,
and it read a Wi-Fi driver's timeout as that boot's last journal line.

That line is false,
and this paragraph corrects the first writing of this section,
which took the watcher's word.
Read between 2026-12-15T10:18:45-05:00 and 2026-12-15T10:21:39-05:00 with `journalctl --boot=-1`,
the boot before ends as a clean shutdown ends:
`systemd-logind` logged a reboot requested through `systemctl` at 07:00:32,
`systemd-shutdown[1]` logged "Sending SIGTERM to remaining processes..." at 07:01:01,
and the last line is `Journal stopped` at 07:01:01.
So the machine was rebooted in order,
and the watcher's read of that boot's last lines came back short at its start at 07:02:00.
At that time journald was storing no system entry for the new boot
(`doc/troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md`).
Why the read came back short is not traced.
The defect is issue 6967.

No counter moved between the boot and the reading:
`MCE`,
`THR` and `DFR` stayed 0,
every one of the 228 machine-check block counters stayed 0,
and so did every PCIe corrected,
non-fatal and fatal count.
`MCP`,
the periodic poll,
went from 32 to 1152.
`zpool status -x` answered that all pools are healthy.
The sources it read included the kernel's buffer.
It could not read `pstore`,
which is where a crashed kernel's record would stand,
and that folder is readable as root.

The counter poll did not come back,
because it is still a transient unit.
It was started again at 10:16:28 from its text in "Start it again after a reboot",
with `--slice=agent-work.slice`,
`--property=MemorySwapMax=256M`,
`--property=TasksMax=64` and `--property=IOWeight=1` added to that section's command.
It is active and has written nothing,
so its first reading was clean.
It still needs a unit file of its own to return after a boot.

## The watcher restarted on the fix for issue 6967, 2026-12-15T14:43:05-05:00

Written at 2026-12-15T14:44:15-05:00 by the Claude Code session that merged the fix.
Unapproved and non-final.

The owner,
asked on 2026-12-15 in the question tool whether to merge the round's fix and then make an ending that could not be judged stay on screen,
to merge it as it is,
or to leave `main` as it is,
answered:
"Merge as it is,
because KDE notification center doesn't really lose notifications."
The branch merged as `5284fe34db`.
`mise run //package/hardware-error/watch:lint:types` and `check:installed-unit` exited 0 on the merged tree.
The session ran no test suite:
the round's report names the unit suite,
and `main` had not changed under the package since the branch began.

Read at 2026-12-15T14:42:42-05:00,
before the restart,
`mise run //package/hardware-error/watch:since-boot` from the merged source said
"the previous boot's journal now ends with systemd's shutdown writer,
so 1 recorded reset line is no longer counted".
It exited 1 on 43 findings,
every one an `observed fatal-signal (counted, not shown)`:
processes ended by `SIGABRT` or `SIGQUIT`,
37 under a rootless container's account and 6 under the owner's.
`MCE`,
`THR` and `DFR` read 0,
unchanged since the start.

`systemctl --user restart hardware-error-watch.service` ran at 14:43:05,
and the unit was `active` with `Result=success` in the same second.
Its own lines named the same sources as the start of 07:01:59,
and `RESET same-boot`.
The counter poll stayed `active`.

### A stall the journal never held, found at this start

At this start the watcher read the kernel's buffer and recorded one symptom it had not held:
`clocksource: Watchdog remote CPU 2 read timed out`,
of kind `stall`,
shown at `normal` urgency.
Its kernel stamp is 6743.67 seconds after the boot began,
which is 2026-12-15T08:53:48-05:00.
That is inside the time journald stored no system entry,
from 07:01:58 to 09:20:56
(`doc/troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md`),
so the journal the watcher follows never held the line:
`journalctl --boot=0 --dmesg` held no line naming the clocksource at 2026-12-15T14:44:15-05:00.
The watcher reads the kernel's buffer only at its own start (`src/start-reads.ts`),
so nothing showed the line for 5 hours 49 minutes,
until this restart.

The log holds the same line for the same CPU from the boot of 2026-11-29,
with a kernel stamp of 2550.38 seconds.
What kept CPU 2 from answering the read is not traced for either day.
The gap that hid the line is issue 6970.
What the line means is in
[its troubleshooting record](../troubleshooting/linux-clocksource-watchdog-remote-cpu-read-timed-out-is-a-50-microsecond-handshake-miss.md):
CPU 2 answered the clocksource watchdog's handshake with the boot CPU later than 50 microseconds,
which the kernel logs at info level,
once per boot,
and then tries again.

## The pool health and Btrfs reads move into the installed watcher, 2026-12-15T15:05:16-05:00

Unapproved and non-final.
Written 2026-12-15T15:05:16-05:00 for the session that merges issue 6968's branch.
The older sections stay as the record they are.

The installed watcher's counter pass now reads the first line of `zpool status -x` and every non-zero line
of the `error_stats` file under each Btrfs file system's `devinfo` folder at every pass,
beside the interrupt rows,
machine-check block counters and PCIe AER counters.
A folder under `/sys/fs/btrfs` is a file system only when it holds a `devinfo` folder;
`/sys/fs/btrfs/features` (and `debug` with `CONFIG_BTRFS_DEBUG`) is an attribute group the kernel puts beside
the per-file-system folders and is passed over silently (`fs/btrfs/sysfs.c`,
v7.3.8).
Each file system is read and compared on its own,
so one unreadable file system never hides another's reading,
and messages call it `the file system` without writing the private identifier anywhere.
So the transient `hardware-error-watch-counters.service` is no longer needed,
and after a boot the one installed unit does all of the watch with no person or session starting anything.
The counter findings are recorded before the pool and Btrfs reads run,
and `zpool status -x` has a 10 second deadline:
when a pool command does not return in that time,
the pass ends it,
says once that the pool did not answer within 10 s,
keeps the last readable pool line as baseline,
and the next pass tries again.
The bound rests on ten runs of `zpool status -x` on this workstation on 2026-12-15,
each printing `all pools are healthy` and exiting 0,
taking 6,
6,
7,
7,
7,
7,
7,
7,
7,
7 ms (worst 7 ms),
so 10 s is about 1,400 times the worst measured run and under the 60 second pass interval.

What a session on this workstation must do once the branch is merged into `main`:

1.  Stop the transient counter poll and confirm it is gone:
   `systemctl --user stop hardware-error-watch-counters.service`
   and `systemctl --user --no-ask-password status hardware-error-watch-counters.service`,
   which reports the unit as not found or inactive.
2.  Confirm the installed unit file is still the repository's copy:
   `pants --no-pantsd export-codegen //package/hardware-error/watch:check.installed-unit`.
   The unit file itself did not change in this round.
3.  Restart the installed watcher so it runs the merged source from the main checkout:
   `systemctl --user restart hardware-error-watch.service`.
4.  Read the start's own lines:
   `journalctl --user --unit hardware-error-watch.service --lines 40 --no-pager`.
   `SOURCES-READ` names `zfs-pool-health,btrfs-error-stats` beside the other sources,
   and no `SOURCES-FAILED` line names either of them.
   A source the watcher could not read there would be said once as `SOURCES-FAILED zfs-pool-health` or
   `SOURCES-FAILED btrfs-error-stats` with its reason,
    and is never read as clean;
    a `zpool status -x` that did not return says `it did not answer within 10 s; it was ended`.
5.  After at least one counter pass (a minute),
    confirm the live readings in `~/.local/state/hardware-error-watch/state.json`:
   `lastCounters.poolHealth.lastLine` reads `all pools are healthy` and
   `lastCounters.btrfsErrorStats.fileSystems` has an entry with `lastNonZero` reading an empty string and no
   `unreadable` field (the workstation's `features` folder is passed over,
    not reported as failed).
   `pants --no-pantsd export-codegen //package/hardware-error/watch:since-boot` lists both sources.
   A first reading that is not clean,
    or any later change,
    is recorded in `matches.jsonl` and shown as hard evidence like the watcher's other findings.

Nothing in this round starts,
stops or restarts a unit,
and no session has run these steps yet.

## The Btrfs read works and the transient poll is stopped, 2026-12-15T16:09:07-05:00

The branch's first merge read the kernel's `features` folder as a file system,
so the start of 2026-12-15T15:24:55-05:00 printed `SOURCES-FAILED btrfs-error-stats`.
The branch's third commit,
merged at 2026-12-15T15:47:55-05:00,
passes over a folder without `devinfo`.

Read by the session after the restart of 2026-12-15T15:56:05-05:00:
`SOURCES-READ` names `zfs-pool-health` and `btrfs-error-stats`,
no `SOURCES-FAILED` line followed,
and `state.json` of 16:08:05 holds `all pools are healthy`
and one Btrfs file system with no non-zero error line.
On the merged tree `test:unit`,
`lint`,
`lint:types` and `check:installed-unit` each exited 0.

`hardware-error-watch-counters.service` was then stopped at 2026-12-15T16:08:34-05:00,
and `hardware-error-watch.service` is the one unit that remains.
The start after the next boot has not been seen yet.

## The kernel buffer is read at every counter pass, 2026-12-15T16:36:59-05:00

Unapproved and non-final.
Written at 2026-12-15T16:36:59-05:00 for the session that merges issue 6970's branch.
The older sections stay as the record they are.

The installed watcher now reads the kernel's ring buffer at every start and every counter pass
(every 60 seconds),
under `KERNEL_BUFFER_COMMAND_DEADLINE_MS` (10 seconds).
A line journald never stored is recorded at the next pass with no restart;
a line both the journal and the buffer hold is one finding keyed by kernel stamp and text,
two lines of one text at two stamps stay two findings,
and a restart inside one boot does not record the buffer's lines again.
The counter findings are recorded before the buffer read runs,
and a buffer command that does not answer inside 10 s is ended and said once.

What a session on this workstation must do once the branch is merged into `main`:

1.  Confirm the installed unit file is still the repository's copy:
    `pants --no-pantsd export-codegen //package/hardware-error/watch:check.installed-unit`.
    The unit file itself did not change in this round.
2.  Restart the installed watcher so it runs the merged source from the main checkout:
    `systemctl --user restart hardware-error-watch.service`.
3.  Measure the real buffer command's cost (the drop-in names `sudo --non-interactive dmesg --color=never`):
    run it ten times,
    record each run's wall time and its output size,
    and compare the worst against 10 s.
    ```sh
    # doc/runbook/hardware-error-watch-on-this-machine.md: measure the installed watcher's buffer command
    for run in 1 2 3 4 5 6 7 8 9 10; do
      /usr/bin/time -f "%e s" sudo --non-interactive dmesg --color=never > /dev/null
    done
    sudo --non-interactive dmesg --color=never | wc --bytes
    ```
    The round that added this read measured only the tests' stand-in command:
    ten runs printing one recorded ring line took 41.1 to 67.6 ms (worst 67.6 ms).
    If the real command's worst run is close to 10 s,
    or a `SOURCES-FAILED kernel-buffer` line naming `did not answer within 10 s` appears,
    change `KERNEL_BUFFER_COMMAND_DEADLINE_MS` in
    `package/hardware-error/watch/src/constants.ts` beside the new measurement and record it there and here.
4.  Read the start's own lines:
    `journalctl --user --unit hardware-error-watch.service --lines 40 --no-pager`.
    `SOURCES-READ` names `kernel-buffer`,
    and no `SOURCES-FAILED kernel-buffer` line names it.
5.  After at least one counter pass (a minute),
    read the last counters in `~/.local/state/hardware-error-watch/state.json`:
    `lastCounters.kernelBuffer.lastReadAt` holds a recent ISO 8601 time and there is no
    `lastCounters.kernelBuffer.unreadable` field.
    Wait another minute and read it again:
    `lastReadAt` moves to a later time,
    which shows the buffer command runs at every pass with no restart.
    If the buffer command fails,
    `lastCounters.kernelBuffer.unreadable` carries its reason,
    `lastReadAt` keeps the last time it worked,
    and the watcher's own journal carries one `SOURCES-FAILED kernel-buffer` line with that reason.
    A kernel line that only the buffer holds now appears in `matches.jsonl` within one pass,
    and the same line in the journal and the buffer stays one entry there.

The round that wrote this started,
stopped and restarted no unit.
The merging session ran steps 1,
2,
4 and 5 from 2026-12-15T16:41:43-05:00 on:
the unit is the repository's copy,
the watcher runs the merged source,
`SOURCES-READ` names `kernel-buffer`,
and `lastReadAt` moved from 16:41:44 to 16:42:44 with no `unreadable` field.
For step 3 it ran no `sudo` of its own and read the times sudo logs for the watcher's command instead:
10 to 36 ms in four reads,
so the 10 second bound stays.

## After the boot of 2026-12-19T20:51:57-05:00

The installed `hardware-error-watch.service` came back by itself at the boot,
with no transient counter poll:
issue 6968's fix moved the counter pass into it.
Its start at 20:52:19 wrote `SOURCES-READ` with `pstore`,
`zfs-pool-health` and the other sources and no `SOURCES-FAILED` line,
and no line of a CPU or memory error by 21:01:15.
`systemd-pstore.service` did not run at this boot:
its condition answered no,
which it does when pstore holds no record,
so no crashed kernel left a record before the reboot.
