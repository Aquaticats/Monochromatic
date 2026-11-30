# The removal-force driver's round: build inside, build outside, and build inside a bigger machine

Unapproved and non-final.
Written by the round that made the measurements,
and the owner declares it complete.
Nothing here ranks the three routes:
a round that ranks them from every measurement round's figures runs after this one.

## What this round measured

The round of the `removal-force` driver
(`package/git-policy/cli/e2e/removal-force-guest.ts`),
three ways,
two runs each where a second could be made,
on `b3-8-flex` and `b3-16-flex`,
one rented machine of this round alive at a time.

- `inside-standing` is today's route:
  the driver's own steps on a `b3-8-flex` machine,
  its crate built inside the machine at one job,
  and the arms started by `cargo nextest run`.
- `outside-standing` is the same crate built in a container on this machine,
  pushed into a `b3-8-flex` machine,
  and the arms started from the pushed test binary.
- `inside-b3-16-flex` is the build inside a `b3-16-flex` machine:
  4 vCPUs,
  16000 MiB of memory,
  and 50 GB of disk,
  at four jobs,
  which is the job count that size gives this build by the rule of the page's part:
  "A larger size,
  building inside at more jobs".

No source file,
no driver and no helper of this round is committed.
Each arm is one rented machine and one experiment script kept in the round's scratch folder.
Every guest script is the driver's own string,
called through the driver's own modules,
so the build's words,
the arms' words and the marker checks are the driver's.

## The commands, as they were run

Every command ran in the worktree
`.claude/worktrees/pi-guest-build-measurement-the-removal-force-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
at commit `a0c3186926` of branch
`docs/git-policy-cli-guest-build-measurement-the-removal-force-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
whose commit time is `2026-11-29T19:34:16-05:00`.

The quota was read before the first machine,
and the sizes beside it:

```sh
# package/mvm/cli: instances, cores and megabytes used of what may be used, for every region; makes nothing
mise run //package/mvm/cli:run -- --backend ovh update
# package/mvm/cli: what fits 2 vCPUs and 8 GiB, with its price; makes nothing
mise run //package/mvm/cli:run -- --backend ovh sizes --vcpus 2 --memory 8
# package/mvm/cli: what fits 4 vCPUs and 16 GiB; makes nothing
MVM_OVH_REGIONS=EU-SOUTH-MIL,EU-WEST-PAR,DE1,GRA11,RBX-A,SBG5,UK1,WAW1 \
  mise run //package/mvm/cli:run -- --backend ovh sizes --vcpus 4 --memory 16
```

`update` read at `2026-11-30T01:06:50.938Z`:
the first region in the order a create tries,
8 instances,
34 cores and 44000 MB;
each of the other eight,
3 instances,
6 cores and 25000 MB,
with nothing of those eight used.
The listing before the first create held twelve lines with `vCPUs` in them.

One arm is one command,
and it is the round's own script calling the driver's modules:

```sh
# the worktree: one arm, its own machine and its own log folder
MVM_BACKEND=ovh MVM_OVH_FLAVOR=<size> \
  MVM_OVH_REGIONS=EU-SOUTH-MIL,EU-WEST-PAR,DE1,GRA11,RBX-A,SBG5,UK1,WAW1 \
  systemd-run --user --scope --slice=agent-work.slice --quiet \
    --property=MemoryMax=4G --property=CPUQuota=200% --property=TasksMax=1024 \
    --property=IOWeight=1 --property=RuntimeMaxSec=10800 --expand-environment=no \
    -- mise exec -- node <scratch>/scripts/arm.ts <scratch>/specs/<arm>-r<run>.json
```

`mise exec` is what hands the five OVHcloud names from the worktree's encrypted file to that `node`,
and no value of them was printed.
The script performs the create,
the prepare,
the facts,
the guest sampler,
the source push,
the build,
the arms,
the sampler's stop and the destroy,
and on the outside route the container build in its slot,
the artifacts push,
the place,
and the arms from the pushed binary.
Its create,
prepare and destroy are the driver's recipe steps,
run through `bin/mvm-guest-recipe-step.ts`.

The container build holds a slot,
and the create is issued only once the slot is held and the build has started:

```sh
# the worktree: the slot wrapper tries both files, waits twenty seconds, and the lock leaves with the build
sh <scratch>/scripts/with-slot.sh <log folder>/slot.log \
  sh <scratch>/scripts/container-build.sh <log folder> 4
# inside that, one podman run in its own scope, with the build script mounted read-only
systemd-run --user --scope --slice=agent-work.slice --quiet \
  --property=MemoryMax=16G --property=CPUQuota=400% --property=TasksMax=2048 \
  --property=IOWeight=1 --property=RuntimeMaxSec=3600 --expand-environment=no \
  -- podman run --name yi-container-build --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
  --env JOBS=4 --volume <scratch>/snapshot:/src:ro --volume <log folder>/container-out:/out \
  --volume <scratch>/scripts/in-container-build.sh:/build.sh:ro \
  localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 /bin/bash /build.sh
```

The image is the newest CachyOS image this repository's resolver picks for this machine,
`docker.io/cachyos/cachyos-v4:latest`.
This round built one tag before its first outside arm:
`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
which took 715 s of waiting for a slot first.
Its tools are the page's:
`base-devel`,
`binutils`,
`file`,
`jq`,
`zig` and `cargo-zigbuild` from the image's own packages,
with the recipe's pinned Rust 1.100.0 from the same `rustup-init` archive and the same sha256
`b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55`.
`curl` is added because the image holds none and the installer is fetched.
They answer `cargo 1.100.0`,
`rustc 1.100.0`,
`zig 0.17.1`,
`jq-1.8.2` and `GNU objdump 2.47`.
The image build is not a step of any arm,
because the round held a slot of its own for it;
both outside runs found the tag standing,
which each run's `image-build.step` says,
and the image is left in place.

The crate is built in the container at the crate path the driver bakes,
with the driver's own words and the arm's job count:

```sh
# the container: the driver's build words, aimed at the guest's glibc
cargo zigbuild --release --locked --features test-only-switches --jobs 4 \
  --test native_binary --target x86_64-unknown-linux-gnu.2.39 \
  --message-format=json-render-diagnostics
```

## The four facts of each guest

Each was read from the machine itself,
in a step named `facts` of `steps.tsv`,
into `<arm>r<run>-guest-facts.txt`.
The size is the create's own line in `<arm>r<run>-create.log`,
which is `mvm`'s log with the address,
the instance identifier,
the project and the region masked.

Every machine of this round booted Ubuntu 24.04.4 LTS on kernel `6.8.0-136-generic`,
and every one answered `zfs-2.4.4-1` and `AMD EPYC-Milan Processor`.
The differences are these:

- `yi-inside-standing-1`:
  the create's line reads:
  "b3-8-flex (2 vCPUs,
  8000 MiB (7.81 GiB) of memory,
  which OVHcloud lists as 8 GiB,
  50 GB of disk)";
  `MemTotal` 7937936 kB;
  2 vCPUs.
- `yi-inside-standing-2`:
  the same size line;
  `MemTotal` 7937936 kB;
  2 vCPUs.
- `yi-outside-standing-1`:
  the same size line;
  `MemTotal` 7937928 kB;
  2 vCPUs.
- `yi-outside-standing-2`:
  the same size line;
  `MemTotal` 7937928 kB;
  2 vCPUs.
- `yi-inside-b3-16-flex-1`:
  the create's line reads:
  "b3-16-flex (4 vCPUs,
  16 GiB of memory,
  50 GB of disk)";
  `MemTotal` 15989960 kB;
  4 vCPUs.
- `yi-inside-b3-16-flex-2`:
  the same size line;
  `MemTotal` 15989952 kB;
  4 vCPUs.

One machine that ran no counted step reported the same four facts at the bigger size:
`yi-inside-b3-16-flex-1`'s first machine,
whose `MemTotal` read 15989964 kB,
kept in `inside-b3-16-flex-r1-failed-provider-500-at-the-arms`.

## The driver checked against the page's account of it

The page's part "How many builds,
and with what job count" says this driver:
"builds `--release --test native_binary` with `--jobs 1`,
and its arms are `cargo nextest run` on that target".
Read against the file at `a0c3186926`,
that holds,
and four things it does not name are here:

- the build's whole line is
  `cargo build --release --locked --features test-only-switches --jobs 1 --test native_binary`
  (`e2e/removal-force-guest-arm-scripts.ts`:150);
- the arms are one
  `cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --no-fail-fast --status-level fail --filterset <the selected arms>`
  (`e2e/removal-force-guest-arm-scripts.ts`:193),
  which selects twelve tests from `e2e/removal-force-guest-arms.ts`;
- the build step first makes a 6 GiB swap file,
  and its `cargo` line is the last of the script's lines;
- the built target is the `native_binary` test target,
  whose binary needs the wrapper binary beside it,
  because the fixture takes that path from `env!("CARGO_BIN_EXE_monochromatic-git-policy-cli")`
  (`src/native/binary/binary_zfs_removal_force_guest_fixture.rs`:78),
  so one build of it reports two executables.

## What the driver's arms start, and whether a pushed binary can start that way

The arm's own line is that `cargo nextest run`.
What it needs in a guest is a `target` folder,
because nextest asks cargo to build the target before the tests run.

A pushed test binary is `libtest`,
not `nextest`,
and its arguments are its own.
Two of its properties decide whether the twelve arms can start from it:

- it takes more than one positional filter and **or**s them:
  measured with the toolchain of the image this round built,
  `rustc --test` on a two-test file answers `running 2 tests` for two names given as filters,
  so the twelve names the driver's filterset selects can be named in one direct start;
- `--nocapture` is what lets the marker lines reach the log,
  which a direct start of another driver's arm once lacked and failed its checks
  (the page's part "The control arms and the spread of every committed window",
  `fm-o5`).

What a direct start does not do,
and what therefore stops this driver's arm from running on a pushed binary as it stands:

- `cargo nextest run --test native_binary` is a cargo command,
  so without a `target` folder it compiles the target again,
  which is the step this route exists to leave out;
- nextest's `--filterset` language,
  `test(a) | test(b)`,
  is not libtest's,
  and the driver builds that filterset in `filtersetOf` for nextest alone;
- nextest runs one process per test,
  where a direct start runs the twelve in one process with a thread per test,
  so a test that leaves global state behind takes the others with it;
- the shape that keeps nextest,
  `cargo nextest run --archive-file`,
  refuses the driver's cargo words (`--release`,
  `--locked`,
  `--features`,
  `--test`),
  and asks for an archive made in the container by `cargo nextest archive`,
  which is a second helper and a second format to keep in step
  (the page records that shape's help text and its refusal in "How an arm starts").

So this round started the arms from the pushed binary the only way the driver's own pieces allow:
one direct start of the test binary,
the twelve test names as libtest filters,
`--nocapture`,
two test threads,
and the driver's own four environment lines and marker checks around it.
That is a change to how the arm starts,
and it is stated as one.

## What each route stores for good and gives up

For each arm as this driver would run it every day.
No recommendation is made.

### `inside-standing`, today's route

Stores for good:
nothing.
The driver as it stands is the route,
and no file changes.

Gives up:
the build's wall time inside the machine's billed window at one job,
which is the round's largest single step,
and the machine's memory,
because the build sets the machine's peak.

### `outside-standing`

Stores for good:

- one helper under `package/git-policy/cli/bin/` that takes a driver's crate path,
  its cargo words and the executables it expects,
  starts a container in a slot and packs the executables cargo reported
  (`--message-format=json`,
  whose `executable` fields name the real paths);
- one call site per driver's build step;
- the image tag and the tools inside it,
  about 3.8 GB in this account's store;
- one artifacts tarball per build,
  which a later arm of the same commit may reuse;
- a wait for a slot at the start of every round,
  because the build takes a place on this machine;
- a change to how every driver's arm starts,
  since a pushed binary runs under `libtest` or under nextest's archive,
  never under the driver's `cargo nextest run --test` line.

It does not give up the guest's toolchain:
the recipe's preparation installs Rust and `cargo-nextest` whatever the route,
and removing that is a change to the ZFS binding's package.

Gives up:

- the guest's own record of the build,
  which becomes this machine's container log;
- the guarantee that the build runs where it is sized,
  which becomes this machine's memory and its slots;
- nextest's filterset language,
  its one-process-per-test isolation and its status levels,
  unless the archive route is taken;
- any build beyond two at once,
  which is what the wait for a slot measures.

### `inside-b3-16-flex`

Stores for good:

- the size a round names,
  which is one value in the command that starts it,
  `MVM_OVH_FLAVOR=b3-16-flex`;
- a build step whose job count follows the size,
  either in the driver or in a script of the round's own,
  because the driver's step fixes `--jobs 1` today.

Gives up:

- the smallest size and the room one round takes in a region,
  since 16000 MiB of a region's 25000 MB is one `b3-16-flex` machine
  where 8000 MiB is one `b3-8-flex`;
- about 1.8 times the money an hour,
  `0.179685` against `0.097985` CAD,
  which no figure here weighs;
- the fixed job count,
  which becomes a value derived from a build peak this round measured.

## What each file is

- `steps.tsv`:
  one line a step of every arm and run,
  with the columns the brief names.
- `summary.tsv`:
  one line an arm and run,
  with its billed and wall seconds,
  its build's seconds and peak,
  whether its arms passed,
  and its two ratios to the control run made nearest to it in time.
- `<arm>r<run>-steps.tsv`:
  that one run's step lines,
  as its arm script wrote them.
- `<arm>r<run>-guest-facts.txt`:
  the release,
  kernel,
  OpenZFS version,
  `MemTotal`,
  vCPU count and processor the machine answered.
- `<arm>r<run>-create.log` and `<arm>r<run>-destroy.log`:
  `mvm`'s own lines for that machine's create and destroy,
  masked of the address,
  the instance identifier,
  the project and the region.
- `<arm>r<run>-crate-build.log`:
  the guest's build step,
  with its `df` and `free` readings,
  its swap-file line and cargo's `Finished ... in`.
- `<arm>r<run>-arm.log`:
  the arms' own output as the host pulled it,
  which is what the marker checks read.
- `<arm>r<run>-arm-shell.log`:
  the detached script's log,
  which holds the arm step's own start and end.
- `<arm>r<run>-guest-meminfo-samples.log`:
  the guest's sampler,
  `AnonPages`,
  `MemAvailable`,
  `SwapFree` and `SwapTotal` every five seconds.
- `<arm>r<run>-guest-clock-offset.txt`:
  the guest's clock against this host's,
  read inside one command.
- `<arm>r<run>-arms-passed.txt`:
  the marker lines the pulled arm log lacked,
  and whether a `SKIPPED` line stood in it.
- `<arm>r<run>-host-before.txt`:
  this machine's processors,
  memory and load average as the container build began.
- `<arm>r<run>-container-build.log` and `<arm>r<run>-container-build.peak`:
  the container's own log and the peak of its cgroup.

## What this round did not measure, and why

- It did not run the driver's own mise task as a single command,
  `mise run //package/git-policy/cli:e2e:removal-force -- all`,
  because a timing of every step is what the brief asks,
  and the driver's `all` step prints no per-step clock.
- It measured no container build at one or two jobs:
  four jobs is the arm's own setting,
  and the brief allows one build per arm.
- It did not run the arms from a nextest archive,
  which is the other way to start a pushed binary.
- It did not time the image build as a step of an arm,
  because it was built in a slot of its own before the first outside arm.
- Its sampler starts after the create and the facts step,
  so it covers the build and the arms and part of the preparation,
  never the machine's whole life.
- It measured no kept machine,
  no provider snapshot,
  no smaller size and no shipped change.

## The arms, run by run

Every figure below is one run.
The billed window runs from the create being issued to the destroy returning,
and the wall clock runs from the first thing the arm waited for to its last step.
A ratio is to the control run made nearest to it in time,
and a control's own ratio is 1.

### `inside-standing`, run 1

The machine was `yi-inside-standing-1`,
a `b3-8-flex` of 2 vCPUs and 7937936 kB of `MemTotal`,
booted into Ubuntu 24.04.4 LTS with kernel `6.8.0-136-generic`,
and prepared with OpenZFS `zfs-2.4.4-1`.

- `create`:
  66.6 s (`2026-11-29T21:21:26-05:00` to `21:22:32`);
- `prepare`:
  645.3 s;
- `facts`:
  15.7 s;
- `source-push`:
  74.4 s,
  snapshot and tarball included;
- `build`:
  887.1 s by this host's clock,
  and 826 s by the guest's own times of its log,
  with cargo's line reading `Finished ... in 13m 45s`;
- `arms`:
  89.1 s by this host's clock,
  of which nextest's own summary reads:
  `Summary [ 18.388s] 12 tests run: 12 passed, 1386 skipped`;
- `destroy`:
  27.4 s.

The billed window is 1947 s,
which is 32.5 minutes,
and this arm waited for nothing before its create,
so its wall clock is the same 1947 s.
The arm whose figures this is is the control of the other two.

The guest's sampler took 358 samples over its life.
In the build's own window,
read from the guest's clock times of the build log:

- `AnonPages` peaked at 2655212 kB,
  which is 2.53 GiB;
- `MemAvailable` never fell below 4751728 kB,
  which is 4.53 GiB;
- the swap file was made during the build and never written to:
  159 samples read `SwapTotal` 0,
  and the 198 after the file was made read `SwapFree` equal to `SwapTotal`.

The preparation's own samples,
before the build,
peak at `AnonPages` 1542784 kB,
which is 1.47 GiB.
The arms and the pulls after the build peak at 87816 kB.

The twelve arms passed:
the pulled log holds all thirteen marker lines,
it holds no line starting with `SKIPPED`,
and nextest reports `12 passed`.

### `outside-standing`, run 1

The machine was `yi-outside-standing-1`,
a `b3-8-flex` of 2 vCPUs and 7937928 kB of `MemTotal`,
booted into Ubuntu 24.04.4 LTS with kernel `6.8.0-136-generic`,
and prepared with OpenZFS `zfs-2.4.4-1`.

The container build that produced its artifacts ran before this attempt,
in a slot this round waited 821 s for,
and this attempt reused its tarball rather than building a second one.
Its own figures:

- the wait for a slot:
  821 s (`2026-11-29T23:49:12-05:00` to `2026-11-30T00:02:53-05:00`);
- `container-build`:
  241.0 s,
  of which the compiler is 236 s with cargo's line reading `Finished ... in 3m 54s`;
- its own cgroup's `memory.peak`:
  4537843712 bytes,
  which is 4431488 kB or 4.33 GiB,
  under a `memory.max` of 10737418240 bytes;
- this machine before it:
  32 processors,
  `MemAvailable` 13983808 kB,
  and a load average of 10.88.

The round itself:

- `create`:
  78.3 s (`2026-11-30T01:23:01-05:00` to `01:24:19`);
- `prepare`:
  658.4 s;
- `facts`:
  12.0 s;
- `source-push`:
  10.8 s;
- `artifacts-push`:
  20.1 s,
  which is 20495355 bytes of tarball;
- `place`:
  10.8 s,
  unpacking the source tree and then the artifacts at `/opt/removal-force-guest`;
- `arms`:
  57.1 s by this host's clock,
  of which the test binary's own summary reads
  `test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1386 filtered out; finished in 18.48s`;
- `destroy`:
  29.5 s.

The billed window is 1044 s,
which is 17.4 minutes.
The wall clock `summary.tsv` states is 6673 s,
from the slot wait's start to this attempt's destroy,
and it holds the wait,
the build,
and the 80 minutes in which this arm held no machine and this round ran other work.

The twelve arms passed from the pushed binary:
12 tests ran and all passed,
the pulled log holds all thirteen marker lines,
and it holds no line starting with `SKIPPED`.
The binary the guest held is the container's own artifact,
`sha256 47335c7af2fa80145ec14551311b2131cefe3ee42d9717e8b99d19c941006381`,
18367688 bytes,
its floor `GLIBC_2.39`,
and it names the crate path 27 times;
the wrapper built beside it is 32543176 bytes,
`GLIBC_2.39`,
and names the crate path 99 times.
The guest held no compiler on the step's `PATH`,
and the step ran no `cargo`.

One attempt before this one started the same binary with two test threads,
and two of the twelve arms failed there:

- `zfs_removal_force_guest_a_clone_the_wrapper_cannot_prove_arm` failed with
  `the unmount step 'receipt' did not prove the clone absent (no result for this request was filed within 30000 milliseconds, ...)`,
  and `left: Some(1)` against `right: Some(0)`;
- `zfs_removal_force_guest_a_reused_names_origin_another_clone_depends_on_arm` failed in the same run.

That attempt's logs are kept as `outside-standing-r1-take7-two-arms-failed-two-threads-*`,
and they are what a one-process direct start costs this driver:
two arms that wait on a 30 s receipt bound collide when two tests share one process.
Run at one thread,
the same binary passed all twelve.

### `inside-b3-16-flex`, run 1

The job count is derived from the size.
It is not chosen.
The one-job build's own peak,
from `inside-standing-r1`,
is `AnonPages` 2655212 kB,
which is 2.53 GiB;
a reserve of 2.0 GiB is left for the rest of the guest;
and the machine's own `MemTotal` of 15989960 kB is 15.25 GiB,
so the size holds five such jobs,
which its four vCPUs cap at four.
The build step therefore ran the driver's own words at `--jobs 4`,
from a script of this round's own that changes the job count and nothing else.

The machine was `yi-inside-b3-16-flex-1`,
a `b3-16-flex` of 4 vCPUs and 15989960 kB of `MemTotal`,
booted into Ubuntu 24.04.4 LTS with kernel `6.8.0-136-generic`,
and prepared with OpenZFS `zfs-2.4.4-1`.

- `create`:
  111.8 s (`2026-11-30T01:42:38-05:00` to `01:44:30`);
- `prepare`:
  450.1 s;
- `facts`:
  14.0 s;
- `source-push`:
  11.1 s;
- `build`:
  376.3 s by this host's clock,
  and 336 s by the guest's own times of its log,
  with cargo's line reading `Finished ... in 5m 28s`;
- `arms`:
  70.1 s by this host's clock,
  of which nextest's own summary reads:
  `Summary [ 25.481s] 12 tests run: 12 passed, 1386 skipped`;
- `destroy`:
  31.2 s.

The billed window is 1164 s,
which is 19.4 minutes,
and this arm waited for nothing,
so its wall clock is the same 1164 s.

The guest's sampler took 197 samples.
In the build's window `AnonPages` peaked at 3034192 kB,
which is 2.89 GiB,
and `MemAvailable` never fell below 12404076 kB,
which is 11.83 GiB,
so on this size the job count was capped by the virtual CPUs and not by memory.
Four jobs therefore held 0.36 GiB more than one job did.

The twelve arms passed,
with all thirteen marker lines and no line starting with `SKIPPED`.

### `inside-standing`, run 2

The machine was `yi-inside-standing-2`,
a `b3-8-flex` of 2 vCPUs and 7937936 kB of `MemTotal`,
booted into Ubuntu 24.04.4 LTS with kernel `6.8.0-136-generic`,
and prepared with OpenZFS `zfs-2.4.4-1`.

- `create`:
  100.3 s (`2026-11-30T02:04:30-05:00` to `02:06:11`);
- `prepare`:
  638.2 s;
- `facts`:
  19.7 s;
- `source-push`:
  11.0 s;
- `build`:
  898.6 s by this host's clock,
  and 860 s by the guest's own times of its log,
  with cargo's line reading `Finished ... in 14m 19s`;
- `arms`:
  56.5 s by this host's clock,
  of which nextest's own summary reads:
  `Summary [ 20.146s] 12 tests run: 12 passed, 1386 skipped`;
- `destroy`:
  29.9 s.

The billed window is 1860 s,
which is 31.0 minutes,
and this arm waited for nothing,
so its wall clock is the same 1860 s.

The guest's sampler took 337 samples.
In the build's window `AnonPages` peaked at 2627708 kB,
which is 2.51 GiB,
and `MemAvailable` never fell below 4807204 kB,
which is 4.58 GiB;
the preparation's own peak before it is 1527544 kB,
which is 1.46 GiB.

The twelve arms passed,
with all thirteen marker lines and no line starting with `SKIPPED`.

The two control runs therefore sit 87 s apart in their billed windows,
which is 1.5 minutes:
1947 s and 1860 s,
or 32.5 and 31.0 minutes.
Their builds are 887.1 s and 898.6 s,
whose guest logs read 13m 45s and 14m 19s,
and their build peaks are 2655212 kB and 2627708 kB,
which is 2.53 and 2.51 GiB.

### `outside-standing`, run 2

The machine was `yi-outside-standing-2`,
a `b3-8-flex` of 2 vCPUs and 7937928 kB of `MemTotal`,
booted into Ubuntu 24.04.4 LTS with kernel `6.8.0-136-generic`,
and prepared with OpenZFS `zfs-2.4.4-1`.

This run reused the artifacts of run 1,
so its `wait-for-slot` and `container-build` lines are that build's own figures:
821 s of waiting,
241.0 s of building,
and a peak of 4431488 kB.

- `create`:
  57.1 s (`2026-11-30T02:36:35-05:00` to `02:37:33`);
- `prepare`:
  645.2 s;
- `facts`:
  17.0 s;
- `source-push`:
  9.0 s;
- `artifacts-push`:
  14.9 s;
- `place`:
  10.1 s;
- `arms`:
  63.0 s by this host's clock,
  of which the test binary's own summary reads
  `test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1386 filtered out; finished in 19.12s`;
- `destroy`:
  19.0 s.

The billed window is 918 s,
which is 15.3 minutes.
The two outside runs' billed windows are 1044 s and 918 s,
which are 17.4 and 15.3 minutes,
and they sit 2.1 minutes apart.
Their round steps are close:
the preparations are 658.4 s and 645.2 s,
the arms steps are 57.1 s and 63.0 s,
and their destroy steps 29.5 s and 19.0 s.

### `inside-b3-16-flex`, run 2

The machine was `yi-inside-b3-16-flex-2`,
a `b3-16-flex` of 4 vCPUs and 15989952 kB of `MemTotal`,
booted into Ubuntu 24.04.4 LTS with kernel `6.8.0-136-generic`,
and prepared with OpenZFS `zfs-2.4.4-1`.
The build ran at the same four jobs,
derived from the same one-job peak.

- `create`:
  119.2 s (`2026-11-30T03:09:45-05:00` to `03:11:45`);
- `prepare`:
  403.0 s;
- `facts`:
  13.8 s;
- `source-push`:
  18.7 s;
- `build`:
  332.5 s by this host's clock,
  and 283 s by the guest's own times of its log,
  with cargo's line reading `Finished ... in 4m 41s`;
- `arms`:
  58.2 s by this host's clock,
  of which nextest's own summary reads:
  `Summary [ 23.500s] 12 tests run: 12 passed, 1386 skipped`;
- `destroy`:
  20.8 s.

The billed window is 1062 s,
which is 17.7 minutes,
and this arm waited for nothing,
so its wall clock is the same 1062 s.

In the build's window `AnonPages` peaked at 2980756 kB,
which is 2.84 GiB,
and `MemAvailable` never fell below 12379920 kB,
which is 11.81 GiB.

The twelve arms passed,
with all thirteen marker lines and no line starting with `SKIPPED`.

The two `b3-16-flex` runs sit 102 s apart in their billed windows,
1164 s and 1062 s,
which are 19.4 and 17.7 minutes,
and their builds are 376.3 s and 332.5 s,
whose guest logs read 5m 28s and 4m 41s.

## What this round chose that the brief left open

- **An arm runs through a script of this round's own,
  which calls the driver's modules.**
  The driver's `all` step was not taken,
  because it prints no per-step clock and the brief asks for every step's time.
  What that costs:
  the figures come from a harness of this round,
  whose guest words,
  markers and checks are the driver's own.
- **Guest scripts are pushed and run by path.**
  `mvm exec` hands its words to the remote shell joined by spaces,
  so a `sh -c` one-liner reached the guest split into words;
  every guest step of this round is therefore a file pushed into `/mnt/shared` and named on the command line,
  which is the driver's own detached-script route.
- **The direct start runs at one test thread.**
  Two threads broke two of the twelve arms in one attempt,
  both on the 30 s receipt bound their own scene waits for.
  The way not taken is `cargo nextest run --archive-file`,
  which keeps nextest's isolation but needs `cargo nextest archive` in the container;
  nobody here measured it.
  What the choice costs:
  the twelve arms share one process,
  and a test that leaves global state behind takes the others with it.
- **One artifacts tarball served both outside runs.**
  The page's design says a later arm of the same commit reuses an artifact set rather than building again,
  and a second build would have cost another 241 s of this machine and another wait for a slot.
  What that costs:
  the second outside run's `container-build` line is the first run's.
- **A guest step the provider answered with a 500 was run again,
  up to three times.**
  The page records such an answer as no defect of a round (`fm-o3`).
  Every attempt is in the log list below,
  with the machine it cost.
- **The regions were tried in this order:
  `EU-SOUTH-MIL`,
  `EU-WEST-PAR`,
  `DE1`,
  `GRA11`,
  `RBX-A`,
  `SBG5`,
  `UK1`,
  `WAW1`.**
  The brief asks for the other regions in the order `update` printed them,
  which starts at `DE1`;
  this round put the two three-zone regions first because they are the ones whose rooms hold a `b3-16-flex` machine.
  What that costs:
  the first region a two-vCPU create tried is not the first one `update` lists.
  No machine of this round stood in the first region of the project,
  which the brief keeps for the eight- and sixteen-vCPU sizes other rounds measure.

## Every machine this round made, and that it is gone

The name is the one `mvm` was given,
and a name was used again for a second machine once its first was destroyed.
Every machine was destroyed by its own name,
and the listing of this round's prefix stood empty after each arm.

- `yi-inside-standing-1`:
  a `b3-8-flex`,
  twice;
  the first ran from `2026-11-29T20:50:06-05:00` and its destroy returned at `21:18:33`,
  after the build passed and this round's own log-timing step refused;
  the second is the counted `inside-standing` run 1,
  `21:21:26` to `21:53:53`.
- `yi-outside-standing-1`:
  a `b3-8-flex`,
  seven times.
  The first was created at `2026-11-29T22:10:39-05:00`,
  the create having been issued before the container build started,
  and this round destroyed it at `22:17:23` after the container built nothing.
  The second ran from `23:22:13` to `23:40:02`,
  and this round failed to read its container's peak.
  The third ran from `00:03:18` to `00:18:06`,
  and its place step found no crate path.
  The fourth ran from `00:23:53` and its prepare step met a provider 500,
  which this round ended by destroying the machine at `00:38:03`.
  The fifth ran from `00:38:57` to `00:55:35`,
  and its place step named a path the artifacts did not hold.
  The sixth ran from `01:01:37` to `01:17:43`,
  and its twelve arms ran in one process at two threads,
  where two of them failed.
  The seventh is the counted `outside-standing` run 1,
  created at `01:23:16` and destroyed at `01:40:25`.
- `yi-inside-b3-16-flex-1`:
  a `b3-16-flex`,
  twice;
  `23:43:48` to `00:00:48`,
  whose arms step the provider answered with a 500 on a push;
  and the counted `inside-b3-16-flex` run 1,
  `01:42:38` to `02:02:02`.

No machine of this round was refused for its region's room,
so no `wait-for-room` step stands in `steps.tsv`:
`mvm` moved to the next region inside its own create each time,
and the create's log names which region it settled in.

## The three arms beside each other

Each figure is a range across the two runs of its arm,
and the windows are the machine's billed ones in this round's own hours.

- `inside-standing`:
  1947 s and 1860 s,
  which is 32.5 and 31.0 minutes.
- `outside-standing`:
  1044 s and 918 s,
  which is 17.4 and 15.3 minutes,
  and 0.47 to 0.56 of the control's window when every pairing of the two arms' runs is taken.
- `inside-b3-16-flex`:
  1164 s and 1062 s,
  which is 19.4 and 17.7 minutes,
  and 0.55 to 0.63 of the control's window.

The builds themselves:

- inside at one job:
  887.1 s and 898.6 s,
  whose guest logs read 13m 45s and 14m 19s,
  at `AnonPages` peaks of 2655212 kB and 2627708 kB,
  which is 2.53 and 2.51 GiB;
- inside at four jobs on the bigger size:
  376.3 s and 332.5 s,
  whose guest logs read 5m 28s and 4m 41s,
  at peaks of 3034192 kB and 2980756 kB,
  which is 2.89 and 2.84 GiB;
- outside:
  the container's build,
  241.0 s once,
  with cargo's line at 3m 54s,
  and a cgroup peak of 4431488 kB,
  which is 4.33 GiB,
  under a `memory.max` of 10737418240 bytes.
  The second outside run reused that build,
  so one container build stands behind both runs.

Two figures about the outside route's wait,
which the owner's correction asks to be counted:

- the build waited 821 s for one of the two slot files,
  and a first attempt,
  which built the image and nothing else,
  waited 715 s for it,
  which is 1536 s of waiting in this round's own hours;
- a failed attempt at 22:10:39 lost two seconds of a build because `systemd-run --scope` gave `/bin/bash -s` no input,
  and its machine stood from `22:10:39` to `22:17:23`.

The wall figures of the two outside runs in `summary.tsv` are 6673 s and 10961 s,
and they are not the round's cost:
the wait for a slot was made once,
before both runs,
and each run's span from that wait to its destroy holds the other runs' machines and hours.
The round each run made on the machine is its billed window,
1044 s and 918 s,
and the wait that made its artifacts possible is 821 s,
which one of the two paid in full.
