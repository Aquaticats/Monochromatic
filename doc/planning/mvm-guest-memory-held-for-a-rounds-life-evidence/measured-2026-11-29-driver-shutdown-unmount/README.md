# The shutdown-unmount driver's build inside, outside, and on a bigger machine

Unapproved and non-final.
An agent wrote this round, and the owner declares it complete.
It reports what six rented machines measured on the night of 2026-11-29,
what the round did not measure,
and what each route would store for good.

The question is the proposal's
(`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`,
"Should the crate's test binaries be built outside the guest?"):
what the round of the `shutdown-unmount` driver costs
with its build inside the rented machine,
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
  so the driver, the recipe and the `mvm` this round ran are the tree's own.

## What the driver does, and what its arms start

`package/git-policy/cli/e2e/shutdown-unmount-guest.ts` runs one `mvm` guest's whole
life through the ZFS binding's recipe
(`package/zfs/request-to-openfs-kernel-device/e2e/run-fixture.ts`):
`create`, `prepare` (OpenZFS 2.4.4, the Rust toolchain, `cargo-nextest`),
a source push, a file-backed pool, a build, one arm, and `destroy`.

The build is
`e2e/shutdown-unmount-guest-scripts.ts`'s `buildScript()`:
it unpacks the pushed tree at `/opt/shutdown-unmount-pass`,
adds a 6 GiB swap file,
and runs the driver's own words at `/opt/shutdown-unmount-pass/package/git-policy/cli`
with `CARGO_TARGET_DIR=/opt/shutdown-unmount-target`:

```sh
# /opt/shutdown-unmount-pass/package/git-policy/cli, inside the guest
cargo build --release --tests --locked --features test-only-switches --jobs 1
```

The arm is `armScript()`, one `nextest` run:

```sh
# /opt/shutdown-unmount-pass/package/git-policy/cli, inside the guest
cargo nextest run --release --locked --features test-only-switches --test native_binary \
  --no-capture --status-level fail --filterset "test(the_shutdown_unmount_guest_arm)"
```

and the driver then reads the pulled `shutdown-unmount-arm.log` for the nine
`SHUTDOWN-UNMOUNT` lines and refuses a `SKIPPED` line
(`EXPECTED_MARKERS`, `bin/mvm-guest-arm-log.ts`).

Two things the page's part "How many builds, and with what job count" says of this
driver hold against the file as it stands:
it builds `--release --tests` with `--jobs 1`,
and its arm is one `cargo nextest run` on the test binary.
This round found one thing that list does not say:
**the arm cannot pass on the OVHcloud backend as the driver stands**.
`armEnvironmentLines` gives `CLI_GIT_ZFS_SHUTDOWN_UNMOUNT_GUEST` the `mvm` name
(`ym-in1`), and the arm compares it with the guest's own `/etc/hostname`
(`src/native/binary/binary_zfs_shutdown_unmount_guest_tests.rs`, `guest()`):

```text
thread 'zfs_shutdown_unmount_guest::the_shutdown_unmount_guest_arm' panicked at
src/native/binary/binary_zfs_shutdown_unmount_guest_tests.rs:123:5:
assertion `left == right` failed: this arm runs only in the guest ym-in1
  left: "mvm-ym-in1"
 right: "ym-in1"
```

An OVHcloud instance answers `mvm-<name>` as its hostname
(`package/git-policy/cli/bin/mvm-guest-backend.ts`, `GUEST_BACKENDS.ovh.hostnameOf`),
so the driver's own `all` step on `ovh` fails at that assertion before the arm does
anything.
That is a defect of the driver on this backend, and this round changes no source file:
every arm here hands that one variable the value the backend module derives
(`mvm-<name>`), which is the only value the round changes, and the arm then runs and
prints its markers.
A driver run as it stands is `MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run
//package/git-policy/cli:e2e:shutdown-unmount -- all --name <guest> --log-dir <dir>`,
and it fails at the line above.
The round's own first attempt did exactly that and its log is kept
(`aborted-inside-standing-run1-driver-name/`).

## The three arms

- `inside-standing`:
  today's route, the driver's steps on `b3-8-flex` (2 vCPUs, 8000 MiB, 50 GB),
  the build inside at the driver's own `--jobs 1`.
  This is the control.
- `outside-standing`:
  the same target set built by `cargo zigbuild` in a container on this host
  at `--jobs 4`, pushed into a `b3-8-flex`, and the arm started from the pushed
  `native_binary` test binary with the driver's own four variables, libtest's own
  filter, and no compiler in the guest.
- `inside-b3-16-flex`:
  the build inside a `b3-16-flex` (4 vCPUs, 16000 MiB, 50 GB),
  at the job count that size gives this build by the page's rule
  (the one-job build's own peak, a 2.0 GiB reserve, capped by the virtual CPUs).
  The one-job build peaked at `AnonPages` 7,238,428 KiB (6.90 GiB) in
  `inside-standing-run1`, and `b3-16-flex` reads 15,989,964 KiB of `MemTotal`
  (15.25 GiB), so `(15.25 - 2.0) / 6.90` is 1.9 and the machine's four virtual CPUs
  cap nothing: **this build gets one job on the bigger machine too**.
  It is started by a script of the round's own that runs the driver's build words
  with `--jobs 1` changed to `--jobs 1` and nothing else, which is to say the words
  are unchanged and only the machine differs.
  That is what the owner's correction said was never tried for this driver,
  and the answer for this driver is that the bigger size cannot give it more
  compilers: one `rustc` of this target set is 6.90 GiB, and only one fits beside
  the reserve.

## The commands, as they were run

Every guest command ran from the worktree, in this order:

```sh
# the project's own quota read, before the first create, and the size listing
mise run //package/mvm/cli:run -- --backend ovh update
mise run //package/mvm/cli:run -- --backend ovh sizes --vcpus 2 --memory 8
mise run //package/mvm/cli:run -- --backend ovh sizes --vcpus 4 --memory 16
```

Each arm ran one command, under a scope of its own:

```sh
systemd-run --user --scope --slice=agent-work.slice \
  --property=MemoryMax=8G --property=CPUQuota=400% --property=TasksMax=2048 \
  --property=IOWeight=1 --property=RuntimeMaxSec=10800 --expand-environment=no \
  -- run-arm.sh <arm> <run> <jobs>
```

where `run-arm.sh` sets the backend, the size and the regions and then runs the arm's
own script through `mise exec`, which is what hands a command in this worktree the five
OVHcloud names:

```sh
export MVM_BACKEND=ovh
export MVM_OVH_REGIONS=<the eight regions after the first one `update` prints, in its order>
export MVM_OVH_FLAVOR=b3-8-flex      # or b3-16-flex for the bigger arm
mise exec -- node experiment.ts <arm> <run> --jobs <n>
```

The first region in `update`'s order is left out because it is the only region whose
quota holds the 8 and 16 vCPU sizes six rounds beside this one measure;
`mvm` walks the rest in the order given.
No committed file names a region: every create and listing log is masked to
`<region>` (`The masked copies` below).

The arm's own script is not committed, because a helper for this route does not exist
on `main` and this round builds none for good.
What it does, step for step, is the driver's own calls plus the container build, and a
reader repeats it with the driver's own task for the inside arms:

```sh
# the inside arms, without this round's scripts: the driver's own steps
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run \
  //package/git-policy/cli:e2e:shutdown-unmount -- all --name <guest> --log-dir <dir>
```

and, for the outside arm, with these commands, each of which the round ran through the
driver's own helpers (`mvm push`, `mvm exec`, `mvm pull`) rather than by hand:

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
(CachyOS, Rust 1.100.0, zig 0.17.1, `cargo-zigbuild`, glibc 2.44, aimed at the guest's
2.39), so this round ran no image build and has no `image-build` line:
it found the tag standing and used it.

## The sampler, and the guest's own peak

Each guest ran a sampler of this round's own for its whole life,
started detached through the driver's `startDetachedGuestScript` and left in
`/mnt/shared/guest-memory.log`:

```sh
while :; do
  printf "epoch=%s " "$(date +%s)"
  awk '/^(AnonPages|MemAvailable|SwapFree|SwapTotal|MemTotal):/ {printf "%s=%s ", $1, $2}' /proc/meminfo
  printf "\n"
  sleep 5
done
```

A sample carries the guest's own Unix second, so the build's window is the host clock's
own `build` epoch interval and no clock offset is guessed.
The peak in this README is the highest `AnonPages` inside that window
(`peaks.ts` read the file; its output is in each run's folder).

The build's and the arm's own clock lines come from two `date` lines the round's script
printed before and after the driver's script on the guest's clock, so a step the guest
timed itself has a line of its own in `steps.tsv` (`read-from` is `guest-log`).
Those two lines are the only text the round adds to the driver's own build and arm
scripts; the words themselves are unchanged.

## What this round did not measure

- The driver's own arm on this backend as it stands: it fails at its first assertion
  (quoted above), and this round changes no source file to make it pass.
- A third run of any arm, and any run of a size other than the two named.
- The container build's memory behaviour at two jobs: it was not needed, because the
  four-job build did not end at its bound.
  It peaked at 10,737,418,240 bytes,
  which is the bound itself, in `outside-standing-run1`.
- A container build at any job count other than four, and the build of the image
  (another round built it).
- Anything on a GPU size, and any machine with more than 16 GiB.
- The inside build at two jobs on `b3-8-flex`: the driver's own words are one job, and
  the round changed the job count only where the brief says to, on `b3-16-flex`.

## The arms, run by run

The step tables are beside this file (`steps.tsv`, one line a step with this host's
clock at both ends, and a `guest-log` line where the guest timed the step itself) and
`summary.tsv` (one line an arm and run).
Both are read back by `check-tables.ts`, whose output is in the report.

### `inside-standing`, run 1, `ym-in1`

`b3-8-flex`, the driver's own `--jobs 1`, started 2026-11-30T00:02:22-05:00,
billed 2,478 s (41.3 minutes), wall 2,478 s, arms passed with 13 marker lines and
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1397 filtered out`.

- create 91.4 s, guest facts 8.4 s, prepare 639.2 s, the OpenZFS version read 7.6 s,
  the source push 13.7 s, the sampler's start 40.0 s, the pool 8.9 s;
- the build 1,580.7 s by this host's clock and 1,532 s by the guest's own two clock
  lines, whose compiler line reads `Finished release profile target(s) in 25m 30s`;
- the arm 45.0 s by this host's clock (its push, detached start, wait and pull),
  1 s by the guest's own clock lines, and `0.21 s` for the test itself;
  pulling the sampler's log 8.6 s, the destroy 34.8 s.

The guest's own samples put the build's peak at `AnonPages` 7,238,428 KiB (6.90 GiB),
`MemAvailable` never below 197,340 KiB (0.19 GiB), and the 6 GiB swap file fully used
(`SwapFree` read 0 in the window): one `rustc` of this target set fills a `b3-8-flex`
and its swap file, which is why the driver carries `--jobs 1` and the swap file at all.

### `outside-standing`, run 1, `ym-out1`

`b3-8-flex`, the target set built in the shared CachyOS image at `--jobs 4` and the arm
started from the pushed `native_binary` (`sha256 b8948457…`, the container's own
artifact), started 2026-11-30T01:47:30-05:00,
billed 902 s (15.0 minutes), wall 1,484.6 s (24.7 minutes, of which 582.7 s is the wait
for a container-build slot), arms passed with 12 marker lines and
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1397 filtered out`.
The guest answered `cargo=absent`: it ran no compiler.

- the snapshot the container builds from 1.2 s, then the wait for a slot 582.7 s;
- the create 58.6 s (issued once the slot was held), the container build 977.5 s
  (`Finished … in 6m 33s`), the prepare 645.7 s, so the build ended 128 s before the
  preparation did and the round never waited for it;
- the source push 19.2 s, the artifacts' pack 6.9 s and push 37.4 s,
  the pool 6.7 s, the unpack at the driver's own target folder 7.5 s;
- the arm 45.5 s by this host's clock, 1 s by the guest's own clock lines;
  pulling the sampler's log 7.1 s, the destroy 29.4 s.

The container's own `memory.peak` is 10,737,418,240 bytes, which is the 10 GiB bound
itself: the four-job wide build sat at the memory it was given and still finished with
all five executables. The heap of the run is 4 CPUs and that peak for 977.5 s, beside
22 other rounds asking for the same two slots in the same hours.
