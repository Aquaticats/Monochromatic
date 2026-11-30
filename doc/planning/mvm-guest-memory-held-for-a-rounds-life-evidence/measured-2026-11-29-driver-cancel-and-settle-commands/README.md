# What the cancel-and-settle-commands driver's guest round costs, with its build inside, outside, and inside a bigger machine

Recorded 2026-11-29 by the measurement round that ran the arms,
from its own logs.
Unapproved and non-final:
an agent wrote this,
the coordinating session merges it,
and the owner declares it complete.
Every figure here is a reading of one rented machine or of one container build on this host,
and each file beside this page holds the lines it was read from.

## What this round is

The proposal `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md` asks which route gives a guest round the fewest minutes,
and the owner's correction of 2026-11-29 named what its answer left out:
bigger rented machines were never tried,
and moving drivers one at a time counts against a rule that measures total minutes (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Where a guest round's test binaries are built:
not answered,
and corrected").
Twenty-five rounds were started together to measure every driver at once,
three ways.
This is the round of the `cancel-and-settle-commands` driver (`package/git-policy/cli/e2e/cancel-and-settle-commands-guest.ts`).
It measured three arms,
twice each,
one machine alive at a time:

- `inside-standing`:
  today's route,
  the driver's own steps on `b3-8-flex`,
  its test binaries built inside the machine;
- `outside-standing`:
  the same test binaries built in a container on this host while a `b3-8-flex` machine is created and prepared,
  pushed into it,
  and the driver's arms started from those binaries;
- `inside-b3-16-flex`:
  the build inside a `b3-16-flex` machine,
  at the job count the proposal's own rule gives that size for this driver's build.

The two `inside-standing` runs are the control this page's ratios are set against.

## The tree this round measured

- commit of the tree every arm ran on:
  `a0c31869265f010c620bb4e33804e44109d1d5d0`,
  which was `origin/main` at the round's start
- the driver file `package/git-policy/cli/e2e/cancel-and-settle-commands-guest.ts` holds no change against `origin/main` at the round's end either,
  so no driver changed under this round;
  its two scripts' words are quoted below as they stand at that commit
- one guest helper did change on `origin/main` after this tree:
  `package/git-policy/cli/bin/mvm-guest-step-command.ts` gained a signal watch around the command it starts,
  which changes no step's timing and no step's log
- `mvm` came from this account's installed shim (`/home/user/Monochromatic/node_modules/.bin/mvm`),
  which is the binary every guest round of this repository drives

## What the driver's arms start, and what stops the outside route as the driver stands

The driver builds in the guest with its own words:

```text
# package/git-policy/cli/e2e/cancel-and-settle-commands-guest.ts: the guest's build line
cargo build --release --tests --locked --features test-only-switches --jobs 1
```

It then runs three arms,
one `cargo nextest run` each,
on the `native_binary` test target:

```text
# package/git-policy/cli/e2e/cancel-and-settle-commands-guest.ts: one arm's start, one of three
cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level fail --filterset 'test(<the arm's own test name>)'
```

So an arm starts a nextest run and not a binary by its path,
and that is exactly what stops the outside route as the driver stands:
`cargo nextest run` runs `cargo test --no-run` first,
which compiles the target in the guest whenever the guest's `target` folder holds nothing fresh for those words.
A machine that has just had the container's artifacts pushed into it holds no `target/release` folder at all:
the artifacts land under the zigbuild target triple's own folder,
`target/x86_64-unknown-linux-gnu/release/`,
which is not where nextest looks,
and the guest holds no folder built from the driver's own words.
`ya-cs-outside-2-place.log.txt` shows what the machine held after the unpack:
the two executables and the `build` folder of the triple's `release`,
and nothing else.

The outside arm this round measured therefore changes one line of the driver's `armScript()`:
the three `cargo nextest run` lines become three starts of the pushed test binary,
each with the driver's own four variables and the arm's own test name as libtest's one substring filter.
Every other line,
the pool's creation and every marker check,
is the driver's own.
The change a daily round would need is one line per arm,
and the owner has not accepted it (the proposal's part "How an arm starts").

The three test names,
which are also the markers' subjects,
are `the_cancel_word_refuses_a_slot_no_removal_has_touched`,
`the_settling_word_settles_a_slot_whose_clone_is_gone` and `the_cancel_word_reverses_a_removal_a_kill_left`.

The container's build of the same words,
at the crate path the driver bakes,
is this:

```text
# the container's own build words, the driver's own with the job count and the cross-linker added
rm --recursive --force /opt/grammar-commands; mkdir --parents /opt/grammar-commands
tar --extract --gzip --file /srv/snapshot/subject.tar.gz --directory /opt/grammar-commands
cd /opt/grammar-commands/package/git-policy/cli
cargo zigbuild --release --tests --locked --features test-only-switches --jobs 4 \
  --target x86_64-unknown-linux-gnu.2.39 --message-format=json > /srv/out/build-messages.jsonl 2> /srv/out/build.log
jq --raw-output 'select(.reason=="compiler-artifact") | .executable // empty' /srv/out/build-messages.jsonl \
  | sort --unique > /srv/out/executables.txt
cd /opt/grammar-commands
sed 's|^/opt/grammar-commands/||' /srv/out/executables.txt > /srv/out/executables-relative.txt
tar --create --gzip --file /srv/out/artifacts.tar.gz --files-from /srv/out/executables-relative.txt
```

The arm then starts from the pushed binary,
at the path the container's `cargo` reported:

```text
# the arm, started from the pushed test binary instead of through cargo nextest, one of three
export CLI_GIT_ZFS_GRAMMAR_GUEST=mvm-<the guest's name>
export CLI_GIT_ZFS_GRAMMAR_POOL=zfsgrammarcommands
export CLI_GIT_ZFS_GRAMMAR_SBIN=/opt/openzfs-2.4.4/sbin
export CLI_GIT_ZFS_GRAMMAR_CHECKOUT=/home/zfs-grammar-commands-fixture/checkout
/opt/grammar-commands/package/git-policy/cli/target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash> --nocapture <the arm's test name>
```

The chain from the container's own log to the machine's own output is closed for both runs:
the test binary the container packed is 18,367,768 bytes with sha256 `1d9f14f6c32747ca00aa94b1287be26e566d7ffca617c10566284ce9847a6adc` and a `GLIBC_2.39` floor,
and the second outside run's machine answered the same digest for the file it held at that path before its arms ran (`ya-cs-outside-2-place.log.txt`).
The first outside run's place step asked `find` with a long option the guest's `find` refuses,
so it printed nothing;
its arms passed from the same path all the same,
and the defect is the round's own script and not the route's.

## How each arm was run

Every arm ran through the package's own mise task,
so the five OVHcloud names reached it from the worktree's encrypted file,
and every command stood in a shell whose working directory was the worktree named above.
The backend,
the size and the regions were words in front of the task:

```sh
# every arm's commands carried these three words, with the size of the arm being run
MVM_BACKEND=ovh MVM_OVH_FLAVOR=<b3-8-flex or b3-16-flex> MVM_OVH_REGIONS=<the eight regions other than the first one a create tries, in the order the update word prints them, joined by commas>
```

The control and the bigger machine's arm are the driver's own steps,
and a reader repeats one whole with the driver's own `all` word:

```sh
# package/git-policy/cli: the driver's own create, prepare, run and destroy on one rented machine
MVM_BACKEND=ovh MVM_OVH_FLAVOR=<size> MVM_OVH_REGIONS=<the list above> mise run //package/git-policy/cli:e2e:cancel-and-settle-commands -- all --name <guest> --log-dir <dir>
```

This round needed each step of that `all` separately,
because a step timed on its own clock is the whole point,
so it drove the driver's own helpers one step at a time with a step driver of its own (the run's scratch folder held it,
and it expires with that scratch).
The words it ran,
one command each,
were:

```text
node <round folder>/cancel-and-settle-round/step-driver.ts create      --name <guest> --log-dir <dir>
node <round folder>/cancel-and-settle-round/step-driver.ts prepare     --name <guest> --log-dir <dir>
node <round folder>/cancel-and-settle-round/step-driver.ts facts       --name <guest> --log-dir <dir>
node <round folder>/cancel-and-settle-round/step-driver.ts source-push --name <guest> --log-dir <dir>
node <round folder>/cancel-and-settle-round/step-driver.ts build       --name <guest> --log-dir <dir> --jobs <1>
node <round folder>/cancel-and-settle-round/step-driver.ts arms        --name <guest> --log-dir <dir>
node <round folder>/cancel-and-settle-round/step-driver.ts pull        --name <guest> --log-dir <dir>
node <round folder>/cancel-and-settle-round/step-driver.ts destroy     --name <guest> --log-dir <dir>
```

Those eight words are the driver's own code path:
`create`,
`prepare` and `destroy` call the ZFS recipe's own step,
`source-push` calls the driver's own `pushWorktreeSnapshot`,
`build` starts the driver's own build script as a detached guest script and waits for it,
`arms` starts the driver's own arm script the same way,
and `pull` pulls the arm log and runs the driver's own marker checks.
`facts` is this round's,
and the only change inside the driver's two scripts is the two clock lines the build prints around its compiler,
so that a step the guest timed itself has a line of its own.
The outside route's four words replace the last five:
`snapshot` makes the source tarball,
`slot-build` waits for a slot and runs the container build inside it,
`artifacts-push` pushes and unpacks it,
`arms-outside` starts the pushed binary,
and `pull-outside` reads the markers.

## The four facts of each machine

Every machine answered the same four things,
read before its preparation was trusted (`<guest>-machine.log.txt` beside this page):

- `ya-cs-inside-1` and `ya-cs-inside-2`:
  `Ubuntu 24.04.4 LTS`,
  kernel `6.8.0-136-generic`,
  `zfs-2.4.4-1` with `zfs-kmod-2.4.4-1`,
  2 vCPUs and `MemTotal` 7937928 kB,
  and the create's own line read `b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax`
- `ya-cs-outside-1` and `ya-cs-outside-2`:
  the same four,
  on the same size,
  with the same create line
- `ya-cs-big-1` and `ya-cs-big-2`:
  `Ubuntu 24.04.4 LTS`,
  kernel `6.8.0-136-generic`,
  `zfs-2.4.4-1` with `zfs-kmod-2.4.4-1`,
  4 vCPUs and `MemTotal` 15989952 kB,
  and the create's own line read `b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory, which OVHcloud lists as 16 GiB, 50 GB of disk), 0.179685 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax`

Every processor line read `AMD EPYC-Milan Processor`.
The image is the catalogue's `Ubuntu 24.04`,
which the recipe names for this backend when a driver names none.
Every machine stood in a region that was not the first one a create tries,
which the round's own `MVM_OVH_REGIONS` named;
the region is masked in every file here.

## The job count the bigger machine's build ran at

The proposal's rule derives a build's job count from the machine's memory and the build's own one-job peak:
`jobs = min(vCPUs, floor((MemTotal - 2.0 GiB) / the one-job peak))`.

The one-job peak read inside `ya-cs-inside-1` is `AnonPages` 7,341,284 kB,
which is 7.00 GiB (`ya-cs-inside-1-guest-memory.log.txt`).
`b3-16-flex` reads `MemTotal` 15,989,952 kB,
which is 15.25 GiB;
less the 2.0 GiB reserve that is 13.25 GiB,
which holds 1.94 of that peak.
So the rule gives this driver's build one job on `b3-16-flex`,
and the machine's four virtual CPUs go unused by the compiler.
That is not a prediction about two jobs:
two jobs would want about 13.7 GiB of anonymous pages against the 13.25 GiB the reserve leaves,
so the rule does not offer them.

Both `inside-b3-16-flex` runs therefore built at `--jobs 1`,
which is the same job count the driver pins for `b3-8-flex`.
The only place this round ran the same build at four jobs is the container on this host.

## The figures

Every figure below is one run.
`steps.tsv` holds each step's start and end on this host's clock,
and the build's line a second time from the guest's own clock;
`summary.tsv` holds one line an arm and run.
The billed window runs from the create being issued to the destroy returning,
and the wall clock runs from the arm's first step to its last.

### The control, `inside-standing` on `b3-8-flex`

- run 1,
  at 2026-11-29T20:11:48-05:00 to 2026-11-29T20:55:35-05:00:
  billed 2,626.5 s (43.8 minutes,
  CA$0.0715 at the size's hour),
  wall 2,629.8 s,
  and its build 1,659.5 s on this host's clock with 1,559 s of it on the guest's own (`grammar-commands-build.log` in `ya-cs-inside-1-build.log.txt`);
  its arms passed with all five `GRAMMAR` marker lines and no `SKIPPED` line;
  ratio to the control,
  1
- run 2,
  at 2026-11-29T22:09:47-05:00 to 2026-11-29T23:03:01-05:00:
  billed 3,193.9 s (53.2 minutes,
  CA$0.0869),
  wall 3,198.5 s,
  its build 2,060.1 s with 1,890 s on the guest's clock;
  arms passed;
  ratio to the control,
  1
- the two windows differ by 567.4 s,
  which is 21.6 percent of the shorter one,
  and that is this round's yardstick for the control

### `outside-standing` on `b3-8-flex`

- run 1,
  at 2026-11-29T21:00:22-05:00 to 2026-11-29T21:18:02-05:00:
  billed 1,036.1 s (17.3 minutes,
  CA$0.0282),
  wall 1,070.1 s,
  its arms passed,
  and its ratios to the control run nearest in time (run 1) are 0.394 billed and 0.407 wall
- run 2,
  at 2026-11-29T23:17:15-05:00 to 2026-11-29T23:34:40-05:00:
  billed 1,039.8 s (17.3 minutes,
  CA$0.0283),
  wall 1,051.6 s,
  arms passed,
  and its ratios to the control nearest in time (run 2) are 0.326 billed and 0.329 wall
- the two windows differ by 3.6 s,
  which is 0.35 percent,
  so this route's own spread is smaller than the control's by a factor of 158
- set against the other control as well,
  the four ratios are 0.324,
  0.394,
  0.326 and 0.396,
  so the ratio this route takes to a control is 0.32 to 0.40 whichever control stands in the denominator
- the wait for a slot,
  which is the one figure the owner's correction asks for on this route:
  0.0 s in run 1,
  because both slot files were free at the first attempt,
  and 281.0 s (4.7 minutes) in run 2,
  over 29 attempts at the two files between 2026-11-29T23:17:21-05:00 and 2026-11-29T23:22:02-05:00.
  That wait is in `wall-seconds` and not in `billed-seconds`,
  because the machine's create was issued after the slot was held

### `inside-b3-16-flex` on `b3-16-flex`

- run 1,
  at 2026-11-29T21:22:35-05:00 to 2026-11-29T22:02:41-05:00:
  billed 2,406.5 s (40.1 minutes,
  CA$0.1201),
  wall 2,413.3 s,
  its build 1,595.9 s with 1,492 s on the guest's clock;
  arms passed;
  ratios to the control nearest in time (run 1) are 0.916 billed and 0.918 wall
- run 2,
  at 2026-11-29T23:40:12-05:00 to 2026-11-30T00:19:22-05:00:
  billed 2,350.0 s (39.2 minutes,
  CA$0.1173),
  wall 2,358.6 s,
  its build 1,661.3 s with 1,561 s on the guest's clock;
  arms passed;
  ratios to the control nearest in time (run 2) are 0.736 billed and 0.737 wall
- the two windows differ by 56.5 s,
  which is 2.4 percent
- **no difference is claimed between this arm and the control.**
  Its two windows lie below both control windows,
  but the gap to the shorter control is 220.0 s and the control's own two windows differ by 567.4 s,
  so the gap is smaller than the control's spread.
  Set against the other control as well,
  its four ratios are 0.736,
  0.753,
  0.895 and 0.916.
  What this arm does show is a mechanism and not a saving:
  what the build left on each size,
  below.

### What the arms do not separate

The two `outside` windows were made in the same two hours as the two control windows,
but no arm alternated with its control within a single pair of hours,
because one machine was alive at a time and the arms ran in the order the brief named.
The billed and wall windows above are therefore windows beside windows,
and the ratios are the sum of that comparison,
with the control's own 21.6 percent spread as the yardstick for what counts.

## The build inside on each size, and the container build outside

### Inside, sampled every five seconds through the build

Each inner arm's machine answered its own `/proc/meminfo` through the build,
and the peak below is the highest `AnonPages` in the samples the guest's own clock puts between the two lines its build wrote around the compiler (`<guest>-guest-memory.log.txt`):

- `ya-cs-inside-1`:
  `AnonPages` 7,341,284 kB (7.00 GiB),
  `MemAvailable` down to 165,356 kB (0.16 GiB),
  and its 6 GiB swap file in use in 143 of the file's 325 samples,
  at most 160,168 kB;
- `ya-cs-inside-2`:
  `AnonPages` 7,270,912 kB (6.93 GiB),
  `MemAvailable` down to 200,108 kB (0.19 GiB),
  swap in use in 171 of 403 samples,
  at most 185,448 kB;
- `ya-cs-big-1`:
  `AnonPages` 7,452,544 kB (7.11 GiB),
  `MemAvailable` never below 7,959,856 kB (7.59 GiB),
  and its swap file never written to in 310 samples;
- `ya-cs-big-2`:
  `AnonPages` 7,441,048 kB (7.10 GiB),
  `MemAvailable` never below 8,015,684 kB (7.64 GiB),
  swap unused in 323 samples.

So the build holds the same 6.9 to 7.1 GiB of anonymous pages on either size,
it leaves the size rounds name with 0.16 to 0.19 GiB of available memory and reaches for swap there,
and it leaves 7.6 GiB free on `b3-16-flex`.
That is what the bigger machine buys this driver's build:
headroom and no swap,
not a job count.

### Outside, the container on this host

Both container builds took the same shape:
one `podman run` in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=12G`,
`CPUQuota=500%`,
`TasksMax=8192`,
`IOWeight=1` and `RuntimeMaxSec=3600`,
as `--cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10`,
at `--jobs 4`,
inside one of the two slot files.
The peak is the container's own `memory.peak`,
which the container printed from its cgroup.

- run 1:
  the container's whole hold 644 s,
  its `cargo` 620 s,
  its `memory.peak` 9,938,595,840 bytes (9.26 GiB),
  and its artifacts tarball 57,255,172 bytes;
- run 2:
  the container's whole hold 505 s,
  its `cargo` 492 s,
  its `memory.peak` 9,746,239,488 bytes (9.08 GiB),
  and its artifacts tarball 57,255,112 bytes.
- the two `memory.peak` readings differ by 0.18 GiB and the two `cargo` windows by 128 s (20.6 percent);
- 9.26 GiB of a container capped at `--memory 10g` is 93 percent of its cap,
  so this build sits close to the bound the coordinating session set,
  and a larger driver's build would need a larger cap
- the image was not built by this round:
  `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` stood before the first container build,
  built about nine minutes earlier by another round of this measurement,
  and both of this round's phase logs say `image-build-not-needed` with their own clock.
  Both runs' image line reads `PRETTY_NAME=CachyOS` and `ldd (GNU libc) 2.44`,
  with `rustc 1.100.0` and `cargo 1.100.0` from the recipe's pinned toolchain,
  and every artifact's floor is `GLIBC_2.39`,
  which is the guest's own.
- the artifacts are five executables for this driver's `--tests` words:
  the wrapper at 32,543,048 bytes,
  the `native_binary` test binary the arms need at 18,367,768 bytes,
  and three others the driver's arms never start.
  One of those three,
  `git_policy_cli-3f908f64b5174fe1` at 92,803,192 bytes,
  bakes this host's checkout path 72 times,
  which is a fact about that test target and not about the arm;
  the `native_binary` binary bakes the crate path 29 times and this host's checkout once,
  which is the fixture string the proposal's own part records.

## This host while the round ran, and the two slot files

The two slot files are `/home/user/temp/agent/guest-build-measurement-of-2026-11-29-two-slots-for-container-builds-on-this-machine/slot-one` and `slot-two`,
and the coordinating session picked two slots and four jobs from two readings rather than from a measurement of what this machine carries.
What this host held while the builds ran,
as this round's own readings (`host-load-before.log` and `host-load-after.log` in each run's folder,
and two readings this round made before its first arm):

- 2026-11-29T19:51:42-05:00,
  before any arm:
  `MemAvailable` 15,008 MB of 63,152 MB,
  32 processors,
  and a load average of 134.99 read at 20:00:31;
- `ya-cs-inside-2`,
  at 22:09:47:
  load average 44.11,
  `MemAvailable` 11,630,972 kB;
- `ya-cs-outside-2`,
  at 23:17:15:
  load average 30.99,
  `MemAvailable` 12,946,984 kB,
  and at 23:34:40,
  when the arm ended:
  28.87 and 11,977,060 kB;
- `ya-cs-big-2`,
  at 23:40:12:
  load average 14.63,
  `MemAvailable` 27,561,112 kB,
  and at 00:19:22:
  10.87 and 27,654,292 kB.

The three earlier arms' windows hold no reading of this host,
because the round's own load reading was written wrongly until run 2 of the control and its first two arms have no such file.
The container builds of run 1 and run 2 ran while this host had about 10 to 13 GiB of memory available and a load average of 30 to 44,
beside other rounds' builds;
a driver at four jobs took 9.08 to 9.26 GiB of it.
This round never started a second container build to compare or to make load,
and it never ran two builds at once.

## What each route stores for good and gives up, as this driver would run it every day

### `inside-standing`

Stores for good:
nothing.
No image,
no script,
no size of its own,
and the driver as it stands.
Gives up:
the minutes the machine bills while its own compiler runs,
which is the longest step of the round (27 to 34 minutes of a 44 to 53 minute window);
the machine's own memory for the compiler,
which reaches 7.0 GiB of anonymous pages and 0.16 GiB of available memory on the size rounds name;
and the build's own time is the least predictable figure this round measured,
a 21.6 percent spread between two runs on the same size.

### `outside-standing`

Stores for good:
the shared CachyOS image under its tag,
which this round found standing and left standing (3.83 GB on this host);
one artifacts tarball per round in the run's log folder (57.3 MB for this driver's `--tests` build);
a container build of 4 CPUs and 10 GiB of this host for 8.4 to 10.7 minutes a round;
the discipline of the two slot files,
because a round that finds both held waits (281 s in this round's second run);
and one line per arm changed in the driver,
which the owner has not accepted.
Gives up:
the driver's own arm step as it stands (nextest's filterset language,
nextest's one process per test,
its status levels and its slow-log line);
the driver's own job count,
because the container built at four where the driver pins one;
and a 57 MB push into the machine in place of a compile,
which took 61 to 79 s.
It also gives up nothing on the machine's memory:
what the arm needs there is under 0.1 GiB,
as the proposal's own outside cell measured,
and this round's own place and arm steps added no sampler.

### `inside-b3-16-flex`

Stores for good:
the size named in the round's own task command (`MVM_OVH_FLAVOR=b3-16-flex`),
and a job count somewhere outside the driver,
because the driver's build step writes `--jobs 1` into its own text and this arm ran the same one job.
Gives up:
16,000 MiB of a region's 25,000 MiB quota for the round's whole life,
where 8,000 MiB holds a place three times over,
and about 1.83 times the hourly money (CA$0.179685 against CA$0.097985);
and it buys almost nothing on the clock for this driver,
because the rule's job count for this build is one on either size,
so the shorter window is the preparation's (397 to 486 s against 649 to 808 s) and not the compiler's.

## What was not measured, and why

- A third run of any arm:
  two were asked for and two were made.
- The driver's own `all` step end to end through its own command line:
  this round split the driver's `run` step into the steps it had to time,
  so its control's window holds a `facts` step of 36.7 to 84.4 s and a memory sampler the driver's own `all` does not have.
  The build's step also exceeds the guest's own cargo window by 100 to 170 s,
  which is the two pushes of the step's own script,
  the host's 15 s poll and the sampler's start and pull.
- Whether `cargo nextest run` works in a guest over a pushed `target` folder:
  the proposal prices that shape and nothing ran it,
  and this round's control used the driver's own nextest words only because its build ran in the guest.
- A build of this driver's test binaries in a container at any job count but four.
- What two container builds at once do to each other on this host:
  two slots are the coordinating session's pick,
  and this round held one at a time.
- Any sampler on the outside route's machine:
  no build runs there,
  and the arm's own footprint is the proposal's figure and not this round's.
- The image build's own time:
  the tag stood,
  so this round never built it.
- The cost of either route on a machine smaller than `b3-8-flex`.
- What the crate split will do to these figures.

## The files in this folder

- `README.md`:
  this page.
- `steps.tsv`:
  one line a step,
  with `arm`,
  `run`,
  `size`,
  `jobs`,
  `step`,
  `start`,
  `end`,
  `seconds` and `read-from`.
  Two step words are this round's own and not the brief's:
  `facts` is the step that reads a machine's release,
  kernel,
  OpenZFS version and memory before its preparation is trusted,
  and `snapshot` is the host step that makes the source tarball the container mounts,
  which the outside route needs before it can hold a slot.
- `summary.tsv`:
  one line an arm and run,
  with the billed window,
  the wall clock,
  the build's own seconds and peak,
  the marker verdict,
  and the two ratios to the control run nearest in time.
- `ya-cs-inside-1-…` and `ya-cs-inside-2-…`:
  `machine.log.txt` holds what the machine answered about itself and `mvm`'s own lines for its create and its destroy,
  `build.log.txt` the guest's own build step,
  `arm.log.txt` the arm log the driver's checks read,
  and `guest-memory.log.txt` the machine's `/proc/meminfo` every five seconds through the build.
- `ya-cs-outside-1-…` and `ya-cs-outside-2-…`:
  `machine.log.txt` as above,
  `build.log.txt` the container build's own log and the container's cargo output,
  `arm.log.txt` the arm log,
  and `place.log.txt` what the machine held at the crate path after the artifacts were unpacked and the compiler on that step's `PATH`.
- `ya-cs-big-1-…` and `ya-cs-big-2-…`:
  the same four files as the control's.

Every file was written through one masking script of the round's own,
which replaces an IPv4 or IPv6 address,
a UUID,
a 32-digit hexadecimal identifier,
a systemd invocation identifier,
a host name under the provider's own domain suffix,
a key fingerprint label,
SSH key material,
an `ephemeral-` name and the region a machine stood in.

## The checks this round ran against itself

- a script of the round's own read `steps.tsv` and `summary.tsv` back,
  checked that every line holds every column,
  and checked that each `seconds` is its `end` less its `start`:
  it printed `steps.tsv: 56 lines` and `summary.tsv: 6 lines`,
  every column filled and every `seconds` equal to its clocks' difference;
- the repository's linter read this page from the worktree's root and printed no finding on any line this round wrote;
- `pandoc --from=gfm --to=html5` read this page and its output was read as rendered;
- `git status --short` and `git diff --name-only origin/main...HEAD` name files in this folder and nothing outside it;
- the branch's added lines,
  its new files' names and its commit messages were searched for a billed run's traces,
  and the search's commands and counts stand in the round's report to the coordinating session.

## What the owner has to decide

Nothing of this round's own.
The one decision this round bears on is the proposal's,
and it is asked there and not here:
a guest round cannot take the outside route as the driver stands,
and the line it needs changed is one per arm,
which the proposal asks under "How an arm starts".
This page gives that question this driver's numbers and takes no position on them,
and it ranks nothing:
the round that ranks the routes from every round's figures runs after this one.
