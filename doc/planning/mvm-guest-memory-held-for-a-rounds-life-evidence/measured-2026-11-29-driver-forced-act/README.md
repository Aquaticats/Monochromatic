# The forced act's guest round: its build inside, outside, and inside a bigger machine

Unapproved and non-final.
This is one measurement round's own record,
written by an agent.
It states what was run,
what was measured,
and what it could not measure.
The owner declares the work complete.
No recommendation is made here:
a round that ranks every driver's figures runs after this one.

## What this round asked

What one round of the `forced-act` driver costs with its build inside the rented machine,
with its build built in a container on this machine and pushed in,
and with its build inside a `b3-16-flex` machine,
the three measured beside each other in the same hours.

The driver is `package/git-policy/cli/e2e/forced-act-guest.ts`,
and its task is `MVM_BACKEND=ovh MVM_OVH_FLAVOR=<size> mise run //package/git-policy/cli:e2e:forced-act -- <step>`.

## The commit measured

Every figure here is a reading of the tree at `a0c3186926`,
the commit this branch was made from and the commit the worktree held when the first arm started (`2026-11-29T20:48:43-05:00`).
`git log --format=%cI -1` on that commit reads `2026-11-29T19:34:16-05:00`.
No source file of any package was changed by this round.

## The three arms, and what each one is

- `inside-standing`:
  today's route.
  The driver's own steps on `b3-8-flex`,
  from the create to the destroy,
  with the crate's library test binary built inside the guest by the driver's own build script.
- `outside-standing`:
  the same test binary built in a container on this machine while the machine is created and prepared,
  pushed in,
  and the arm started from the pushed binary.
- `inside-b3-16-flex`:
  the same build inside a `b3-16-flex` machine,
  at the job count the page's rule gives it.

The order was `inside-standing`,
`outside-standing`,
`inside-b3-16-flex`,
and then the three again.
One machine was alive at a time,
and every machine was destroyed by its name,
by the round's own step or by the round's own command when a step failed.

## The commands as run

Every command ran in the worktree,
and every guest command went through the driver's own helpers (`package/git-policy/cli/bin/*`) and the driver's own guest scripts (`package/git-policy/cli/e2e/forced-act-guest-arm-scripts.ts`).
The round's own harness is `round.ts`,
kept in the round's scratch folder and never committed.

The five OVHcloud names reach a command through `mise`,
so every guest command was started as `mise exec --` or `mise run`,
and a bare `node` is not handed them.

```sh
# the worktree: the backend, and the eight regions this round kept its machines out of the first one
export MVM_BACKEND=ovh
export MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1

# the worktree: one inside arm, run 1 and run 2, each inside the round's own cgroup
MVM_OVH_FLAVOR=b3-8-flex mise exec -- sh <scratch>/harness/arm-inside.sh yd-i1 1
MVM_OVH_FLAVOR=b3-8-flex mise exec -- sh <scratch>/harness/arm-inside.sh yd-i2 2

# the worktree: one outside arm at four container jobs, with the probe of the driver's own arm word
MVM_OVH_FLAVOR=b3-8-flex mise exec -- sh <scratch>/harness/arm-outside.sh yd-o2 3 yes

# the worktree: one inside arm on the bigger machine, at the job count the rule gives it
MVM_OVH_FLAVOR=b3-16-flex mise exec -- sh <scratch>/harness/arm-inside-big.sh yd-l1 1 1
```

Each wrapper is three words around one command:
`systemd-run --user --scope --slice=agent-work.slice --property=MemoryMax=6G --property=CPUQuota=200% --property=TasksMax=1024 --property=IOWeight=1 --property=RuntimeMaxSec=7200`,
then `node <scratch>/harness/round.ts <the arm> --name <machine> --run <run> --log-dir <folder>`.

A container build,
and the image's own build,
ran only while holding one of the two slot files the coordinating session made:

```sh
# the worktree: the slot wrapper every container build and the image build of this round ran under
flock --exclusive --nonblocking --conflict-exit-code 200 \
  /home/user/temp/agent/guest-build-measurement-of-2026-11-29-two-slots-for-container-builds-on-this-machine/slot-one \
  sh -c 'date --iso-8601=seconds > <marker>; exec podman run ...'

# the worktree: one round's container build
podman run --rm --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
  --volume <scratch>/logs/outside-standing-run3/container-in:/srv/snapshot:ro \
  --volume <scratch>/logs/outside-standing-run3/container-out:/srv/out:rw \
  --env JOBS=4 localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 \
  sh /srv/snapshot/build-inside-container.sh

# the worktree: the one image build, in the same scope and under the same slot wrapper
podman build --tag localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 <scratch>/image
```

The image's `Containerfile` starts from `docker.io/cachyos/cachyos-v4:latest` and installs `base-devel`,
`binutils`,
`file`,
`jq`,
`zig`,
`cargo-zigbuild`,
`tar`,
`gzip` and `curl`,
then the recipe's pinned Rust 1.100.0 from the same `rustup-init` archive and the same sha256 that `run-fixture.ts` holds.
The image build began at `2026-11-29T20:19:24-05:00`,
the moment it held a slot,
and `podman` exited at `2026-11-29T20:47:18-05:00`,
so it took 1,674 s of this host's clock while twenty-odd rounds shared the machine (`readings/image-build-2026-11-29T20-19Z.log.txt`).
That figure is the image's own cost,
paid once by whichever round builds it;
every round that finds the tag standing uses it and builds nothing,
and this round found it standing at each of its own builds.

A machine that a failed step left behind was taken away by the round's own command,
never by `destroy --all`:

```sh
# the worktree: take one machine away by its name
MVM_BACKEND=ovh mise run //package/mvm/cli:run -- --backend ovh destroy yd-i1
```

## What the driver's steps are, and where the page's list differs

The driver's `run` step pushes a snapshot,
builds the crate inside the guest and runs the arm.
This round split that step into `source-push`,
`build` and `arms` and ran the same three things through the driver's own helpers,
so that each has a window of its own.

The page's part "How many builds,
and with what job count",
in its list of one line per driver,
says the forced act "builds `cargo test --release --lib --no-run`,
and its arm is `cargo nextest run --lib --run-ignored all`".
The file as it stands differs in three ways:

- the build word is `cargo test --release --lib --no-run --locked -j 1`,
  so it carries `--locked` and the one job the page's own job-count list already counts it under;
- the arm word is `cargo nextest run --release --locked --lib --run-ignored all --no-capture --status-level all --filterset "test(the_forced_act_guest_arm_tests)"`,
  so it carries `--release`,
  `--locked`,
  `--no-capture`,
  `--status-level` and a filterset the page's line does not name;
- the build script turns any swap file an earlier run left off (`swapoff /swapfile`) and removes it,
  so this build runs with no swap at all,
  and the guest's `AnonPages` peak below is what that costs.

The ten marker lines the driver requires are the ones this round checks:
`FORCEDACT phase=path-holder-asked`,
`path-holder-killed`,
`namespace-way8-systemd-shape`,
`namespace-way8-peer-sent-to-way7`,
`namespace-way7-repaired`,
`namespace-way7-shared`,
`locked-holder-refused`,
`locked-holder-stopped-through-its-unit`,
`taskless-namespace` and `arm-finished`.

## What the arms start, and the two words that stop a build outside from being started that way

The arm's own command is `cargo nextest run --release --locked --lib --run-ignored all`,
run in `/opt/forced-act/package/git-policy/cli`.
`cargo nextest run` builds the target before it runs it,
so an arm started by that word compiles in the guest whatever is pushed there,
and it is the driver's own line that does it:

```text
# package/git-policy/cli/e2e/forced-act-guest-arm-scripts.ts: the line the arm's own script runs
if cargo nextest run --release --locked --lib --run-ignored all --no-capture --status-level all --filterset "test(the_forced_act_guest_arm_tests)" > ${ARM_LOG} 2>&1; then status=0; else status=$?; fi
```

A pushed artifact lands at the path the container's `cargo` reported,
`target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/<hash>/out/git_policy_cli-<hash>`,
because `cargo zigbuild --target x86_64-unknown-linux-gnu.2.39` writes under the target triple and this crate's library test binary is written under `build/<package>/<hash>/out/` and not under `deps/`.
The arm's own word names no `--target`,
so cargo reads `target/x86_64-unknown-linux-gnu/release/deps/`,
finds nothing there,
and compiles from scratch.
This round showed the arm's own target directory from the container's side rather than by running it,
and says so:
the `probe-the-drivers-own-arm` step was written to run the driver's own build word under a 45 second bound in a guest that held the pushed artifact,
and it never ran,
because the arm failed first in that run and the step stands after the arm.
What is measured is the path the container's `cargo` reported,
which is under `target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/<hash>/out/` (`readings/outside-standing-run3/container-executables.txt`),
and the arm's own word,
which names no `--target`.
The rest of this paragraph is therefore a reading of those two and not a run.

The build side has a second stop of its own,
and it is the driver's own build word again:
`cargo zigbuild` is `cargo build` with the zig linker,
not `cargo test`,
and it refuses `--no-run`:

```text
# readings/outside-standing-run1b-build-artifacts-failed/container-build.log.txt: the driver's build word in the container
error: unexpected argument '--no-run' found
Usage: cargo-zigbuild zigbuild --release --lib
```

So the container builds the library's test target through `cargo build`'s own `--lib --tests`,
which compiles every test target of the crate:
the library's test binary this arm starts,
and the crate's two integration targets `native_binary` and `native_candidates`.
That is more compile than the driver's own word,
and the container's own figures below carry it.

So the outside arm was started the way this project's earlier outside arms were started,
and the way `doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/README.md` records under "The arm started from pushed binaries on `b3-8-flex`":
the pushed test binary started directly,
with the driver's own four variables and the driver's own test name as libtest's filter (`<the pushed binary> the_forced_act_guest_arm_tests --include-ignored --nocapture`),
and the driver's own ten marker greps and its `SKIPPED` check afterwards.
That is a change to the driver's arm step,
which this round did not make in any file.

## One change this round made to a driver's guest script, and why

The driver's arm script exports `CLI_GIT_ZFS_FORCED_ACT_GUEST=<the mvm name>`,
and the arm's own `Fixture::from_environment` compares that with `gethostname()`.
On OVHcloud the guest answers `mvm-<name>`,
so the check refuses every run on this backend,
and the first counted attempt shows it (`readings/inside-standing-run1a-arm-refused-the-guest-name/guest-arm-shell.log.txt`):

```text
the_forced_act_guest_arm_tests: CLI_GIT_ZFS_FORCED_ACT_GUEST names the guest `yd-i1` and this machine calls itself `mvm-yd-i1`, so the arm would reach the wrong pool
```

Four drivers already export `backend.hostnameOf(chosen.name)` for this reason (`package/git-policy/cli/e2e/managed-git-lock-guest.ts`,
the line it writes its own variable with,
and the same in the deferred-origin,
doctor and propagation drivers).
This round changed that one word in its own copy of the script and nothing else:
the harness replaces the line `export CLI_GIT_ZFS_FORCED_ACT_GUEST=<name>` with `export CLI_GIT_ZFS_FORCED_ACT_GUEST=mvm-<name>` and refuses to start if that line is not there exactly once.
Every other line of the arm script,
and every line of the build script,
is the driver's own.
No file of the package was changed.

## The four facts of each guest

Each was read from the machine by the `machine-facts` step,
and the size is what the create's own line printed.

- `b3-8-flex`:
  `b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour`;
  image release `Ubuntu 24.04.4 LTS`;
  kernel `6.8.0-136-generic`;
  OpenZFS module `2.4.4-1` and userspace `zfs-2.4.4-1`;
  also read:
  `MemTotal` 7,937,928 to 7,937,936 kB,
  glibc `2.39-0ubuntu8.8`,
  cargo `1.100.0`,
  `cargo-nextest` `0.9.152`,
  processor `AMD EPYC-Milan`.
- `b3-16-flex`:
  the same release,
  kernel,
  OpenZFS and toolchain,
  4 vCPUs and `MemTotal` 15,899,956 kB,
  processor `AMD EPYC-Milan`.
- Every machine booted the catalogue's `Ubuntu 24.04`,
  which no round named:
  a driver's `create` hands the recipe no image word.

## The job count the bigger size gives this build

The rule is the page's,
in "A larger size,
building inside at more jobs":
the one-job build's own peak,
a reserve of 2.0 GiB for the rest of the guest,
and the result capped by the virtual CPUs.

The peak this round measured for the one-job build is `AnonPages` 7,434,412 kB,
which is 7.09 GiB (`readings/inside-standing-run2/guest-memory-samples-pulled-mid-build.log.txt`,
the sample inside the build's window).
A `b3-16-flex` machine reads `MemTotal` 15,899,956 kB,
which is 15.16 GiB.
So the machine holds `(15.16 - 2.0) / 7.09 = 1.86` builds,
which is one job,
and its four vCPUs cap a number already below them.
That is why the third arm builds at `--jobs 1`:
a second job would need two `rustc`s of this crate's test binary,
which is 14.2 GiB before the rest of the guest is counted.
The job count is the same as the standing size's,
so what the bigger machine buys this driver is preparation time and nothing else.

## What each arm measured

Every figure is one run,
and the two ratio columns of `summary.tsv` set each line beside the control run nearest to it in time.
A control's own lines say 1.

### `inside-standing`, the control, two runs

- run 1,
  `2026-11-29T21:38:46-05:00` to `2026-11-29T22:19:07-05:00`:
  billed 2,421 s (40.4 minutes),
  of which the create 67 s,
  the preparation 655 s,
  the source push 60 s,
  the in-guest build 1,268 s by this host's clock and 1,220 s by the guest's own clock (cargo reads `Finished ... in 20m 19s`),
  the arm 152 s and the destroy 48 s.
  Its build's peak is not in this record:
  the harness pulled the sampler's log after the arm,
  the arm failed,
  and the machine went with its own log.
  The reason is this round's harness and not the route.
- run 2,
  `2026-11-29T22:22:26-05:00` to `2026-11-29T23:01:39-05:00`:
  billed 2,353 s (39.2 minutes),
  of which the create 73 s,
  the preparation 685 s,
  the source push 35 s,
  the in-guest build 1,340 s by this host's clock and 1,221 s by the guest's (cargo reads `20m 20s`),
  the arm 162 s and the destroy 36 s.
  Its build's peak is `AnonPages` 7,434,412 kB of a guest whose `MemTotal` is 7,937,928 kB,
  with `MemAvailable` at 96,900 kB at the same sample:
  7.09 GiB of a 7.57 GiB machine,
  and 94.6 MiB left.
- the two windows differ by 68 s,
  which is 2.9 percent,
  and the two builds' own times by 72 s,
  which is 5.7 percent.
  That spread is this round's control and nothing smaller is a difference.

### `outside-standing`

The route took four launches and three machines before one ran the arm,
and every attempt is in `steps.tsv` under its own run number.

- run 1a,
  two launches that made no machine:
  the first waited 1,951 s for a slot file and was ended by this round at `2026-11-29T23:46:14-05:00` so that the third arm could run;
  the second got a slot after 481 s and then found OVHcloud answering `mvm`'s own `list` with a 500,
  so the recipe's create refused and made nothing.
- run 1b,
  one machine (`2026-11-30T01:15:45-05:00` to `01:30:30`,
  billed 885 s) whose container build finished in 434 s (cargo `7m 12s`) and whose artifacts step failed in this round's own script:
  the container packed the wrong artifact,
  so nothing was pushed and the arm never started.
  The container's own `memory.peak` is exactly `10,737,418,240` bytes,
  the 10 GB bound its `--memory 10g` sets,
  and the build still finished.
- run 2a,
  one machine (`2026-11-30T01:39:43-05:00` to `01:54:04`,
  billed 861 s):
  the slot came after 520 s,
  the create took 65 s,
  the preparation 653 s,
  the container build 415 s (cargo `6m 50s`,
  `memory.peak` 10 GB,
  33,412,315 bytes of artifacts) and the wait for the build was 0 s,
  so the build was wholly hidden behind the create and the preparation.
  Its arm started the wrong artifact,
  which is this round's own bug again.
- run 3,
  the run that counts,
  `2026-11-30T02:01:02-05:00` to `02:55:48-05:00`:
  the slot came after 2,361 s,
  which is 39.4 minutes,
  and the machine was billed from `02:40:24` to `02:55:48`,
  924 s (15.4 minutes),
  of which the create 94 s,
  the preparation 629 s,
  the source push 17 s,
  the wait for the container build 0 s,
  the artifacts push 19 s,
  the unpack 8 s,
  the arm 104 s and the destroy 24 s.
  Its container build took 458 s whole (cargo `7m 33s`,
  `memory.peak` exactly the 10 GB bound) and packed 33,412,295 bytes;
  the guest unpacked the 92,764,376-byte library test binary at the path the container reported and the arm ran from it.
  Its billed window is 0.39 of the control nearest it in time,
  and its wall clock,
  which carries the 39.4-minute slot wait,
  is 1.40 of the control's.

### `inside-b3-16-flex`, one run

- run 1,
  `2026-11-29T23:46:31-05:00` to `2026-11-30T00:17:33-05:00`:
  billed 1,862 s (31.0 minutes),
  of which the create 73 s,
  the preparation 363 s,
  the source push 22 s,
  the in-guest build at one job 1,224 s by this host's clock and 1,182 s by the guest's (cargo `19m 41s`),
  the arm 115 s and the destroy 32 s.
- its build's peak is `AnonPages` 7,411,180 kB,
  7.07 GiB,
  which is 23,232 kB less than the standing size's peak:
  the same build,
  with 7.55 GiB of the machine's 15.16 GiB left over.
- beside the control nearest it in time,
  the billed window is 0.79 of it:
  the preparation halves,
  363 s against 655 and 685 s,
  and the build gains 44 s.

## What the arms themselves found

The driver's arms do not pass on this project's rented guest,
at either size.
Every run that got as far as running the arm printed twelve `FORCEDACT` lines,
ten of them the markers the driver requires,
and then failed on one assertion:

```text
# readings/inside-b3-16-flex-run1/guest-arm-shell.log.txt: the phase the arm fails on, and the line it fails at
FORCEDACT phase=system-unit-task-ended manager=system unit=forced-act-system-holder control=refused end=exited-after-the-ask unit-after=gone unmount=errno 2 destroy=refused caller-job=alive ms=10088
thread 'worktree_clone_forced_removal::the_forced_act_guest_arms::the_forced_act_guest_arm_tests' panicked at src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_tests.rs:820:5:
the host's unmount and the head destroy follow: FORCEDACT phase=system-unit-task-ended ...
```

The phase's own line says the host's unmount answered `errno 2` (`ENOENT`) and that the destroy was refused,
where the test at `the_forced_act_guest_arms_tests.rs:820` requires `unmount=accepted` and `destroy=gone`.
It happens once in every run that reached it,
three times on `b3-8-flex` and once on `b3-16-flex`,
so it is not the size and not a single run:

- `readings/inside-standing-run1/guest-arm-shell.log.txt`
- `readings/inside-standing-run2/guest-arm-shell.log.txt`
- `readings/inside-b3-16-flex-run1/guest-arm-shell.log.txt`
- `readings/outside-standing-run3/guest-forced-act-shell.log.txt`

The marker `FORCEDACT phase=arm-finished` is never printed,
so `arms-passed` is `no` on every line of `summary.tsv`.
The brief's rule is that an arm counts only when the driver's arms print their marker lines;
by that rule no arm of this round counts,
and every figure here is the cost of a route and not a passing arm's figure.
What the failure is,
is the arm's own subject and not this round's to change:
`ENOENT` on an unmount that phase expects to be accepted is the behaviour the act is written not to leave behind,
and it belongs to whoever owns `the_forced_act_guest_arms_tests.rs`.

## Waits: for room, and for a slot

No create was refused for room:
the eight regions this round named each had room,
and the first region of the list,
which this round kept out of,
is the only one whose quota holds the 8 and 16 vCPU sizes six rounds beside this one measured.
One create was refused for a reason of the provider's that `mvm` answers by deleting what it asked for (`readings/attempt-1-create-refused-by-the-provider/guest-create.log.txt`):

```text
mvm: creating yd-i1 failed: OVHcloud GET /v1/cloud/project/<project>/image/ gave no readable answer: the image's body is a list, not the image this backend reads. The instance was deleted, so nothing is left billed.
```

The wait for a container slot is the outside route's own cost,
and it is the largest single wait this round measured.
Four launches waited,
and the waits were 1,951 s (ended by the round,
not by its bound),
481 s,
860 s and 520 s,
which is 8.0 to 32.5 minutes a launch,
and the last two are the ones a build followed.
Two rounds' builds held both files at every moment this round asked,
and each of their builds took ten minutes or more,
so twenty-two rounds wanting a container build in these hours queue far behind two slots.
None of those waits cost a rented minute,
because the machine is created only once the slot is held;
every one of them is on the round's own clock.

What the host was doing while these builds ran,
from `/proc/loadavg` and `/proc/meminfo` in each arm's `host-load.txt`:
a load average of 8.2 to 96.3 and `MemAvailable` of 9.4 to 27.9 GiB of the machine's 61.7 GiB,
at the moments this round wrote them down.
The image build began at a load average of 46.8 with 8.6 GiB available.

## What each route stores for good and gives up

### `inside-standing`

What would have to be kept:
nothing that is not kept today.
The driver's own build step,
the guest,
its size and its preparation are exactly what `main` runs,
and the guest's preparation installs the toolchain either way.
What it gives up:
the machine's billed window carries the whole build,
which is 1,268 to 1,340 s of this driver's 2,353 to 2,421 s window,
and the build needs almost the whole guest's memory:
7.09 GiB of a 7.57 GiB machine with `MemAvailable` at 94.6 MiB at its lowest,
so a heavier driver's build fits nothing smaller than this size and nothing else may share the machine while it runs.

### `outside-standing`

What would have to be kept:

- the shared image `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
  built once by whichever round holds a slot first and rebuilt whenever its tools move,
  and the `Containerfile` that makes it;
- a helper of the package's that starts the container at the driver's crate path and packs the executable `cargo` reported,
  which does not exist on `main` or on any branch;
- the driver's build word,
  because `cargo zigbuild` refuses `--no-run` and the container has to build the wider `--lib --tests` target set to get the library's test binary at all;
- the driver's arm step,
  because `cargo nextest run` compiles whatever is pushed;
  an arm from pushed binaries needs that line changed,
  or the binary started directly,
  and that is a change to `package/git-policy/cli/e2e/forced-act-guest-arm-scripts.ts` and to every other driver's arm script;
- a slot file,
  or whatever takes its place,
  because twenty-two rounds wanting a container build in the same hours queue behind two slots on this machine.

What it gives up:

- nextest's own words in the arm:
  `--filterset`,
  `--no-capture`,
  `--status-level` and one process a test,
  since a directly started binary takes libtest's single substring filter;
- the guest's own compiler being the one that built the binary,
  so a guest whose toolchain differs from the image's cannot run the artifact at all;
- the wait for a slot,
  which is charged to the round's clock and to nobody's bill,
  and which was longer than the build itself in three of this round's four launches;
- 4 CPUs and up to the container's 10 GB on this machine for 415 to 434 s,
  beside everything else the machine runs.

### `inside-b3-16-flex`

What would have to be kept:
`MVM_OVH_FLAVOR=b3-16-flex` in each round's command,
and a script of the round's own that runs the driver's build words at another job count if that count ever becomes more than one.
What it gives up:

- more than twice the memory of the named size for a build that gains no job from it;
- one of a region's places where three `b3-8-flex` machines fit,
  so a full house finishes fewer rounds a minute than with the standing size;
- nothing in time:
  the create and the destroy are the same to within a few seconds,
  73 s and 32 s against 67 to 73 s and 36 to 48 s,
  and the preparation and the build are both shorter.

## What was not measured, and why

- A passing arm,
  on any route,
  at either size.
  The arm fails at phase 11 on this project's guest,
  four runs running,
  so no figure here is a passing arm's figure,
  and no ratio here is a ratio between two passing arms.
- The build's own peak for `inside-standing` run 1:
  the harness pulled the sampler's log after the arm,
  the arm failed,
  and the machine went with its log.
  Run 2's samples survive and give the peak.
- The inside build on a machine smaller than `b3-8-flex`:
  this driver's build leaves 94.6 MiB of the chosen size,
  so a smaller machine is a different question and this round did not ask it.
- The container build at two jobs:
  it was not needed,
  because the four-job build finished inside its 10 GB bound both times,
  and the brief asks for a second build only where the first was ended at that bound.
- The 4-job container build's own peak below the bound:
  `memory.peak` read exactly the 10 GB cap in both builds that finished,
  so what the build would hold unbounded is not shown.
- the probe of the driver's own arm word,
  for the reason stated beside the arm's own target directory:
  the arm failed before the step ran.
- A second run of `outside-standing`:
  the slot queue did not hold another launch in the hours this round had,
  so that arm is one run and its figure is one figure.
- A second run of `inside-b3-16-flex`:
  its first launch made `yd-l2` and then crashed on a logging line of this round's own retry code,
  leaving the machine standing from its own `ready` line at `2026-11-30T03:01:02-05:00` until the round's destroy at `03:25:25`,
  which is 24.4 minutes of billing for no step at all;
  its second launch then asked the provider every two minutes for 12.8 minutes and got no machine,
  because every region this round named was full of other rounds' machines,
  and the round records that wait as `wait-for-room` rather than as an arm.
  That first machine's create and destroy lines are in `readings/inside-b3-16-flex-run2a-create-then-a-crashed-harness/`,
  and its `create` has no `host-clock` line in `steps.tsv` because the round's own crash stood between the step's return and the line that would have recorded it.
  Each of the eight regions this round kept to holds three `b3-8-flex` machines or one `b3-16-flex`,
  and a request for 16,000 MB is the one that loses when another round's 8,000 MB machine already stands.
- Which drivers besides this one can be started from pushed binaries:
  this round measured one.
- The nextest archive route,
  and the whole `target` folder pushed with the driver's words unchanged:
  described in the page and not run here.

## The checks

Each was run once from the worktree's root,
and each result line is here.

- the round's own table check,
  `check-tables.ts`,
  over this folder:
  14 result lines,
  every one `PASS`.
  They say that both files hold every column of the brief's header,
  that every line of the steps file has every column,
  that every `seconds` is its `end` less its `start`,
  that every step name is one the brief allows or this file explains,
  that every `read-from` is `host-clock` or `guest-log`,
  that every `guest-log` line stands beside a `host-clock` line of the same step,
  that every summary line has every column,
  that every `arms-passed` is `yes` or `no`,
  that every control ratio is a number,
  and that the summary names all three arms.
- `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint` over this `README.md`:
  no finding.
- `pandoc --from=gfm --to=html5` over this `README.md`:
  exit 0,
  every heading and every fenced block rendered,
  and no literal backtick,
  star or link outside a code element.
- `git status --short`:
  nothing outside this folder.
- `git diff --name-only origin/main...HEAD`:
  79 files,
  every one of them under this folder.
- the search of this branch described below.

## The merges of main

`origin/main` moved three times while this round ran,
and each move was merged into this branch:
the first while the readings were still being written,
and the last two before this file was finished.
The driver this round measured and its two guest scripts are byte-identical between the commit measured (`a0c3186926`) and `origin/main` at the last merge,
and `package/git-policy/cli/e2e/README.md` moved in parts that say nothing about this driver.

## The search of this branch

The added lines of `git diff origin/main...HEAD`,
the names of the files that diff adds,
and the messages of `git log origin/main..HEAD`,
each searched for the patterns the brief names:

```sh
# the worktree: the search this round ran, and what each pattern found
git diff origin/main...HEAD > <scratch>/branch-diff.txt
git log --format='%B' origin/main..HEAD > <scratch>/branch-messages.txt
grep -oE '\b([0-9]{1,3}\.){3}[0-9]{1,3}\b' <file> | grep -vE '^(10\.|127\.|192\.168\.|172\.(1[6-9]|2[0-9]|3[01])\.|192\.0\.2\.|198\.51\.100\.|203\.0\.113\.)' | wc -l
grep -oE '\b([0-9a-fA-F]{1,4}:){2,7}[0-9a-fA-F]{1,4}\b' <file> | grep -vE '^[0-9]{2}:[0-9]{2}:[0-9]{2}$' | wc -l
grep -oEi '\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b' <file> | wc -l
grep -oEi '\b[0-9a-f]{32,}\b' <file> | wc -l
grep -oEi '[a-z0-9.-]+\.ovh\b' <file> | wc -l
grep --count 'SHA256' <file>
grep -oE '(ssh-rsa|ssh-ed25519|ecdsa-sha2-nistp256) [A-Za-z0-9+/=]{20,}' <file> | wc -l
grep -oE 'ephemeral-[0-9a-f]{8}' <file> | wc -l
```

What each found,
over the added lines and over the commit messages:

- an IPv4 address outside the private and documentation ranges:
  0 and 0;
- an IPv6 address:
  0 and 0,
  once the clock times of the same shape are taken out,
  were 5 in the diff and 0 in the messages;
- a UUID:
  0 and 0;
- a string of 32 hexadecimal digits or more:
  0 and 0;
- a host name holding `.ovh`:
  0 and 0;
- a fingerprint marker,
  the word `SHA256` and a colon:
  0 and 0,
  and the word without its colon stands twice in the diff,
  both times as the description of this search in this file;
- SSH key material:
  0 and 0;
- `ephemeral-` and eight hexadecimal digits:
  0 and 0;
- in the names of the 79 files this branch adds:
  0 matches of any of those patterns.

The masks in `readings/` are what makes that hold:
an address,
a provider identifier,
a region's name,
the worktree's and the scratch folder's paths,
and every digest of 32 hexadecimal digits or more were replaced by a word that names what stood there,
before the file was committed.

## Files

- `README.md`:
  this file.
- `steps.tsv`,
  `summary.tsv`:
  the two files the brief names.
- `readings/image-build-2026-11-29T20-19Z.log.txt`:
  the one image build.
- `readings/attempt-1-create-refused-by-the-provider/`:
  the first create of this round,
  which OVHcloud answered with a body `mvm` cannot read;
  `mvm` deleted the instance itself and nothing was billed after it.
- `readings/inside-standing-run1a-arm-refused-the-guest-name/`:
  the first counted attempt,
  whose arm refused at its own hostname check before any phase ran,
  with the round's own destroy lines beside it.
- `readings/inside-standing-run1/`,
  `readings/inside-standing-run2/`:
  the two counted control runs.
- `readings/inside-b3-16-flex-run1/`:
  the arm on the bigger machine,
  its samples and the arm's own log.
- `readings/outside-standing-run1b-build-artifacts-failed/`,
  `readings/outside-standing-run2-wrong-artifact-in-the-arm/`:
  the two machines whose container build or whose artifact pick failed in this round's own script.
- `readings/outside-standing-run3/`:
  the outside arm that ran,
  its container build,
  its unpack and its own log.

Every log here is masked before it is committed:
an address,
a provider identifier,
a region's name,
the worktree's and the scratch folder's paths,
and every digest of 32 hexadecimal digits or more are replaced by a word that names what stood there.
A digest is masked too,
because the brief's list includes any string of 32 hexadecimal digits,
so the sha256 of an artifact is not in this folder and the reader cannot check the chain from the container's log to the guest's own file.
