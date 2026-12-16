# What a shadowed pnpm call costs, measured 2026-12-10T12:50:40-05:00

Unapproved and non-final until the project's owner declares otherwise.
Written by the agent session that updated issue 6758's four records,
from its own interleaved measurement;
checked by the round's build,
lint and test runs only (see "What was checked").

## What this record answers

Two costs a person pays when `pnpm` is this shadow:

- the fixed cost of one shadowed call,
  measured against the same call to the real pnpm;
- the cost of the warning path,
  meaning the walk of the workspace and the read of every `package.json` in it,
  measured as the same shadowed command with and without a workspace above it.

The `Cost` section of `README.md` quotes the headline numbers;
this record holds the method,
the per-arm times and the controls that make them readable.

## Method

Each set is a run of interleaved pairs.
Within one pair the control arm runs first and the candidate arm second on even pairs,
and the reverse on odd pairs,
so a slow phase of the host lands on both arms about equally often and never on one arm by position.
For a fixed-cost set the control arm is the real pnpm started by its path,
and the candidate arm is the built binary reached through a link named `pnpm`,
which is the name under which the binary is the shadow.

Every run is one `spawnSync` from `node` 26.15.0,
timed with `process.hrtime.bigint()` from just before the spawn to the return after the process exited,
with both output pipes drained.
Each arm's environment holds `HOME` (the fixture) and `PATH` only.
The two arms differ in `PATH` alone:

- control:
  `/home/user/Monochromatic/.cache/toolchain-bin:/usr/bin:/bin`,
  run as `/home/user/Monochromatic/.cache/toolchain-bin/pnpm --version` and its sibling commands;
- candidate:
  the fixture's `bin` folder first,
  holding `pnpm` as a symbolic link to the built binary,
  then the same two entries,
  run as `<fixture>/bin/pnpm`.

For the walk set both arms run that same candidate path and the same binary,
and differ in the folder the command stands in:

- walk:
  the worktree of commit `88ad582ac4` at the root,
  where `pnpm-workspace.yaml` is present,
  so the shadow walks the tree and reads its manifests;
- no walk:
  `<fixture>/project`,
  holding one `package.json` and no `pnpm-workspace.yaml` above it,
  so the shadow finds no workspace,
  walks nothing and runs pnpm at once.

The command of the walk set is `pnpm add` with no package name,
which stops in pnpm's own argument parsing after printing the same error in both arms
(exit status 2,
byte-identical standard error and standard output),
so pnpm's own work is the same on both sides and the difference is the warning path.

A positive control runs in the same round for each kind of set:
two arms that start the same program the same way,
whose measured difference is what this host and method do to an arm that has no difference at all.

Every fixed-cost set holds 101 pairs.
Every walk set holds 33,
because one run of the walk arm costs about 40 ms.

## What was under test

- shadow:
  `package/pnpm-shadow/cli/target/release/pnpm-shadow` built from this worktree,
  which is commit `88ad582ac4` plus this round's one added verb `pipeline`,
  sha256 `9f891a1aa8986e4cd57c78e2f38613f8d9a207009a12cace28faa48394d18815`,
  1,909,624 bytes,
  built 2026-12-10 at 12:49 local time;
  `pnpm --version` through it printed `12.28.0` and then
  `pnpm-shadow 0.1.3-alpha.7, shadowing pnpm at /home/user/Monochromatic/.cache/toolchain-bin/pnpm`.
- real pnpm:
  `12.28.0`,
  reached at `/home/user/Monochromatic/.cache/toolchain-bin/pnpm`
  (a symbolic link to the toolchain's own `pnpm`).
- the tree of the walk:
  38,534 files,
  which is `git ls-files` on the worktree,
  274 of them `package.json`,
  and no finding,
  so the warning path prints nothing and only the walk and the scan are paid.

## Host conditions

Normal for this machine,
and recorded rather than waited out (`NQH`):

- three CPUs (`nproc`),
  load average `8.31 6.68 5.63` at the start of the round;
- `MemAvailable` 17.9 GiB of 61.7 GiB;
- `/proc/pressure/io` `some avg10=3.05` and `full avg10=2.45` at the start,
  so about two and a half percent of the time every task on the host was stalled on disk,
  which is what makes a single run of any arm swing by tens of milliseconds;
- `/proc/pressure/cpu` `some avg10=0.36` at the start.

## Results

The fixed-cost sets,
candidate against control:

- `pnpm --version`:
  control median 11.89 ms,
  candidate median 13.64 ms,
  median paired difference 1.41 ms,
  median paired ratio 1.13,
  ratio of the tenth percentiles 1.15,
  per-pair ratios from 0.38 to 5.35 (tenth to ninetieth percentile 0.48 to 2.45);
- `pnpm root`:
  control median 19.32 ms,
  candidate median 19.20 ms,
  median paired difference 0.31 ms,
  median paired ratio 1.02,
  ratio of the tenth percentiles 1.03,
  per-pair ratios from 0.46 to 2.71;
- `pnpm install --help`:
  control median 12.64 ms,
  candidate median 13.65 ms,
  median paired difference 1.65 ms,
  median paired ratio 1.15,
  ratio of the tenth percentiles 1.18,
  per-pair ratios from 0.38 to 3.13.

The positive control for those sets (the real pnpm against itself):
control median 11.86 ms,
candidate median 11.32 ms,
median paired difference -0.33 ms,
median paired ratio 0.97,
ratio of the tenth percentiles 0.98,
per-pair ratios from 0.41 to 2.61.

The walk set:

- shadow in the worktree:
  median 43.17 ms,
  tenth percentile 37.07 ms;
- shadow in the folder with no workspace:
  median 15.28 ms,
  tenth percentile 11.27 ms;
- median paired difference 26.93 ms,
  median paired ratio 2.96,
  ratio of the tenth percentiles 3.29,
  per-pair ratios from 1.41 to 12.65.

The positive control for the walk set (the same binary twice in the folder with no workspace):
control median 14.32 ms,
candidate median 13.09 ms,
median paired difference 0.15 ms,
median paired ratio 1.01,
per-pair ratios from 0.46 to 2.03.

Reference for scale,
one arm,
101 runs of `/usr/bin/true`:
median 1.398 ms,
tenth percentile 1.11 ms,
minimum 0.93 ms.

## How to read it

The arm medians move with the host's load:
the `pnpm root` control median caught a slow phase,
and the positive control's own ratio of medians came out at 0.95 while its paired difference was -0.33 ms.
That is why the record reads the median of the 101 paired differences and the median paired ratio,
which are insensitive to a phase that spans a set,
and not the ratio of the two arm medians.

The shadow adds up to 1.6 ms to a call that the real pnpm answers in 12 ms to 19 ms,
1.41 ms at the median of the three commands,
which is near the 1.40 ms that starting `/usr/bin/true` takes on this host,
so the wrapper's fixed cost is about the cost of starting one more small process.
It is larger than the 0.59 ms to 0.85 ms the release of 2026-11-01 measured,
which predates the open-and-check start and the reading of the arrival marker.

The warning path costs about 27 ms on this worktree,
paid once before pnpm starts.
The worktree has 38,534 files and 274 manifests,
and the host spent about two and a half percent of the round stalled on disk,
so this number follows the tree's size and this disk's load rather than a property of the shadow alone.

A difference well below a millisecond is not resolvable here:
the positive controls bound what two identical arms can produce,
and their paired medians were -0.33 ms and 0.15 ms.
Where a number in `README.md` claims about 1.4 ms,
that claim is above this floor.

## Limits of this measurement

- One host,
  one round,
  one tree.
  A different disk,
  a cold page cache,
  or a quieter host moves the absolute times;
  the ratio to the interleaved control arm is what the method intends to preserve.
- The walk arm stands in a different folder from its control,
  because the only way to remove the workspace is to leave the tree the workspace root belongs to.
  The same pnpm command runs on both sides and prints the same bytes,
  so the workspace search itself (a few stats up from the command's folder) is inside the 27 ms.
- No install-class command that really installs was run:
  it would change the tree.
  `pnpm add` with no package name exercises the walk and the warning decision,
  and pnpm's own cost beyond that is not part of this record.
- The per-pair ratios are not individually meaningful on this host.
  They are quoted with their range only so a reader can see how wide the host's spread is.
- The binary under test carries this round's added `pipeline` verb,
  so the measured binary is the tree's,
  not a published release artifact.

## Where the raw material is

The measuring script,
its log and its JSON summary stay in the round's scratch folder
`/home/user/temp/agent/pnpm-shadow-cli-update-four-stale-records-and-remeasure-cost-2026-12-10/keep/`:

- `cost-2026-12-10.ts`,
  the script;
- `cost-2026-12-10.log`,
  every line it printed,
  including the output checks;
- `cost-2026-12-10.json`,
  the same numbers as JSON,
  with the host's pressure at the start and the end;
- `probe-single-arm-2026-12-10.ts` and `probe-real-pnpm-version-2026-12-10.log`,
  the single-arm probe that showed the host's periodic stalls before the paired round.

The round ran the script in a capped scope:

```bash
systemd-run --user --scope --quiet --slice=agent-work.slice --expand-environment=no \
  -p CPUQuota=600% -p MemoryMax=8G -p TasksMax=1024 -p IOWeight=1 -- \
  node cost-2026-12-10.ts "<fixture>" "<worktree>" 101 "<keep folder>"
```

The fixture is two things:
`bin/pnpm` is a symbolic link to the built binary.
`project/package.json` holds a name,
a version and `private: true`,
and no `pnpm-workspace.yaml` sits in that folder or above it.

## What was checked

- the shadow's output against the real pnpm's for every fixed-cost command
  (`--version` adds its one notice line and nothing else;
  the other two are byte-identical),
  and both arms' exit statuses;
- the walk set's byte-identical output and exit status 2 on both sides;
- a positive control for each kind of set in the same round;
- the single-arm probe that showed stalls of tens of milliseconds before the paired round was trusted;
- the repository checks listed in `README.md`,
  section "Checks".

## What is open

- Whether the owner accepts these numbers as the record for the `Cost` section.
- Whether the walk's cost on a quieter host,
  or with a warm cache,
  should be recorded as well.
- Whether `pnpm install` itself,
  the command a person actually runs,
  is worth measuring on a disposable workspace with network access;
  it was out of scope for this round because it changes state.
