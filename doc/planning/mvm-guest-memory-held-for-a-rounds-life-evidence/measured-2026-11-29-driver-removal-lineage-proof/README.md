# What a round of the removal-lineage-proof driver costs, inside, outside, and inside a bigger machine

Unapproved and non-final.
The owner declares completion.
This round was written by an agent,
and it reports what it ran,
what it read,
and what it did not measure.
It ranks nothing:
a round that ranks the routes from every measurement round's figures runs after this one.

A round of the `removal-lineage-proof` driver rents one machine on OVHcloud,
prepares it by the ZFS recipe,
builds the wrapper crate's test binaries,
runs one test suite of six arms in it,
and destroys it.
This round measured three ways of doing that on `b3-8-flex`,
the size guest rounds name,
and one of them on the next size up:

- `inside-standing`:
  the driver's own route today,
  the binaries built inside the rented machine;
- `outside-standing`:
  the same targets built in a CachyOS container on this machine while the rented machine is created and prepared,
  then pushed in and started directly;
- `inside-b3-16-flex`:
  the same in-guest build on `b3-16-flex`,
  at the job count that size gives this driver's build.

Each arm was run twice,
in the order `inside-standing`,
`outside-standing`,
`inside-b3-16-flex`,
and then the three again,
with one machine alive at a time.
The runs' own `steps.tsv` holds every step of every run,
and `summary.tsv` holds one line a run.

## The tree this round measured

The branch is this round's own,
made from `main`,
and every run of this round read the tree at `a0c31869265f010c620bb4e33804e44109d1d5d0`.

```text
# the branch this round's work is committed on
docs/git-policy-cli-guest-build-measurement-the-removal-lineage-proof-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size
```

The driver's own file is `package/git-policy/cli/e2e/removal-lineage-proof-guest.ts`,
its guest scripts are `package/git-policy/cli/e2e/removal-lineage-proof-guest-arm-scripts.ts`,
and the arm table it reads is `package/git-policy/cli/e2e/removal-lineage-proof-guest-arms-fixture.ts`.

The proposal page's line for this driver (`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`,
the list that begins "one line for each of the eighteen drivers") says it builds `--release --tests` with `--jobs 1`,
and that its arms are one `cargo nextest run --lib` and one on the test binary,
both with `--run-ignored all`.
Read against the files as they stand:

- the build is `cargo build --release --tests --locked --features test-only-switches --jobs 1`,
  which is the page's words with `--locked` and the feature flag named (`removal-lineage-proof-guest-arm-scripts.ts`,
  the last line of `buildScript`);
- the library arm is `cargo nextest run` on `--lib`,
  with `--run-ignored all`,
  `--no-capture`,
  `--no-fail-fast`,
  `--status-level pass` and a filterset of its five test names (`removal-lineage-proof-guest-arms-fixture.ts`,
  `armCommandLine`);
- the `native_binary` arm carries `--test native_binary` and **no** `--run-ignored all`,
  which is the one place the page's line is not the file:
  only the library branch of `armCommandLine` adds it.

The driver changed on `main` after this branch was made.
The tree that ran has six arms and 33 marker lines,
and `96e83fe5b5` added a seventh arm,
`the_removal_resume_guest_arms`,
which brings the table on `main` to seven arms and 39 marker lines.
These runs read the arm table of `a0c3186926`,
so the arm that was added afterwards is not one of the six this round measured,
and no line of it is in any arm log here.
Its build words did not change:
`96e83fe5b5` adds a pool,
its variables and one arm,
and the `cargo build` line and the two nextest invocations are the ones this round ran.

So this driver is one of the two the page names as building the library's test binary,
and its in-guest build's peak is the 6.9 to 7.3 GiB its own runs measured here,
not the lock driver's narrowed 3 GiB.

## The arms, and what each one does

### `inside-standing`

The driver's own steps,
one after another:
`create`,
`prepare`,
the source push,
the in-guest build of the driver's own words at the driver's own one job,
the two `cargo nextest run` invocations the driver's own arm script makes,
the pull of the arm log,
and `destroy`.
The build and the arm steps are the driver's own scripts,
each with one `date --iso-8601=seconds` line before it and a `trap` that writes one after it.
and the build step also runs a sampler in the guest:
`AnonPages`,
`MemAvailable`,
`SwapFree`,
`SwapTotal` and `MemTotal` from `/proc/meminfo` every two seconds,
which is the sampler the proposal page's evidence describes.
The driver's own words run inside it unchanged.

### `outside-standing`

The driver's own `create`,
`prepare` and `destroy`,
and between them:

- one snapshot of the worktree,
  the same tree the guest's own build unpacks;
- a container build of the driver's own build words at four jobs,
  in the CachyOS image the coordinating session's rounds share,
  aimed at the guest's glibc with `cargo zigbuild --target x86_64-unknown-linux-gnu.2.39`,
  at the driver's own crate path `/opt/removal-lineage-proof`;
- a source push and an artifacts push,
  the source tree and the five executables cargo reported,
  both unpacked at the driver's own crate path;
- the two pools the refusal arm builds in,
  made by the driver's own build-script lines,
  which this route does not otherwise run;
- the arms started from the pushed binaries directly,
  one libtest process a test,
  with the driver's own environment variables and its own marker checks;
- the pull and the `destroy`.

The container build is issued when the slot is held and **before** the machine's create,
so the wait for a slot is on this round's clock and never in the machine's billed window,
and the build runs while the machine is created and prepared.

### `inside-b3-16-flex`

The same as `inside-standing` on `b3-16-flex` (4 vCPUs,
16000 MiB,
50 GB of disk),
with one word changed in the driver's own build script:
the job count.
The page's rule for a larger size (`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`,
"A larger size,
building inside at more jobs") takes the one-job build's own peak,
leaves a reserve of 2.0 GiB for the rest of the guest,
and caps the result by the virtual CPUs.
With this driver's own peak from `inside-standing`'s first run,
7,258,924 KiB (6.92 GiB),
and the guest's own `MemTotal` of 15,989,964 KiB:

- `(15,989,964 - 2,097,152) / 7,258,924 = 1.91`,
  so memory holds one job;
- four virtual CPUs cap it at four;
- so the arm builds at `--jobs 1`,
  which is the driver's own word,
  and the build this arm runs is the control's build on a bigger machine.

The arithmetic is in `inside-b3-16-flex-1.job-count.txt` and `inside-b3-16-flex-2.job-count.txt`.
This is the one measurement the owner's correction said was never tried for this driver.
The correction is in that day's decision record,
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Where a guest round's test binaries are built:
not answered,
and corrected".
Its answer is that this driver's build gets no second job on `b3-16-flex`.

## The commands, as run

Each arm was one process of this round's own experiment script,
started in its own capped scope,
which is the only piece a reader cannot repeat from this folder:

```sh
# the repository root of the worktree, one arm
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=MemoryMax=6G --property=CPUQuota=200% --property=TasksMax=1024 \
  --property=IOWeight=1 --property=RuntimeMaxSec=14400 -- \
  mise exec -- node <this round's scratch>/scripts/run-arm.ts <this round's scratch>/configs/<arm>.json
```

and every step inside it is a command a reader can repeat alone:

```sh
# the machine's own steps, which are the ZFS recipe's
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex \
MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1 \
mise run //package/git-policy/cli:e2e:removal-lineage-proof -- create --name <name> --log-dir <log folder>
# the same task with `prepare` and with `destroy`, in that order around the rest of the round
```

```sh
# a guest command, a push and a pull, on the backend every guest of this round ran on
mvm --backend ovh exec <name> -- sudo --non-interactive -- sh -ec '<one shell-quoted script>'
mvm --backend ovh push <name> <host file> /mnt/shared/<name>
mvm --backend ovh pull <name> /mnt/shared/<name> <host file>
```

```sh
# the guest's own build, which is the driver's own script
cp /mnt/shared/subject.tar.gz /root/subject.tar.gz
rm --recursive --force /opt/removal-lineage-proof
mkdir --parents /opt/removal-lineage-proof
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/removal-lineage-proof
# the refusal arm's two pools, made from files, and then:
cd /opt/removal-lineage-proof/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
fallocate --length 6G /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile
cargo build --release --tests --locked --features test-only-switches --jobs 1
```

```sh
# the arms, inside, which are the driver's own two nextest invocations
cd /opt/removal-lineage-proof/package/git-policy/cli
cargo nextest run --release --locked --features test-only-switches --lib --run-ignored all \
  --no-capture --no-fail-fast --status-level pass \
  --filterset 'test(the_removal_lineage_guest_arms) | test(the_removal_destruction_guest_arms) | test(the_removal_completion_guest_arms) | test(the_cancel_command_guest_arms) | test(the_removal_finish_pass_guest_arms)'
cargo nextest run --release --locked --features test-only-switches --test native_binary \
  --no-capture --no-fail-fast --status-level pass --filterset 'test(zfs_removal_refusal_guest)'
```

```sh
# the container build of the outside arm, under one of the two slots the coordinating session made
flock --exclusive --nonblocking --conflict-exit-code 200 \
  /home/user/temp/agent/guest-build-measurement-of-2026-11-29-two-slots-for-container-builds-on-this-machine/slot-one \
  systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
    --property=MemoryMax=12G --property=CPUQuota=400% --property=TasksMax=2048 \
    --property=IOWeight=1 --property=RuntimeMaxSec=3600 -- \
    podman run --rm --cidfile <work>/container.cid --cpus 4 --memory 10g --pids-limit 4096 \
      --blkio-weight 10 --volume <work>:/work:rw --volume <crate>:/opt/removal-lineage-proof:rw \
      --workdir /work localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 sh -ec '<the following>'
```

```sh
# inside that container, at the driver's own crate path
. /etc/os-release; ldd --version | head --lines=1; nproc; free
cd /opt/removal-lineage-proof/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
cargo zigbuild --release --tests --locked --features test-only-switches --jobs 4 \
  --target x86_64-unknown-linux-gnu.2.39 --message-format=json-render-diagnostics \
  > /work/cargo.json 2> /work/cargo.err
jq --raw-output 'select(.reason=="compiler-artifact") | .executable // empty' /work/cargo.json | sort --unique
```

```sh
# the arms, outside, which is the start the driver does not have
cd /opt/removal-lineage-proof/package/git-policy/cli
./target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/<hash>/out/git_policy_cli-<hash> \
  --include-ignored --nocapture '<one arm name>'
./target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash> \
  --include-ignored --nocapture 'zfs_removal_refusal_guest::zfs_removal_refusal_guest'
```

The container image is `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
built by another round of this measurement before this one took a slot,
so this round built no image:
it found the tag standing at 2026-11-29T21:41-05:00 and used it.
Its base is `docker.io/cachyos/cachyos-v4:latest`,
the image this repository's resolver picks for this machine's CPU,
with the ZFS recipe's pinned Rust 1.100.0 and the image's own `zig` and `cargo-zigbuild`.

## The runs

Every time here is this host's clock (`date --iso-8601=seconds`).
A guest's own step line is the guest's clock,
which read UTC on this backend,
so a guest line and a host line are the same instant written two ways.

### `inside-standing`, run 1

Made from 2026-11-29T20:43:51-05:00 (the create) to 2026-11-29T21:24:32-05:00 (the destroy returning),
which is 2441 s of billed window,
or 40.7 minutes,
on `yj-rlp-i1`.

- the create:
  71.489 s;
- the guest's facts,
  read before its preparation:
  9.875 s;
- the preparation:
  656.412 s;
- the source push:
  15.235 s;
- the build:
  1541.016 s by this host's clock and 1501 s by the guest's own two clock lines,
  with cargo reading "Finished `release` profile [optimized] target(s) in 25m 00s";
- the arms:
  78.697 s by this host's clock and 7 s by the guest's,
  with nextest's two summaries reading:

  ```text
  # the control's two nextest summaries, 2026-11-29T21:22:01-05:00
  Summary [   3.776s] 5 tests run: 5 passed, 11632 skipped
  Summary [   2.259s] 1 test run: 1 passed, 1397 skipped
  ```
- the pull:
  31.400 s;
- the destroy:
  29.863 s.

The guest's four facts,
as the machine and the create answered them:

- its size,
  as the create's own line printed it:
  `b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk)`;
- its image,
  which is the create line's `image Ubuntu 24.04`;
- its kernel:
  `6.8.0-136-generic`;
- its OpenZFS:
  `zfs-kmod-2.4.4-1`,
  read from `/sys/module/zfs/version`.
  This run's facts step was written with `lsb_release`,
  which printed nothing before the preparation,
  so this one guest's release line is the create's own word and not the guest's;
  every later run reads `/etc/os-release` and gives `Ubuntu 24.04.4 LTS`.

The guest's own memory,
from 749 samples through the build:

- `MemTotal` 7,937,932 KiB (7.57 GiB);
- `AnonPages` at its highest 7,258,924 KiB (6.92 GiB);
- `MemAvailable` at its lowest 177,884 KiB (0.17 GiB);
- its swap file of 6 GiB,
  which the driver's own build step makes,
  was written to:
  `SwapTotal - SwapFree` reached 260,340 KiB (0.25 GiB).

All 33 marker lines of the six arms were read in the pulled arm log,
no line began with `SKIPPED`,
and the two nextest summaries name 5 tests and 1 test run and passing.

### `outside-standing`, run 1

Made from 2026-11-30T01:50:52-05:00 (the create) to 2026-11-30T02:05:16-05:00 (the destroy returning),
which is 864 s of billed window,
or 14.4 minutes,
on `yj-rlp-o1`.
Its wall clock,
from the first slot attempt at 2026-11-29T01:29:45-05:00,
spans 2131 s,
of which the wait for a slot is 1262.918 s.

- the snapshot of the worktree:
  2.334 s;
- the wait for a slot,
  ended when the build's own first act wrote its marker:
  1262.918 s;
- the create:
  72.796 s;
- the guest's facts:
  6.876 s;
- the preparation:
  665.477 s;
- the container build,
  issued at the moment the slot was held and before the create:
  383.163 s,
  of which cargo reads "Finished `release` profile [optimized] target(s) in 6m 14s";
- the source push:
  10.315 s;
- the artifacts push,
  5 executables and one wrapper:
  14.216 s;
- the place:
  7.650 s;
- the arms:
  23.978 s by this host's clock and 6 s by the guest's,
  six libtest runs,
  `1 passed` each,
  with the refusal arm reading `finished in 2.22s`;
- the pull:
  29.164 s;
- the destroy:
  33.424 s.

The build outlasted the create and the preparation by nothing:
the container ended at 2026-11-30T01:57:11-05:00 and the preparation at 02:03:17,
so the machine paid for no part of the build.
The container's own `memory.peak` read 10,651,504,640 bytes (9.92 GiB),
which is 99.2 percent of the `--memory 10g` bound it ran under.

The guest's four facts:
the create's own line printed the same `b3-8-flex` size line as the control's,
the guest answered `Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
and `zfs-2.4.4-1` from `zfs version` beside `zfs-kmod-2.4.4-1`.

All 33 marker lines were read in the pulled arm log,
no line began with `SKIPPED`,
the six libtest runs each printed `1 passed`,
and no compiler ran in the guest:
the arms started the pushed binaries,
whose only shared libraries are the guest's own.

### `inside-b3-16-flex`, run 1

Made from 2026-11-30T02:31:01-05:00 (the create) to 2026-11-30T03:05:54-05:00 (the destroy returning),
which is 2093 s of billed window,
or 34.9 minutes,
on `yj-rlp-l1`,
at `--jobs 1`:

- the create:
  64.120 s;
- the guest's facts:
  5.864 s;
- the preparation:
  377.688 s,
  against the control's 656.412 s on two cores;
- the source push:
  10.889 s;
- the build:
  1509.098 s by this host's clock and 1465 s by the guest's own lines,
  with cargo reading "Finished `release` profile [optimized] target(s) in 24m 24s";
- the arms:
  58.321 s by this host's clock and 7 s by the guest's,
  with `5 tests run: 5 passed, 11632 skipped` and `1 test run: 1 passed, 1397 skipped`;
- the pull:
  38.270 s;
- the destroy:
  23.676 s.

The guest's four facts:
the same size line's twin,
`b3-16-flex` (4 vCPUs,
16000 MiB,
50 GB of disk),
`Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
`zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`.

Its own memory,
from 731 samples through the build:

- `MemTotal` 15,989,964 KiB (15.25 GiB);
- `AnonPages` at its highest 7,457,868 KiB (7.11 GiB),
  0.19 GiB more than the control's;
- `MemAvailable` never below 7,951,800 KiB (7.58 GiB);
- its swap file was never written to.

All 33 marker lines were read,
no `SKIPPED` line was read,
and both summaries name passing.

### `inside-standing`, run 2

Made from 2026-11-30T03:12:12-05:00 to 2026-11-30T03:54:52-05:00,
which is 2560 s of billed window,
or 42.7 minutes,
on `yj-rlp-i2`:

- the create:
  138.474 s;
- the guest's facts:
  5.748 s;
- the preparation:
  657.820 s;
- the source push:
  11.291 s;
- the build:
  1623.600 s by this host's clock and 1582 s by the guest's,
  with cargo reading "Finished `release` profile [optimized] target(s) in 26m 21s";
- the arms:
  59.755 s by this host's clock and 8 s by the guest's,
  with `5 tests run: 5 passed, 11632 skipped` and `1 test run: 1 passed, 1397 skipped`;
- the pull:
  30.121 s;
- the destroy:
  26.526 s.

The guest answered `Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
`MemTotal` 7,937,936 KiB,
and OpenZFS `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`.

Its own memory,
from 788 samples through the build:
`AnonPages` at its highest 7,266,492 KiB (6.93 GiB),
`MemAvailable` at its lowest 194,980 KiB (0.19 GiB),
and 199,308 KiB of its swap file written to.
All 33 marker lines were read and no line began with `SKIPPED`.

### `outside-standing`, run 2

Made from 2026-11-30T04:08:37-05:00 (the create) to 2026-11-30T04:23:42-05:00 (the destroy returning),
which is 905 s of billed window,
or 15.1 minutes,
on `yj-rlp-o2`.
Its wall clock,
from its first slot attempt at 2026-11-30T04:08:10-05:00,
spans 932 s,
and its wait for a slot was 21.917 s,
because a slot was free when it asked:

- the snapshot:
  2.461 s;
- the wait for a slot:
  21.917 s;
- the create:
  82.524 s;
- the guest's facts:
  10.600 s,
  which ended 1 because the provider answered a 500 on the instance read,
  so this machine's release is the create line's `image Ubuntu 24.04` and its kernel is the recipe's own reading;
- the preparation:
  662.025 s;
- the container build:
  407.593 s,
  with cargo reading "Finished `release` profile [optimized] target(s) in 6m 38s";
- the source push:
  12.753 s;
- the artifacts push:
  17.649 s;
- the place:
  11.394 s;
- the arms:
  28.957 s by this host's clock and 6 s by the guest's,
  six libtest runs with the refusal arm reading `finished in 2.21s`;
- the pull:
  40.124 s;
- the destroy:
  39.269 s.

The container ended at 2026-11-30T04:15:19-05:00 and the preparation at 04:21:12,
so the machine paid for none of the build.
The container's own `memory.peak` read 10,603,958,272 bytes (9.88 GiB),
98.8 percent of its bound.
The guest answered OpenZFS `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`,
and the recipe's own step answered kernel `6.8.0-136-generic`.
All 33 marker lines were read and no line began with `SKIPPED`.

### `inside-b3-16-flex`, run 2

Made from 2026-11-30T04:33:44-05:00 to 2026-11-30T05:10:42-05:00,
which is 2218 s of billed window,
or 37.0 minutes,
on `yj-rlp-l2`,
at `--jobs 1`,
which the second control run's own peak of 7,266,492 KiB also gives:

- the create:
  85.984 s;
- the guest's facts:
  11.805 s;
- the preparation:
  395.770 s;
- the source push:
  15.934 s;
- the build:
  1579.668 s by this host's clock and 1525 s by the guest's,
  with cargo reading "Finished `release` profile [optimized] target(s) in 25m 23s";
- the arms:
  43.539 s by this host's clock and 6 s by the guest's,
  with `5 tests run: 5 passed, 11632 skipped` and `1 test run: 1 passed, 1397 skipped`;
- the pull:
  39.266 s;
- the destroy:
  38.691 s.

The guest answered `Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
`MemTotal` 15,989,964 KiB,
`zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`.
Its own memory,
from 761 samples:
`AnonPages` at its highest 7,440,828 KiB (7.10 GiB),
`MemAvailable` never below 7,939,880 KiB (7.57 GiB),
and no swap written to.
All 33 marker lines were read and no line began with `SKIPPED`.

## What the driver's arms start, and whether a binary built outside can be started that way

The driver's arms are two words a shell runs (`removal-lineage-proof-guest-arm-scripts.ts`,
`armScript`):

- `cargo nextest run --release --locked --features test-only-switches --lib --run-ignored all
  - -no-capture --no-fail-fast --status-level pass --filterset '<five test names joined by |>'`;
- `cargo nextest run --release --locked --features test-only-switches --test native_binary
  - -no-capture --no-fail-fast --status-level pass --filterset 'test(zfs_removal_refusal_guest)'`.

As the driver stands,
neither can start a binary built outside the guest:

- both are `cargo nextest run`,
  and nextest asks cargo for the target it is told to run,
  which needs a `target` folder whose fingerprints match the guest's sources;
  a pushed binary is in that folder but carries no cargo metadata from the guest's own build,
  so cargo builds the target again,
  which is the compile the outside route removes;
- the container writes its artifacts under `target/x86_64-unknown-linux-gnu/release/`,
  because `cargo zigbuild --target` names the triple in the path,
  and the arm's cargo words name no `--target-dir`,
  so cargo would look in `target/release/` and find nothing;
- an `--archive-file` start,
  which nextest offers,
  refuses every cargo option the driver's words carry (`--release`,
  `--locked`,
  `--features`,
  `--lib`,
  `--test`).

So the outside arm started the binaries directly instead,
which is a start the driver does not have:
one libtest process a test,
`--include-ignored` for nextest's `--run-ignored all`,
`--nocapture` for its `--no-capture`,
and the driver's own five test names and one refusal test name as libtest's filter.
That start was measured three times before this round,
by the proposal page's own rounds:
the lock driver on `d2-4` and twice on `b3-8-flex`,
and it needs two changes a driver does not have:
the binary's path from the container's own report,
and the arm's two words replaced by that path.
None of those changes is made by this round,
and no file of any package changed.

## What each route stores for good and gives up

One entry a route,
for the driver as it would run it every day.

### `inside-standing`

- **What it keeps:**
  nothing new.
  The driver's own words,
  the recipe's preparation,
  and the size every guest round names.
- **What it gives up:**
  the build's 25 minutes on a two-core machine,
  which is 63 percent of its billed window,
  and every minute of it inside the window the machine bills for.

### `outside-standing`

- **What it keeps:**
  the image,
  one tag on this machine's `podman` store (`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
  about 2.4 GB),
  which every round of the measurement shares and which nothing updates;
  the two slot files and the `flock` that serialises builds against them,
  which is the coordinating session's own coordination and not a package's;
  and,
  in a driver that took this route,
  a helper that builds in the container and pushes its artifacts,
  the arm's two words replaced by the pushed binaries' own paths,
  and one more pushed file in the guest.
- **What it gives up:**
  the build leaves the rented machine and lands on this one,
  where it takes 4 CPUs and 9.9 GiB of memory for 383 s and must wait for a slot:
  1262.918 s of wait in this run,
  which is 59 percent of the arm's clock;
  nextest's filterset language,
  its one process a test,
  its status levels and its slow-timeout;
  the cargo words the driver's arm carries;
  and the guarantee that a cached build is reused,
  since every round builds the crate again in a fresh container.

### `inside-b3-16-flex`

- **What it keeps:**
  the size named in the round's own task command or brief,
  one value,
  and nothing else.
- **What it gives up:**
  the smaller size's price and its places in a region's quota:
  a `b3-16-flex` machine takes 16000 of a 25000 MiB region's memory,
  where three `b3-8-flex` machines fit,
  and,
  for this driver,
  nothing else,
  because its build gets no second job,
  and its billed window falls only by the preparation's 279 s and the build's 32 s.

## The attempts that measured nothing, and why

Five attempts stopped before an arm ran.
Each one's steps are in `attempts.steps.tsv`,
and each is a defect of this round's own scripts or a refusal of the provider:

- the first `outside-standing` attempt,
  2026-11-29T22:11:41-05:00 to 22:27:02-05:00:
  its container build ended 47.2 s in,
  because the container's own script removed the folder it was given as a mount point,
  and the container answered so:

```text
# the container build's own refusal, 2026-11-29T22:12:24-05:00
rm: cannot remove '/opt/removal-lineage-proof': Device or resource busy
```
Its wait for a slot was 1573 s and its machine was destroyed.
- the second,
  2026-11-29T22:29:21-05:00 to 23:02:27-05:00:
  every guest command of the outside arm's place and arm steps ran without its quoting,
  so the guest's `sh -ec` ran `set` alone and printed the environment,
  which the log holds as the `sudo` environment listing.
  `mvm exec` joins its words with single spaces (`package/mvm/cli/src/index-parsers-cmds.ts`,
  `execCmd`),
  so a multi-line script reaches the guest only as one quoted word.
  Its container build was the round's first whole one,
  1119.5 s and 9.84 GiB at its peak,
  and the machine was destroyed.
- the third,
  2026-11-30T00:01:35-05:00 to 00:48:16-05:00:
  three creates in a row were refused by the provider,
  one reaching `ERROR` and two answered with 500s on the instance read,
  and the recipe's own removal of the third left the machine alive:
  this round destroyed `yj-rlp-o1` by name at 00:47:41-05:00 and the listing showed none at 00:48:16-05:00.
  Its container build succeeded in 386.6 s.
- the fourth,
  2026-11-30T00:48:37-05:00 to 01:19:53-05:00:
  the place step's own closing `ls` was written relative to a folder the guest was not in,
  and the step failed on its own check after the artifacts were unpacked.
  Its container build was 372.8 s at 9.84 GiB.
- the `inside-b3-16-flex` attempt of 02:10:13-05:00 to 02:20:00-05:00:
  this round's own guard refused a job count of one,
  which is the count the page's rule gives this driver,
  so no build ran.

A wait for room was never recorded:
no create of this round met a region's quota,
and every region but the first held the sizes this round named.

## What this round did not measure, and why

- A build of this driver on `b3-16-flex` at more than one job.
  The page's rule gives one job because one `rustc` of this crate's library test binary takes 6.92 GiB,
  and two of them plus the 2 GiB reserve do not fit the size's 15.25 GiB.
  A round that wanted to know what two jobs would do would have to break that rule,
  and it would have to fit two compilers of 6.92 GiB in 13.15 GiB,
  which is 0.69 GiB short.
- The wider build the page calls "one build for every driver".
  Nothing here builds it.
- A kept machine and a kept preparation.
  Both are the page's other routes and neither was part of this round's arms.
- The build at more than four jobs in the container.
  The coordinating session's pick is four jobs under `--memory 10g`,
  and this driver's build peaked at 9.92 GiB of that bound in one run and 9.5 and 9.84 in two others,
  so a fifth job had nowhere to go.
- The money a route costs.
  The owner's rule puts minutes first and rented money does not weigh against it,
  and this round gave no price.
- The container's peak as anything but `memory.peak`.
  That figure counts page cache where a guest's `AnonPages` does not,
  so the two are set side by side as what each machine held and never as one quantity.
- A second run of every arm.
  See "The six runs side by side" for which were made.

## What each file is

- `steps.tsv`:
  one line a step of the six runs,
  its columns as the brief names them;
- `attempts.steps.tsv`:
  one line a step of the attempts that ran no arm,
  with the attempt's label in the first column,
  and the same columns after it;
- `summary.tsv`:
  one line a run,
  its billed window,
  its wall clock,
  its build's seconds and peak,
  whether its arms printed every line they print,
  and its two ratios beside the control run made nearest to it in time;
- `peaks.tsv`:
  the peaks each guest's own samples hold,
  with the sample count and the `MemTotal` it read;
- `<arm>-<run>.guest-facts.txt`:
  the release,
  kernel,
  vCPU count,
  `MemTotal` and root filesystem the machine answered;
- `<arm>-<run>.guest-zfs-version.txt`:
  the OpenZFS user space's version and the loaded module's;
- `<arm>-<run>.create-line.txt`:
  the create's own two lines,
  the size it made and the machine it made,
  with the region replaced by a placeholder;
- `<arm>-<run>.guest-build.log.txt`:
  the guest's own build log,
  its swap file,
  its two clock lines,
  cargo's own lines and its "Finished";
- `<arm>-<run>.guest-step-windows.txt`:
  the two clock lines the guest wrote around its build and its arms;
- `<arm>-<run>.guest-meminfo-samples.log.txt`:
  the guest's `/proc/meminfo` every two seconds through the build;
- `<arm>-<run>.arm.log.txt`:
  the pulled arm log the driver's own reading reads;
- `<arm>-<run>.container-build.log.txt` and `.container-build.peak.txt`:
  the container's own run,
  its epochs,
  its duration,
  its `memory.peak` and the artifact lines the container printed;
- `<arm>-<run>.job-count.txt`:
  the arithmetic that gave `inside-b3-16-flex` its job count;
- `<arm>-<run>.listing-after-destroy.txt`:
  two counts taken from the project's listing once the run's machine was gone,
  the count of all its lines and the count of lines beginning with this round's own prefix,
  beside a first line saying that no listing's lines are kept;

The identifiers a log collected on the way are masked:
artifact checksums to their first eight digits,
and nextest run ids,
unit invocation ids,
container ids and one filesystem UUID to a placeholder,
so the folder carries what the machines did without a value nobody needs.

Every log in this folder is named `.log.txt`,
because this repository's `.gitignore` ignores `*.log`,
and a log that ends that way would never be committed.

## The six runs side by side

Every figure below is in `summary.tsv`.
The control of each line is the `inside-standing` run made nearest to it in time,
and each control's own ratios say `1`.

- `inside-standing` run 1:
  2441 s of billed window,
  build 1541.016 s at 7,258,924 KiB of `AnonPages`;
- `inside-standing` run 2:
  2560 s of billed window,
  build 1623.600 s at 7,266,492 KiB.
  The two controls spread 119 s,
  which is 4.9 percent of the smaller window,
  and their peaks spread 7,568 KiB,
  which is 0.1 percent.
- `outside-standing` run 1:
  0.338 of its control's billed window and 0.832 of its wall clock,
  864 s and 2131 s,
  with a 383.163 s container build at 10,401,860 KiB and 1262.918 s of wait for a slot;
- `outside-standing` run 2:
  0.354 of its control's billed window and 0.364 of its wall clock,
  905 s and 932 s,
  with a 407.593 s container build at 10,355,428 KiB and 21.917 s of wait for a slot;
- `inside-b3-16-flex` run 1:
  0.818 of its control's billed window and wall clock,
  2093 s,
  with a 1509.098 s build at 7,457,868 KiB;
- `inside-b3-16-flex` run 2:
  0.866 of its control's billed window and wall clock,
  2218 s,
  with a 1579.668 s build at 7,440,828 KiB.

So the outside route's billed window is 0.34 to 0.35 of the control's,
against controls that spread 4.9 percent,
and its wall clock is 0.36 to 0.83,
which is the slot wait and nothing else:
the two runs asked for a slot at different times and one waited 21.917 s where the other waited 1262.918 s.
The bigger size's billed window is 0.82 to 0.87 of the control's,
a saving of 348 and 342 s on the two runs,
of which 279 and 262 s is the preparation and 32 and 44 s the build.
No figure here separates the build's own seconds by job count,
because both sizes built at one job:
the difference between the two sizes' builds is smaller than the spread of the two controls' own builds,
which is 82.6 s.

## The listings this round kept

The coordinating session's rule of 2026-11-30 is that no committed file holds the label of a machine that is alive,
whichever round rented it.
Nothing in this folder holds a listing's lines:
each `<arm>-<run>.listing-after-destroy.txt` holds two counts and a line saying that no listing's lines are kept,
and the count of lines beginning with this round's own prefix is zero in all six.
The listing logs this round kept in its scratch folder were rewritten in place,
each to this round's own prefix's lines,
with a first line saying it was filtered,
before this round ended.

Every machine of this round was destroyed by the name it was given,
and its label is in this folder only as a destroyed machine's label.
The labels `yj-rlp-i1`,
`yj-rlp-o1`,
`yj-rlp-l1`,
`yj-rlp-i2`,
`yj-rlp-o2` and `yj-rlp-l2` were each used once,
except `yj-rlp-o1`,
which the four failed outside attempts also used,
each of them destroyed before the next asked for it.
No machine of this round stands,
and no further create is planned;
a later run that made one would take a label no machine of this round has had.

## What this round was not

It was not a review,
it ranks nothing,
and it changed no file of any package:
the only files this branch adds are this folder's.
A round that ranks the routes from every round's figures runs after it,
and the owner declares this work complete or not.
