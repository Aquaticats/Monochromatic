# The mount-git-worktree driver's guest round: inside, outside, and inside on a bigger machine

Unapproved and non-final.
An agent wrote it and the owner declares it complete.
It reports one driver's round,
measured beside the same driver's other routes in the same hours,
and it recommends nothing:
a round that ranks every driver's figures runs after this one.

## What was measured, and against what

The driver is `package/git-policy/cli/e2e/mount-git-worktree-clone-datasets-guest.ts`,
run on branch `docs/git-policy-cli-guest-build-measurement-the-mount-git-worktree-clone-datasets-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size` at `a0c31869265f010c620bb4e33804e44109d1d5d0` (the worktree's `main`,
`2026-11-29T19:34:16-05:00`).
No source file of this round changed,
and no helper,
driver change or `mvm` change reaches a commit.
The scripts that ran the arms are this round's own experiment and stay in its scratch folder;
every command an arm ran is written out below,
so a reader repeats an arm without them.

The three arms,
each as the brief names it:

- `inside-standing`:
  the driver's own steps on `b3-8-flex`,
  the crate built inside the machine,
  which is today's route and this round's control;
- `outside-standing`:
  the same test binaries built in a container on this machine while a `b3-8-flex` machine is created and prepared,
  pushed in,
  and the driver's arms started from the pushed binary;
- `inside-b3-16-flex`:
  the driver's build words inside a `b3-16-flex` machine,
  at the job count that size gives this build,
  by the rule of the proposal's part "A larger size,
  building inside at more jobs".

Each arm ran twice,
in the order `inside-standing`,
`outside-standing`,
`inside-b3-16-flex`,
and then the three again,
with one machine of this round alive at a time.
The runs are numbered `1` and `2` in `steps.tsv` and `summary.tsv`.

## The driver as the file has it, beside the page's account of it

The proposal's list of the eighteen drivers states this one's row as "the mount-git-worktree driver:
builds `--release --tests`,
and its arm is `cargo nextest run` on the test binary" (`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`,
"How many builds,
and with what job count").
Read against the file as it stands,
three things differ:

- the build words are the line below,
  from `e2e/adoption-guest-arms/crate-build.ts`:
  `CARGO_BUILD_JOBS=1 cargo build --release --tests --locked --features test-only-switches`;
  so the row leaves out `--locked`,
  the `test-only-switches` feature and the job cap;
  the page's grouped list does name that whole line:
  "`build --release --tests --locked --features test-only-switches` with and without `--jobs 1`",
  and the cap here is an environment variable rather than a `--jobs` word,
  which the page's own count of thirteen capped builds allows ("by `--jobs 1`,
  `-j 1` or `CARGO_BUILD_JOBS=1`");
- the arm is five arms and not one:
  `zfs_adoption_guest` (four tests),
  `zfs_sweep_guest` (two),
  `zfs_holder_scan_guest` (one) and `zfs_unmount_guest` (four),
  each one `cargo nextest run` on the `native_binary` target,
  plus the store's dataset step and a Python publication-fsync probe,
  neither of which reads a compiled binary;
- the row names no crate path,
  and this driver's is `/opt/git-policy-cli-adoption` (`e2e/adoption-guest-arms/adoption-fixture.ts`),
  which is the path its binaries bake.

Nothing else in the driver's row disagrees with the file.

## The commands, as each arm ran them

### `inside-standing`

Each of the driver's steps is its own command,
timed on this host's clock:

```sh
# package/git-policy/cli, in the worktree, with the five OVHcloud names from the worktree's store
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex \
MVM_OVH_REGIONS="DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1" \
mise run //package/git-policy/cli:e2e:mount-git-worktree-clone-datasets -- \
  create --name yg-inside-1 --log-dir <the run's log folder>
mise run //package/git-policy/cli:e2e:mount-git-worktree-clone-datasets -- \
  prepare --name yg-inside-1 --log-dir <the run's log folder>
mise run //package/git-policy/cli:e2e:mount-git-worktree-clone-datasets -- \
  run --name yg-inside-1 --log-dir <the run's log folder>
mise run //package/git-policy/cli:e2e:mount-git-worktree-clone-datasets -- \
  destroy --name yg-inside-1 --log-dir <the run's log folder>
```

A reader who wants the same arm in one command runs the driver's `all` step instead,
which is those four steps in that order and destroys the machine even when one refuses:

```sh
mise run //package/git-policy/cli:e2e:mount-git-worktree-clone-datasets -- \
  all --name yg-inside-1 --log-dir <the run's log folder>
```

The sampler the brief asks for is this round's own and runs beside those steps:

```sh
# inside the guest, as root, started detached and stopped by a file in the shared folder
while [ ! -f /mnt/shared/stop-meminfo-samples ]; do
  printf "%s " "$(date --iso-8601=seconds)"
  awk '/^AnonPages:/{printf "AnonPages=%s ",$2} /^MemAvailable:/{printf "MemAvailable=%s ",$2} /^MemTotal:/{printf "MemTotal=%s ",$2} /^SwapFree:/{printf "SwapFree=%s ",$2} /^SwapTotal:/{printf "SwapTotal=%s ",$2}' /proc/meminfo
  printf "rustc=%s cargo=%s nextest=%s\n" \
    "$(ps -eo comm= | grep -c -x rustc || true)" \
    "$(ps -eo comm= | grep -c -x cargo || true)" \
    "$(ps -eo comm= | grep -c -x cargo-nextest || true)"
  sleep 5
done
```

### `outside-standing`

The route is four things,
and a reader repeats it in this order.
First the snapshot the container builds from,
which is the same repository-shaped tree the driver's own push makes:

```sh
# on this machine, in the worktree: the driver's own snapshot entries, from native-wrapper-snapshot.ts
tar --create --gzip --file <out>/subject.tar.gz --exclude=target --directory <snapshot> .
```

Then one `podman run`,
only while it holds one of the two slot files,
as the command of `flock --exclusive --nonblocking --conflict-exit-code 200 <slot file>`,
inside its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=10G`,
`CPUQuota=400%`,
`TasksMax=4096`,
`IOWeight=1` and `RuntimeMaxSec=3600`:

```sh
flock --exclusive --nonblocking --conflict-exit-code 200 <slot file> \
podman run --rm --name yg-container-build-1 \
  --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
  --volume <out>:/src:ro --volume <out>:/out:rw \
  localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 \
  sh /src/container-build.sh 4
```

What that script runs is the driver's own build words with `zigbuild` and the guest's glibc in place of `build`,
and the job count as its one parameter:

```sh
# inside the container, from the snapshot extracted at the driver's own crate path
mkdir --parents /opt/git-policy-cli-adoption
tar --extract --gzip --file /src/subject.tar.gz --directory /opt/git-policy-cli-adoption
cd /opt/git-policy-cli-adoption/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
cargo zigbuild --release --tests --locked --features test-only-switches \
  --jobs 4 --target x86_64-unknown-linux-gnu.2.39 \
  --message-format json > /out/cargo-messages.json 2> /out/cargo-build.err
jq --raw-output 'select(.executable != null) | .executable' /out/cargo-messages.json > /out/executables.txt
tar --create --gzip --file /out/artifacts.tar.gz --directory /opt/git-policy-cli-adoption \
  $(sed 's|^/opt/git-policy-cli-adoption/||' /out/executables.txt)
```

The slot is held by that same `flock`'s own process,
which first says it holds it by writing a marker file and then waits for the round's go file:
this round issued the machine's `create` between the two,
so a wait for a slot is this round's wall time and never a rented machine's bill.
The marker file carries its own text,
`held`,
because a `set -eu` shell with no command in the marker's place writes nothing.

Then the machine's own steps,
with the source pushed for the tests that read files:

```sh
mise run //package/git-policy/cli:e2e:mount-git-worktree-clone-datasets -- \
  create --name yg-outside-1 --log-dir <the run's log folder>
mise run //package/git-policy/cli:e2e:mount-git-worktree-clone-datasets -- \
  prepare --name yg-outside-1 --log-dir <the run's log folder>
mvm --backend ovh push yg-outside-1 <the driver's source tarball> /mnt/shared/subject.tar.gz
mvm --backend ovh push yg-outside-1 <out>/artifacts.tar.gz /mnt/shared/artifacts.tar.gz
mvm --backend ovh push yg-outside-1 <out>/executables.txt /mnt/shared/executables.txt
mvm --backend ovh exec yg-outside-1 -- sudo --non-interactive -- timeout 600 sh /mnt/shared/unpack.sh
```

where `unpack.sh` is

```sh
set -eu
mkdir --parents /opt/git-policy-cli-adoption
tar --extract --gzip --file /mnt/shared/artifacts.tar.gz --directory /opt/git-policy-cli-adoption
mkdir --parents /opt/git-policy-cli-adoption/package/git-policy/cli/target/x86_64-unknown-linux-gnu/tmp
```

and each arm is the driver's own script,
with its `cargo nextest run` line replaced by the pushed binary started directly
(see "What the driver's arms start" below),
for example

```sh
set -eu
cd /opt/git-policy-cli-adoption/package/git-policy/cli
export CLI_GIT_ZFS_ADOPTION_GUEST=mvm-yg-outside-1
if /opt/git-policy-cli-adoption/package/git-policy/cli/target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash> \
     --nocapture --test-threads=1 zfs_adoption_guest > /root/adoption-arm.log 2>&1; then status=0; else status=$?; fi
cp /root/adoption-arm.log /mnt/shared/adoption-arm.log
```

The driver's own steps for the store's dataset and for the publication-fsync probe run as they are,
because they read no compiled binary.

### `inside-b3-16-flex`

The create,
the prepare,
the destruction and the arms are the driver's own,
with `MVM_OVH_FLAVOR=b3-16-flex`.
The build is the driver's own words with the job count this size gives them,
started by a script of this round and with nothing else changed:

```sh
# inside the guest, as root, from the pushed source
set -eu
cp /mnt/shared/subject.tar.gz /root/subject.tar.gz
rm --recursive --force /opt/git-policy-cli-adoption
mkdir --parents /opt/git-policy-cli-adoption
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/git-policy-cli-adoption
cd /opt/git-policy-cli-adoption/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
if ! swapon --show | grep --quiet /swapfile; then
  fallocate --length 6G /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile
fi
cargo build --release --tests --locked --features test-only-switches --jobs 1 \
  > /root/adoption-build.log 2>&1
```

The job count is the page's rule and not a choice:
the one-job build's own `AnonPages` peak on `b3-8-flex`,
7,300,068 KiB (6.96 GiB),
a reserve of 2,097,152 KiB for the rest of the guest,
and the machine's 15,989,964 KiB of `MemTotal` hold one job,
which its 4 virtual CPUs do not raise.
Both runs derived the same count from the same rule,
and the second run's own peak,
7,405,320 KiB,
leaves it unchanged.
That is what the owner's correction says was never tried,
and for this driver the bigger size buys a faster preparation and a wider reserve of memory,
and it buys no more compile jobs:
one job of this crate's test build nearly fills the small machine.

## The guests

Every machine below was made by this round,
named `yg-`,
and destroyed by its name.
No file here says which region a machine stood in.

`inside-standing` run 1,
`yg-inside-1`,
`b3-8-flex` (2 vCPUs,
8000 MiB,
50 GB of disk):

- the image's release:
  `Ubuntu 24.04.4 LTS`;
- its kernel:
  `6.8.0-136-generic`;
- OpenZFS:
  `zfs 2.4.4-1` and `spl 2.4.4-1`,
  the modules the recipe built,
  from the preparation's own line in `inside-standing-run-1-guest-prepare.log.txt`;
- `MemTotal` 7,937,936 kB and the `AMD EPYC-Milan Processor`;
- the size as the create's own line printed it,
  in `inside-standing-run-1-mvm-create.log.txt`.

`inside-standing` run 2,
`yg-inside-2`,
the same size and the same four facts,
from `inside-standing-run-2-guest-facts.log.txt` and that run's preparation log.

`outside-standing` run 1,
`yg-outside-1`,
`b3-8-flex`,
the same release,
kernel,
OpenZFS version,
`MemTotal` and processor,
from `outside-standing-run-1-guest-facts.log.txt` and that run's preparation log.

`inside-b3-16-flex` run 1,
`yg-big-1`,
`b3-16-flex` (4 vCPUs,
16000 MiB,
50 GB of disk),
the same release,
kernel and OpenZFS version,
`MemTotal` 15,989,964 kB and 4 virtual CPUs,
from `inside-b3-16-flex-run-1-guest-facts.log.txt` and that run's preparation log.

## How to read `steps.tsv`

One line a step,
with this host's clock at its two ends and their difference,
sorted by `start`.
`read-from` is `host-clock` for a step this round timed around one exclusive piece of work,
and `guest-log` for a window the guest's own sampler gave:
a window of samples with a compiling `rustc` is the build's,
and one with a `cargo-nextest` is the arms'.
A `cargo` alone is no mark,
because every `cargo nextest run` of an arm starts one.
The step names the brief does not list,
and what each is:

- `list-before-create` and `list-before-create-read`:
  the project's listing before a create,
  counted and never printed with its names;
- `facts`:
  the machine's answer about its release,
  kernel,
  vCPUs,
  `MemTotal` and processor,
  before its preparation was trusted;
- `run-step`:
  the driver's own `run` step,
  which pushes the source,
  builds the crate inside and performs every arm,
  in one command;
- `sampler-start` and `sampler-pull`:
  the sampler's start and its stop-and-pull;
- `container-snapshot`:
  this machine's snapshot of the build context,
  which no container build pays for;
- `host-load`:
  this machine's load average and free memory at the second the container build was released;
- `store-dataset`,
  `arm-store-fsync`,
  `arm-adoption`,
  `arm-sweep`,
  `arm-holder-scan`,
  `arm-unmount`:
  the pool and the five arms,
  each timed on its own;
- `unpack`:
  the pushed artifacts unpacked at the driver's crate path;
- `pull`:
  the part of the container build that outlasts the create,
  the preparation and the source push,
  which is the wait the outside route charges the machine;
- `destroy`:
  the driver's destroy step,
  and,
  where a run's destroy step refused at the provider,
  the second `destroy` line,
  which is the destruction that run then did by name.

## The runs, and what each arm cost

The table is `summary.tsv`;
this section says what it means.
`billed-seconds` runs from a create being issued to its destroy returning.
`wall-seconds` runs from the first thing the arm waited for to its last result,
so for the outside arm it holds the wait for a slot.
Both ratios are against the control run made nearest to it in time,
which is one of the two `inside-standing` runs;
a control's own lines say `1`.

The figures of each run are in `steps.tsv`,
and the runs of this round are these.
`inside-standing` run 1,
`2026-11-29T20:51:17-05:00` to `2026-11-29T21:48:42-05:00`:

- the crate build inside the machine took 1551 s by the guest's own sampler,
  and `cargo` read `Finished release profile [optimized] target(s) in 26m 02s`;
  its `AnonPages` peak was 7,300,068 KiB (6.96 GiB),
  its `MemAvailable` fell to 167,116 KiB (163 MiB),
  and it wrote 188,152 KiB of the 6 GiB swap file the driver's build step makes;
- the arms took 706 s inside the driver's `run` step;
- the destruction cost two steps:
  the driver's own `destroy` refused with
  `mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error`,
  and the round then destroyed the machine by its name in 37.8 s,
  which is the `destroy` line in the table;
- the billing window was 3,445.3 s (57.4 minutes).

`outside-standing` run 1,
`2026-11-30T00:55:33-05:00` to `2026-11-30T01:36:22-05:00`:

- the wait for a slot was 641.4 s (10.7 minutes),
  59 attempts at the two files;
- the machine's create,
  facts and preparation ran while the container built;
  the preparation took 785.4 s and the source push 12.5 s;
- the container build took 825.0 s from its release to its container's end,
  of which `cargo` read `Finished release profile [optimized] target(s) in 6m 09s`,
  and the rest is the image's own start,
  the snapshot's extraction,
  the seven minutes it spent fetching the crate's dependencies from crates.io before it compiled,
  and the packing of the artifacts tarball;
- the machine waited 0 s for it after its source push;
- the artifacts push took 16.9 s and the unpack 14.2 s,
  for a 57,339,876-byte tarball of five executables;
- the arms took 833.0 s in all:
  the pool 6.2 s,
  the fsync probe 66.8 s,
  the adoption 45.6 s,
  the sweep 412.3 s,
  the holder scan 253.1 s and the unmount 55.1 s;
- the billing window was 1,803.7 s (30.1 minutes).

`inside-b3-16-flex` run 1,
`2026-11-29T23:18:42-05:00` to `2026-11-30T00:08:54-05:00`:

- the preparation took 381.1 s,
  against 643.2 s on the small machine;
- the build at one job took 1,581.9 s by this host's clock (`cargo` read 25m 30s),
  against 1,551 s on the small machine,
  which is the same build and no faster;
  its `AnonPages` peak was 7,405,320 KiB (7.06 GiB),
  its `MemAvailable` never fell below 8,031,188 KiB,
  and it wrote no swap;
- the arms took 817.9 s;
- the billing window was 3,011.9 s (50.2 minutes).

The ratios the table sets are these,
each against the control nearest it in time:

- `outside-standing` run 1 against `inside-standing` run 1:
  0.524 of its billing window and 0.711 of its wall time;
- `inside-b3-16-flex` run 1 against `inside-standing` run 1:
  0.874 of its billing window and 0.874 of its wall time.

Two things make those ratios less than the whole story,
and both are in the numbers:

- the outside route's arms took 833 s against the inside route's 706 s,
  on a machine of the same size and with the same tests;
  nothing here separates nextest's one process per test from libtest's one process for all of them,
  and this round did not run the same binary under both.
  A round that ranks the routes should treat that 127 s as part of the outside route's own cost,
  which it is,
  and as unexplained in part;
- the outside route's wall time,
  2,448 s,
  is 0.711 of the control's because it is 826 s of container build plus 641 s of waiting for a slot,
  and the slot's wait is what twenty-two rounds asking one machine cost this one.

## What the driver's arms start, and whether a binary built outside can start that way

Every arm of this driver starts `cargo nextest run` on the `native_binary` test target,
with its own filterset:

- `cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --no-fail-fast --status-level all --filterset "test(zfs_adoption_guest)"` (`e2e/adoption-guest-arms/adoption-arm.ts`);
- the same words with `test(zfs_sweep_guest)` (`sweep-arm.ts`) and with `test(zfs_unmount_guest)` (`unmount-arm.ts`);
- the same words without `--no-fail-fast`,
  and with `test(zfs_holder_scan_guest)`
  (`e2e/adoption-guest-arms/holder-scan-arm-script-fixture.ts`).

A binary built outside starts in the guest,
at the path the container reported and the guest unpacked,
with the driver's own variables and the module's name as libtest's filter:
`<the pushed binary> --nocapture --test-threads=1 zfs_adoption_guest`.
That is what the outside arm ran,
and every one of the 66 marker lines the driver's own scripts grep for was in the pulled logs,
with no `SKIPPED` line:
9 in `adoption-arm.log`,
2 in `store-fsync.log`,
28 in `sweep-arm.log`,
15 in `holder-scan-arm.log` and 12 in `unmount-arm.log`.

What the driver as it stands cannot do with a binary built outside is its own arm line:
`cargo nextest run ... --test native_binary ...` asks cargo to build that target,
so a guest with no toolchain and no `target` folder refuses it,
and a guest that has both would compile the target again instead of using the pushed binary.
The route therefore needs either the arm's start changed to the pushed binary,
which gives up nextest's one process per test,
its filterset language and its status lines,
or `cargo nextest run --archive-file`,
which refuses every one of the driver's cargo words (`--release`,
`--locked`,
`--features`,
`--test`) and needs a nextest archive built by the same toolchain.

## The container build outside, and its bound

- the image:
  `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`
  stood in this account's store when this round first looked,
  so this round built no image and says so;
  it started from `docker.io/cachyos/cachyos-v4:latest`,
  on the route the proposal's part "The CachyOS build this revision made" describes,
  with `zig 0.17.1`,
  `cargo-zigbuild 0.24.1`,
  `rustc 1.100.0` and the image's own glibc 2.44,
  and its binaries need `GLIBC_2.39`,
  which the machine's Ubuntu 24.04 has;
- the container's own `memory.peak` for run 1 was 10,711,375,872 bytes (9.98 GiB) of its 10 GiB bound,
  read 185 times while the build ran,
  so this build ended 0.02 GiB below its bound and was not killed;
- the two artifacts that matter name the guest's crate path 27 and 99 times
  (`strings` on the files this round's artifacts tarball holds),
  and this machine's checkout once in the test binary and not at all in the wrapper,
  which is the fixture string the proposal records for the same crate;
  the wrapper and the test binary each need `GLIBC_2.39`,
  read in the guest from the pushed files (`outside-standing-run-1-artifact-floors-in-the-guest.txt`);
- this machine's load average was 6.10,
  8.29 and 10.76 when the build was released,
  with 21,960 MiB available and 35,715 MiB of swap in use (`host-load-at-container-build-run-1.txt`);
  those are context beside the peak and never a cause.

## What each route stores for good, and gives up

### `inside-standing`

As the driver stands today,
every day:

- stores nothing:
  no image,
  no script,
  no size named in a command,
  no path changed in the driver;
- gives up the crate build's minutes inside the machine,
  which the machine bills for,
  and takes nothing on this machine.

### `outside-standing`

For the same round every day it would have to keep:

- an image:
  `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` in this account's `podman` store,
  rebuilt when it is missing,
  on the base `doc/decision/container-base-distro.md` names;
- a helper that takes a slot,
  makes the snapshot,
  runs the container build,
  pushes the artifacts and unpacks them,
  in place of the driver's `cargo build` step;
- every driver's arm start changed,
  because `cargo nextest run` cannot start a pushed binary;
- the guest's target folder holding what the container built,
  at the paths the binaries bake,
  which the driver's crate path makes the same in both places;
- the two slot files and their discipline,
  which is one round's promise to twenty others and not something a driver can hold;
- a slot before the create,
  or the wait for a slot is billed.

It gives up:

- a guest that compiles,
  so anything an arm makes or changes mid-run cannot be compiled there;
- nextest's one process per test,
  its filterset language,
  its status lines and its slow-timeout,
  because the arms start libtest directly;
- every driver's narrowed cargo words,
  if the arms move to an archive;
- this machine's 4 processors and up to 10 GiB of memory for the length of the build;
- the round's place in the queue of rounds that ask for a slot,
  which in this round was 641 s before a build could start;
- 2.2 times the arms' own time,
  if the 127 s this driver's arms took longer from a pushed binary is the route's and not the hour's.

### `inside-b3-16-flex`

For the same round every day it would have to keep:

- the size named in the command,
  `MVM_OVH_FLAVOR=b3-16-flex`,
  which doubles the machine's cores,
  memory and price (0.179685 CAD an hour against 0.097985);
- a script,
  or a driver change,
  that passes a job count the driver is not told today.

It gives up:

- the small machine's bill;
- and,
  for this driver as it stands,
  most of the point:
  the rule gives this build one job on either size,
  so the bigger machine shortens the preparation by 262 s and widens the memory reserve,
  and does not shorten the build at all.

## What this round did not measure, and why

- It did not measure a container build ended at its memory bound:
  the one build it ran peaked 0.02 GiB below the bound and ended.
- It did not measure a second job count for the container build,
  because the first did not end at the bound.
- It did not read the machine's own `zfs version` in either inside run;
  the version stands in the preparation's own line instead.
- It did not measure the preparation without the Rust toolchain,
  which the outside route still installs in the guest.
- It did not measure a driver's arms from a nextest archive.
- It did not run the same binary under nextest and under libtest on one machine,
  so the 127 s between the inside and outside arms' times is not separated from the hour.
- It ran no wrapper executable and no wrapper test on this machine:
  every arm ran in the rented machine.

## Machines this round made, and that none is left

- `yg-inside-1`,
  `b3-8-flex`,
  `inside-standing` run 1,
  destroyed `2026-11-29T21:48:42-05:00`;
- `yg-outside-1`,
  `b3-8-flex`,
  `outside-standing` run 1,
  destroyed `2026-11-30T01:36:22-05:00`;
- `yg-big-1`,
  `b3-16-flex`,
  `inside-b3-16-flex` run 1,
  destroyed `2026-11-30T00:08:54-05:00`;
- `yg-inside-2`,
  `b3-8-flex`,
  `inside-standing` run 2,
  made and destroyed in the run this file's last section records;
- four machines that ran no arm of this round,
  each destroyed by its name as soon as the round knew it was wrong:
  `yg-inside-1`'s first attempt,
  whose facts step expanded a `$(...)` on this host instead of in the guest,
  and stopped the run at the machine's own facts;
  `yg-outside-1`'s first attempt,
  whose container build could not find its own script in the folder it was given;
  `yg-outside-1`'s second attempt,
  whose build died in this round's own code;
  and `yg-region-probe`,
  `yg-region-probe2` and `yg-region-probe3`,
  which asked whether this round's own commands reached the region list it names.

The last listing this round read showed none of its own machines.
