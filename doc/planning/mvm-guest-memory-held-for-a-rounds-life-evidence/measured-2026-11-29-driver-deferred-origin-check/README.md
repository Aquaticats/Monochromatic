# The deferred-origin check's round: its build inside, outside, and inside a bigger machine

This folder is one measurement round's evidence,
for the driver `package/git-policy/cli/e2e/deferred-origin-check-guest.ts`,
and for the three routes the page's part "The route with the fewest minutes" leaves open for a guest round:

- `inside-standing`:
  today's route,
  the driver's own build inside a `b3-8-flex` machine,
  at the job count its build step fixes;
- `outside-standing`:
  the driver's test binaries built in a container on this machine while a machine of the same size is created and
  prepared,
  pushed in,
  and the arms started from the pushed binary;
- `inside-b3-16-flex`:
  the same in-guest build in the next flexible size up,
  at the job count the page's part "A larger size,
   building inside at more jobs" derives for it.

It is written by an agent.
It is **unapproved and non-final**:
the owner declares the work complete,
and the round that ranks the routes from every round's figures runs after this one.
Nothing here is a recommendation,
and no figure here is a difference unless it is larger than the spread this round's own repeated runs showed.

The tree is the branch
`docs/git-policy-cli-guest-build-measurement-the-deferred-origin-check-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
made from `main` at `a0c3186926`.
This round changed no source file:
the driver,
`mvm`,
and every package are what `main` holds,
and the scripts that drove the arms are the round's own,
in its scratch folder,
committed nowhere.
The driver file's last commit before this round is `77f97ebf5b` (2026-11-28T07:39:09-05:00).

## What the driver's arms start, and what its build words are

The driver's build step,
as the file stands at `e2e/deferred-origin-check-guest.ts:220`:

```text
cargo test --release --lib --no-run --locked --features test-only-switches -j 1
```

The page's list that begins "one line for each of the eighteen drivers" gives this driver's build words as
`test --release --lib --no-run --locked --features test-only-switches -j 1`,
counts it among the fourteen drivers that pass `--features test-only-switches`,
and among the thirteen that cap cargo's job count at one job.
All three hold against the file as it stands,
and `ls package/git-policy/cli/e2e/*-guest.ts` counts eighteen drivers,
as the page says.

One thing differs between the page's account and the tree:
the citations `e2e/deferred-origin-check-guest.ts:214` and `:246`,
in `package/git-policy/cli/e2e/README.md`'s "Guest work that runs longer than the agent's safe length",
no longer resolve to those two calls.
The build's `guest()` call is at `:224` and the arm's at `:256` as the file stands.
The two bounds that paragraph states are right:
2,400 s for the build and 900 s for the arm.

The driver's arm step,
as the file stands at `e2e/deferred-origin-check-guest.ts:241`:

```text
cargo nextest run --release --locked --features test-only-switches --lib --run-ignored all \
  --no-capture --status-level all --filterset "test(the_deferred_origin_guest_arms)"
```

So the arms start a `cargo nextest run` of the library's test target,
and not a binary by its path.
That is what stops a pushed binary from being started the way the driver's arm starts it,
and the section "What the outside route gives up" states it with the probe that showed it.

The driver's crate path inside the guest is `/opt/deferred-origin-check`,
which its scripts and its binaries bake,
and the arm reads four variables:
`CLI_GIT_ZFS_DEFERRED_ORIGIN_GUEST`,
`CLI_GIT_ZFS_DEFERRED_ORIGIN_POOL`,
`CLI_GIT_ZFS_DEFERRED_ORIGIN_PREFIX` and `CLI_GIT_ZFS_DEFERRED_ORIGIN_ROOT`.

## The arms as they were run

Every machine was asked for through the driver's own `mise` task,
which is the only thing in this worktree handed the five OVHcloud names,
and one machine was alive at a time:

```sh
# package/git-policy/cli: one step of the driver, on a rented machine
MVM_BACKEND=ovh MVM_OVH_FLAVOR=<size> MVM_OVH_REGIONS=<the regions, in order> \
  mise run //package/git-policy/cli:e2e:deferred-origin-check -- <step> --name <yb-name> --log-dir <dir>
```

The regions given to every create,
in the order `mise run //package/mvm/cli:run -- --backend ovh update` printed them,
with the first left out because it is the only region whose quota holds the 8 and 16 vCPU sizes six rounds beside this
one measure:

```text
DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1
```

The quota those regions answered at 2026-11-30T01:05:15Z,
before this round's first create
(`mise run //package/mvm/cli:run -- --backend ovh update`,
which makes nothing):

- the first region,
  left out of every create:
  2 of 8 instances,
  4 of 34 cores and 16,000 of 44,000 MB of memory used,
  which was two 8 GiB machines of another round's;
- each of the eight regions given to the creates:
  0 of 3 instances,
  0 of 6 cores and 0 of 25,000 MB of memory used.

Each of those regions holds one `b3-16-flex` and one `b3-8-flex`,
or three `b3-8-flex`.
No create of this round was refused for room,
so this round has no `wait-for-room` line.

The machine's size line,
as the create printed it for the `b3-8-flex` machines
(`inside-standing-run-1-create.log.txt`):

```text
the size named outright, made as typed, is b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk)
```

and for the `b3-16-flex` machine
(`inside-b3-16-flex-run-1-create.log.txt`):

```text
the size named outright, made as typed, is b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory, which OVHcloud lists as 16 GiB, 50 GB of disk)
```

Each of those two lines goes on in the create's own words with a price and with the region it chose;
the price is left out here,
and every file in this folder has the region masked,
because no file of this round says which region a machine of its own stood in.

### The four facts of each machine

Every machine answered the same four facts,
read after its preparation installed the userspace the arms need:

- `yb-doc-i1`,
  `yb-doc-i1b`,
  `yb-doc-i2`,
  `yb-doc-o1`,
  `yb-doc-o3`,
  `yb-doc-o4` and `yb-doc-o5`:
  Ubuntu 24.04.4 LTS,
  kernel `6.8.0-136-generic`,
  OpenZFS `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`,
  and `b3-8-flex` with 2 vCPUs and `MemTotal` 7,937,936 kB;
- `yb-doc-b1` and `yb-doc-b2`:
  Ubuntu 24.04.4 LTS,
  kernel `6.8.0-136-generic`,
  OpenZFS `zfs-2.4.4-1`,
  and `b3-16-flex` with 4 vCPUs and `MemTotal` 15,989,964 kB.

Every one of them named `AMD EPYC-Milan Processor` as its processor.

### The steps this round names of its own

`steps.tsv` uses the brief's twelve step names where one fits,
and these names of the round's own where none does:

- `snapshot`:
  the host-side copy of the wrapper and its tarball,
  on this host,
  before anything is rented;
- `guest-facts`:
  the four facts above,
  read through `mvm exec`;
- `start-sampler` and `stop-sampler`:
  the round's sampler started in the guest and stopped after the arm;
- `run-step`:
  the driver's own `run` step as one step,
  inside whose span the three phases `source-push`,
   `build`,
   `arms` and `pull` are timed from the step's own logs;
- `unpack-source`:
  the source tarball unpacked at the driver's crate path in the outside arm,
  which its arm's script changes into;
- `probe-driver-arm-line`:
  in the attempt kept beside this folder,
  the driver's own arm line started from a pushed binary to show what it does.

## The figures

`summary.tsv` holds one line an arm and run,
and `steps.tsv` holds every step behind them.
Each of its host-clock stamps is this host's clock to the second,
and its milliseconds are set so that the end is the start plus the step's own measured span,
which is why the two stamps differ by exactly the `seconds` column.
A guest-log stamp is the guest's own clock,
read from the log the guest wrote.
A control's own ratios are `1`,
and every other line's ratios are set beside the `inside-standing` run made nearest to it in time.

The three first runs are one each,
and the three second runs give the spread this round measured on unchanged input.

The control,
`inside-standing` on `b3-8-flex` at one job
(`steps.tsv`,
`inside-standing-run-1-*`):

- create 253.957 s,
  prepare 656.571 s,
  the driver's whole `run` step 1,275.949 s,
  of which the source push 11.055 s,
  the build 1,221.433 s by this host's clock and 1,213 s by the guest's,
  the arms 12.462 s and 2 s,
  and the pull of the arm's log 9.649 s,
  the sampler's stop 18.609 s,
  and the destroy 41.147 s;
- the billed window,
  from the create being issued to the destroy returning,
  is 2,289.7 s,
  and the arm's wall is the same 2,289.7 s,
  because nothing of this route waits outside the machine;
- the build's peak,
  from the guest's own `/proc/meminfo` every 2 s over the build's window:
  `AnonPages` 7,460,116 kB (7.11 GiB),
  `MemAvailable` never below 76,600 kB (74.8 MiB),
  and no swap at all,
  because this driver's guest has no swap file;
- the arms passed,
  with all six `DEFERRED` marker lines and no `SKIPPED` line,
  and one test passed in 0.31 s.

`inside-b3-16-flex` at two jobs
(`steps.tsv`,
`inside-b3-16-flex-run-1-*`):

- create 99.361 s,
  prepare 405.896 s,
  the build 748.169 s by this host's clock and 707 s by the guest's,
  the arms 10.149 s,
  and the destroy 45.649 s;
- billed and wall 1,393.4 s,
  which is 0.609 of the control's window;
- the build's peak:
  `AnonPages` 7,683,332 kB (7.33 GiB),
  `MemAvailable` never below 7,700,572 kB (7.34 GiB),
  and no swap;
- the arms passed.

So two jobs in the bigger machine took 707 s where one job in the named size took 1,213 s,
and the peak rose by 0.22 GiB while `MemAvailable` stayed above 7.3 GiB,
which is what the page's rule predicted:
this size's job count is capped by its virtual CPUs and not by its memory.

`outside-standing` at four jobs
(`steps.tsv`,
`outside-standing-run-1-*`):

- the snapshot and its tarball 35.690 s on this host,
  then a wait for a container-build slot of 328.740 s;
- create 74.918 s,
  the container build 772.260 s,
  and the preparation 647.877 s beside it,
  both issued at the same moment once the slot was held;
- the guest's own facts 7.434 s,
  the sampler's start 8.272 s,
  the source push 12.268 s,
  the unpack at the crate path 6.862 s,
  the artifacts push 33.014 s,
  the arm 8.016 s,
  the pull of the arm's log 6.820 s,
  the sampler's stop 6.926 s,
  and the destroy 33.794 s;
- billed 977.6 s,
  which is 0.474 of the control window nearest to it in time,
  which is `inside-standing` run 2,
  and 0.427 of the control run made before it;
- wall 1,343.1 s,
  which is 0.652 of that nearest control,
  and holds the 328.740 s wait for a slot that a rented machine did not bill;
- the container's own `memory.peak` 10,366,566,400 bytes (9.65 GiB),
  and `cargo`'s own line `Finished ... in 12m 25s`;
- the arms passed,
  with all six markers read from the pushed binary started directly,
  in 0.30 s.

The container build read a host that another round's container build shared:
its `host-load/before-slot.txt` holds load 76.05,
131.95 and 138.48,
and 13,253,244 kB of `MemAvailable`,
at 2026-11-29T23:02:21-05:00.

### The second runs, and the spread

Each arm was run a second time in the same hours,
and the spread of the two runs of each arm is what a difference has to beat.

The figures of the second runs,
with the same steps as their first runs
(`steps.tsv`,
the `run` column's `2`):

`inside-standing` on `b3-8-flex` at one job:

- create 98.583 s,
  prepare 627.980 s,
  the driver's whole `run` step 1,251.760 s,
  of which the source push 11.054 s,
  the build 1,210.003 s by this host's clock and 1,199 s by the guest's,
  the arms 7.838 s and 1 s,
  and the pull of the arm's log under a tenth of a second;
- billed and wall 2,061.5 s;
- the build's peak:
  `AnonPages` 7,474,040 kB (7.13 GiB),
  `MemAvailable` never below 110,072 kB (107.5 MiB),
  and no swap;
- the arms passed,
  with all six markers and one test passed.

`inside-b3-16-flex` at two jobs:

- create 73.885 s,
  prepare 378.769 s,
  the build 694.512 s by this host's clock and 648.516 s by the guest's,
  the arms 5.372 s and 0.727 s,
  and the destroy 28.940 s;
- billed and wall 1,252.8 s,
  which is 0.608 of the control run beside it;
- the build's peak:
  `AnonPages` 7,724,984 kB (7.37 GiB),
  `MemAvailable` never below 7,679,804 kB (7.32 GiB),
  and no swap;
- the arms passed.

`outside-standing` at four jobs:

- the snapshot 3.288 s,
  a wait for a container-build slot of 380.723 s,
  create 99.626 s,
  the container build 444.655 s,
  the preparation 625.940 s beside it,
  the guest's facts 7.446 s,
  the sampler's start 8.845 s,
  the source push 14.142 s,
  the unpack 8.443 s,
  the artifacts push 28.353 s,
  the arm 10.204 s,
  the pull 8.959 s,
  the sampler's stop 11.615 s,
  and the destroy 35.974 s;
- billed 869.8 s,
  which is 0.422 of the control run beside it,
  and wall 1,253.9 s,
  which is 0.608 of that control;
- the container's `memory.peak` is exactly 10,737,418,240 bytes,
  which is the container's own bound,
  and `cargo`'s own line read `Finished ... in 7m 13s`;
- the arms passed,
  with all six markers read from the pushed binary started directly.

The spread this round measured on unchanged input:

- the control's two windows are 2,289.7 s and 2,061.5 s,
  228.2 s or 11 percent apart,
  so a difference on the billed axis smaller than about a fifth of an hour is no finding here;
- the two builds inside the named size are 1,213 s and 1,199 s by the guest's clock,
  14 s or 1.2 percent apart;
- the bigger machine's two windows are 1,393.4 s and 1,252.8 s,
  140.6 s or 11 percent apart,
  and its two builds 707 s and 648.5 s;
- the container's two builds are 772.260 s and 444.655 s,
  327.6 s or 74 percent apart,
  on the same input,
  the same image and the same four jobs.
  The host's own load explains that:
  the first ran with two container builds on a machine whose load was 76 to 138 and which had 13,253,244 kB of
  `MemAvailable`,
  and the second with load 11 to 38 and 22,956,020 kB.

So each arm's two runs agree on which route is shorter,
and the container build's own figure is the one that moves most,
because another round's build shared this machine in the first hours of this round.

### What the figures do not say

- The inside peak is the guest's `AnonPages`,
  and the outside peak is the container's `memory.peak`,
  which counts page cache.
  The page says the same of its own figures,
  and the two are set beside each other as what each machine held,
  never as one quantity.
- The container's `memory.peak` in the second outside run is exactly 10,737,418,240 bytes,
  which is the container's own `--memory 10g` bound,
  so that run's peak was cut by its bound and is a floor.
- The guest's own clock has a resolution of one second where the arm scripts printed seconds,
  so an arm of under a second shows as `0.000 s` in the guest-log line of the first outside run,
  and the host-clock line beside it is the figure to read.

## What the outside route gives up

The driver's arms cannot be started from a binary built outside the guest as the driver stands.
The probe on machine `yb-doc-o4` shows the reason in the guest's own words
(`keep/attempt-outside-standing-machine-yb-doc-o4/`):

- the arm's line is a build,
  not a start:
  `e2e/deferred-origin-check-guest.ts:241` runs `cargo nextest run`,
   which is `cargo test --no-run` and then a run,
  so a compiler and a dependency tree are what it needs first;
- the pushed binary sits where `cargo zigbuild` puts it,
  under `target/x86_64-unknown-linux-gnu/release/`,
  and the arm's line names no `--target`,
  so cargo looks in `target/release/` and never reads that file;
- the probe,
  started as the arm is started and with the compiler the preparation installed,
  printed `Updating crates.io index`,
  then a page of `Downloaded` lines,
  then `Compiling` lines,
  and was ended at its 90 s bound:
  it rebuilt instead of running the pushed binary.

What starts it instead is the design's own start,
which both outside runs used:
the pushed test binary started directly,
with libtest's filter for `the_deferred_origin_guest_arms`,
`--include-ignored` and `--nocapture`,
and the driver's four variables,
and the markers read back out of the log it wrote.
That start needs a change to the driver's arm step,
which no commit of this round makes.

One more thing the outside route gives up:
`cargo zigbuild` has no `--no-run` and no `test` subcommand
(the image's own `cargo zigbuild --help` is in `image-build.log.txt`),
so the container build makes every test target of the crate,
where the driver's own build makes the library's test target alone.
The 772 s and 445 s container builds are therefore an upper bound on what this driver's own target set would cost
in a container.

## What each route stores for good and gives up

Each route as this driver would run it every day,
with what would have to be kept and what it gives up.
No recommendation is made here.

### `inside-standing`

What it stores for good:
nothing.
The driver,
its build step and its arm step run as they stand,
and no file of the repository changes.

What it gives up:
the minutes its guest spends compiling,
which are the machine's billed minutes,
and the whole machine's attention while it compiles.

### `outside-standing`

What it stores for good:

- a container image kept on the building machine,
  under a tag,
  which the first round to hold a slot builds and every later round reuses:
  here `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
  built by another round at 2026-11-30T01:53:40Z and found standing by this one;
- a build step in each round,
  which the design puts in a helper the driver calls,
  and which no commit of this round makes;
- a place for the pushed artifacts in the guest,
  which is the crate path the driver already bakes,
  so nothing new;
- a direct start of the test binary in the arm,
  which is a change to the driver's arm step;
- a slot held while the container builds,
  so that this machine's builds do not overrun it:
  two slots,
  four jobs and the shared tag are the coordinating session's picks,
  and this round's waits for a slot were 328.740 s and 380.723 s.

What it gives up:

- the driver's own arm line,
  which cannot start a pushed binary,
  as the section above states;
- the driver's own target set,
  because `cargo zigbuild` builds every test target;
- the container's memory bound:
  at four jobs this crate's build peaked at 9.65 GiB and then at its 10 GiB bound,
  so the bound is what the build's own peak sits against;
- the room the whole machine's arrival no longer needs,
  but the machine still bills for its create,
  its preparation and its pushes;
- a wait for a slot,
  which is not billed but is time on the clock,
  and which was 5.5 and 6.3 minutes in this round's two runs.

### `inside-b3-16-flex`

What it stores for good:

- the size named in the round's command,
  which is one more word than today's;
- a job count for the build,
  which the driver's build step fixes at one job,
  so the driver would need an option for it,
  or a round would run the build itself as this round did;
- nothing else.

What it gives up:

- the smaller size's price per hour,
  which is not weighed here;
- the smaller size's smaller room in the quota,
  which this round did not measure;
- the build's peak memory,
  which rose by 0.22 GiB at two jobs,
  so a heavier driver's build would need more than this size holds:
  the page's part states the same for the two drivers that build the library's test binary.

## The attempts that measured nothing

Two machines of this round ran no arm of either outside or inside run,
and both are kept for what they say about the route and about a round's own scripts.

`yb-doc-i1` (2026-11-29T20:23:45-05:00 to 21:04:27-05:00) was the first attempt at `inside-standing`.
Its arms passed,
with all six markers and one test passed in 0.31 s,
and its build took 1,233.9 s by this host's clock.
It is no run of the arm,
because the round's first scripts handed `mvm exec` a multi-line script as one argument,
and `mvm exec` joins the words after `--` into one command line without quoting them:
the guest's shell ran `sh -ec set -eu` and then each later line as a separate command,
so the sampler was started that way and `setsid` refused it
(`setsid: no command specified` in the guest's `/mvm/shared/sampler.log`).
Nothing sampled the machine,
so the arm has no build peak,
and the round rebuilt every guest command line through the driver's own `guestCommandLine`,
which quotes the script as one word and asks for root where the backend needs it.
The attempt's lines are in `keep/attempt-inside-standing-machine-yb-doc-i1/`,
with its step table as `attempt-steps.tsv`.

`yb-doc-o1` (2026-11-29T21:47:02-05:00 to 22:29:00-05:00) was the first attempt at `outside-standing`.
Its create and its preparation ran,
and its container build failed in 30 s because the round's own script wrote the snapshot tarball outside the folder
the container mounts,
so `tar` found no archive at `/srv/snapshot/subject.tar.gz`.
The container build was retried at two jobs by the round's own memory rule and failed the same way,
and the machine was destroyed as soon as the wrapper returned.
Its lines are in `keep/attempt-outside-standing-machine-yb-doc-o1/`.

`yb-doc-o4` (2026-11-29T23:30:29-05:00 to 23:46:35-05:00) ran the arm and the probe:
its arm passed in 0.30 s with all six markers,
and its probe is the evidence of the section above.
It is no run of the arm,
because the probe's nonzero status stopped the round's own script before its destroy,
so the machine billed 2.5 minutes past its arm and its step table has no destroy line of the script's own.
Its lines are in `keep/attempt-outside-standing-machine-yb-doc-o4/`.

## What each file is

- `steps.tsv`:
  one line a step of every arm,
  with the brief's columns;
- `summary.tsv`:
  one line an arm and run,
  with the ratios beside the control run made nearest to it in time;
- `<arm>-run-<n>-create.log.txt`:
  `mvm`'s own lines for that machine's create;
- `<arm>-run-<n>-create-step.log.txt` and `-create-driver-output.log.txt`:
  the step's own log and what the driver printed for it;
- `<arm>-run-<n>-kernel-release.log.txt` and `-guest-facts.log.txt`:
  what the machine answered about its release,
  its kernel,
  its memory and its OpenZFS;
- `<arm>-run-<n>-prepare-step.log.txt`:
  the step's own log of the preparation;
- `<arm>-run-<n>-sampler-samples.tsv.txt`:
  the guest's `/proc/meminfo` every 2 s,
  with the two log files' own times beside it;
- `<arm>-run-<n>-memory-peaks.txt`:
  the window and the peak read from those samples;
- `<arm>-run-<n>-crate-build.log.txt`:
  the in-guest build's own log and its last lines;
- `<arm>-run-<n>-arm.log.txt`:
  the arms' whole log,
  with the six `DEFERRED` lines and the test result;
- `<arm>-run-<n>-container-build.log.txt`:
  the container's own log,
  with the image it started from,
  the form of the build,
  `cargo`'s own `Finished` line and the container's `memory.peak`;
- `<arm>-run-<n>-container-artifacts-meta.tsv.txt`:
  every artifact cargo reported,
  its target name,
  its kind and whether it is a test;
- `<arm>-run-<n>-container-arm-binary.txt`:
  the artifact the arm started;
- `<arm>-run-<n>-host-before-slot.txt`:
  this host's load average and available memory before the wait for a slot;
- `image-build.log.txt`:
  what the round found of the shared image and what it carries;
- `<arm>-run-<n>-arm-step.log.txt`:
  the arm step's own log in the guest;
- `<arm>-run-<n>-push.log.txt`,
  `-shared-folder.log.txt` and `-tar-snapshot.log.txt`:
  the pushes,
  the folder a pushed file lands in,
  and the tarball the driver made;
- `<arm>-run-<n>-place-artifacts.log.txt` and `-unpack-source.log.txt`:
  what the guest held at the crate path after each unpack,
  with each file's digest;
- `<arm>-run-<n>-prepare-overlapped.log.txt` and `-prepare-driver-output.log.txt`:
  the outside arm's preparation,
  which ran beside its container build;
- `<arm>-run-<n>-sampler-start.log.txt` and `-sampler-stop.log.txt`:
  the sampler's own two steps in the guest;
- `<arm>-run-<n>-overlapped-step-times.tsv.txt`:
  the create,
  the container build and the preparation as the overlapped command timed them;
- `<arm>-run-<n>-container-executables-any.txt`:
  every executable cargo reported;
- `<arm>-run-<n>-record.json.txt`:
  the arm's own record,
  which `summary.tsv` was written from;
- `<arm>-run-<n>-listing-count.txt`:
  the two counts a listing left,
  and nothing else of it;
- the three folders named `attempt-...`:
  the three attempts' own files.

## The search of this branch for a billed run's traces

The search is the one the brief names,
run from the worktree's root over the added lines of `git diff origin/main...HEAD`,
the branch's commit messages and the names of its new files:

```sh
# the round's scratch folder: the audit script kept there
sh scripts/audit-branch.sh
```

Its patterns and the lines each found in the final branch are in the closing report;
at the time this file was written the search found nothing,
and the mask every log in this folder passed through is what removed an address,
a provider's identifier,
a host name under the provider's domain,
a run of 32 hexadecimal digits,
the label a public key's own digest carries and SSH key material,
and the region a machine of this round stood in.

## The machines this round made

Nine machines,
each one alive at a time,
each destroyed by its own name,
and none of them left:

- `yb-doc-i1`,
  `b3-8-flex`,
  made 2026-11-29T20:23:45-05:00 and destroyed 2026-11-29T21:04:27-05:00,
  the first attempt at `inside-standing`,
  which measured no run;
- `yb-doc-i1b`,
  `b3-8-flex`,
  made 2026-11-29T21:05:45-05:00 and destroyed 2026-11-29T21:43:54-05:00,
  `inside-standing` run 1;
- `yb-doc-o1`,
  `b3-8-flex`,
  made 2026-11-29T21:47:02-05:00 and destroyed 2026-11-29T22:29:00-05:00,
  the first attempt at `outside-standing`,
  which measured no run;
- `yb-doc-b1`,
  `b3-16-flex`,
  made 2026-11-29T22:29:22-05:00 and destroyed 2026-11-29T22:52:36-05:00,
  `inside-b3-16-flex` run 1;
- `yb-doc-o3`,
  `b3-8-flex`,
  made 2026-11-29T23:07:50-05:00 and destroyed 2026-11-29T23:24:08-05:00,
  `outside-standing` run 1;
- `yb-doc-o4`,
  `b3-8-flex`,
  made 2026-11-29T23:30:29-05:00 and destroyed 2026-11-29T23:46:35-05:00,
  the attempt that ran the arm and the probe,
  whose destroy the round's own script did not reach;
- `yb-doc-o5`,
  `b3-8-flex`,
  made 2026-11-29T23:53:39-05:00 and destroyed 2026-11-30T00:08:09-05:00,
  `outside-standing` run 2;
- `yb-doc-i2`,
  `b3-8-flex`,
  made 2026-11-30T00:10:40-05:00 and destroyed 2026-11-30T00:45:02-05:00,
  `inside-standing` run 2;
- `yb-doc-b2`,
  `b3-16-flex`,
  made 2026-11-30T00:52:22-05:00 and destroyed 2026-11-30T01:13:15-05:00,
  `inside-b3-16-flex` run 2.

The listing read after the last destroy held 12 machines of other rounds and none whose name begins `yb-`.
No listing in this folder names a machine:
each arm's own file holds only the count of the lines that hold `vCPUs` and the count of the lines that begin with this
round's prefix.
