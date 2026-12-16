# The sanoid-coverage driver's guest round: its build inside, outside, and inside a bigger machine

Unapproved and non-final.
A measurement round wrote it on 2026-11-29 and 2026-11-30,
and the owner declares it complete.
It reports three arms of one driver's guest round,
each run twice in the same hours,
and names what it could not measure.

## The driver, and what its arm starts

The driver is `package/git-policy/cli/e2e/sanoid-coverage-guest.ts`,
run through its own task,
`MVM_BACKEND=ovh MVM_OVH_FLAVOR=<size> mise run //package/git-policy/cli:e2e:sanoid-coverage -- <step>`.
Its `prepare` step is the ZFS binding's recipe
(OpenZFS 2.4.4 built in the guest,
Rust 1.100.0 and `cargo-nextest` 0.9.152 installed)
and then the Ubuntu package's Sanoid 2.2 and the measured Sanoid 2.3.0 from its published archive.
Its `build` step pushes a snapshot of this worktree into the guest
and builds the crate there with the words "The crate's build inside the guest" quotes.
Its `arm` step runs one test:

```text
cargo nextest run --locked --test native_binary --no-capture --status-level all --filterset "test(zfs_sanoid_coverage_guest)"
```

and that test must print thirteen lines that begin `SANOID-GUEST`.
The test's full name is `zfs_sanoid_coverage_guest::zfs_sanoid_coverage_guest` inside the `native_binary` test binary,
which is one of 1,398 tests.

## The three arms

- **`inside-standing`**,
  today's route and the control:
  the crate built inside a `b3-8-flex` machine,
  at the two jobs the driver's own build step fixes.
- **`outside-standing`**:
  the same test targets built in a container on this machine
  while a `b3-8-flex` machine is created and prepared,
  pushed into it,
  and the arm started from the pushed binary.
- **`inside-b3-16-flex`**:
  the same build inside a `b3-16-flex` machine (4 vCPUs,
  16000 MiB),
  at the job count that size gives this build by the rule of the proposal's part "A larger size,
  building inside at more jobs",
  which "The job count on the bigger size" works out.

Two runs of each,
in the order `inside-standing`,
`outside-standing`,
`inside-b3-16-flex`,
and then the three again,
with one machine of this round alive at a time.

## What was run, and when

The branch is
`docs/git-policy-cli-guest-build-measurement-the-sanoid-coverage-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
made from `main` at `a0c31869265f010c620bb4e33804e44109d1d5d0`.
The driver's file at the commit measured is blob `0b8560cac7f4fbc9bb2c47d6c5a28dadeaf39ec3`,
and `verify-words.log` holds this round's copy of its build script against that file.

The first step of the first reading began at `2026-11-29T21:13:50-05:00`
and the last step of the last reading ended at `2026-11-30T04:04:14-05:00`,
so every figure here was made inside those hours.

The machines,
each destroyed by name by the run that made it,
each named with the label this round gave it,
which may stand here because every one of them is gone:

- `yk-i1`,
  `yk-i2`:
  `b3-8-flex`,
  the two readings of `inside-standing`;
- `yk-o1`,
  `yk-o2`:
  `b3-8-flex`,
  the two readings of `outside-standing`;
- `yk-l1`,
  `yk-l2`:
  `b3-16-flex`,
  the two readings of `inside-b3-16-flex`.

Six more machines were made by attempts that ran no arm,
each destroyed by name,
and each is named with what stopped it under "What this round did not measure":
three carried the name `yk-o1`,
two the name `yk-i1`,
and one the name `yk-l2`.
No machine of this round stood at the end:
the listing this round read after its last destroy counted zero of its prefix,
and the two machines a destroy reported gone while the provider still listed them
were destroyed again by name and are named under "What this round did not measure".

## The commands, as they were run

Every arm's guest steps were the driver's own,
started through its own task with the backend,
the size and the regions in front of it:

```sh
# the worktree root; one step of one arm
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex \
  MVM_OVH_REGIONS=<the eight regions after the first one, in the order update printed them> \
  mise run //package/git-policy/cli:e2e:sanoid-coverage -- \
  create --name yk-i1 --log-dir <this round's log folder>/logs/inside-standing-run1
```

`prepare`,
`arm` and `destroy` are the same line with that word in place of `create`,
and `b3-16-flex` in place of `b3-8-flex` for the two runs of the bigger size.
`MVM_OVH_REGIONS` named the eight regions after the first one
`mise run //package/mvm/cli:run -- --backend ovh update` printed,
in that order,
so this round's machines stood outside the one region whose quota holds the sizes of 8 and 16 vCPUs
that six rounds beside it measured.
The list itself is not written here or in any file of this folder:
no committed file says which region a machine of this round stood in,
and the step this round named `region` read it out of the create's own line into a log that the masking then hid.
A reader who wants to repeat an arm reads `mvm --backend ovh update` and takes the same eight.
`mvm create` fell through one region whose own instance quota was full
and made the machine in the next one that held it,
which is what its own log says.

Before each arm and after each destroy,
`mise exec -- mvm --backend ovh list` was read for its counts only;
no listing of this round is kept,
and the count of this round's own machines was zero after every destroy but one.

### The crate's build inside the guest

Both inside arms ran the driver's own build script,
with the job count this arm's size gives it
and three lines added so the guest times its own build and the log can be read back:

```sh
# inside <name>, as root
set -eu
if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi
rm --recursive --force /opt/git-policy-cli-sanoid-coverage
mkdir --parents /opt/git-policy-cli-sanoid-coverage
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/git-policy-cli-sanoid-coverage
cd /opt/git-policy-cli-sanoid-coverage/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
export CARGO_BUILD_JOBS=<this arm's job count>
date --iso-8601=seconds > /mnt/shared/build-window.log
if cargo build --locked --tests > /root/sanoid-coverage-build.log 2>&1; then status=0; else status=$?; fi
date --iso-8601=seconds >> /mnt/shared/build-window.log
grep --extended-regexp "^(error|warning)" --after-context=6 /root/sanoid-coverage-build.log | tail --lines=80 || true
tail --lines=5 /root/sanoid-coverage-build.log
cp /root/sanoid-coverage-build.log /mnt/shared/sanoid-coverage-build.log
exit $status
```

Every line above but the job count and the last four is the driver's own.
The push of the source tree is the driver's own two commands,
kept as one `source-push` step of this round so the push is not counted in the build.

### The sampler in the guest

Pushed into `/mnt/shared` and started detached,
so it samples through the build:

```sh
# /mnt/shared/guest-memory-sampler.sh, run as root every five seconds
while [ ! -f /mnt/shared/guest-memory.stop ]; do
  {
    printf "TS %s\n" "$(date --iso-8601=seconds)"
    awk '/^(AnonPages|MemAvailable|SwapFree|SwapTotal|MemTotal|Committed_AS):/ {k = $1; sub(/:$/, "", k); printf "%s %s\n", k, $2}' /proc/meminfo
    printf "RUSTC %s\n" "$(pgrep --count --exact rustc || true)"
    printf "CARGO %s\n" "$(pgrep --count --exact cargo || true)"
    printf "RUSTC_RSS %s\n" "$(ps --no-headers -C rustc -o rss --sort=-rss | head --lines=1 | tr --delete " " || true)"
  } >> /mnt/shared/guest-memory.log 2>&1
  sleep 5
done
```

The build's peak is the highest `AnonPages` among the samples the guest wrote
between the two instants its own `build-window.log` holds,
and `RUSTC_RSS` is the resident size of the largest `rustc` in that same sample,
which is what says whether one compiling unit or several fill the machine.

### The container build

```sh
# the worktree root, on this machine; one attempt at a slot
flock --exclusive --nonblocking --conflict-exit-code 200 <slot file> sh -c '
  date --iso-8601=seconds > <log folder>/slot-held
  exec systemd-run --user --scope --slice=agent-work.slice --quiet --expand-environment=no \
    -p MemoryMax=12G -p CPUQuota=400% -p TasksMax=2048 -p IOWeight=1 -p RuntimeMaxSec=3600 -- \
    podman run --rm --interactive --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
      --volume <snapshot>:/opt/git-policy-cli-sanoid-coverage:ro \
      --volume <output>:/out:rw \
      --workdir /opt/git-policy-cli-sanoid-coverage/package/git-policy/cli \
      localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 /bin/bash -s'
```

with this script on its standard input:

```sh
# inside the container, from /opt/git-policy-cli-sanoid-coverage/package/git-policy/cli
set -u
export PATH=/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
date --iso-8601=seconds > /out/container-window.log
if cargo zigbuild --locked --tests --jobs 4 --target x86_64-unknown-linux-gnu.2.39 \
  --target-dir /out/target --message-format=json-render-diagnostics > /out/cargo-messages.json \
  2> /out/cargo-stderr.log; then status=0; else status=$?; fi
date --iso-8601=seconds >> /out/container-window.log
cat /sys/fs/cgroup/memory.peak > /out/memory.peak
tail --lines=30 /out/cargo-stderr.log
exit $status
```

The two slot files are
`/home/user/temp/agent/guest-build-measurement-of-2026-11-29-two-slots-for-container-builds-on-this-machine/slot-one`
and `slot-two`.
The first is tried,
then the second,
and when both answer 200 the round waits twenty seconds and tries again,
inside one bounded command;
the lock leaves with the container's own process,
so a round that dies frees its slot.
The build's peak is the container's own `memory.peak`,
read inside the container at the end of the build.

### The image

The base is the newest CachyOS image this repository's own resolver picks for this machine,
`package/test-harness/core-matrix`'s `cachyos-image` program,
which answered `docker.io/cachyos/cachyos-v4:latest` here
(`shared-image-base-image.txt`).
The tag is `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`.
It stood in this account's `podman` store when this round first looked for it,
put there by another round of the same measurement,
so this round built no image and paid no image build
(`shared-image-image-build-skipped.txt`),
and what it holds was read from it
(`shared-image-image-check.log.txt`:
CachyOS,
Rust 1.100.0,
`cargo` 1.100.0,
zig 0.17.1,
`cargo-zigbuild` 0.24.1,
gcc 16.2.1).
`shared-image-Containerfile` is the image this round would have built,
and it is the page's own design:
the image's packages,
then the recipe's pinned Rust from the recipe's own `rustup-init` archive and digest.

### The arm started from the pushed binaries

When the container build ended,
its executables were packed at the paths `cargo` reported below the platform folder,

```sh
# this machine, in the arm's log folder
tar --create --gzip --file artifacts.tar.gz --directory <output> \
  target/x86_64-unknown-linux-gnu/debug/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash> \
  target/x86_64-unknown-linux-gnu/debug/build/monochromatic-git-policy-cli/<hash>/out/native_candidates-<hash> \
  target/x86_64-unknown-linux-gnu/debug/build/monochromatic-git-policy-cli/<hash>/out/git_policy_cli-<hash> \
  target/x86_64-unknown-linux-gnu/debug/build/monochromatic-git-policy-cli/<hash>/out/monochromatic_git_policy_cli-<hash> \
  target/x86_64-unknown-linux-gnu/debug/monochromatic-git-policy-cli
```

(the five paths `container-out-executables.txt` lists,
with each file's size and sha256),
pushed into `/mnt/shared/artifacts.tar.gz`,
and unpacked below the crate's own path in the guest beside the source tree.
The arm then started that binary itself,
with the driver's own four variables and its own test name as libtest's filter:

```sh
# inside <name>, as root, in /opt/git-policy-cli-sanoid-coverage/package/git-policy/cli
export PATH=/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:$PATH
export LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib
export CLI_GIT_ZFS_SANOID_GUEST=mvm-yk-o1
export CLI_GIT_ZFS_SANOID_POOL=sanoidstep20
target/x86_64-unknown-linux-gnu/debug/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash> \
  --nocapture zfs_sanoid_coverage_guest > /mnt/shared/arm-direct.log 2>&1
```

## The four facts of each machine

Every machine of this round booted the same release and kernel and ran the same OpenZFS,
read from the machine itself after its preparation and before its arm
(`inside-standing-run1-guest-facts.log.txt`,
and the same file in each arm's folder):

- image release:
  `Ubuntu 24.04.4 LTS`,
  from the catalogue's `Ubuntu 24.04` image;
- kernel:
  `6.8.0-136-generic`;
- OpenZFS:
  `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`;
- the size,
  as the create's own line printed it:
  `b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk),
  0.097985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax`
  for the four `b3-8-flex` machines,
  and `b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory, which OVHcloud lists as 16 GiB,
  50 GB of disk), 0.179685 CAD per hour ...` for `yk-l1` and `yk-l2`.

Inside the machine the two sizes read `MemTotal` 7,937,936 kB (7.57 GiB) and 15,989,964 kB (15.25 GiB),
and 2 and 4 vCPUs.

## The figures

`summary.tsv` holds one line per arm and run.
A figure in seconds is context beside the ratio,
and no difference smaller than the spread of this round's own repeated runs is called a difference.

The control's own two runs range 202 s of billed window (3.4 minutes),
44 s of build (9 to 10 percent),
and 0.13 GiB at the build's peak,
so nothing smaller than those is read as a difference here.

**`inside-standing`,
today's route.**
Billed 1,673 s and 1,471 s (27.9 and 24.5 minutes),
and this is the control,
so each states 1.
Wall 1,680 s and 1,477 s,
which is the same window:
nothing of this arm hangs off a machine.
The crate's build took 492 and 448 s by this host's clock and 485 and 441 s by the guest's own,
its peak was 6.198 and 6.069 GiB of `AnonPages`,
`MemAvailable` never fell below 0.939 and 0.959 GiB,
and the largest single `rustc` in the same sample was 6.177 and 6.004 GiB,
so one compiling unit is very nearly the whole build.
The steps:
create 94 and 88 s,
prepare 857 and 784 s,
the source push 33 and 21 s,
the build 492 and 448 s,
the arm 29 and 26 s,
destroy 32 and 24 s.
Both runs printed all thirteen claims.

**`outside-standing`.**
Billed 1,095 s and 899 s (18.3 and 15.0 minutes),
which is 0.744 and 0.611 of the control run nearest each in time,
and both are below the control's own lower run by more than the control's spread.
Wall 4,203 s and 906 s,
and the whole difference between those two wall figures is the wait for a build slot:
2,041 s (34.0 minutes) in run 1,
when both slot files stayed taken through every try,
and none in run 2,
which held a slot on its first attempt.
The container build took 196 s and 203 s by this host's clock,
and `cargo`'s own line reads `Finished ... in 3m 14s` and `3m 19s`.
Its peak,
the container's own `memory.peak`,
is 9.323 and 9.267 GiB of the `--memory 10g` it is given,
where the guest's build peaks at 6.2 GiB of `AnonPages`:
a cgroup peak counts page cache and the guest's count does not,
so the two are set beside each other as what each machine held and not as one quantity.
The rest of the billed window:
prepare 777 and 640 s,
the source push 20 and 12 s,
the artifacts push 41 and 30 s (five executables,
743 MB),
the unpack 11 and 9 s,
the arm 20 and 14 s,
the log pulls 18 and 15 s,
destroy 35 and 30 s.
Both runs started the pushed binary and it printed all thirteen claims,
the test's own line reading `finished in 10.37s` and `finished in 8.74s`.

**`inside-b3-16-flex`.**
Billed 927 s and 954 s (15.4 and 15.9 minutes),
which is 0.630 and 0.649 of the control.
Wall 932 s and 1,839 s,
and run 2's extra 907 s is not the machine:
it is the provider's listing holding the name `yk-l2`
after a machine whose destroy had reported it gone stood again,
which "What this round did not measure" states.
The build took 330 and 312 s by this host's clock and 321 and 307 s by the guest's,
against the control's 492 and 448 s,
its peak was 6.227 and 6.143 GiB of `AnonPages`,
`MemAvailable` never fell below 8.426 and 8.385 GiB,
and the largest `rustc` was 6.327 and 6.241 GiB.
The steps:
create 72 s and 180 s over ten tries (run 2's first nine were refusals of the held name),
prepare 392 and 386 s,
the source push 13 and 11 s,
the build 330 and 312 s,
the arm 20 and 21 s,
destroy 31 and 34 s.
Both runs printed all thirteen claims.

**What the three figures say beside each other.**
The outside route's billed window is 0.611 to 0.744 of the control's,
and the bigger machine's is 0.630 to 0.649,
and the two intervals overlap,
so this round does not say which of those two is the shorter billed window.
It does say each is shorter than the control's by more than the control's own spread.
On the wall clock the outside route carries a wait the billed window never sees,
and that wait was 34 minutes in one run and nothing in the other:
two runs cannot price it,
and a round of twenty-two drivers asking for two slots is what
"On this route that wait is what building every driver on one machine costs" points at.
The outside route's build is also 2.2 to 2.5 times as fast as the guest's at the same work
(196 and 202 s against 492 and 448 s),
which is this machine's 32 processors against the guest's two,
and its peak is 9.3 GiB where the guest's is 6.2 GiB,
which is the compiler at four jobs rather than two.


## The job count on the bigger size

The rule is the proposal's:
the job count is the machine's memory,
less a reserve of 2.0 GiB for the rest of the guest and the page cache `MemAvailable` counts,
divided by what one job of this build takes,
and capped by the machine's virtual CPUs.

This driver's build takes one job's worth of memory for one compiling unit:
at the driver's own two jobs on `b3-8-flex` the build peaked at 6.198 and 6.069 GiB of `AnonPages`
and the largest single `rustc` held 6.177 and 6.004 GiB of that,
so a second compiler adds almost nothing and one job is about 6.2 GiB.
`b3-16-flex` reads 15,989,964 kB of `MemTotal` (15.25 GiB),
and 15.25 less 2.0 is 13.25 GiB,
which holds two jobs of 6.2 GiB and not three.
The machine's four virtual CPUs do not bind,
so the rule gives **two jobs**,
which is the job count the driver already fixes for `b3-8-flex`.

That is what the two runs of `inside-b3-16-flex` ran,
and their peaks,
6.227 and 6.143 GiB,
with `MemAvailable` never below 8.4 GiB,
say the estimate held:
the bigger machine leaves about 8.4 GiB free at the build's peak,
which is 6.4 GiB more than the rule's own reserve.
Whether a third job would fit is not measured:
a third and a fourth compiler of about 6.2 GiB each would need 12.4 GiB against the 8.4 GiB left,
so not at this build's unit size,
and a cheaper unit would need a build this round did not run.
What the bigger machine did buy is time:
the same two jobs finished in 321 and 307 s against 485 and 441 s on two vCPUs,
which is 1.4 to 1.5 times as fast and is a difference larger than the control's own 44 s spread.


## What the arms start, and whether a binary built outside starts that way

**What the driver's arm starts.**
The arm step is one `cargo nextest run`:

```text
cargo nextest run --locked --test native_binary --no-capture --status-level all --filterset "test(zfs_sanoid_coverage_guest)"
```

started in the crate's folder inside the guest,
after `PATH` is given the OpenZFS 2.4.4 `sbin` and `bin` and `LD_LIBRARY_PATH` its `lib`,
and with `CLI_GIT_ZFS_SANOID_GUEST` set to the guest's hostname and `CLI_GIT_ZFS_SANOID_POOL` to the pool's name.
`nextest` builds nothing here that the build step did not already build:
the same crate,
the same target folder,
the same flags.
It runs one test of 1,398 and the test binary prints the thirteen claims.

**Whether a binary built outside starts the way the arm starts it.**
For this driver,
yes,
and both outside runs did.
Four things have to hold,
and each is a reading of this round:

- the test's own name is what the filter matches.
  `nextest`'s `test(...)` is a substring of the full name `zfs_sanoid_coverage_guest::zfs_sanoid_coverage_guest`,
  and libtest's filter is the same substring.
  libtest's `--exact` is not:
  this round tried it once and the binary answered `running 0 tests ... 1398 filtered out`
  (`outside-standing-attempt-with-exact-filter-arm.log.txt`).
- the test's output reaches the log,
  which is `--nocapture` in place of `nextest`'s `--no-capture`.
- nothing the test bakes at compile time has to exist.
  The arm's file names no `env!("CARGO_MANIFEST_DIR")`,
  no `env!("CARGO_BIN_EXE_...")` and no `CARGO_TARGET_TMPDIR`;
  it starts `zfs`,
  `perl` and the two Sanoid programs from `PATH`,
  and writes its own fixture under `/home/sanoid-step-20-fixture`.
  So the binary built at the crate's path in the container ran at the same path in the guest,
  and the arm step printed `cargo is not on PATH in this guest`,
  which is a statement about that step's `PATH` and about no compiler running there.
- the guest still needs its `prepare`:
  the arm reads OpenZFS 2.4.4's userspace and both Sanoid releases,
  which the recipe installs.
  The outside route does not remove the preparation,
  and in this driver's window the preparation is the longest step on either route
  (777 and 640 s outside,
  857 and 784 s inside).

The one thing a driver with a test that reads `CARGO_MANIFEST_DIR`,
or that starts the wrapper through `CARGO_BIN_EXE_*`,
would need is the same crate path and that wrapper beside the test binary.
This round pushed both,
since `--tests` builds the wrapper too,
and `container-out-executables.txt` lists the five executables the container made.


## What each route stores for good and gives up

For each arm as this driver would run it every day,
not as this round's scripts ran it.

**`inside-standing` keeps nothing new.**
It is the driver as it stands.
What it gives up is the memory the compiler takes inside the machine:
6.2 GiB of `AnonPages` of a machine that reads 7.57 GiB,
with 0.94 GiB of `MemAvailable` left at the peak,
and the minutes the build takes out of the machine's billed window (492 and 448 s of 1,673 and 1,471).

**`outside-standing` would keep four things.**
An image,
`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
3.83 GB in this account's `podman` store,
which has to be built again whenever the pinned Rust,
the image's packages or the base image move.
A build path that runs `cargo zigbuild` at glibc 2.39 and packs the executables `cargo` reports,
which as the design stands is one helper every driver calls,
and which no commit carries yet.
A place in the two slots for the build on this machine,
which is what run 1's 34 minutes of waiting measures,
and which every driver's round would need.
And the way the arm starts:
for this driver,
the test binary at the path `cargo` reported,
with libtest's filter.
What it gives up:
the guest still runs the whole preparation,
so the machine's window loses the build and nothing else;
and the round's wall clock carries a wait for a slot that its billed window does not.

**`inside-b3-16-flex` keeps a size in every round's command.**
`MVM_OVH_FLAVOR=b3-16-flex` instead of `b3-8-flex`,
which is 0.179685 CAD an hour against 0.097985,
and two of a region's six cores instead of one.
Nothing in the driver changes:
the build runs with the same words at the job count the size gives it.
What it gives up:
twice the hour for a machine whose build is the same job count,
and it leaves 8.4 GiB of memory unused at the build's peak,
which is what the rule's 2.0 GiB reserve becomes on this size.
What it buys is the build's time,
321 and 307 s against 485 and 441 s,
and the preparation's,
392 and 386 s against 857 and 784 s,
which is not the build at all:
the same recipe step on four vCPUs instead of two takes less than half as long.


## What this round did not measure, and why

**The image build is not this round's.**
The tag stood when this round first looked for it,
put there by another round of the same measurement,
so this round paid no image build and cannot price one.
`shared-image-Image-build-skipped` and the page's own two CachyOS builds are what says what the image costs.

**The container build was never run at two jobs.**
No build was ended at its memory bound:
the two peaks,
9.323 and 9.267 GiB,
stay under the `--memory 10g` it is given,
so the fallback the brief asks for,
a second build at two jobs with both recorded,
was not needed
and would have been a build started to compare,
which this round does not do.

**No wait for room was needed.**
`mvm create` found one region whose instance quota was full and made the machine in the next region
that held it,
which its own line says,
so no create of this round was refused for room and no `wait-for-room` step exists.
What the round did wait for,
besides a slot,
is the provider's listing holding a name:
eleven times 90 s in `outside-standing` run 1 and nine times 90 s in `inside-b3-16-flex` run 2,
recorded as `wait-for-listing`.

**Two destroys reported a machine gone while it still stood.**
`yk-o1`'s machine of `2026-11-30T00:31:30-05:00` and `yk-l2`'s of `2026-11-30T03:31:04-05:00`
each had a destroy that read `destroyed and gone from the project's listing`,
and this round's own count read zero right after it,
and minutes later the provider listed the same name as `active` in the same size.
Each was destroyed again by name,
at `2026-11-30T01:53:35-05:00` and `2026-11-30T03:47:46-05:00`,
and the creates that had been refused for the held name then went through.
The cost of each is in the billed windows of the attempts that ran no arm.
This is a fact of this round and not a diagnosis:
nothing here says whether `mvm`,
the provider's delete call or the provider's listing is the one that disagreed.

**Two preparations stopped at the provider's 500.**
`outside-standing`'s attempt of `2026-11-30T00:22:38-05:00` and `inside-b3-16-flex`'s of
`2026-11-30T03:24:21-05:00` each ended at
`mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error`,
once in the toolchain step and once in the Sanoid install.
That is the same provider answer the proposal records for `fm-o3`,
and both machines were destroyed by name within seconds.

**Six machines ran no arm.**
Each is named with what stopped it,
each was destroyed by name,
and none of their windows is a reading:

- the name `yk-i1`,
  `2026-11-29T20:33:31-05:00`:
  the round's own `guest-facts` step ran `mvm` without the encrypted store's names and stopped after the preparation;
  destroyed at `20:34:43-05:00`;
- the name `yk-i1`,
  `2026-11-29T20:48:16-05:00`:
  the round's own pull of `/root/sanoid-coverage-build.log`
  was refused because that folder is not readable over `ssh` as the image's account;
  destroyed at `21:08:50-05:00`;
- the name `yk-o1`,
  `2026-11-29T21:48:52-05:00`:
  the round's own step that lists the container's
  executables stopped on one `cargo` reported for a build script's binary that the folder no longer held;
  destroyed at `22:04:19-05:00`;
- the name `yk-o1`,
  `2026-11-29T22:12:35-05:00`:
  the same step,
  from a script whose fix came after that process had read it;
  destroyed at `22:07:08-05:00`;
- the name `yk-o1`,
  `2026-11-30T00:22:50-05:00`:
  the provider's 500 above;
  destroyed at `00:31:30-05:00`,
  and it is the machine that stood again.
  The name `yk-l2` of `2026-11-30T03:24:21-05:00` is the other machine that stood again,
  so six machines in all ran no arm.

Two of those attempts' folders were removed by this round before it kept them,
so their own create and destroy lines are not in this folder:
the ones at `21:48:52` and `22:12:35`.
Everything else they leave,
the step lines in `steps.tsv` and the count of this round's machines in the listing right after their destroys,
is here.

**One arm of this round's own script ran the wrong filter once.**
`outside-standing`'s attempt of `2026-11-29T23:43:19-05:00` started the pushed binary with libtest's `--exact`,
which matched no test,
and its machine ran an arm that printed none of the claims.
Its destroy took the machine away and that window is not a reading;
its arm log is kept as `outside-standing-attempt-with-exact-filter-arm.log.txt`
because it is the line that says the filter is a substring.

**What this round did not time at all.**
The load this machine carried while the container built:
the reading is there for run 2,
whose build began at load 7.97 with 31.5 GB of `MemAvailable`,
and not for run 1,
whose arm began at load 5.39 with 24.3 GB available 34 minutes before its slot came.
`nproc` printed 4 in the scope this round ran in and `nproc --all` 32.
A one-job in-guest build:
the driver fixes two jobs,
and the rule's own figure is the build's own peak.


## The files in this folder

Every file but `README.md`,
`steps.tsv`,
`summary.tsv` and `verify-words.log` is one log,
named for the arm,
the run and what it holds.
`steps.tsv` and `summary.tsv` carry the brief's own columns.
`verify-words.log` holds this round's build script line by line against the driver's file.

The logs of one arm and run are:

- `<arm>-run<N>-create.log.txt`:
  the driver's own create step,
  its refusal or its answer;
- `<arm>-run<N>-mvm-create.log.txt`:
  `mvm`'s own lines for the create,
  which is where the size's line and the machine's billed start are;
- `<arm>-run<N>-guest-facts.log.txt`:
  the release,
  kernel,
  vCPUs,
  `MemTotal` and OpenZFS the machine answered;
- `<arm>-run<N>-prepare.log.txt`,
  `...-guest-prepare.log.txt`,
  `...-guest-toolchain.log.txt`:
  the recipe's preparation as this host saw it and as the guest printed it;
- `<arm>-run<N>-build-host.log.txt`,
  `...-guest-build-in-the-guest.log.txt`,
  `...-build-window-from-the-guest.log.txt`:
  the build step,
  `cargo`'s own log inside the guest,
  and the two instants the guest wrote around it;
- `<arm>-run<N>-guest-memory-samples.log.txt`:
  the sampler's own samples every five seconds;
- `<arm>-run<N>-arm-as-the-guest-printed-it.log.txt`:
  the driver's arm step,
  which prints the pulled arm log;
- `<arm>-run<N>-arm-as-the-host-pulled-it.log.txt` (`outside-standing` only):
  the arm the pushed binary ran,
  as the host pulled it back;
- `<arm>-run<N>-unpack-and-sha256.log.txt` (`outside-standing` only):
  what the unpack left at the crate path and the sha256 of the test binary;
- `<arm>-run<N>-destroy.log.txt`,
  `...-mvm-destroy.log.txt`:
  the destroy step and `mvm`'s own lines;
- `<arm>-run<N>-listing-counts.log.txt`:
  the counts this round read from the project's listing,
  with no name and no address in them;
- `<arm>-run<N>-host-load-before.log.txt`:
  this machine's load average and memory when the arm began;
- `<arm>-run<N>-container-build.log.txt`,
  `...-container-build-peak.log.txt`,
  `...-container-out-executables.log.txt`,
  `...-container-out-path.log.txt`,
  `...-slot-attempts.log.txt` (`outside-standing` only):
  the container's own `cargo` output,
  its `memory.peak`,
  the executables it reported with each one's size and sha256,
  the folder it wrote them in,
  and every try at a slot;
- `<arm>-run<N>-wait-<n>.log.txt`:
  one wait,
  either for room or for the listing to release a name.

The two runs of `inside-standing` have no `sampler-stop` log worth naming and no container log,
because that arm runs no container.
The `shared-image-*` files are the base image this repository's resolver answered,
the Containerfile this round would have built,
the note that it built nothing,
and what the standing image holds.
`outside-standing-attempt-with-exact-filter-arm.log.txt` is the one arm attempt that ran no test.

`region` is a step of this round's own and not of the driver's:
it read the region out of the create's line,
and the masking hides the value,
so its log holds `<region>`.


## The search for a billed run's traces

Every log in this folder was masked by one script of this round's own before it was written,
and the branch was searched again afterwards.
The masks are the classes the brief names:
an IPv4 address outside the private and documentation ranges (`<address>`),
an IPv6 address (`<ipv6 address>`),
a UUID (`<uuid>`),
32 hexadecimal digits in a row,
which is the project's own identifier (`<provider id>`),
a host name under the provider's own domain (`<provider host>`),
`SHA256:` material (`<sha256 fingerprint>`),
SSH key material (`<public key>` and `<private key>`),
`ephemeral-` and eight hexadecimal digits (`ephemeral-<id>`),
one region name (`<region>`),
and this round's own scratch and worktree paths.

The search of the branch,
run from the worktree's root:

```sh
# the added lines of the branch, the names of its new files, and its commit messages
git diff origin/main...HEAD | grep '^+' > /tmp/added.txt
git diff --name-only origin/main...HEAD > /tmp/newfiles.txt
git log --format=%B origin/main..HEAD > /tmp/messages.txt
```

and then,
over those three files and over every file of this folder:

```sh
grep -nE '([0-9]{1,3}\.){3}[0-9]{1,3}'            # IPv4 addresses
grep -nE '([0-9a-fA-F]{1,4}:){3,7}[0-9a-fA-F]{1,4}' # IPv6 addresses
grep -nEi '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}' # UUIDs
grep -nEi '[0-9a-f]{32}'                            # 32 hexadecimal digits
grep -nE '[A-Za-z0-9._-]+\.ovh'                    # the provider's domain
grep -nE 'SHA256:|ssh-(rsa|ed25519) |BEGIN [A-Z ]*PRIVATE KEY' # key material
grep -nE 'ephemeral-[0-9a-f]{8}'                    # a snapshot's suffix
```

What each pattern found,
over every file of this folder,
which is every line this branch adds:

- IPv4 addresses:
  none.
- IPv6 addresses:
  none.
- UUIDs:
  none.
- 32 hexadecimal digits as a whole word:
  none.
  (A 64-digit sha256 contains 32-digit runs,
  so the search is word-bounded;
  the digests themselves are evidence and stay in `container-out-executables.log.txt` and `unpack-and-sha256.log.txt`.)
- the provider's `.ovh` domain:
  none.
- `SHA256:` and SSH key material:
  two lines,
  both in this `README.md`,
  one naming the mask and one the search's own command.
  No key material and no fingerprint is in any log.
- `ephemeral-` and eight hexadecimal digits:
  none.

This folder names no machine that is alive:
the six readings' labels may stand because every machine is gone,
and the attempts' labels are named with the step that stopped them and say they are gone too.
The region is `<region>` everywhere,
and the address,
the identifiers,
the account and the project are masked classes in every log.
