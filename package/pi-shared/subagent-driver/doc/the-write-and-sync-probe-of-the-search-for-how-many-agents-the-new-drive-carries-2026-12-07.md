# The write-and-sync probe of the search for how many agents the new drive carries

Status:
unapproved and non-final.
The owner declares completion
(`AGENTS.md`,
rule `SGO`).
What this page records was done and checked by the round
`pi-shared-subagent-driver-the-agent-ceiling-search-has-its-write-and-sync-probe-as-a-tested-command-with-one-hold-unit`,
on `main` at `78bc14069b04985dd6fee4cba5aef43fdec759ff`,
and the open questions are the last section's.

## What the probe asks

A level of the search fails on the first of two things,
and the second of them is this measurement:

a 4 KiB write-and-sync on either dataset takes over five seconds twice in a row
(`doc/handover/agents-at-once-on-this-machine.md`,
"What counts as the ceiling",
where the page records that the five seconds "was offered in the question and not objected to").
Until a level has that reading beside its runs,
no session can say the level held,
so the number every later count is measured against stays unwritten.

The reading was taken by a Node loop until 2026-11-18,
and that loop died at its first reading:
every user unit on this host inherits `NODE_OPTIONS=--permission-audit`,
and Node 26.13.1 then refuses every form of syncing
(`doc/research/node-permission-default-with-npm.md`,
"Keeping durability under the default").
The owner's answer that evening was that the probe should be "in rust with hyperfine anyway",
and this probe is that shape:
one Rust file,
no dependencies,
timed by hyperfine,
with a control arm in the same round.

## The two datasets, and how each is found

The page names the two datasets of the pool `zpcachyos`
(`doc/handover/agents-at-once-on-this-machine.md`,
"Readings on the new drive"):
the snapshotted home dataset,
whose probe file sits in the search's own folder beside every run's scratch,
and the snapshot-free `cargo-build` dataset,
whose folder is the `build` folder under this account's home folder.

A run does not trust that text.
Each folder is asked what stands behind it with

```sh
findmnt --target <folder> --output TARGET,SOURCE,FSTYPE --json
```

and each reading line and the hold's first line name the dataset `findmnt` answered.
The way is the one `package/git-policy/cli/doc/slot-identity-store-write-cost/probe-reaches-storage.py`
reads its own dataset with,
so a hold that runs after a folder has moved still says what it measured.

On this machine on 2026-12-07 the two answers were:

- the home dataset's folder answered `zpcachyos/ROOT/cos/home`,
  of filesystem type `zfs`;
- the `cargo-build` dataset's folder answered `zpcachyos/nosnap/cargo-build`,
  of filesystem type `zfs`.

The earlier round of 2026-11-18 left a folder named `disk-ceiling-probe-file` inside that dataset's folder,
dated 2026-11-18T22:02:27-05:00.
This probe writes a file of its own,
named `disk-ceiling-probe-file-<process number>-<nanoseconds>`,
and removes it at the end of each run,
so it neither uses that folder nor removes it.

## The two arms

One arm is the measurement:
the program writes 4096 bytes to a new file in the folder it is given,
calls `sync_all`,
closes the file and removes it.
The other arm is the control:
the same file,
the same bytes,
the same close and removal,
without the sync.
Both arms exit 0 and print nothing a timing tool could read as a failure,
and a call this program cannot use exits 2 while a disk error exits 1,
which is how a hold tells a measurement from a failed run.

The program is `package/pi-shared/subagent-driver/write-four-kibibytes-and-sync-it/main.rs`,
one file with no dependencies,
and the package's task `build-write-four-kibibytes-and-sync-it` builds it:

```sh
rustc --edition 2024 -C opt-level=3 \
  -o target/write-four-kibibytes-and-sync-it/write-four-kibibytes-and-sync-it \
  write-four-kibibytes-and-sync-it/main.rs
```

## The fail rule, and the record it comes from

A level fails when a dataset's sync takes over the bound twice in a row.
The bound defaults to 5000 ms,
which is the criterion's own number,
and a hold may name another.

The page's record of the probe fixes the rest of the shape
(`doc/handover/agents-at-once-on-this-machine.md:421-473`):
hyperfine times one run of each arm on each dataset per round,
each round's JSON is kept beside the readings,
one line a minute goes into the readings file,
and one sync sample per dataset per round is judged,
"so the fail rule (over the bound in two rounds in a row) fires as often as the Node probe's did".

hyperfine 2.0.0 has no interleave option,
and this round's check of `hyperfine --help` found none,
so the arms sit in one round as one hyperfine call each:
the control run follows the measured one inside the round,
and it does not swap places with it.

## The command and the start line

The command is a task of this package,
and its five arguments are the page's own usage line
(`doc/handover/agents-at-once-on-this-machine.md:433-434`),
written as options:

```sh
mise run //package/pi-shared/subagent-driver:hold-the-write-and-sync-probe -- \
  --level=<name> --hold-seconds=<seconds> --readings-file=<path> --program=<path> \
  --bound-milliseconds=<milliseconds> --period-seconds=<seconds> --home-folder=<folder>
```

`--bound-milliseconds` defaults to 5000 and `--period-seconds` to 60,
and `--home-folder` defaults to the readings file's own folder,
so a hold that names nothing else takes the criterion's bound at the page's cadence.
`--program` is the built probe,
which the task `build-write-four-kibibytes-and-sync-it` writes.

`--print-the-start-line` prints the one command a session runs to hold the probe as a unit of its own,
in the shape the page gives (`doc/handover/agents-at-once-on-this-machine.md:470-473`) with the two changes later rules made:
the slice every agent unit names
(`AGENTS.md`,
rule `RXS`),
and `--expand-environment=no`,
without which the manager expands a `${NAME}` before the shell reads it
(`AGENTS.md`,
rule `RNX`):

```sh
systemd-run --user --unit=disk-ceiling-probe-<level>-<time> --collect --slice=agent-work.slice \
  --expand-environment=no --property=MemoryMax=512M --property=CPUQuota=100% \
  --property=TasksMax=64 --property=IOWeight=1 --property=RuntimeMaxSec=<hold plus 900> \
  -- node <checkout>/package/pi-shared/subagent-driver/src/hold-the-write-and-sync-probe.ts \
  --level=<level> --hold-seconds=<seconds> --bound-milliseconds=<milliseconds> \
  --period-seconds=<seconds> --readings-file=<file> --program=<built probe> \
  --home-folder=<folder>
```

This round printed that line and started it for a hold of 180 s at a period of 60 s.
The unit was `disk-ceiling-probe-20-20261207T120726-0500`,
it answered `Slice=agent-work.slice`,
it wrote four readings from 2026-12-07T12:10:10-05:00 to 12:13:11-05:00,
it ended 0 at the end of its hold,
and its unit was gone afterwards
(`systemctl --user show --property=Id,ActiveState` answered `ActiveState=inactive`,
and the transient unit was collected).

## The controls

Five controls hold this probe up,
and each is named with the log of its failing run and of its passing one.
The two unit-test controls were red before the modules existed,
and their failing lines name the export they could not resolve;
the two host controls were red before the program was built,
and their failing lines name the program that was not there.

### The line a round writes

With a fixture folder standing for each dataset and a period of one second,
the loop writes one line a second holding the round's number and start,
both arms of both datasets with their milliseconds,
`/proc/pressure/io`,
the load average,
and the count of `pi-*` units going.
The test reads the file back and checks every field,
and checks that one round's start is about a second after the one before it.

- Failing:
  the module could not be resolved at all,
  `SyntaxError: The requested module '../dist/final/node/index.mjs' does not provide an export named 'DEFAULT_BOUND_MILLISECONDS'`.
- Passing:
  `writes one line a second, holding the round, its start, both arms of both datasets and what the machine looked like`.

### The fail rule fires after exactly two rounds

With a bound of 0 ms and a hold of an hour,
the loop ends with status 3 after exactly two rounds and not before,
having made exactly eight hyperfine calls;
with a bound the samples stay under,
it runs to the hold's end and ends 0;
and a round back under the bound starts the count again,
so two rounds over it are never two in a row.

- Failing:
  the module could not be resolved at all.
- Passing:
  `ends with status 3 after exactly two rounds when a dataset's sync takes over a bound of no milliseconds`,
  `ends with status 0 at its hold's end when the samples stay under the bound`,
  and `starts its count again when a round comes back under the bound, so two over it are never two in a row`.

### The sync arm reaches storage

The control reads the pool's ZIL commit counter around every run,
from the kernel and not from a clock:

```sh
awk '$1 == "zil_commit_count" { print $3 }' /proc/spl/kstat/zfs/zil
```

Over fifty runs of each arm on each dataset,
on 2026-12-07:

- the home dataset,
  `zpcachyos/ROOT/cos/home`:
  the sync arm's fifty runs moved the counter by 50 commits,
  and the control arm's fifty runs moved it by 0;
- the snapshot-free `cargo-build` dataset:
  the sync arm's fifty runs moved the counter by 0,
  and the control arm's fifty runs moved it by 0.

A second reading asks which counters move at all,
by comparing the whole counter file before and after five sync runs of each dataset:
on the home dataset `zil_commit_count` rose by 5,
`zil_itx_count` by 27,
and `zil_itx_metaslab_normal_write` by 5,
while on `cargo-build` every one of the file's counters stayed where it was.
So the arm reaches storage on the home dataset,
and on the snapshot-free dataset its sync commits nothing the pool's ZIL counts.
Which dataset property makes that so cannot be read here:
`sync=disabled` and `logbias=throughput` would each do it,
and `zfs get` opens `/dev/zfs`,
and no rule lets this round do that.

- Failing:
  `No such file or directory` naming the program the control runs.
- Passing:
  `sync: before=1464192 after=1464193 delta=1` and `no-sync: before=1464193 after=1464193 delta=0`.

### The no-sync arm syncs nothing

`strace` over one run of each arm counts the calls the arms make:

```sh
strace --trace=fsync,fdatasync --output=<trace> <the built program> <folder> <arm>
rg --count-matches 'fsync\(|fdatasync\(' <trace>
```

On the built program and never on a stand-in,
the sync arm made 1 call and the control arm made 0.

- Failing:
  `strace: Cannot stat '<the built program>': No such file or directory`.
- Passing:
  `sync: 1 calls` and `no-sync: 0 calls`.

### What the arms' times say on a loaded machine

The times are reported as ratios only,
and every ratio here is between two readings this round took
(`AGENTS.md`,
rule `TVC`).

The minute hold made four rounds.
Each dataset's sync beside the control arm of the same round gave,
round by round:

- the home dataset:
  2.432 then 0.978 then 2.276 then 2.205,
  a range of 0.978 to 2.432;
- `cargo-build`:
  1.786 then 6.063 then 1.573 then 1.909,
  a range of 1.573 to 6.063.

The same arm's own adjacent rounds are the pool of noise those ratios have to clear,
and on these four rounds they do not clear it:
the home dataset's sizes are 0.627 then 2.180 then 0.889 for the sync arm,
and 1.559 then 0.937 then 0.918 for the control.

A second hold took twenty-one rounds a second apart,
to measure that noise properly.
Over its twenty adjacent pairs:

- the home dataset's sync arm paired with itself over 0.110 to 8.870,
  and its control over 0.094 to 11.626;
- `cargo-build`'s sync arm over 0.452 to 1.467,
  and its control over 0.562 to 1.635;
- the sync beside the control of the same round over 0.525 to 4.723 on the home dataset,
  and over 0.621 to 1.833 on `cargo-build`.

So on this machine,
loaded as it was (load average 5.4 to 8.0,
`/proc/pressure/io` full between 6 and 9.5,
six or seven `pi-*` units going),
the two arms are not separable by time,
which is what the page's own record of 2026-11-18 found on a quiet drive.
What separates them is the kernel's own counter and the trace,
not the clock.

## What this round's two holds measured

The minute hold's four readings are in the file the caller named,
and here are the numbers each one holds:

- 2026-12-07T12:10:10-05:00:
  home sync 1.666 ms and control 0.685 ms,
  `cargo-build` sync 1.363 ms and control 0.763 ms;
- 2026-12-07T12:11:11-05:00:
  home sync 1.045 ms and control 1.068 ms,
  `cargo-build` sync 3.771 ms and control 0.622 ms;
- 2026-12-07T12:12:11-05:00:
  home sync 2.278 ms and control 1.001 ms,
  `cargo-build` sync 1.465 ms and control 0.931 ms;
- 2026-12-07T12:13:11-05:00:
  home sync 2.026 ms and control 0.919 ms,
  `cargo-build` sync 1.699 ms and control 0.890 ms.

None is near the 5000 ms bound,
and no level failed on this machine in those four minutes.
Both holds ran beside the work the machine already carried,
and no load was made for either:
each round's own four runs are the whole of what this probe adds.

## What the readings cannot show

- A no-sync arm's window is shorter than its sync's,
  so a busy host can widen the difference between them without the sync being slow.
  That is why the arms are judged by the kernel's counter and by a trace,
  and why the time each arm took is reported as a ratio with its own range rather than as a figure.
- The arms are not separable by time on this machine while the machine is loaded,
  which the ranges above say and the page's record of 2026-11-18 said of a quiet drive.
  A reading that takes the sync's time alone as its evidence would decide nothing.
- The snapshot-free dataset's sync commits nothing the pool's ZIL counts,
  so its sync sample cannot be shown to reach storage at all.
  Until that is read and answered,
  the criterion's "on either drive" is decided by the home dataset alone,
  and a level's disk half is measured on one of its two datasets.
- Each arm's JSON is a capture of hyperfine's own answer for one run,
  so a round's numbers can be checked against what hyperfine wrote,
  but a single run of a 4 KiB write says nothing about the machine a second later.
  The hold is what covers a level's hour,
  and the readings file is the record a session reads afterwards.
- hyperfine 2.0.0 takes its benchmarked command as one word,
  which it then splits without a shell,
  so neither the built program's path nor a dataset's folder may hold a space.
  A check of `hyperfine --help` and a run of it found this on 2026-12-07.

## Open questions

- Which property makes `cargo-build`'s sync commit nothing?
  `zfs get sync,logbias zpcachyos/nosnap/cargo-build` answers it,
  and it needs `/dev/zfs`,
  which is the coordinating session's to open and no round's.
  If the dataset is set to `sync=disabled`,
  the search's disk half needs either that changed on the owner's word,
  or another snapshot-free dataset named in the page.
- Should the snapshot-free dataset be read at all,
  given that its whole reason is the builds every agent shares,
  and a sync that commits nothing is a build cache's tuning rather than a fault?
  The page's criterion says "on either drive",
  so this is the owner's call.
- The hold unit's `RuntimeMaxSec` is the hold plus 900 s,
  and that slack is this round's choice.
  A hold that wants no slack names its own.
