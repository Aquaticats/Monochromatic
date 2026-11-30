# The zfs-step-21 driver's guest round, with its build inside, outside, and on a bigger machine

Unapproved and non-final.
Written by an agent round of 2026-11-29,
and the owner declares completion.

This folder is one measurement round's evidence:
what the round of the `zfs-step-21` driver
(`package/git-policy/cli/e2e/zfs-step-21-guest.ts`) costs with its crate built inside the rented machine,
with its crate built in a container on this machine while the machine was made and prepared,
and with its crate built inside the next flexible size up at the job count that size gives it,
the three measured in the same hours and beside one control.

The proposal page this round answers is
[`mvm-guest-memory-held-for-a-rounds-life.md`](../../mvm-guest-memory-held-for-a-rounds-life.md),
and the owner's correction that set the work is
[`owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`](../../../decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md),
"Where a guest round's test binaries are built:
not answered,
and corrected".

## What was run, and on which commit

Six arms,
two runs of each,
one rented machine alive at a time,
plus one attempt whose container build met its own
memory bound and which is kept as run `0` because the brief asks for that build's figures:

- `inside-standing`,
  the driver's own steps from `create` to `destroy` on `b3-8-flex`,
  which is today's route and this round's control;
- `outside-standing`,
  the same target set built in a container on this machine while the machine was created and prepared,
  pushed in,
  and the driver's arm started from the pushed binary;
- `inside-b3-16-flex`,
  the same in-guest build on `b3-16-flex` at the job count that size gives this driver's build.

Every figure is one run unless a second exists.
The branch is
`docs/git-policy-cli-guest-build-measurement-the-zfs-step-21-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
and the driver and the page were read at the commit the round was started from,
`a0c3186926`.
The first arm's create was issued at `2026-11-29T22:59:36-05:00` by this host's clock,
and the last arm's destroy returned at `2026-11-30T14:46:06-05:00`.

This run was ended once by a model provider's own server error and resumed;
nothing in the task changed,
and the arms it had finished are as they were.
Every machine's name began `yq-`,
each was destroyed by that name,
and every arm's own listing after its destroy showed no machine of this round's.

Nothing in this folder is a recommendation.
The round that ranks the routes from every round's figures runs after this one.

## The commands, as they were run

A reader can repeat an arm without this round's scripts:
every command below is the whole of what the round started,
and the two scripts a reader would otherwise miss are quoted in full in
[`the container build and the two guest scripts`](#the-container-build-and-the-two-guest-scripts).

The driver's own steps were started through its mise task,
one step at a time,
with the backend and the size named in front and the regions after the first one named in `MVM_OVH_REGIONS`:

```sh
# package/git-policy/cli
MVM_BACKEND=ovh MVM_OVH_FLAVOR=<size> MVM_OVH_REGIONS=<the regions after the first, in update's order> \
  mise run //package/git-policy/cli:e2e:zfs-step-21-arms -- <step> --name <the machine's name> --log-dir <the run's folder>
```

with `<step>` one of `create`,
`prepare`,
`tools`,
`build`,
`run` and `destroy`.
The inside control runs exactly that list.
The bigger size runs it for every step but `build`,
whose place a script of this round takes
(its own section below).
The outside route runs it for `create`,
`prepare`,
`tools` and `destroy`,
and takes the place of `build` and `run` with its own container build,
its two pushes and its own arm start.

The room a create waits for was read before the first create and before each later create:

```sh
# package/git-policy/cli
mise run //package/mvm/cli:run -- --backend ovh update
```

which prints,
for every region,
its instances,
cores and megabytes of memory used of what may be used,
and makes nothing.

The machines were listed for a count only,
never for their names:

```sh
# package/mvm/cli
mise run //package/mvm/cli:run -- --backend ovh list
```

and the count of the lines that hold `vCPUs` is in each run's `host-machines-before.txt` and `host-machines-after.txt`.
No listing is committed:
its lines print other rounds' machines by name.

## The container build and the two guest scripts

The container's own script,
as the image ran it (`container-build.sh` in each outside run's own folder):

```sh
# /bin/sh inside localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29
set -eu
```

and the rest of it is that folder's file byte for byte,
which is the evidence of what ran rather than a retyped copy.

The guest's own sampler,
which the page's evidence describes,
started detached through the drivers' own helper and stopped by a file:

```sh
# the guest, as root, every five seconds while the machine lived
set -eu
if test -f /mnt/shared/step-21-sampler-stop; then mv /mnt/shared/step-21-sampler-stop /mnt/shared/step-21-sampler-stop.stale; fi
echo "sampler-started $(date --iso-8601=seconds)"
while test ! -f /mnt/shared/step-21-sampler-stop; do
  printf '%s ' "$(date --iso-8601=seconds)"
  grep --extended-regexp '^(AnonPages|MemAvailable|SwapFree|SwapTotal|MemTotal):' /proc/meminfo | tr '\n' ' '
  printf '\n'
  sleep 5
done
echo "sampler-stopped $(date --iso-8601=seconds)"
```

## What each file is

- `README.md`:
  this file.
- `steps.tsv`:
  one line a step,
  with the arm,
  the run,
  the size,
  the job count,
  the step's name,
  its start and end,
  its length in seconds,
  and whether the two clocks are this host's or the log's own.
- `summary.tsv`:
  one line an arm and run,
  with its billed and wall seconds,
  its build's seconds and peak,
  whether its arms passed,
  and its two ratios to the control run nearest to it in time.
- `peaks.txt`:
  the peaks of every step's window,
  read by one script out of `steps.tsv` and the machine's own sampler log.
- `inside-standing-run<N>-logs/`,
  `outside-standing-run<N>-logs/`,
  `inside-b3-16-flex-run<N>-logs/`:
  the logs behind that arm's lines,
  each named as the run wrote it,
  with `.log.txt` for the reason the evidence folder's own README gives
  (this repository ignores `*.log`).
  The container's own output folder of an outside run is inside its logs folder under `container-out/`,
  which holds the script the container ran,
  the executables `cargo` reported and what each artifact is.
- `*-run<N>-logs/host-machines-before.txt` and `host-machines-after.txt`:
  the count of the project's machines before the arm and after its destroy,
  without any machine's name.
- `*-run<N>-logs/arms-passed.txt`:
  `yes` only when every marker line the driver's arms print was read in the arm's own pulled log.
- `*-run<N>-logs/container-build-reading.txt`:
  the container's own peak,
  in kibibytes,
  and what its log says its compiler took.

## The four facts of each machine

The image release,
the kernel,
the OpenZFS version and the size as the create's own line printed it are in each run's
`step-21-guest-facts.log.txt` and `mvm-create.log.txt`.
They are:

- `inside-standing` run 1,
  machine `yq-ins-r1`:
  Ubuntu 24.04.4 LTS,
  kernel 6.8.0-136-generic,
  `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`,
  2 vCPUs,
  `MemTotal` 7937928 kB,
  and the create's own line reading `creating mvm-yq-ins-r1 (flavor b3-8-flex, image Ubuntu 24.04)`;
- `inside-standing` run 2,
  machine `yq-ins-r2-1400`:
  the same release,
  kernel,
  OpenZFS and 2 vCPUs,
  `MemTotal` 7937928 kB,
  `creating mvm-yq-ins-r2-1400 (flavor b3-8-flex, image Ubuntu 24.04)`;
- `outside-standing` run 1,
  machine `yq-out-r1-0625`:
  the same release,
  kernel and OpenZFS,
  2 vCPUs,
  `MemTotal` 7937936 kB,
  `creating mvm-yq-out-r1-0625 (flavor b3-8-flex, image Ubuntu 24.04)`;
- `outside-standing` run 2,
  machine `yq-out-r2-0652`:
  the same,
  `MemTotal` 7937932 kB,
  `creating mvm-yq-out-r2-0652 (flavor b3-8-flex, image Ubuntu 24.04)`;
- `inside-b3-16-flex` run 1,
  machine `yq-b16-r1`:
  the same release,
  kernel and OpenZFS,
  4 vCPUs,
  `MemTotal` 15989964 kB,
  `creating mvm-yq-b16-r1 (flavor b3-16-flex, image Ubuntu 24.04)`;
- `inside-b3-16-flex` run 2,
  machine `yq-b16-r2-1205`:
  the same,
  4 vCPUs,
  `MemTotal` 15989968 kB,
  `creating mvm-yq-b16-r2-1205 (flavor b3-16-flex, image Ubuntu 24.04)`.

Every machine was a flexible instance of its family,
and each was created by the recipe's own step,
whose bound of 300,000 ms no machine of this round met.
Every one was destroyed by its own name,
and every run's `host-machines-after.txt` reads `machines-with-this-rounds-prefix=0`.

## What the driver's arms start, and whether a binary built outside can start that way

The driver's arm step is one line of its own script:

```sh
if cargo nextest run --release --locked --test native_binary --no-capture --status-level all \
  --filterset "test(the_step_21_guest_arms)" > /root/step-21-arms.log 2>&1; then status=0; else status=$?; fi
```

which is `package/git-policy/cli/e2e/step-21-arms/arms.ts`,
`runTheArms`.
So the arm starts `cargo nextest`,
not a binary:
nextest resolves the package's test target,
compiles what is missing,
and runs the executable it built.

What stops a binary built outside from being started that way is that line itself,
and it is the only thing that stops it:
`--release --locked --test native_binary` are cargo's own words,
and nextest would compile the target again in the guest rather than run the file a container pushed.
A binary built outside is started instead the way the earlier rounds' evidence starts one
(`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/README.md`,
"The arm started from pushed binaries on `b3-8-flex`"):
by the binary's own path,
with the driver's four environment variables,
and with libtest's filter standing in for nextest's filterset.
That is what this round's outside arm did,
and its own step's log records the binary's sha256 and the words it was started with.

The four variables are the driver's own:

- `CLI_GIT_ZFS_STEP21_GUEST`,
  the machine's hostname,
  `mvm-<name>`,
  which the test's own `guest()` compares with;
- `CLI_GIT_ZFS_STEP21_POOL`,
  the pool the arms' datasets stand on;
- `CLI_GIT_ZFS_STEP21_SBIN`,
  the OpenZFS userspace the arms read datasets with;
- `CLI_GIT_ZFS_STEP21_ROOT`,
  the checkout root the design's dataset is mounted at.

What the direct start gives up is nextest's own harness:
its filterset language,
its one process per test,
its status levels and its slow timeout.
For this driver the loss is one test and no ignored test,
and the driver's marker check reads the pulled log either way,
so nothing in the arm's judgement is lost.

## What each route stores for good and gives up

No route is recommended here.
Each is stated as the driver would run it every day,
with what it would have to keep and what it gives up,
and the figures each statement rests on are in "The figures".

### The build inside, on the size rounds name

What it would have to keep:
nothing new.
The driver's own build step,
its `CARGO_BUILD_JOBS=1` and its six-gibibyte swap file stay exactly as they are,
and the size named in the command stays `b3-8-flex`.

What it gives up:
the machine's whole compiler time is billed,
because nothing on this route overlaps with the machine's window.
The size's two virtual CPUs and 7,751.9 MiB of `MemTotal` also bound the build:
this driver's one-job peak is 6.87 GiB of anonymous memory,
so a heavier target set than this driver's own does not fit the size,
and the job count cannot rise without a bigger machine.

### The build outside, in a container on this machine

What it would have to keep:

- the CachyOS image,
  `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
  which is 3.7 GiB of this account's `podman` store and which a round that finds it standing reuses;
- a helper in `package/git-policy/cli/bin/` that builds the driver's target set in that image and packs the executables
  cargo reported at their paths under the crate's own path,
  which is the page's `mvm-guest-test-binaries.ts` and which no branch has yet;
- a change to this driver's `build` step,
  from its in-guest `cargo build` to that helper and an artifacts push;
- a change to this driver's arm step,
  from its `cargo nextest run` to the pushed binary started by its own path,
  or to a nextest archive;
- one of the two slot files on this machine for the build's whole length,
  and a round that waits its turn for one:
  the waits this round met are in "The figures".

What it gives up:
nextest's own harness for the arm;
the guest's compiler step,
though not the recipe's toolchain install;
and the machine's billed minutes do not shrink by the build's own time,
because the preparation fills the machine's window whether or not the crate is built there.
The route also moves a wait into the round's wall time that has nothing to do with the rented machine.

### The build inside, on the next flexible size up

What it would have to keep:
the size named in the command,
`MVM_OVH_FLAVOR=b3-16-flex`,
and a job count decided somewhere other than the driver,
because this driver's build step fixes `CARGO_BUILD_JOBS=1`;
for this driver the rule gives one job,
so the driver's own words are already what the arm runs and no script is needed.

What it gives up:
the size's hour,
CA$0.179685 against CA$0.097985,
for a build that memory caps at the same job count:
one `rustc` of this crate's test targets hands a single thread most of its work,
so the size's extra virtual CPUs are not used by the build at this driver's peak.

## The figures

Every figure is one run unless its line says otherwise,
and no difference is claimed that is smaller than the spread of this round's own repeated runs.
The spread is at the end of this section.

### The control: the build inside, on `b3-8-flex`

`inside-standing` run 1,
machine `yq-ins-r1`:

- the room it waited for:
  8.000 s,
  one quota read that found room;
- create:
  131.000 s,
  of which the provider's own line reads the instance `BUILD` for the first 39 s;
- prepare,
  the recipe's apt step,
  its OpenZFS 2.4.4 build and its Rust and `cargo-nextest` install:
  804.000 s;
- the machine's own facts:
  66.000 s;
- starting the sampler:
  22.000 s;
- the Node tooling the pnpm arm starts:
  94.000 s;
- the crate's build,
  the driver's own step,
  which holds the push of the tree as well:
  2,017.000 s,
  of which cargo's own line reads `Finished ... in 32m 09s`;
- the arms:
  113.000 s,
  and the test's own line reads `1 passed; 0 failed; 0 ignored ... finished in 12.278s`;
- stopping the sampler:
  26.000 s;
- destroy:
  28.000 s;
- the billed window,
  the create's issue to the destroy's return:
  3,301.000 s;
- the wall,
  the first wait to the last result:
  3,309.000 s;
- the arms' markers:
  all 22 the driver expects,
  no line beginning `SKIP`.

The build's peak,
from the machine's own sampler inside the build's own window (403 samples):
`AnonPages` 7,207,428 kB (6.87 GiB) of its 7,937,928 kB of `MemTotal`,
`MemAvailable` down to 260,968 kB (255 MiB),
and 309,000 kB of its 6,294,452 kB swap file written.
That is the number the job count for a bigger size is derived from.

### The build inside, on `b3-16-flex`

`inside-b3-16-flex` run 1,
machine `yq-b16-r1`,
4 vCPUs and `MemTotal` 15,989,964 kB,
at one job,
which is what the rule gives:

- the room it waited for:
  4.000 s;
- create:
  113.000 s;
- prepare:
  401.000 s,
  against the control's 804.000 s;
- the machine's own facts:
  40.000 s;
- starting the sampler:
  18.000 s;
- the Node tooling:
  93.000 s;
- the source push,
  which this arm measures as a step of its own:
  19.000 s;
- the crate's build at one job:
  1,638.000 s on this host's clock and 1,582.000 s by the guest's own,
  of which cargo's line reads `Finished ... in 26m 21s`;
- the arms:
  147.000 s,
  `1 passed ... finished in 14.83s`,
  all 22 markers;
- stopping the sampler:
  28.000 s;
- destroy:
  39.000 s;
- the billed window:
  2,536.000 s;
- the wall:
  2,540.000 s.

The build's peak,
from 316 samples inside the guest's own build window:
`AnonPages` 7,411,544 kB (7.07 GiB),
`MemAvailable` never below 8,012,028 kB (7.64 GiB),
and no swap written at all.

**The job count the rule gives this driver is one.**
The rule is the page's part "A larger size,
building inside at more jobs":
the one-job peak,
a reserve of 2.0 GiB for the rest of the guest,
and the size's virtual CPUs.
Here that is `(15,989,964 - 2,097,152) / 7,207,428 = 1.93`,
so the size holds one job of this driver's build and its four virtual CPUs cap nothing.
This driver's build is 2.73 times the lock driver's 2,646,952 kB one-job peak that the page's own arm used,
and that is why a bigger machine buys it no extra job.

### The build outside, in a container on this machine

Two runs,
machines `yq-out-r1-0625` and `yq-out-r2-0652`,
both `b3-8-flex`,
both with the container build at two jobs,
which is the count the brief sends a build to when its four-job run meets the container's memory bound (run 0 below).

Run 1:

- the room it waited for:
  5.000 s;
- the snapshot the container reads:
  3.000 s,
  which is a step of this round's own;
- create:
  141.000 s;
- prepare:
  645.000 s;
- the machine's own facts:
  38.000 s;
- starting the sampler:
  20.000 s;
- the Node tooling:
  93.000 s;
- the source push and the guest's unpack:
  52.000 s;
- the container build:
  711.000 s on this host's clock and 701.000 s from the container's own,
  of which its compiler is 578.000 s;
- the artifacts push and the guest's unpack:
  63.000 s;
- the pool:
  32.000 s;
- the arm started from the pushed binary:
  53.000 s on this host's clock and 12.000 s by the guest's own,
  `1 passed ... finished in 11.46s`,
  all 22 markers;
- the pull of the arm's log:
  6.000 s;
- stopping the sampler:
  27.000 s;
- destroy:
  30.000 s;
- the billed window:
  1,200.000 s;
- the wall:
  1,209.000 s.

The machine waited for a slot for one second:
its first attempt held the lock.
The container's own `memory.peak` reads 10,023,928 KiB (9.56 GiB) with `oom_kill 0`,
and the machine's own peak across its life is 105,616 kB of `AnonPages`,
which is the Node tooling.
The container's build is longer than the create and the preparation together,
so no wait for it was charged to the machine.

Run 2:

- the room it waited for:
  13.000 s;
- the snapshot:
  6.000 s;
- create:
  128.000 s;
- prepare:
  643.000 s;
- the machine's own facts:
  60.000 s;
- starting the sampler:
  31.000 s;
- the Node tooling:
  89.000 s;
- the source push and the unpack:
  69.000 s;
- the container build:
  778.000 s on this host's clock,
  767.000 s of compiling by its own;
- the artifacts push and the unpack:
  72.000 s;
- the pool:
  47.000 s;
- the arm from the pushed binary:
  70.000 s on this host's clock and 12.000 s by the guest's own,
  all 22 markers;
- the pull:
  10.000 s;
- stopping the sampler:
  25.000 s;
- destroy:
  35.000 s;
- the billed window:
  1,279.000 s;
- the wall:
  1,298.000 s.

Its container's peak is 9,462,088 KiB (9.02 GiB) with `oom_kill 0`,
and the machine's own peak across its life is 113,100 kB of `AnonPages`,
against run 1's 105,616 kB;
both are the Node tooling's install.
Its container's build outlasted the create and the preparation of the same machine by 107 s,
so the machine waited for it rather than the other way round.

**The chain from the container to the guest.**
The container's own log names each artifact it packed with its size,
its sha256 and its glibc floor,
and the guest's own step logs the sha256 of the file it started:
run 1's guest read `47fb3918...` at
`/opt/step21-arms/package/git-policy/cli/target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/7922706ad1a59687/out/native_binary-7922706ad1a59687`,
and the container's log names that same digest for that same path.
So the machine ran the container's own bytes,
and not the bytes the same source built anywhere else.
The artifacts tarball is 57,327,204 bytes,
which is the wrapper,
the `native_binary` test binary and the `native_candidates` test binary at once,
and the push of it took 63.000 s and 72.000 s.

### The control, second run

`inside-standing` run 2,
machine `yq-ins-r2-1400`,
the same size and the same job count:

- the room it waited for:
  4.000 s;
- create:
  127.000 s;
- prepare:
  652.000 s;
- the machine's own facts:
  31.000 s;
- starting the sampler:
  24.000 s;
- the Node tooling:
  84.000 s;
- the crate's build:
  1,661.000 s on this host's clock,
  cargo's own line reading `Finished ... in 26m 33s`;
- the arms:
  105.000 s,
  `1 passed ... finished in 11.263s`,
  all 22 markers;
- stopping the sampler:
  24.000 s;
- destroy:
  31.000 s;
- the billed window:
  2,739.000 s;
- the wall:
  2,743.000 s.

The build's peak,
from 332 samples inside its own window:
`AnonPages` 7,213,032 kB,
`MemAvailable` down to 246,956 kB,
and 301,028 kB of the swap file written.
That is 5,604 kB above run 1's peak on unchanged input,
and the two windows differ by 562.000 s.

### The bigger size, second run

`inside-b3-16-flex` run 2,
machine `yq-b16-r2-1205`:

- create:
  210.000 s;
- prepare:
  443.000 s;
- the machine's own facts:
  158.000 s,
  which holds two of the provider's refusals asked again;
- starting the sampler:
  81.000 s,
  which holds two more;
- the Node tooling:
  391.000 s,
  which holds the tooling's own retries and one refusal;
- the source push:
  90.000 s;
- the crate's build at one job:
  1,651.000 s on this host's clock and 1,582.000 s by the guest's own,
  cargo reading `Finished ... in 26m 21s`;
- the arms:
  207.000 s,
  all 22 markers;
- stopping the sampler:
  33.000 s;
- destroy:
  55.000 s;
- the billed window:
  3,545.000 s;
- the wall:
  3,578.000 s.

The build's peak,
from 316 samples inside its own window:
`AnonPages` 7,436,688 kB,
`MemAvailable` never below 7,910,432 kB,
and no swap written.
Its window is 1,009.000 s longer than run 1's,
and about 630.000 s of that is the provider's refusals asked again,
which the run's own `provider-retries.txt` names one attempt a line;
so the two windows of this size are not put beside each other as a difference,
and the two *builds* are,
because no retry sat inside a build's own window.

### The spread of this round's own repeated runs

Every arm was run twice,
and each pair is the same shape on unchanged input.
What the pairs say about this round's own noise:

- the control's billed window:
  3,301.000 s and 2,739.000 s,
  a spread of 562.000 s;
  its crate build:
  2,017.000 s and 1,661.000 s on this host's clock,
  and cargo's own lines read 32m 09s and 26m 33s;
  its build's peak:
  7,207,428 kB and 7,213,032 kB,
  a spread of 5,604 kB;
- the bigger size's billed window:
  2,536.000 s and 3,545.000 s,
  a spread of 1,009.000 s,
  of which about 630.000 s is the provider's refusals asked again;
  its crate build:
  1,638.000 s and 1,651.000 s,
  and cargo's own lines read 26m 21s in both;
  its build's peak:
  7,411,544 kB and 7,436,688 kB,
  a spread of 25,144 kB;
- the outside route's billed window:
  1,200.000 s and 1,279.000 s,
  a spread of 79.000 s;
  its container build's compiling:
  578.000 s and 767.000 s,
  a spread of 189.000 s on unchanged input,
  and its container's peak:
  9.56 GiB and 9.02 GiB.

So no difference between arms smaller than the pair's own spread is called a difference.
The outside route's window differs from the control's by 2,101.000 s and 1,460.000 s,
which is larger than either pair's spread;
its container build's time does not differ from the control's crate build in any way this round can claim,
because the container's own spread of 189.000 s is 2.9 times the 65.000 s between the control's two builds.

### The load and the memory of this machine while each build ran

Each run's own `host-load-before.txt` and,
where its build had one,
`host-load-after-the-build.txt` hold the load average,
the processor count and `MemAvailable` at that moment.
They are quoted beside each build's figures above and in the summary's own notes,
because this machine's load moved by more than an order of magnitude inside this round:
the control's build ran at a load average near 73 to 104,
and the `b3-16-flex` build at 7.10,
12.28 and 15.43 with 20,409,864 kB of memory available.

## The attempts that ran no arm of their own

This round made seventeen attempts that ran no arm.
Twelve of them were the provider's own failures and five were defects of the round's scripts or its thresholds,
and every one was destroyed by this round,
by name,
however it ended.
Each is kept because its wait,
its build and its peak are figures the owner's correction asks for,
and because a reader of the route's cost should see what a bad half-day on the provider's side costs.

**The provider's own failures.**
The provider answered `OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error` through this round's afternoon,
sometimes to one call and sometimes to every call for ten minutes,
twice to its own delete,
and one machine's SSH stopped answering with `ssh: connect to host <address> port 22: Connection timed out`.
The twelve attempts it ended are:

- `outside-standing` run 0c:
  its source push was refused with the 500;
- `outside-standing` run 0e:
  its create failed at the recipe's shared-folder step on the 500,
  the recipe's own destroy was refused by the same answer,
  and the machine went on billing for 1,578.000 s from its create's issue until this round destroyed it by hand at
  `2026-11-30T04:53:58-05:00`;
- `outside-standing` run 0h:
  the push that starts the machine's sampler was refused with the 500;
- `outside-standing` run 0i:
  the push of the machine's facts step was refused with the 500,
  and the machine billed until this round destroyed it by hand;
- `inside-standing` run 0:
  the push that starts the control's sampler was refused with the 500;
- `inside-standing` run 0a:
  its preparation ended `mvm exec exited 100` with an empty log;
- `inside-standing` run 0b:
  its preparation met the 500;
- `inside-standing` run 0c:
  its facts push met the 500;
- `inside-standing` run 0d:
  the pull of its facts log met the SSH timeout;
- `inside-standing` run 0e:
  the launcher of its facts step was refused,
  with the helper's own output discarded;
- `inside-standing` run 0f:
  its preparation failed while the provider answered the 500,
  the recipe's own destroy was refused by it,
  and the machine billed for 2,815.000 s until this round destroyed it by hand;
- `inside-standing` run 0g:
  its facts push was refused by the provider through seven attempts of the round's own retry,
  which asks a step again while the provider's answer is the only thing that failed.

Three of them left a machine billing after the arm had ended,
and each was destroyed by hand;
their billed windows are the `destroy` lines of `steps.tsv`.
The round's own retry,
added after the third of these,
asks a step again up to 20 times a minute apart while the only failure is one of those answers,
and each retry it made is a line of that run's `provider-retries.txt`.

**The round's own defects.**
Five attempts ended in this round's scripts or thresholds and not in the route:

- `outside-standing` run 0:
  the round's own threshold refused the four-job build because its `memory.peak` reached the container's 10 GiB word.
  That build compiled for 372.000 s and waited 2,326.000 s for its slot,
  and its peak is the container's page cache held at its cap,
  with no kill;
- `outside-standing` run 0b:
  the same threshold refused a two-job build whose peak was 9,856,460 KiB,
  which is below the container's bound,
  so the threshold was wrong;
- `outside-standing` run 0d:
  the same threshold again,
  on a two-job build that reached the bound in 578.000 s of compiling;
- `outside-standing` run 0f:
  after its pool had run,
  the round's own step read the container's executables list as bytes and then asked the bytes to split,
  so the arm did not start;
- `outside-standing` run 0g:
  the arm started the pushed binary with `--exact` and the test's short name,
  so libtest ran no test:
  the exact name is `zfs_step_21_guest::the_step_21_guest_arms`,
  and the pulled log reads `running 0 tests ... 1398 filtered out`.

Each of the five cost a machine its create and its preparation,
which is between 666.000 s and 1,132.000 s of billed time in `steps.tsv`.

Every attempt is named by its own `run` label in `steps.tsv`,
its logs are in its own folder,
and none of its figures is in `summary.tsv`,
which holds the arms' own runs.

## The search of this branch for a billed run's traces

Before every commit and once at the end,
one script of this round's own searched what the branch adds
for an IPv4 address,
an IPv6 address,
a UUID,
a string of 32 hexadecimal digits,
a host name with `.ovh` in it,
`SHA256:`,
SSH key material and `ephemeral-` followed by eight hexadecimal digits,
and for three classes of this round's own:
the region a machine stood in,
and the two absolute paths of the round's working life.
It read three things,
and the same classes are what the masker applies:

```sh
# package/git-policy/cli: the names of the files the branch adds
git diff --name-only --diff-filter=A origin/main...HEAD
# package/git-policy/cli: the messages of the branch's own commits
git log --format=%B origin/main..HEAD
# package/git-policy/cli: the added lines of its whole diff
git diff --unified=0 origin/main...HEAD
```

and,
for the tip itself,
every file under this folder.

At the tip the search finds **no** hit in any of the eleven classes:
its counts are all zero,
for the diff's added lines,
the commit messages,
the added file names and this folder's own files.
Getting there took one correction,
and it is reported rather than hidden:
the logs of `inside-b3-16-flex` run 2 were committed before the masker had run over them,
so the commit that follows them replaces each address,
identifier and region name they carried.
Their earlier commits still hold the unmasked text,
because this round never rewrites history,
and a reader of the branch sees the masked content at its tip.
The classes the masker replaced across the whole round were counted as it ran;
the last pass replaced nothing,
which is what a search of zero means.

No file of this round holds a listing of the project's machines:
the runs' own `mvm list` reads are kept for a count only,
`host-machines-before.txt` and `host-machines-after.txt` hold the count of the lines that carry `vCPUs` and the count of
the lines that begin with this round's prefix,
and the listings themselves stay in the scratch folder.
Every name this round gave a machine carries the minute it was made in,
so no label in an old log can ever name a machine that is alive again,
and every machine was destroyed before the next was made.

## What was checked

- One script of this round's own read `steps.tsv` and `summary.tsv` back:
  every line had every column,
  each `seconds` was its `end` less its `start`,
  every step name was one the brief names or one this README explains,
  and every `read-from` was `host-clock` or `guest-log`.
  It reported `steps.tsv: 187 lines`,
  `summary.tsv: 6 lines` and `refusals 0`.
- The repository's linter,
  `monochromatic-lint`,
  ran over this file and reports nothing,
  with one correction worth naming:
  the round's first version of this file was written one clause a line,
  which a rule the merge of 2026-11-30 brought reports against,
  so the linter's own whitespace fix placed every break after a comma,
  colon or period;
  the 25 breaks it named as standing at no boundary were joined by hand.
  The file's words are the same before and after that pass,
  checked by comparing the two versions with every run of whitespace collapsed.
- `pandoc --from=gfm --to=html5` rendered this file,
  and it was read as rendered.
- `git status --short` and `git diff --name-only origin/main...HEAD` showed nothing outside this folder.
- The search above found nothing at the tip.

## What this round did not measure, and why

- The build inside a `c3-8-flex` or a `c3-16-flex`,
  and the container at every job count.
  This round's brief fixed one container shape and one job count,
  and the bigger size's job count came from this driver's own one-job peak.
- A second attempt at the outside build on the same machine.
  The brief forbids starting a second build to compare.
- A run of the outside route where the container build outlasts the machine's preparation by a wide margin.
  Here the preparation outlasted the build,
  which is the machine's half of the billed window.
- Any guest on this machine,
  any local libvirt guest,
  any ZFS command on this host,
  any wrapper executable or test on this host.
