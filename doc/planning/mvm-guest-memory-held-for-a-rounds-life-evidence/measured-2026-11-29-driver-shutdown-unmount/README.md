# The shutdown-unmount driver's build inside, outside, and on a bigger machine

Unapproved and non-final.
An agent wrote this round,
and the owner declares it complete.
It reports what six rented machines measured on the night of 2026-11-29,
what the round did not measure,
and what each route would store for good.

The question is the proposal's
(`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`,
"Should the crate's test binaries be built outside the guest?"):
what the round of the `shutdown-unmount` driver costs with its build inside the rented machine,
with its build in a container on this host,
and inside on the next flexible size up,
measured beside each other in the same hours.

## The tree and the branch

- the worktree:
  `pi-guest-build-measurement-the-shutdown-unmount-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
  made from `main`;
- the commit every arm of this round measured,
  and the branch's own commit when the round started:
  `a0c31869265f010c620bb4e33804e44109d1d5d0`
  (`git rev-parse HEAD` at 2026-11-29T22:32:46-05:00);
- no file of any package's source is changed by this round,
  so the driver,
  the recipe and the `mvm` this round ran are the tree's own.

## What the driver does, and what its arms start

`package/git-policy/cli/e2e/shutdown-unmount-guest.ts` runs one `mvm` guest's whole
life through the ZFS binding's recipe
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`):
`create`,
`prepare` (OpenZFS 2.4.4,
the Rust toolchain,
`cargo-nextest`),
a source push,
a file-backed pool,
a build,
one arm,
and `destroy`.

The build is `e2e/shutdown-unmount-guest-scripts.ts`'s `buildScript()`:
it unpacks the pushed tree at `/opt/shutdown-unmount-pass`,
adds a 6 GiB swap file,
and runs the driver's own words at `/opt/shutdown-unmount-pass/package/git-policy/cli`
with `CARGO_TARGET_DIR=/opt/shutdown-unmount-target`:

```sh
# /opt/shutdown-unmount-pass/package/git-policy/cli, inside the guest
cargo build --release --tests --locked --features test-only-switches --jobs 1
```

The arm is `armScript()`,
one `nextest` run:

```sh
# /opt/shutdown-unmount-pass/package/git-policy/cli, inside the guest
cargo nextest run --release --locked --features test-only-switches --test native_binary \
  --no-capture --status-level fail --filterset "test(the_shutdown_unmount_guest_arm)"
```

and the driver then reads the pulled `shutdown-unmount-arm.log` for the nine
`SHUTDOWN-UNMOUNT` lines and refuses a `SKIPPED` line
(`EXPECTED_MARKERS`,
`bin/mvm-guest-arm-log.ts`).

Two things the page's part "How many builds,
and with what job count" says of this driver hold against the file as it stands:
it builds `--release --tests` with `--jobs 1`,
and its arm is one `cargo nextest run` on the test binary.
This round found one thing that list does not say:
**the arm cannot pass on the OVHcloud backend as the driver stands**.
`armEnvironmentLines` gives `CLI_GIT_ZFS_SHUTDOWN_UNMOUNT_GUEST` the `mvm` name
(`ym-in1`),
and the arm compares it with the guest's own `/etc/hostname`
(`src/native/binary/binary_zfs_shutdown_unmount_guest_tests.rs`,
`guest()`):

```text
thread 'zfs_shutdown_unmount_guest::the_shutdown_unmount_guest_arm' panicked at
src/native/binary/binary_zfs_shutdown_unmount_guest_tests.rs:123:5:
assertion `left == right` failed: this arm runs only in the guest ym-in1
  left: "mvm-ym-in1"
 right: "ym-in1"
```

An OVHcloud instance answers `mvm-<name>` as its hostname
(`package/git-policy/cli/bin/mvm-guest-backend.ts`,
`GUEST_BACKENDS.ovh.hostnameOf`),
so the driver's own `all` step on `ovh` fails at that assertion before the arm does anything.
That is a defect of the driver on this backend,
and this round changes no source file:
every arm here hands that one variable the value the backend module derives
(`mvm-<name>`),
which is the only value the round changes,
and the arm then runs and prints its markers.
A driver run as it stands is `MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run
//package/git-policy/cli:e2e:shutdown-unmount -- all --name <guest> --log-dir <dir>`,
and it fails at the line above.
The round's own first attempt did exactly that and its log is kept
(`aborted-inside-standing-run1-driver-name/`).

## The three arms

- `inside-standing`:
  today's route,
  the driver's steps on `b3-8-flex` (2 vCPUs,
  8000 MiB,
  50 GB),
  the build inside at the driver's own `--jobs 1`.
  This is the control.
- `outside-standing`:
  the same target set built by `cargo zigbuild` in a container on this host at `--jobs 4`,
  pushed into a `b3-8-flex`,
  and the arm started from the pushed `native_binary` test binary with the driver's own four variables,
  libtest's own filter,
  and no compiler in the guest.
- `inside-b3-16-flex`:
  the build inside a `b3-16-flex` (4 vCPUs,
  16000 MiB,
  50 GB),
  at the job count that size gives this build by the page's rule
  (the one-job build's own peak,
  a 2.0 GiB reserve,
  capped by the virtual CPUs).
  The one-job build peaked at `AnonPages` 7,238,428 KiB (6.90 GiB) in `inside-standing-run1`,
  and `b3-16-flex` reads 15,989,964 KiB of `MemTotal`
  (15.25 GiB),
  so `(15.25 - 2.0) / 6.90` is 1.9 and the machine's four virtual CPUs cap nothing:
  **this build gets one job on the bigger machine too**.
  It is started by a script of the round's own that runs the driver's build words
  with `--jobs 1` changed to `--jobs 1` and nothing else,
  which is to say the words are unchanged and only the machine differs.
  That is what the owner's correction said was never tried for this driver,
  and the answer for this driver is that the bigger size cannot give it more compilers:
  one `rustc` of this target set is 6.90 GiB,
  and only one fits beside the reserve.

## The commands, as they were run

Every guest command ran from the worktree,
in this order:

```sh
# the project's own quota read, before the first create, and the size listing
mise run //package/mvm/cli:run -- --backend ovh update
mise run //package/mvm/cli:run -- --backend ovh sizes --vcpus 2 --memory 8
mise run //package/mvm/cli:run -- --backend ovh sizes --vcpus 4 --memory 16
```

Each arm ran one command,
under a scope of its own:

```sh
systemd-run --user --scope --slice=agent-work.slice \
  --property=MemoryMax=8G --property=CPUQuota=400% --property=TasksMax=2048 \
  --property=IOWeight=1 --property=RuntimeMaxSec=10800 --expand-environment=no \
  -- run-arm.sh <arm> <run> <jobs>
```

where `run-arm.sh` sets the backend,
the size and the regions and then runs the arm's own script through `mise exec`,
which is what hands a command in this worktree the five OVHcloud names:

```sh
export MVM_BACKEND=ovh
export MVM_OVH_REGIONS=<the eight regions after the first one `update` prints, in its order>
export MVM_OVH_FLAVOR=b3-8-flex      # or b3-16-flex for the bigger arm
mise exec -- node experiment.ts <arm> <run> --jobs <n>
```

The first region in `update`'s order is left out because it is the only region whose
quota holds the 8 and 16 vCPU sizes six rounds beside this one measure;
`mvm` walks the rest in the order given.
No committed file names a region:
every create and listing log is masked to `<region>` (`The masked copies` below).

The arm's own script is not committed,
because a helper for this route does not exist on `main` and this round builds none for good.
What it does,
step for step,
is the driver's own calls plus the container build,
and a reader repeats it with the driver's own task for the inside arms:

```sh
# the inside arms, without this round's scripts: the driver's own steps
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run \
  //package/git-policy/cli:e2e:shutdown-unmount -- all --name <guest> --log-dir <dir>
```

and,
for the outside arm,
with these commands,
each of which the round ran through the driver's own helpers (`mvm push`,
`mvm exec`,
`mvm pull`) rather than by hand:

```sh
# 1. the snapshot the container builds from, at the path the driver bakes
#    (the driver's own `copyWrapperSnapshot`, package/git-policy/cli/bin/native-wrapper-snapshot.ts)
# 2. the container build, while holding one of the two slot files
flock --exclusive --nonblocking --conflict-exit-code 200 \
  /home/user/temp/agent/guest-build-measurement-of-2026-11-29-two-slots-for-container-builds-on-this-machine/slot-one \
  systemd-run --user --scope --slice=agent-work.slice --property=MemoryMax=18G \
    --property=CPUQuota=500% --property=TasksMax=4096 --property=IOWeight=1 \
    --property=RuntimeMaxSec=14400 --expand-environment=no -- \
    podman run --rm --interactive --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
      --volume <snapshot>:/opt/shutdown-unmount-pass:ro \
      --volume <output>/target:/opt/shutdown-unmount-target:rw \
      --volume <output>:/out:rw \
      localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 bash /out/container-inner.sh

# the container's own command, which /out/container-inner.sh holds
export PATH=/root/.cargo/bin:$PATH
cd /opt/shutdown-unmount-pass/package/git-policy/cli
export CARGO_TARGET_DIR=/opt/shutdown-unmount-target
cargo zigbuild --release --tests --locked --features test-only-switches --jobs 4 \
  --target x86_64-unknown-linux-gnu.2.39 \
  --message-format=json-render-diagnostics > /out/cargo-messages.json 2> /out/cargo-progress.txt
cat /sys/fs/cgroup/memory.peak

# 3. the artifacts, at their paths under the driver's own target folder
tar --create --gzip --file artifacts.tar.gz --directory <output>/target <the executables, relative>
mvm --backend ovh push <guest> artifacts.tar.gz /mnt/shared/artifacts.tar.gz
mvm --backend ovh exec <guest> -- sudo --non-interactive -- sh -ec \
  'mkdir --parents /opt/shutdown-unmount-target && tar --extract --gzip \
   --file /mnt/shared/artifacts.tar.gz --directory /opt/shutdown-unmount-target'

# 4. the arm from the pushed binary, with the driver's own four variables
CLI_GIT_ZFS_SHUTDOWN_UNMOUNT_GUEST=mvm-<guest> \
CLI_GIT_ZFS_SWEEP_POOL=zfsshutdownunmount \
CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin \
CLI_GIT_ZFS_SWEEP_CHECKOUT=/home/shutdown-unmount/checkout \
  <the pushed native_binary> --nocapture --test-threads 1 the_shutdown_unmount_guest_arm
```

The image is the one another round of the same night built and left standing,
`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`
(CachyOS,
Rust 1.100.0,
zig 0.17.1,
`cargo-zigbuild`,
glibc 2.44,
aimed at the guest's 2.39),
so this round ran no image build and has no `image-build` line:
it found the tag standing and used it.

## The sampler, and the guest's own peak

Each guest ran a sampler of this round's own for its whole life,
started detached through the driver's `startDetachedGuestScript` and left in `/mnt/shared/guest-memory.log`:

```sh
while :; do
  printf "epoch=%s " "$(date +%s)"
  awk '/^(AnonPages|MemAvailable|SwapFree|SwapTotal|MemTotal):/ {printf "%s=%s ", $1, $2}' /proc/meminfo
  printf "\n"
  sleep 5
done
```

A sample carries the guest's own Unix second,
so the build's window is the host clock's own `build` epoch interval and no clock offset is guessed.
The peak in this README is the highest `AnonPages` inside that window
(`peaks.ts` read the file;
its output is in each run's folder).

The build's and the arm's own clock lines come from two `date` lines the round's script
printed before and after the driver's script on the guest's clock,
so a step the guest timed itself has a line of its own in `steps.tsv` (`read-from` is `guest-log`).
Those two lines are the only text the round adds to the driver's own build and arm scripts;
the words themselves are unchanged.

## What this round did not measure

- The driver's own arm on this backend as it stands:
  it fails at its first assertion
  (quoted above),
  and this round changes no source file to make it pass.
- A third run of any arm,
  and any run of a size other than the two named.
- The container build's memory behaviour at two jobs:
  it was not needed,
  because the four-job build did not end at its bound.
  It peaked at 10,737,418,240 bytes,
  which is the bound itself,
  in `outside-standing-run1`.
- A container build at any job count other than four,
  and the build of the image
  (another round built it).
- Anything on a GPU size,
  and any machine with more than 16 GiB.
- The inside build at two jobs on `b3-8-flex`:
  the driver's own words are one job,
  and the round changed the job count only where the brief says to,
  on `b3-16-flex`.

## The arms, run by run

The step tables are beside this file (`steps.tsv`,
one line a step with this host's clock at both ends,
and a `guest-log` line where the guest timed the step itself) and `summary.tsv` (one line an arm and run).
Both are read back by `check-tables.ts`,
whose output is in the report.

Each step's `seconds` is exactly the difference of its own two endpoints,
which are printed as `date --iso-8601=seconds` prints them,
so that difference is whole seconds.
Where this README quotes a step to a tenth of a second,
it is the arm's own reading of the same clock taken to the millisecond when the step ran,
so a step can read `1,580.7 s` here and `1581` there.

Seven step names of this round's own appear beside the brief's twelve,
and each holds what its name says:

- `snapshot`:
  the tree the container builds from,
  copied by the driver's own `copyWrapperSnapshot`;
- `guest-facts`:
  the guest's `/etc/os-release` release,
  its `/etc/hostname`,
  its kernel,
  its virtual CPU count and its `MemTotal`,
  read before the preparation is trusted;
- `guest-zfs-version`:
  `zfs version` from the OpenZFS the preparation installed;
- `sampler-start`:
  the sampler proved started before the build begins,
  so the build's window is covered;
- `pool`:
  the file-backed pool the arm's clones live in,
  the driver's own lines;
- `artifacts-pack`:
  the executables cargo reported,
  packed at their paths under the driver's own target folder;
- `artifact-unpack`:
  those artifacts extracted at that folder inside the guest.

### `inside-standing`, run 1, `ym-in1`

`b3-8-flex`,
the driver's own `--jobs 1`,
started 2026-11-30T00:02:22-05:00,
billed 2,478 s (41.3 minutes),
wall 2,478 s,
arms passed with 13 marker lines and `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1397 filtered out`.

- create 91.4 s,
  guest facts 8.4 s,
  prepare 639.2 s,
  the OpenZFS version read 7.6 s,
  the source push 13.7 s,
  the sampler's start 40.0 s,
  the pool 8.9 s;
- the build 1,580.7 s by this host's clock and 1,532 s by the guest's own two clock lines,
  whose compiler line reads `Finished release profile target(s) in 25m 30s`;
- the arm 45.0 s by this host's clock (its push,
  detached start,
  wait and pull),
  1 s by the guest's own clock lines,
  and `0.21 s` for the test itself;
  pulling the sampler's log 8.6 s,
  the destroy 34.8 s.

The guest's own samples put the build's peak at `AnonPages` 7,238,428 KiB (6.90 GiB),
`MemAvailable` never below 197,340 KiB (0.19 GiB),
and the 6 GiB swap file written to by up to 193,816 KiB (189 MiB):
one `rustc` of this target set fills a `b3-8-flex` and starts swapping,
which is why the driver carries `--jobs 1` and the swap file at all.
A second job would not fit there at all;
the page's part on a guest build's job count holds this build to one on that size for the same reason.

### `outside-standing`, run 1, `ym-out1`

`b3-8-flex`,
the target set built in the shared CachyOS image at `--jobs 4` and the arm
started from the pushed `native_binary` (`sha256 b8948457…`,
the container's own artifact),
started 2026-11-30T01:47:30-05:00,
billed 902 s (15.0 minutes),
wall 1,484.6 s (24.7 minutes,
of which 582.7 s is the wait
for a container-build slot),
arms passed with 12 marker lines and `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1397 filtered out`.
The guest answered `cargo=absent`:
it ran no compiler.

- the snapshot the container builds from 1.2 s,
  then the wait for a slot 582.7 s;
- the create 58.6 s (issued once the slot was held),
  the container build 977.5 s
  (`Finished … in 6m 33s`),
  the prepare 645.7 s,
  so the build ended 128 s before the preparation did and the round never waited for it;
- the source push 19.2 s,
  the artifacts' pack 6.9 s and push 37.4 s,
  the pool 6.7 s,
  the unpack at the driver's own target folder 7.5 s;
- the arm 45.5 s by this host's clock,
  1 s by the guest's own clock lines;
  pulling the sampler's log 7.1 s,
  the destroy 29.4 s.

The container's own `memory.peak` is 10,737,418,240 bytes,
which is the 10 GiB bound itself:
the four-job wide build sat at the memory it was given and still finished with all five executables.
The heap of the run is 4 CPUs and that peak for 977.5 s,
beside 22 other rounds asking for the same two slots in the same hours.

### `inside-b3-16-flex`, run 1, `ym-big1`

`b3-16-flex` (4 vCPUs,
16000 MiB),
the driver's build words with `--jobs 1` and nothing else changed,
started 2026-11-30T03:14:19-05:00,
billed 2,588 s (43.1 minutes),
wall 2,588 s,
arms passed with 13 marker lines and `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1397 filtered out`.

- create 76.7 s,
  guest facts 5.3 s,
  prepare 457.4 s,
  the OpenZFS version read 6.6 s,
  the source push 13.0 s,
  the sampler's start 27.5 s,
  the pool 10.3 s;
- the build 1,931.9 s by this host's clock and 1,893 s by the guest's own clock lines,
  whose compiler line reads `Finished release profile target(s) in 31m 32s`;
- the arm 34.6 s by this host's clock and 1 s by the guest's own clock lines;
  pulling the sampler's log 6.5 s,
  the destroy 18.0 s.

The preparation halved on four cores (457.4 s against 639.2 s on two),
and the build did not:
one `rustc` is one `rustc`,
and the rule above gives it the one job both sizes allow.
The guest's samples put the build at `AnonPages` 7,483,296 KiB (7.14 GiB)
with `MemAvailable` never below 7,943,620 KiB (7.58 GiB) and no swap written at all:
the bigger machine has room the build cannot use at one job.

## What each route stores for good, and what it gives up

No recommendation:
the round that ranks the routes from every round's figures runs
after this one.
These are the three cells this round measured,
each described as the driver would run it every day.

### Building inside, on the size rounds name (`inside-standing`)

- Stores:
  nothing at all.
  It is the driver's own `all` step,
  the `--jobs 1` in `buildScript()` and the 6 GiB swap file beside it,
  and the size named in the command's environment (`MVM_OVH_FLAVOR=b3-8-flex`).
- Gives up:
  the machine bills for the build itself,
  1,580.7 s of a 2,478 s window in run 1;
  the machine is alive throughout the compile,
  so it holds one of the provider's quota slots for the whole build;
  and no other round,
  commit or driver can reuse the compile.

### Building in a container on this host (`outside-standing`)

- Stores:
  a container image in this account's `podman` store under
  `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` (3.83 GB;
  rebuilt whenever the base image or the pinned toolchain moves,
  which the project's rule makes a fix and not a pin);
  a helper that does not exist on `main` and that this
  round did not build (its shape is the round's own `container-build.sh` plus the driver's `copyWrapperSnapshot`);
  an artifacts tarball of 57 MB per build in the round's log folder;
  the number 4 as the job count and `--target x86_64-unknown-linux-gnu.2.39` as the glibc floor;
  and one changed arm start,
  because the driver's arm is a `cargo nextest run` (see "What stops the driver's own arm line").
- Gives up:
  any compile in the guest,
  so an arm that compiles cannot take this route;
  the identity of the compiler moves to the image,
  and the binaries' bytes are the image's;
  the round's wall clock carries the wait for one of the two container-build slots (582.7 s in run 1,
  nothing in another attempt);
  this host's 4 CPUs and a 10 GiB peak for 977.5 s;
  and a 57 MB artifact push (37.4 s) where the source push alone was 13.7 s inside.

### Building inside, on the next size up (`inside-b3-16-flex`)

- Stores:
  the size in the command's environment (`MVM_OVH_FLAVOR=b3-16-flex`,
  CA$0.179685 an hour against CA$0.097985) and one script or task that changes the driver's own `--jobs 1`,
  because the driver fixes that word.
- Gives up:
  nothing of the build's own shape,
  but for this driver nothing is gained either:
  the rule allows one job on either size,
  so the bigger machine buys a preparation on four cores (457.4 s against 639.2 s) and a build at the same one job
  (1,931.9 s against 1,580.7 s),
  for 1.83 times the hourly price;
  and a machine of this size takes a region's whole six cores beside nothing else,
  where three `b3-8-flex` machines fit.

## What stops the driver's own arm line

The driver's arm is one line of `armScript()`:

```sh
cargo nextest run --release --locked --features test-only-switches --test native_binary \
  --no-capture --status-level fail --filterset "test(the_shutdown_unmount_guest_arm)"
```

`cargo nextest run` needs `cargo`,
the crate's own `Cargo.toml` and a target folder
whose fingerprints cargo accepts as fresh;
a guest that holds only pushed binaries has the first two missing and the third unverifiable,
so this line cannot start a binary built outside as it stands.
The round started the pushed `native_binary` directly instead,
which is libtest's own start of the same test with the same filter,
and the log carries the same `SHUTDOWN-UNMOUNT` lines and the same `test result` line.
Two other shapes would let the driver's own line stand,
and neither ran here:
`cargo nextest archive` outside and `cargo nextest run --archive-file … --extract-to …
--workspace-remap … --target-dir-remap …` inside (the page's "How an arm starts",
whose shape this round's evidence folder records and which needs `nextest` in the guest
but no compiler),
and pushing a whole `target` folder with the driver's words unchanged.

## The second run of each arm, and the two runs beside each other

Each arm ran twice,
in the brief's order,
one machine alive at a time.
The two runs of one arm were made 3h26m and 2h37m apart for the outside route,
2h58m and 15m for the inside arms,
and the machines of the two runs of one arm were never alive together.

- `inside-standing` run 2,
  `ym-in2b` (2026-11-30T05:02:29-05:00):
  billed 2,553 s (42.6 minutes),
  wall 2,552.8 s,
  build 1,603.7 s
  (`Finished … in 25m 44s`),
  peak `AnonPages` 7,308,640 KiB (6.97 GiB),
  `MemAvailable` never below 180,488 KiB (0.18 GiB),
  swap written to by up to 158,376 KiB,
  arms passed with 13 markers.
- `outside-standing` run 2,
  `ym-out2b` (2026-11-30T06:00:17-05:00):
  billed 964 s (16.1 minutes),
  wall 971.6 s,
  the slot was free in 5.8 s,
  the container build 443.1 s (`Finished … in 7m 16s`) at a peak of 9,917,800,448 bytes (9.24 GiB),
  the prepare 670.4 s,
  arms passed with 12 markers.
- `inside-b3-16-flex` run 2,
  `ym-big2c` (2026-11-30T06:50:59-05:00):
  billed 2,224 s (37.1 minutes),
  wall 2,223.3 s,
  build 1,587.3 s
  (`Finished … in 25m 30s`),
  peak `AnonPages` 7,409,108 KiB (7.07 GiB),
  `MemAvailable` never below 8,012,144 KiB,
  no swap written,
  arms passed with 13 markers.

`summary.tsv` holds every line;
the ratios are to the control run made nearest to each line in time,
and a control's own lines read `1`.

- the outside route's billed window is **0.36 and 0.38 of the control's** (902 s and
  964 s against 2,478 s and 2,553 s).
  The two arms' windows do not overlap:
  the outside runs differ by 62 s and the control's by 75 s,
  and the gap between the arms is 1,514 s,
  twenty times the control's own spread.
- its wall clock is **0.38 to 0.60 of the control's** (971.6 s and 1,484.6 s against 2,552.8 s and 2,478.4 s),
  and everything between those two figures is the wait for a container-build slot:
  5.8 s in run 2 and 582.7 s in run 1.
- the bigger size is **0.87 to 1.01 of the control's** (2,224 s and 2,588 s against 2,553 s and 2,478 s),
  which is no difference at all:
  its two windows straddle the control's,
  and its own spread of 364 s is nearly five times the control's 75 s.
  Its build's two figures,
  1,587.3 s and 1,931.9 s,
  straddle the control's 1,580.7 s and 1,603.7 s for the same reason.

## The waits this round paid

- a wait for a container-build slot:
  582.7 s in `outside-standing` run 1 and 5.8 s in run 2,
  both inside the arm's wall clock and outside any machine's billed window,
  because the create is issued only once the slot is held.
- a wait for room:
  120 s,
  in the first attempt at the outside arm at 2026-11-30T00:54:38-05:00,
  whose create the provider refused for its quota and whose next attempt at 00:56:38 succeeded.
  No other create of this round waited for room.
- the aborted attempts below had waits of their own:
  one 280.8 s for a slot,
  and one
  that waited out its bound for a slot it never held (a defect of this round's own script,
  stated below).

## The machines this round made, and that they are gone

Eight labels were used,
and three of them twice:
`ym-in1`,
`ym-out1` and `ym-big1` each named a machine of an early aborted attempt and then the machine of the run that followed it,
before the coordinating session's rule of 2026-11-30T05:00-05:00 was read.
Every one of those machines was destroyed by its own name,
and no label has been used twice since:
the four later machines are `ym-in2b`,
`ym-out2b`,
`ym-big2b` and `ym-big2c`.

- `ym-in1`,
  `b3-8-flex`,
  made 2026-11-29T22:45:43-05:00 (aborted),
  22:55:22-05:00
  (aborted) and 2026-11-30T00:02:22-05:00 (control run 1),
  destroyed 22:52:36,
  23:47:32 and 00:43:40;
- `ym-out1`,
  `b3-8-flex`,
  made 00:56:38 and 01:19:29,
  destroyed 01:11:09 and 01:47:00
  (both aborted),
  and 01:57:13 (outside run 1),
  destroyed 02:12:15;
- `ym-big1`,
  `b3-16-flex`,
  made 02:16:54 (aborted) and 03:14:19 (bigger-size run 1),
  destroyed 03:00:54 and 03:57:27;
- `ym-in2b`,
  `b3-8-flex`,
  made 05:02:29 (control run 2),
  destroyed 05:45:02;
- `ym-in2`,
  `b3-8-flex`,
  made 04:07:36 (aborted),
  destroyed by hand 05:01:33;
- `ym-out2b`,
  `b3-8-flex`,
  made 06:00:24 (outside run 2),
  destroyed 06:16:28;
- `ym-big2b`,
  `b3-16-flex`,
  made 06:21:34 (aborted),
  destroyed 06:31:28;
- `ym-big2c`,
  `b3-16-flex`,
  made 06:50:59 (bigger-size run 2),
  destroyed 07:28:03.

## The aborted attempts, and what each cost

Seven attempts stopped before an arm passed,
each destroyed by its own name.
Their logs are in the `aborted-*/` subfolders of this folder,
named for what stopped them,
and each machine's window is quoted from its own step table.

- `ym-in1`,
  the first attempt at the control:
  this round stopped it during the preparation to add the guest's own clock lines to the build's log.
  create 2026-11-29T22:45:43-05:00,
  stopped 22:51:29,
  destroyed 22:52:36:
  **413 s** billed.
- `ym-in1`,
  the second attempt:
  the arm ran and the driver's own variable refused it at the test's first assertion (the finding above).
  create 22:55:22,
  build 1,943.9 s
  (`Finished … in 31m 28s`),
  destroy returned 23:47:32:
  **3,130 s** billed.
- `ym-out1`,
  the first attempt at the outside arm:
  the container build finished
  (618.9 s,
  peak 10,400,653,312 bytes) and this round's own selector looked for a file
  named exactly `native_binary` where cargo had written `native_binary-98825069f16eec59`,
  so the arm never started.
  create 2026-11-30T00:56:38-05:00,
  destroy returned 01:11:09:
  **871 s** billed,
  after a 280.8 s wait for a slot and a 120 s wait for room.
- `ym-out1`,
  the second attempt:
  this round's own script read a stale `SLOT-HELD` line in an old log and issued the create without holding a slot,
  then waited out its bound
  for one.
  create 01:19:29,
  killed 01:45:47,
  destroyed by hand 01:47:00:
  **1,651 s** billed for a preparation and no build.
  Both of this round's defects are fixed in its script:
  the slot's log is emptied before a build starts and the wait begins at the new `WAIT-START` line.
- `ym-big1`,
  the first attempt at the bigger size:
  the provider answered the arm's launch push with `OVHcloud GET /v1/cloud/project/<project>/instance answered 500:
  Internal server error` after the build had finished (1,984.2 s,
  `Finished … in 32m 21s`).
  create 02:16:54,
  destroy returned 03:00:54:
  **2,640 s** billed.
- `ym-in2`,
  an attempt at the control:
  the same 500 stopped the source push,
  and its destroy met the same 500;
  the round destroyed it by hand afterwards.
  create 04:07:36,
  destroyed 05:01:33:
  **3,237 s** billed for a preparation and no build,
  and the destroy was afterwards read again until the listing held none of this round's lines.
- `ym-big2b`,
  an attempt at the bigger size:
  the same 500 stopped the sampler's push
  after a 377.9 s preparation.
  create 06:21:34,
  destroy returned 06:31:28 on the retry this round added after the attempt before it:
  **594 s** billed.

## The masked copies

No committed file in this folder names a region,
an address,
an instance identifier,
the project,
the account,
a key or a key's name.
`mask.py` wrote every log copy and counted what it took out;
the counts are in the report and each file's own line:

- every IPv4 address outside the private and documentation ranges becomes `<address>`;
- every IPv6 address becomes `<ipv6>`,
  every UUID `<uuid>`,
  every 32-hex-digit string `<hex-32>`,
  every `*.ovh` host name `<ovh host>`,
  every `SHA256:` value `<fingerprint>`,
  every SSH key's material `<ssh key>`,
  every `ephemeral-` plus eight hex digits `<ephemeral>`,
  and every region name `<region>`;
- a listing of rented machines keeps only this round's own prefix's lines and says in
  its first line that it was filtered.

## What is open for the owner

- The driver's arm on the OVHcloud backend:
  `armEnvironmentLines` gives the arm's own variable the `mvm` name,
  and the test compares it with `/etc/hostname`,
  which the backend makes `mvm-<name>`.
  A driver change would be one value (the backend module's `hostnameOf`),
  and this round makes none.
  Its cost:
  the driver's own `all` step cannot pass on `ovh` until it is made.
- `--jobs 1` on both sizes.
  This build's one-job peak is 6.90 GiB,
  so the page's rule gives one job on `b3-8-flex` and one on `b3-16-flex`;
  whether a two-job build fits `b3-16-flex` in practice (two compilers of this target set) is unmeasured,
  and the round did not depart from the rule to find out.
- Whether a driver should push every executable cargo reports (57 MB,
  37.4 s here) or only the one its arm starts (18.4 MB).
- Whether the container build should be issued with the create at all when its slot wait is 582.7 s:
  the wait buys no billed minute and costs wall clock that no bill records,
  which is what the owner's rule counts.

## The search of this branch for a billed run's traces

`search-branch.py` reads the added lines of `git diff origin/main...HEAD`,
the names of the files the branch adds,
and the messages of `git log origin/main..HEAD`,
and counts each pattern.
At 2026-11-30T07:52-05:00 the branch held 5,347 added lines in 103 changed files and 4 commits.

Its first run found forty matches in two classes,
and both are false positives of the patterns and not traces of a machine:

- thirty-nine were IPv6-looking matches that are clock readings such as `00:43:40`:
  a time has two colons and no `::`,
  so the pattern now wants a compressed group or at least three written groups;
- one was `.ovh` inside `GUEST_BACKENDS.ovh.hostnameOf`,
  a TypeScript property path and not a host name,
  and two were the words `.ovh` inside code spans in this very section;
  a host name's labels hold no underscore,
  so the pattern now refuses a match holding one,
  and it takes the label at a boundary that is not a word character or a dot,
  so a code span's own word is no match.
  Its positive control catches a made-up three-label name ending in the account's own domain,
  and refuses both of those.

With those two patterns tightened the same search over the same text found `0`.
The patterns it counts are an IPv4 address outside the private and documentation ranges,
an IPv6 address,
a UUID,
a string of 32 hexadecimal digits,
a host name with `.ovh` in it,
`SHA256:` or SSH key material,
and `ephemeral-` followed by eight hexadecimal digits.

## The checks this round ran

- `check-tables.ts` over `steps.tsv` and `summary.tsv`:
  both headers read as the brief names them,
  86 step lines and 6 summary lines,
  0 lines with a wrong column count,
  0 lines whose `seconds` is not its end less its start,
  0 step names outside the brief's list and this round's seven,
  and 0 summary numbers that do not read.
- the repository's linter over this `README.md`:
  0 findings.
- `pandoc --from=gfm --to=html5` over this `README.md`:
  one title,
  seventeen sections,
  seventy-four list items,
  read as rendered,
  with every code span and list intact.
- `git status --short` and `git diff --name-only origin/main...HEAD`:
  nothing outside this folder is changed by the branch.
- `merge origin/main` before the end:
  one merge,
  `3bc7308ec0`,
  with no conflict,
  and the driver,
  the recipe and `mvm` unchanged under this round.
- the listing after the last destroy,
  filtered to this round's own prefix:
  `listing-mine-after-the-last-destroy.txt`,
  `0` of this round's lines,
  and the count of all lines as its first line gives it.
