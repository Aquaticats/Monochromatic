# The slot-state driver's round with its build inside, outside, and inside a bigger machine

Unapproved and non-final.
This folder is one measurement round's evidence,
written by an agent.
The owner declares the work complete.

## What this round measured, and what it is not

The proposal `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md` asks what a guest round costs,
in minutes on the clock,
with the wrapper's test binaries built inside the rented machine,
built in a container on this machine while the machine is created and prepared,
and built inside a bigger rented machine.
The owner's correction of 2026-11-29
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Where a guest round's test binaries are built:
not answered,
and corrected") said the earlier round "didn't even try allocating bigger machines on OVH"
and that the rule "implied penalizing non-concurrency".
Two consequences carry into this round,
open to the owner's veto:
bigger machines are measured,
and every driver is measured at once rather than one driver at a time.

This round is one of eighteen that measured one driver each.
It measured the `slot-state-and-move-refusal` driver
(`package/git-policy/cli/e2e/slot-state-and-move-refusal-guest.ts`) in three arms,
each twice,
in the brief's order:

- `inside-standing`:
  the driver's own steps on a `b3-8-flex` machine,
  the driver's own build of its one test target inside the guest at its own two jobs,
  then the driver's own arm;
- `outside-standing`:
  the same target built in a container on this machine while the machine was created and prepared,
  pushed in,
  and the arm started from the pushed binary at the path the container reported;
- `inside-b3-16-flex`:
  the same build inside a `b3-16-flex` machine at four jobs,
  which is the job count that size gives this build by the rule of the proposal's part "A larger size,
  building inside at more jobs".

One machine was alive at a time.
It is not a ranking of the routes and it recommends nothing:
a round that ranks the routes from every round's figures runs after this one.
It changed no source file — no driver,
no `mvm`,
no package.
Its own scripts are an experiment of this round and lived in its scratch folder;
every command is written out below so a reader can repeat an arm without them.

## The tree this round read

The worktree was made from `main` at `a0c3186926` (`2026-11-29T19:34:16-05:00`).
The driver it measured is blob `c674808f3e` of `package/git-policy/cli/e2e/slot-state-and-move-refusal-guest.ts`,
and its build is blob `95bc6c7d71` of `package/git-policy/cli/e2e/slot-state-guest-build.ts`.
`origin/main` was `ca5413de6c` when the round ended,
and each commit of this branch names the commit of its own branch it was made on.

## The driver as it stands, against the page's read of it

The proposal's part "A guest build's job count,
and one set of guest steps" and its list that begins "one line for each of the eighteen drivers" read `main` at `9e13d87bbd`.
Against the file as it stands,
three things hold and one differs.

They hold:

- the crate path is the page's,
  `/opt/git-policy-cli-slot-state` (`e2e/slot-state-guest-build.ts:23`,
  `CRATE_DIR`);
- the build words are the page's,
  `cargo build --release --test native_binary --locked --features test-only-switches -j 2`
  (`e2e/slot-state-guest-build.ts:102`),
  the driver's own two jobs and no cap besides;
- the arm's own command is the page's,
  `cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture
  --status-level all --filterset "test(zfs_slot_state_guest)"`
  (`e2e/slot-state-and-move-refusal-guest.ts:244`).

What differs is where those words live and what the arm must print.
The build moved out of the driver into `e2e/slot-state-guest-build.ts`,
whose header says the driver's arm reads the paths from there so neither file names one twice.
The driver now expects 21 marker lines (`:76`),
among them the pair `REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands`
and `REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone`;
`package/git-policy/cli/e2e/README.md`,
"The slot-state arm",
records the single line the older list held and that the arm's removal assertion changed in `b5fda7dced`.

The driver has no `--guest-image` flag — its flags are the step word,
`--name`,
`--log-dir` and `--keep-guest` — so the image is the recipe's own default for the backend,
the catalogue's `Ubuntu 24.04`
(`package/git-policy/cli/e2e/README.md`,
"The backend a guest driver drives"),
and this round could not name another.

## What each arm's arm starts, and what stops a pushed binary from being started that way

The driver's own arm line is `cargo nextest run ...` (`:244`),
which is a compiler and nextest inside the guest:
the recipe's `prepare` installs Rust 1.100.0 and `cargo-nextest` 0.9.152 there,
and `cargo nextest run --release --test native_binary` builds whatever its target directory does not already hold,
at the fingerprints it computes.
So **as the driver stands,
a binary built on another machine cannot be started by the arm's own command**:
nextest would rebuild that target in the guest,
the pushed file sitting under a target directory whose fingerprints name another compiler and another target triple,
and the arm would carry the inside build anyway.
nextest's own answer for a build made elsewhere is `cargo nextest archive`,
which the proposal's part "The container build at more jobs" prices and this round did not run.

What the design does,
and what this round's outside arm ran,
is the test binary itself by the path the container's `cargo` reported:

```sh
# inside the guest, at the crate path the container built
/opt/git-policy-cli-slot-state/target/x86_64-unknown-linux-gnu/release/deps/native_binary-<hash> \
  --nocapture --test-threads=1 zfs_slot_state_guest
```

with the driver's own four variables and its own marker checks unchanged.
Two facts of this crate make that start work:

- the test binary names its wrapper at a path baked in at compile time
  (`env!("CARGO_BIN_EXE_monochromatic-git-policy-cli")`,
  `package/git-policy/cli/src/native/binary/binary_support_installed_name.rs:35`),
  so the wrapper the container built must sit where that text names it,
  which is why two artifacts are pushed and not one;
- `env!("CARGO_MANIFEST_DIR")` is the crate path,
  so the source tree must be at the same absolute path in the guest as in the container,
  which is the driver's own `/opt/git-policy-cli-slot-state`.


## The commands, as they were run

Every round ran from this worktree with two words in front,
the size and the regions being the create's own reading:

```sh
# the environment every command of every round was started with
export MVM_BACKEND=ovh
export MVM_OVH_FLAVOR=b3-8-flex            # b3-16-flex for the bigger arm
export MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1
```

Those eight are the other regions in the order `mise run //package/mvm/cli:run -- --backend ovh update` printed them;
the first region in that order,
the only one whose quota holds the 8 and 16 vCPU sizes six rounds beside this one measured,
is left out on purpose.

The driver's three guest steps are the ones its `create`,
`prepare` and `destroy` run,
and this round drove them through the driver's own helper
(`package/git-policy/cli/bin/mvm-guest-recipe-step.ts`) so that each step's start and end could be timed:

```sh
# what the driver's create, prepare and destroy run, once each and in that order
node package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts create \
  --backend ovh --name <name> --log-dir <the round's log folder>
node package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts prepare \
  --backend ovh --name <name> --log-dir <the round's log folder>
node package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts destroy \
  --backend ovh --name <name> --log-dir <the round's log folder>
```

A reader repeating one round by hand drives the same steps through the driver's own task:

```sh
# the same three steps, through the driver's own task
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run //package/git-policy/cli:e2e:zfs-slot-state -- \
  create --name <name> --log-dir <the round's log folder>
```

The source tree reached the guest as one archive,
exactly as the driver's own `run` step sends it:

```sh
# the snapshot and the push; the snapshot's list is the container gate's own
tar --create --gzip --file <log folder>/subject.tar.gz --exclude=target --directory <log folder>/snapshot .
mvm --backend ovh push <name> <log folder>/subject.tar.gz /mnt/shared/subject.tar.gz
```

**The build inside the guest** (`inside-standing`,
and `inside-b3-16-flex` with `-j 4` instead of `-j 2`).
The driver's own script is what `e2e/slot-state-guest-build.ts` builds,
written to `<log folder>/slot-state-crate-build.log.step.sh`,
pushed beside its launcher and started detached,
as the driver's own build step does:

```sh
# the driver's own build script, started as the driver starts it
mvm --backend ovh exec <name> -- sudo --non-interactive -- sh /mnt/shared/slot-state-crate-build.log.launch.sh
```

Its own words inside the guest,
from that file:

```sh
set -eu
if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi
rm --recursive --force /opt/git-policy-cli-slot-state
mkdir --parents /opt/git-policy-cli-slot-state
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/git-policy-cli-slot-state
mkdir --parents /home/git-policy-cli-slot-state-fixture
if ! /opt/openzfs-2.4.4/sbin/zpool list -H -o name git-policy-cli-slot-state > /dev/null 2>&1; then
  truncate --size 1G /home/git-policy-cli-slot-state-fixture/pool.img
  /opt/openzfs-2.4.4/sbin/zpool create -f -O mountpoint=none git-policy-cli-slot-state \
    /home/git-policy-cli-slot-state-fixture/pool.img
fi
mkdir --parents /root/slot-state-checkout
cd /opt/git-policy-cli-slot-state/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
cargo build --release --test native_binary --locked --features test-only-switches -j 2 > /root/slot-state-build.log 2>&1
tail --lines=3 /root/slot-state-build.log
```

**The arm**,
in every arm of the round,
is the driver's own script (`slot-state-and-move-refusal-guest.ts`,
`:236` to `:255`),
with its four variables,
its `cargo nextest` line and its 21 marker checks,
and in the outside arm the same script with the one line replaced by the pushed binary:

```sh
# inside-standing and inside-b3-16-flex: the driver's own arm line
cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture \
  --status-level all --filterset "test(zfs_slot_state_guest)"
# outside-standing: the same arm, started from the binary the container built
/opt/git-policy-cli-slot-state/target/x86_64-unknown-linux-gnu/release/deps/native_binary-<hash> \
  --nocapture --test-threads=1 zfs_slot_state_guest
```

**The container build** (`outside-standing`).
One slot first,
then the machine's create,
then this command,
which holds the slot for its whole life:

```sh
# the build, as the slot file's own command; the image stood in the store
flock --exclusive --nonblocking --conflict-exit-code 200 \
  /home/user/temp/agent/guest-build-measurement-of-2026-11-29-two-slots-for-container-builds-on-this-machine/slot-<one|two> \
  sh <log folder>/container/container-build.sh
# and what that shell runs
systemd-run --user --scope --slice=agent-work.slice --quiet --expand-environment=no \
  --property=MemoryMax=40G --property=CPUQuota=400% --property=TasksMax=2048 \
  --property=IOWeight=1 --property=RuntimeMaxSec=3600 \
  podman run --rm --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
    --volume <log folder>/snapshot:/src:ro --volume <log folder>/container/out:/out:rw \
    localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 /bin/bash -lc '<the container script>'
```

The container's own script,
which is the driver's build words with `cargo zigbuild` aimed at the guest's glibc:

```sh
set -euo pipefail
export PATH=/root/.cargo/bin:$PATH
cp --archive /src/. /opt/git-policy-cli-slot-state/
cd /opt/git-policy-cli-slot-state/package/git-policy/cli
cargo zigbuild --release --test native_binary --locked --features test-only-switches --jobs 4 \
  --target x86_64-unknown-linux-gnu.2.39
```

and its two artifacts left in the crate's own target directory,
packed and pushed:

```sh
tar --create --gzip --file /out/artifacts.tar.gz <wrapper> <test binary>
mvm --backend ovh push <name> <log folder>/container/out/artifacts.tar.gz /mnt/shared/artifacts.tar.gz
```

## What the arms came to

Every figure below is one run,
read from `steps.tsv` and `summary.tsv` in this folder,
and every step's own start and end are there.

**`inside-standing`,
run 1** (machine `yn-ss-inside-1b`,
a `b3-8-flex`,
2026-11-29T23:23:22-05:00 to 23:46:24-05:00):

- the create 75 s,
  the guest's facts 5 s,
  the preparation 645 s,
  the OpenZFS read 6 s,
  the sampler's start 10 s,
  the snapshot and the source push 1 s and 13 s,
  the crate build 544 s by this host's clock and 552 s by the guest's,
  the sampler's pull 10 s,
  the arm 11 s by this host's clock and 18 s by the guest's,
  the arm log's pull 7 s,
  and the destroy 21 s;
- the billed window 1,382 s (23.0 minutes),
  which is also the arm's whole wall time,
  because this arm waited for nothing;
- the guest's `cargo` ended the build in `8m 15s`;
- inside the build the guest's own samples read `AnonPages` 2,793,052 kB (2.66 GiB) at its peak and
  `MemAvailable` never below 4,642,240 kB (4.43 GiB) of a `MemTotal` of 7,937,928 kB;
- the arm passed:
  1 test run,
  1 passed,
  1,397 skipped,
  the test's own `finished in 4.16s`,
  and every one of the 21 marker lines the driver expects was found in the pulled log.

**`inside-standing`,
run 2** (machine `yn-ss-inside-2`,
a `b3-8-flex`,
2026-11-30T03:24:44-05:00 to 03:48:34-05:00):

- the create 98 s,
  the facts 6 s,
  the preparation 652 s,
  the OpenZFS read 8 s,
  the sampler's start 13 s,
  the snapshot and the source push 2 s and 19 s,
  the crate build 532 s by this host's clock and 539 s by the guest's,
  the sampler's pull 8 s,
  the arm 13 s by this host's clock and 19 s by the guest's,
  the pull 10 s,
  and the destroy 30 s;
- the billed window 1,430 s (23.8 minutes),
  and the same wall time;
- the guest's `cargo` ended the build in `8m 22s`;
- the build's peak `AnonPages` 2,751,232 kB (2.62 GiB),
  with `MemAvailable` never below 4,689,724 kB (4.47 GiB);
- the arm passed,
  with the 21 marker lines and a test of its own that read `finished in 4.25s`.

**`outside-standing`,
run 1** (machine `yn-ss-outside-1i`,
a `b3-8-flex`,
2026-11-30T04:32:58-05:00 to 04:56:28-05:00):

- the wait for a slot 482 s (8.0 minutes),
  the create 98 s,
  the facts 11 s,
  the preparation 649 s,
  the OpenZFS read 9 s,
  the sampler's start 21 s,
  the source push 22 s,
  the wait for the container build 0 s,
  the artifacts push 13 s,
  the unpack at the crate path 8 s,
  the pool 7 s,
  the arm 12 s by this host's clock and 21 s by the guest's,
  the arm log's pull 9 s,
  and the destroy 37 s;
- the billed window 928 s (15.5 minutes),
  and the arm's whole wall time 1,411 s (23.5 minutes),
  the difference being the wait for a slot,
  which stood before the machine existed;
- the container build's own clock asked inside itself:
  2026-11-30T09:38:59Z to 09:42:44Z,
  which is 225 s,
  with `cargo`'s own line reading `Finished ... in 3m 42s`;
- its own `memory.peak`:
  4,284,293,120 bytes (3.99 GiB);
- the host's clock on the build's own command:
  it returned 810 s after the guard that waited for the first sign of progress,
  which is 585 s after the container's last clock line,
  so this machine's `podman` spent that much of the slot taking the container down on a host whose load read
  13.32 before the build and 4.62 after it,
  with 21.6 GiB and 25.9 GiB of memory available;
- the two files it built,
  as the container reported them:
  the wrapper 32,544,144 bytes,
  sha256 `ccf342d1...`,
  `GLIBC_2.39`,
  and the test binary 18,367,544 bytes,
  sha256 `97ddb3d2...`,
  `GLIBC_2.39`,
  the second under `.../release/build/monochromatic-git-policy-cli/8d0a31310c210d49/out/`,
  which is where this crate's test target lands;
- the arm passed:
  1 test run,
  1 passed,
  1,397 skipped,
  `finished in 4.01s`,
  and every one of the 21 marker lines,
  from the pushed binary,
  with no compiler started by it.

**`outside-standing`,
run 2** (machine `yn-ss-outside-2`,
a `b3-8-flex`,
2026-11-30T04:58:32-05:00 to 05:23:38-05:00):

- the wait for a slot 541 s (9.0 minutes),
  the create 99 s,
  the facts 9 s,
  the preparation 659 s,
  the OpenZFS read 11 s,
  the sampler's start 22 s,
  the source push 23 s,
  the wait for the container build 0 s,
  the artifacts push 16 s,
  the unpack 10 s,
  the pool 9 s,
  the arm 14 s by this host's clock and 24 s by the guest's,
  the sampler's pull 11 s,
  the arm log's pull 11 s,
  and the destroy 39 s;
- the billed window 965 s (16.1 minutes),
  and the arm's whole wall time 1,507 s (25.1 minutes);
- the container build's own clock:
  2026-11-30T10:05:32Z to 10:09:03Z,
  which is 211 s;
- its own `memory.peak`:
  4,186,591,232 bytes (3.90 GiB);
- the host's clock on the build's command:
  823 s,
  so 612 s of it came after the container's last line,
  on a host whose load read 6.79 before the build and 5.98 after it,
  with 32.7 GiB and 29.3 GiB available;
- the arm passed with the same 21 marker lines and a test of its own that read `finished in 4.17s`.

The first outside run's guest samples were not pulled:
the round's own outside arm pulled them from the second run on,
so this folder holds `guest-memory.log.txt` for `outside-standing` run 2 alone,
and the outside arm's peak is the container's own `memory.peak` in both runs.

**`inside-b3-16-flex`,
run 1** (machine `yn-ss-big-1b`,
a `b3-16-flex`,
2026-11-30T01:45:15-05:00 to 02:02:30-05:00):

- the create 87 s,
  the facts 7 s,
  the preparation 439 s,
  the OpenZFS read 5 s,
  the sampler's start 14 s,
  the snapshot and the source push 1 s and 13 s,
  the crate build 381 s by this host's clock and 390 s by the guest's,
  the sampler's pull 8 s,
  the arm 12 s by this host's clock and 18 s by the guest's,
  the pull 10 s,
  and the destroy 24 s;
- the billed window 1,035 s (17.3 minutes),
  and the same wall time;
- the guest's `cargo` ended the build in `5m 34s`;
- inside the build the guest's samples read `AnonPages` 3,022,536 kB (2.88 GiB) at its peak and
  `MemAvailable` never below 12,354,112 kB (11.78 GiB) of a `MemTotal` of 15,989,956 kB;
- the arm passed,
  with the same 21 marker lines and its test's own `finished in 4.47s`.

**`inside-b3-16-flex`,
run 2** (machine `yn-ss-big-2`,
a `b3-16-flex`,
2026-11-30T03:50:30-05:00 to 04:04:46-05:00):

- the create 85 s,
  the facts 9 s,
  the preparation 384 s,
  the OpenZFS read 6 s,
  the sampler's start 12 s,
  the snapshot and the source push 1 s and 15 s,
  the crate build 340 s by this host's clock and 348 s by the guest's,
  the sampler's pull 12 s,
  the arm 10 s by this host's clock and 16 s by the guest's,
  the pull 10 s,
  and the destroy 33 s;
- the billed window 950 s (15.8 minutes),
  and the same wall time;
- the guest's `cargo` ended the build in `5m 0s`;
- the build's peak `AnonPages` 2,934,824 kB (2.80 GiB),
  with `MemAvailable` never below 12,339,500 kB (11.77 GiB);
- the arm passed,
  with the 21 marker lines and a test of its own that read `finished in 4.26s`.

### The job count the bigger size gave this build

The rule of the proposal's part "A larger size,
building inside at more jobs" divides the size's memory,
less a two-GiB reserve for the rest of the guest,
by the one-job build's own peak,
and caps the answer at the machine's virtual CPUs.
This round did not measure this driver's build at one job.
It read the rule with the two-job peak this round measured instead (2,793,052 kB,
2.66 GiB),
which is an upper bound on the one-job peak and so a lower bound on the job count the memory allows:
(15.25 GiB of `MemTotal` less the 2.0 GiB reserve) divided by 2.66 GiB is 4.98,
which is four jobs,
and four is also the size's virtual CPU count.
For any one-job peak below 3.31 GiB the memory term alone still gives four or more,
so the answer is four jobs either way.
The arm's own samples show it was right:
at four jobs the build reached 2.88 and 2.80 GiB of the machine's 15.25 GiB
and left 11.78 and 11.77 GiB available.

## The six lines, side by side

Each line is one run,
and each ratio is against the `inside-standing` run made nearest before it in time,
which is its own line for the two controls:

- `inside-standing` run 1:
  billed 1,382 s,
  wall 1,382 s,
  build 552 s by the guest's clock,
  the build's peak `AnonPages` 2,793,052 kB,
  the arm passed,
  the ratio 1;
- `outside-standing` run 1:
  billed 928 s,
  wall 1,411 s,
  build 225 s by the container's own clock,
  its peak 4,183,880 kB of cgroup memory,
  the arm passed,
  the billed ratio 0.671 and the wall ratio 1.021;
- `inside-b3-16-flex` run 1:
  billed 1,035 s,
  wall 1,035 s,
  build 390 s by the guest's clock,
  the peak `AnonPages` 3,022,536 kB,
  the arm passed,
  the billed ratio 0.749 and the wall ratio 0.749;
- `inside-standing` run 2:
  billed 1,430 s,
  wall 1,430 s,
  build 539 s,
  the peak 2,751,232 kB,
  the arm passed,
  the ratio 1;
- `outside-standing` run 2:
  billed 965 s,
  wall 1,507 s,
  build 211 s,
  its peak 4,088,468 kB,
  the arm passed,
  the billed ratio 0.675 and the wall ratio 1.054;
- `inside-b3-16-flex` run 2:
  billed 950 s,
  wall 950 s,
  build 348 s,
  the peak 2,934,824 kB,
  the arm passed,
  the billed ratio 0.664 and the wall ratio 0.664.

`summary.tsv` in this folder is that list in the brief's own columns.

## What the spreads allow, and what the ratios are worth

The two runs of each arm were made in the same hours,
and their own spread is the smallest difference this round can call a difference:

- the controls spread 48 s of billed window (1,382 and 1,430,
  which is 3.4 percent),
  13 s of build (552 and 539,
  2.4 percent) and 41,820 kB of build peak (2,793,052 and 2,751,232,
  1.5 percent);
- the outside runs spread 37 s of billed window (928 and 965,
  4.0 percent),
  14 s of container build (225 and 211,
  6.2 percent) and 95,412 kB of cgroup peak (4,183,880 and 4,088,468,
  2.3 percent);
- the bigger size's runs spread 85 s of billed window (1,035 and 950,
  8.9 percent),
  42 s of build (390 and 348,
  12.1 percent) and 88,712 kB of peak (3,022,536 and 2,934,824,
  2.9 percent).

Against those spreads:

- the outside route's billed window is 0.671 and 0.675 of the control's,
  a saving of about a third of the machine's clock,
  and both runs sit below the controls' own low end;
- the bigger size's billed window is 0.749 and 0.664,
  a saving of a quarter to a third,
  and its spread (8.9 percent) is wider than the gap between its two ratios;
- the outside route's wall time is 1.021 and 1.054 of the control's,
  which is the wait for a slot beside a machine that bills for less:
  with twenty-two rounds asking for two slots,
  a round that waits more than about 7 minutes is on the clock longer than the control was,
  and both runs did.

No figure here is a ranking:
the round that ranks the routes from every round's figures runs after this one,
and the same hours are the only control this round has.

## What the routes' own steps were worth, in these hours

The preparation is the same work on every arm and the longest step after the build:
645 s and 652 s on the two `b3-8-flex` controls,
649 s and 659 s on the outside arm's two machines,
and 439 s and 384 s on the two `b3-16-flex` machines.
So the bigger size's preparation alone is worth 3.4 and 4.5 minutes of the two windows,
and its build,
at four jobs instead of two,
2.7 and 3.2 minutes more.

The container build's compiling is 225 s and 211 s in the same hours,
against the control's 552 s and 539 s of guest compiling at two jobs.
That is a ratio of 0.41 and 0.39,
but the two sides ran on different machines:
the container on this host's four `--cpus`,
the control on the rented machine's two vCPUs,
so the ratio says what these two routes did in these hours and not what a job count is worth.

## What each route would keep and give up, run every day as the driver stands

**Inside on the size rounds name (`inside-standing`).**
Kept:
nothing.
It is the driver as it stands:
one mise task,
one size named in the environment (`MVM_OVH_FLAVOR=b3-8-flex`),
and the build inside the guest at the job count the driver's own file fixes.
Given up:
the machine bills through the build,
which is the longest step after the preparation,
and a driver whose build outgrows its guest has to change its own job count or take a bigger size.

**Outside (`outside-standing`).**
Kept:
a container image
(`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` here),
a build helper that knows each driver's crate path,
target and features,
somewhere to keep the artifacts between the build and the push,
a slot that bounds how many such builds run at once,
a size named in the environment,
and a change to the driver:
its arm has to start the pushed binary instead of running `cargo nextest`,
and its build step has to stop building in the guest.
Given up:
the guest's own compile is gone,
so a change to the crate's source reaches a guest only after a container build;
the artifacts sit under the container's target triple,
so anything that names `target/release/<binary>` has to name that directory instead;
and the route puts a compile on this machine,
which competes with whatever else this machine is doing
(each outside round's `container-facts.txt` records the load and free memory when its build ran).

**Inside on a bigger size (`inside-b3-16-flex`).**
Kept:
nothing but the size named in the environment — unless the job count is to change,
in which case it keeps a per-driver script or a change to the driver's file,
because a driver's build step fixes its job count and this arm ran the driver's own words with only the number changed.
Given up:
the bigger machine's hour,
and a preparation that runs on that machine's four vCPUs instead of two
(its own saving,
not a cost).

## What was not measured, and why

- The driver's build at one job inside a guest of either size.
  The one-job peak is what the proposal's job-count rule divides the bigger size by;
  the derivation this round used instead is stated in the part on `inside-b3-16-flex` below.
- Any size between or above these two.
- The `cargo nextest archive` route.
- A guest that runs no compiler at all:
  the recipe's `prepare` installs Rust and `cargo-nextest` on every arm,
  and removing that is a change to the ZFS binding's recipe,
  another package's to make.
- The container image's own build:
  the tag `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` stood in this account's `podman` store when
  this round first held a slot,
  so this round used it and built no image.
## The four facts of every machine this round made

Every machine booted the same image and the same kernel,
and every one that reached the reading was prepared to the same OpenZFS:

- the image:
  the catalogue's `Ubuntu 24.04`,
  which every machine answered as `Ubuntu 24.04.4 LTS`;
- the kernel:
  `6.8.0-136-generic`,
  which every machine answered to `uname --kernel-release`;
- the OpenZFS:
  `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`,
  read from `/opt/openzfs-2.4.4/sbin/zfs version` after the preparation on the four machines that ran an arm;
- the size,
  as the create's own line printed it:
  `b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per
  hour` for the four `b3-8-flex` machines that ran an arm,
  and `b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory, which OVHcloud lists as 16 GiB, 50 GB of disk), 0.179685
  CAD per hour` for the two `b3-16-flex` machines.

Inside them `MemTotal` read 7,937,928 and 7,937,924 kB on the two controls,
7,937,936 kB on both outside machines,
and 15,989,956 and 15,989,964 kB on the two `b3-16-flex` machines.

## What each file in this folder is

- `README.md`:
  this file.
- `steps.tsv`:
  one line a step,
  in the brief's nine columns,
  with `read-from` saying whether this host's clock or the guest's own log timed it.
  The steps named `guest-facts`,
  `guest-openzfs`,
  `sampler-start`,
  `sampler-pull`,
  `source-snapshot`,
  `wait-for-container-build`,
  `unpack-at-crate-path` and `pool` are this round's own,
  and this list explains them:
  they are the machine's own facts,
  the OpenZFS reading,
  the memory sampler's start and its pull,
  the snapshot the guest and the container both build from,
  the wait for a container build that outlasts the preparation,
  the unpack of the container's two files at the crate path,
  and the pool the arm's clone lives on.
- `summary.tsv`:
  one line an arm and run,
  in the brief's eleven columns,
  with `build-seconds` read from the build's own clock (the guest's for an in-guest build,
  the container's own for a container build)
  and `build-peak-kib` from the guest's `AnonPages` peak inside the build's window,
  or the container's own `memory.peak` for the outside arm.
- `peaks.tsv`:
  those peaks with their windows and sample counts,
  read from the sample files beside them.
- `checks-of-the-tables.txt`:
  what this round's own check script printed when it read the two tables back.
- `search-of-the-branch.txt`:
  what the trace search printed,
  with its counts.
- `listing-of-my-machines.txt`:
  the project's listing after the last destroy,
  filtered to this round's own labels,
  with this round's machine count and every machine's count as bare numbers.
- `<arm>-run-<n>-guest-facts.txt`:
  what the machine answered about itself,
  the create's line that named its size with any address masked,
  and the OpenZFS the preparation built.
- `<arm>-run-<n>-guest-memory.log.txt`:
  the machine's own `/proc/meminfo`,
  sampled every five seconds by this round's sampler.
- `<arm>-run-<n>-crate-build.log.txt`:
  the guest's own log of the driver's build,
  ending with the status line the host reads.
- `<arm>-run-<n>-arm.log.txt`:
  the arm's own log as the host pulled it back,
  which is what the driver's marker checks and this round's own check read.
- `<arm>-run-<n>-arm-step.log.txt`:
  the arm step's whole output,
  the driver's own marker checks included.
- `<arm>-run-<n>-arm-check.txt`:
  this round's reading of the arm log:
  how many marker lines were expected,
  how many were missing,
  and whether a line beginning `SKIPPED` stood in it.
- `<arm>-run-<n>-create.log.txt`,
  `<arm>-run-<n>-destroy.log.txt`:
  `mvm`'s own lines for the create and the destroy,
  with any address and the provider's own instance identifiers masked.
- `outside-standing-run-<n>-container-build.log.txt`:
  the container build's own output,
  its first and last clock lines,
  its `cargo` line and the artifacts it reported;
  the middle of the compiler's lines is elided and the file says so.
- `outside-standing-run-<n>-container-facts.txt`:
  the image,
  the job count,
  the container's `memory.peak`,
  the host's load and free memory when the build ran,
  and the artifact lines.
Every file whose name ends `.log` in other folders of this evidence directory is named `.log.txt` here,
because the repository ignores `*.log` and a log that never reached the commit is no evidence.

- `outside-standing-run-<n>-artifacts.txt`:

  the two files the container built,
  their sizes,
  sha256 digests,
  glibc floors,
  and the paths they hold.

## The checks

- A script of this round's own read `steps.tsv` and `summary.tsv` back and checked every line's columns and each
  `seconds` against its own start and end;
  its output is `checks-of-the-tables.txt`,
  which ends `steps.tsv: 55 lines, every column filled; 0 lines whose seconds disagree with their start and end`
  and `summary.tsv: 6 lines, every column filled`.
- The repository's linter ran over this file with no finding on it:
  `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint <this file>` printed nothing.
- `pandoc --from=gfm --to=html5` rendered this file,
  and it was read as rendered:
  its headings,
  code fences and lists come out as written.
- `git status --short` and `git diff --name-only origin/main...HEAD` name nothing outside this folder.
- The branch was searched for a billed run's traces with the script whose output is `search-of-the-branch.txt`:
  every count is `0` over 184 added lines,
  one added file and four commits.
- `listing-of-my-machines.txt` holds no machine of this round after the last destroy:
  0 of this round's,
  and the count of every machine in the project at that moment beside it.
