# The `start-probe` driver's round with its build inside, outside, and inside on a bigger size

Unapproved and non-final.
An agent wrote this folder and the owner declares the work complete.
Nothing here is a recommendation:
a round that ranks the routes from every round's figures runs after this one.

What it holds:
three arms of one guest round of `package/git-policy/cli/e2e/start-probe-guest.ts` (the `start-probe` driver),
each run twice in the same hours beside the others,
on the branch this folder is committed on.
Every figure in seconds is the context beside a ratio to the control arm.

## What was run, and when

The branch is `docs/git-policy-cli-guest-build-measurement-the-start-probe-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
made from `main` at `a0c3186926`,
and the driver files it drives were read at that commit.
The worktree is `<worktree>`;
this round's scratch folder was `<round folder>`,
which expires a day after its last change,
so everything this reading rests on is copied into this folder.
No source file of any package changed:
the folder this file sits in is the round's whole commit.

The six rounds ran in this order,
one machine alive at a time:

- `inside-standing` run 1 and run 2:
  today's route,
  the driver's own steps on `b3-8-flex`,
  from the create to the destroy;
- `inside-b3-16-flex` run 1 and run 2:
  the same build inside a `b3-16-flex` machine at four jobs;
- `outside-standing` run 1 and run 2:
  the same source built in a container on this machine while a `b3-8-flex` machine is created and prepared,
  the binaries pushed in,
  and the driver's own arms started from them.

The briefed order was inside,
outside,
bigger,
and the three again.
Two slot files were held by other rounds' container builds when the first round ended,
so the bigger arm ran before the first outside arm and the second round of each followed;
every arm still ran inside the same hours as a control run of `inside-standing`.

The driver runs against `ovh` as it stands:
every one of its steps,
the create included,
was started by the driver's own command line,
and the eight creates took 63 to 108 s.
The page's part "What these rounds did not measure" says a driver's create cannot run on this backend because the recipe bounds it at 120 s;
at this tree the bound is 300 s (`e2e/create-the-machine-step.ts`,
`CREATE_BOUNDS.createMs`),
so that limit is gone.
The clock of each step is in `steps.tsv`,
read from this host with `date --iso-8601=seconds`,
and the arm logs behind every line are in `arm-logs/`,
one folder a round.

## The three arms as commands a reader can repeat

A driver started by hand is not handed the provider's five names;
`mise exec --` in front of the `node` command is.
That was checked before the first create with a step that makes nothing:
a bare `node e2e/start-probe-guest.ts bogus-step --name yo-x` answered `Error: no backend named: a guest driver drives libvirt, ovh, and MVM_BACKEND or --backend must name one of those`,
and `MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts bogus-step --name yo-x` answered the driver's own `unknown step 'bogus-step'; use create, prepare, red, probe-dataset, green, ...`,
which is its step table.
No task of any package names this driver (`package/git-policy/cli/mise.toml` has no `e2e:start-probe`),
and this round added none.

The size is named in the environment,
which is the value a round names today,
and the regions are the eight that are not the first in the order `mvm --backend ovh update` printed,
so the six rounds beside this one that measure the sizes of 8 and 16 vCPUs keep the first region's quota:

```sh
# package/git-policy/cli: the size and the regions every arm of this round named
export MVM_BACKEND=ovh
export MVM_OVH_FLAVOR=b3-8-flex
export MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1
```

The `inside-standing` arm is the driver's own steps,
one command each:

```sh
# package/git-policy/cli: the steps this round timed for one arm
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts create --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts prepare --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts probe-dataset --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts green --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts no-configuration --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts destroy --name <guest> --log-dir <dir>
```

`green` runs the driver's own build before its arm,
because it was not given `--no-build`,
and the build is the one step of the driver that this round could not time from the outside:
`green` pushes the source and runs the two `cargo build` lines itself,
so the build's own line in `steps.tsv` is the whole of `green`'s work before the arm.
That is why the two inside arms' build figures are read from the guest's own log (`arm-logs/<arm>-run-<n>/guest-crate-build.log.txt`,
whose two `Finished` lines are cargo's own),
and why the `build` line in `steps.tsv` is `green`'s whole work before its arm.
`arm-logs/<arm>-run-<n>/guest-build-times.log.txt` is the guest's `stat` on its two build logs and on the two binaries they made,
written to cross-check the build's clock against this host's;
its times of day are the one reading this round's own mask destroyed (see "What each file is"),
so no figure here rests on it.

The sampler is this round's own guest script,
started through the drivers' shared detached-script helper (`package/git-policy/cli/bin/mvm-guest-detached-script.ts`,
`nameCheck: 'launcher'`):

```sh
# package/git-policy/cli: the sampler, one line every five seconds into the guest's /mnt/shared
while :; do
  if test -f /mnt/shared/stop-the-sampler; then break; fi
  now=$(date --iso-8601=seconds)
  anon=$(awk '/^AnonPages:/ { print $2 }' /proc/meminfo)
  avail=$(awk '/^MemAvailable:/ { print $2 }' /proc/meminfo)
  swapfree=$(awk '/^SwapFree:/ { print $2 }' /proc/meminfo)
  swaptotal=$(awk '/^SwapTotal:/ { print $2 }' /proc/meminfo)
  echo "sample $now AnonPages=$anon MemAvailable=$avail SwapFree=$swapfree SwapTotal=$swaptotal"
  sleep 5
done
```

The `outside-standing` arm replaces the driver's build with a container build on this machine,
and gives the two arm steps `--no-build`:

```sh
# this machine: one container build, in its own scope, under one slot file
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no --quiet \
  --property=MemoryMax=10G --property=CPUQuota=450% --property=TasksMax=4096 \
  --property=IOWeight=1 --property=RuntimeMaxSec=3600 \
  podman run --rm --interactive --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
  --volume <log folder>:/src:ro --volume <log folder>/container-out:/out:rw \
  localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 /bin/sh -c '<the build below>'
```

```sh
# the container's own words: the driver's two build words, at the driver's crate path, aimed at the guest's glibc
export PATH=/root/.cargo/bin:$PATH
mkdir --parents /opt/git-policy-cli-start-probe
tar --extract --gzip --file /src/subject.tar.gz --directory /opt/git-policy-cli-start-probe
cd /opt/git-policy-cli-start-probe/package/git-policy/cli
cargo zigbuild --release --locked --features test-only-switches --bins --jobs 4 \
  --target x86_64-unknown-linux-gnu.2.39
cargo zigbuild --release --locked --bin monochromatic-git-policy-cli \
  --features test-only-switches,start-probe-raised-deadline --target-dir target/raised-deadline \
  --jobs 4 --target x86_64-unknown-linux-gnu.2.39
```

The build holds one of the two slot files for its whole life,
and the machine's create is issued only once one is held,
so a wait for a slot is never inside a rented machine's billed window:

```sh
# this round's slot files, on this machine
flock --exclusive --nonblocking --conflict-exit-code 200 \
  /home/user/temp/agent/guest-build-measurement-of-2026-11-29-two-slots-for-container-builds-on-this-machine/slot-one \
  <the container build's command>
```

and the guest steps again,
from the pushed binaries:

```sh
# package/git-policy/cli: the outside arm's guest steps
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts create --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts prepare --name <guest> --log-dir <dir>
mvm --backend ovh push <guest> <subject.tar.gz> /mnt/shared/subject.tar.gz
mvm --backend ovh push <guest> <gb-artifacts.tar.gz> /mnt/shared/gb-artifacts.tar.gz
# in the guest: unpack the tree at the crate path, then the two binaries over it
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts probe-dataset --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts green --name <guest> --log-dir <dir> --no-build
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts no-configuration --name <guest> --log-dir <dir> --no-build
MVM_BACKEND=ovh mise exec -- node e2e/start-probe-guest.ts destroy --name <guest> --log-dir <dir>
```

`--no-build` is the driver's own switch;
the arms it skips the build for are the driver's own arms,
and no arm changed.

The `inside-b3-16-flex` arm is the same guest steps with the driver's own build words run from this round's script,
and only the job count added (`--jobs 4`).
The script is the arm's `arm-logs/<arm>-run-<n>/guest-crate-build.log.step.sh`,
and its two `cargo build` lines are the driver's own two,
copied from `e2e/start-probe-arms/crate-build.ts`,
with `--jobs 4` and two clock lines added.

## The four facts of each machine

Every machine answered these before its preparation was trusted (`arm-logs/<arm>-run-<n>/guest-facts.log.txt`):

- the image release:
  `Ubuntu 24.04.4 LTS`,
  on every machine of this round;
- the kernel:
  `6.8.0-136-generic`,
  on every machine,
  and the recipe's prepare compared it with the one it prepares against before it ran;
- the OpenZFS version:
  the reading taken before the preparation says `zfs-kernel-module=absent` and `openzfs-userspace=absent`,
  because the preparation is what installs OpenZFS 2.4.4;
  the preparation's own log is `arm-logs/<arm>-run-<n>/guest-prepare.log.txt` and the toolchain's is `arm-logs/<arm>-run-<n>/guest-toolchain.log.txt`;
  this round did not read the loaded module's version line after the preparation,
  which is the one gap in these four;
- the size as the create's own line printed it:
  `b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour` and `b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory, which OVHcloud lists as 16 GiB, 50 GB of disk), 0.179685 CAD per hour`,
  whole lines in `arm-logs/<arm>-run-<n>/mvm-create.log.txt`.

Every machine was destroyed by its own name,
and the listing after each destroy is counted in `arm-logs/<arm>-run-<n>/mvm-list-after-destroy.log.txt.counts`,
whose `lines-beginning-yo-` is zero on all six.

## What the driver's arms start, and how a binary built outside is started that way

The driver's arms start no `cargo nextest run` and no `cargo test`.
They start the built wrapper by its path,
with the words that select its root mode:

- `e2e/start-probe-arms/probe-fixture.ts:36` declares `handler` as the crate path followed by `package/git-policy/cli/target/release/monochromatic-git-policy-cli monochromatic-git-policy-cli zfs-root`;
- `e2e/start-probe-arms/probe-fixture.ts:30`:
  `export const crateDirectory = '/opt/git-policy-cli-start-probe';` - every arm writes `H='${handler}'` and runs `$H start-probe` (for example `green-arm.ts`,
  the arm's own line ` ${handler} start-probe > /root/probe-run.log 2>&1 || true`);
- the one arm that needs the raised-deadline build names it the same way at `e2e/start-probe-arms/probe-fixture.ts:48`,
  under `${crateDirectory}/package/git-policy/cli/target/raised-deadline/release/`;
  that build is used by the `timings` and `timings-boot-first` steps,
  which this round did not run.

So a binary built outside is started the way the arm starts it by putting its bytes at that path and that name,
and the arm script then starts them with no change.
`arm-logs/outside-standing-run-1/guest-place.log.txt` is the guest's own answer that it holds them there:

```text
# the guest, after the push: the two files at the paths the arms start
9c62b24347e98b321cd98336fdd7dc41e5d142aed3b8bd118a7ec96f23214ca4  /opt/git-policy-cli-start-probe/package/git-policy/cli/target/release/monochromatic-git-policy-cli
32543272 /opt/git-policy-cli-start-probe/package/git-policy/cli/target/release/monochromatic-git-policy-cli
cargo=none-on-PATH
triple-folder=absent
```

and the arms passed from those bytes with all their marker lines:
`arm-logs/outside-standing-run-1/guest-green.log.txt` holds the 14 `PROBE`/`GREEN` markers and `arm-logs/outside-standing-run-1/guest-no-configuration.log.txt` the 6 `NO-CONFIGURATION` markers.

What stops the driver as it stands from doing that itself,
and what this round's own step did in its place:

- the driver has no step that places a binary built elsewhere:
  its build step is `buildInGuest` (`e2e/start-probe-arms/crate-build.ts`),
  which pushes the source and runs the two `cargo build` lines in the guest;
- `--no-build` skips that step whole,
  and the push with it,
  so with `--no-build` alone the guest holds no `/opt/git-policy-cli-start-probe` at all,
  and every arm would fail at `$H start-probe` with the shell's `not found`;
- `cargo zigbuild --target` writes under `target/x86_64-unknown-linux-gnu/release/` and not `target/release/`,
  which is the path the arms name,
  so the pushed bytes have to be moved to the arms' path;
  nothing in the driver does that.

Nothing else stops it:
the arms need the fixture `probe-dataset` makes,
not the build,
and the outside arm ran `probe-dataset` with `--no-build` before its arms and passed.

## Every wait for room

None.
No create of this round was refused for room.
Three creates met a region whose quota could not hold a machine and moved on inside the same create:
the first lines of `mvm-create.log.txt` in `arm-logs/inside-b3-16-flex-run-1/` and in `arm-logs/outside-standing-run-2/` say a region had no room and name the one the machine was made in;
the copies here mask every region name,
so a reader sees `<region>` in both places.
Those are the provider's own words in the create's log,
not a wait,
and a create that moves on costs the seconds its log shows,
which are inside the `create` line.

## The build inside on each size, and the job count the bigger one gets

`inside-standing` (2 vCPUs,
8000 MiB,
cargo's own job count,
which is 2 there):

- the driver's build step,
  whole,
  including its source push:
  935 s and 954 s;
- the two `cargo build` lines from cargo's own `Finished` lines:
  7m 06s and 7m 04s in run 1,
  and 7m 28s and 7m 18s in run 2;
- the build-time reading from the guest's own `stat`:
  run 1 04:00:19.5 to 04:14:30.8 in the guest's clock,
  which is 851.3 s in run 1 and 887.7 s in run 2 for the two builds and their bookkeeping;
- the peak from the sampler inside the build window:
  `AnonPages` 2,745,776 KiB (2.62 GiB) in run 1 and 2,801,360 KiB (2.67 GiB) in run 2,
  `MemAvailable` never below 4,621,420 KiB (4.41 GiB) in run 1 and 4,617,448 KiB (4.40 GiB) in run 2,
  and no sample with any swap written.

`inside-b3-16-flex` (4 vCPUs,
16000 MiB,
4 jobs):

- the driver's own build words at `--jobs 4`,
  whole,
  including the source push:
  644 s;
- cargo's own `Finished` lines:
  4m 59s and 4m 55s;
- the peak:
  `AnonPages` 3,004,796 KiB (2.87 GiB) in run 1 and 3,028,860 KiB (2.89 GiB) in run 2,
  `MemAvailable` never below 12,388,532 KiB (11.82 GiB) in run 1 and 12,336,672 KiB (11.76 GiB) in run 2,
  and no sample with any swap written.

The job count is the rule of the page's part "A larger size,
building inside at more jobs":
the one-job build's own peak,
a reserve of 2.0 GiB for the rest of the guest,
and the machine's virtual CPUs.
This driver's build leaves cargo's own count to cargo,
so the one-job peak is not a figure this round measured;
the peak it did measure is the two-job one,
2.62 GiB,
and the derivation runs from the per-job demand that peak implies:

- the guest's own `AnonPages` before the build began was about 0.3 GiB (its samples sit at 266,808 KiB and 552,280 KiB around the preparation's end),
  so two rustc and cargo together took about 2.3 GiB,
  which is 1.16 GiB a job;
- 15.25 GiB of `MemTotal` less the 2.0 GiB reserve is 13.25 GiB,
  which holds eleven jobs of 1.16 GiB;
- the 4 virtual CPUs cap it at 4.

The same answer comes from the more conservative reading,
that one job costs what the whole four-job peak divided by four would say:
13.25 / 2.87 is 4.6,
which the virtual CPUs cap at 4 again.
So the job count is 4,
and it is also what cargo's own count gives on a machine of 4 vCPUs,
which is why the driver's words needed only the explicit `--jobs 4`.

## The container build outside

The image is `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
which another round of the night had already built under that shared tag when this round began;
this round built no image and says so,
so there is no `image-build` line in `steps.tsv`.
What it holds is the CachyOS image the repository's own resolver picks for this host,
with `base-devel`,
`binutils`,
`file`,
`jq`,
`zig` 0.17.1 and `cargo-zigbuild` 0.24.1,
and the recipe's pinned Rust 1.100.0 from its own `rustup-init` archive,
which is the shape the page's part "The CachyOS build this revision made" states;
`arm-logs/outside-standing-run-1/container-build.log.txt` starts with the `cargo --version` the build ran with.

Measured,
in run 1 and in the failed attempt of run 2:

- the whole container,
  from the slot being taken to the container's own last line:
  409 s in run 1 and 471 s in run 2,
  of which cargo's two `Finished` lines are 3m 34s and 3m 11s in run 1 and 3m 32s and 4m 12s in run 2;
  the attempt of run 2 that the preparation stopped took 360 s;
- its `memory.peak`:
  5,814,452,224 bytes (5.42 GiB) in run 1,
  4,204,908,544 bytes (3.92 GiB) in run 2,
  and 5,821,992,960 bytes (5.43 GiB) in run 2's first attempt,
  which is the container's own cgroup figure and counts page cache as well as a compile's own memory,
  so it is not the same quantity as the guest's `AnonPages`;
  the two runs range 1.50 GiB on the same input,
  which is this machine's own load moving under the build;
- the two artifacts:
  32,543,272 bytes and 32,539,792 bytes,
  each needing `GLIBC_2.39`,
  which is the guest's own glibc,
  naming the driver's crate path 103 times and this host's checkout none;
- the load and the free memory of this machine when the build was issued:
  load average 13.43,
  15.9 GiB of `MemAvailable` (run 1,
  `arm-logs/outside-standing-run-1/host-load-at-build.txt`),
  and load average 14.27 with 19.0 GiB free (run 2,
  `arm-logs/outside-standing-run-2/host-load-at-build.txt`),
  and load average 6.95 with 35.0 GiB free (run 2's first attempt,
  `arm-logs/outside-standing-run-2-first-attempt-stopped-at-the-preparation/host-load-at-build.txt`),
  on a host that holds 32 processors and 61.7 GiB.

What the slot cost:
781 s in run 1,
which is 13.0 minutes,
and this is the figure the owner's correction asks for on this route,
because a machine that builds every driver's binaries once makes every other round wait for it.
The wait is in `wall-seconds` and not in `billed-seconds`,
because the create is issued only once the slot is held.

## What the six rounds found

Two runs of each arm,
all six finished,
and every arm's own marker lines were read in its own log:
`arms-passed` is `yes` on all six lines of `summary.tsv`.

`inside-standing`,
today's route,
is the control:

- run 1:
  billed 1927 s (32.1 minutes),
  build 935 s,
  `AnonPages` peak 2,745,776 KiB (2.62 GiB);
- run 2:
  billed 1894 s (31.6 minutes),
  build 954 s,
  peak 2,801,360 KiB (2.67 GiB);
- the two range 33 s,
  which is 1.7 percent of the slower one,
  and that is this round's yardstick:
  a difference smaller than 33 s of billed window is no finding here.

`outside-standing`:

- run 1:
  billed 929 s (15.5 minutes),
  which is 0.49 of the control run made nearest to it in time;
  the container build 409 s,
  its `memory.peak` 5.42 GiB,
  the slot wait 781 s;
- run 2:
  billed 961 s (16.0 minutes),
  0.51 of its control;
  the container build 471 s,
  its peak 3.92 GiB,
  the slot wait 1242 s;
- so the machine's billed window is half the control's,
  0.49 to 0.51,
  and both runs sit outside the control's own 1.7 percent spread;
- the wall clock tells the other half:
  1718 s and 2211 s against 1927 and 1894,
  which is 0.91 and 1.17 with the slot wait counted.
  One run came in shorter than its control and the other longer,
  so in these hours on this machine the route with the fewest billed minutes was not the route with the fewest minutes on the clock.

`inside-b3-16-flex`:

- run 1:
  billed 1306 s (21.8 minutes),
  0.68 of its control;
  build 644 s;
  `AnonPages` peak 3,004,796 KiB (2.87 GiB);
- run 2:
  billed 1119 s (18.7 minutes),
  0.59 of its control;
  build 528 s;
  peak 3,028,860 KiB (2.89 GiB);
- so a bigger machine building at four jobs takes 0.59 to 0.68 of the control's billed window,
  and its build is 528 to 644 s against the control's 935 to 954 s,
  which is 0.55 to 0.69 of the build's own time.

One figure is the same in both outside runs and is worth stating apart:
the two artifacts' sha256 are identical in run 1 and run 2,
so the container's build is reproducible on this crate,
and the guest started the same bytes in both runs.

## What each route stores for good and gives up

These are the three routes as the driver would run them every day,
not as this round's scripts ran them.

`inside-standing`,
today's route:

- stores for good:
  nothing.
  The driver's build words carry no job count,
  so the machine's cores decide it;
  the crate path is the constant the driver already has,
  and the guest installs the Rust toolchain in its preparation,
  which the recipe owns;
- gives up:
  the machine's billed window carries the build,
  which is 935 and 954 s of 1927 and 1894 s,
  so about half of every round is a compile on a 2 vCPU machine,
  and the preparation must install a toolchain the arm's build uses only there.

`inside-b3-16-flex`:

- stores for good:
  the size named in each round's command (`MVM_OVH_FLAVOR=b3-16-flex`) and a job count of 4,
  which today is cargo's own count on 4 vCPUs and so needs no file changed;
  16000 MiB of one region's quota for each machine alive;
- gives up:
  three of the five `b3-8-flex` places a region of 25 GB holds,
  because 16 GB packs once where 8 GB packs three times,
  the guarantee that a round fits the smallest size,
  and about 1.8 times the money an hour,
  which the owner's rule does not weigh.

`outside-standing`:

- stores for good:
  a container image on this machine (one tag,
  shared by every round of the night),
  a helper that issues the container build and pushes its artifacts (none exists on `main`;
  the page says no helper is built until the owner accepts the measured design),
  the artifacts' paths,
  which have to be the arms' own two paths and not the target-triple path cargo writes,
  and a slot discipline on this machine,
  which is one file and a rule:
  two builds at a time,
  hold the slot before the create;
  and the guest must keep the Rust toolchain out of its preparation only if someone later measures that,
  which this round did not;
- gives up:
  this machine's memory and four of its processors while the build runs,
  5.42 GiB at the container's peak for a load-average-13 host,
  a wait for a slot that was 781 s in run 1,
  longer than the machine's own billed window,
  the guest's own proof that the crate builds on the image the guest runs,
  and the round's independence from this host:
  a round whose build waits on a slot,
  or whose build fails here,
  bills nothing less for it.

## What each file is

- `steps.tsv`:
  one line a step,
  in the shape the brief names,
  with this host's clock at both ends.
  A step this round added has a name of its own:
  `facts` (the machine's own answers),
  `sampler-start`,
  `sampler-stop`,
  `pull` (the sampler's log),
  `build-times` (the guest's `stat` on its two build logs and binaries),
  `snapshot` (the source tarball the container builds),
  `place` (the pushed bytes at the arms' paths),
  and `probe-dataset` (the driver's own step that makes the pool,
  the datasets and the configuration).
- `summary.tsv`:
  one line an arm and run,
  with the billed and wall seconds,
  the build's seconds and peak,
  whether the arms passed,
  and the two ratios.
  `billed-seconds` runs from the create's own start to the destroy's end;
  `wall-seconds` runs from the first step line's start to the last step line's end,
  which for the two inside arms is the create and for the outside arms the source snapshot,
  so it holds the slot wait;
  `build-peak-kib` is the guest's `AnonPages` peak inside the build's window for the inside arms and the container's `memory.peak` for the outside arms,
  and the two are not one quantity.
- `arm-logs/<arm>-run-<n>/`:
  every log of that round,
  named for what it holds.
  The driver's own are `guest-prepare.log.txt`,
  `guest-build.log.txt`,
  `guest-crate-build.log.txt`,
  `guest-crate-build.log.step.sh`,
  `guest-probe-dataset.log.txt`,
  `guest-green.log.txt`,
  `guest-no-configuration.log.txt`,
  `mvm-create.log.txt`,
  `mvm-destroy.log.txt` and the listings;
  this round's own are `guest-facts.log.txt`,
  `guest-memory-samples.log.txt`,
  `guest-build-times.log.txt`,
  `build-peak.txt`,
  `host-load-at-build.txt`,
  `guest-place.log.txt`,
  `container-build.log.txt`,
  `container-build.log.txt.command`,
  `host-package.log.txt`,
  `mvm-list-before-create.log.txt.counts` and `mvm-list-after-destroy.log.txt.counts`.
- Two folders are a stopped attempt rather than a run:
  `arm-logs/inside-standing-run-2-first-attempt-stopped-by-a-provider-500/` and `arm-logs/outside-standing-run-2-first-attempt-stopped-at-the-preparation/`.
  The first holds the provider's `500` that answered the by-name lookup two steps after its create;
  the second holds the ssh stream that timed out in the middle of the guest's toolchain download.
  Their `create` lines stay in `steps.tsv`,
  and `summary.tsv` measures the attempt the last create of that run began.
- Every file is masked:
  machine identifiers,
  addresses,
  region names and this round's own paths are replaced.
  One reading did not survive that mask:
  this round's script matched an IPv6 address on three colon-separated groups as well,
  so every `HH:MM:SS` inside every log became `<ipv6>`.
  The masks were applied once,
  in place,
  so the logs now show a sample's values and its order but not its time of day;
  the labels another round's listing printed are replaced as well,
  because the brief allows only the label this round gave a machine,
  and only once that machine is destroyed;
  `steps.tsv` is the record of every step's clock and was not touched,
  each `build-peak.txt` still states the peak its window held,
  and the two `container-build-finished` lines were written back from `steps.tsv`,
  which is where their values came from.
  The sampler's own absolute times,
  and the guest's `stat` readings,
  cannot be recovered.

## What was not measured, and why

- The loaded OpenZFS module's version line in each guest.
  The reading taken before the preparation says the module is absent,
  and the preparation's own log is the evidence that OpenZFS 2.4.4 was built there,
  but the four facts ask for the version the guest ran.
- The arms the driver has but this round did not run:
  `red`,
  `m1-key`,
  `m1-read-write`,
  `m2-controls`,
  `m3-kill`,
  `m7-scan`,
  `m9-busy`,
  `gate-skip`,
  `timings` and `timings-boot-first`.
  `green` runs the probe five times,
  the disabled control five times,
  the held-source control,
  the absent-source reading,
  the filtered refusal,
  the timed-out hold and the killed mode in one script,
  and `no-configuration` runs the no-file reading and the renamed-away reading;
  those two are the driver's two proven arms,
  and their logs are what `arms-passed` reads.
  The other eight steps are nine to twenty-five minutes more per run,
  and this round ran six rounds.
- The `timings` arm is also the only user of the raised-deadline build,
  so that binary was built and pushed in the outside arm and started by no arm.
- Any figure for a route that keeps a prepared machine or a snapshot at the provider.
- Any second container build at another job count,
  and any build of a heavier driver:
  this round made two builds,
  both of this driver's own two `cargo build` lines.
- Whether one job's own peak for this build is what the derivation assumed;
  the two-job peak stands in for it.
