# The `zfs-step-22-measurements` driver's round, measured 2026-11-29

**This work is unapproved and non-final.
It was done and checked by an agent,
and the owner declares completion.**
It reports what one measurement round measured,
what it could not measure,
and why,
and it makes no recommendation:
a round that ranks every route from every round's figures runs after this one.

This folder is one of the twenty-five measurement rounds started together on
2026-11-29,
and it is this round's own:
`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/measured-2026-11-29-driver-zfs-step-22-measurements/`.

## What was asked, and what was measured

One thing:
what a round of the `zfs-step-22-measurements` driver
(`package/git-policy/cli/e2e/zfs-step-22-measurements-guest.ts`)
costs with its build inside the rented machine,
with its build outside it in a container on this machine,
and inside on a bigger machine,
the three measured beside each other in the same hours.

Three arms, two runs each,
in the order the brief named them:
`inside-standing`,
`outside-standing`,
`inside-b3-16-flex`,
and the three again.

## The driver's arms cannot run on `ovh`, and no arm passed

The driver refuses every step on the rented backend,
before it makes anything,
with its own line
(`package/git-policy/cli/e2e/step-22-arms/host-shared-log.ts`,
`refuseAHostSideRead`,
read from `node e2e/zfs-step-22-measurements-guest.ts create --backend ovh`,
2026-11-29T20:55:05-05:00):

```text
# the driver's own refusal, `create` on the `ovh` backend
Error: step 'create' reads the host's own side of the guest's shared folder, and backend 'ovh' keeps that folder inside the guest: this driver waits by reading the folder's file from this host, which only a libvirt guest mounts
```

So every arm of this folder has `arms-passed` = `not-run`.
What each arm measured instead is the driver's own build,
on machines the ZFS binding's recipe created and prepared,
with this round's own script starting the build
(`package/zfs/request-to-openzfs-kernel-device:e2e`,
the recipe's `create`, `prepare` and `destroy` steps).

The driver has no `mise` task:
`package/git-policy/cli/mise.toml` holds none for it,
and `package/git-policy/cli/e2e/README.md`, "The step 22 measurement driver",
says so ("no task runs the driver, so a round that needs the numbers again runs
it by hand").

## What the driver's build is, read from the file as it stands

`package/git-policy/cli/e2e/step-22-arms/crate-build.ts`:

- it pushes a repository-shaped snapshot of this checkout
  (`bin/native-wrapper-snapshot.ts`'s entry list, 7 crates)
  and unpacks it at `/opt/step22-measurement`
  (`e2e/step-22-arms/measurement-fixture.ts`, `crateDirectory`);
- it adds a 6 GiB swap file (`bin/mvm-guest-bounds.ts`, `SWAP_GIBIBYTES = '6G'`)
  before it compiles;
- its build words are
  `CARGO_BUILD_JOBS=1 cargo build --release --tests --locked`,
  run in `/opt/step22-measurement/package/git-policy/cli`,
  its output in `/root/step22-build.log`;
- its bound is 7,200,000 ms
  (`measurement-fixture.ts`, `crateBuildTimeoutMilliseconds`).

Against the proposal page's part "How many builds, and with what job count"
(`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`),
which lists one line for each of the eighteen drivers,
the file agrees on two things and differs on one:

- the page says step 22 builds `--release --tests` "with no feature flag",
  which is what the file runs: no `--features` word;
- the page's job-count passage counts step 22 among the thirteen that cap cargo
  at one job, by `CARGO_BUILD_JOBS=1`, which is what the file sets;
- the page says "its arm is `cargo nextest run` on the test binary".
  The driver starts **two** `cargo nextest run` arms and lays two pools first:
  `measureStep22` runs
  `cargo nextest run --release --locked --test native_binary --no-capture --status-level all --filterset "test(the_step_22_guest_measurements)"`
  and `measureTheHolderScan` runs the same words with
  `--filterset "test(zfs_holder_scan_guest)"`
  (`e2e/step-22-arms/measurement-arm.ts`, `e2e/step-22-arms/holder-scan-arm.ts`),
  and `layThePools` creates the two file-backed pools those arms measure in.
  A passing run needs 23 marker lines in the measurement arm's log plus no line
  starting `SKIP` (`measurement-fixture.ts`, `expectedMarkers`, and
  `bin/mvm-guest-arm-log.ts`).

So the arm this folder could not run is not one test binary started once:
it is two nextest runs and two pools,
with the second nextest run needing a `cargo nextest` in the guest as well.

## What each arm did

The same three steps begin every arm:
the recipe's `create`,
the recipe's `prepare`,
a push of the snapshot `bin/native-wrapper-snapshot.ts` names.
What differs is the build.

### `inside-standing`, today's route and the control

The driver's own build words, at one job, in a `b3-8-flex` machine
(2 vCPUs, 8000 MiB, 50 GB of disk),
with this round's build script rather than the driver's step file:
the same unpack, the same swap file, the same `CARGO_BUILD_JOBS=1 cargo build
--release --tests --locked`,
and a sampler of `/proc/meminfo` every five seconds beside it
(`AnonPages`, `MemAvailable`, `SwapFree`, `SwapTotal`),
as the page's evidence round ran one.

### `outside-standing`

The same test binaries built by `cargo zigbuild` in the shared CachyOS image
`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
at `/opt/step22-measurement/package/git-policy/cli`,
aimed at the guest's glibc with `--target x86_64-unknown-linux-gnu.2.39`,
at four jobs,
in one `podman run --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 --rm`
inside one `systemd-run --user --scope --slice=agent-work.slice`,
while a `b3-8-flex` machine was created and prepared;
then the executables cargo reported were packed, pushed, unpacked at the
driver's crate path, and one of them was started in the guest.

The image was built by another round of the same night, not by this one:
the tag stood when this round first looked,
so this round says so and recorded no `image-build` step.

### `inside-b3-16-flex`

The driver's own build words inside a `b3-16-flex` machine
(4 vCPUs, 16000 MiB, 50 GB of disk),
at the job count the page's part "A larger size, building inside at more jobs"
derives from the one-job build's own peak:
`(MemTotal - 2.0 GiB of reserve) / the one-job peak`,
capped by the virtual CPUs.
Measured on `yr-c1`:
`MemTotal` 15,989,968 kB, the one-job peak 7,220,896 kB (`yr-a1`'s sampler),
2,097,152 kB of reserve,
so 1.92 jobs by memory and 4 by the cap,
which is **one** job.
This driver's build does not fit two of its own `rustc`s in a 16 GiB machine
under the page's rule:
two would take 14.44 GiB of anonymous memory plus the 2.0 GiB reserve,
which is more than the machine's 15.25 GiB.

## The tables

`steps.tsv` holds one line a step:
`arm`, `run`, `size`, `jobs`, `step`, `start`, `end`, `seconds`, `read-from`.
`start` and `end` are this host's clock with its offset
(`date --iso-8601=seconds`) except where `read-from` is `guest-log`,
which is the guest's own clock from its own log.
A step the guest timed itself has a line of each.

`summary.tsv` holds one line an arm and run:
`arm`, `run`, `size`, `jobs`, `billed-seconds`, `wall-seconds`,
`build-seconds`, `build-peak-kib`, `arms-passed`,
`billed-ratio-to-control`, `wall-ratio-to-control`.
`billed-seconds` runs from a machine's create being issued to its destroy
returning.
`wall-seconds` runs from the first step the arm waited on to its last step's end,
so a wait for room and a wait for a slot are inside it.
The two ratios set each line beside the control run made nearest to it in time;
a control's own lines say 1.

Steps of this round's own, none of them in the brief's list:

- `snapshot`: the archive the container extracts, made before the slot is taken
  so that the container can see it at its first step.
  It is not a wait, so the arm's `wall-seconds` leaves it out.
- `machine-facts`: the release, kernel, vCPU count, `MemTotal` and OpenZFS
  version the machine answered, read before its `prepare` is trusted.
- `guest-facts-after-prepare`: the same facts again, after the preparation,
  which is where the module's `2.4.4-1` is read.
- `harness-check`: a five-line detached script the arm pushes, starts and pulls
  before its prepare, which shows that this round's push, exec, poll and pull
  worked on that machine.

## Files

Each file is named for the arm, the run and what it holds.

- `<arm>-<run>-steps.log.txt`: the round's own journal of that run,
  one line a step with this host's clock.
- `<arm>-<run>-guest-machine-facts.log.txt`:
  what the machine answered before its preparation.
- `<arm>-<run>-guest-facts-after-prepare.log.txt`:
  what it answered after it, the OpenZFS version included.
- `<arm>-<run>-mvm-create.log.txt`: `mvm`'s own lines for the create.
- `<arm>-<run>-mvm-list-before-create-counts.txt`,
  `<arm>-<run>-mvm-list-after-destroy-counts.txt`:
  how many machines the project's listing held, by state and by size,
  and how many of them began `yr-`.
  The listings themselves are not kept: they name other rounds' machines while
  those machines are alive.
- `<arm>-<run>-guest-prepare.log.txt`: the recipe's preparation.
- `<arm>-<run>-push-subject.log.txt`, `<arm>-<run>-push-artifacts.log.txt`:
  the pushes and what they printed.
- `<arm>-<run>-guest-build.log.txt`: the guest build script's own log,
  with the guest's `df` and `free`, the swap file it added, the compiler's last
  three lines, and the guest's own `script-start=` and `script-end=` clocks.
- `<arm>-<run>-guest-cargo-build.log.txt`: the compiler's whole log.
- `<arm>-<run>-guest-meminfo-samples.log.txt`: `/proc/meminfo` every five
  seconds through the build, which is where the build's peak is read.
- `<arm>-<run>-guest-binary-starts-check.log.txt`:
  the built or pushed test binary started with libtest's `--list` in the guest,
  with its size, its glibc floor, whether `cargo` was on that step's `PATH`,
  and how many tests it lists.
- `<arm>-<run>-guest-harness-check.log.txt`: the transport check's log.
- `<arm>-<run>-container-build.log.txt`: the `podman run`'s whole output,
  its own `container-start`, `cargo-start`, `cargo-end` and `container-end`
  clocks, the container's `free` and its `df`.
- `<arm>-<run>-container-memory-peak.txt`: the container's own
  `/sys/fs/cgroup/memory.peak`, in bytes.
- `<arm>-<run>-container-artifact-paths.txt`: the executables cargo reported,
  at their paths relative to the crate root.
- `<arm>-<run>-container-cargo-stderr-tail.txt`: the last 40 lines of the
  compiler's standard error.
- `<arm>-<run>-container-cargo-json-counts.txt`: how many JSON lines the
  container's `cargo` wrote and how many were artifacts.
- `<arm>-<run>-guest-place.log.txt`: what the unpack and the place step left at
  the crate path, with the sha256 of each pushed executable.
- `<arm>-<run>-guest-destroy.log.txt`: the recipe's destruction.
- `outside-standing-run1-attempt1-*`: the first attempt at the outside arm's
  first run, which stopped because this round's own archive was made after the
  container had already started, so the container met no `/in/subject.tar.gz`.
  Its lines are not in the tables, because it measured no arm.

## What was not measured, and why

- **No arm of the driver ran**, on any of the six machines:
  the driver refuses on `ovh` at every step.
  So nothing here says how long the driver's own arms take,
  nor whether a binary built in the container can run them.
- **No arm at a job count above one**, for the reason in the section on
  `inside-b3-16-flex`: the rule derives one job for this build at that size.
- **No `image-build` step**: the shared image's tag stood when this round
  started.
- **No second run** of any arm is missing for want of trying:
  the section "The second run" says what each one took.
- **The money** the machines cost: this folder reports seconds, not money,
  as the brief asks.

## What each route would store for good, and give up

These are written for the driver as it runs every day,
which today is the inside route on a `b3-8-flex` machine;
nothing here is a recommendation.

### `inside-standing`, the driver's own steps, unchanged

What would have to be kept:

- nothing new:
  the driver's own build step is in the repository, and its swap file,
  its crate path and its build words are its own;
- the size named in the round's command
  (`MVM_OVH_FLAVOR=b3-8-flex`, which is what the standing record names anyway);
- for this driver on `ovh`, one change of source before it can run at all:
  the wait in `e2e/step-22-arms/host-shared-log.ts` reads the host's side of a
  libvirt share, and a rented machine has none.

What it gives up:

- the machine's whole billed window pays for the compile:
  32m41s of compile in a 52.6-minute window on the first run, and the same
  window carries the preparation's 13m24s as well;
- the guest must hold this checkout's sources, which the snapshot push does;
- the build's own peak is close to the machine's memory:
  `AnonPages` 6.89 GiB of a 7.57 GiB guest, `MemAvailable` down to 0.24 GiB,
  and 226 MiB of the 6 GiB swap file written.

### `outside-standing`, the binaries built in a container

What would have to be kept:

- the image `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`
  (3.83 GB in this account's `podman` store), rebuilt whenever the base image or
  the pinned Rust moves;
- a helper that runs the container, reads the executables `cargo` reported,
  packs them and pushes them:
  none exists on `main` or on any branch;
- one call site in the driver's build step, replacing its in-guest `cargo`;
- the crate path the container builds at, `/opt/step22-measurement`,
  because this crate's test binaries bake the path they were built at
  (the page's own count: 46 `env!` sites in 38 files);
- a slot convention if more than one round builds at once:
  this round waited 1,420 s for a slot on its first run;
- the arm's start changed, so a pushed binary is what runs:
  as it stands the arm is `cargo nextest run --release --locked --test
  native_binary --no-capture --status-level all --filterset
  "test(the_step_22_guest_measurements)"`, which compiles without a `target`
  folder; starting the pushed binary directly gives up nextest's filterset,
  its one process per test and its status levels.

What it gives up:

- 9.34 GiB of this machine for the length of the build
  (the container's own `memory.peak`, at four jobs);
- a wait for one of the two slots before the machine may be created:
  1,420 s on the first run, which is inside that arm's 51.9-minute wall clock;
- the driver's own refusal, which no build route answers:
  the arms still cannot start on `ovh`;
- the guest still installs the Rust toolchain its arm no longer uses, because
  that is the recipe's preparation.

### `inside-b3-16-flex`

What would have to be kept:

- the size named in the round's command (`MVM_OVH_FLAVOR=b3-16-flex`);
- a script of the round's own, or a parameter in the driver, because the
  driver's build step fixes `CARGO_BUILD_JOBS=1` in its own words;
- nothing else: no image and no helper.

What it gives up:

- two of a region's five `b3-8-flex` places, because 16,000 MiB of a 25,000 MiB
  region is one place and 8,000 MiB is three;
- about 1.8 times the money an hour, which the owner's rule does not weigh;
- and, measured here, the compile time the extra cores were meant to buy:
  the page's rule derives one job for this build, so the machine builds at one
  job too, and the window it saves comes from the preparation alone.

## Open questions for the owner

None of these is a request for a decision this round could take.
Each is named with what it would cost and the way not taken.

1. **Whether a driver's own refusal should stay a refusal.**
   This driver reads the host's side of a libvirt share
   (`e2e/step-22-arms/host-shared-log.ts`),
   so no rented machine can run it at all.
   Reading the same log through `mvm pull` instead would put an `ssh` round trip
   inside a poll that runs for the length of a long build, and nothing has
   measured that; the way not taken is to leave it as it is, and the cost is
   that this driver's arms cannot be measured on the backend every guest round
   now uses.
2. **Whether a measurement round may name a job count above one for a build
   whose one-job peak is 6.89 GiB.**
   The page's rule gives one job on `b3-16-flex`;
   the way not taken is two jobs with a larger reserve broken,
   and the cost is that no arm here shows what four vCPUs would buy.
