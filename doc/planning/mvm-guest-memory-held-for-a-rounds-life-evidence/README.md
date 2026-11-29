# Readings behind the mvm guest memory proposal

The numbers in `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md` come from these files.
Each line is what one command read at one moment on the host.
Every figure is one run.
The host was under other rounds' load throughout,
so a run's resident and swapped split moves with pressure,
and the proposal states that limit where it uses the figures.

Each file is named for the guest it describes,
a guest's name being the `mvm` name the run gave it:
`mem-a` to `mem-d`,
`mem-second-4g`,
`mem-second-8g`,
`mem-third-8g-prebuilt`.
Times are UTC and every file keeps the host's own clock.

## The four guests of 2026-11-25T21:14:34+00:00 to 2026-11-25T23:35:20+00:00

Guests `mem-a` to `mem-d` were one throwaway `mvm` guest each,
destroyed after its readings were pulled.

- `mem-a-host-samples.jsonl`,
  `mem-b-host-samples.jsonl`,
  `mem-c-host-samples.jsonl`,
  `mem-d-host-samples.jsonl`:
  the host's own samples every 10 seconds while each guest ran,
  holding `/proc/meminfo` fields,
  memory pressure,
  the zram device's counters (except `mem-a`'s file,
  which holds none),
  KSM's counters,
  and each QEMU process's `smaps_rollup`,
  largest mapping and mergeable-mapping count.
- `mem-a-guest-samples.log.txt`,
  `mem-b-guest-samples.log.txt`:
  each guest's own `/proc/meminfo` every 5 seconds during a build.
- `mem-a-guest-build.log.txt`,
  `mem-b-guest-build.log.txt`:
  each guest's build output.
- `mem-b-guest-prepare.log.txt`:
  the guest's package installation output.
- `mem-c-guest-readings.txt`:
  guest `mem-c`'s readings,
  transcribed when the guest was destroyed before its own log was pulled.
- `mem-d-guest-run.log.txt`:
  the smoke script `mem-d` ran,
  which stopped at a worktree refusal;
  the failure was reported rather than a passing arm.
- `memory-gate-readings-2026-11-25.txt`:
  the memory gate's readings while a guest window was waited for.

## The guests of 2026-11-26T01:50:43+00:00 to 2026-11-26T02:27:32+00:00

Two guests,
one that built the crate inside itself and one that did not,
each on the lock arm.

- `container-build-binaries-2026-11-26T00-16Z.txt`:
  the Ubuntu 24.04 container build at `/opt/git-policy-cli-lock`,
  its versions,
  the sizes and sha256 of the wrapper and of the `native_binary` test binary,
  the highest `GLIBC_x.y` each needs (`readelf --version-info`),
  the absolute paths the test binary baked,
  and the smoke run in which both binaries started in the same Ubuntu image at the same paths.
- `mem-second-4g-host-samples.jsonl`,
  `mem-second-8g-host-samples.jsonl`:
  the host's own samples every 10 seconds around each guest,
  in the format of the 2026-11-25 files,
  with each guest named in the sample's `guests` list.
- `mem-second-4g-guest-memory.log.txt`,
  `mem-second-8g-guest-memory.log.txt`:
  each guest's own `/proc/meminfo` every 5 seconds for its whole life.
- `mem-second-4g-guest-prepare.log.txt`,
  `mem-second-4g-guest-openzfs-build.log.txt`,
  `mem-second-4g-guest-toolchain.log.txt`,
  and the same three for `mem-second-8g`,
  plus `mem-second-8g-guest-crate-build.log.txt`:
  the preparation's steps inside the guest and the crate build,
  none of which carries timestamps of its own.
- `mem-second-4g-guest-unpack.log.txt`,
  `mem-second-4g-guest-pool.log.txt`,
  `mem-second-4g-lock-arm.log.txt`,
  `mem-second-4g-guest-drop.log.txt`,
  and the same four for `mem-second-8g`:
  the binaries starting in the guest,
  the pool,
  the arm's own log with its 15 marker lines and its `test result` line,
  and the cache drop.
- `mem-second-4g-create.log.txt`,
  `mem-second-4g-destroy.log.txt`,
  and the same two for `mem-second-8g`:
  `mvm create` and `mvm destroy` output,
  whose timestamps give the two durations.
- `memory-gate-readings-2026-11-26.txt`:
  the gate's readings every 30 seconds while the guests were waited for,
  each line naming `MemAvailable`,
  the ARC's `size` and `c_min`,
  and memory pressure's two averages.

## The guest of 2026-11-26T03:56:49+00:00

One default guest on the binaries the container built,
the control the other two cells lacked:
a default guest on the same container-built binaries.

- `container-build-binaries-2026-11-26T03-51Z.txt`:
  the container build of 2026-11-26T03:51+00:00,
  its versions,
  its two binaries' sizes and glibc floors,
  its wall time,
  and the cgroup memory peak the container itself reached.
- `mem-third-8g-prebuilt-host-samples.jsonl`:
  the host's own samples every 10 seconds around the guest,
  in the same format.
- `mem-third-8g-prebuilt-guest-memory.log.txt`:
  the guest's own `/proc/meminfo` every 5 seconds for its whole life.
- `mem-third-8g-prebuilt-guest-prepare.log.txt`,
  `mem-third-8g-prebuilt-guest-openzfs-build.log.txt`,
  `mem-third-8g-prebuilt-guest-toolchain.log.txt`:
  the preparation's three steps.
- `mem-third-8g-prebuilt-guest-unpack.log.txt`,
  `mem-third-8g-prebuilt-guest-pool.log.txt`,
  `mem-third-8g-prebuilt-lock-arm.log.txt`,
  `mem-third-8g-prebuilt-guest-drop.log.txt`:
  the binaries starting at the container's path,
  the pool,
  the arm,
  and the cache drop.
- `mem-third-8g-prebuilt-create.log.txt`,
  `mem-third-8g-prebuilt-destroy.log.txt`:
  `mvm create` and `mvm destroy` output.
- `memory-gate-readings-2026-11-26T03-56Z.txt`,
  `step-timings-2026-11-26T03-56Z.txt`:
  the gate reading that permitted the create,
  and every step's start and end taken from the driver's own clock,
  which is where the preparation's length comes from,
  since its three logs carry no timestamps.

## The round of 2026-11-28: three container builds, one local guest and one rented machine

The round the owner asked for on 2026-11-28
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"Building the test binaries outside the guest")
measured the container side of the build-location route three times
and the route's control arm inside one guest,
`gb-i1`,
which built the lock driver's narrowed test target inside itself at the default 8,192 MiB.
The outside arm,
a guest running the container's binaries,
ran on a rented machine the same day,
because the policy of that day stopped local guests;
its files are in the section below.

- `container-build-lock-2026-11-28T11-49Z.txt`:
  the lock driver's container build at `/opt/git-policy-cli-lock`,
  `cargo build --release --test native_binary --locked --features test-only-switches --jobs 1`,
  its image and glibc,
  the toolchain,
  the paths cargo reported,
  each artifact's size and sha256 and glibc floor,
  its wall time,
  and the container's own `memory.peak`.
- `container-build-lock-repeat-2026-11-28T12-39Z.txt`:
  the same build,
  image,
  snapshot,
  flags and scope run again on unchanged input,
  which is the container build's run-to-run spread.
  The whole log:
  the copy committed before this one stopped at the header of the packages section,
  so the build's clock lines,
  its `Finished ... in`,
  its artifacts and its container memory peak had no committed line.
- `container-build-forced-act-2026-11-28T12-07Z.txt`:
  the forced act driver's build at `/opt/forced-act`,
  `cargo test --release --lib --no-run --locked -j 1`,
  in the same shape.
- `container-artifacts-paths-and-floors-2026-11-28.txt`:
  what the three binaries carry and need:
  each one's bytes and glibc floor,
  how often each names its driver's crate path,
  how often each names this host's checkout,
  and the one host path a lock artifact carries,
  which is a fixture string in the crate's own tests.
- `gb-i1-inside-lock-steps-2026-11-28T12-15Z.txt`:
  the guest's steps,
  each with this host's clock before and after it.
- `gb-i1-inside-lock-gate.log.txt`:
  the listing that permitted the create,
  and how many guests it showed.
- `gb-i1-inside-lock-domain.xml.txt`:
  the domain `mvm` wrote for the guest,
  which is where its memory and its reporting balloon are written down.
- `gb-i1-inside-lock-create-and-destroy.log.txt`:
  `mvm`'s own lines for the create and the destroy,
  whose timestamps give those two durations,
  and the libvirt listing after the destroy.
- `gb-i1-inside-lock-arm-direct.log.txt`:
  the control guest's step that started the arm from the test binary without being given one,
  which failed,
  and which the round's own step table lists as `arm-direct`.
- `gb-i1-inside-lock-guest-memory.log.txt`:
  the guest's own `/proc/meminfo` every five seconds for its whole life.
- `gb-i1-inside-lock-host-samples.jsonl`:
  the host's samples every ten seconds,
  holding `/proc/meminfo`,
  memory pressure,
  the guests' unit's `memory.current`,
  `memory.swap.current`,
  `memory.peak`,
  `memory.max` and its `max` event count,
  and the guests alive in that unit at each sample.
- `gb-i1-inside-lock-crate-build.log.txt`:
  the detached build step's own log,
  which holds the guest's `free` before and after its swap file,
  the clock's lines around the compiler,
  and the script's status line.
- `gb-i1-inside-lock-arm.log.txt`:
  the arm's log as the guest's step printed it back,
  with its fifteen `LOCK` marker lines and its `test result` line.

## The outside arm of the same round, on a rented 4 GiB machine

The outside arm ran on OVHcloud,
on flavour `d2-4` (2 vCPUs,
4 GiB),
because the backend decision of 2026-11-28 stopped local guests.
Its machine was destroyed by its name when the arm ended,
and its logs have the machine's address and instance identifier replaced by `<address>` and `<instance id>`,
and this round's own paths by `<round folder>` and `<worktree>`,
because the repository is public.

- `gb-o1-outside-lock-steps.txt`:
  the machine's steps,
  each with this host's clock before and after it.
- `gb-o1-outside-lock-guest-memory.log.txt`:
  the machine's own `/proc/meminfo` every five seconds for its whole life.
- `gb-o1-outside-lock-arm.log.txt`:
  the arm's log,
  with its fifteen `LOCK` marker lines and its `test result` line.
- `gb-o1-outside-lock-place.log.txt`:
  what the push left at the crate's path,
  the wrapper starting from it,
  and the guest's own answer that `cargo`
  is not on `PATH`.
- `gb-o1-outside-lock-release.log.txt`,
  `gb-o1-outside-lock-kernel-release.log.txt`:
  the release and kernel the machine booted,
  its vCPU count and its `MemTotal`.
- `gb-o1-outside-lock-pushes.log.txt`:
  `mvm push`'s own lines for the source tree and the artifacts tarball.
- `gb-o1-outside-lock-create-and-destroy.log.txt`:
  `mvm`'s lines for the create and the destroy,
  the project's machines right after the create,
  and the listing after the destroy.
- `gb-o2-outside-lock-create-and-destroy.txt`:
  the second outside attempt's own lines,
  which ran no step of the arm:
  the listing before its create,
  the create that reached `ready`,
  the listing right after it,
  the destroy run by hand by the guest name,
  the sampler push refused because the instance was already `DELETING`,
  and the recipe's destroy refused after that.

## The revision of 2026-11-28T17:00-05:00: the build inside a `b3-8-flex` guest, and an arm started on one

The revision that answered the gate read of 2026-11-28 measured two things on the size guest rounds name now,
`b3-8-flex` (2 vCPUs,
8 of memory stated as 8000 MiB,
whole CA$0.09799 an hour):

- the lock driver's own test target built inside a machine of that size,
  with that driver's own cargo words,
  timed by
  the guest's own log;
- and this host's container build of the same target,
  timed by its own log,
  so the two can be put beside each other.

Each ran once.

- `container-build-lock-b3-8-flex-2026-11-28T21-45Z.txt`:
  this host's container build of the lock driver's target,
  the same shape as `container-build-lock-2026-11-28T11-49Z.txt`,
  from this revision's snapshot,
  with its clock lines around the compiler,
  its `Finished ... in`,
  its artifacts and floors,
  and its container's own `memory.peak`.
- `gb-i2-inside-lock-steps.txt`:
  that machine's steps,
  each with this host's clock before and after it.
- `gb-i2-inside-lock-crate-build.log.txt`:
  the guest's own build step,
  which holds its `free` before and after its swap file,
  the clock's two lines around the compiler,
  the compiler's tail and its `Finished ... in`.
- `gb-i2-inside-lock-create-and-destroy.txt`:
  `mvm`'s lines for the create and the destroy,
  the catalogue read that picked the size,
  and the listings before the create and after the destroy.
- `gb-i2-inside-lock-release.log.txt`:
  what the machine answered about itself:
  its release,
  its kernel,
  its vCPU count and its `MemTotal`.

## The arm started from pushed binaries on `b3-8-flex`

The arm of the same driver the earlier round ran on `d2-4`,
run once on the size rounds name now,
by the start this revision's design gives:
the pushed test binary,
started directly,
with the driver's own four variables,
its own test name as libtest's filter,
and the driver's own marker checks afterwards.

- `gb-o7-outside-lock-steps.txt`:
  that machine's steps,
  each with this host's clock before and after it,
  including the two pushes,
  the unpack,
  the pool and the arm.
- `gb-o7-outside-lock-create-and-destroy.txt`:
  `mvm`'s lines for the create and the destroy,
  and the listings before the create,
  right after it,
  and after the destroy.
- `gb-o7-outside-lock-release.log.txt`:
  the release,
  kernel,
  vCPU count and `MemTotal` the machine answered with.
- `gb-o7-outside-lock-push-and-place.log.txt`:
  what the two pushes printed and what the guest held at the crate path after the unpack.
- `gb-o7-outside-lock-arm-direct.log.txt`:
  the arm step's whole output:
  the sha256 of the binary the guest holds at the path (the container's artifact's own),
  the absence of `cargo` from the step's `PATH`,
  what the target folder holds,
  the fifteen `LOCK` lines and the `test result` line.
- `gb-o7-outside-lock-arm.txt`:
  the arm's log as the host pulled it back,
  which is what the drivers' own checks read.

## The two attempts at the outside arm that ran no step of it

Both were the revision of 2026-11-28T17:00-05:00 trying to run the arm on `b3-8-flex`,
and neither is a reading of
the route;
each is kept because it names a bound or a defect that a reader of the section needs.

- `gb-o4-outside-lock-stopped-before-the-arm.txt`:
  a machine's create,
  preparation and both pushes,
  then the round's own unpack step failing because it unpacked the
  artifacts tarball and not the source tree,
  and the destroy.
  It is what a round costs before its arm,
  and it is a defect of the round's own script.
- `gb-o5-outside-lock-quota-refusal.txt`:
  a create OVHcloud refused for the project's memory quota,
  in its own words,
  with the listing that showed room before it and the destroy that found nothing.

## The one guest that lists its own devices

- `balloon-check.txt`,
  `memory-gate-readings-2026-11-26T04-10Z.txt`:
  a guest created by this worktree's `mvm` source on 2026-11-26T04:10:20Z,
  the virtio devices it saw with their device ids and bound drivers,
  its create and destroy lines,
  and the gate reading that permitted it.
  It is there because no kept file records any guest's domain XML:
  this one's own view says the balloon device was present.

## The revision of 2026-11-29: the CachyOS build, and a round whose build is issued with the create

This revision made the two measurements the gate read of 2026-11-28 named:
the lock driver's target built in the newest CachyOS image the repository's own resolver picks for this machine,
with `cargo-zigbuild` targeting glibc 2.39,
and one round on a `b3-8-flex` machine in which that build is issued when the machine's create is.

- `container-build-lock-cachyos-zigbuild-2026-11-29T00-12Z.log.txt`:
  the CachyOS build on this host alone,
  its image and glibc,
  the packages and the toolchain it installs,
  its clock lines,
  `cargo`'s own `Finished` line,
  each artifact's path,
  size,
  sha256 and glibc floor,
  the paths each artifact bakes,
  and the container's own `memory.peak`.
- `container-build-lock-cachyos-zigbuild-in-the-round-2026-11-29T00-44Z.log.txt`:
  the same build issued with `gb-r1`'s create,
  so its wall time is the number the round's wait is measured against.
- `gb-r1-overlapped-steps.txt`:
  that round's steps,
  each with this host's clock before and after it,
  including the create,
  the preparation,
  the source push,
  the wait for the build and the arm.
- `gb-r1-create-and-destroy.txt`:
  `mvm`'s own lines for the machine's create and destroy,
  with the address replaced by `<address>` and the identifier by `<instance id>`.
- `gb-r1-machine-facts.log.txt`:
  what the machine answered about itself:
  its release,
  its kernel,
  its vCPU count,
  its processor and its `MemTotal`.
- `gb-r1-create-killed-by-the-recipe-bound.txt`:
  the round's own stderr from the first attempt at this size,
  whose create the recipe's 120 s host-command bound killed,
  and the constant it names;
  the attempt's log folder was removed before it was kept,
  so no other line of it survives.
- `gb-r1-crate-build.log.txt`:
  the container's own `cargo` output inside that round,
  which is where its `Finished` line is.
- `gb-r1-arm-direct.log.txt`:
  the arm step's whole output:
  the sha256 of the test binary the guest held,
  the absence of `cargo` from the step's `PATH`,
  the fifteen `LOCK` lines and the `test result` line.
- `gb-r1-arm.txt`:
  the arm's log as the host pulled it back,
  which is what the drivers' own checks read.
- `gb-r1-place.log.txt`:
  what the unpack left at the crate path,
  and the sha256 of each artifact the guest holds there.
- `nextest-archive-shape-2026-11-29.txt`:
  the installed nextest's own words for `--archive-file`,
  `--extract-to`,
  `--workspace-remap` and
  `--target-dir-remap`,
  and the list of cargo options an archive refuses,
  which is what the section's archive route is priced from.

## The paths the crate's test binaries carry

- `compile-time-paths.txt`:
  every `env!` site of `CARGO_MANIFEST_DIR`,
  `CARGO_BIN_EXE_monochromatic-git-policy-cli` and `CARGO_TARGET_TMPDIR` in
  `package/git-policy/cli/src`,
  with the counts and the command that read them,
  against the commit named at its top.

## Editing

Four mechanical edits only:
the 2026-11-25 files were renamed `.log` to `.log.txt` when they were committed,
because this repository's `.gitignore` ignores `*.log`;
every line naming a round folder's own home path is removed from the copies,
because the repository is public;
and one file that held no bytes (`mem-second-8g`'s push log) was removed rather than kept.
The 2026-11-28 copies have their round's own scratch folder path replaced by `<round folder>`
and its worktree path by `<worktree>`,
because the repository is public and neither is a fact about a reading;
the rented machines' addresses by `<address>`
and their instance identifiers by `<instance id>`,
for the same reason;
no reading changed.
The 2026-11-29 copies are masked the same way,
and two container logs of 2026-11-28 had a systemd invocation identifier masked
where a third already had one.
The files of the round of 2026-11-29 are masked by one script that applies the same four masks as the copies above,
and a fifth for the project's own 32-character identifier;
a snapshot's image identifier is masked as `<instance id>`,
which is the same class of identifier at the provider,
and no reading changed.
Every one of them is named `.log.txt` rather than `.log`,
for the reason the 2026-11-25 files were:
this repository's `.gitignore` ignores `*.log`.
Three hand-written title lines,
the first line of `step-timings-2026-11-26T03-56Z.txt`,
`container-build-binaries-2026-11-26T03-51Z.txt` and `container-build-binaries-2026-11-26T00-16Z.txt`,
name the file and its guest or time instead of a round ordinal;
no reading changed.
Nothing else is changed.

## The round of 2026-11-29: the route with the fewest minutes

The round the proposal's part "The route with the fewest minutes" reports.
Each machine's label begins `fm-`,
each ran one arm of the lock driver on OVHcloud,
and each file's name is its machine's label and the step or the reading it holds,
in the roles the earlier machines' files have:

- `*-steps-table.txt`:
  that machine's steps in one table,
  with this host's clock before and after each step and its length in milliseconds,
  read out of the round's own step log;
- `*-mvm-create.log.txt`,
  `*-mvm-destroy.log.txt`:
  `mvm`'s own lines for the create and the destroy,
  which is where a machine's billed window is read from;
- `*-list-before-create.txt`,
  `*-list-after-create.txt`,
  `*-list-after-destroy.txt`:
  the project's listing before the create,
  right after it,
  and after the destroy;
- `*-guest-facts.log.txt`:
  what the machine answered about itself before its preparation was trusted:
  its hostname,
  its release,
  its kernel,
  its virtual CPU count,
  its `MemTotal` and its processor;
- `*-guest-prepare.log.txt`,
  `*-guest-build.log.txt`:
  the ZFS recipe's preparation and the kernel it loaded;
- `*-guest-crate-build.log.txt`:
  the crate's build inside the guest,
  as a detached script,
  with the guest's own `free` readings and the compiler's `Finished` line;
- `*-guest-lock-arm.log.txt`,
  `*-lock-arm.log.txt`:
  the arm as the guest ran it,
  and the same log as this host pulled it back,
  which is what the driver's own marker checks read;
- `*-guest-lock-arm-direct.log.txt`:
  the arm started from the pushed test binary,
  with the sha256 of the file the guest holds at the binary's path,
  the absence of `cargo` from that step's `PATH`;
- `*-guest-place.log.txt`,
  `*-guest-pool.log.txt`:
  what the unpack left at the crate path,
  and the pool the arm's clone lives in;
- `*-guest-memory.log.txt`:
  the machine's own `/proc/meminfo` every five seconds for its life;
- `*-memory-peaks.txt`:
  the peaks of that file inside the windows the round's steps name,
  read by one script from the file beside it;
- `*-host-load-before.txt`:
  this machine's load average and free memory when the round started;
- `*-container-build.log.txt`,
  `*-container-build.log.txt.peak`,
  `*-container-out-executables.txt`:
  a container build's own log,
  its `memory.peak`,
  and the executables `cargo` reported.

The machines:

- `fm-i1`,
  `fm-i2`:
  `b3-8-flex`,
  the crate built inside the guest at one job,
  which is the control of the route every driver runs today;
- `fm-o5`,
  `fm-o6`:
  `b3-8-flex`,
  the crate built in a container at one job and the arm started from the pushed binary.
  `fm-o5`'s arm passed and its log holds no `LOCK` line,
  because that run started the test binary without libtest's `--nocapture`;
- `fm-l1`:
  `b3-16-flex`,
  the crate built inside the guest at four jobs,
  a job count derived from that size in the proposal's part;
- `fm-o7`:
  `b3-16-flex`,
  the crate built in a container at four jobs,
  which is the fastest route the round measured;
- `fm-s1`:
  `b3-8-flex`,
  prepared once and kept.
  Its own create and preparation are the first steps of its table,
  and the steps after the sampler's pull are a round run on it with no create and no preparation;
- `fm-o2`,
  `fm-o3`,
  `fm-o4`,
  `fm-o1`:
  machines that ran no arm,
  kept because each names where a round stopped:
  `fm-o2` at the unpack,
  `fm-o3` at a 500 from the provider during its preparation,
  `fm-o4` when the round's own driver ended on an unsettled wait after the container build had finished,
  and `fm-o1` when the round's container step failed on its own first log write;
- `fm-k1`,
  `fm-k1b`:
  two attempts to start a machine from `fm-s1`'s kept preparation,
  each stopped at the same 404 from the provider's image read
  (`fm-k1-step-clone.out`,
  `fm-k1b-step-clone.out`),
  and neither created an instance.

The container builds that ran on this host with no machine of their own:

- `container-build-lock-1-job-pair`,
  `container-build-lock-2-jobs`,
  `container-build-lock-4-jobs`:
  the lock driver's own target at one,
  two and four jobs,
  each in its own `podman run` inside its own scope,
  one build at a time;
- `container-build-wide-4-jobs`:
  the wider target set,
  `--release --tests --bins --features test-only-switches` and the debug library tests,
  at four jobs.

## What is not in this folder

- Binaries.
  The wrapper is about 30 MB and the test binary about 17 MB,
  and neither belongs in a source repository.
- Host command logs that carry a round folder's absolute path,
  such as `mvm push` invocations.
  They stay in the round folder.
- The sampler,
  gate,
  container-build and guest-driver programs.
  They stay in the round folder;
  the proposal's "Method" section names what each one reads and does.
- The artifacts the containers built.
  They are 17.7 MB,
  32.5 MB and 89.7 MB of executables and are recreated by one build;
  their paths,
  sizes and sha256 are in the files above.
