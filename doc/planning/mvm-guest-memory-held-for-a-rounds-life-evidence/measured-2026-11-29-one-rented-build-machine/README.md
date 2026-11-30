# One rented build machine for every driver's test binaries once: what this round measured

Unapproved and non-final.
An agent wrote this on 2026-11-29 and 2026-11-30.
It reports what was run and what was read,
and the owner declares the work complete.
Nothing here is a recommendation:
no route is ranked,
and the round that ranks the routes from every round's figures runs after this one.

## What this round is

One round of the twenty-five that started together on 2026-11-29 to measure a guest round's memory and minutes.
Its one question,
the brief's:
what it costs to build every driver's test binaries once on one rented machine
and hand them to the machines that run the arms,
in place of a build inside each of them or a container build on the development machine.

The proposal page this evidence belongs to is `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`,
and its parts "One build for every driver" and "How many builds,
and with what job count" name the wide target set
and the seventeen other drivers.
No arm of that page measured this route,
and the page's own part on the question says so.

## What was run, and when

The branch this work stands on was made from `main` at `a0c31869265f010c620bb4e33804e44109d1d5d0`,
committed 2026-11-29T19:34:16-05:00.
Every machine was made from a snapshot of that tree,
taken by `copyWrapperSnapshot` from `package/git-policy/cli/bin/native-wrapper-snapshot.ts`,
which is the list the container gate builds from.

Every time in this folder is this host's clock,
read as `date --iso-8601=seconds`,
whose offset is `-05:00` for all of it,
and every stamp in `steps.tsv` carries that offset.
A guest's own stamps are UTC and say so with `+00:00`.

The arms,
in the order they ran,
each on the commit above:

- `built-on-a-rented-machine` run 1:
  2026-11-29T23:03:53-05:00 to 2026-11-29T23:48:50-05:00,
  a `c3-16-flex` build machine and a `b3-8-flex` test machine alive together;
- `control-inside-standing` run 1:
  2026-11-29T23:57:47-05:00 to 2026-11-30T00:36:13-05:00,
  the lock driver's round built inside one `b3-8-flex` machine;
- `built-on-a-rented-machine` run 2:
  2026-11-30T00:49:48-05:00 to 2026-11-30T01:32:35-05:00;
- `control-inside-standing` run 2:
  2026-11-30T02:09:20-05:00 to 2026-11-30T02:37:36-05:00;
- `built-and-run-on-one-machine` run 1:
  2026-11-30T02:41:30-05:00 to 2026-11-30T03:13:38-05:00.

Two more names stand in `steps.tsv` and are not arms of the brief:
`smoke-of-this-rounds-own-helpers` and `shape-of-the-hand-over`.
Each was a cheap `b3-8-flex` machine that ran no arm of the driver,
used to prove this round's own helpers before a long run spent a build machine.
Their steps are kept because they are the machines that were billed,
and `attempts-that-ran-no-step.jsonl.txt` holds the steps of every attempt that ended before an arm.

## The machines, and the four facts of each

Each machine answered about itself before its work was trusted,
and the create's own line says what size it was made as.
The two machines that ran no arm are left out here and stand in `attempts-that-ran-no-step.jsonl.txt`.


### built-on-a-rented-machine run-1, the build machine

- `image Ubuntu 24.04.4 LTS`
- `kernel 6.8.0-136-generic`
- `vcpus 8`
- `/proc/meminfo:MemTotal:       15988552 kB`
- `memory 15988552 kB`
- `openzfs none`

### built-on-a-rented-machine run-1, the test machine

- `image Ubuntu 24.04.4 LTS`
- `kernel 6.8.0-136-generic`
- `vcpus 2`
- `/proc/meminfo:MemTotal:        7937936 kB`
- `memory 7937936 kB`
- `openzfs none`
- OpenZFS:
  `2.4.4-1`

### control-inside-standing run-1

- `image Ubuntu 24.04.4 LTS`
- `kernel 6.8.0-136-generic`
- `vcpus 2`
- `/proc/meminfo:MemTotal:        7937928 kB`
- `memory 7937928 kB`
- `openzfs none`
- OpenZFS:
  `2.4.4-1`

### built-on-a-rented-machine run-2, the build machine

- `image Ubuntu 24.04.4 LTS`
- `kernel 6.8.0-136-generic`
- `vcpus 8`
- `/proc/meminfo:MemTotal:       15988556 kB`
- `memory 15988556 kB`
- `openzfs none`

### built-on-a-rented-machine run-2, the test machine

- `image Ubuntu 24.04.4 LTS`
- `kernel 6.8.0-136-generic`
- `vcpus 2`
- `/proc/meminfo:MemTotal:        7937936 kB`
- `memory 7937936 kB`
- `openzfs none`
- OpenZFS:
  `2.4.4-1`

### control-inside-standing run-2

- `image Ubuntu 24.04.4 LTS`
- `kernel 6.8.0-136-generic`
- `vcpus 2`
- `/proc/meminfo:MemTotal:        7937936 kB`
- `memory 7937936 kB`
- `openzfs none`
- OpenZFS:
  `2.4.4-1`

### built-and-run-on-one-machine run-1

- `image Ubuntu 24.04.4 LTS`
- `kernel 6.8.0-136-generic`
- `vcpus 8`
- `/proc/meminfo:MemTotal:       15988548 kB`
- `memory 15988548 kB`
- `openzfs none`
- OpenZFS:
  `2.4.4-1`

## Each command as it was run

so that a reader can repeat an arm without this round's own scripts.
Each `mvm` word was run with `mise exec --` in the worktree,
which is where the five OVHcloud names the encrypted file holds come from,
and each driver's step was run through its own task.

The build machine,
a `c3-16-flex` kept in the first region the create tries:

```sh
# the round's own worktree: one machine of the largest flexible size the first region's quota held
mise exec -- mvm --backend ovh create yz-b1 --server-type c3-16-flex --image 'Ubuntu 24.04' --location <a region>
mise exec -- mvm --backend ovh exec yz-b1 -- 'sudo --non-interactive -- timeout 1140 sh -ec <script>'
mise exec -- mvm --backend ovh push yz-b1 ./subject.tar.gz /mnt/shared/subject.tar.gz
mise exec -- mvm --backend ovh pull yz-b1 /mnt/shared/artifacts.tar.gz ./artifacts.tar.gz
mise exec -- mvm --backend ovh destroy yz-b1
```

The test and control machines,
the size every guest round names,
kept out of the first region:

```sh
# the round's own worktree: the standing size, in the other eight regions in the order `update` printed them
MVM_OVH_REGIONS=<a region>,<a region>,<a region>,<a region>,<a region>,<a region>,<a region>,<a region> \
  mise exec -- mvm --backend ovh create yz-t1 --server-type b3-8-flex --image 'Ubuntu 24.04' \
  --location <a region>,<a region>,<a region>,<a region>,<a region>,<a region>,<a region>,<a region>
```

The driver's own steps,
through its own task,
with the backend and the size in front:

```sh
# the round's own worktree: the lock driver's recipe step, its pool and its arm
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run //package/git-policy/cli:e2e:managed-git-lock -- \
  prepare --name yz-t1 --log-dir <the round's log folder>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run //package/git-policy/cli:e2e:managed-git-lock -- \
  pool --name yz-t1 --log-dir <the round's log folder>
```

The wide build the build machine ran,
as a detached script so a twenty-minute command cannot lose its result,
at `/opt/git-policy-cli-lock`,
with the pinned Rust 1.100.0 the ZFS recipe installs:

```sh
# inside the build machine, as root, from the crate's own path
cd /opt/git-policy-cli-lock/package/git-policy/cli
cargo build --release --tests --bins --locked --features test-only-switches --jobs 1
cargo build --locked --tests --jobs 1
```

The lock driver's own build,
inside the control machine and inside the one-machine arm,
word for word as its `run` step performs it:

```sh
# inside the machine, as root, from the crate's own path
cargo build --release --test native_binary --locked --features test-only-switches --jobs 1
```

The arm,
started on the test machine from the pushed test binary,
with the driver's own four variables and its own test name as libtest's filter:

```sh
# inside the test machine, as root
export CLI_GIT_ZFS_LOCK_GUEST=mvm-yz-t1
export CLI_GIT_ZFS_SWEEP_POOL=git-policy-cli-store
export CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin
export CLI_GIT_ZFS_SWEEP_CHECKOUT=/root/lock-checkout
/opt/git-policy-cli-lock/package/git-policy/cli/target/release/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash> \
  --nocapture zfs_managed_lock_guest
```

The control's arm is the driver's own `cargo nextest run` with its own filterset,
which is what its `run` step does:

```sh
# inside the machine, as root
cargo nextest run --release --locked --features test-only-switches --test native_binary \
  --no-capture --status-level all --filterset "test(zfs_managed_lock_guest)"
```

Every arm log was pulled back and checked for the driver's fifteen `LOCK` marker lines
and for no line starting with `SKIP`,
which is the check `e2e/managed-git-lock-guest.ts` makes.

## What the figures are, and how to read them

`steps.tsv` holds one line a step,
and `summary.tsv` one line an arm and run.
Their columns are the brief's.
A step the guest timed itself,
which is a build,
has two lines:
one from this host's clock around the command that started it,
and one from the stamps the guest printed at the build's own start and end.

`billed-seconds` is the arm's machines' windows,
each from its create being issued to its destroy returning,
summed.
`wall-seconds` is the arm's own clock,
from its first step's start to its last step's end before the destroy.
`build-seconds` is the guest's own figure for the build,
and `build-peak-kib` the highest `AnonPages` the guest's own sampler read while that step ran.
The two ratios set each line beside the control run nearest it in time.

This host was under other rounds' load for the whole night,
and the steps that are this host's own work moved with it:
the source snapshot's packing took 2.6 s in the control's run and 78.8 s in the arm's,
and one `mvm` call took about 5 s at its best and about 20 s at its worst.
So a wall figure here is an upper bound of a quiet host's,
and no difference smaller than the spread of the repeated runs is called a difference.

### The build machine's least preparation, by part

The machine was a `c3-16-flex` of 8 vCPUs and 15,988,552 kB of memory,
the largest flexible size the first region's quota held when this round asked.
It was asked for the packages the crate's build itself needs,
`build-essential`,
`curl`,
`git`,
`libssl-dev`,
`libudev-dev` and `pkg-config`,
and for the Rust 1.100.0 that the ZFS recipe pins,
installed from the same `rustup-init` archive and the same sha256 the recipe names.
No OpenZFS was built there,
and the machine's own answer to `zfs version` was `none`.

- the packages:
  29.8 s in run 1 and 28.9 s in run 2,
  of which the guest's own clock says 23 and 22 s;
- the toolchain:
  12.8 s and 14.6 s;
- the two together:
  42.6 s and 43.6 s.

Against that,
the recipe's whole preparation on the size guest rounds name took 806.5 s in the first control,
631.9 s in the second,
and 2,304.2 s and 2,286.8 s on the two arm runs' test machines,
and 354.8 s on the 8-vCPU machine of the one-machine arm.
So the least preparation a build machine needs is about one minute of packages and toolchain,
and everything the recipe spends beyond that is OpenZFS and the guest's own `cargo-nextest` install,
neither of which a machine that only compiles asks for.

### The wide build

`cargo build --release --tests --bins --locked --features test-only-switches`,
then the debug `cargo build --locked --tests`,
both from `/opt/git-policy-cli-lock`,
at one job:

- 2010 s in run 1 and 2075 s in run 2,
  by the guest's own clock,
  which is 33.5 and 34.6 minutes and a spread of 65 s;
- a peak of 7,516,904 kB (7.17 GiB) and 7,482,952 kB (7.14 GiB) of `AnonPages`,
  a machine of 15.25 GiB whose `MemAvailable` was never the figure that stopped it;
- 12 executables,
  897,208,696 bytes of files,
  which is 6 executables and 130,564,120 bytes more than the narrowed set
  the proposal's part "One build for every driver" measured;
- one archive of 220,680,240 and 220,682,957 bytes to hand over.

**The job count the rule gives.**
The rule this brief names,
from the page's part "A larger size,
building inside at more jobs",
takes the one-job build's own peak,
keeps 2.0 GiB for the rest of the guest,
and caps the result by the virtual CPUs.
Here that is (15.25 - 2.0) / 7.17 = 1.85,
so one job,
capped by memory and not by the machine's 8 cores.
A machine that holds two jobs of this build by the same rule needs 16.3 GiB,
which is a 32 GiB size,
and no region of this project can hold one today:
the first allows 44000 MB and each of the other eight 25000 MB.
So on this project the wide build runs at one job on the largest machine a region can give,
and its minutes are the ones above.

The second build in run 1 is not a second reading of the job count.
The rule's peak was read as zero because this round's sampler wrote its lines with the step's name first,
and the parser read that word as a stamp,
so the run asked a second build at eight jobs,
and that build found its target folder fresh:
`Finished dev profile ... in 0.16s`,
60.7 s of a step that compiled nothing.
It stands in `steps.tsv` as `build-with-nothing-to-do`,
named for what it is,
and run 2 built at the derived one job.

### The arm and the control

The lock driver's arm passed in all five runs,
with its fifteen `LOCK` marker lines and no line starting with `SKIP`,
and `test result: ok. 1 passed; 0 failed; ... ; 1397 filtered out` in each:

- `built-on-a-rented-machine` run 1:
  6.8 s on the test machine,
  0.50 s by the test binary's own summary;
- `built-on-a-rented-machine` run 2:
  8.4 s,
  0.50 s;
- the two controls:
  7.1 s and 6.8 s,
  0.58 s and 0.46 s;
- the one-machine arm:
  7.9 s,
  0.61 s.

The windows are in `summary.tsv`,
one line a run,
and are these:

- the arm's two runs billed 5,137.9 s and 5,039.1 s over their two machines,
  which is 2.230 and 2.187 times the control run nearest each in time;
- the controls billed 2,303.7 s and 1,684.1 s,
  which is a spread of 619.6 s (10.3 minutes) between two runs of one route;
- the arm's own clock was 2,647.4 s and 2,508.8 s,
  against the controls' 2,281.5 s and 1,671.8 s.

The arm's window is two machines alive together and the control's is one,
so the billed ratio of about 2.2 is the price of the second machine,
and the wall ratio of about 1.1 is what a round's own clock pays.
The controls' own 10.3 minutes of spread is larger than the arm's two runs differ (1.7 minutes),
so no difference smaller than that is called one.

### The hand-over

Both ways the means allow were timed,
and only one of them moves a file:

- the build machine to this host,
  by `mvm pull`,
  220,680,240 bytes in 12.251 s in run 1
  and 220,682,957 bytes in 10.103 s in run 2,
  which is 18.0 and 21.8 MB/s;
- this host to the test machine,
  by `mvm push`,
  in 36.720 s and 35.759 s,
  which is 6.0 and 6.2 MB/s;
- the build machine to the test machine directly:
  not possible with what `mvm` sets up.
  The build machine answered `ls --almost-all /home/ubuntu/.ssh /root/.ssh` with `authorized_keys` alone,
  so it holds the public half of the key and not the private one,
  and the private key is `id_ed25519` in `mvm`'s own data folder on this host
  (`package/mvm/cli/src/backend/ovh/ssh-key.ts`,
  `privateKeyPath`).
  The ssh attempt that would have tested it answered a provider read error both times it was made
  (`hand-over-direct-probe` in `steps.tsv`),
  and no file was moved between two rented machines.

So the artifacts pass through this host,
220.7 MB each way for one driver's build of the wide set,
and a round that checks out no other route pays that twice per test machine.

### One machine that builds and runs

Yes,
once:
the `c3-16-flex` machine of `built-and-run-on-one-machine` run 1 was given the recipe's whole preparation,
354.8 s,
then built the lock driver's own target with the driver's own words at one job,
998 s,
ran the arm,
and destroyed itself.
Its window was 1,924.956 s (32.1 minutes),
388.653 s of which was waiting for the first region's room,
and its billed ratio to the control nearest it in time is 1.143.
Its build peaked at 4,335,444 kB (4.13 GiB),
where the same build on a 2-vCPU machine peaked at 2,637,664 and 2,647,032 kB.

### What it would be for eighteen drivers (computed)

Computed from the two runs' parts above and from no arm that ran:
one build machine and eighteen test machines started together.

- The build machine's artifacts are ready 2,244.4 s after its create is issued,
  which is its create of 71.2 s,
  its least preparation of 43.1 s,
  its source unpack of 7.8 s,
  and the wide build's own step of 2,122.3 s,
  which is the build and the packing.
- A test machine is ready at create 80.4 s + source push 12.9 s + the recipe's preparation,
  which is 719.2 s by the two controls' readings and 2,295.5 s by the two arm runs',
  so it is ready at 812.5 s or at 2,388.8 s.
- Every test machine then waits for the artifacts if they are not ready,
  and for its own artifacts push,
  one at a time through this host at 36.2 s each,
  then unpacks (14.5 s),
  makes its pool (12.2 s) and runs the arm (7.6 s).
- With the controls' preparation,
  the last driver's arms end at 2,244.4 + 18 x 36.2 + 34.3 = 2,930.3 s if the pushes are one after another,
  or 2,244.4 + 36.2 + 34.3 = 2,314.9 s if eighteen pushes go at once.
- With the arm runs' preparation,
  the machines are the ones that arrive last,
  and the last arms end at 2,388.8 + 651.6 + 34.3 = 3,074.7 s,
  or 2,459.3 s with the pushes at once.

So the computed span from the first create to the last driver's arms is 2,314.9 to 3,074.7 s,
which is 38.6 to 51.2 minutes.

What waits for what:
every test machine waits for its own preparation first,
then for the build machine's artifacts,
then for its own push,
and no machine waits for a place,
because the quota holds nineteen machines at once:
one of 16,000 MB and eighteen of 8,000 MB are 160,000 MB of the 244,000 MB the nine regions allow,
and 44 of their 88 cores,
while five `b3-8-flex` machines fill the first region's 44,000 MB on their own.

Computed the other way for the same eighteen drivers:
eighteen control rounds at the project's 29 `b3-8-flex` places all start at once and each ends at its own window's end,
1,671.8 to 2,281.5 s,
which is 27.9 to 38.0 minutes,
and no hand-over stands in any of them.
In the first region alone,
where five `b3-8-flex` machines fit,
the same eighteen rounds take four batches,
111.5 to 152.1 minutes.

### What this route stores, and what it gives up

Stores,
and none of it in the repository:
one archive a commit in a round's own log folder,
220.7 MB measured,
and a machine of 16,000 MB alive for the length of a build.
No helper,
no driver change and no package source reaches a commit from this round.

Gives up:
each driver's narrowed target,
which is two executables and a 20,544,814-byte archive for the lock driver
against twelve executables and 220,680,240 bytes for the wide set,
10.7 times the push into every test machine;
the per-driver memory bound the drivers' own `--jobs 1` rests on,
since the wide build peaks at 7.17 GiB and a 16,000 MB machine holds one job of it;
the isolation of eighteen arms from one build,
so a wide build that fails stops every arm that waits for it;
and,
on tonight's figures,
the minutes:
per driver the route's test machine pays the same preparation and a 36 s push of a 220.7 MB archive,
while the wide build is 2,043 s against the control's own 814 to 1,072 s for the one target its arm starts.

## The steps this round invented

`steps.tsv`'s `step` column is the brief's list,
with these of this round's own,
each named for what it holds:

- `source-pack`:
  taking the snapshot and packing it into the archive both machines receive;
- `source-unpack`:
  unpacking that archive at the crate's path in a machine;
- `guest-facts`:
  the four facts a machine answers about itself before its work is trusted;
- `prepare-apt`:
  the packages a machine that only compiles asked for;
- `prepare-toolchain`:
  the pinned Rust installer and its release;
- `build-launch`:
  pushing a detached build's two files and starting its launcher;
- `wipe-the-target-folder`:
  removing a build's target folder before a second build;
- `build-with-nothing-to-do`:
  a second build that found its target folder fresh,
  kept because it is what one run measured and named for what it is;
- `hand-over-direct-probe`:
  asking whether the build machine can reach the test machine with what `mvm` sets up;
- `smoke-push-pull`,
  `smoke-detached-script`,
  `smoke-finished`:
  the cheap machine's own checks of this round's helpers;
- `pool`:
  the driver's own `pool` step,
  which makes the file-backed pool its arm clones on,
  run through the driver's own task and timed because the arm cannot start without it.

## What was not measured, and why

- The direct hand-over from the build machine to the test machine.
  No machine `mvm` makes holds a private key:
  the build machine answered `ls --almost-all /home/ubuntu/.ssh /root/.ssh` with `authorized_keys` alone,
  and `mvm` keeps its one private key in its own data folder on this host
  (`package/mvm/cli/src/backend/ovh/ssh-key.ts`,
  `privateKeyPath`),
  which is the key every `mvm push` and `mvm pull` uses.
  So the only hand-over the means allow is build machine to this host to test machine,
  which is what was timed,
  and no file was moved between two rented machines.
- The wide build at more than one job.
  The rule the page's part "A larger size,
  building inside at more jobs" states takes the one-job build's own peak,
  keeps a reserve for the rest of the guest,
  and caps the result by the virtual CPUs.
  On the largest size this project's quota could give this round,
  8 vCPUs and 15,988,552 kB of memory,
  the one-job wide build peaked at 7,516,904 kB (7.17 GiB),
  so the rule gives one job and the machine's memory is what reached its limit,
  not its cores.
  A machine that would hold two jobs needs at least 16.3 GiB by the same rule,
  which is a 32 GiB size,
  and no region of this project can hold one:
  the first holds 44000 MB and the others 25000 MB.
- What the wide target set's materialised tree weighs.
  A metadata-only build was meant to answer it without compiling anything:
  a tree of stub crates with the real target names,
  kinds and profiles,
  asked of cargo in a way that names every executable it would make.
  It was attempted three times on cheap machines and failed each time,
  and the failures are kept as `attempts-that-ran-no-step.jsonl.txt` and the machines' own logs filter for `metadata`
  in `shape-of-the-hand-over-run-2--guest-build-metadata-stub.log.txt`.
  So what the build made is stated as the executables' own bytes and the archive that carried them,
  both measured,
  and not as a tree.
- The eighteen-driver arm.
  One build machine and eighteen test machines were never started together;
  the figure for them is computed from this round's own parts and marked as computed.
- Any driver but the lock driver.
  Seventeen other drivers build in their guests today,
  and this round measured none of them.
- A push of the artifacts to more than one test machine,
  so what eighteen pushes at once do to this host's uplink is computed from one push's rate.
- The spread of a control's own window beyond two runs.
- Whether the test machine's preparation is faster in one region than another:
  it took 806.5 s on the control's machine and 2,304.2 and 2,286.8 s on the two arm runs' test machines,
  which were in three different regions,
  and this round did not separate the region from the second machine being alive.

## The masks

Every file here is a copy of a log this round's commands wrote,
with the round's own scratch folder written as `<round folder>`,
the worktree's path as `<worktree>`,
every address outside the private and documentation ranges as `<address>`,
every UUID and every string of 32 hexadecimal digits as `<identifier>`,
any digest announced as `SHA256:` as `SHA256:<masked>`,
any SSH key material as `ssh-<masked>`,
any host name with `.ovh` in it as `<host>`,
any `ephemeral-` name as `ephemeral-<masked>`,
and every region a machine of this round stood in as `<a region>`.
No machine label was masked,
and every machine named here was destroyed before this file was written.

Every file here is named for the arm and run it belongs to and the log it holds,
as `<arm>-<run>--<log>.txt`,
so `built-on-a-rented-machine-run-1--<log>.txt` holds run 1 of that arm's logs.
A two-machine arm keeps each machine's logs in its own folder,
and that folder's name is the two words that follow the run in the file name where it is not obvious:
`built-on-a-rented-machine-run-1--guest-create-build-machine-1.log.txt`
is the first create attempt of the build machine.

What each name holds:

- `guest-create-<machine>-<n>.log.txt`:
  the create's own lines for its n-th attempt,
  with the size it made,
  the hour it costs and the region it stood in,
  which is written `<a region>`;
- `counting-before.log.txt`,
  `counting-after.log.txt`:
  the count of the machines the project listed,
  and of them this round's,
  with no name and no region kept;
- `guest-facts.log.txt`,
  `guest-kernel-release.log.txt`,
  `guest-openzfs-version.log.txt`:
  what the machine answered about itself,
  before its work was trusted and after its preparation;
- `guest-prepare.log.txt`,
  `guest-build.log.txt`,
  `guest-toolchain.log.txt`:
  the ZFS recipe's preparation of a machine,
  its packages,
  its OpenZFS 2.4.4 build and its Rust and `cargo-nextest` install;
- `guest-prepare-apt.log.txt`,
  `guest-prepare-toolchain.log.txt`:
  the same two parts for a machine that only compiles,
  which is the least preparation this round measured;
- `guest-shared-folder.log.txt`,
  `guest-push-<file>.log.txt`,
  `guest-pull-<file>.log.txt`:
  the folder pushed files land in,
  and `mvm`'s own push and pull of each file,
  whose `mvm` line carries the second it took;
- `guest-unpack.log.txt`,
  `guest-unpack-again.log.txt`:
  unpacking the source archive and the artifacts archive at the crate's path,
  and what the folder held afterwards;
- `wide-build-one-job.log.txt`,
  `wide-build-<n>-jobs.log.txt`,
  `lock-build.log.txt`:
  the build's own output,
  its two stamps,
  `cargo`'s tail,
  each executable's bytes,
  the archive's bytes and the guest's `free` and `df`;
- `<build>.step.sh.txt`,
  `<build>.launch.sh.txt`:
  the two files a detached guest script runs from;
- `guest-peek-<build>.log.txt`,
  `guest-launch-<build>.log.txt`,
  `guest-pull-<build>.log.txt`:
  the looks at its log,
  its launcher's answer,
  and the log pulled back;
- `guest-meminfo.log.txt`:
  the machine's own samples,
  one line every five seconds,
  each carrying the step that ran,
  the stamp and the `/proc/meminfo` fields the peaks are read from;
- `guest-pull-meminfo-*.log.txt`:
  the sampler's file pulled at the points a peak is read;
- `guest-lock-arm.log.txt`,
  `guest-pull-arm.log.txt`,
  `lock-arm.log.txt`:
  the arm as the machine ran it and as this host pulled it back,
  which is what the fifteen `LOCK` markers are read from;
- `driver-prepare.log.txt`,
  `driver-prepare-test-machine.log.txt`,
  `driver-pool.log.txt`:
  the driver's own task output
  for its recipe step and its pool step;
- `guest-direct-reach.log.txt`,
  `guest-direct-key-material.log.txt`,
  `guest-own-address.log.txt`:
  the attempt to reach the test machine from the build machine,
  the keys the build machine holds,
  and the address the test machine answered for itself;
- `guest-destroy.log.txt`:
  `mvm destroy`'s own lines,
  which is where the billed window's end is read;
- `host-package.log.txt`,
  `host-artifacts-size.log.txt`,
  `host-arm-binary.log.txt`:
  this host's own packing of the snapshot,
  the archive's bytes on this host,
  and which executable the arm was started from;
- `steps-record.jsonl.txt`:
  every step as the round recorded it,
  from which `steps.tsv` is written;
- `attempts-that-ran-no-step.jsonl.txt`:
  the steps of every attempt that ended before an arm,
  which is what the machines that ran no arm cost;
- `smoke-of-this-rounds-own-helpers-*.txt` and `shape-of-the-hand-over-*.txt`:
  the two cheap machines' logs,
  which ran no arm of the driver.

`steps.tsv` and `summary.tsv` are written from those records and logs,
and each of their lines names the log it was read from.
