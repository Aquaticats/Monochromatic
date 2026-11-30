# What the `lost-event-triggers` driver's guest round costs, with its build inside the rented machine, outside it, and inside a bigger one

Measured 2026-11-29T20:18-05:00 to the time this file's last run ended,
by the round named
`pi-guest-build-measurement-the-lost-event-triggers-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`.
Unapproved and non-final:
an agent ran it,
and the owner declares completion.

This folder holds one driver's three routes measured beside each other in the same hours,
so that a later round can rank the routes from every driver's figures.
No recommendation is made here.

## What the round measured

The driver is `package/git-policy/cli/e2e/lost-event-triggers-guest.ts` at commit
`83157a332f4fd2277a0a51e02a9ea6384ae5ec5c` of `main` (2026-11-27T23:25:40-05:00),
which is the commit this worktree's branch was made from.

Three arms,
each a whole round of that driver,
two runs each where a second could be made:

- `inside-standing`:
  the driver's own steps on a `b3-8-flex` machine,
  its crate built inside the guest at one job,
  which is today's route and this round's control;
- `outside-standing`:
  the crate built in a container on this machine from the newest CachyOS image,
  with `cargo-zigbuild` aimed at the guest's glibc 2.39,
  pushed in,
  and the driver's cases started from the pushed test binary,
  while a `b3-8-flex` machine is created and prepared;
- `inside-b3-16-flex`:
  the crate built inside a `b3-16-flex` machine (4 vCPUs,
  16000 MiB) at the job count that size gives this build by the rule of the proposal page's part "A larger size,
  building inside at more jobs".

`steps.tsv` holds one line a step,
`summary.tsv` one line an arm and run,
and `readings/` the logs behind every line,
each named for what it holds.

## How an arm was run

Every arm was started from this worktree on this host's clock.
The driver's own code paths are used throughout;
the round's own script (`run-arm.ts`,
in the run's scratch folder and never committed) only times steps,
starts a sampler beside the in-guest build,
and starts the container build.

The commands a reader can repeat an arm with,
without any script of this round's,
are the driver's own
and the container's own.
A whole control round is the driver's `all`,
and its steps one at a time are the driver's steps:

```sh
# package/git-policy/cli, one control round, and the same round step by step
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise exec -- node e2e/lost-event-triggers-guest.ts all \
  --name ye-inside-standing-1 --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise exec -- node e2e/lost-event-triggers-guest.ts create \
  --name ye-inside-standing-1 --log-dir <dir>    # then prepare, arms, judge, destroy, each its own step
```

The in-guest build the driver's `arms` step runs is its own `buildScript`,
which is these words in `/opt/lost-events/crate/package/git-policy/cli`,
after the source tarball is pushed and unpacked there:

```sh
# the guest, the driver's own build words, and the sampler this round put beside them
export PATH=/root/.cargo/bin:$PATH
if ! swapon --show | grep --quiet /swapfile; then fallocate --length 6G /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi
while :; do a=$(awk '/^AnonPages:/{print $2}' /proc/meminfo); av=$(awk '/^MemAvailable:/{print $2}' /proc/meminfo); \
  sf=$(awk '/^SwapFree:/{print $2}' /proc/meminfo); st=$(awk '/^SwapTotal:/{print $2}' /proc/meminfo); \
  echo "$(date --iso-8601=seconds) AnonPages=$a MemAvailable=$av SwapFree=$sf SwapTotal=$st" >> /root/lost-event-samples.log; sleep 2; done &
sampler=$!
CARGO_BUILD_JOBS=1 cargo build --release --tests --locked --features test-only-switches > /root/lost-event-build.log 2>&1
kill "$sampler"
```

The outside arm's own commands are these,
in this order,
with the snapshot the driver's `pushWorktreeSnapshot` makes (`<dir>/snapshot` and `<dir>/subject.tar.gz`):

```sh
# the host: the container build, inside a slot and a scope of its own
flock --exclusive --nonblocking --conflict-exit-code 200 <slot-one> \
  systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
    -p MemoryMax=16G -p CPUQuota=400% -p TasksMax=2048 -p IOWeight=1 -p RuntimeMaxSec=5400 -- \
    podman run --rm --interactive --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
      --volume <dir>/snapshot:/srv/snapshot:ro --volume <out>:/srv/out:rw \
      --volume <build-crate.sh>:/srv/build.sh:ro \
      localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 sh /srv/build.sh 4
# inside that container: the driver's build words, cross-linked at the guest's glibc
cp --archive /srv/snapshot/. /opt/lost-events/crate/
cd /opt/lost-events/crate/package/git-policy/cli
cargo zigbuild --release --tests --locked --features test-only-switches --jobs 4 \
  --target x86_64-unknown-linux-gnu.2.39 --message-format=json-render-diagnostics \
  > /srv/out/build-messages.jsonl 2> /srv/out/build.log
# the host, once the machine is prepared: the source and the artifacts, then the place and the arms
mise exec -- mvm --backend ovh push <guest> <dir>/subject.tar.gz /mnt/shared/subject.tar.gz
mise exec -- mvm --backend ovh push <guest> <out>/artifacts.tar.gz /mnt/shared/artifacts.tar.gz
mise exec -- mvm --backend ovh exec <guest> -- 'cd /opt/lost-events/crate && tar --extract --gzip --file /mnt/shared/artifacts.tar.gz && printf "%s\n" /opt/lost-events/crate/<relative path> > /opt/lost-events/binary'
```

The image is `docker.io/cachyos/cachyos-v4:latest` (the newest CachyOS image the resolver
`package/test-harness/core-matrix`'s `cachyos-image` program picks for this host),
with `base-devel`,
`binutils`,
`file`,
`jq`,
`zig`,
`cargo-zigbuild` from the image's own packages and the guest recipe's pinned Rust 1.100.0 from its own `rustup-init`;
it is tagged `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`.

The round's own experiment script,
which only times the steps and starts the sampler and the container
build (kept in the round's scratch folder and not committed),
ran each arm as:

```sh
# the round's own script, as it was run; a reader needs none of it to repeat an arm
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex YE_BUILD_JOBS=1 mise exec -- node <scratch>/run-arm.ts inside inside-standing 2
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex YE_BUILD_JOBS=4 mise exec -- node <scratch>/run-arm.ts outside outside-standing 2
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-16-flex YE_BUILD_JOBS=1 mise exec -- node <scratch>/run-arm.ts inside inside-b3-16-flex 1
```

The round's own steps,
in the order an arm runs them,
are the driver's own where the driver has one:

- `create`,
  `prepare` and `destroy` are `recipe()` from `package/git-policy/cli/bin/mvm-guest-host-command.ts`,
  which is the driver's own call,
  so the ZFS recipe's create,
  its OpenZFS 2.4.4 preparation and its destroy are the driver's;
- `source-push` is the driver's `pushWorktreeSnapshot`,
  and `source-snapshot` (the outside arm only) is
  that function's first half:
  the wrapper snapshot and its tarball,
  made before the create so the container can build from it;
- `build` is the driver's own build words from `e2e/lost-event-arms/zed-arms.ts` (`buildScript`),
  which the round's script copies line for line and adds a sampler to;
- `arms` is the driver's case script (`casesScript`) with one line corrected,
  and the driver's marker check (`requireMarkers` on `expectedArmMarkers`);
- `judge` is the driver's `judgeArguments()` run through its own `caseScript`;
- `container-build`,
  `image-build`,
  `wait-for-slot`,
  `artifacts-push` and `unpack` belong to the outside arm and are this round's own,
  built to the proposal page's part "The CachyOS build this revision made" and "What a round's step list becomes";
- `guest-facts` is a read of the machine's own release,
  kernel,
  OpenZFS version,
  vCPU count and `MemTotal`,
  made before its prepare.

Every command the round ran,
as it was run,
is in `readings/`:

- `mvm-create-<arm>-run<N>.txt` and `mvm-destroy-<arm>-run<N>.txt` are `mvm`'s own lines for the machine,
  with the address replaced by `<address>` and the instance identifier by `<uuid>`;
- `guest-facts-<arm>-run<N>.txt` is what the machine answered about itself;
- `guest-build-<arm>-run<N>.log.txt` is the in-guest build's log,
  including the sampler's peak line;
- `container-build-<arm>-run<N>.log.txt` is the container's whole output,
  with its own `memory.peak` and the paths of what it built;
- `lost-event-arm-<arm>-run<N>.log` is the case log the driver pulls back,
  which its marker check reads;
- `lost-event-judge-<arm>-run<N>.log` is the judge's output,
  whose last line the driver reads;
- `listing-counts-<arm>-run<N>.txt` is what a `mvm list` read held:
  how many lines held `vCPUs` and how many began with `ye-`.
  The listing itself is not kept,
  because it names machines of rounds beside this one that may be alive;
- `host-load-before-<arm>-run<N>.txt` is this host's load average and available memory when the arm started;
- `guest-versions-inside-standing-run2.txt` is the guest's own OpenZFS version,
  read after its prepare;
- `guest-lost-event-arm-step-<arm>-run<N>.log.txt` is the case script's own step log,
  which says where it stopped;
- `container-cargo-<arm>-run<N>.log.txt`,
  `container-executables-<arm>-run<N>.txt` and
  `container-needed-<arm>-run<N>.txt` are the container build's cargo output,
  the executables cargo reported,
  and the one the round packed;
- `attempt-error-<arm>-run<N>.txt` is the failure the arm's own script recorded,
  when it recorded one.

`readings/what-each-log-is.md` says the same in one line each.

The runs are numbered as they were made:
`inside-standing` 1 to 4 (run 1 stopped at the driver's `find`),
`outside-standing` 2 and 3 (run 1 holds only the waits for a slot),
and `inside-b3-16-flex` 1 and 2.

## The four facts of each guest

Every machine this round made answered the same way before its prepare,
and every one of them ran the same image and kernel:

- image release:
  `Ubuntu 24.04.4 LTS` (`PRETTY_NAME` in `/etc/os-release`),
  which is the catalogue's `Ubuntu 24.04` the recipe names for `ovh`;
  the create's own line reads `creating mvm-ye-<arm>-<run> (flavor b3-8-flex, image Ubuntu 24.04) in <region>`;
- kernel:
  `6.8.0-136-generic`,
  which the recipe checks against the release it prepares for
  (`the guest 'ye-...' boots kernel 6.8.0-136-generic, which this run prepares against`);
- OpenZFS:
  `2.4.4-1`,
  userspace and module (`zfs-2.4.4-1` and `zfs-kmod-2.4.4-1` from `/opt/openzfs-2.4.4/sbin/zfs --version`);
  before the prepare the guest has no ZFS module loaded at all;
- the size as the create's own line printed it:
  `b3-8-flex` is `2 vCPUs, 8000 MiB (7.81 GiB) of memory,
  which OVHcloud lists as 8 GiB, 50 GB of disk` and the guest's own `MemTotal` is 7,937,928 to 7,937,936 kB;
  `b3-16-flex` is `4 vCPUs, 16000 MiB (15.63 GiB)`,
  and its guest's `MemTotal` is 15,989,956 kB.

The processor every machine answered was `AMD EPYC-Milan Processor`.
`guest-facts-<arm>-run<N>.txt` holds each machine's own answers,
and the region each stood in is not written down:
those lines read `in <region>`.

## The driver's build and arms against the page's list

The proposal page's list that begins "one line for each of the eighteen drivers" says of this driver:

> the lost-event driver:
> builds `--release --tests`,
> and its arm is `cargo nextest run` on the test binary

Three things differ at the tree this round measured:

- the build is `CARGO_BUILD_JOBS=1 cargo build --release --tests --locked --features test-only-switches`
  (`e2e/lost-event-arms/zed-arms.ts`,
  `buildScript`),
  so it caps cargo at one job and passes `test-only-switches`,
  which the page's list records for the fourteen drivers that pass it but not in this driver's own line;
- the arm is **not** `cargo nextest run`:
  the driver's case script starts the built test binary by its path,
  twice over,
  as libtest's own words:
  `/etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets` is a shell script whose body is
  `exec <test binary> --exact zfs_lost_event_zedlet_arm`,
  which ZED runs once per delivery,
  and the judge is `<test binary> --exact zfs_lost_event_triggers_guest --nocapture`;
- the driver's build finds its binary with
  `find target/release/deps -maxdepth 1 -name "native_binary-*" -type f -perm -u+x`,
  and in this crate's workspace the test binary lands somewhere else (see "What the driver's own steps found" below).

So,
for this driver,
a binary built outside the guest can be started exactly the way its arms start one:
the arms already start a file by path.
What stops the outside route is not the start but what the case script needs from the guest.

## What the driver's own steps found

Three defects of the driver or its tree,
each met while measuring,
none of them a route's:

1. **The build's own `find` finds nothing.**
   `cargo build --release --tests` in this crate's workspace
   writes the test binary to `target/release/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash>`,
   not to `target/release/deps/`,
   and the driver's `find target/release/deps` therefore answers nothing
   and the driver's build step stops with `DONE=1`.
   This is the shape the proposal page already records
   for the lock driver's container build ("this crate's test binary is written under
   `target/<profile>/build/<package>/<hash>/out/` and not under `target/<profile>/deps/`").
   The round's own script keeps the driver's `find` first,
   prints its answer
   (`LOST-EVENT driver-find-answer=nothing`) and then falls back to a `find` over the whole `target`
   folder (`LOST-EVENT found-at=...`),
   so the arm can run.
2. **`zfs get` refuses the driver's long options.**
   The case script reads the fixture's GUID with `zfs get --H --parsable --value --property=guid zfsr9/clones/one`,
   and OpenZFS 2.4.4's `zfs get` takes `-H`,
   `-p` and `-o value`,
   with only `-j/--json` having a long form
   (`man/man8/zfs-get.8` at tag `zfs-2.4.4`).
   The guest answers `invalid option` and the case script stops
   before its first case.
   The round's own copy of the script changes that one line to
   `zfs get -H -p -o value guid zfsr9/clones/one` and says so in its log
   (`LOST-EVENT script=the-driver-cases-with-the-zfs-get-line-corrected`).
3. **Nothing gives the case script a ZED to install its zedlet into.**
   The case script writes
   `/etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets` and restarts `zfs-zed.service`;
   the recipe's preparation builds OpenZFS 2.4.4 with `--prefix=/opt/openzfs-2.4.4`,
   so the guest it hands a driver has no `/etc/zfs/zed.d` at all and the script stops at that line.
   Whether it also has no
   `zfs-zed.service` unit is recorded in the case log's own line (`LOST-EVENT zfs-zed-unit=...`) where a
   run reached it.

What each of these means for the arms is stated under "Did the arms pass".

## What the figures say

A result is a ratio to the control run made nearest to it in time,
with the range across the runs of its own arm.
A figure in seconds is context beside it.

`wall-seconds` runs from the first thing the arm waited for to its last result:
for an inside arm that is its `create` line to its `destroy` line,
because the two `mvm list` reads around the machine are not timed steps;
for an outside arm it is its `wait-for-slot` start,
which is why run 2's wall is 2.5 times its billed window.
`build-seconds` is the compile's own window:
the guest's `build-started` to `build-ended`
for an inside arm,
and the container's same two lines for the outside arm.
The host's own `build` and `container-build` rows in `steps.tsv` are longer,
by the tarball copy,
the extraction,
the sampler and the pull of the log,
and the outside arm's host row is longer still because its end is read after the prepare returns.

The control,
`inside-standing` on `b3-8-flex` at one job,
has four runs,
of which the first stopped at the driver's own `find` before any arm (see "What the driver's own steps found"):

- run 1:
  2,539 s billed,
  no build figure,
  because its build step stopped at the driver's `find`;
- runs 2,
  3 and 4:
  2,525,
  2,541 and 2,575 s billed,
  compile windows 1,537,
  1,516 and 1,527 s,
  and peaks 7,276,088,
  7,297,152 and 7,326,144 kB of `AnonPages`;
- the three measured windows spread 50 s,
  which is **2.0 percent** of the control,
  and the three compile windows spread 21 s.

`outside-standing` on `b3-8-flex`,
the container at four jobs,
has **two measured runs**,
numbered 2 and 3
because the arm's run 1 produced no measurement (see "What went wrong in this round's own harness" and the
paragraph after this one):

- run 2:
  billed 924 s,
  which is **0.359** of the control made nearest to it (2,575 s,
  `inside-standing` run 4),
  and wall 2,253 s,
  which is **0.875** of that control's wall because the arm waited 1,322 s for a slot before it could start.
  The container's compile window was 543 s and its peak 9,870,104 KiB
  (9.41 GiB) of the 10 GiB it was given;
  the build finished 126 s before the prepare did,
  so the arm's wait for it was zero,
  and its artifacts tarball was 7,751,150 bytes;
- run 3:
  billed 857 s,
  which is **0.333** of the control nearest to it,
  and wall 864 s,
  which is **0.336** of it,
  because no slot wait stood in front of this one (`wait-for-slot` 0 s).
  Its compile window was 418 s and its `memory.peak` read **10,485,760 KiB,
  exactly the 10 GiB the container was given**:
  a peak that touches the bound is the bound and not a measurement of what the build used,
  and this container finished its build and printed its artifact path all the same;
- so the outside arm's billed ratio is **0.333 to 0.359** of the control and its wall ratio **0.336 to 0.875**,
  and the range in the wall is the slot wait and nothing else.
  Its two compile windows,
  418 and 543 s,
  spread 125 s,
  which is 2.4 times the control's own 50 s spread in minutes and the largest spread this round measured.

`inside-b3-16-flex` at one job,
the job count this build's own peak gives that size:

- run 1:
  billed 2,144 s,
  which is **0.833** of the control nearest to it (2,575 s),
  compile 1,508 s,
  peak 7,442,976 kB,
  `MemAvailable` never below 8,018,812 kB,
  and the swap file never written to;
- run 2:
  billed 2,561 s,
  compile 1,558 s,
  peak 7,441,028 kB,
  and **this window is not the route's figure**:
  the arm's own destroy answered `OVHcloud GET /v1/cloud/project/<project>/instance answered 500:
  Internal server error`,
  so the machine stood for about six more minutes until a destroy by hand
  (2026-11-30T03:05:01 to 03:05:28) took it away.
  The route's figure is run 1's 2,144 s;
- the job count is derived,
  not chosen,
  by the rule of the page's part "A larger size,
  building inside at more jobs":
  the control's largest one-job peak is 7,326,144 kB (6.99 GiB),
  a reserve of 2.0 GiB
  (2,097,152 kB) is left for the rest of the guest,
  and the bigger machine's own `MemTotal` is 15,989,956 kB,
  so `(15,989,956 - 2,097,152) / 7,326,144 = 1.90`,
  which is **one job** — the virtual CPUs cap nothing,
  because memory does.
  So the owner's "bigger machines" correction gives this driver's build **no second job**,
  and what the bigger size delivers is its preparation:
  378 and 403 s against 656 to 686 s on two cores.

What the three figures do not separate:
the control ran at load averages of 66 to 131 while the outside
run started at 6.70 and the `b3-16-flex` runs at 17 and 9,
because this host was full early in the night
and nearly empty later.
The build that the load can touch is the container's,
and only the outside arm has one;
the guest builds run on the rented machine's own cores.

## What the outside arm's first measured shape was, and why it is not in the tables

The arm was run once before the shape above,
and its build ran **before** its prepare instead of beside it,
because the round's script waited on the container build's promise before starting the prepare.
That run's billed window was 1,320 s,
its container step 1,109 s (the compile 559 s and the prepare 669 s,
one after the other),
and its peak read exactly the 10 GiB the container was given.
It is kept in the scratch folder
and **not** in these tables:
it is the sequential variant of the route,
not the route the question asks about.
The script was corrected (the build is started and awaited only after the prepare) and the measured
run is the one with the overlap.
## Did the arms pass

**No arm passed,
in any of the three routes,
and every one of them stopped in the driver's own case script.**
The marker list is nine lines (`expectedArmMarkers` in `e2e/lost-event-arms/zed-arms.ts`),
and not one of them was read in any run,
so `summary.tsv` says `no` on every line.

Three stops,
in the order the runs met them:

- `sh: 21: cannot create /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets: Directory
  nonexistent` (`guest-lost-event-arm-step-inside-standing-run3.log.txt`):
  the guest the recipe prepares has no `/etc/zfs/zed.d`,
  so the case script stops before installing its zedlet;
- with the zedlet placed in the prefix's own folder (`/opt/openzfs-2.4.4/etc/zfs/zed.d`),
  the script gets further:
  `LOST-EVENT zedlet-folder=/opt/openzfs-2.4.4/etc/zfs/zed.d`,
  then `LOST-EVENT zfs-zed-unit=zfs-zed.service disabled enabled`,
  then `LOST-EVENT zedlet-installed=active`,
  and then `the delivery did not arrive` and `DONE=1`
  (`guest-lost-event-arm-step-inside-standing-run4.log.txt`,
  and the same six lines in `guest-lost-event-arm-step-inside-b3-16-flex-run1.log.txt` and
  `guest-lost-event-arm-step-outside-standing-run2.log.txt`).
  So ZED starts with the case's own zedlet installed,
  and the first case's delivery — a `zfs set` of the user property the filter watches — never reaches it,
  and the case script's own `wait_for_deliveries 1` gives up after 30 s;
- the third appears only if the first two are corrected and the script reaches its end:
  it does not,
  so the round cannot say what else the script would meet.

What this means for the measurement,
stated plainly:
**the windows below are real and comparable,
and the arms did not pass.**
The driver's arms cannot pass on this tree,
so a reader who wants the arms' verdict must wait for the driver's own fix;
nothing here is evidence that a route breaks an arm,
and no route is credited or blamed for what the case script does in all three.

What each route did prove about its own binaries:

- the inside routes' build produces a test binary at
  `target/release/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash>`,
  and the case script starts it:
  `/etc/zfs/zed.d` (or the prefix's `zed.d`) held a link-script that ran `--exact zfs_lost_event_zedlet_arm`,
  and ZED forked it;
- the outside route's container-built binary **starts and runs in the guest**:
  the run's own unpack step extracted it at
  `target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash>`,
  wrote that path into `/opt/lost-events/binary`,
  and the case script ran it to the same `zedlet-installed=active` line,
  so `GLIBC_2.39` from the CachyOS image with `cargo-zigbuild` is what the guest's Ubuntu 24.04 has,
  on that guest's `AMD EPYC-Milan Processor`;
- the outside route's arms step is the driver's own except for the case script's first line and its zedlet folder,
  and a binary built outside needed **no change** to the way the arm starts it,
  because the arm already starts a file by path.

## The slots, the image, and this host's load

Twenty-two rounds asked this machine for container builds in the same hours,
and a container build or an image build here runs only while it holds one of two slot files:

```sh
# the host, by this round's own script
flock --exclusive --nonblocking --conflict-exit-code 200 <slot-one> <the build's command>
flock --exclusive --nonblocking --conflict-exit-code 200 <slot-two> <the build's command>
```

The image the outside route builds in is shared by every round measuring it:
the first round to hold a slot builds it under the tag `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
and a round
that finds the tag standing uses it and says so.

- At 2026-11-29T20:18:49-05:00 this round took slot two for that image build and waited 1,614 s
  (20:20:24 to 20:47:18) for a slot;
  when it held one,
  the tag **stood**,
  built by another round that had held slot one,
  so this round ran no image build and its `image-build` step is absent from `steps.tsv`.
  The `wait-for-slot` line under `outside-standing` run 1 is that wait,
  `host-only` in its `size` column
  because no machine of this round existed yet.
- The outside arm's own waits for a slot,
  each recorded as a `wait-for-slot` line:
  1,162 s (2026-11-30T00:54:43 to 01:14:05) before the attempt whose build ran before its prepare,
  and 1,322 s
  (01:41:47 to 02:03:49) before the measured run.
  Two further attempts were ended while they waited,
  at 23:53 and 01:04,
  so their waits are not lines.
- The container build that the measured run used ran from 2026-11-30T02:05:33-05:00 (the step's start) to
  its own `container-build-finished 2026-11-30T07:14:53+00:00`,
  559 s,
  and its own `build-started` to `build-ended` window is 543 s.
  It peaked at 9,870,104 KiB (9.41 GiB) of the 10 GiB it was given,
  so it was not ended at its memory bound and no two-job rerun was made.
- This host's load average and available memory when each arm started are in `host-load-before-<arm>-run<N>.txt`.
  The measured outside run started at 01:41:47 with a load average of 6.70 and 24.7 GiB of 61.7 GiB available;
  the control runs started at 22:03 to 22:55 with load averages of 66 to 131;
  the `b3-16-flex` runs started at 00:12 and 02:22 with load averages of 17 and 9.
  The container is given 4 CPUs and 10 GiB by the words the brief fixes,
  and its scope `MemoryMax=16G`,
  `CPUQuota=400%`,
  `TasksMax=2048`,
  `IOWeight=1`,
  `RuntimeMaxSec=5400`.

## What each route stores for good and gives up, as this driver would run it every day

### `inside-standing`

- Stores for good:
  nothing beyond today's tree;
  the driver builds in its guest with its own words.
- Gives up:
  the machine's minutes.
  Its build is the longest step of the round and runs where the clock is running,
  and the machine holds one of the project's places for the whole round.

### `outside-standing`

- Stores for good:
  a container image,
  under the shared tag `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
  holding `base-devel`,
  `binutils`,
  `file`,
  `jq`,
  `zig`,
  `cargo-zigbuild` and the guest recipe's pinned Rust 1.100.0;
  a way to start a driver's arms from a binary built outside (here,
  a line in the case script that reads the binary's path,
  which this driver already has);
  and a push of the artifacts tarball into the guest.
  It also stores the driver's build words in a second place,
  since the container's words are the driver's words plus `--target x86_64-unknown-linux-gnu.2.39` and a job count.
- Gives up:
  the guest's own toolchain as the thing that produces the tested bytes,
  so a guest built from a different glibc than the container's target would refuse the binaries;
  a `target` folder in the guest whose layout matches the driver's `find`;
  and,
  on this route,
  a round waits for a slot on the building machine before it may start its machine at all.

### `inside-b3-16-flex`

- Stores for good:
  the size a round names (one value in the command that starts the round),
  and a job count that is no longer the driver's own (`CARGO_BUILD_JOBS`),
  which for this driver needed a script of the round's to change,
  because the driver fixes its build's job count in its own file.
- Gives up:
  the smallest size's fit,
  two of the project's small places for every big one,
  and about 1.8 times the money an hour (CA$0.179685 against CA$0.09799),
  which no figure here weighs.

## What this round did not measure, and why

- a second measured run of `outside-standing`:
  the two slot files were held by other rounds for 19 to 22 minutes at a time,
  and the runs that did reach a slot each held a rented machine for 15 minutes.
  The waits are recorded (`wait-for-slot`),
  and the sequential variant is kept as context,
  but one measured run is what this round has for that arm;
- any arm that passed:
  none did,
  for the driver's own reasons (see "Did the arms pass"),
  so no figure here says a route runs the driver's cases to their end;
- the image build's own time:
  another round held slot one and built the shared tag,
  which stood when this round first held a slot,
  so `image-build` is absent from `steps.tsv` and its cost is that other round's figure;
- a container build at two jobs:
  the container was never ended at its memory bound,
  so the brief's rerun at two jobs was not owed.
  The sequential variant's peak did read exactly 10,485,760 KiB,
  the bound it was given,
  and that container nevertheless finished,
  so a peak that equals the bound is not by itself a kill;
- the outside route at any job count but four:
  the brief fixes four,
  and this round ran no other count,
  so nothing here says what three or two jobs would cost;
- a job count above one for the inside route on `b3-8-flex`:
  the driver fixes `CARGO_BUILD_JOBS=1` in its own file,
  and this round changed it for the `b3-16-flex` arm only,
  by the rule that gave that arm one job
  as well;
- the preparation kept,
  the kept machine,
  the snapshot at the provider,
  and every other option of the page:
  none was measured here;
- the time a person's own driver fix would take:
  the three defects below are the work that stands between this driver and a passing arm,
  and this round did not fix them in the tree.

## What went wrong in this round's own harness

Two failures of the round's own script,
kept here because they shaped the evidence:

- **A doubled `systemd-run`.**
  The round's script started container work as `systemd-run systemd-run --user --scope ...`:
  the program's name was both the program and the first of its words,
  so the outer `systemd-run` carried no `--user`,
  asked the system service manager for a transient unit,
  and polkit put a password dialog on the owner's screen about once a minute from 21:23 to 21:29.
  The coordinating session froze the arm's scope at 21:33:03 and this round killed it,
  destroyed the machine by name,
  corrected the script (the scope words begin at `--user`;
  a guard refuses the doubled shape before any spawn),
  removed the retry that repeated the request,
  and ran the arm again.
  The refused attempt's logs are not in this folder and its rows are not measurements;
  the `wait-for-slot` line of `outside-standing` run 1 is the one row kept from that period,
  because the wait it records is real (the image's slot).
- **A wrong reading of the first refusal.**
  At 20:18 the script read `Failed to start transient service
  unit: Connection timed out` as a busy account manager and tried again.
  It was the password dialog expiring.
  The comment that said so is gone with the retry.
