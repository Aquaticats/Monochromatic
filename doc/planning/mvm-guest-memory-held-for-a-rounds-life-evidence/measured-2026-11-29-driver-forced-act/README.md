# The forced act's guest round: its build inside, outside, and inside a bigger machine

Unapproved and non-final.
This is one measurement round's own record, written by an agent.
It states what was run, what was measured, and what it could not measure.
The owner declares the work complete.
No recommendation is made here: a round that ranks every driver's figures runs after this one.

## What this round asked

What one round of the `forced-act` driver costs with its build inside the rented machine,
with its build built in a container on this machine and pushed in, and with its build inside a `b3-16-flex` machine,
the three measured beside each other in the same hours.

The driver is `package/git-policy/cli/e2e/forced-act-guest.ts`.
Its task is `MVM_BACKEND=ovh MVM_OVH_FLAVOR=<size> mise run //package/git-policy/cli:e2e:forced-act -- <step>`.

## The commit measured

Every figure here is a reading of the tree at `a0c3186926`, the commit this branch was made from and the commit the
worktree held when the first arm started (`2026-11-29T20:48:43-05:00`).
`git log --format=%cI -1` on that commit reads `2026-11-29T19:34:16-05:00`.
No source file of any package was changed by this round.

## The three arms, and what each one is

- `inside-standing`: today's route.
  The driver's own steps on `b3-8-flex`, from the create to the destroy.
  The crate's library test binary is built inside the guest by the driver's own build script.
- `outside-standing`: the same test binary built in a container on this machine while the machine is created and
  prepared, pushed in, and the arm started from the pushed binary.
- `inside-b3-16-flex`: the same build inside a `b3-16-flex` machine, at the job count the page's rule gives it.

The order was `inside-standing`, `outside-standing`, `inside-b3-16-flex`, and then the three again.
One machine was alive at a time, and every machine was destroyed by its name when its arm ended.

## The commands as run

Every command ran in the worktree, and every guest command went through the driver's own helpers
(`package/git-policy/cli/bin/*`) and the driver's own guest scripts
(`package/git-policy/cli/e2e/forced-act-guest-arm-scripts.ts`).
The round's own harness is `round.ts`, kept in the round's scratch folder and never committed.

The five OVHcloud names reach a command through `mise`, so every guest command was started as `mise exec --` or
`mise run`; a bare `node` is not handed them.

```sh
# the worktree: the two machine sizes and the regions this round kept out of the first one
export MVM_BACKEND=ovh
export MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1

# the worktree: one inside arm, run 1 and run 2, each in the round's own cgroup
MVM_OVH_FLAVOR=b3-8-flex mise exec -- sh <scratch>/harness/arm-inside.sh yd-i1 1
MVM_OVH_FLAVOR=b3-8-flex mise exec -- sh <scratch>/harness/arm-inside.sh yd-i2 2

# the worktree: one outside arm, four container jobs
MVM_OVH_FLAVOR=b3-8-flex mise exec -- sh <scratch>/harness/arm-outside.sh yd-o1 1 yes
MVM_OVH_FLAVOR=b3-8-flex mise exec -- sh <scratch>/harness/arm-outside.sh yd-o2 2 no

# the worktree: one inside arm on the bigger machine, at the job count the rule gives
MVM_OVH_FLAVOR=b3-16-flex mise exec -- sh <scratch>/harness/arm-inside-big.sh yd-l1 1 1
MVM_OVH_FLAVOR=b3-16-flex mise exec -- sh <scratch>/harness/arm-inside-big.sh yd-l2 2 1
```

Each of those wrappers is three words around one command:
`systemd-run --user --scope --slice=agent-work.slice --property=MemoryMax=6G --property=CPUQuota=200%`,
`--property=TasksMax=1024 --property=IOWeight=1 --property=RuntimeMaxSec=7200`,
then `node <scratch>/harness/round.ts <the arm> --name <machine> --run <run> --log-dir <folder>`.

A container build, and the image's own build, ran only while holding one of the two slot files the coordinating
session made:

```sh
# the worktree: the slot wrapper every container build of this round ran under
flock --exclusive --nonblocking --conflict-exit-code 200 \
  /home/user/temp/agent/guest-build-measurement-of-2026-11-29-two-slots-for-container-builds-on-this-machine/slot-one \
  sh -c 'date --iso-8601=seconds > <marker>; exec podman run ...'

# the worktree: the container build itself
podman run --rm --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
  --volume <snapshot>:/srv/snapshot:ro --volume <out>:/srv/out:rw \
  --volume <scratch>/image/build-inside-container.sh:/srv/build.sh:ro \
  --env JOBS=4 localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 sh /srv/build.sh

# the worktree: the one image build, in the same scope and under the same slot wrapper
podman build --tag localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 <scratch>/image
```

The image's `Containerfile` starts from `docker.io/cachyos/cachyos-v4:latest` and installs `base-devel`, `binutils`,
`file`, `jq`, `zig`, `cargo-zigbuild`, `tar`, `gzip` and `curl`, then the recipe's pinned Rust 1.100.0 from the same
`rustup-init` archive and the same sha256 `run-fixture.ts` holds.
The image build began at `2026-11-29T20:19:24-05:00`, the moment it held a slot, and `podman` exited at
`2026-11-29T20:47:18-05:00`, so it took 1674 s of this host's clock while twenty-odd rounds shared the machine.
That figure is the image's own cost and is paid once by whichever round builds it; a round that finds the tag
standing uses it and builds nothing.

A destroy that the round had to make by hand, because the arm's own failure stopped the wrapper before its destroy
step, was this:

```sh
# the worktree: take one machine away by its name
MVM_BACKEND=ovh mise run //package/mvm/cli:run -- --backend ovh destroy yd-i1
```

## What the driver's steps are, and where the page's list differs

The driver's `run` step pushes a snapshot, builds the crate inside the guest and runs the arm.
This round split that step into `source-push`, `build` and `arms`, and ran the same three things through the driver's
own helpers, so that each has its own window.

The page's part "How many builds, and with what job count", in its list of one line per driver, says the forced act
"builds `cargo test --release --lib --no-run`, and its arm is `cargo nextest run --lib --run-ignored all`".
The file as it stands differs in three ways:

- the build word is `cargo test --release --lib --no-run --locked -j 1`
  (`package/git-policy/cli/e2e/forced-act-guest-arm-scripts.ts`, the line the build script runs),
  so it carries `--locked` and the one job the page's own job-count list already counts it under;
- the arm word is `cargo nextest run --release --locked --lib --run-ignored all --no-capture --status-level all
  --filterset "test(the_forced_act_guest_arm_tests)"`, so it carries `--release`, `--locked`, `--no-capture`,
  `--status-level` and a filterset the page's line does not name;
- the build script turns any swap file an earlier run left off (`swapoff /swapfile`) and removes it before the build,
  so this build runs with no swap at all.

The ten marker lines the driver requires are the ones this round checks:
`FORCEDACT phase=path-holder-asked`, `path-holder-killed`, `namespace-way8-systemd-shape`,
`namespace-way8-peer-sent-to-way7`, `namespace-way7-repaired`, `namespace-way7-shared`, `locked-holder-refused`,
`locked-holder-stopped-through-its-unit`, `taskless-namespace` and `arm-finished`.

## What the arms start, and what stops a binary built outside from being started that way

The arm's own command is `cargo nextest run --release --locked --lib --run-ignored all`, run in
`/opt/forced-act/package/git-policy/cli`.
`cargo nextest run` builds the target before it runs it, so an arm started by that word compiles in the guest whatever
is pushed there.
That is what stops the driver's own arm step from starting a binary built outside, and it is the driver's line:

```text
# package/git-policy/cli/e2e/forced-act-guest-arm-scripts.ts: the line the arm's own script runs
if cargo nextest run --release --locked --lib --run-ignored all --no-capture --status-level all --filterset "test(the_forced_act_guest_arm_tests)" > ${ARM_LOG} 2>&1; then status=0; else status=$?; fi
```

A pushed artifact lands at the path the container's `cargo` reported, which is
`target/x86_64-unknown-linux-gnu/release/deps/`, because `cargo zigbuild --target x86_64-unknown-linux-gnu.2.39`
writes under the target triple.
The arm's own word names no `--target`, so cargo reads `target/release/`, finds nothing there, and compiles from
scratch.
This round showed that rather than asserted it: the `probe-the-drivers-own-arm` step ran the driver's own build word
under a 45 second bound in the guest that held the pushed artifact, and its log is
`readings/outside-standing-run1/guest-probe-the-drivers-own-arm.log.txt`.
The step's second half lists what the pushed artifact is and confirms no `target/release/deps` folder stands.

So the outside arm was started the way this project's earlier outside arms were started, and the way
`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/README.md` records under
"The arm started from pushed binaries on `b3-8-flex`": the pushed test binary, started directly, with the driver's own
four variables and the driver's own test name as libtest's filter
(`<the pushed binary> the_forced_act_guest_arm_tests --include-ignored --nocapture`), and the driver's own ten marker
greps and its `SKIPPED` check afterwards.
That is a change to the driver's arm step, which this round did not make in any file.

## One change this round made to a driver's guest script, and why

The driver's arm script exports `CLI_GIT_ZFS_FORCED_ACT_GUEST=<the mvm name>`, and the arm's own
`Fixture::from_environment` compares that with `gethostname()`.
On OVHcloud the guest answers `mvm-<name>`, so the check refuses every run on this backend, and the first inside
attempt shows it (`readings/inside-standing-run1a-arm-refused-the-guest-name/guest-arm-shell.log.txt`):

```text
the_forced_act_guest_arm_tests: CLI_GIT_ZFS_FORCED_ACT_GUEST names the guest `yd-i1` and this machine calls itself `mvm-yd-i1`, so the arm would reach the wrong pool
```

Four drivers already export `backend.hostnameOf(chosen.name)` for this reason
(`package/git-policy/cli/e2e/managed-git-lock-guest.ts`, the line it writes its own variable with, and the same in the
deferred-origin, doctor and propagation drivers).
This round changed that one word in its own copy of the script and nothing else: the round's harness replaces the line
`export CLI_GIT_ZFS_FORCED_ACT_GUEST=<name>` with `export CLI_GIT_ZFS_FORCED_ACT_GUEST=mvm-<name>` and refuses to
start if that line is not there exactly once.
Every other line of the arm script, and every line of the build script, is the driver's own.
No file of the package was changed.

## The four facts of each guest

Each was read from the machine by the `machine-facts` step, and the size is what the create's own line printed.

### `b3-8-flex`, runs 1 and 2 of `inside-standing`, and run 1a

- the size, as the create's own line printed it:
  `b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour`
- the image release: `Ubuntu 24.04.4 LTS`
- the kernel: `6.8.0-136-generic`
- OpenZFS: module `2.4.4-1`, userspace `zfs-2.4.4-1`
- also read: `MemTotal` 7,937,936 kB, glibc `2.39-0ubuntu8.8`, cargo `1.100.0`, `cargo-nextest` `0.9.152`

## Where the numbers are

- `steps.tsv`: one line a step, with the arm, the run, the size, the job count, the step's name, its two clocks, its
  seconds and which clock read it.
  A step the guest timed itself has a `guest-log` line beside its `host-clock` line.
- `summary.tsv`: one line an arm and run, with its billed window, its wall clock, the build's seconds and peak, whether
  its arms printed their markers, and the two ratios to the control run nearest to it in time.
- `readings/<arm>-run<N>/`: the logs behind those lines, each named for what it holds.

A figure in seconds is context; a finding is a ratio to a control with the range across runs.

## Step names that are this round's own

The brief's list is `wait-for-room`, `create`, `prepare`, `source-push`, `build`, `wait-for-slot`, `image-build`,
`container-build`, `artifacts-push`, `arms`, `pull`, `destroy`.
This round's steps that are not on that list:

- `snapshot`: packs this worktree into the repository-shaped archive the container and the guest both read.
- `sampler-start`, `sampler-stop`, `sampler-pull`: the guest's memory sampler, whose window is the machine's own.
- `machine-facts`: reads the four facts and the tool versions from the machine.
- `create-refused`, `create-retry-wait`: a create the provider refused, and the wait before asking again.
- `wait-for-container-build`: the machine's own wait for the container build to end, after the source push.
- `unpack-foreign-binaries`: extracts the pushed archive and the pushed artifacts at the crate path.
- `probe-the-drivers-own-arm`: shows what the driver's own build word does with a pushed artifact present.
- `image-found`: the shared image's tag stood, so the round used it and built nothing.
- `cleanup-destroy`: a machine taken away by the round's own destroy command rather than by a driver step.

The arm's own log pull is inside the `arms` window, as the driver's `run` step has it.

## Files

- `README.md`: this file.
- `steps.tsv`, `summary.tsv`: the two files the brief names.
- `readings/attempt-1-create-refused-by-the-provider/`: the first create of this round, which OVHcloud answered with a
  body `mvm` cannot read; `mvm` deleted the instance itself and nothing was billed after it.
- `readings/inside-standing-run1a-arm-refused-the-guest-name/`: the first counted attempt, whose arm refused at its own
  hostname check before any phase ran; the machine was taken away by the round's own destroy command, whose lines are
  `guest-destroy-by-the-round.log.txt`.
- `readings/inside-standing-run1/`, `readings/inside-standing-run2/`: the two counted control runs.
- `readings/outside-standing-run1/`: the outside arm, the container build's own log and the probe.
- `readings/image-build-2026-11-29T20-19Z.log.txt`: the one image build.

## The job count the bigger size gives this build

The rule is the page's, in "A larger size, building inside at more jobs": the one-job build's own peak, a reserve of 2.0
GiB for the rest of the guest, and the result capped by the virtual CPUs.

The peak this round measured for the one-job build is `AnonPages` 7,434,412 kB, which is 7.09 GiB
(`readings/inside-standing-run2/guest-memory-samples-pulled-mid-build.log.txt`, the sample inside the build's own
window).
A `b3-16-flex` machine reads `MemTotal` 15,899,956 kB, which is 15.16 GiB.
So the machine holds `(15.16 - 2.0) / 7.09 = 1.86` builds, which is one job, and its four vCPUs cap a number already
below them.
That is why the third arm builds at `--jobs 1`: a second job would need two `rustc`s of this crate's test binary, which
is 14.2 GiB before the rest of the guest is counted.
The job count is the same as the standing size's, so what the bigger machine buys this driver is preparation time and
nothing else.

## What the arms themselves found

The driver's arms do not pass on this project's rented guest, at either size.
Every run that got as far as running the arm printed twelve `FORCEDACT` lines, ten of them the markers the driver
requires, and then failed on one assertion:

```text
# readings/inside-b3-16-flex-run1/guest-arm-shell.log.txt: the phase the arm fails on, and the line it fails at
FORCEDACT phase=system-unit-task-ended manager=system unit=forced-act-system-holder control=refused end=exited-after-the-ask unit-after=gone unmount=errno 2 destroy=refused caller-job=alive ms=10088
thread 'worktree_clone_forced_removal::the_forced_act_guest_arms::the_forced_act_guest_arm_tests' panicked at src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_tests.rs:820:5:
the host's unmount and the head destroy follow: FORCEDACT phase=system-unit-task-ended ...
```

The arm's own phase line says the host's unmount answered `errno 2` (`ENOENT`) and that the destroy was refused, where
the test at `the_forced_act_guest_arms_tests.rs:820` requires `unmount=accepted` and `destroy=gone`.
It happens once in each of the four runs that reached it, on `b3-8-flex` twice and on `b3-16-flex` once, so it is not
the size and not a single run:

- `readings/inside-standing-run1/guest-arm-shell.log.txt`
- `readings/inside-standing-run2/guest-arm-shell.log.txt`
- `readings/inside-b3-16-flex-run1/guest-arm-shell.log.txt`
- `readings/outside-standing-run1/guest-arm-shell.log.txt`, once the outside arm ran

The marker `FORCEDACT phase=arm-finished` is never printed, so `arms-passed` is `no` on every line of `summary.tsv`.
The brief's rule is that an arm counts only when the driver's arms print their marker lines; by that rule no arm of
this round counts, and every figure here is the cost of the route and not a passing arm's figure.
What the failure is, is the arm's own subject and not this round's to change: `ENOENT` on an unmount the phase expects
to be accepted is the behaviour the act is written not to leave behind.
It belongs to whoever owns `the_forced_act_guest_arms_tests.rs`.

## Waits: for room, and for a slot

No create was refused for room in this round: the eight regions this round named each had room, and one create was
refused for a reason of the provider's that `mvm` answers by deleting what it asked for
(`readings/attempt-1-create-refused-by-the-provider/guest-create.log.txt`):

```text
# readings/attempt-1-create-refused-by-the-provider/guest-create.log.txt
mvm: creating yd-i1 failed: OVHcloud GET /v1/cloud/project/<project>/image/ gave no readable answer: the image's body is a list, not the image this backend reads. The instance was deleted, so nothing is left billed.
```

The wait for a container slot is the outside route's own cost, and it is large: the first outside attempt waited
1,951 s, which is 32.5 minutes, without a slot file free, and was ended by this round at
`2026-11-29T23:46:14-05:00` so that the third arm could run.
No machine had been created at that moment, so the wait cost no rented minutes and it is wall-clock only.
The brief's second attempt is what reports the wait that a build actually ran after.

## What each route stores for good and gives up

### `inside-standing`

What would have to be kept: nothing that is not kept today.
The driver's own build step, the guest, its size and its preparation are exactly what `main` runs, and the guest's
preparation installs the toolchain either way.
What it gives up: the machine's billed window carries the whole build, which is 1,268 to 1,340 s of this driver's
2,353 to 2,421 s window; and the build needs almost the whole guest's memory, 7.09 GiB of a 7.57 GiB guest with
`MemAvailable` at 94.6 MiB at its lowest, so a heavier driver's build fits nothing smaller than this size and nothing
else may share the machine while it runs.

### `outside-standing`

What would have to be kept:

- the shared image, `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`, built once by whichever round
  holds a slot first, and rebuilt whenever its tools move;
- a helper of the package's that starts the container at the driver's crate path and packs what `cargo` reported, which
  does not exist on `main` or on any branch;
- the driver's arm step, which today runs `cargo nextest run` and compiles whatever is pushed; an arm from pushed
  binaries needs that line changed or the binary started directly, and that is a change to
  `package/git-policy/cli/e2e/forced-act-guest-arm-scripts.ts` and to every other driver's arm script;
- a slot file, or whatever takes its place, because twenty-two rounds wanting a container build in the same hours
  queue behind two slots on this machine.

What it gives up:

- nextest's own words in the arm: `--filterset`, `--no-capture`, `--status-level` and one process a test, since a
  directly started binary takes libtest's single substring filter;
- the guest's own compiler being the one that built the binary, so a guest whose toolchain differs from the image's
  cannot run the artifact at all;
- the wait for a slot, which is charged to the round's clock and to nobody's bill;
- 4 CPUs and the container's own memory on this machine for the length of the build, beside every other round.

### `inside-b3-16-flex`

What would have to be kept: `MVM_OVH_FLAVOR=b3-16-flex` in each round's command, and a script of the round's own that
runs the driver's build words at another job count if that count ever becomes more than one.
What it gives up:

- more than twice the memory of the named size for a build that gains no job from it;
- two of the project's places in a region where three `b3-8-flex` machines fit, so a full house finishes fewer rounds a
  minute than with the standing size;
- a longer create and a longer destroy, 73 s and 32 s against 67 to 73 s and 36 to 48 s, and nothing else.

## What was not measured, and why

- A passing arm, on any route, at either size. The arm fails at phase 11 on this project's guest, four runs running,
  so no figure here is a passing arm's figure.
- The second run of `outside-standing`, if no slot file was free in the time this round had left.
- The second run of `inside-b3-16-flex`, if the time this round had left did not hold it.
- The build's own peak for `inside-standing` run 1: the sampler's log is pulled back after the arm, and run 1's arm
  failed before that pull while the round's harness still destroyed the machine, so only run 2's samples survive.
- The container build at two jobs: it was not needed if the four-job build fitted its 10 GB bound, and the brief asks
  for a second build only where the first was ended at that bound.
- A container build under a slot held for its whole length by this round, if the two slots never freed.
- The round's own second attempt at each arm in the same hours as the first, where the queue did not allow it.

## The search of this branch

Filled in below, at the end of the round.
