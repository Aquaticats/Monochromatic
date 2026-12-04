# The progress real hook runs make, measured on 2026-12-04

**Unapproved and non-final.**
This page is the measurement behind the watcher's test for a hook run
(`package/claude-cpu-cap/daemon/README.md`,
"What a hook run is, and what a pass does when it cannot tell"),
and behind the proposal the coordinating session decides from.
It ends and signals no process.

## Why it was measured

The owner's answers of 2026-12-04 make the watcher the thing that ends a hook run which makes no progress
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Three answers of the owner, recorded at 2026-12-04T05:48:50-05:00"),
and they name no window and no number of bytes:
"a window and a byte number, measured on real hook runs before they ship".
So the figures below are what a no-progress test would have done to the hook runs this workstation really ran.

## How it ran

One run of `measure-hook-run-progress-2026-12-04.ts`, in this folder,
started at 2026-12-04T13:03:01.216Z and lasting 1,200,040 ms,
with a scope of its own (`systemd-run --user --scope --slice=agent-work.slice`,
`MemoryMax=1G`, `CPUQuota=25%`, `TasksMax=64`, `IOWeight=1`, `RuntimeMaxSec=1450`):

```sh
# from a folder of the run's own, with the plant in another scope of its own
env --unset=OVH_ENDPOINT --unset=OVH_APPLICATION_KEY --unset=OVH_APPLICATION_SECRET \
  --unset=OVH_CONSUMER_KEY --unset=MVM_OVH_PROJECT_ID \
  node measure-hook-run-progress-2026-12-04.ts measure --duration-ms 1200000 --interval-ms 20 \
    --out-dir keep/measurement --planted-session <process id of the stand-in session>
node measure-hook-run-progress-2026-12-04.ts report --out-dir keep/measurement
```

What it reads, every 20 ms, for every direct child of every process whose kernel name is `claude`:
one `stat` line (program name, parent, POSIX session, controlling terminal, processor time, start time),
its `cgroup` line, and `rchar` plus `wchar` of `/proc/<pid>/io`.
It reads a child's `/proc/<pid>/cmdline` only to compare its own program and arguments with the hook commands this
repository's plugin manifests and project settings register, and keeps only whether it matched and which registration's name.
It reads no environment, and writes no command line, working folder or argument text anywhere.
It starts nothing and signals nothing: no hook run and no session of this host was touched.

The plant:
a stand-in session (a copy of `bash` named `claude`, so the kernel reports the name the watcher looks for)
with one child started through `setsid` that sleeps.
That child leads a session of its own with no controlling terminal, the shape Claude Code gives a command hook,
and it moves no byte and burns no processor time, so it is a hook run that makes no progress and is no load.
It ended on its own argument, not by a signal.

## What the hook-run test judged

The test is the watcher's own (README, "What a hook run is, and what a pass does when it cannot tell"):
a direct child of a session that leads a POSIX session of its own, has no controlling terminal,
and is outside the `claude-code-bash` cgroup.
What it saw:
- 1,135 distinct direct children of sessions were seen.
- 1,012 of them met the hook-run test: 1,011 real runs and 1 planted stand-in.
- 123 were judged something else.
- 0 children whose own program and arguments matched a registered hook command went unjudged.
- 0 judged runs had a POSIX session other than their own, or a terminal other than 0.

Each run's own program and arguments, against the hook commands this repository registers:

- 437 runs matched `plugin:guardrail`.
- 290 runs matched no registration of this repository.
- 128 runs matched `project-settings:ccgr`.
- 84 runs matched `plugin:bash-output-filter`.
- 44 runs matched `plugin:correction-reminder`.
- 13 runs matched `project-settings:cccr`.
- 10 runs matched `plugin:stop-reminders`.
- 5 runs matched `project-settings:ccsr`.

The program each run was, by the kernel's name for it and the base name of its executable link:

- 686 runs were `node-MainThread/node`.
- 150 runs were `node/node`.
- 103 runs were `ccgr/bash`.
- 50 runs were `sh/bash`.
- 10 runs were `cccr/bash`.
- 4 runs were `claude/2.1.335`.
- 3 runs were `ccsr/bash`.
- 2 runs were `claude/2.1.336`.
- 1 run was `claude/bash`.
- 1 run was `node-MainThread/`.
- 1 run was `ccgr/node`.

What the real runs did:

- lifetime, observed at a 20 ms poll: n=1011 min=0 p50=22 p90=85 max=2876
- bytes moved, `rchar` plus `wchar`, at the last sight: n=1011 min=16790 p50=336810 p90=387707 max=4157658
- processor time, clock ticks of 10 ms, at the last sight: n=1011 min=0 p50=2 p90=12 max=89
- runs seen once only: 226 of 1,011
- runs that used no processor time at all: 95
- the runs that used no processor time held, by lifetime, n=95 min=0 p50=0 p90=0 max=21

The planted stand-in hook: lifetime 1199998 ms, bytes 8766, processor ticks 0, samples 54366.

The longest stretch of no progress one real run held, at each byte number:

- at 64 KiB: n=1011 min=0 p50=0 p90=0 max=2579.
- at 256 KiB: n=1011 min=0 p50=0 p90=0 max=2579.
- at 1 MiB: n=1011 min=0 p50=0 p90=0 max=2579.
- at 4 MiB: n=1011 min=0 p50=0 p90=0 max=2579.
- at 16 MiB: n=1011 min=0 p50=0 p90=0 max=2579.
- at 64 MiB: n=1011 min=0 p50=0 p90=0 max=2579.

4 real runs, at every byte number tried, held a stretch of no progress longer than half a second.

## What each pair of a window and a byte number would have ended

Each line reads the byte number, then in brackets the bytes a second it permits a run to trickle at, then how many of the
real runs it would have ended, and whether it ends the planted stand-in hook that makes no progress.

### A window of 2 s

- 64 KiB (32 KiB a second permitted): 1 real run ended; the planted run ended.
- 256 KiB (128 KiB a second permitted): 1 real run ended; the planted run ended.
- 1 MiB (512 KiB a second permitted): 1 real run ended; the planted run ended.
- 4 MiB (2 MiB a second permitted): 1 real run ended; the planted run ended.
- 16 MiB (8 MiB a second permitted): 1 real run ended; the planted run ended.
- 64 MiB (32 MiB a second permitted): 1 real run ended; the planted run ended.

### A window of 3 s

- 64 KiB (21,845 bytes a second permitted): 0 real runs ended; the planted run ended.
- 256 KiB (87,381 bytes a second permitted): 0 real runs ended; the planted run ended.
- 1 MiB (349,525 bytes a second permitted): 0 real runs ended; the planted run ended.
- 4 MiB (1,398,101 bytes a second permitted): 0 real runs ended; the planted run ended.
- 16 MiB (5,592,405 bytes a second permitted): 0 real runs ended; the planted run ended.
- 64 MiB (22,369,621 bytes a second permitted): 0 real runs ended; the planted run ended.

### A window of 4 s

- 64 KiB (16 KiB a second permitted): 0 real runs ended; the planted run ended.
- 256 KiB (64 KiB a second permitted): 0 real runs ended; the planted run ended.
- 1 MiB (256 KiB a second permitted): 0 real runs ended; the planted run ended.
- 4 MiB (1 MiB a second permitted): 0 real runs ended; the planted run ended.
- 16 MiB (4 MiB a second permitted): 0 real runs ended; the planted run ended.
- 64 MiB (16 MiB a second permitted): 0 real runs ended; the planted run ended.

### A window of 5 s

- 64 KiB (13,107 bytes a second permitted): 0 real runs ended; the planted run ended.
- 256 KiB (52,429 bytes a second permitted): 0 real runs ended; the planted run ended.
- 1 MiB (209,715 bytes a second permitted): 0 real runs ended; the planted run ended.
- 4 MiB (838,861 bytes a second permitted): 0 real runs ended; the planted run ended.
- 16 MiB (3,355,443 bytes a second permitted): 0 real runs ended; the planted run ended.
- 64 MiB (13,421,773 bytes a second permitted): 0 real runs ended; the planted run ended.

### A window of 10 s

- 64 KiB (6,554 bytes a second permitted): 0 real runs ended; the planted run ended.
- 256 KiB (26,214 bytes a second permitted): 0 real runs ended; the planted run ended.
- 1 MiB (104,858 bytes a second permitted): 0 real runs ended; the planted run ended.
- 4 MiB (419,430 bytes a second permitted): 0 real runs ended; the planted run ended.
- 16 MiB (1,677,722 bytes a second permitted): 0 real runs ended; the planted run ended.
- 64 MiB (6,710,886 bytes a second permitted): 0 real runs ended; the planted run ended.

### A window of 20 s

- 64 KiB (3,277 bytes a second permitted): 0 real runs ended; the planted run ended.
- 256 KiB (13,107 bytes a second permitted): 0 real runs ended; the planted run ended.
- 1 MiB (52,429 bytes a second permitted): 0 real runs ended; the planted run ended.
- 4 MiB (209,715 bytes a second permitted): 0 real runs ended; the planted run ended.
- 16 MiB (838,861 bytes a second permitted): 0 real runs ended; the planted run ended.
- 64 MiB (3,355,443 bytes a second permitted): 0 real runs ended; the planted run ended.

### A window of 30 s

- 64 KiB (2,185 bytes a second permitted): 0 real runs ended; the planted run ended.
- 256 KiB (8,738 bytes a second permitted): 0 real runs ended; the planted run ended.
- 1 MiB (34,953 bytes a second permitted): 0 real runs ended; the planted run ended.
- 4 MiB (139,810 bytes a second permitted): 0 real runs ended; the planted run ended.
- 16 MiB (559,241 bytes a second permitted): 0 real runs ended; the planted run ended.
- 64 MiB (2,236,962 bytes a second permitted): 0 real runs ended; the planted run ended.

### A window of 60 s

- 64 KiB (1,092 bytes a second permitted): 0 real runs ended; the planted run ended.
- 256 KiB (4,369 bytes a second permitted): 0 real runs ended; the planted run ended.
- 1 MiB (17,476 bytes a second permitted): 0 real runs ended; the planted run ended.
- 4 MiB (69,905 bytes a second permitted): 0 real runs ended; the planted run ended.
- 16 MiB (279,620 bytes a second permitted): 0 real runs ended; the planted run ended.
- 64 MiB (1,118,481 bytes a second permitted): 0 real runs ended; the planted run ended.

42 of 48 pairs end no real run and end the planted one,
of the 48 a person could pick from the eight windows and six byte numbers above.

The largest byte number each window may use and still end none of the real runs:

- a window of 3 seconds: 64 MiB.
- a window of 4 seconds: 64 MiB.
- a window of 5 seconds: 64 MiB.
- a window of 10 seconds: 64 MiB.
- a window of 20 seconds: 64 MiB.
- a window of 30 seconds: 64 MiB.
- a window of 60 seconds: 64 MiB.

The most bytes any real run moved in one whole window while using no processor time, by window,
over the runs that had such a window at all:

- a window of 2 seconds: n=28 min=0 p50=0 p90=2587 max=9918.
- a window of 3 seconds: none.
- a window of 4 seconds: none.
- a window of 5 seconds: none.
- a window of 10 seconds: none.
- a window of 20 seconds: none.
- a window of 30 seconds: none.
- a window of 60 seconds: none.

## What these figures do not say

- The pile of 2026-12-02 is not in this table.
  Its 164 runs are gone, and whether any of them was ever frozen is not established
  (`doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`,
  "What is not established").
  A run that keeps reading a huge log moves bytes the whole time.
- The poll is one every 20 ms, so a run's observed life, and the bytes attributed to a window, are bounded by that:
  226 of the 1,011 runs were seen once and their life reads 0 ms.
- The bytes are `rchar` plus `wchar`, which count what a process asked the kernel to read and write, page cache included:
  a program that starts reads its own image, which is why even the sleeping stand-in shows 8,766 bytes.
- Four runs held, for longer than half a second, a stretch in which they moved fewer than 64 KiB and no processor time,
  and three of them held a stretch in which nothing moved at all,
  in 20 minutes of ordinary work on one machine with four or five open sessions.
  A quieter or a busier machine would give other counts.
- No pair here was tried against a real hook frozen for minutes: none was seen in the measurement.
