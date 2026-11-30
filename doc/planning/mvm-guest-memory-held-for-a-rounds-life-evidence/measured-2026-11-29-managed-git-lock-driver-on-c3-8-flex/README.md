# The managed-git-lock driver on `c3-8-flex`, beside the standing size

Unapproved and non-final.
A measurement round wrote this record and the owner declares it complete.
Eighteen measurement rounds ran one driver each in the same hours,
five beside this one measured another size or another driver,
and one measured a rented machine that builds every driver's test binaries once.
This folder is this round's own and holds nothing else.

Commit the measurement was made on:
`a0c3186926`.
That is the worktree's `main` at the moment the worktree was made,
and the tree every run built from.
`origin/main` had moved to `72a9d111bf` by the time this folder was written,
and this branch was merged with it again before the folder was committed.
Branch:
`docs/git-policy-cli-guest-build-measurement-the-managed-git-lock-driver-on-c3-8-flex-beside-the-standing-size`.
The driver measured is `package/git-policy/cli/e2e/managed-git-lock-guest.ts` at that commit,
which the round did not change;
the package's own version it built is `0.6.1-alpha.57`.
The runs began at 2026-11-29T21:06:07-05:00 and the last machine was destroyed at 2026-11-30T02:47:34-05:00.

## What this round asked

One question,
from the proposal page `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`,
and from the owner's correction of 2026-11-29,
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
its part "Where a guest round's test binaries are built",
with the words "not answered,
and corrected" beside its heading:

what does the size `c3-8-flex` do to one round of the `managed-git-lock` driver (`package/git-policy/cli/e2e/managed-git-lock-guest.ts`),
measured beside a control on the standing size in the same hours?

`c3-8-flex` is 4 vCPUs,
8000 MiB of memory and 50 GB of disk,
the flexible twin of `c3-8`:
twice the cores of `b3-8-flex` in the same megabytes of quota.
The driver's own round measures `b3-16-flex`;
this round measures the pair below it.

## The size, as the provider's own listing printed it

`mise run //package/mvm/cli:run -- --backend ovh sizes --vcpus 4 --memory 8` at 2026-11-30T01:50:37Z,
on the sizes that fit 4 vCPUs and 8 GiB:

```text
c3-8-flex (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), the flexible twin of c3-8, 0.162085 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
```

The size was listed in every region the walk reached:
`BHS5`,
`GRA11`,
`RBX-A`,
`SBG5`,
`UK1` and `WAW1` offered it,
and `EU-WEST-PAR` refused it for cores,
saying `cores: 4 of 6 used`,
while `DE1` and `EU-SOUTH-MIL` refused any machine at all,
saying `3 of 3 used`.
So the size exists and at least one region's quota could hold it,
and this round measured it.

`c3-8-flex` is not a GPU size.
Nothing but the owner's correction that bigger machines be measured chose it.
The standing size is unchanged by this round.

## What was run

Three arms,
in this order,
two runs of each,
one machine alive at a time:

- `control-inside-standing`:
the driver's own steps on `b3-8-flex`,
the size guest rounds name,
with the build inside at one job,
which is the driver's own job count today;
- `inside-c3-8-flex`:
the same steps on `c3-8-flex`,
with the build inside at two jobs;
- `outside-c3-8-flex`:
the arm's test binary built in a container on this host at four jobs while the machine was created and prepared,
pushed in,
and the arm started from that binary.

Each arm's machine was named `ys-control-r<n>`,
`ys-inside-r<n>` or `ys-outside-r<n>`,
created in a region the provider's own quota held,
and destroyed by its name when its arms had ended.
No committed line says which region a machine of this round stood in,
and no address,
instance identifier,
project or account name is in this folder.
The machine labels stand here because every machine this round made is gone.

## The commands as they were run

The driver's own steps,
through its own mise task,
which is what hands the run the project's five OVHcloud names from the worktree's encrypted store:

```sh
# package/git-policy/cli: the standing size, in the regions the first region's memory is left out of
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1 mise run //package/git-policy/cli:e2e:managed-git-lock -- create --log-dir <run folder>/logs/driver --name ys-control-r1
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1 mise run //package/git-policy/cli:e2e:managed-git-lock -- prepare --log-dir <run folder>/logs/driver --name ys-control-r1
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1 mise run //package/git-policy/cli:e2e:managed-git-lock -- pool --log-dir <run folder>/logs/driver --name ys-control-r1
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1 mise run //package/git-policy/cli:e2e:managed-git-lock -- destroy --log-dir <run folder>/logs/driver --name ys-control-r1
```

The driver's own steps for the size under test differ in one word,
the size:

```sh
# package/git-policy/cli: the size under test
MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-8-flex mise run //package/git-policy/cli:e2e:managed-git-lock -- create --name ys-inside-r1
```

Every other step of an arm,
and the two pushes and the pulls,
go through this round's own script,
which is not committed and lives only in the round's scratch folder:
the driver's `run` step issues its source push,
its build,
its pool,
its arm and its pull as one command,
so no step of it can be timed on this host's clock.
The script reproduces each of those steps in the driver's own words,
with the build's job count as its one parameter,
and reads the driver's own log folder from `--log-dir` for the lines a step's result is judged by.

What the script does,
step by step,
so a reader can repeat an arm without it:

1. `copyWrapperSnapshot` into a folder,
then `tar --create --gzip --exclude=target` of it,
which is the driver's own `pushWorktreeSnapshot` (`package/git-policy/cli/bin/mvm-guest-host-command.ts`),
timed as `snapshot`;
2. for the outside arm,
the container build under a slot file,
described below;
3. the driver's `create` step,
with `MVM_OVH_FLAVOR` naming the size;
4. `mvm exec` in the machine:
its release,
its kernel,
its processor count,
its `MemTotal` and its processor model,
timed as `facts`;
5. the driver's `prepare` step,
which is the ZFS binding's recipe:
the Debian packages,
OpenZFS 2.4.4 built in the machine,
and Rust 1.100.0 with `cargo-nextest` 0.9.152;
6. `mvm exec`:
`zfs version` from the OpenZFS the preparation installed,
timed as `zfs-version`;
7. the memory sampler,
started detached in the machine,
which reads `/proc/meminfo` every five seconds into `/mnt/shared/ys-meminfo.log`;
8. `mvm push` of the snapshot tarball to `/mnt/shared/subject.tar.gz`,
timed as `source-push`;
9. for an inside arm,
the driver's own build script with `--jobs <n>`,
started detached,
timed as `build` from this host's clock and again from the machine's own clock;
10. for the outside arm,
the artifacts tarball pushed to `/mnt/shared/artifacts.tar.gz`,
timed as `artifacts-push`,
and unpacked over the source tree at `/opt/git-policy-cli-lock`,
timed as `place`;
11. the driver's `pool` step,
which makes the file-backed pool the arm's clone lives in;
12. the arm:
for an inside arm the driver's own `cargo nextest run ... --filterset "test(zfs_managed_lock_guest)"`,
for the outside arm the pushed test binary started directly,
timed as `arms` from this host's clock and from the machine's own clock;
13. `mvm pull` of the arm's log and the sampler's log,
timed as `pull`;
14. the driver's `destroy` step,
then a listing read until the machine's name is gone,
timed as `destroy` and `listing`.

### How an arm is started from a pushed binary

The outside arm's start is the page's own measured shape (`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/README.md`,
"The arm started from pushed binaries on `b3-8-flex`"):
the container's test binary at the path `cargo` reported,
the driver's own four variables,
its test name as libtest's filter,
and the driver's own fifteen marker lines checked afterwards.

```sh
# package/git-policy/cli: the arm, from the container's test binary, inside the machine
cd /opt/git-policy-cli-lock/package/git-policy/cli
export CLI_GIT_ZFS_LOCK_GUEST=mvm-<name>
export CLI_GIT_ZFS_SWEEP_POOL=git-policy-cli-store
export CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin
export CLI_GIT_ZFS_SWEEP_CHECKOUT=/root/lock-checkout
target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/*/out/native_binary-* zfs_managed_lock_guest --nocapture
```

### The job count of the arm under test, and which bound decided it

The rule is the page's (`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`,
"A larger size,
building inside at more jobs"):
the one-job build's own peak,
a reserve of 2.0 GiB for the rest of the machine,
and the virtual CPUs capping the rest.

- the one-job build's peak,
from this round's own control on `b3-8-flex`:
`AnonPages` 2,666,148 kB (2.54 GiB) in its build window (`memory-peaks.txt` of the control's first run);
- the machine's `MemTotal` on `c3-8-flex`:
7,937,224 kB,
which the create wrote as 8000 MiB;
- 7,937,224 kB less 2,097,152 kB of reserve is 5,840,072 kB,
which holds two builds of 2,666,148 kB and not three;
- the machine's 4 vCPUs hold four.

So **memory decided the count at two jobs,
and the cores did not bind**.
That is the opposite of the one run the page holds above the standing size:
on `b3-16-flex` the four jobs were capped by the cores and left 11.85 GiB free,
and on `c3-8-flex` the cores could hold four while the memory holds two.

The page's own one-job figure is `fm-i1-memory-peaks.txt`'s `AnonPages` 2,646,952 kB,
which is 19,196 kB below this round's control;
the count is two either way.

The measurement agrees with the arithmetic:
at two jobs the build's `AnonPages` peak was 2,968,324 kB (2.83 GiB),
and the machine's `MemAvailable` never fell below 4,448,428 kB (4.24 GiB) in the build window.
Two jobs therefore held with 1.4 GiB more headroom than the reserve the rule leaves,
and a third build of the same size would have needed memory the machine does not hold.


## The container build of the outside arm

Decided,
not chosen:
"Containers this repo builds start from the newest CachyOS image the building host's CPU can run" (`doc/decision/container-base-distro.md`),
and the page's part "The CachyOS build this revision made" gives that image's tools,
its pinned Rust and its `cargo zigbuild` words.

The image tag `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` stood in this account's `podman` store when this round first looked for it,
built by another round minutes earlier,
so no `image-build` step is this round's and none is timed.
What the image carries is in `container-image-words.txt`:
`base-devel`,
`binutils`,
`file`,
`jq`,
`zig` (0.17.1) and `cargo-zigbuild` (0.24.1) from the image's own packages,
and Rust 1.100.0 installed from the recipe's `rustup-init` archive and its sha256.

One `flock --exclusive --nonblocking --conflict-exit-code 200 <slot file> <build>` against `/home/user/temp/agent/guest-build-measurement-of-2026-11-29-two-slots-for-container-builds-on-this-machine/slot-one` and then `slot-two`,
twenty seconds between rounds of attempts when both answer the conflict code,
inside one bounded step:

```sh
# this host: the build under one of the two slot files, then the container in its own scope
flock --exclusive --nonblocking --conflict-exit-code 200 <slot file> \
  systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
    --property=MemoryMax=12G --property=CPUQuota=400% --property=TasksMax=4096 \
    --property=IOWeight=1 --property=RuntimeMaxSec=3600 -- \
  podman run --rm --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
    --volume <snapshot folder>:/srv/snapshot:ro --volume <run folder>/container:/srv/out:rw \
    localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 sh -ec <the build script>
```

The build script is the page's route:
extract the snapshot at `/opt/git-policy-cli-lock`,
`cargo zigbuild --release --test native_binary --locked --features test-only-switches --jobs 4 --target x86_64-unknown-linux-gnu.2.39 --message-format=json-render-diagnostics`,
read each executable from cargo's own JSON,
report each one's size,
sha256,
glibc floor and the count of the crate path it bakes,
pack the executables at their paths under the crate root,
and read the container's own `/sys/fs/cgroup/memory.peak`.
The lock lives exactly as long as that command,
so a round that dies frees its slot.

This host when the builds ran is in `host-load-during-the-round.txt`,
which is every reading this round took:
a load average of 50.29 at the round's start,
120.58 and then 257.98 during the control's first build,
and 72.50 when the control's second arm began,
with `MemAvailable` at 18,674,908 kB at the start and 21 GiB when the second arm began.
No reading was taken inside either container build's own window,
so a build is set beside the nearest reading and not beside its own;
what did read the load was each build's own scope,
which is capped at `CPUQuota=400%` and `MemoryMax=12G`.

## The tables

`steps.tsv` is one line a step with the columns the round's brief names.
`start` and `end` are this host's clock with its offset for `host-clock` lines;
on a `guest-log` line they are the machine's own clock as the machine printed it,
with the machine's offset (`+00:00`),
which is why a step the guest timed has one line of each and the two figures differ by the transport and the detach.
`seconds` is `end` less `start` in every line.
The steps this round adds to the brief's own list,
each explained in "The commands as they were run":
`snapshot`,
`facts`,
`zfs-version`,
`pool`,
`place`,
`sampler-stop`,
`wait-for-container-build` and `listing`.

`summary.tsv` is one line an arm and run.
`billed-seconds` runs from the machine's create being issued to its destroy returning,
which is the driver's own two steps on this host's clock;
the meter's own window,
from `mvm`'s `is running` line to its `destroyed and gone` line,
is beside each arm under "Each arm and run".
`wall-seconds` runs from the first thing the arm waited for to its last result,
which is every step but the destroy and the listing after it.
`build-seconds` is the `build` step on this host's clock for an inside arm and the `container-build` step for the outside one;
the machine's own figure for its build is the `guest-log` line beside it in `steps.tsv`.
`build-peak-kib` is the machine's own `AnonPages` peak inside the build's window for an inside arm,
and the container's own `memory.peak` for the outside one.
`arms-passed` is `yes` only when all fifteen marker lines were read in the arm's log and no line begins with `SKIP`.
Each arm's two ratios are set beside the control run made nearest to it in time;
a control's own lines say `1`.

## Each arm and run

Two runs of each arm,
in the order the brief gives,
one machine alive at a time.
`billed` is the driver's own window,
from the create being issued to the destroy returning;
`meter` is the provider's window,
from `mvm`'s `is running` line to its `destroyed and gone` line;
`wall` is the arm's clock from its first wait to its last result.
Each figure in seconds.

### `control-inside-standing`: the standing size, `b3-8-flex`, the build inside at one job

Run 1,
2026-11-29T22:31:19-05:00 to 2026-11-29T23:07:43-05:00:

- billed 2,119.176,
meter 2,059.825 (34.3 minutes),
wall 2,107.150;
- the create 82.147,
the preparation 653.601,
the source push 29.999,
the build 876.539 (the machine's own clock 840.536),
the pool 10.026,
the arm 24.290,
the pulls 108.836,
the destroy 42.686;
- the build's peak `AnonPages` 2,666,148 kB (2.54 GiB),
the lowest `MemAvailable` 4,793,268 kB;
- arm passed:
fifteen `LOCK` lines,
no `SKIP` line,
`1 passed; 0 failed; 1397 filtered out; finished in 0.48s`.

Run 2,
2026-11-30T00:51:40-05:00 to 2026-11-30T01:23:04-05:00:

- billed 1,870.607,
meter 1,817.674 (30.3 minutes),
wall 1,831.721;
- the create 67.925,
the preparation 663.352,
the source push 13.022,
the build 876.000 (the machine's own clock 844.801),
the pool 12.595,
the arm 21.935,
the pulls 35.559,
the destroy 41.408;
- the build's peak `AnonPages` 2,646,008 kB (2.52 GiB),
the lowest `MemAvailable` 4,784,380 kB;
- arm passed:
fifteen `LOCK` lines,
no `SKIP` line.

The two runs spread 248.6 s of billed window,
which is 13.3 percent of the smaller,
and 0.5 s of build,
20,140 kB of peak.

### `inside-c3-8-flex`: the size under test, the build inside at two jobs

Run 1,
2026-11-29T23:09:43-05:00 to 2026-11-29T23:30:42-05:00:

- billed 1,218.468,
meter 1,135.696 (18.9 minutes),
wall 1,208.518;
- the create 150.919,
the preparation 364.379,
the source push 11.800,
the build 437.980 (the machine's own clock 419.900),
the pool 17.199,
the arm 19.386,
the pulls 25.637,
the destroy 40.734;
- the build's peak `AnonPages` 2,968,324 kB (2.83 GiB),
the lowest `MemAvailable` 4,448,428 kB;
- arm passed:
fifteen `LOCK` lines,
no `SKIP` line,
`1 passed; 0 failed; 1397 filtered out; finished in 0.53s`;
- ratios to the control run made nearest to it in time (run 1):
billed 0.575,
wall 0.574,
the meter window 0.551,
the build 0.500.

Run 2,
2026-11-30T01:59:33-05:00 to 2026-11-30T02:21:32-05:00:

- billed 1,306.890,
meter 1,241.971 (20.7 minutes),
wall 1,280.091;
- the create 88.106,
the preparation 449.298,
the source push 10.656,
the build 561.955 (the machine's own clock 539.308),
the pool 8.338,
the arm 16.407,
the pulls 26.452,
the destroy 29.905;
- the build's peak `AnonPages` 2,957,728 kB (2.82 GiB),
the lowest `MemAvailable` 4,457,068 kB;
- arm passed:
fifteen `LOCK` lines,
no `SKIP` line,
`1 passed; 0 failed; 1397 filtered out; finished in 0.49s`;
- ratios to the control run made nearest to it in time (run 2):
billed 0.699,
wall 0.699,
the meter window 0.683,
the build 0.641.

The two runs spread 88.4 s of billed window and 124.0 s of build,
which is 28.3 percent of the smaller build,
and 10,596 kB of peak.

An earlier attempt at this arm's second run made a machine,
lost its SSH connection during the preparation (`client_loop: send disconnect: Broken pipe`,
exit 255) and was destroyed by its name five minutes later;
it is in no table because it ran no step of the arm.

### `outside-c3-8-flex`: the size under test, the build in a container at four jobs

Run 1,
2026-11-29T23:44:41-05:00 to 2026-11-30T00:50:00-05:00:

- the wait for a slot 3,106.662 (51.8 minutes),
the container build 588.937,
of which the compiler read `Finished ... in 3m 50s`;
- billed 796.323,
meter 733.092 (12.2 minutes),
wall 3,868.662;
- the create 79.701,
the preparation 451.375,
the source push 13.585,
the wait for the build 1.008,
the artifacts push 10.693,
the place 21.978,
the pool 8.324,
the arm 23.485,
the pulls 28.084,
the destroy 38.922;
- the container's own `memory.peak` 4,414,016 KiB (4.21 GiB),
and the machine's own `AnonPages` never above 65,620 kB,
because the machine compiled nothing;
- the two executables the container made:
the wrapper 32,770,344 bytes with floor `GLIBC_2.39`,
the test binary 18,367,424 bytes with floor `GLIBC_2.39`,
packed into a 20,577,364-byte tarball;
- arm passed from the pushed binary:
fifteen `LOCK` lines,
no `SKIP` line,
`1 passed; 0 failed; 1397 filtered out; finished in 0.57s`;
- ratios to the control run made nearest to it in time (run 2):
billed 0.426,
wall 2.112,
the meter window 0.403,
the build 0.672.

Run 2,
2026-11-30T02:23:16-05:00 to 2026-11-30T02:47:43-05:00:

- the wait for a slot 771.799 (12.9 minutes),
the container build 495.653,
of which the compiler read `Finished ... in 4m 04s`;
- billed 682.722,
meter 600.523 (10.0 minutes),
wall 1,424.694;
- the create 99.157,
the preparation 352.804,
the source push 8.805,
the wait for the build 1.009,
the artifacts push 11.010,
the place 19.148,
the pool 11.458,
the arm 19.699,
the pulls 28.533,
the destroy 33.425;
- the container's own `memory.peak` 4,872,683,520 bytes (4.54 GiB),
and the machine's own `AnonPages` never above 49,076 kB;
- the same two executables as the first run,
byte for byte:
the wrapper 32,770,344 bytes and the test binary 18,367,424 bytes,
packed into a 20,577,364-byte tarball;
- arm passed from the pushed binary:
fifteen `LOCK` lines,
no `SKIP` line,
`1 passed; 0 failed; 1397 filtered out; finished in 0.48s`;
- ratios to the control run made nearest to it in time (run 2):
billed 0.365,
wall 0.778,
the meter window 0.330,
the build 0.566.

The two runs spread 96.7 s of billed window,
93.3 s of container build and 344,464 kB of peak,
and their waits for a slot spread 2,334.863 s.

### The four facts of each machine, as each machine answered

Every machine of this round was Ubuntu 24.04.4 LTS with kernel `6.8.0-136-generic` and `zfs-2.4.4-1` with `zfs-kmod-2.4.4-1` from the preparation,
on an `AMD EPYC-Milan Processor`,
and the size each create printed is quoted beside it:

- `ys-control-r1` and `ys-control-r2`,
`b3-8-flex`:
`the size named outright, made as typed, is b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour`;
`nproc` 2 and `MemTotal` 7,937,936 kB;
- `ys-inside-r1`,
`ys-inside-r2`,
`ys-outside-r1` and `ys-outside-r2`,
`c3-8-flex`:
`the size named outright, made as typed, is c3-8-flex (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.162085 CAD per hour`;
`nproc` 4 and `MemTotal` 7,937,224,
7,937,232,
7,937,220 and 7,937,232 kB.

So the two sizes read 712 to 716 kB apart in `MemTotal` for the same 8000 MiB,
and the extra cores cost exactly what the provider's line says and nothing in memory.

### What the two run-to-run spreads say

- the control's billed window:
2,119.176 and 1,870.607,
a spread of 248.569 s,
13.3 percent of the smaller;
- the control's build:
876.539 and 876.000,
a spread of 0.539 s;
- the control's peak:
2,666,148 and 2,646,008 kB,
a spread of 0.8 percent;
- `inside`'s billed window:
1,218.468 and 1,306.890,
a spread of 88.422 s,
7.3 percent of the smaller;
- `inside`'s build:
437.980 and 561.955,
a spread of 123.975 s,
28.3 percent of the smaller;
- `outside`'s billed window:
796.323 and 682.722,
a spread of 113.601 s,
16.6 percent of the smaller;
- `outside`'s container build:
588.937 and 495.653,
a spread of 93.284 s,
18.8 percent of the smaller.

So no difference below about a fifth of a figure is called a difference here,
and the differences this round reports against the control are larger than that.

## What the size does, as a ratio to the control

A ratio to the control,
with the range across this round's two runs of each arm.
A figure in seconds is the context beside it.

### The build inside, on `c3-8-flex`, at two jobs

- billed window:
**0.575 and 0.699** of the control's,
so 0.575 to 0.699,
against 2,119.176 and 1,870.607 s for the control and 1,218.468 and 1,306.890 s for the size;
- the machine's clock from its create to its destroy (`meter`):
0.551 and 0.683;
- the arm's wall:
0.574 and 0.699;
- the build itself:
0.500 and 0.641,
against 876.539 and 876.000 s at one job and 437.980 and 561.955 s at two;
- the preparation:
364.379 and 449.298 s against 653.601 and 663.352 s,
which is 0.558 and 0.677;
- the build's peak:
2,968,324 and 2,957,728 kB against 2,666,148 and 2,646,008 kB,
1.113 and 1.118.

The range is wider than the control's own spread only in the billed window (0.575 to 0.699 spans 21.6 percent of its smaller end,
against the control's 13.3 percent),
so the honest statement is:
**the size takes the round to between six and seven tenths of the control's billed window,
and its build to between five and two thirds of the control's build.**

The two things that shrink are the two the cores do:
the preparation and the build.
The preparation falls by 44.2 and 32.3 percent,
the build by 50.0 and 35.9 percent,
and every other step stays where it was:
the create 150.919 and 88.106 s against 82.147 and 67.925 s,
the pushes 8.805 to 29.999 s in every arm,
the arm about a second on the machine's own clock in every arm,
and the destroy 29.905 to 42.686 s in every arm.

### The build outside, on `c3-8-flex`, at four jobs

- billed window:
**0.426 and 0.365** of the control's,
so 0.365 to 0.426;
- the machine's clock from its create to its destroy (`meter`):
0.403 and 0.330;
- the arm's wall:
**2.112 and 0.778**,
which is the wait for a slot file and nothing about the size;
- the container build:
588.937 and 495.653 s,
of which the compiler read `3m 50s` and `4m 04s`;
- the container's own peak:
4,414,016 and 4,758,480 kB,
4.21 and 4.54 GiB;
- the wait for a slot:
3,106.662 and 771.799 s,
which is 51.8 and 12.9 minutes.

The outside route is the cheapest window of the three on this size,
and what it costs is on this machine and in the queue:
a compiler for 495.7 to 588.9 s at 4.21 to 4.54 GiB,
and a wait for one of two slot files that was a third of an hour to nearly an hour in this round's two runs.
That wait is not the size's:
it is what twenty-two rounds asking two slots for builds in the same hours costs,
and it is the figure the owner's correction asks to have counted.

The preparation is unchanged by the route (352.804 and 451.375 s here against 364.379 and 449.298 s with the build inside),
so what the size does to an outside round is exactly what it does to a preparation:
roughly a third less time than on two cores.

### The preparation, which is the longer part of an outside round

- on `b3-8-flex`:
653.601 and 663.352 s;
- on `c3-8-flex`:
364.379,
449.298,
451.375 and 352.804 s;
- the container build it hides:
588.937 and 495.653 s.

So the container build is hidden behind the create and the preparation in both runs,
and the only wait it added to the machine was 1.008 and 1.009 s,
which is the look between the last push and the build's exit.

## What the quota holds of this size, and what that means for eighteen drivers

Computed,
not measured:
the arithmetic below is over the provider's own quota read in `quota-when-the-round-ran.txt`,
and the reading is a state that other rounds change minute by minute.
The owner made the provider's quota the bound on how many machines run at once (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The provider's quotas bound the rented machines alive at once"),
so a round queues behind one region's free memory and cores,
not behind a project-wide count.

One machine of `c3-8-flex` is 4 vCPUs,
8000 MB of memory and 50 GB of disk,
and a create reads each region's quota before it makes anything.
A region holds `min(free instances, free cores / 4, free MB / 8000)` machines of this size,
and one of `b3-8-flex` holds `min(free instances, free cores / 2, free MB / 8000)`.

### The ceiling an empty project has

- `BHS5`:
8 instances,
34 cores and 44000 MB of memory.
Memory binds at 5 machines of `c3-8-flex`;
cores would hold 8 and instances 8. - each of the other eight regions:
3 instances,
6 cores and 25000 MB.
Cores bind at one machine of `c3-8-flex`;
memory would hold three and instances three.

So the project holds **13 machines of `c3-8-flex` at once** and not one more,
while the same quota holds **29 of `b3-8-flex`** (five in `BHS5` by memory,
and three in each other region by instances).
Twice the cores is what costs the twelve places:
a 4-vCPU machine meets a 6-core region as one place where a 2-vCPU machine meets it as three.

### The places at the read of 2026-11-29T21:12:28-05:00

- `BHS5`:
5 instances,
28 cores and 20000 MB free.
Memory binds at 2 machines of `c3-8-flex`;
`b3-8-flex` also gets 2 there,
by the same memory.
- `EU-SOUTH-MIL`:
1 instance,
2 cores and 9000 MB free.
Cores bind at no machine of `c3-8-flex` (four cores are needed and two are free);
`b3-8-flex` gets 1. - `RBX-A`:
1 instance,
2 cores and 9000 MB free.
The same:
no `c3-8-flex`,
one `b3-8-flex`.
- `SBG5`,
`UK1` and `WAW1`:
3 instances,
6 cores and 25000 MB free each.
One `c3-8-flex` each by cores;
three `b3-8-flex` each.
- `DE1`,
`EU-WEST-PAR` and `GRA11`:
no instance free at that read,
so no machine of either size.

At that read the project held **5 machines of `c3-8-flex`** and **13 of `b3-8-flex`** at once,
and the reading is a state other rounds were changing while this round ran.

### What that means for eighteen drivers

Computed,
from the places above:

- at the read of 2026-11-29T21:12:28-05:00,
eighteen rounds of this shape would put **five on machines at once and thirteen waiting for room**.
The queue is one region's free memory in `BHS5` and one region's free cores in every other region:
2 places in `BHS5` and 1 each in three of the other eight;
- at an empty project the same eighteen would put thirteen on machines at once and five waiting,
and the twelve places `c3-8-flex` loses against `b3-8-flex` are all lost to cores:
a 6-core region holds one 4-vCPU machine where it holds three 2-vCPU ones;
- at the read after this round's last destroy,
2026-11-30T02:51:01-05:00,
the project held four of `c3-8-flex` (`BHS5` 3 by memory and `WAW1` 1 by cores) and nine of `b3-8-flex`,
so eighteen rounds would put four on machines and fourteen waiting.

Two further facts belong beside that arithmetic:

- no create of this round was refused for room,
and the machines it made stood in three different regions at different times (the region word is replaced by `<region>` in every kept line),
so a create found a place each time it asked.
The control's creates met the quota first in the region order,
and the size under test's creates met `BHS5`.
- the outside route's queue is a different one:
two slot files on this host,
waited for 3,106.662 and 771.799 s,
against a project that had room for a machine both times.

## What was not measured, and why

- The driver's own `all` step as one command.
Its `run` step issues the source push,
the build,
the pool,
the arm and the pull as one command,
so none of them can be timed apart;
this round ran each of those steps itself,
in the driver's own words,
and timed each on this host's clock.
The driver's `create`,
`prepare`,
`pool` and `destroy` steps are the driver's own,
run through its own mise task.
- An `image-build` step.
The shared image tag stood when this round first looked,
built by another round minutes earlier,
so this round built no image and timed none.
- The container build at two jobs.
The brief asks for a second run at two jobs only where the container is ended at its memory bound,
and it was not:
4.21 GiB of a 10 GiB cap at four jobs,
and no `oom-kill` line in either build.
- A wait for room.
No create was refused for a region's quota,
so no `wait-for-room` line is in `steps.tsv`;
the wait this round did have was for a slot file,
and it is 3,106.662 s in the first outside run.
- The guest's swap use,
beyond what the sampler shows.
`SwapFree` equals `SwapTotal` in every sample of every arm,
so no swap was written to;
the sampler reads `/proc/meminfo`,
not the swap device.
- The wrapper executable and the wrapper's tests on this host.
This round ran no wrapper executable and no wrapper test here:
the driver's arms ran in the rented machine.
- Any driver but this one.
The round beside this one on the same size measures the forced act's driver;
the eighteen-driver shape of the container build belongs to the round with the rented build machine.
- The seconds another round's build spent in a slot this round waited for.
Only this round's own wait is timed;
what held a slot is in no file here.

## The files in this folder

- `steps.tsv`:
one line a step of every arm and run,
with the columns the round's brief names.
- `summary.tsv`:
one line an arm and run,
with its billed and wall seconds,
its build's seconds and peak,
whether its arm passed,
and its two ratios to the control run made nearest to it in time.
- `README.md`:
this record.
- `<arm>-run<n>-mvm-create-and-destroy.txt`:
`mvm`'s own lines for that machine's create and destroy,
with the address replaced by `<address>`,
the instance identifier by `<instance id>` and the region by `<region>`.
- `<arm>-run<n>-guest-facts.log.txt`:
the machine's release,
kernel,
processor count,
`MemTotal` and processor model,
as the machine answered before its preparation was trusted.
- `<arm>-run<n>-guest-zfs-version.log.txt`:
the OpenZFS the preparation installed,
read from the machine.
- `<arm>-run<n>-guest-crate-build.log.txt`:
the build step's whole output as the host pulled it back,
with the machine's own two clock lines around the compiler,
its `free` readings and its target listing.
- `<arm>-run<n>-memory-peaks.txt`:
the sampler's sample count and the peak `AnonPages` and lowest `MemAvailable` over the whole arm and over the build window.
- `<arm>-run<n>-guest-memory-samples.log.txt`:
the sampler's own samples,
one line every five seconds,
with the machine's clock,
`AnonPages`,
`MemAvailable`,
`MemTotal`,
`Committed_AS` and the swap fields.
- `<arm>-run<n>-lock-arm.log.txt`:
the arm's own log,
which is what the fifteen marker lines are read from.
- `<arm>-run<n>-arm-step-output.log.txt`:
the arm step's whole output,
including its clock lines and its marker checks.
- `<arm>-run<n>-guest-place.log.txt`:
the outside arm's unpack of the source tree and the artifacts at the crate path,
and the sha256 of each executable the machine then held.
- `<arm>-run<n>-container-build.log.txt`:
the outside arm's container build,
whole:
the image and its glibc,
the toolchain,
the compiler's own `Finished` line,
each artifact's size,
sha256,
glibc floor and crate-path count,
the artifacts tarball,
and the container's own `memory.peak`.
- `<arm>-run<n>-container-cargo-stderr.log.txt`:
the compiler's own output from that build.
- `host-at-round-start.txt`:
this host's processor count,
memory,
load average,
swap and free space when the round began.
- `quota-when-the-round-ran.txt`:
the provider's own quota,
one read,
with the region catalogue identifiers dropped.
- `container-image-words.txt`:
the shared image's tag,
its size and the history that says what it carries.
- `host-load-during-the-round.txt`:
every load-average and available-memory reading this round took,
with its time.
- `steps.tsv` and `summary.tsv` are the two tables whose columns "The tables" describes.

## What this round chose that the brief did not decide

Each with the way not taken and what it costs.

- **The driver's `run` step was taken apart.**
How:
the round's own script issues the driver's source push,
build,
pool,
arm and pull as five steps,
in the driver's own words,
so each is timed on this host's clock.
Way not taken:
start the driver's `run` step whole and time it as one line.
What that costs:
one `build` figure carries the push,
the pool,
the arm and the pulls as well,
which is about 30 to 140 s of a figure that is 438 to 877 s.
What this way costs:
the script's own correctness is the round's to hold,
and it is the round's own experiment.
- **The build's job count was taken from this round's own control,
not the page's `fm-i1` figure.**
How:
2,666,148 kB of `AnonPages` from the control's shape,
which gives two jobs.
Way not taken:
the page's 2,646,952 kB,
which also gives two jobs.
What that costs:
nothing here,
and it makes the derivation rest on a figure measured in the same hours.
- **The memory sampler runs for the arm's whole life,
every five seconds.**
How:
a detached loop in the machine writing `/mnt/shared/ys-meminfo.log`.
Way not taken:
sample only inside the build's own window.
What that costs:
27 to 229 samples a run instead of about 84 to 169,
and one more process in the machine.
- **The wait for a slot is one line for the whole wait.**
How:
`wait-for-slot` runs from the first attempt on `slot-one` to the moment a slot was held;
the attempts themselves are in `container-build.log.txt`.
Way not taken:
one line a step for each of the 78 attempts of the first outside run.
What that costs:
the count of attempts is a line of a log rather than a column of the table.
- **The step names of this round's own**:
`snapshot`,
`facts`,
`zfs-version`,
`pool`,
`place`,
`sampler-stop`,
`wait-for-container-build` and `listing`,
each explained under "The commands as they were run".
Way not taken:
fold them into the brief's names,
which would report a push as a `source-push` it is not.
- **Each `mvm` call is issued through the `//package/mvm/cli:run` task.**
How:
the task hands the five OVHcloud names to the process from the worktree's encrypted store.
Way not taken:
a bare `node`,
which the brief refuses and which the task's own environment is there to prevent.
- **The container's scope carries `MemoryMax=12G` for a 10 GB container.**
How:
2 GB above the container's own cap,
so the scope's own accounting does not end a build the container fits in.
Way not taken:
`MemoryMax=10G`,
the container's own number.
What that costs:
2 GB of the host's memory reserved while a build runs.

## How each check was run

- The two tables,
read back by the round's own checker,
which is in the round's scratch folder and not committed:
`node check-tables.ts`.
It reads `steps.tsv` and `summary.tsv` and holds every line to its own header,
every row to the column count,
every `seconds` to its own `end` less its `start`,
every `arm`,
`step`,
`read-from`,
`jobs` and `run` to a name the brief or this record gives,
and every arm and run to the steps it must hold.
Its answer:
976 checks passed and 0 findings across 96 step lines and 6 arm lines.
- This repository's linter over this file,
from the worktree's root:
`.cache/toolchain-bin/monochromatic-lint README.md`,
which is this repository's linter under the worktree's own `.cache` folder.
Its answer:
no finding,
exit 0.

- `pandoc --from=gfm --to=html5 README.md`,
read as rendered:
28 headings,
135 list items,
5 code blocks,
no table,
no literal `**` and no literal backtick left in the output.
- `git status --short` and `git diff --name-only origin/main...HEAD`,
which show this folder and nothing outside it.
- The search for a billed run's traces,
over what this branch adds:
the added lines of `git diff origin/main...HEAD`,
the names of its new files,
and the messages of `git log origin/main..HEAD`.
The patterns are an IPv4 address outside the private and documentation ranges,
an IPv6 address,
a UUID,
a string of 32 hexadecimal digits,
a host name with `.ovh` in it,
the `SHA256` digest label followed by a colon,
or SSH key material,
and `ephemeral-` followed by eight hexadecimal digits.
Each match is counted by where it was found,
and no matched value is printed.
The round's own script does that in the scratch folder,
`node search-branch.ts`,
and it also checks that no added path is outside the repository.
Its answer,
which the section below states.

## The search of this branch for a billed run's traces

Run at `0228a1b5ab`,
the branch's head when the search ran,
against `origin/main`,
over the 59 files the branch adds,
the 20,583 added lines and the 49 lines of its commit messages,
the last of which is the merge of `origin/main` this round made before it ended:

- an IPv4 address outside the private and documentation ranges:
0 in added lines,
0 in new file names,
0 in commit messages;
- an IPv6 address:
0,
0 and 0;
- a UUID:
0,
0 and 0;
- a string of 32 hexadecimal digits:
0,
0 and 0;
- a host name with `.ovh` in it:
0,
0 and 0;
- the `SHA256` digest label followed by a colon:
0 in added lines,
0 in new file names,
and 1 in the commit messages,
which is the message of the commit before this one naming the pattern it had searched for.
That is the one finding,
it is not a trace of a run,
and this round leaves it rather than rewriting a commit it has pushed;
- SSH key material:
0,
0 and 0;
- `ephemeral-` followed by eight hexadecimal digits:
0,
0 and 0;
- an added path outside the repository:
none.

Two lines were masked between the first search and this answer:
the linter's absolute path,
which is now written relative to the worktree,
and the digest label,
which is now named without its colon.
What the search looks for is described under "How each check was run".
