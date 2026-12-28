# How mvm guests could hold less of the host's memory

## Shelved until the crate split (owner, 2026-11-26T00:20-05:00)

The split is finished since 2026-12-10T11:49:04-05:00
([the record](../handover/the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md)),
so nothing holds this plan any more,
and nobody has taken it up.
Five libraries left the wrapper,
and the wrapper itself is still one large crate,
so its figures are to be measured again before anything is decided on them.

After four revisions and four gate reads,
the fourth read found that no figure here flips a recommendation
but that three of the questions still rest on evidence that does not support them:
the second quotes arm times of a driver outside its scope,
the third recommends a move with a measured host cost (a 9.0 GiB container build) and no measured gain,
and the first pools guests without the reporting balloon with guests that have it.
Asked what should happen to the proposal,
the owner answered "Shelve until the split (Recommended)":
nearly every figure measures guests building today's single wrapper crate,
which the crate split in `doc/planning/cli-git-source-layout.md` replaces with smaller crates.
So no question here goes to the owner,
guests keep `mvm`'s 8,192 MiB default,
and guest memory is measured again once the split's crates build in a guest,
starting from the fourth read's findings.

On 2026-11-28 the owner reopened one of those questions
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"Building the test binaries outside the guest"):
where the crate's test binaries are built.
The section "Should the crate's test binaries be built outside the guest?"
is the one revised,
and every other question in this document stays shelved.

This draft is written by an agent and is unapproved:
it proposes,
it changes no code and no `mvm` default,
and the owner chooses.
It was rewritten after a gate read of 2026-11-26T00:00-05:00.
Every figure here is one run,
and each says so where it appears.
The readings and logs behind them are committed in `doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/`,
whose `README.md` names each file.

The units are the samplers':
a guest's or the host's `/proc/meminfo` fields are kB,
as the kernel prints them,
and a QEMU process's charge is its `smaps_rollup` `Rss` plus `Swap`,
also kB;
the ARC,
zram and systemd counters are bytes.
Every figure here carries its unit,
and a byte count is never written where the sample holds kB.

## What changed since the gate read of 2026-11-26T00:00-05:00

Every memory figure was checked against its own sample's `MemTotal`,
which is 64,668,036 kB in every host sample and 8,131,780 kB or 4,009,156 kB in a guest's.
The `/proc/meminfo` fields are kB,
so the opening `MemAvailable` is 5,498,576 kB (5.24 GiB);
as bytes the same number reads 5,498,576 bytes (5.24 MiB),
which is a different quantity
and the error this revision removes.

"The host out of memory" against "memory free" was false and is gone.
`MemAvailable` was above 64 MiB in 167 of the 178 samples that hold a guest in `mem-a`'s file,
and in 180 of the 182 in `mem-b`'s,
and the drops of both guests ran with the host's memory free.
Each kept drop is now a reading of its own,
one run,
with the `MemAvailable` and `some avg10` of the sample each one followed,
and nothing named as the variable that decides between them.

Every peak of one run set beside a peak of another is gone.
`mem-third-8g-prebuilt`'s 6.17 GiB charge was reached at 04:01:26,
before its binaries were pushed at 04:01:43,
so it is the preparation's footprint and not the arm's;
the 4 GiB guest's 4.04 GiB is its own ceiling;
and the two preparation peaks differ by 1.47 GiB under unlike pressure.
What the cells show about the build is the guest's own `AnonPages`:
7,641,948 kB (7.29 GiB) in the one guest that built the crate,
and 1.48 and 1.47 GiB in the two that only ran prebuilt binaries.
No effect size for building outside the guest is claimed.

The build-location question's form now carries the container build's own host cost,
9,651,453,952 bytes (9.0 GiB) of cgroup peak over 289 seconds,
says that one arm of one driver was measured and the rest are extrapolated,
and says a container build is owed per commit or per round.

The cache-drop and guest-per-arm questions were scoped to "rounds that keep one guest",
which no driver does:
every driver's `all` step creates,
prepares,
runs its arms and destroys its own guest.
Both now ask for a change of the drivers,
named with its cost,
and the section "How a round uses guests today" states what the code does,
with file and line.

Every question gives its options with pros and cons and a ranking that names a reason
for each adjacent pair,
and no question folds two decisions into one option.

The corrected sentence for `doc/decision/mvm-guests-report-free-pages.md` is now in this document,
under "Free page reporting:
decided,
and shipped",
because a report outside the repository is no place for text the record needs.

## What the owner is asked

Each decision has its own section under "The decisions,
each on its own",
with its evidence,
its cost,
a recommendation,
and a compact form for a question dialog.

- Drop a guest's page cache between the arms of one driver run:
  not now;
  the step costs a cold cache,
  it would live in the drivers,
  and the kept drops returned 0,
  2.28,
  1.25,
  1.23,
  0 and 0 GiB,
  one run each,
  with nothing naming what decides between them.
- Create,
  prepare and destroy a guest per arm instead of per driver run:
  not now;
  a create and the preparation are measured in minutes against arms measured in under two seconds,
  and no run measured the gap between two arms of one driver run.
- Build the crate's test binaries outside the guest,
  in a container on this host at the driver's own crate path:
  yes,
  for every arm whose subject is not the build;
  on `b3-8-flex`,
  which the round names now,
  and the outside round is billed 13.0 minutes and CA$0.0213 against the inside route's 29.3 minutes and CA$0.0479,
  16.6 minutes less like for like,
  and it costs this host 754 to 834 s of compiling at 2.96 to 3.08 GiB for the lock driver
  and 1,128 s at 7.48 GiB for the forced act;
  the crate floors at glibc 2.39 by its own source on either route,
  the arm from pushed binaries has passed three times,
  and five questions go to the owner,
  the first of which is how an arm starts.
- What size a guest round names:
  the record settled it,
  not this document;
  guest rounds name `b3-8-flex` from 2026-11-28,
  and the flag that lets a round name numbers is built
  (`mvm create --memory <GiB> --vcpus <n>`).
- Turn KSM on for a measurement round:
  no;
  the memfd route's RAM is page cache,
  which KSM never merges,
  and the one route that can merge has no `/mnt/shared`,
  which every driver's transfers need.

Free page reporting is decided and shipped
(`doc/decision/mvm-guests-report-free-pages.md`,
commit `269b812807`),
and the section "Free page reporting:
decided,
and shipped" records what it buys and costs.

## The question

At 2026-11-25T22:00:41Z,
with three other rounds' guests running,
the host charged 24.03 GiB to those three guests
(8.03,
8.01 and 7.99 GiB;
`Rss` plus `Swap` of each QEMU process),
and its own RAM held 6.80 GiB of that charge.
The rest was in the guests' swap,
which the zram device held as 1.13 GiB over 34.43 GiB swapped across everything on the host
(3.3 percent) at that moment.
The machine's `MemAvailable` was 5,498,576 kB (5.24 GiB),
and the ARC held 2,088,789,208 bytes against a `c_min` of 2,069,377,152,
19,412,056 bytes above its floor
(`mem-b-host-samples.jsonl`,
line 1:
its `/proc/meminfo` fields are kB and its ARC fields bytes).

One `mvm` guest asks for 8,192 MiB.
The host must be able to give it,
page for page,
for as long as the guest lives,
because nothing tells the host when a page stops mattering.
This document measures how much of that memory the host could get back
while rounds still run their guest arms,
and what each way back costs.

## How a guest's memory is backed and sized

### The domain mvm writes

`package/mvm/cli/src/config.ts` gives a guest 8,192 MiB and 4 vCPUs,
and no command-line flag changes either:
`DEFAULT_MEMORY_MIB` and `DEFAULT_VCPUS` are read by `package/mvm/cli/src/domain-xml.ts`,
which writes `<memory unit="MiB">8192</memory>` and `<vcpu>4</vcpu>`.

When the share decision is `virtiofs`,
`domain-xml.ts` also adds the share's device and,
beside the memor y element,
the backing that device needs:

```xml
<!-- package/mvm/cli/src/domain-xml.ts: the backing a virtiofs share needs -->
<memoryBacking>
  <source type="memfd"/>
  <access mode="shared"/>
  </memoryBacking>
```

`package/mvm/cli/src/domain-xml-builders.ts` builds those two elements
(`sharedMemoryBacking`),
and its documentation says why:
a virtiofs share needs guest memory that `virtiofsd` can map,
so `access mode="shared"` is the mode,
and `source type="memfd"` the backing.
The guest-agent route,
taken only when libvirt finds no `virtiofsd`,
writes neither the share nor the backing,
which is the one case where a guest's memory is private.

`mvm` now writes the reporting balloon itself:
`domain-xml-builders.ts` builds `memoryBalloon()`
(`<memballoon model="virtio" freePageReporting="on"/>`),
`commonDevices()` puts it in every libvirt domain,
and commit `269b812807` (2026-11-25T19:47:08-05:00) is the change
`doc/decision/mvm-guests-report-free-pages.md` asked for.
No kept file records a guest's domain XML,
so what a guest carried is a claim about the source and about the round that created it:

- the guest of 2026-11-26T04:10:20Z,
  created by this worktree's source with no patch,
  saw the balloon as `virtio4`,
  device id `0x0005`,
  with `virtio_balloon` bound
  (`balloon-check.txt`);
- `mem-second-4g` and `mem-second-8g` were created after that commit,
  and their round added the element by a temporary probe block as well;
- the four guests of 2026-11-25T21:14Z to 23:35Z were created before the commit,
  and which of them carried the element is what their round recorded:
  `mem-a` without it,
  `mem-b` to `mem-d` with it,
  which is also the comparison `doc/decision/mvm-guests-report-free-pages.md` rests on.

### What QEMU then does with that memory

- `access mode="shared"` becomes QEMU's `memory-backend-memfd` with `share=on`,
  and `backends/hostmem-memfd.c` in QEMU v11.1.0 turns that into a RAM block that is `RAM_SHARED` and has a
  file descriptor (`memory_region_init_ram_from_fd`).
  Every page the guest touches becomes a page of that memfd,
  which the host accounts as shared memory,
  and the host's page cache holds it whether or not the guest still uses it.
- Free page reporting,
  the virtio-balloon feature that returns pages the guest has freed,
  is off in QEMU unless the domain asks for it.
  QEMU's property default is off (`DEFINE_PROP_BIT("free-page-reporting", ..., VIRTIO_BALLOON_F_REPORTING, false)`
  in `hw/virtio/virtio-balloon.c`),
  and libvirt writes the QEMU property only when the domain XML says `freePageReporting='on'`
  (`src/qemu/qemu_command.c` passes the XML's tristate straight through).
- When it is on,
  QEMU discards a reported page through `ram_block_discard_range`,
  which for a RAM block with a file descriptor calls
  `fallocate(FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE)` on the memfd and then
  `madvise(MADV_DONTNEED)` on the mapping (`system/physmem.c`).
  Punching a hole in a memfd frees the page from the host's page cache,
  so reporting is n ot blocked by `access mode="shared"`:
  nothing in t he virtiofs route disables discards.
  `ram_block_discard_disable` is called by vfio,
  vhost-vDPA,
  SEV guests,
  `blkio` block devices and KVM without a synchronised MMU,
  none of which this guest has.
- KSM cannot touch that memory.
  QEMU marks a guest's RAM mergeable when merging is on
  (`backends/hostmem.c` calls `qemu_madvise(..., QEMU_MADV_MERGEABLE)`),
  but the kern el's KSM documentation states that KSM "only merges anonymous (private) pages,
  never pagecache (file) pages",
  and a memfd is page cache.
  The host's own view agrees:
  the running guests' RAM mappings carry no `mg` flag in `/proc/<pid>/smaps`,
  while six smaller mappings in the same processes do.

### What that costs per guest

A guest asked for 8,192 MiB,
so the host may hold up to 8 GiB of shared memory per guest,
and the unit's `MemoryMax` is half of `MemTotal`,
which is 30.8 GiB here,
so four guests at the default exceed the cap:
`package/mvm/cli/README.md` states that the kernel then kills the guest it picks rather than the daemon.

## What a real arm needs, and why a binary is not enough

### The arm a driver runs

The wrapper's guest arms are not "build the wrapper,
then run it".
Each driver under `package/git-policy/cli/e2e/*-guest.ts` creates an Ubuntu 24.04 guest through
`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`,
which installs the tools,
builds OpenZFS 2.4.4 from its release tarball inside the guest
against the guest's own kernel headers (`run-fixture.ts`,
the `prepare` step,
`make --jobs=4`),
installs `cargo-nextest` from source,
and then the driver builds and runs the crate's own test binaries in the guest.

The lock arm this document measures is
`zfs_managed_lock_guest::the_managed_lock_outlives_the_pointer_and_goes_after_the_clone`,
which `managed-git-lock-guest.ts` selects with a nextest filterset for `test(zfs_managed_lock_guest)`:

```sh
# package/git-policy/cli/e2e/managed-git-lock-guest.ts:366-367: the arm's own command
cargo nextest run --release --locked --features test-only-switches --test native_binary \
  --no-capture --status-level all --filterset "test(zfs_managed_lock_guest)"
```

Every line number this document gives names the state of `main` at `9e13d87bbd`
(2026-11-27),
after the rounds of issue 6581 that rewrote the guest drivers to a clean oxlint
and then split three of them:
their shared plumbing lives in `package/git-policy/cli/bin/mvm-guest-*.ts`
and in `e2e/guest-host/`,
the removal arm's two guest scripts in `e2e/removal-lineage-proof-guest-arm-scripts.ts`,
and the arms of the adoption,
start-probe and step-22 drivers in `e2e/adoption-guest-arms/`,
`e2e/start-probe-arms/` and `e2e/step-22-arms/`.
Issue 6611's round changed the lock driver's build alone
(`managed-git-lock-guest.ts`).
Before those commits the same sentences pointed at other lines of the same files.
The commands those lines hold,
and the flags the cells differ in,
did not change,
except for that one build.

The measuring cells did not run that command.
The guest that built the crate ran `cargo nextest` without `--features test-only-switches`,
and the two guests given the container's binaries ran the test binary directly with `--nocapture`,
so the cells' flags rest on this document's account and not on a kept log.

Its subject is a lock's lifetime in a ZFS dataset,
not the crate's build,
so it is an arm the build location can move without losing its subject.

Issue 6612's round then left one set of guest-step helpers where three stood:
every shared step is in `package/git-policy/cli/bin/mvm-guest-*.ts`,
`bin/guest-route-*.ts` and `e2e/guest-host/` are deleted,
and the line numbers this document gives for the shared plumbing name files that no longer exist.
The drivers' own line numbers moved with that round too,
so a reader who wants the text of today reads the section below,
`A guest build's job count, and one set of guest steps`,
which states what each driver builds now and what its build measured.

### A guest build's job count, and one set of guest steps

Issue 6612's round measured the three drivers that built at two jobs,
and the lock driver's build of the one target its arm runs,
in one prepared guest of its own
(`issue-6612-guest`:
`MemTotal` 8,131,780 kB,
7.76 GiB of the 8,192 MiB the guest asks for,
four vCPUs).
Each build's figure is the guest's own `/proc/meminfo` and its largest `rustc`,
sampled every two seconds inside the guest for the whole build;
the sampler and the raw samples are in that round's kept logs,
and these are one run each.

- `slot-state-and-move-refusal-guest` builds `cargo build --release --test native_binary … -j 2`
  and keeps two jobs:
  `AnonPages` peaked at 3,279,656 kB (3.13 GiB),
  the largest `rustc` at 2,817,788 kB (2.69 GiB),
  `MemAvailable` never fell below 4,306,628 kB (4.11 GiB),
  and the build took 6m 07s.
- `deferred-origin-check-guest` built `cargo test --release --lib --no-run … -j 2` in 9m 21s,
  reaching `AnonPages` 7,158,060 kB (6.83 GiB),
  one `rustc` at 7,355,484 kB (7.01 GiB) and `MemAvailable` 475,396 kB (0.45 GiB).
  It builds one job now,
  and the same step measured again at that job count took 13m 59s,
  reaching `AnonPages` 6,914,812 kB (6.59 GiB),
  one `rustc` at 7,111,408 kB (6.78 GiB) and `MemAvailable` 719,948 kB (0.69 GiB),
  with the arm passing as it had at two.
- `forced-act-guest` built the same target at two jobs in 8m 30s,
  reaching `AnonPages` 7,249,568 kB (6.91 GiB),
  one `rustc` at 7,418,336 kB (7.07 GiB) and `MemAvailable` 398,408 kB (0.38 GiB).
  It builds one job now,
  and the same step measured again at that job count took 14m 35s,
  reaching `AnonPages` 6,993,068 kB (6.67 GiB),
  one `rustc` at 7,190,092 kB (6.86 GiB) and `MemAvailable` 633,212 kB (0.60 GiB),
  with the arm passing as it had at two.
- `managed-git-lock-guest` builds only `--test native_binary`,
  the target its arm starts,
  at one job.
  Issue 6611's round measured the same driver's `--tests` build at that job count:
  22m 22s,
  `AnonPages` 7,019,956 kB,
  one `rustc` at 7,174,296 kB
  and `MemAvailable` 625,704 kB at its lowest,
  and the lib test's compile is the peak the arm never reads.
  This round measured the narrowed build in its own guest:
  `cargo build --release --test native_binary --locked --features test-only-switches --jobs 1` finished in 11m 31s
  and reached `AnonPages` 2,970,104 kB (2.83 GiB),
  one `rustc` at 2,698,380 kB (2.57 GiB) and `MemAvailable` 4,667,288 kB (4.45 GiB) at its lowest,
  with the same fifteen `LOCK` lines and no `SKIP`,
  and one test passed.
  So the arm's own target costs 3.9 GiB less at its peak and half the time.

The rule these figures give is for a driver that builds the library's test binary at two jobs in a guest of this size.
One `rustc` of that build takes 7.0 GiB of the guest's 7.76 GiB,
so a second has nowhere to go and the job count is one.
A driver that builds a single smaller test target may keep two,
which `slot-state-and-move-refusal-guest`'s 4.11 GiB of headroom shows.

### How a round uses guests today

Every line number in this section resolves against the same `main` (`9e13d87bbd`),
and each driver's `all` step is cited as the `async function all` its table hands the run.
A driver whose arms were split names the file of the step it runs,
such as `adoption-guest-arms/crate-build.ts`,
because the driver file no longer holds that step.

A round is one agent's work on this repository,
a revising round or a test round alike.
A round that runs guest arms runs one or more drivers' `all` steps.
An arm is one test case,
nextest filterset or probe step a driver runs in its guest.

Every driver under `package/git-policy/cli/e2e/*-guest.ts` runs one guest per `all` step:
it creates the guest,
prepares it,
runs every arm of that driver run in it,
and destroys it
(`deferred-origin-check-guest.ts:304`,
`doctor-zfs-route-guest.ts:377`,
`forced-act-guest.ts:314`,
`managed-git-lock-guest.ts:488`,
`mount-git-worktree-clone-datasets-guest.ts:309`,
`removal-lineage-proof-guest.ts:413`,
`sanoid-coverage-guest.ts:548`,
`settling-command-guest.ts:491`,
`slot-state-and-move-refusal-guest.ts:405`,
`start-probe-guest.ts:298`,
`zfs-step-22-measurements-guest.ts:206`).
So a guest lives for one driver run,
not for a round's arms,
and a round that runs several drivers creates and destroys one guest per driver.
A guest's charge matters between the arms of one driver run and not after them.

Every driver builds in that guest,
at a path of its own:

- `deferred-origin-check-guest.ts:53` and `:201`,
  at `/opt/deferred-origin-check`;
- `doctor-zfs-route-guest.ts:49` and `:255` to `:257`,
  at `/opt/git-policy-cli-doctor-route`;
- `forced-act-guest.ts:56` and `:211`,
  at `/opt/forced-act`;
- `managed-git-lock-guest.ts:55` and `:358`,
  at `/opt/git-policy-cli-lock`;
- `mount-git-worktree-clone-datasets-guest.ts`'s `adoption-guest-arms/adoption-fixture.ts:21`
  and `adoption-guest-arms/crate-build.ts:71`,
  at `/opt/git-policy-cli-adoption`;
- `removal-lineage-proof-guest-arm-scripts.ts:14` and `:260`,
  at `/opt/removal-lineage-proof`;
- `sanoid-coverage-guest.ts:59` and `:403`,
  at `/opt/git-policy-cli-sanoid-coverage`;
- `settling-command-guest.ts:66` and `:379`,
  at `/opt/settling-command`;
- `slot-state-and-move-refusal-guest.ts:50` and `:253`,
  at `/opt/git-policy-cli-slot-state`;
- `start-probe-guest.ts`'s `start-probe-arms/probe-fixture.ts:21`
  and `start-probe-arms/crate-build.ts:60` to `:61`,
  at `/opt/git-policy-cli-start-probe`;
- `zfs-step-22-measurements-guest.ts`'s `step-22-arms/measurement-fixture.ts:20`
  and `step-22-arms/crate-build.ts:76`,
  at `/opt/step22-measurement`.

The build's flags differ too:
eight drivers pass `--features test-only-switches`,
and three pass none:
`sanoid-coverage-guest.ts:403`,
`forced-act-guest.ts:211` and `zfs-step-22-measurements-guest.ts`'s `step-22-arms/crate-build.ts:76`.
`sanoid-coverage-guest.ts` builds and runs without `--release`,
`start-probe-guest.ts`'s `start-probe-arms/crate-build.ts:60` to `:61` builds the executable twice,
the second time in `target/raised-deadline`,
and nine drivers cap what they start:

- `removal-lineage-proof-guest-arm-scripts.ts:260`,
  `settling-command-guest.ts:379` and `managed-git-lock-guest.ts:358` with `--jobs 1`,
  each beside a swap file in the guest
  (`:258`,
  `:377` and `:350`):
  one release rustc of this crate's tests takes 6.7 to 6.9 GiB of the guest's 8 GiB
  (`doc/handover/cli-git-rust-implementation.md`,
  its list of rounds),
  and issue 6611's round measured one at 7,019,956 kB of the guest's 7,755 MiB
  while four jobs reached 7,701,208 kB and the guest's killer ended the build;
- `mount-git-worktree-clone-datasets-guest.ts`'s `adoption-guest-arms/crate-build.ts:71`
  and `zfs-step-22-measurements-guest.ts`'s `step-22-arms/crate-build.ts:76` with `CARGO_BUILD_JOBS=1`,
  each beside the swap file of the shared bounds
  (`e2e/guest-host/guest-host-bounds.ts:36`,
  `:70` and `:74`),
  for the same one-rustc reason;
- `sanoid-coverage-guest.ts:402` with `CARGO_BUILD_JOBS=2`,
  which builds without `--release`,
  so its two rustcs and their linker stay inside the guest;
- `slot-state-and-move-refusal-guest.ts:253`,
  `deferred-origin-check-guest.ts:201` and `forced-act-guest.ts:211` with `-j 2`,
  each building the one test target its arm starts rather than every target:
  a release rustc of this crate's tests took 6.9 GiB of that guest's 8 GiB,
  and four jobs is what the kernel killed.

`doctor-zfs-route-guest.ts:255` to `:257` and `start-probe-guest.ts`'s `start-probe-arms/crate-build.ts:60` to `:61`
cap nothing:
the first builds executables and one test target at the compiler's own count,
and the second builds executables alone.
The guest recipe caps its own wrapper builds at `--jobs 2`
(`run-fixture.ts:747`,
and `:1151`,
`:2053` and `:2225` for its other steps) and OpenZFS's at `make --jobs=4`
(`run-fixture.ts:470` to `:471`).

Two drivers run more than one test binary in their one guest:
`doctor-zfs-route-guest.ts:292` runs `native_binary` through nextest and `:294` runs the lib through `cargo test`,
and `removal-lineage-proof-guest-arm-scripts.ts:284` runs the lib and `:291` the `native_binary`,
both through nextest.
One driver runs four nextest invocations and a Python probe in its guest:
`mount-git-worktree-clone-datasets-guest.ts`'s `adoption-guest-arms/adoption-arm.ts:73`,
`sweep-arm.ts:116`,
`holder-scan-arm.ts:98` and `unmount-arm.ts:83`,
beside `store-dataset-and-fsync.ts:175` for the probe.
`zfs-step-22-measurements-guest.ts` runs two more:
`step-22-arms/measurement-arm.ts:129` and `holder-scan-arm.ts:72`.
One driver runs its own probe steps against the built wrapper and no test binary
(`start-probe-guest.ts`'s `start-probe-arms/`),
and every other driver runs one nextest invocation.
So a build placed on the host must reproduce each driver's features,
path,
target directory and profile,
and a driver that runs two test binaries needs both.

Every driver's transfers go through `/mnt/shared`.
The eight drivers that still unpack the archive themselves name it in the guest
(`deferred-origin-check-guest.ts:192`,
`doctor-zfs-route-guest.ts:247`,
`forced-act-guest.ts:199`,
`managed-git-lock-guest.ts:342`,
`removal-lineage-proof-guest-arm-scripts.ts:233`,
`sanoid-coverage-guest.ts:393`,
`settling-command-guest.ts:368`,
`slot-state-and-move-refusal-guest.ts:237`),
and the three whose arms were split hand it to `pushWorktreeSnapshot`
(`e2e/guest-host/host-side-commands.ts:164`,
which `adoption-guest-arms/crate-build.ts:57`,
`start-probe-arms/crate-build.ts:47` and `step-22-arms/crate-build.ts:51` call).
A step that runs detached from the command that started it does so through `detachedStep`
(`adoption-guest-arms/detached-step.ts:73`,
`step-22-arms/detached-step.ts:55`) or through `startDetachedGuestScript` and `awaitDetachedGuestScript`
(`removal-lineage-proof-guest.ts:310` and `:318`,
`settling-command-guest.ts:381` and `:389`).

### The host paths the test binaries carry

`env!` writes its value into the binary's text at compile time.
Read on `main` at commit `4aa035890d` on 2026-11-26,
the crate's sources hold 42 such path sites:

- `env!("CARGO_MANIFEST_DIR")`:
  34 sites in 26 files,
  mostly to read the crate's own manifest,
  `clippy.toml`,
  `SPEC.md`,
  the word-merge corpus and the source tree at run time;
- `env!("CARGO_BIN_EXE_monochromatic-git-policy-cli")`:
  7 sites in 7 files,
  the absolute path of the wrapper the test starts;
- `env!("CARGO_TARGET_TMPDIR")`:
  one site,
  a directory inside the target directory.

Fourteen further `env!` sites carry `CARGO_PKG_VERSION` and `CARGO_PKG_NAME`,
which are text,
not paths,
and no relocation touches them.
The full inventory,
with every file and line,
is `compile-time-paths.txt` in the evidence folder.

Two examples show the shape:
`binary_zfs_doctor_route_guest_tests.rs` builds `{CARGO_MANIFEST_DIR}/target/release/monochromatic-git-policy-cli`,
and `binary_support_program_names_and_time_bound.rs` holds
`pub const WRAPPER: &str = env!("CARGO_BIN_EXE_monochromatic-git-policy-cli");`.

### What can place them where the guest finds them

Cargo's environment reference says what these values are
(Cargo book,
"Environment variables Cargo sets for crates",
`https://doc.rust-lang.org/cargo/reference/environment-variables.html`):
`CARGO_MANIFEST_DIR` is "The directory containing the manifest of your package",
and `CARGO_BIN_EXE_<name>` is "The absolute path to a binary target's executable".
They are paths of the machine that built the binary.

rustc's own remapping cannot move them.
The rustc book's "Remap source paths" page
(`https://doc.rust-lang.org/rustc/remap-source-paths.html`)
remaps "source paths prefixes ... in all compiler generated output",
and its `--remap-path-scope` scopes are `macro` (the `std::file!()` expansion),
`diagnostics`,
`debuginfo`,
`coverage`,
`object` and `all`.
Under "External tools" it adds:
"Paths introduced by external tools or environment variables may not be covered by
`--remap-path-prefix` unless explicitly accounted for."

A one-file check with rustc 1.102.0 on this host showed the same:

```text
# a one-file probe: rustc's remapping leaves the env! text alone
CARGO_MANIFEST_DIR=/original/build/path rustc --edition 2024 \
  --remap-path-prefix=/original/build/path=/remapped ./probe.rs -o ./probe
  ./probe
  manifest=/original/build/path
```

nextest documents a second route,
for builds moved between machines
(nextest book,
"Archiving and reusing builds",
`https://nexte.st/docs/ci-features/archiving/`):
`cargo nextest archive --archive-file <name>.tar.zst` on the build machine,
then `cargo nextest run --archive-file <name>.tar.zst --workspace-remap <path-to-workspace-root>`
on the target machine,
where "If the workspace is remapped,
nextest automatically sets `CARGO_MANIFEST_DIR` to the new location".
That page's condition is what makes it a code change for this crate:
"For relocatable tests,
use the value of `CARGO_MANIFEST_DIR` at runtime.
This means `std::env::var("CARGO_MANIFEST_DIR")`,
not `env!("CARGO_MANIFEST_DIR")`."
For a crate's executables it names `NEXTEST_BIN_EXE_<name>` (0.9.113) and,
from 0.9.130,
`CARGO_BIN_EXE_<name>`,
both set at run time;
the guest installs nextest 0.9.152,
so both are available there.
The route also asks the target machine to hold the source at the same revision,
which the guest does anyway.

So two routes exist:

- the same absolute path,
  which needs no code change and is the route the cells here used;
- a nextest archive with `--workspace-remap`,
  which needs the crate's 42 `env!` path sites changed to reads at run time,
  because `env!` bakes the build machine's text into the binary,
  and the remap cannot rewrite bytes already in the text segment.

The first is cheaper to adopt and the second survives a guest whose paths differ;
neither is measured on this crate,
and the archive route's own limits (its page also asks for the same source revision
and warns that archives carry no source) are unweighed here.

### The glibc floor of the binaries, and the guest's own

`run-fixture.ts` records why it builds inside the guest:
"the host's glibc is newer than Ubuntu 24.04's,
so a host-built binary would not start there;
building in the guest keeps the test binary matched to the guest's own libc and needs no cross toolchain."
Every build kept here was made where the guest's libc is:
an Ubuntu 24.04 container on the host,
with Rust 1.100.0,
the toolchain version `run-fixture.ts` pins.

This round's build,
`container-build-binaries-2026-11-26T03-51Z.txt` in the evidence folder,
took 289 seconds inside its capped scope and printed:

- Ubuntu 24.04.5,
  glibc 2.39-0ubuntu8.12;
- the wrapper,
  31,524,648 bytes,
  and the `native_binary` test binary,
  17,218,360 bytes,
  each needing at most `GLIBC_2.39`
  (`readelf --version-info`,
  keeping every `GLIBC_x.y` and taking the last in version order);
- a peak cgroup memory of 9,651,453,952 bytes (9.0 GiB) for the container itself,
  read from the build's own `/sys/fs/cgroup/memory.peak`.

The floor equals the guest's,
so the fit has no margin:
a rebuild that picks up one newer versioned symbol would not start in the guest.
That is a property of the crate's use of `pidfd_spawnp` and `pidfd_getpid`
(`package/git-policy/cli/README.md`:
glibc 2.39 or newer),
not of any one build.

What this says per image and backend:

- Ubuntu 24.04:
  measured here,
  one arm on host-built test binaries.
- Fedora 43:
  not measured.
  Its glibc is newer than 24.04's,
  so a binary with a 2.39 floor would start there,
  but nothing here proves the reverse direction for Fedora-built binaries.
- Alpine 3.23:
  cannot run these binaries at all;
  it is musl,
  and they are glibc executables.
- Windows:
  cannot;
  it runs no ELF.
- Hetzner:
  the same image would apply,
  and nothing was measured there.
- CPU:
  libvirt guests use `host-passthrough` (`package/mvm/cli/src/domain-xml.ts`),
  so the guest's CPU is the host's and CPU level is moot on that backend;
  it would not be on Hetzner.

The arms this repository runs use Ubuntu 24.04,
so the measured image is the one that matters here.

## Method

Every guest is a throwaway `mvm` libvirt guest on the Ubuntu template,
started only through `mvm`,
one at a time,
and destroyed by the program that created it as soon as its readings are saved.
The `mvm` that creates it is the worktree's own source,
run as `node package/mvm/cli/src/cli.ts` through a link named `mvm`,
so the domain is the one `main` writes and not whatever an installed copy was built from.
No `mvm` source was patched:
`main`'s own domain is what ran,
with the reporting balloon commit `269b812807` in it.

Before each create a memory gate is read in one command of its own:
`MemAvailable` plus the ARC's `size` minus `c_min` at least 16 GiB,
and memory pressure's `some avg10` at or under its `avg60`.
The gate reading and the create it permitted are in `memory-gate-readings-2026-11-26T03-56Z.txt`,
and the create's own log follows it.

The host samples every 10 seconds,
before the create and until after the destroy:
`/proc/meminfo`,
memory pressure,
the ARC's `size` and `c_min`,
each zram device's `mm_stat`,
KSM's counters,
and each QEMU process's `smaps_rollup`,
largest mapping and mergeable-mapping count.
The guest samples its own `/proc/meminfo` every 5 seconds for its whole life,
as a transient unit inside the guest,
so a failure inside a step still leaves the guest's view.

The readings of `mem-second-4g` and `mem-second-8g` were taken
between 2026-11-26T01:50:43+00:00 and 2026-11-26T02:27:32+00:00,
and are kept in the evidence folder unchanged.
`mem-third-8g-prebuilt` was read at 2026-11-26T03:56:49+00:00,
and its step timings come from its driver's own clock
(`step-timings-2026-11-26T03-56Z.txt`),
because the preparation's three logs carry no timestamps.

`mem-second-4g` needed a memory size `mvm` has no flag for,
so the worktree that created it carried a temporary block in `package/mvm/cli/src/domain-xml.ts`
that read `MVM_MEMORY_PROBE`;
that worktree was reverted before its commit,
and the block is in no commit here.
`mem-second-8g` and `mem-third-8g-prebuilt` needed none:
both ran `mvm`'s own defaults.

The gate readings those creates followed,
as the file shows them:
the openings that permitted them were at 2026-11-26T01:35:10+00:00 and 2026-11-26T02:02:06+00:00,
15 and 8 minutes before the creates at 2026-11-26T01:50:43+00:00 and 2026-11-26T02:10:07+00:00,
and two further openings (2026-11-26T00:25:01+00:00 and 2026-11-26T01:17:26+00:00) started no guest
(`memory-gate-readings-2026-11-26.txt`).
`mem-third-8g-prebuilt`'s create follows its gate line in the file directly.

Each cell's load was one real arm,
the lock arm:
the guest that built the crate ran `cargo build --release --tests --locked` inside itself
and then the test through `cargo nextest`;
the guests given the container's binaries received the same source tree and the two binaries
at the container's own path,
and ran the test binary directly with the same environment variables.
Neither command carries the driver's `--features test-only-switches`
(the section "How a round uses guests today" quotes the driver's own),
and no kept log records the flags the cells used.

After the arm,
each guest drops its page cache (`sync; echo 3 > /proc/sys/vm/drop_caches`),
and the host's samples show what that returns.

### This round's method, 2026-11-28

This round measured the container side of the build-location route three times
and the route's control arm inside one guest,
under the backend decision of the same day.

- The guest was `mvm`'s own `create` at its default,
  8,192 MiB,
  made by the worktree's built `mvm`
  (`mise run //package/mvm/cli:build`,
  the dist that names `freePageReporting`),
  prepared by the ZFS binding's recipe's own `prepare` step,
  and destroyed by its `destroy` step.
  It was made only while `mvm --backend libvirt list` showed fewer than six guests alive,
  which the project's bound of 2026-11-28 set
  (`gb-i1-inside-lock-gate.log.txt`).
- Its own `/proc/meminfo` was sampled every five seconds by a script pushed into it and started detached,
  so a step that ended the guest would still leave the reading behind
  (`gb-i1-inside-lock-guest-memory.log.txt`).
- The guests' unit was sampled every ten seconds from this host:
  `/proc/meminfo`,
  the unit's `memory.current`,
  `memory.swap.current`,
  `memory.max` and its `max` event count,
  and the guest names in the running QEMU command lines
  (`gb-i1-inside-lock-host-samples.jsonl`).
  A guest's own QEMU process is not a reading of what it is charged,
  because its RAM is a shared memfd and `Rss` plus `Swap` counts swapped pages and the pages mapped at that instant
  (`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`,
  "The guests' unit at its own memory cap,
  2026-11-28").
- The containers ran as `podman run --rm --cpus 2 --memory 10g --pids-limit 1024 --blkio-weight 10`
  inside their own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=12G`,
  `CPUQuota=400%`,
  `TasksMax=1024`,
  `IOWeight=1` and `RuntimeMaxSec=2400`,
  each building this round's own snapshot at the driver's crate path,
  and each reading its own `memory.peak`.
- No 4,096 MiB guest was made.
  `mvm` had no flag for a guest's memory when the round began,
  so the earlier round's 4 GiB guest came from a temporary change to `domain-xml.ts`;
  this round would have copied the built dist and changed `DEFAULT_MEMORY_MIB`,
  which is the mechanism its design asked `mvm` to offer.
  The policy of 2026-11-28 then stopped every local guest.
  The rented backend takes the numbers a create names as floors and picks the cheapest size that fits,
  or a size named outright with `--server-type` or `MVM_OVH_FLAVOR`
  (`package/mvm/cli/README.md`,
  "Choosing a machine's size";
  `doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
  "What is built today"),
  and guest rounds name `b3-8-flex` from 2026-11-28
  (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  "Every OVHcloud machine is a flexible instance,
  2026-11-28").
  So the smaller-guest question is not measured again here.
- The outside arm ran on a rented machine,
  because the backend decision of 2026-11-28 stopped local guests:
  `MVM_BACKEND=ovh MVM_OVH_FLAVOR=d2-4`,
  with the round's own built `mvm` on `PATH`,
  the backend's own names taken from the environment `mise exec` hands a command in this worktree
  (never printed and never written to a file),
  and the recipe's own `create`,
  `prepare` and `destroy` steps.
  `d2-4` is 2 vCPUs and 4 GiB,
  the smallest size that holds the 4 listed GiB the question names,
  which is not the smallest the region offers (see the section's own account of that choice).
  The project's bound of six machines was read before the create
  (`gb-o1-outside-lock-create-and-destroy.log.txt`),
  and again after it,
  and the machine was destroyed by its name at the end of the arm.
- The round's scripts are its own and live outside the repository:
  a round script that drives the recipe's steps and the driver's commands in order and records each step's clock,
  a snapshot maker that calls the drivers' own `copyWrapperSnapshot`,
  a container build script,
  a host sampler and a guest sampler,
  and a summarizer that reads the round's logs.
  No driver and no `mvm` source was changed.

## What the charge measures, and its limits

The charge is what the host holds for a guest at one moment:
the QEMU process's `smaps_rollup` `Rss` plus `Swap`,
which the samplers keep as `rssKb` and `swapKb`,
its RAM mapping being the largest mapping,
named in every sample.
Read as host memory,
its two parts are:

- every resident page of that mapping,
  at its full size,
  and
- the guest's swapped pages,
  at the size zram holds them,
  not the size the guest thinks it swapped.

The second part is an estimate:
zram's counters are device-wide,
so the share of one guest's swap is its `Swap` multiplied by
`/sys/block/zram1/mm_stat`'s `mem_used_total` divided by `orig_data_size` at the same sample,
and other rounds' guests move that ratio.
The ranges the kept files give:

- `mem-b`,
  182 samples:
  1.31 to 16.79 percent;
- `mem-c`,
  28 samples:
  4.35 to 5.80 percent;
- `mem-d`,
  31 samples:
  2.36 to 6.40 percent;
- `mem-second-4g`,
  42 samples:
  3.12 to 10.82 percent;
- `mem-second-8g`,
  81 samples:
  0.31 to 28.88 percent;
- `mem-third-8g-prebuilt`,
  30 samples:
  1.89 to 2.81 percent.
- `mem-a` holds no zram counters at all,
  so its compressed share has no reading,
  and no figure here counts it.

The resident part has a limit of its own,
and it is the one that matters most for the at-rest figures:
the host reclaims a guest's page cache,
because that cache is the host's own page cache over the memfd.
The charge therefore falls while the guest still believes it holds the memory,
and one sample shows how far.
Measured in `mem-second-8g`:
at 2026-11-26T02:15:01Z the charge was 4.70 GiB,
and at 02:15:45Z it was 0.36 GiB (0.18 resident,
0.18 swapped),
while the guest's own `MemTotal` minus `MemFree` read 4.18 GiB,
3.42 GiB of it `Cached`
(`mem-second-8g-host-samples.jsonl` lines 24 and 28,
`mem-second-8g-guest-memory.log.txt` at 02:15:45Z).

So a charge is a reading at a moment,
not a property of an option,
and an at-rest figure is a lower bound of what the guest believes it uses.
A peak is the steadier reading,
because the guest's own anonymous pages must be resident or in swap to run,
but only within one configuration and one stage:
a peak taken while the preparation builds OpenZFS and a peak taken while the crate is built measure different work,
and the questions turn on none of those peaks for an effect size.

## The cells, one run each

Each cell in this section ran the lock arm in one guest;
the guests under "The four guests of 2026-11-25T21:14:34+00:00 to 2026-11-25T23:35:20+00:00" measured other loads.

### A default guest that builds the crate inside itself

Guest `mem-second-8g` was `mvm`'s default:
8,192 MiB asked for (`MemTotal` 8,131,780 kB,
7,755 MiB),
the virtiofs share,
the shared memfd backing,
and reporting on.
The ZFS binding's recipe prepared it as it prepares the arms' guests today,
and then it built the crate inside itself,
as `managed-git-lock-guest.ts` does,
except that the build command carries no `--features test-only-switches`:
`cargo build --release --tests --locked`,
which took 7 minutes 40 seconds (`mem-second-8g-guest-crate-build.log.txt`) and used almost the whole guest:
its own `AnonPages` peaked at 7,641,948 kB (7.29 GiB) of the 7,755 MiB at 02:24:26Z,
with `MemAvailable` down to 88,740 kB (86.7 MiB).
`cargo nextest` ran the same lock test:
1 passed,
1354 filtered out,
0.57 seconds,
and the pulled log carries all 15 marker lines.

The host's charge to it,
one run,
from the create at 02:10:07Z to the destroy at 02:27:32Z,
with three or four other rounds' guests on the host:

- create:
  10.5 seconds (02:10:07.836Z to 02:10:18.360Z).
- peak charge:
  7.98 GiB at 02:25:13Z (7.71 GiB resident,
  0.27 GiB swapped),
  with three other guests on the host,
  and the crate build's own `AnonPages` peak at 02:24:26Z.
  Its swapped part peaked at 2.99 GiB at 02:21:23Z and fell back as the guest faulted pages in,
  so the guest's pages went past its 8,192 MiB request
  and the charge sat just under it:
  the figure is bounded by the request,
  not a measure of what the guest needed.
- the crate build:
  7 minutes 40 seconds.
- the arm:
  0.57 seconds by the test binary's summary;
  at 02:26:59Z the charge read 6.12 GiB (5.92 resident,
  0.20 swapped).
- the drop:
  the charge read 6.69 GiB at 02:26:47Z (6.45 resident,
  0.24 swapped) and 5.44 GiB at 02:27:22Z (5.24 resident,
  0.19 swapped),
  1.25 GiB less over 35 seconds.
  In the same window the guest's own `AnonPages` fell from 2,072,236 kB (1.98 GiB) at 02:26:47Z
  to 46,288 kB (0.04 GiB) at 02:27:02Z,
  and its `Cached` from 488,648 kB (0.47 GiB) to 26,120 kB (0.02 GiB).
  The cache fall,
  0.44 GiB,
  is the part a cache drop frees;
  the anonymous collapse,
  1.93 GiB,
  is a candidate for the rest,
  and no mechanism is named here for that part.
- destroy:
  1.03 seconds (02:27:31.250Z to 02:27:32.278Z).

The guest's own view at the end is worth stating:
`MemTotal` 8,131,780 kB,
`MemFree` 7,769,540 kB (7.41 GiB),
`Cached` 26,080 kB,
`AnonPages` 46,648 kB,
while the host still held 5.24 GiB resident for its mapping
(`mem-second-8g-guest-drop.log.txt`).
The host had not discarded that memory by the time the guest was destroyed.

### A 4 GiB guest on container-built binaries

Guest `mem-second-4g` was `mvm`'s own create with a 4 GiB memory size,
4,096 MiB,
and the reporting balloon (`MemTotal` 4,009,156 kB,
3,915 MiB,
in the guest).
The ZFS binding's recipe prepared it exactly as it prepares the arms' guests today,
OpenZFS included.
Then,
instead of building the crate in the guest,
it received the container's source tree and two binaries at `/opt/git-policy-cli-lock`:
the path the container built them at,
which is also the path the lock arm's driver uses in the guest.
Both binaries started in the guest,
and the arm was the same test the other cells ran,
with the same four environment variables,
run directly from the test binary with `--nocapture`.

It passed:

```text
# mem-second-4g-lock-arm.log.txt: the arm's summary line
test zfs_managed_lock_guest::the_managed_lock_outlives_the_pointer_and_goes_after_the_clone ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1354 filtered out; finished in 1.13s
```

The pulled log carries all 15 `LOCK` marker lines,
so the arm performed every step rather than returning early.

The host's charge to it,
one run,
from the create at 01:50:43Z to the destroy at 01:59:02Z,
with three or four other rounds' guests on the host:

- create:
  10.7 seconds (01:50:43.675Z to 01:50:54.403Z).
- whole-life peak charge:
  4.04 GiB at 01:56:18Z,
  all resident and no swap,
  held at 4.03 GiB from 01:55:30Z to 01:57:42Z,
  with four other guests on the host.
  That is the guest's whole 4,096 MiB request plus QEMU's own overhead,
  so the reading measures the guest's ceiling,
  not its need.
  The guest's own view did not peak there:
  its `AnonPages` reached 1,555,568 kB (1.48 GiB) at 01:57:51Z,
  with `MemAvailable` 1,973,592 kB (1.88 GiB),
  so the rest of the charge was guest page cache,
  which the guest counts as reclaimable and the host holds.
- the arm:
  1.13 seconds by the test binary's summary;
  at 01:58:28Z the charge read 3.23 GiB (2.92 resident,
  0.31 swapped).
  The fall from 4.03 GiB at 01:57:42Z began before the drop:
  at 01:57:54Z the host's `MemAvailable` read 0.00 GiB with `some avg10` 5.17,
  at 01:58:05Z 5.29 GiB with `avg10` 8.52,
  and the charge read 3.14 GiB at 01:58:17Z
  (`mem-second-4g-host-samples.jsonl` lines 36 to 39).
- the drop:
  the charge read 2.00 GiB at 01:58:40Z at the next sample after 3.23 GiB
  (1.90 resident,
  0.11 swapped),
  and 2.00 GiB at 01:58:51Z (1.86 resident,
  0.14 swapped),
  so the charge fell 1.23 GiB in the drop's own window.
  The guest's own `Cached` fell from 1,521,904 kB (1.45 GiB) at 01:58:26Z to 51,288 kB (0.05 GiB) at 01:58:31Z,
  and `MemFree` rose to 3,759,068 kB (3.58 GiB),
  so the guest freed 1.40 GiB of cache in that window.
  The host still held 1.86 GiB resident after both the drop and reporting.
- destroy:
  0.85 seconds (01:59:01.311Z to 01:59:02.165Z).

The preparation's three steps carry no timestamps of their own,
so no split of its length is claimed here.

### A default guest on container-built binaries

Guest `mem-third-8g-prebuilt` was `mvm`'s default again,
8,192 MiB,
the share and the reporting balloon,
and it did not build the crate:
it received the source tree and the two binaries the same container built,
at `/opt/git-policy-cli-lock`,
and ran the same lock arm directly.

It passed:

```text
# mem-third-8g-prebuilt-lock-arm.log.txt: the arm's summary line
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1356 filtered out; finished in 0.39s
```

with all 15 `LOCK` marker lines in the pulled log,
and the two binaries started at the container's path first:
the wrapper printed `monochromatic-git-policy-cli 0.6.1-alpha.46, shadowing git at /usr/bin/git`.

The host's charge to it,
one run,
from the gate reading at 03:56:49Z to the destroy at 04:02:19Z,
with two other rounds' guests on the host and the host's `MemAvailable` between 9.08 and 14.06 GiB:

- create:
  9.78 seconds (03:56:49.411Z to 03:56:59.186Z),
  and 9.5 seconds between the two lines of `mvm create`'s own log.
- the preparation:
  284.22 seconds (4 minutes 44 seconds),
  the ZFS binding's recipe with OpenZFS built in the guest;
  it ended at 04:01:43.826Z.
- the push of the container's source tree and both binaries,
  and their placement at `/opt/git-policy-cli-lock`:
  2.17 seconds for a 12,994,872-byte source tarball and two binaries of
  31,524,648 and 17,218,360 bytes (61.7 MB in all),
  with both starting at the end of it.
- the pool:
  0.39 seconds.
- peak charge:
  6.16 GiB at 04:01:26Z and 6.17 GiB from 04:01:37Z,
  all resident and no swap,
  with the host's `some avg10` at or under 0.48 throughout.
  The peak was reached before the preparation ended at 04:01:43.826Z,
  so it is the preparation's footprint,
  and the arm at 04:01:46Z did not lift it (6.17 GiB at 04:01:48Z).
  This run therefore does not measure the arm's charge on the container's binaries;
  what it adds is the arm's pass and the guest's own readings.
- the arm:
  0.75 seconds by the driver's clock,
  0.39 seconds by the test binary's own summary,
  and the summary is the figure comparable with the other cells'.
- the drop:
  no return.
  It ran from 04:01:47.139Z to 04:02:18.067Z.
  The charge read 6.17 GiB at 04:01:37Z,
  04:01:48Z,
  04:01:59Z and 04:02:10Z,
  while the guest's own `Cached` fell from 3,912,288 kB (3.73 GiB) at 04:01:34Z to 59,012 kB (0.06 GiB) at 04:01:49Z,
  its peak having been 3,949,596 kB (3.77 GiB) at 04:01:39Z,
  and its `AnonPages` from 1,541,700 kB (1.47 GiB) to 49,328 kB (0.05 GiB).
  The guest ended reading `MemFree` 7,756,180 kB of 8,131,780 kB,
  `Cached` 58,648 kB and `AnonPages` 49,480 kB,
  so it had freed about 5 GiB by its own account,
  and the host still held 6.17 GiB resident for its mapping 23 seconds after the drop,
  until the destroy.
- destroy:
  1.17 seconds by the driver's clock,
  0.90 seconds between the two lines of `mvm destroy`'s own log (04:02:18.686Z to 04:02:19.581Z).

### The lock driver's build at one job, and its arm

Guest `git-policy-lock-bounded` was `mvm`'s default,
8,192 MiB asked for (`MemTotal` 8,131,780 kB,
7,755 MiB),
prepared by the ZFS binding's recipe as the arms' guests are.
It then ran `managed-git-lock-guest.ts`'s `run` step as issue 6611's round left it:
a 6 GiB swap file in the guest,
then `cargo build --release --tests --locked --features test-only-switches --jobs 1`.

The same driver ran the same step on a guest of the same recipe before that change,
at cargo's default of one job per vCPU,
four in this guest,
and the guest's own killer ended it.
Its build log reads:

```text
# issue-6611-main-guest-lock-build.log.txt: the four-job build's own reasons
error: could not compile `monochromatic-git-policy-cli` (lib test)
Caused by:
```

The `Caused by` line holds the rustc command line,
34,157 characters of it,
and ends `(signal: 9, SIGKILL: kill)`;
the log's next line is `warning: build failed, waiting for other jobs to finish...`.
The kernel's own line,
and the guest's figures at that moment,
are in `issue-6611-main-guest-oom.log.txt`:

```text
# issue-6611-main-guest-oom.log.txt: the guest's sampler and its kernel at the kill
1795798798 MemTotal:=8131780 MemFree:=141500 MemAvailable:=63928 Cached:=18272 SwapTotal:=0 SwapFree:=0 AnonPages:=7701208 rustc_rss_kb=960704 cargo_rss_kb=116792
[Fri Nov 27 16:59:59 2026] Out of memory: Killed process 149027 (rustc) total-vm:8964104kB, anon-rss:6668028kB, file-rss:2292kB, shmem-rss:0kB, UID:0 pgtables:15928kB oom_score_adj:0
```

That guest had no swap at all (`SwapTotal` 0 kB),
and the killed rustc is the lib test's,
the target this arm never runs.
The host's own `guest-crate-build.log` for that run was empty:
`set -eu` ended the script at the build,
before the `tail` that would have printed the log,
which is why the step now prints it and exits with the build's status.

At one job the same guest's `/proc/meminfo`,
sampled every two seconds for the whole build,
reads `AnonPages` at 7,019,956 kB of 8,131,780 kB at the highest,
`MemAvailable` at 625,704 kB at the lowest,
and one `rustc` at a time at 7,174,296 kB of resident memory at its highest
(`issue-6611-one-job-guest-memory.log.txt`).
The swap file never held more than 7,216 kB of its 6 GiB,
and the build took 22 minutes 22 seconds,
inside the 40-minute bound the step keeps
(`issue-6611-one-job-guest-build.log.txt`).
The arm then ran to its end,
and the log the driver pulled carries all 15 `LOCK` lines and no `SKIP`:

```text
# issue-6611-one-job-lock-arm.log.txt: the arm's own summary line
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1369 filtered out; finished in 0.79s
```

So one release rustc of this crate's tests is the 6.7 to 6.9 GiB the handover names,
and a second one beside it is what this guest cannot hold:
that is what one job and the swap file answer,
and the figure the bound rests on is the guest's own `AnonPages` beside one rustc's resident memory.

### The four guests of 2026-11-25T21:14:34+00:00 to 2026-11-25T23:35:20+00:00

Guests `mem-a` to `mem-d` were one throwaway `mvm` guest each,
destroyed after their readings were pulled.

- `mem-a`,
  reporting off,
  one wrapper build:
  240 host samples between 2026-11-25T21:14:34+00:00 and 2026-11-25T22:10:05+00:00,
  of which 178 hold its QEMU process;
  peak charge 8.16 GiB at 21:47:19Z (3.71 resident,
  4.45 swapped);
  7.98 GiB before its drop at 21:54:43Z (0.98 resident,
  7.00 swapped),
  which ran with `MemAvailable` 17.12 GiB and `some avg10` 0.13;
  and 7.98 GiB after it at 21:55:46Z (1.09 resident,
  6.89 swapped),
  so the drop returned nothing.
  `some avg10` reached 53.54 and was above 1 in 83 of its 178 samples;
  `MemAvailable` was at or under 64 MiB in 11 of those 178 samples,
  and its lowest was 0.00 GiB.
  Its guest-side log ends at 21:51:34Z,
  before the drop,
  so no guest-side reading of the drop is kept,
  and its file holds no zram counters.
- `mem-b`,
  reporting on,
  one wrapper build:
  183 host samples between 2026-11-25T22:00:41+00:00 and 2026-11-25T23:09:46+00:00,
  of which 182 hold its QEMU process;
  peak charge 8.20 GiB at 22:46:32Z (6.48 resident,
  1.72 swapped);
  at rest 5.52 GiB at 23:01:00Z (0.20 resident,
  5.32 swapped),
  the device holding 13.25 percent,
  with `MemAvailable` 6.75 GiB and `some avg10` 0.00;
  after the drop 3.24 GiB at 23:01:46Z (0.25 resident,
  2.99 swapped),
  the device holding 8.73 percent,
  and the sample after the drop read `MemAvailable` 0.73 GiB with `some avg10` 1.20.
  So the drop returned 2.28 GiB,
  all of it from the swapped part,
  while the resident part rose 0.05 GiB.
  `some avg10` reached 24.94 and was above 1 in 68 of its 182 samples;
  `MemAvailable` was at or under 64 MiB in 2 of them.
- `mem-c`,
  the guest-agent route,
  which is what a host without `virtiofsd` gets:
  no `filesystem` device and no `memoryBacking`,
  `meta.json` reading `"fileTransfer": "guest-agent"`.
  QEMU then holds the guest's RAM as `memory-backend-ram` instead of the memfd,
  the largest mapping is `rw-p`,
  anonymous and private,
  and it carries the mergeable flag:
  `VmFlags` included `mg` on that mapping,
  and 7 of the process's 816 mappings carried it (the memfd guests:
  6,
  never the RAM mapping).
  The session unit charged its bytes to `memory.stat` `anon` rather than `shmem`.
  It was charged 3.07 GiB after the same preparation the others ran
  (2.67 resident,
  0.40 swapped),
  with `MemAvailable` 9.96 GiB and `some avg10` 0.10,
  and its drop returned nothing:
  3.07 GiB before,
  3.08 GiB after,
  while the guest's own `Cached` fell from 1,564,048 kB (1.49 GiB) to 59,248 kB (0.06 GiB).
  The price of the route is also visible:
  the guest has no `/mnt/shared`,
  through which every driver copies its subject tarball and pulls its logs,
  and that round pushed its snapshot through the guest agent instead,
  where the memfd route uses the share.
  That round's push durations are not kept in this evidence folder,
  and neither are `mem-c`'s create and destroy logs.
- `mem-d`,
  a 4 GiB guest,
  ran a smoke script rather than the arm,
  which stopped at a worktree refusal
  (`fatal: 'main' is already used by worktree at '/root/work/repo'`,
  `mem-d-guest-run.log.txt`):
  peak charge 0.76 GiB at 23:31:17Z (0.66 resident,
  0.10 swapped),
  and no build.
  It measures the floor of a guest that does nothing heavy,
  not an arm.

### What the cells do not compare

The figures are one run each,
under unlike pressure:

- the heaviest host pressure was in `mem-a`
  (`some avg10` 53.54,
  `MemAvailable` at or under 64 MiB in 11 of the 178 samples that hold its guest),
  and the lightest in `mem-third-8g-prebuilt`
  (`some avg10` 0.48 at most,
  `MemAvailable` minimum 9.08 GiB);
- the same preparation read 4.70 GiB at 02:15:01Z in `mem-second-8g`
  and 0.36 GiB by 02:15:45Z as the host's `some avg10` passed 34.75,
  while `mem-third-8g-prebuilt`'s preparation peak of 6.17 GiB was held with `some avg10` at or under 0.48:
  two runs of the same work,
  1.47 GiB apart;
- the 4 GiB guest's 4.04 GiB is its whole request,
  so it measures a ceiling;
- `mem-a` and `mem-c` ran without a reporting balloon,
  `mem-b` and `mem-d` with one,
  which is what their round recorded;
  no kept file records a guest's domain XML,
  and `balloon-check.txt` shows a balloon device only,
  which libvirt adds to a domain that does not name one,
  so it does not show reporting negotiated;
- `mem-c` held private RAM and the rest shared memfd RAM;
- the other rounds' guests numbered none in `mem-a`'s samples,
  one in `mem-b`'s,
  `mem-c`'s and `mem-d`'s,
  two in `mem-third-8g-prebuilt`'s,
  and three or four in `mem-second-4g`'s and `mem-second-8g`'s,
  so "the same other guests" is true of no pair here;
- the two cells that differ in the guest's size and share a route to the binaries,
  `mem-second-4g` and `mem-third-8g-prebuilt`,
  ran two hours and five minutes apart,
  their peaks at 01:56:18Z and 04:01:26Z,
  and their test binaries' test counts differ (1354 and 1356 filtered out),
  so they do not even share a crate revision.

What the cells do support is a reading per option:
the lock arm passes from binaries built outside the guest,
a guest that builds the crate used 7.29 GiB of its own memory for the build,
and the drops returned 0,
2.28,
1.25,
1.23,
0 and 0 GiB with no mechanism named.

## The decisions, each on its own

### Free page reporting: decided, and shipped

Decided by the owner on 2026-11-25T18:58-05:00
(`doc/decision/mvm-guests-report-free-pages.md`),
and in `mvm`'s source since commit `269b812807`:
every libvirt guest `mvm` creates asks for the reporting balloon.
Its saving is smaller than the charge difference that led to it,
and that difference is a difference of charge,
not of host RAM:
the decision's own `Why` compares 7.98 GiB against 5.52 GiB
(`mem-a` at rest and `mem-b` at rest),
and charge counts swapped pages at the size the guest swapped them.
Counted at the size zram held them at the same sample:

- `mem-b`,
  0.20 GiB resident plus 5.32 GiB swapped at the device's 13.25 percent,
  is about 0.9 GiB of host RAM;
- `mem-a`'s file holds no zram counters,
  so its compressed part is estimated at the 3.3 percent the device held at 2026-11-25T22:00:41+00:00,
  inside that guest's own window,
  and 0.98 GiB resident plus about 0.23 GiB gives about 1.2 GiB.

So the pair differs by about 0.3 GiB of estimated host RAM,
not 2.46 GiB,
and neither guest's compressed share was measured.
The decision record's measured sentence needs replacing with this one,
which is also the sentence the record should cite from here:

```text
# doc/decision/mvm-guests-report-free-pages.md: the measured sentence, corrected
Measured once each on this host (libvirt 12.9.0, QEMU 11.1.3) with an Ubuntu 24.04 guest after one build of
the git wrapper: the default guest's charge, its QEMU process's `Rss` plus `Swap`, stayed at 7.98 GiB at rest
and the guest with reporting on at 5.52 GiB. Charge counts swapped pages at the size the guest swapped them;
counting them at the size zram held them gives about 1.2 GiB for the default guest and about 0.9 GiB for the
guest with reporting on, about 0.3 GiB apart, and both are estimates from one run each under different
pressure. Reporting's saving on host RAM at rest is therefore smaller than that 2.46 GiB charge difference
(`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`, the section "Free page reporting: decided, and
shipped").
```

The section the record cites today,
"Free page reporting on,
the same guest with one domain attribute",
is not a heading of this document;
this section,
"Free page reporting:
decided,
and shipped",
is the one to cite.

The decision's limits are the ones measured here:
one run each,
a pressure-dependent split,
an unmeasured page-fault cost,
and no return while a build's pages are live.

### Should a driver drop its guest's page cache between its arms?

What it would change:
a driver change,
one command after each arm's evidence is pulled,
in the drivers whose `all` step runs more than one arm
(`doctor-zfs-route-guest.ts:212` and `:215`,
`removal-lineage-proof-guest-arm-scripts.ts:284` and `:291`,
`mount-git-worktree-clone-datasets-guest.ts:457`,
`:510`,
`:650` and `:896`,
`start-probe-guest.ts:859`).
No `mvm` code and no arm's steps.
A driver that runs one arm and then destroys its guest has no next step to warm,
so a drop there buys nothing.

What is measured,
one run per guest.
Each line names what the host read at the drop and after it,
and what the guest's own `/proc/meminfo` read in the same window,
because the guest's view is what says whether a fall could be the drop's doing:

- `mem-b`,
  a default guest with reporting on,
  5.52 GiB (0.20 resident,
  5.32 swapped) at 23:01:00Z,
  with `MemAvailable` 6.75 GiB and `some avg10` 0.00;
  3.24 GiB (0.25 resident,
  2.99 swapped) at 23:01:46Z,
  so 2.28 GiB less,
  all of it from the swapped part,
  with the resident part up 0.05 GiB.
  The sample after the drop read `MemAvailable` 0.73 GiB with `some avg10` 1.20.
  The guest's own log ends at 22:56:01Z,
  five minutes before the drop,
  so this fall has no guest-side reading.
- `mem-second-8g`,
  a default guest that built the crate,
  6.69 GiB at 02:26:47Z with `MemAvailable` 13.12 GiB and `some avg10` 0.04;
  5.44 GiB at 02:27:22Z,
  so 1.25 GiB.
  In that window the guest's own `Cached` fell 0.44 GiB and its `AnonPages` 1.93 GiB;
  the cache is the part a drop frees,
  and no mechanism is named here for the rest.
- `mem-second-4g`,
  a 4 GiB guest on container-built binaries,
  3.23 GiB at 01:58:28Z;
  2.00 GiB at 01:58:40Z,
  so 1.23 GiB,
  while the guest's own `Cached` fell 1.40 GiB in the five seconds before it.
  The charge had already fallen 0.89 GiB from 4.03 GiB at 01:57:42Z,
  as `MemAvailable` went from 1.40 GiB to 0.00 GiB at 01:57:54Z with `some avg10` 8.52 at 01:58:05Z.
- `mem-third-8g-prebuilt`,
  a default guest on container-built binaries,
  6.17 GiB at 04:01:37Z with `MemAvailable` 12.57 GiB and `some avg10` 0.03;
  6.17 GiB at 04:01:48Z,
  04:01:59Z and 04:02:10Z,
  so nothing,
  while the guest's own `Cached` fell 3.67 GiB and its `AnonPages` 1.42 GiB.
- `mem-a`,
  the default guest of the decision's comparison,
  which carried no reporting balloon,
  7.98 GiB (0.98 resident,
  7.00 swapped) at 21:54:43Z with `MemAvailable` 17.12 GiB and `some avg10` 0.13;
  7.98 GiB (1.09 resident,
  6.89 swapped) at 21:55:46Z,
  so nothing,
  and the guest's own log ends at 21:51:34Z,
  before the drop.
- `mem-c`,
  a guest with private RAM whose round recorded no reporting balloon:
  3.07 GiB at 23:20:41Z with `MemAvailable` 9.96 GiB and `some avg10` 0.10;
  3.08 GiB at 23:21:02Z,
  so nothing,
  while the guest's own `Cached` fell 1.44 GiB.

Six readings,
one run each:
three returned nothing,
and 2.28,
1.25 and 1.23 GiB came back.
The `MemAvailable` at each drop's own sample ran from 6.75 to 17.12 GiB,
and no ordering holds:
the 2.28 GiB return came at the lowest of those readings,
the 1.23 GiB one at 14.05 GiB,
and `mem-a`'s drop at 17.12 GiB returned nothing.
Nothing here names what decides.

What it costs:
a cold page cache for the next arm in the same guest,
plus the driver change;
in a driver that runs one arm,
a drop before the destroy buys nothing.

Recommendation:
not now.
The returns run from nothing to 2.28 GiB with no mechanism named,
a drop only helps the next arm of the same driver run,
and the cost,
a cold cache,
is certain.
The scope is a driver change in the four drivers "What it would change" names;
if a return is established later,
each owes one line.

Ranking:
not now > drop in the four drivers that run more than one arm > never.
Not now keeps a measured 2.28 GiB possibility open for a step that costs nothing today,
while the middle option spends a driver change and a cold next arm on a return nothing explains;
the middle option still beats never,
because never throws away the largest reading,
2.28 GiB.

Question for the owner,
ready to paste
(this one is under 1,500 characters,
as every form here is):

```text
# doc/planning/mvm-guest-memory-held-for-a-rounds-life.md: the cache-drop question
Should a driver drop its guest's page cache between its arms?
Not now (Recommended): six drops, one run each. Three returned nothing; 2.28, 1.25 and 1.23 GiB
came back. MemAvailable at each drop's own sample ran from 6.75 to 17.12 GiB, with no ordering,
so nothing here names what decides. A drop only helps the next arm of the same driver run, and
most drivers run one arm and destroy the guest. Pro: costs nothing today. Con: the host keeps a
guest's cache between arms.
Drop in the four drivers that run more than one arm (doctor-zfs-route, removal-lineage-proof,
mount-git-worktree-clone-datasets, start-probe): pro, a drop returned 2.28 GiB once. Con, a driver
change and a cold next arm, for a return nothing explains.
Never: pro, the question closes. Con, gives up the largest reading, 2.28 GiB.
Ranking: not now > drop in those four > never, because not now keeps the reading open at no cost.
```

### Should a driver create, prepare and destroy a guest per arm?

What it would change:
the drivers whose `all` step runs more than one arm
(`doctor-zfs-route-guest.ts:265`,
`removal-lineage-proof-guest.ts:438`,
`mount-git-worktree-clone-datasets-guest.ts:931`,
`start-probe-guest.ts:859`,
all quoted in "How a round uses guests today") would create,
prepare and destroy a guest for each arm instead of for each `all` step.
No `mvm` code.

What is measured,
one run per guest:

- destroy returns the whole charge:
  the sample after `mem-b`'s destroy holds no QEMU process for it,
  and the destroys kept took 0.85,
  1.03 and 1.17 seconds by their drivers' clocks,
  the last being 0.90 seconds between the two lines of `mvm destroy`'s own log.
- create took 10.7,
  10.5 and 9.78 seconds by the drivers' clocks,
  the last being 9.5 seconds between the two lines of `mvm create`'s own log.
- the preparation each create owes:
  the guest installs packages,
  builds OpenZFS 2.4.4 and installs Rust and `cargo-nextest` from source.
  One preparation was timed,
  284.22 seconds (4 minutes 44 seconds);
  the other cells' preparation logs carry no timestamps,
  so no split of theirs is claimed.
- an arm that compiles pays the build again:
  7 minutes 40 seconds with cargo's default jobs in `mem-second-8g`;
  the arms themselves took 1.13,
  0.57 and 0.39 seconds by their test binaries' summaries.
- `mem-c`'s create and destroy were not kept in the evidence folder,
  so no duration of that route is quoted here.

So one more guest owes about 10 seconds of create plus the one timed preparation of 284.22 seconds,
before any build,
against arms of 0.39 to 1.13 seconds.
No run here measured the gap between two arms of one driver run:
each cell ran one arm,
and the drivers' own logs are not in this folder.

Recommendation:
not now.
A create plus the preparation is about five minutes per extra guest,
an arm is about a second,
and only four drivers would have a next arm to isolate;
no measured gap justifies that price.
The scope is those four drivers;
the rest already destroy their guest after their one arm.

Ranking:
keep one guest per driver run > clone a prepared image per arm > create per arm.
Keeping beats cloning because keeping is measured at one preparation per driver run,
while cloning is unmeasured;
cloning beats creating per arm because cloning aims at the 284.22 second preparation,
while creating per arm is measured to cost about five minutes per arm it isolates.

Question for the owner,
ready to paste
(this one is under 1,500 characters):

```text
# doc/planning/mvm-guest-memory-held-for-a-rounds-life.md: the guest-per-arm question
Should a driver create, prepare and destroy a guest per arm instead of per driver run?
Keep one guest per driver run (Recommended): pro, the preparation is paid once per run and the arms
are 0.39 to 1.13 s. Con, the guest's charge stays between arms.
Clone a prepared image per arm: pro, it could cut the 284.22 s preparation that makes per-arm guests
dear. Con, unmeasured, and it needs a prepared image and a driver change.
Create per arm: pro, every arm starts fresh and the charge returns at each gap. Con, about 10 s of
create plus the 284.22 s preparation per arm, plus 7 m 40 s if that arm builds the crate.
Ranking: keep one guest > clone a prepared image > create per arm, because keeping is measured at
one preparation per run, cloning could cut that preparation but is unmeasured, and creating per arm
is measured to cost minutes per arm.
```

### Should the crate's test binaries be built outside the guest?

The owner reopened this question on 2026-11-28 for room on this machine for more guests,
and the same night moved every guest round to OVHcloud.
That move turned the trade round.
A rented guest "uses none of this machine's memory" whichever route builds its binaries,
so the reason the question was reopened no longer applies,
and building outside is now the route that puts a compile on this machine.
What the question asks is therefore not whether the compile may leave this machine,
but which route gives a rented round the fewest billed minutes,
and what it costs on this machine to do so.

The order of the options this section ranks is the one the last revision gave.
The reason for it is not:
the 3.08 GiB of this machine's memory that the last revision counted as delivered by building outside
is what building outside takes from this machine while its container build runs,
and keeping the build in the guest takes none of it.

Everything here is unapproved and non-final.
It is written by an agent and the owner decides.
It reports what the rounds measured,
what they could not measure and why,
and ends as a design with five questions,
each with the mechanism of every option,
what a yes would store or change for good,
what it gives up,
and what a yes would leave undecided.

This section has had six same-vendor gate reads:
four before the owner shelved the document on 2026-11-26,
one of the section on 2026-11-28 that found five High findings,
eleven Medium and six Low,
and one of the section after its last revision,
also on 2026-11-28,
that found three High,
twelve Medium and twelve Low,
and the verdict that it was not ready to be put to the owner.
Every one of them is a second pass by the same vendor as the session that wrote the text,
so none of them is an independent review.
This revision answers each finding of the last read:
it changed the text where the finding held and says in its own report where it did not,
and it made the two measurements the read named as what would settle its three High findings:
the lock driver's target built in the newest CachyOS image this repository's own resolver picks for this machine,
with `cargo-zigbuild` targeting glibc 2.39,
and one round on `b3-8-flex` in which that build is issued when the machine's create is.

#### What the owner's words ask, and what the record has decided since

The owner's answer that reopened the question,
whole
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"Building the test binaries outside the guest"):

> How:
> one round measures the route on the ZFS recipe's guest:
> the test binaries are built once per commit in a container whose glibc is the guest's (Ubuntu 24.04),
> at the same absolute path,
> then pushed into a 4 GiB guest that runs no compiler.
> It returns as a measured design for you to accept;
> no driver changes before that.
> Gives:
> possibly eight small guests under the cap.
> Gives up:
> one round's work now;
> the container build cost 289 s and a 9.0 GiB host peak in its one measurement;
> the crate split will move the figures,
> which is why you shelved it.

Later the same night the owner chose guests on OVHcloud
(that record,
"Where more memory comes from"):

> How:
> guest rounds rent a machine by the second through mvm's new ovh backend,
> so a guest uses none of this machine's memory.

The record has also decided three things the owner's text leaves open,
and every figure in this section is measured on them:

- the size a guest round names is `b3-8-flex`:
  2 vCPUs,
  8000 MiB,
  50 GB of disk,
  about CA$0.098 an hour
  (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  "The size guest rounds name");
- "five fit inside the quota at once.",
  and "A round whose arm does not fit says so and takes the next flexible size up"
  (the same section of the same record);
- every OVHcloud machine is made as a flexible instance where its size has a twin,
  because the owner said "\"flexible instance\" should always be checked."
  (the same record,
  "Every OVHcloud machine is a flexible instance,
  2026-11-28").

The owner's text paired building outside with "a 4 GiB guest".
The size the record names now,
`b3-8-flex`,
is 8000 MiB,
which the guest reads as 7,937,936 kB (7,751.9 MiB,
7.57 GiB).
What a smaller flexible size would be worth is a consequence the owner can weigh,
and the section "What a smaller flexible size would be worth" states it without deciding it.

#### The rounds, and which machine each figure belongs to

Every figure here is a reading of one machine or of one container build,
and each is named with the machine that produced it.
Eight machines and six container builds stand behind this section:

- `gb-i1`,
  a local libvirt guest at `mvm`'s default 8,192 MiB and 4 vCPUs,
  run before the OVHcloud decision reached the round:
  the control that built the lock driver's target inside a guest;
- `gb-i2`,
  a `b3-8-flex` machine that built the same target inside itself;
- `gb-o7`,
  a `b3-8-flex` machine that ran the same arm from binaries a container on this host had built;
- `gb-o1`,
  a `d2-4` machine (2 vCPUs,
  4 listed GiB) that ran the same arm from the container's binaries;
- `gb-o2`,
  a second `d2-4` machine that ran no step of the arm,
  and whose lines are kept because they show a create reaching SSH;
- `gb-o4` and `gb-o5`,
  two `b3-8-flex` attempts that ran no step of the arm:
  `gb-o4` prepared a machine before the round's own unpack step failed,
  and `gb-o5` is a create OVHcloud refused for the project's memory quota;
- `gb-r1`,
  the `b3-8-flex` machine of the round this revision added,
  whose container build is the CachyOS one and whose steps are the only ones in this section that time a build issued
  with a create.

The container builds:

- three in an Ubuntu 24.04 image,
  on this host:
  and the lock driver's target twice on unchanged input,
  in 801 s and 736 s whole with 2.86 and 3.63 GiB at its peaks,
  and the forced act's library test once,
  in 1,128 s whole with 7.48 GiB at its peak;
- one in the same Ubuntu image on `b3-8-flex`'s pair (754 s whole,
peak of 3.08 GiB);
- two in the newest CachyOS image this repository's resolver picks for this machine,
  the first alone on this host in 834.4 s with a 2.96 GiB peak,
  and the second issued with `gb-r1`'s create,
  this revision's.

A time from one machine is not a time from another,
and the section says which machine each figure is when it uses one.
The guest's own `AnonPages` is the quantity this round compares across machines,
and a container's `memory.peak` is a cgroup figure that counts page cache,
so the two are set beside each other as what each machine held and not as one quantity.

#### The control arm, measured once

Guest `gb-i1` was `mvm`'s own `create` with no option:
8,192 MiB asked for,
4 vCPUs,
the virtiofs share and the shared memfd backing,
and `freePageReporting='on'` in the domain `mvm` wrote
(`gb-i1-inside-lock-domain.xml.txt`,
which is the domain file as libvirt kept it:
`<memory unit='KiB'>8388608</memory>`,
`<memballoon model='virtio' freePageReporting='on'>`).
The guest was made by the worktree's own built `mvm`
(`mise run //package/mvm/cli:build`,
the dist that names `freePageReporting`),
and the ZFS binding's recipe prepared it exactly as a driver's `prepare` step does,
OpenZFS 2.4.4 built inside the guest included.

Its steps,
from this host's clock (`gb-i1-inside-lock-steps-2026-11-28T12-15Z.txt`):

- slot:
  1,560 s of waiting for fewer than six guests alive,
  which is where that time went;
- create:
  9.8 s (12:15:41.067Z to 12:15:50.892Z);
- prepare:
  360 s (12:15:51Z to 12:21:51Z);
- the source push:
  0.11 s,
  because a libvirt `mvm push` lands in the host's own virtiofs folder;
- the crate build,
  as one detached script:
  746 s by this host's clock,
  of which the guest's `cargo build` reports 12 m 10 s
  (12:21:52Z to 12:34:03Z,
  `gb-i1-inside-lock-crate-build.log.txt`);
- the pool:
  0.47 s;
- the arm through `cargo nextest`:
  2.376 s by this host's clock,
  and 1.49 s by the test binary's own summary;
- destroy:
  1.9 s.

One step of that table failed:
the round's own script also started the arm from the test binary without being given one,
which ran the crate's directory and was refused
(`gb-i1-inside-lock-arm-direct.log.txt`).
Its own header says it ran that step before the driver's own `cargo nextest` arm and that the arm "passed afterwards";
the step file's times say the opposite,
`arm-nextest` ending at 12:34:20.214Z and `arm-direct` starting there,
and the section follows the times.
It is a defect of the round's script and not of the route;
the driver's own arm had already passed.

The arm passed with all fifteen `LOCK` marker lines and no line starting with `SKIP`
(`gb-i1-inside-lock-arm.log.txt`):

```text
# gb-i1-inside-lock-arm.log.txt: the arm's summary line
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1383 filtered out; finished in 1.49s
```

The guest's own `/proc/meminfo`,
sampled every five seconds for its whole life
(`gb-i1-inside-lock-guest-memory.log.txt`,
220 samples),
gives these peaks:

- the preparation (apt,
  then OpenZFS's `make --jobs=4`):
  `AnonPages` 1,542,168 kB (1.47 GiB),
  `MemAvailable` never below 6,023,868 kB (5.75 GiB);
- the crate build:
  `AnonPages` 3,018,988 kB (2.88 GiB) at 12:27:57Z,
  `MemAvailable` down to 4,619,820 kB (4.41 GiB) at the same sample,
  `Committed_AS` 3,511,192 kB;
- the arm and the pool:
  `AnonPages` 66,920 kB in the one sample that caught them,
  `MemAvailable` 7,486,764 kB.

The guest's swap file of 6 GiB,
which the driver's own build step makes,
was not needed:
71 of its 220 samples read `SwapTotal:=0 SwapFree:=0`,
and the other 149 read `SwapTotal:=6291452` with `SwapFree` the same number,
so no swap was used.
Two counted reads of that file give those numbers:
for each field,
cut the field out of every line,
sort it and count the runs.
The rented machines had no swap at all:
all 269 samples of `gb-o1` read 0.
The section wrote 6,291,456 kB and four kilobytes used,
which was wrong in both numbers.

The 2.88 GiB belongs to `gb-i1`,
not to a `b3-8-flex` machine.
The last revision's text attached it to "a machine of that size";
`gb-i1` is a local guest of 8,192 MiB with 4 vCPUs,
made by `alpha.52`,
and the `b3-8-flex` pair ran on `alpha.54`.
The `b3-8-flex` machine that built inside itself,
`gb-i2`,
has no memory sampler:
its file holds the steps,
a build log with two `free` readings,
and the create and destroy lines,
so the only thing its own log shows about its memory is those two readings,
both taken before its build
(`gb-i2-inside-lock-crate-build.log.txt`).
The section's "made and left untouched" about its swap file is therefore more than the file shows,
and what the file shows is that the swap file was made and that the second `free` reading was taken before the compiler started.

The guests' unit,
read from its own cgroup
(`gb-i1-inside-lock-host-samples.jsonl`,
111 samples every ten seconds),
with what else was alive in it:

- before the create,
  at 12:15:41Z,
  with five other rounds' guests alive:
  `memory.current` 23,389,204,480 bytes and `memory.swap.current` 8,512,380,928 bytes;
- during the preparation,
  at 12:18:53Z,
  with `gb-i1` and five others:
  26,074,988,544 and 8,683,679,744 bytes;
- during the build,
  at 12:27:56Z,
  with `gb-i1` and five others:
  22,157,574,144 and 20,633,591,808 bytes;
- at the unit's highest charge in the guest's life,
  12:34:10Z,
  with `gb-i1` and five others:
  29,492,166,656 and 16,602,726,400 bytes,
  46,094,893,056 in all,
  while the machine's `MemAvailable` read 2,080,968 kB;
- the sampler was stopped 1.6 s after the arm and 2 s before the destroy returned,
  so no sample of the unit after this guest was gone is in the file.

No effect size is claimed from those four readings:
five other guests came and went inside the guest's life,
one of them leaving and another arriving between two samples,
so the unit's charge moved for reasons this run did not cause.
The figure this round can attribute to its own guest is the guest's own `AnonPages`,
which is the guest's accounting of its own anonymous memory.

#### The outside arm, on a rented 4 GiB machine

Guest `gb-o1` was made on the ovh backend,
prepared by the same recipe step the control used,
given the container's source tree and its two binaries at `/opt/git-policy-cli-lock`,
and asked to run the same arm from the test binary itself.
It passed,
with all fifteen `LOCK` marker lines and no line starting with `SKIP`
(`gb-o1-outside-lock-arm.log.txt`):

```text
# gb-o1-outside-lock-arm.log.txt: the arm's summary line
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1383 filtered out; finished in 0.83s
```

The wrapper the test binary starts ran too,
from the container's path:
`monochromatic-git-policy-cli 0.6.1-alpha.52, shadowing git at /usr/bin/git`
(`gb-o1-outside-lock-place.log.txt`).
The arm started no compiler.
The step that unpacked the two binaries printed `cargo is not on PATH in this guest`,
which is a statement about that step's `PATH` and not about the machine:
the recipe's preparation had already built OpenZFS 2.4.4 and installed Rust 1.100.0 and `cargo-nextest` 0.9.152 inside it,
with a rustup toolchain under `/root/.cargo`
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`,
the toolchain step around its `RUST_TOOLCHAIN` constant;
this section's own step list names "its Rust and nextest install").
So "no compiler ran there" was wrong as this section first wrote it:
a compiler runs there in the preparation,
and what the arm needs is none.
Removing the toolchain from the preparation would be a change to the ZFS binding's recipe,
which lives in another package and which no section here owns.

Its steps,
from this host's clock (`gb-o1-outside-lock-steps.txt`):

- the listing and its count:
  6.1 s before the create and 4.3 s after it;
- create:
  83 s (13:02:18Z to 13:03:41Z),
  of which the instance answered BUILD at 13:02:36.816Z,
  read `running` at 13:03:22.461Z (45.6 s later),
  and was `ready` at 13:03:37.665Z,
  60.8 s after its BUILD line
  (`gb-o1-outside-lock-create-and-destroy.log.txt`).
  The section wrote "BUILD for 6 s and answered SSH 61 s later",
  which no pair of those lines gives;
  OVHcloud bills from `ACTIVE`,
  so the figure it was meant to give is the billed window that "What each option costs on `b3-8-flex`" states.
- the release it booted,
  read from the machine:
  6.8 s;
- prepare:
  1,304.8 s (13:04:01Z to 13:25:46Z),
  the recipe's apt step,
  its OpenZFS 2.4.4 build and its Rust and nextest install,
  on the machine's two vCPUs;
- the push of the 14,807,265-byte source tree and the 20,234,246-byte artifacts tarball:
  13.2 s;
- unpacking both at the crate path:
  6.7 s;
- the pool:
  6.3 s;
- the arm:
  6.567 s by this host's clock for the whole `mvm exec`,
  and 0.83 s by the test binary's own summary;
- pulling the arm's log and the guest's samples:
  4.5 s and 8.5 s;
- destroy:
  64.8 s,
  of which the delete was accepted 0.3 s after the call,
  `DELETING` was read 2.7 s after it,
  and the listing let the instance go 56 s after it.
  The section's "2.7 s was the delete being accepted" is therefore one step early.
  The record quotes OVHcloud as stopping billing "only when the instance is deleted"
  (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  the billing passage),
  so the window is charged to the end of the listing,
  and `DELETING` lasted 11 to 56 s across these logs.

The machine's own `/proc/meminfo`,
sampled every five seconds for its whole life
(`gb-o1-outside-lock-guest-memory.log.txt`,
269 samples),
with `MemTotal` 3,911,564 kB (3.73 GiB):

- the preparation:
  `AnonPages` 1,545,504 kB (1.47 GiB) at 13:24:28Z,
  `MemAvailable` down to 1,937,976 kB (1.85 GiB) at the same sample;
- the push,
  the unpacking,
  the pool and the arm,
  in seven samples:
  `AnonPages` at most 67,120 kB,
  `MemAvailable` never below 3,363,596 kB (3.21 GiB).

So a machine of 4 listed GiB,
which is 4000 MiB and 3,911,564 kB of `MemTotal` (3.73 GiB),
ran the arm from the container's binaries,
and the whole machine's peak was the preparation's 1.47 GiB,
with 1.85 GiB of it to spare.
What the arm itself needs above the machine's idle is under 0.1 GiB.
The section first wrote "a guest of 4,096 MiB",
which is neither what the size holds nor what the guest reads:
a size listed with 4 holds 4000 MiB
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"What a size's memory number comes to inside the guest").

A second run of the same arm was started on the same flavour and ran no step of the arm.
Its own lines are committed and say where it fell
(`gb-o2-outside-lock-create-and-destroy.txt`):
its create answered BUILD at 13:32:39.879Z,
read `running` at 13:33:24.422Z and was `ready` at 13:33:45.166Z,
so the section's account of it,
that `mvm create` stopped while it waited for SSH,
is wrong;
the round destroyed the machine by its guest name at 13:33:57.875Z,
the sampler push that came next was refused because the instance was already `DELETING`,
and the recipe's destroy then found no instance to destroy.
What made the round take the machine away 12 s after it was ready is not in any line the round kept.
So nothing of that attempt is a reading of the route;
its create is a second reading of how a rented create behaves,
and it reached SSH like the first.

#### The container side of the route, measured six times on three artifact sets

Each Ubuntu container ran in its own `systemd-run --user --scope --slice=agent-work.slice`,
and `MemoryMax=12G`,
`CPUQuota=400%`,
`TasksMax=1024`,
`IOWeight=1` and `RuntimeMaxSec=2400`,
as `podman run --rm --cpus 2 --memory 10g --pids-limit 1024 --blkio-weight 10`,
and each built this round's snapshot of commit `f855df5467`
(the drivers' `copyWrapperSnapshot` list,
14,807,265 bytes) at the path the driver holds its crate at.

- The lock driver's target,
  `build --release --test native_binary --locked --features test-only-switches --jobs 1`,
  built at `/opt/git-policy-cli-lock`:
  801 s from the container's start to its end,
  of which the `cargo` build is 762 s (11:49:55Z to 12:02:37Z),
  and the container's own `memory.peak` reads 3,073,142,784 bytes (2.86 GiB)
  (`container-build-lock-2026-11-28T11-49Z.txt`).
- The same build repeated on unchanged input,
  at 12:39:54Z:
  736 s from the container's start to its end,
  of which the `cargo` build is 690 s,
  and the container's own `memory.peak` reads 3,897,663,488 bytes (3.63 GiB)
  (`container-build-lock-repeat-2026-11-28T12-39Z.txt`).
- The forced act driver's own build,
  `test --release --lib --no-run --locked -j 1`,
  which carries no `--features test-only-switches`,
  built at `/opt/forced-act`:
  1,128 s from the container's start to its end,
  of which the `cargo` build is 1,091 s (12:08:00Z to 12:26:11Z),
  and the container's own `memory.peak` reads 8,031,784,960 bytes (7.48 GiB)
  (`container-build-forced-act-2026-11-28T12-07Z.txt`).
- The same lock target for `b3-8-flex`'s pair,
  at 21:46:32Z to 21:58:25Z:
  754 s from the container's start to its end,
  713 s of compiling,
  `cargo`'s own line reading `Finished ... in 11m 48s` (`container-build-lock-b3-8-flex-2026-11-28T21-45Z.txt`),
  and a `memory.peak` of 3,310,645,248 bytes (3.08 GiB).
- The lock target in the CachyOS image this revision built,
twice (see "The CachyOS build this revision made").

The image was `docker.io/library/ubuntu:24.04`,
Ubuntu 24.04.5 with glibc 2.39 (2.39-0ubuntu8.12 once its packages were installed),
and the toolchain was the one the recipe pins,
Rust 1.100.0 and cargo 1.100.0.
Each binary needs at most `GLIBC_2.39`,
which is the guest's own floor,
and that floor is the crate's own:
the crate needs glibc 2.39 by its source,
because it links `pidfd_spawnp` and `pidfd_getpid`,
which glibc added in 2.39
(`package/git-policy/cli/README.md`,
"Requirements").
So every route's binary floors at 2.39,
the inside route's as much as the outside one's,
and no route leaves or loses a libc margin on this crate:
the last revision offered "the libc margin" as something building outside gives up,
and there is no margin to give up.

The paths the binaries carry are the ones the guest will hold them at:

- the lock driver's test binary,
  17,682,608 bytes,
  names `/opt/git-policy-cli-lock` 27 times,
  and its wrapper,
  32,547,448 bytes,
  names it 97 times;
- the forced act's library test binary,
  89,659,368 bytes,
  names `/opt/forced-act` 111 times and the lock driver's path not at all;
- neither lock artifact carries this host's checkout path,
  and the one occurrence of `~/Monochromatic` in the test binary is a fixture string in the crate's own tests
  (`package/git-policy/cli/src/native/worktree/worktree_clone_domain_tests.rs`,
  the fixture's own path string).

Packed for pushing,
the lock driver's two artifacts are 20,234,246 bytes
and the forced act's one artifact is 32,271,900 bytes.
So the container side of the route has been measured on six builds of three artifact sets:
the lock driver's pair four times (twice in Ubuntu on this host,
once in Ubuntu for `b3-8-flex`,
and twice in CachyOS),
and the forced act's one binary once.
Four of those builds are one target set repeated.
The two `memory.peak` readings of the Ubuntu lock build,
2.86 and 3.63 GiB,
differ by 0.77 GiB on unchanged input,
which is 27 percent,
and that spread alone is larger than the 0.38 GiB of a machine of 4 listed GiB
that the inside route's build would leave by `MemAvailable`,
as "What the numbers change in this question" argues.
And a container's `memory.peak` is a cgroup figure that counts page cache,
where a guest's `AnonPages` counts only anonymous memory,
so the two numbers are not comparable quantities and are set beside each other here only as what each machine held.

The `b3-8-flex` pair's artifacts have no per-artifact line in the log that file cites.
The section used to say that pair's two artifacts were 18,127,040 and 32,623,152 bytes,
`GLIBC_2.39` each,
and that the guest held "the container artifact's own sha256,
`d18461a2...`".
`container-build-lock-b3-8-flex-2026-11-28T21-45Z.txt` lists the two executable paths and
`artifacts-tarball 20442085 bytes`,
and nothing else;
the checksum appears once,
in `gb-o7-outside-lock-arm-direct.log.txt`,
as the sha256 of what the guest held at the path,
with nothing in the round's files to compare it against,
because the artifacts themselves were not kept.
So the sizes,
floors and checksums of that pair are not shown,
and the sentence that the guest ran the binary the container built is reworded to what is shown:
the guest held a file at the path the container's `cargo` reported,
that file was executable and passed the arm,
and the sha256 of what the guest held is that log's line.
The CachyOS build this revision made logs each artifact's size,
floor and sha256,
and the measurement is committed with them,
so the chain is shown for the pair this revision ran.

#### What the numbers change in this question

The proposal's earlier case rested on a build the driver no longer runs.
The one guest that built the crate in the 2026-11-26 cells put 7,641,948 kB (7.29 GiB)
of its own `AnonPages` into `cargo build --release --tests --locked` at cargo's own job count.
Issue 6612's round narrowed the lock driver to the one target its arm starts,
at one job,
and this round's control run measures that narrowed build:
`AnonPages` 3,018,988 kB (2.88 GiB) of `gb-i1`'s 7,941 MiB,
which is 7.755 GiB and not 7,755 MiB
(the unit the section first wrote was off by 1,024;
`MemTotal` reads 8,131,780 kB),
with `MemAvailable` never below 4.41 GiB
and `gb-i1`'s 6 GiB swap file untouched.

The outside route's guest-side saving is now measured,
on a machine of its own:

- the preparation is the same work on both routes and peaks at the same figure,
  1,542,168 kB (1.47 GiB) on `gb-i1` and 1,545,504 kB (1.47 GiB) on `gb-o1`;
- the crate build is what the inside route adds above it:
  3,018,988 kB (2.88 GiB) against the preparation's 1.47 GiB;
- the arm from the container's binaries adds almost nothing:
  67,120 kB at most across the seven samples of `gb-o1` that hold the push,
  the unpacking,
  the pool and the arm;
- so the inside route's peak is 1.41 GiB above the outside route's,
  and the outside route's whole machine peak,
  preparation included,
  was 1.47 GiB of a 4 GiB machine,
  with 1.85 GiB to spare.

Two things follow:

- a machine of 4 listed GiB runs the arm from the container's binaries,
  preparation and all,
  and so does a `b3-8-flex` machine (see "The arm from pushed binaries on `b3-8-flex`");
- what the inside route would need of a 4 GiB machine is not measured,
  and the read of 2026-11-28 is right that the section's 0.85 GiB made it look comfortable.
  That figure compared the build's `AnonPages` (2.88 GiB) with the machine's `MemTotal` (3.73 GiB).
  The like measure is `MemTotal` minus `MemAvailable` at the build's peak sample,
  which was 3,511,960 kB (3.35 GiB),
  so a machine of 3.73 GiB would have had 0.38 GiB left,
  before swap;
  and an idle `d2-4` holds 0.38 GiB of memory that is not available with 58,312 kB of `AnonPages`,
  so that arithmetic already contains the idle baseline and the 0.38 GiB is not a second deduction.
  The fit is therefore tight,
  and the driver's 6 GiB swap file is what would decide it.
  What this revision measured is the inside build on `b3-8-flex`,
  a machine of 8000 MiB,
  not on a 4 GiB one:
  the inside build was not run on a machine of 4 listed GiB.
- the heavier drivers cost more,
and they are the ones the inside route cannot serve on the named size:
  the forced act's container build took 1,091 s of compiling at 7.48 GiB,
  which is 2.4 times the lock target's 3.08 GiB,
  and the one 2026-11-26 in-guest build of it held 6.67 GiB of `AnonPages` with 0.60 GiB available on a 7.76 GiB guest.
  `b3-8-flex` yields 7,751.9 MiB of `MemTotal`,
  193,844 kB less than the guest that held that build,
  so whether it fits the named size is not shown:
  what is shown is that the guest that held it had 0.60 GiB available at its peak,
  and "the inside build fits there" is measured for the lock driver only.
  The record's own answer for such a round is "takes the next flexible size up",
  `b3-16`,
  at about twice the hour
  (`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
  "The prices,
  whole";
  `b3-16` CA$0.19135 against `b3-8` CA$0.09799).

Against the saving,
the container is not free:
it took 762 s and 690 s of compiling in two Ubuntu runs of unchanged input
against the guest build's 731 s on this host's four vCPUs,
a ratio of 0.94 to 1.04 whose two ends are wider apart than the gap between the two routes,
so no difference in compiling time is claimed.
Two confounds belong to that ratio,
and the read named both.
The control's build ran from 12:21:52Z to 12:34:03Z,
and the forced act's container build ran from 12:08:00Z to 12:26:11Z on this same host,
so 259 s of the control's 731 s overlapped a container that peaked at 7.48 GiB;
five other rounds' guests were alive at the same time,
and the machine's `MemAvailable` fell to 550,048 kB at 12:19:41Z inside that window.
The section's "one guest,
one build,
one arm" is true of its own guest and not of the machine.
The forced act's 1.49 divides a library-test build against the lock target's guest build;
the matching guest figure is that driver's own step at one job,
14 m 35 s (875 s),
which gives 1.25,
and that figure is another round's and is not in this evidence folder.
And the ratio's denominator is one run on a route no local guest may repeat,
so the next inside reading must be on a rented size and then compares a rented machine with this host.
It charged this host 2.86 and 3.63 GiB at its peak in those two runs,
against this machine's `MemTotal` of 64,668,036 kB (61.7 GiB),
with the container's own `--cpus 2` and the scope's `MemoryMax=12G` on it;
that scope's own cap did not hold the container in the forced act's run,
whose file ends with a scope peak of 88,064,000 bytes against the container's 8.03 GB,
so the `podman` flags did the holding.
It moved 20,234,246 bytes of artifacts into the guest on top of the 14,807,265-byte source tree,
which is 2.37 times what the inside arm pushes on its own
and 13.2 s of pushing over `scp` on the rented machine.
The forced act's build costs more:
1,091 s of compiling against the lock driver's 731 s (a ratio of 1.49),
and 7.48 GiB of this host's memory at the container's peak,
for one 89,659,368-byte binary that carries no wrapper beside it,
because `cargo test --lib --no-run` builds the library's test binary alone.

One caveat belongs to every time in this section:
the inside arm ran on this host's machine or on a rented one of 8000 MiB,
and the outside arm on a rented one,
so a time from one machine is not a time from another.
The container builds are the only times measured the same way on the same host,
and the arms' own `finished in` lines ran under two harnesses:
1.49 s from `cargo nextest` on this host and 0.83 s from the test binary itself on the rented machine,
which is a difference of harness and machine and no claim is made from it.

#### The CachyOS build this revision made

The image is the newest CachyOS image this repository's own resolver picks for this machine,
asked of `package/test-harness/core-matrix`'s `cachyos-image` program,
which answered `docker.io/cachyos/cachyos-v4:latest`
because this host's loader reports `x86-64-v4 (supported, searched)`.

The build ran in one `podman run` inside `systemd-run --user --scope --slice=agent-work.slice`,
and `MemoryMax=16G`,
`CPUQuota=400%`,
`TasksMax=2048`,
`IOWeight=1` and `RuntimeMaxSec=3600`,
as `podman run --rm --interactive --cpus 2 --memory 12g --pids-limit 1024 --blkio-weight 10`,
with the snapshot mounted read-only and its output folder read-write.
The container installed `base-devel`,
`binutils`,
`file`,
`jq`,
`zig` and `cargo-zigbuild` from the image's own packages,
which are zig 0.17.1 and cargo-zigbuild 0.24.1,
installed the recipe's pinned Rust 1.100.0 from the same `rustup-init` archive and the same sha256
(`run-fixture.ts`,
`RUSTUP_INIT_SHA256`),
and built the driver's own target with `cargo zigbuild` at `--release`,
on the `native_binary` test target,
with `--locked --features test-only-switches --jobs 1 --target x86_64-unknown-linux-gnu.2.39`,
at `/opt/git-policy-cli-lock`.

It ran twice:
once alone on this host,
and once issued with `gb-r1`'s create,
which is the round "What this revision measured,
on `b3-8-flex`" states.

Measured (`container-build-lock-cachyos-zigbuild-2026-11-29T00-12Z.log.txt`,
and `container-build-lock-cachyos-zigbuild-in-the-round-2026-11-29T00-44Z.log.txt` for the second):

- the container's whole run:
  834.4 s in the first (issued 2026-11-29T00:12:31.904Z,
  exited 00:26:26.299Z),
  and 836.5 s in the second (issued 01:25:37.542Z,
  exited 01:39:34.034Z),
  so `podman`'s own teardown is part of both and a build's run-to-run spread on unchanged input is 2 s;
- its compiler:
  and 777 s in the first,
  from 00:13:15Z to 00:26:17Z with `cargo`'s own line reading `Finished ... in 12m 57s`,
  and 719 s in the second,
  from 01:26:18Z to 01:38:19Z with `cargo`'s own line reading `Finished ... in 11m 59s`,
  a spread of 58 s on unchanged input,
  which is 7.5 percent;
- its `memory.peak`:
  3,174,404,096 bytes (2.96 GiB) in the first and 3,121,479,680 bytes (2.91 GiB) in the second;
- its two artifacts at the driver's crate path under `target/x86_64-unknown-linux-gnu/release/`:
  the wrapper 32,567,960 bytes,
  sha256 `e376b89a...`,
  `GLIBC_2.39`,
  naming `/opt/git-policy-cli-lock` 101 times and this host's checkout none;
  the test binary 18,377,936 bytes,
  sha256 `4e9b3847...`,
  `GLIBC_2.39`,
  naming the crate path 28 times,
  this host's checkout once (the fixture string),
  and the target triple 10 times;
- packed into 20,530,737 bytes.

Three things follow that the last revision could not say:

- the CachyOS route builds this crate's test targets,
  which the last revision offered as unmeasured,
  and the binaries start in a `b3-8-flex` guest (see "The arm from pushed binaries on `b3-8-flex`");
- it costs 80 to 83 s more of the container's wall time than the Ubuntu build of the same target on the same host
  (834.4 s and 836.5 s against 754 s),
  and 6 to 64 s more of compiling (719 s and 777 s against 713 s),
  and it peaks at 0.12 to 0.17 GiB less than the Ubuntu build's 3.08 GiB;
- the two CachyOS builds made the same bytes:
  each artifact's sha256 is the same in both logs,
  and the second round's guest held exactly that file;
- the target triple reaches the artifacts' paths:
  `cargo zigbuild --target` writes under `target/x86_64-unknown-linux-gnu/release/`,
  so the guest must hold the wrapper there and not at `target/release/`,
  and the paths a binary bakes follow the target directory.
  A driver's own test that names `target/release/<binary>` would need its path changed,
  and the arm the design starts must start the binary from the path the container reported.

#### What this revision measured, on `b3-8-flex`

Three things,
each timed by its own log:
the container build in the CachyOS image,
the arm from its binaries on a rented `b3-8-flex` machine,
and one round in which that build is issued when the machine's create is.
The build is stated under "The CachyOS build this revision made".
The other two are here,
and they are the same machine and the same build.

The round with the build issued at the create.

The machine is `gb-r1`,
a `b3-8-flex` created by `mvm`'s own create rather than by the recipe's,
because the recipe bounds every host command at 120 s
(`HOST_COMMAND_TIMEOUT_MS` in `run-fixture.ts`)
and this revision's first attempt at this size had `mvm create` killed by that bound while its instance was still BUILD.
That attempt's lines are kept beside this one (`gb-r1-create-killed-by-the-recipe-bound.txt`),
and it is the whole reason this round creates the machine itself.
Its steps,
from this host's clock (`gb-r1-overlapped-steps.txt`):

- the listing before the create:
  3.4 s,
  which showed no machine of another round's alive;
- the snapshot and its tarball:
  2.7 s;
- the container build issued at 2026-11-29T01:25:37.542Z,
  immediately before the create;
- create:
  64.0 s (2026-11-29T01:25:37.542Z to 2026-11-29T01:26:41.558Z),
  of which the instance read `running` at 2026-11-29T01:26:28.310Z;
- the listing after the create:
  4.7 s;
- the machine's own facts,
read from the machine:
  7.5 s,
  and it answered `Ubuntu 24.04.4 LTS`,
  kernel `6.8.0-136-generic`,
  2 vCPUs,
  `MemTotal` 7937928 kB and processor `AMD EPYC-Milan Processor`;
- prepare:
  748.6 s;
- the shared folder:
  3.9 s;
- the source push:
  7.0 s;
- the wait for the build:
  0.1 s,
  the container build having ended at 2026-11-29T01:38:21.000Z;
- the artifacts push:
  5.6 s;
- the unpack and the place:
  5.3 s;
- the pool:
  7.4 s;
- the arm:
  5.9 s;
- the pull of the arm's log:
  3.8 s;
- destroy:
  27.4 s;
- the listing after the destroy,
which named no machine of this round's.

So the overlap the design relies on has been run:
the container build's own last line came at 2026-11-29T01:38:21.000Z,
763.5 s after its issue,
its image's packages and its toolchain having taken 40.5 s of that before `cargo` started,
and its own compile and packing 723.0 s,
and `podman` had not exited until 836.5 s after the issue;
the create,
the preparation and the source push took 823.5 s,
and the round waited 0.1 s at its artifacts push.
That wait is the only part of the container build this route charges to the rented machine,
and it is the number that has to be below the build's whole time for the route to deliver anything.
The billed window,
from the `running` line to the listing letting the machine go at 2026-11-29T01:40:25.085Z,
is 836.8 s,
or 13.9 minutes,
CA$0.0228,
and it holds this round's own 7.5 s facts step,
which the design does not have,
so the design's window on this machine would be about that much shorter.

The arm from pushed binaries on `b3-8-flex`.

The design's start,
run by the same round from the CachyOS build's artifacts (`gb-r1-arm-direct.log.txt`):

- the guest held a file at the path the container's `cargo` reported,
  with the sha256 4e9b3847e64944f9bf7ef255791f7230e4e5bcb6446426576b03ffb4ec8a1ae7,
  and the container's own log names that same digest for the artifact it packed,
  so the two ends of that chain are written down in the same evidence folder;
  the digest is also the one the CachyOS build on this host alone produced,
  so the two builds made the same bytes;
- its target folder held only what the artifacts tarball had unpacked there,
  which is `target/x86_64-unknown-linux-gnu/release/` and the two executables under it;
- the step's own line about `cargo` is a defect of this round's script and nothing rests on it:
  it ran `command --verbose cargo`,
  which `command` refuses ("invalid option"),
  so the `none on PATH` it printed says nothing about whether a compiler was on that `PATH`;
- the arm passed with all fifteen `LOCK` marker lines and no line starting with `SKIP`,
  and the test binary's own summary reads
  `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1396 filtered out; finished in 0.64s`
  (`gb-r1-arm.txt`);
- the machine's own processor is `AMD EPYC-Milan Processor` and its `MemTotal` is 7937928 kB,
  and the artifact's floor is `GLIBC_2.39`,
  which is what that machine's Ubuntu 24.04 has.

So a binary built in the CachyOS image with `cargo-zigbuild` targeting glibc 2.39 starts on the machine guest rounds name,
on that machine's own processor,
and runs the driver's arm to its fifteen markers.

What the saving is,
one way.

From `gb-i2` and `gb-o7`,
the only pair that measured both routes on the same size:

- the inside machine's window,
  from its `running` line at 21:37:17.756Z to the listing letting it go at 22:06:36.959Z,
  is 1,759.2 s;
- the outside machine's,
  from 22:52:10.343Z to 23:05:11.208Z,
  is 780.9 s;
- the difference is 978.3 s;
- the outside round takes three steps the inside round does not,
  and they are 15.5 s in all (the pool 3.8 s,
  the arm 6.3 s and the pull of the arm's log 5.4 s),
  so a like-for-like difference is 993.8 s,
  or 16.6 minutes;
- at CA$0.09799 an hour that is CA$0.0271 a round,
  and the machine holds one of the five slots 16.6 minutes less.

Every owner-facing figure in this revision is that one number.
The last revision gave the saving three ways (16.3,
16.8 and 14.9 minutes).
The 16.8 was the 754 s container build minus the preparation alone,
which is not the wait this design has:
the build is issued with the create,
and the create is part of the overlap,
so the wait is the build's time minus the create and the preparation together.
The 14.9 subtracted the outside route's push and unpack from the saving although that cost is already inside the outside window.
The round this revision ran measures the wait the design actually creates,
and it is 0.1 s.
What the measurement cost,
in machines that ran no arm of their own.

The earlier round's outside arm on `b3-8-flex` took three machines:
`gb-o4` was prepared for about 12.5 minutes before the round's own unpack step failed,
`gb-o5` was refused by the project's 44000 MiB quota with five machines of 8000 MiB alive,
and `gb-o7` ran the arm in the 13.0 minutes the options part prices.
This revision's round took three creates that ran no arm:
one the local backend made before the round named the rented one,
one `d2-2` the rented backend made when the round named no size,
and one `b3-8-flex` whose create the recipe's 120 s bound killed.
Each was destroyed by name as soon as the round knew it was wrong,
and the kept round is the fourth create.
So a measurement of this route is not one machine's time:
the outside route on `b3-8-flex` has cost about 25.5 machine-minutes so far for one arm's 13.0,
before the creates that ran nothing are counted.

#### What the design would be

Nine parts,
in the order a round meets them,
each with how it works,
what it stores or changes for good,
and what it gives up.

##### When the container build runs

A driver's `all` step issues the container build first,
then the create,
then the prepare,
then the push.
The build runs on this host while the machine is made and prepared on the rented one,
so the two overlap,
and the machine's billed minutes carry the build only where the build outlasts the create and the preparation.
This revision measured that overlap once,
on `b3-8-flex` (see "What this revision measured,
on `b3-8-flex`").
What it stores for good:
nothing.
What it gives up:
a round that issues the build after the create,
which on this size adds the build's whole time to the machine's bill for no gain;
and this host's two CPUs and its cgroup memory while the build runs.

##### Where the container build lives

One helper in `package/git-policy/cli/bin/`,
`mvm-guest-test-binaries.ts`,
that takes from a driver its crate path,
its cargo words,
the paths of the executables it expects,
and the run's log folder;
it starts the container in the run's own scope,
waits for it,
packs the executables cargo reported
(`--message-format json`,
whose `executable` fields are the only reliable answer,
since this crate's test binary is written under `target/<profile>/build/<package>/<hash>/out/`
and not under `target/<profile>/deps/`),
and answers with one tarball at their paths relative to the crate root.
It lives where the drivers' shared guest steps already live,
and takes the shape `copyWrapperSnapshot` has:
one list,
called by every driver,
so a new path crate or a new target reaches every caller.
What it stores for good:
a helper and one call site per driver's build step,
and one artifacts tarball per build in the run's log folder.
What it gives up:
the drivers' in-guest `cargo build` steps.
It does not give up the guest's toolchain,
which the recipe's preparation installs whatever the route
(`run-fixture.ts`,
the toolchain step);
removing that is a change to the ZFS binding's package,
and no round here measured what the preparation would cost without it.

##### How many builds, and with what job count

Every one of the eighteen drivers under `package/git-policy/cli/e2e/` builds a crate in its guest today,
at a path of its own and with flags of its own:

- fourteen pass `--features test-only-switches`
  (the cancel-and-settle,
  deferred-origin,
  doctor,
  lost-event,
  managed-lock,
  mount-git-worktree,
  propagation,
  removal-force,
  removal-lineage,
  settling,
  shutdown-unmount,
  slot-state,
  start-probe and step-19 drivers),
  and four pass none
  (the forced act,
  sanoid,
  step 21 and step 22);
- seventeen build with `--release` and one without
  (sanoid builds `--locked --tests` in the debug profile only,
  and the doctor route builds a debug library test beside its release target);
- thirteen cap cargo's job count at one job,
  by `--jobs 1`,
  `-j 1` or `CARGO_BUILD_JOBS=1`,
  the slot-state driver caps it at two,
  and four leave cargo's own count to cargo
  (the doctor route,
  the propagation driver,
  the sanoid driver and the start probe).

So the count of drivers is eighteen and not eleven,
and each figure that scales with it was recounted:
eighteen in-guest build steps rather than eleven,
eighteen written copies rather than eleven,
and sixteen drivers that would ask the helper for a build rather than nine.
The distinct build words are these:

- `build --release --test native_binary --locked --features test-only-switches --jobs 1`
  (the managed-lock driver,
  and the slot-state driver with `-j 2`);
- `build --release --tests --locked --features test-only-switches` with and without `--jobs 1`
  (cancel-and-settle,
  mount-git-worktree,
  propagation,
  removal-lineage,
  settling,
  shutdown-unmount);
- `build --release --tests --locked` (step 21 and step 22);
- `build --locked --tests` (sanoid,
in the debug profile);
- `test --release --lib --no-run --locked --features test-only-switches -j 1`
  (deferred-origin,
  step 19);
- `test --release --lib --no-run --locked -j 1` (the forced act);
- `build --release --locked --features test-only-switches --bins` and
  `test --locked --features test-only-switches --lib --no-run`
  (doctor,
  start-probe,
  step 19);
- and the two `--target-dir` builds the start probe makes with
  `--features test-only-switches,start-probe-raised-deadline`.

The owner's words say "once per commit";
this design makes one build for each driver,
which departs from them,
and the reason it gave was that no two drivers share a build because their feature sets and profiles differ.
That is not quite right at this tree:
fourteen of the eighteen share the feature flag,
the lock and slot-state drivers differ only in `-j`,
and what really differs is each driver's crate path,
which its binaries bake (27 and 97 occurrences for the lock driver's pair,
and 111 for the forced act's binary),
and which is a constant in each driver.
The shape closest to the owner's words is therefore available and is not offered by the design:
one build at one shared crate path,
with a superset of the features and both profiles,
whose binaries every driver's arm starts.
What it costs:
the path each driver would have to move to,
a build of `--release --tests --bins` plus a debug `--tests` build instead of each driver's narrowed target,
and a push of every binary rather than of one or two.
Nobody has measured that build.
The closest measurement is the 2026-11-26 in-guest `--release --tests --locked` build
that used 7.29 GiB of a guest's own memory,
and the container build of 2026-11-26 that took 289 s in 9.0 GiB of this host's memory,
whose log holds no command and no job count,
so neither "at cargo's own job count" nor the 289 s is shown by it.
A shared build also gives up each driver's narrowed target:
the lock driver's narrowed build is the one that fits `b3-8-flex` as a guest build,
and a shared `--tests` build is the wider one that needed 7.29 GiB.
The job count stays a free parameter the inside route does not have.
The container copies the driver's `--jobs 1`,
whose reason is an 8 GiB guest's memory and does not hold here:
a container build of 2026-11-26 compiled a different target set at cargo's own job count,
for 9.0 GiB of this host's memory,
which is the trade a round would make,
and nothing here measured one of these targets at more than one job.

##### Which image

Three shapes can deliver binaries that start in the guest,
and each is a departure from a recorded rule or is measured:

- `docker.io/library/ubuntu:24.04`,
  by digest,
  with the recipe's pinned Rust 1.100.0 installed inside every build:
  measured five times (four builds),
  its glibc is 2.39 and every artifact's floor is exactly `GLIBC_2.39`,
  which is the guest's own,
  so no margin exists on this crate by either route and the helper's floor check is the guard against a future one.
  It departs from `AGENTS.md` rule `BXD`,
  which sends every container to the newest CachyOS image the host runs,
  and no recorded exception covers a binary a guest runs;
  and "by digest" departs from a second recorded rule,
  "Base images carry no version tag and no digest" (`doc/decision/container-base-distro.md`,
  "Owner directives"),
  whose own near precedent is the `24.04` tag the release images keep,
  because "the tag is what fixes the glibc floor" (the same record,
  "Shipped release binaries keep their glibc floor").
- `docker.io/library/ubuntu:24.04` on its `24.04` tag,
  with the same toolchain and the same measurement:
  the same binaries and the same floors,
  and it departs from `BXD` and from the no-version-tag rule by a tag rather than a digest,
  which is the departure the release images already make for the same reason.
- the newest CachyOS image the resolver picks
  (`docker.io/cachyos/cachyos-v4:latest` on this host),
  with `cargo-zigbuild` targeting glibc 2.39
  (the record's answer to "build in a container,
  run elsewhere",
  "Binaries a development image builds for the host"),
  measured once by this revision:
  it needs no exception,
  its base is a `latest` tag like every other base image in the repository,
  it builds the target in 834.4 s at 2.96 GiB,
  and every artifact's floor is `GLIBC_2.39`;
  it gives up 80 s more wall time than the Ubuntu build,
  adds the target triple to the artifacts' paths,
  and keeps `zig` and `cargo-zigbuild` in the image's packages.
- CachyOS's own glibc (2.44 in this image) with no cross-linker is not an option:
  its binaries would need symbols the guest's 2.39 has not,
  which is the reverse of the section's first claim about Fedora,
  and the helper's floor check would refuse them.
  Fedora 43 was struck out for the same reason and stays struck out.

##### How the path is kept the same

The container extracts the drivers' snapshot at the driver's own crate path
and builds there,
so `env!("CARGO_MANIFEST_DIR")` and `env!("CARGO_BIN_EXE_monochromatic-git-policy-cli")` hold the path the guest uses,
and the guest's own push puts its source tree at that same path.
Measured:
the lock driver's Ubuntu binaries carry `/opt/git-policy-cli-lock` 27 and 97 times,
the forced act's carry `/opt/forced-act` 111 times and the lock driver's path not at all,
the CachyOS pair carries the crate path 28 and 101 times,
and neither lock artifact carries this host's checkout.
The crate's compile-time path sites are 46 in 38 files at this tree,
11 of them `CARGO_BIN_EXE_monochromatic-git-policy-cli`,
where the section said 42 on a file read on 2026-11-26.
Those sites need no change while the path is the same,
which is the design's premise;
they would need to become reads at run time only for a guest that mounts the tree elsewhere.
What it stores for good:
nothing;
no source change.
What it gives up:
a guest that mounts the tree elsewhere,
which would need the nextest archive route and those 46 sites changed to reads at run time.

##### How an arm starts

The driver's arm today is one `cargo nextest run` with the driver's own filterset,
which needs a `target` folder in the guest and would compile the target again without one.
Three shapes start an arm from binaries built outside,
and the owner has not chosen among them:

- the pushed test binary started directly,
  with the driver's own four variables and the driver's own test name as libtest's filter:
  measured three times,
  on `d2-4` (`gb-o1`),
  on `b3-8-flex` (`gb-o7`),
  and on `b3-8-flex` again by this revision's round (`gb-r1`);
- `cargo nextest run --archive-file` with no remap,
  because the paths are the same in the container and the guest:
  nextest's own run words stay (its filterset,
  `--no-capture`,
  `--status-level` and `--run-ignored`),
  the driver's cargo options cannot stay because an archive refuses them,
  and the guest needs no `target` folder,
  since the archive carries the test binaries and nextest's metadata;
  nextest's own help for the installed release is the source of the shape
  (`cargo nextest run --help`):
  `--archive-file <PATH>` "Path to nextest archive",
  `--extract-to <DIR>` "Destination directory to extract archive to [default:
  temporary directory]",
  `--workspace-remap <PATH>` "Remapping for the workspace root",
  and `--target-dir-remap <PATH>` "Remapping for the target directory";
  with the same absolute path in both places no remap is needed and the extract directory does not matter,
  because the binaries' compiled-in paths already name the guest's own crate path,
  which the source push keeps there;
  what it loses is every driver's cargo words,
  which `cargo nextest run --archive-file` refuses
  (`--release`,
  `--locked`,
  `--features`,
  `--lib`,
  `--test` and the rest are named in its own error),
  that the archive must be built by the same toolchain,
  and that the guest must hold the source tree for every test that reads a file;
  what it costs is one more thing to keep:
  the archive and the guest's nextest must agree on the format.
  Nothing here ran it.
- the whole `target` folder pushed and the driver's words unchanged:
  the largest push of the three,
  and nothing here shows cargo judges such a folder fresh in a guest.

What the design gave up by taking the first is real and belongs to the owner's choice:
nextest's filterset language,
since libtest takes one substring of the test name;
nextest's one process per test,
so a test that hangs or leaves global state behind takes the run with it;
nextest's status levels and its slow-timeout.
It does not give up the driver's checks:
the `SKIP` line the lock driver's check reads is one the test prints itself
(`package/git-policy/cli/src/native/binary/binary_zfs_managed_lock_guest_tests.rs`,
the `guest()` helper's `println!("SKIP ...")`),
and the driver reads `grep '^SKIP'` on the arm log
(`package/git-policy/cli/e2e/managed-git-lock-guest.ts`,
the arm script's check and `holdsLineStartingWith` on the pulled log);
nextest's own `SKIP [` lines are indented,
so `gb-i1-inside-lock-arm.log.txt` holds 35 of them and no line starting with `SKIP`,
and the check passed.
The direct start's own log reads `no line starting with SKIP` for the same reason.

The design's "every driver's arm step changes" is true of one shape,
not of all,
and the list in this part is the one the last revision said the section did not have.
At this tree,
one line for each of the eighteen drivers,
with what its in-guest build is and what its arm starts:

- the cancel-and-settle driver:
  builds `--release --tests` with `--jobs 1`,
  and its arm is `cargo nextest run` on the `native_binary` target;
- the deferred-origin driver:
  builds `cargo test --release --lib --no-run`,
  and its arm is `cargo nextest run --lib` with `--run-ignored all`;
- the doctor route:
  builds the bins,
  the test binary and a debug library test,
  and its arms are one `cargo nextest run` on the test binary and two `cargo test --lib` runs in the debug profile;
- the forced act:
  builds `cargo test --release --lib --no-run`,
  and its arm is `cargo nextest run --lib --run-ignored all`;
- the lost-event driver:
  builds `--release --tests`,
  and its arm is `cargo nextest run` on the test binary;
- the managed-lock driver:
  builds `--release --test native_binary` with `--jobs 1`,
  and its arm is `cargo nextest run` on that target;
- the mount-git-worktree driver:
  builds `--release --tests`,
  and its arm is `cargo nextest run` on the test binary;
- the propagation driver:
  builds `--release --tests`,
  and its arm is `cargo nextest run --lib` with `--run-ignored all`;
- the removal-force driver:
  builds `--release --test native_binary` with `--jobs 1`,
  and its arms are `cargo nextest run` on that target;
- the removal-lineage driver:
  builds `--release --tests` with `--jobs 1`,
  and its arms are one `cargo nextest run --lib` and one on the test binary,
  both with `--run-ignored all`;
- the sanoid driver:
  builds debug `--locked --tests`,
  and its arm is `cargo nextest run` on the debug test binary;
- the settling driver:
  builds `--release --tests` with `--jobs 1`,
  and its arm is `cargo nextest run --lib` with `--run-ignored all`;
- the shutdown-unmount driver:
  builds `--release --tests` with `--jobs 1`,
  and its arm is `cargo nextest run` on the test binary;
- the slot-state driver:
  builds `--release --test native_binary`,
  and its arm is `cargo nextest run` on that target;
- the start probe:
  builds the bins,
  one of them at a separate target dir with a raise-deadline feature,
  and its arms run the wrapper's own commands and start no test binary;
- the step-19 driver:
  builds `--release --locked --bins` and `--release --lib --no-run`,
  and its arms run one library test each time,
  and one of its steps rebuilds over new sources mid-run;
- the step-21 driver:
  builds `--release --tests` with no feature flag,
  and its arm is `cargo nextest run` on the test binary;
- the step-22 driver:
  builds `--release --tests` with no feature flag,
  and its arm is `cargo nextest run` on the test binary.

Two arms cannot take a binary built before the round as they stand:
the step-19 driver's rebuild step compiles sources the arm itself changed,
and the start probe's arms run the wrapper's commands with no test binary at all.
Five arms run ignored tests
(the deferred-origin,
forced-act,
propagation,
removal-lineage and settling drivers),
so a check that no test line reads `ignored` would fight them and libtest's `--include-ignored` is the word their started binaries take.
The yes this section asks for is worded "for every arm whose subject is not the build";
with that list the yes means every arm but the step-19 rebuild and the start probe's arms,
and the owner can take the whole list or take the direct start only where it has run.

##### What a round's build step becomes

The step that ran `cargo build` inside the guest becomes two host steps and one guest step:
the helper's container build,
a push of the source tarball and the artifacts tarball,
and a guest script that extracts both at the crate path.
Measured:
the push of a 14.8 MB source tree took 0.11 s on libvirt,
and the 2026-11-26 cell's push step took 2.17 s by the same clock
(`step-timings-2026-11-26T03-56Z.txt`,
whose line names the step and not the bytes it moved);
on the rented machine 35,041,511 bytes took 13.2 s and unpacked in 6.7 s,
so the push stays small beside the build it replaces.
What it stores for good:
one artifacts tarball per build,
in the run's log folder,
which a second arm of the same run reuses instead of building again,
and how long those tarballs stay is undecided (see "What a yes leaves undecided").
What it gives up:
nothing on either backend,
because the shared folder the arm scripts name is made where no share is mounted
(`package/git-policy/cli/bin/mvm-guest-shared-folder.ts`),
and `mvm push` there writes that path over `scp`.

##### What `mvm` must offer for a smaller guest

Nothing further.
`main` has the two floors and the record of them
(`mvm create --memory <GiB> --vcpus <n>`,
`package/mvm/cli/src/backend/size-request.ts`,
`package/mvm/cli/src/vm-sizes.ts`),
and a round names a size in one of two ways that are never combined:
by those floors,
from which the OVHcloud backend takes the cheapest size that fits,
or outright with `--server-type` or `MVM_OVH_FLAVOR`
(`package/mvm/cli/README.md`,
"Choosing a machine's size";
`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
"What is built today").
Guest rounds name `b3-8-flex` from 2026-11-28
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"Every OVHcloud machine is a flexible instance,
2026-11-28"),
which states 8 as 8000 MiB and gives the guest 7,937,936 kB (7,751.9 MiB) of `MemTotal`;
that record also says what it gives up,
two of the size's four cores and half the disk.
What those flags store for good:
one field in the guest's `meta.json` and each driver's choice of size.
What they give up:
the single default every driver relied on,
and the guarantee that a guest is big enough for whatever a driver builds in it,
since nothing checks a guest's size against its work.
A guest whose arm needs no build therefore needs no size of its own from this document:
it runs on the size rounds name.

##### Where the binaries are aimed

The container passes no `RUSTFLAGS` and no `target-cpu`,
so the binaries are generic x86-64,
and no committed log carries an environment either way,
so that is a statement about the helper's own command and not a reading.
This revision read the CPU of the machine it ran on,
from the machine itself:
`gb-r1` answered `AMD EPYC-Milan Processor` with `MemTotal` 7,937,928 kB
(`gb-r1-machine-facts.log.txt`),
and `gb-o7`'s own release file records that machine's answers.
The last revision's names of `d2-4`'s and `b3-8`'s processors had no file behind them
and are replaced by what the machines answered.
CPU level is moot on the backend guest work runs on today,
which the section "The glibc floor of the binaries,
and the guest's own" states only for libvirt and for Hetzner.

#### What each option costs on `b3-8-flex`, the size rounds name now

The whole hour is CA$0.09799,
the plain `b3-8`'s plan code and its whole-hour price
(`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
"The prices,
whole";
`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"Every OVHcloud machine is a flexible instance,
2026-11-28").
OVHcloud bills a machine from the line that reads `running`,
at about the hour OVHcloud publishes for that plan code until the delete,
so the price of a round is that window,
and each figure in this part is one run of the lock driver's route unless it says otherwise.
The criterion is what each option delivers for a guest round on OVHcloud,
against what it costs on this machine,
not how much code it takes to build.

- Build the binaries outside for every arm.
  Delivers,
  measured on `b3-8-flex`:
  the machine was billed from `running` at 22:52:10.343Z to the listing letting it go at 23:05:11.208Z,
  780.9 s,
  or 13.0 minutes,
  CA$0.0213,
  of which the artifact push is 7.4 s,
  the unpack 5.6 s,
  the pool 3.8 s,
  the arm 6.3 s by this host's clock and 0.53 s by the test binary's own summary,
  and the pull of the arm's log 5.4 s
  (`gb-o7-outside-lock-steps.txt`);
  and the round's own wall clock is 13.0 minutes against the inside route's 29.3;
  the round this revision ran billed 13.9 minutes,
  and its window holds a 7.5 s facts step of this round's own that the design does not have.
  The five-machine bound:
  one machine,
  and it holds one of the five slots for 16.6 minutes less than the inside route holds one,
  which is the like-for-like difference stated under "What this revision measured,
  on `b3-8-flex`".
  The 44000 MiB:
  8000 MiB,
  unchanged,
  because both routes run on the size a round names.
  Costs on this machine:
  two CPUs and 2.91 to 3.08 GiB of cgroup memory at the container's peak for the lock driver,
  over 754 to 836.5 s of wall time,
  and for the heaviest driver measured,
  the forced act,
  1,128 s and 7.48 GiB.
  Gives up:
  every driver's arm step as it stands
  (nextest's filterset language,
  its one process per test,
  its status levels and its `SKIP [` line),
  and a container build per driver per commit on this machine.
- Keep building inside the guest.
  Delivers,
  measured:
  the machine was billed from 21:37:17.756Z to 22:06:36.959Z,
  1,759.2 s,
  or 29.3 minutes,
  CA$0.0479,
  of which the build is 950 s
  (`gb-i2-inside-lock-create-and-destroy.txt`,
  `gb-i2-inside-lock-steps.txt`).
  The five-machine bound:
  one machine,
  and it holds a slot 16.6 minutes longer than the outside route holds one.
  The 44000 MiB:
  8000 MiB,
  unchanged by either option.
  Costs on this machine:
  nothing,
  since the compiler runs in the guest,
  for the lock driver.
  For the forced act the named size's fit is unshown,
  and the record's answer for a round whose arm does not fit is `b3-16`,
  at about twice the hour.
  Gives up:
  the 16.6 minutes and the slot,
  on every round whose build fits the size.
- Build outside only for the drivers whose build outlasts the create and the preparation.
  Delivers:
  the outside row's saving on those drivers,
  which is the forced act at this tree (1,128 s of container build against the 823.5 s of create,
  preparation and source push this revision measured),
  and the inside row's on every other,
  which is the lock driver,
  whose container build is 836.5 s against the same 823.5 s and whose measured wait was 0.1 s (see "What this revision measured,
  on `b3-8-flex`").
  The five-machine bound:
  the saving on the heavy rounds,
  none on the rest.
  Costs:
  both build paths kept working beside each other,
  and the lock driver's round pays its 16.6 minutes to save a build this machine would have absorbed.
  Gives up:
  the saving on every light round,
  and it needs one rule this section does not have the code for:
  which drivers' builds outlast a create and a preparation,
  which today only a measurement per driver would say.

Ranking:
build outside always > build outside only where the build outlasts the create and preparation > keep building inside,
because outside delivers the 16.6 minutes and the freed slot on every round,
the gated option delivers them only on the drivers whose build is longer than the machine's own create and preparation,
and keeping inside delivers neither and pays the 16.6 minutes on every round it can serve.

What each does to the bounds and to this machine:
the five-machine bound counts machines,
and neither route changes how many a round holds,
only how long each is alive,
so the outside route frees a slot 16.6 minutes sooner on one footing;
the 44000 MiB is the size a round names,
which neither route changes;
and this machine's memory pays 2.96 to 3.08 GiB of container cgroup peak
and two CPUs for 754 to 834 s on the lock driver's route,
against a `MemTotal` of 64,668,036 kB (61.7 GiB) and the other rounds' work on it,
which `doc/handover/agents-at-once-on-this-machine.md` bounds by the count of agents
and not by a build's memory.
The number of builds that can run at once on this machine is not bounded by this design,
and nothing measured what two of them do to each other.

#### What a smaller flexible size would be worth

The owner's text asked for "a 4 GiB guest" and said it gives "possibly eight small guests under the cap".
The size the record named since is 8000 MiB,
and the record's own words about a size are about growing,
not shrinking:
"A round whose arm does not fit says so and takes the next flexible size up."
Every `b2`,
`b3`,
`c2`,
`c3`,
`r2` and `r3` size has a flexible twin;
no `d2`,
`i1`,
`t1` or `t2` size has one
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"Every OVHcloud machine is a flexible instance,
2026-11-28").
So a smaller flexible size exists in the offered families,
and what this section holds about it is:

- the arm from pushed binaries ran on `d2-4` with a 1.47 GiB peak and 1.85 GiB to spare,
  and on `b3-8-flex` (see "The arm from pushed binaries on `b3-8-flex`");
- `d2-4`'s whole hour is CA$0.03732 against `b3-8-flex`'s CA$0.09799,
  and `d2` has no flexible twin,
  so a round on it is not a flexible instance;
- `c3-4` has a twin and its hour is CA$0.08919 in the sizes proposal's price list,
  which is 0.91 of `b3-8-flex`'s hour,
  so the money a smaller size saves is small
  (`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
  "The prices,
  whole");
- the slot arithmetic is what a smaller size changes:
  a machine of 4000 MiB leaves room for eleven of them inside the 44000 MiB quota where five of 8000 MiB fit,
  and that is the only one of the owner's two given aims ("possibly eight small guests under the cap") that a smaller size still serves;
- a smaller machine's create and preparation are not cheaper in wall time:
  `d2-4`'s preparation was 1,304.8 s against `b3-8-flex`'s 671 to 713 s,
  on one core instead of two,
  so a round's own clock is longer even where its hour costs less.

What a smaller flexible size would be worth is therefore a third or fourth slot at a small money saving and a longer round,
and it is off the table unless the size answer is reopened,
which this section does not ask for.

#### What these rounds did not measure

- A driver run of the outside route through the drivers' own code.
  Every arm ran from the rounds' own scripts,
  which call the drivers' helpers and the drivers' own words;
  no driver's `all` step has run the route end to end.
  The `create` is the step a driver cannot run on this backend as it stands,
  because the recipe bounds it at 120 s.
- The run-to-run spread of either arm:
  the CachyOS build has two runs and its compiler's spread is 58 s on unchanged input,
  and no arm has two runs on the same machine.
- The alternation the first round was asked for:
  there was no second arm to alternate with.
- A repeat of the forced act's container build:
  its one run is the only reading of that cost,
  and the podman flags are what held its container,
  not the scope's own memory cap.
- A second driver's arm through the outside route,
  to any point:
  the forced act's container build ran,
  its arm did not.
- The forced act's wrapper:
  `cargo test --lib --no-run` builds no binary,
  so that driver would need a second cargo word if its arm starts the wrapper.
- The fifteen drivers whose builds nobody has run in a container:
  the lock driver's target and the forced act's library test are the two that have run.
- The nextest archive route:
  its shape is documented under "How an arm starts" and it did not run.
- The whole `target` folder pushed with the drivers' words unchanged:
  described and not run.
- The container's job count at more than one job for any of these targets.
- Any size but `b3-8-flex` and `d2-4` for either route's price:
  each was one run.
- A shared build at one crate path for every driver:
  priced from the 2026-11-26 in-guest build and not built.
- Two container builds on this host at once.
- What an arm costs in wall time by harness:
  the 2026-11-26 cells' 1.13 s and 0.39 s are of an older revision of the crate,
  whose suites then held 1,355 and 1,357 tests,
  against the 1,397 this revision's arm log filtered from,
  and the three outside arms' 0.83 s,
  0.53 s and 0.64 s came from the test binary itself,
  so none is comparable with another.

#### The questions for the owner

Five questions.
Each names every option with how it works,
what a yes would store or change for good,
what it gives up,
a ranking with a reason for every adjacent pair,
and what a yes would leave undecided.
Question one is asked first;
the other four are asked only if question one is not "keep building inside".

Question one:
does the build of the crate's test binaries leave the guest?

The trade turned round when the owner moved guest rounds to OVHcloud.
The owner reopened this question for "possibly eight small guests under the cap",
which is room on this machine,
and then chose guests that take none of this machine's memory,
so building outside no longer buys room here:
it spends this machine's memory and two of its CPUs while a container build runs,
and keeping the build in the guest spends none of it.
What the question buys and spends now is rented minutes against this machine's memory,
and the figures are the lock driver's route on `b3-8-flex` (13.0 minutes,
CA$0.0213 outside,
against 29.3 minutes,
CA$0.0479 inside)
and the forced act's container build for the heaviest case (1,128 s at 7.48 GiB of this machine's memory).

- Build outside for every arm.
  How:
  one helper starts the container build on this host when a driver's `all` step issues its create,
  packs the executables cargo reported,
  and the round pushes them and starts the arm from them;
  the container's image and toolchain are question five's,
  the number of builds is question three's,
  where the code lives is question four's,
  and how the arm starts is question two's.
  Stores for good:
  the helper and one call site per driver's build step,
  one artifacts tarball per build in the run's log folder,
  and every driver's arm step as question two leaves it.
  Gives up:
  each driver's in-guest `cargo build` step,
  the arm's nextest semantics as question two sets them,
  and a compile per driver per commit on this machine.
- Keep building inside the guest.
  How:
  nothing changes;
  the guest compiles the narrowed target at one job behind its 6 GiB swap file.
  Stores for good:
  nothing,
  and no figure.
  Gives up:
  16.6 minutes of rent and a slot held that much longer on every round whose build fits the size,
  and for the forced act the named size's fit is unshown,
  which puts the record's next size up,
  and about twice the hour,
  in play for it.
- Build outside only for the drivers whose build outlasts the create and the preparation.
  How:
  both build paths stay,
  the in-guest build steps and the helper,
  and a driver whose container build is longer than its machine's create and preparation uses the helper while every other driver builds inside.
  Stores for good:
  both paths,
  and one measurement per driver to know which side it falls on.
  Gives up:
  the saving on every round whose build is shorter than the 823.5 s of create,
  preparation and source push,
  which is the lock driver's route,
  and the rule that decides which driver is which,
  which nothing has measured.

Ranking:
build outside for every arm > build outside only where the build outlasts the create and preparation > keep building inside,
because outside delivers the 16.6 minutes and the freed slot on every round,
the gated option delivers them only where a driver's build is longer than its machine's own create and preparation,
and keeping inside delivers neither and pays the 16.6 minutes on every round it can serve.

What a yes to the first option leaves undecided,
and this is the whole list:

- how an arm starts (question two),
  which is not settled by anything recorded,
  and which two of the eighteen drivers cannot take as they stand
  (the step-19 rebuild and the start probe's arms);
- how many builds a commit pays for (question three);
- where the build code lives (question four);
- which image builds (question five),
  and with it the exceptions to `BXD` and to the base-image pinning rule that the chosen image needs;
- the container's job count,
  which every measured build copied at one job and nothing measured at more;
- whether the preparation's compilers stay,
  since the ZFS recipe's prepare builds OpenZFS and `cargo install cargo-nextest` in the guest whatever the route,
  and the owner's text said the guest "runs no compiler";
- how long a run folder keeps its per-commit artifacts tarballs;
- whether the recommendation survives the crate split (see "How the crate split moves these figures");
- the size a round names,
  which the record settled at `b3-8-flex` and this question does not reopen.

Question two:
how does an arm start from the binaries the container built?

Nothing recorded settles this.
The owner's reopening text says nothing of an arm's start and adds "no driver changes before that".
The section used to call it settled,
and a yes to question one took the direct start and what it gives up without the owner having chosen them.

- Start the pushed test binary directly.
  How:
  the driver's arm step runs the test binary the container reported,
  at its own path,
  with the driver's four variables,
  the driver's test name as libtest's one substring filter,
  and the driver's own marker checks afterwards;
  an arm that runs ignored tests passes libtest's `--include-ignored`.
  Stores for good:
  one arm step per driver,
  its start changed from `cargo nextest run` to the pushed binary,
  and the driver's checks kept
  (exit status,
  the fifteen `LOCK` markers,
  and the `^SKIP` check the test's own line survives).
  Gives up:
  nextest's filterset language,
  nextest's one process per test,
  so a test that hangs or leaves global state takes the run with it,
  and nextest's status levels and slow-timeout.
- `cargo nextest run --archive-file`,
with no remap,
  because the paths are the same in the container and the guest.
  How:
  the container builds a nextest archive beside the binaries,
  the round pushes it,
  and nextest extracts the archive and runs the binaries from it,
  so the guest needs no `target` folder;
  each driver's nextest words stay (its filterset,
  `--no-capture`,
  `--status-level` and `--run-ignored`),
  and its cargo words cannot,
  because an archive refuses them;
  the archive's metadata names the crate path the guest also holds.
  Stores for good:
  one archive per build,
  and no driver's arm words changed.
  Gives up:
  nothing measured,
  and it needs the guest's nextest and the archive's format to agree;
  it has never run,
  and its one known constraint is that a test which reads a file needs the source tree at the same path,
  which the round's source push keeps there.
- Push the whole `target` folder and leave the drivers' words unchanged.
  How:
  the container's `target` folder travels as one tarball and the guest unpacks it where cargo would have written it.
  Stores for good:
  a push of the whole folder per build.
  Gives up:
  nothing the archive route does not also give up,
  and it is the largest push of the three;
  nothing shows cargo judges such a folder fresh in a guest.

Ranking:
the direct start > the nextest archive > the whole `target` folder,
because the direct start is the only shape that has run
(three arms:
`gb-o1`,
`gb-o7` and `gb-r1`),
the archive would keep every driver's nextest words and has never run,
and the whole folder delivers nothing the archive does not and pushes the most.

What a yes leaves undecided:
which arms take the chosen shape,
what each filterset arm's single substring becomes,
what the five `--run-ignored all` arms pass,
whether the archive route is tried later beside the chosen one,
and what happens to a test that hangs once nextest's one-process-per-test boundary is gone.

Question three:
one build for each driver,
or one build for every driver?

The owner's words say "once per commit".
The design makes one build for each driver,
which departs from them,
and this question is whether to keep that or to go back to the owner's shape.

- One build for each driver,
per commit.
  How:
  each driver's build step asks the helper for its own crate path,
  its own cargo words and its own target,
  and every driver's binaries come from a build of that driver's own words.
  Stores for good:
  eighteen call sites and eighteen artifacts tarballs a commit,
  and each driver's own path and flags.
  Gives up:
  the owner's "once per commit",
  since a commit pays eighteen builds on this machine.
- One shared build at one crate path,
per commit,
whose binaries every driver's arm starts.
  How:
  one crate path for every driver,
  one build with a superset of the features and both profiles
  (`--release --tests --bins --features test-only-switches` and a debug `--tests`),
  and each driver's arm starts the binary it needs from that one build.
  Stores for good:
  one path every driver moves to,
  one artifact set per commit,
  and every driver's arm reading a path it does not choose.
  Gives up:
  each driver's narrowed target,
  which is what makes the lock driver's build fit a small guest today,
  and it needs a container build of that shape to exist before it can be ranked on anything.
- One build for each driver now,
and the shared build once a container build of that shape is measured.
  How:
  the per-driver shape ships first,
  and the shared shape follows only when one container build of `--release --tests --bins` plus the debug `--tests` build
  has been timed on this host and its peak read.
  Stores for good:
  the per-driver call sites now,
  and one measurement before a second change.
  Gives up:
  the owner's "once per commit" until that measurement exists,
  and it puts a second change to the same steps later.

Ranking:
one build for each driver now,
then the shared build once measured > one build for each driver for good > the shared build now,
because the sequence reaches the owner's shape without ranking on a build nobody has run,
keeping each driver's own build delivers the same binaries for eighteen compiles a commit,
and the shared build now ranks on a build whose size and peak are unmeasured and whose wider target set is the one measured at 7.29 GiB in a guest.

What a yes leaves undecided:
the container's job count,
which features the superset holds and whether the start probe's raise-deadline feature belongs in it,
what a shared build's peak is on this machine,
and whether every driver can move to one crate path,
since each driver's binaries bake that path and two drivers' fixtures name their own.

Question four:
where does the container build live?

Asked only if question one is not "keep building inside".

- One shared helper in `package/git-policy/cli/bin/`,
  `mvm-guest-test-binaries.ts`,
  called by every driver's build step with its crate path,
  its cargo words and the executables it expects.
  How:
  the image,
  the toolchain,
  the packing and the `readelf` floor check are written once,
  and the artifacts tarball's name and place are one rule.
  Stores for good:
  one helper and one argument list per driver to keep right.
  Gives up:
  a driver reading its own build end to end,
  which today it can.
- A step inside each driver.
  How:
  each driver reads whole and can be changed without touching another,
  and the image,
  the toolchain install,
  the packing and the floor check are written eighteen times.
  Stores for good:
  eighteen copies of the image and the floor check.
  Gives up:
  one place to correct when the image or the toolchain moves,
  which is why this package's helpers were collapsed into one in issue 6612.

Both deliver the same artifacts and the same rented minutes.
A published image with the toolchain baked is not an alternative to either:
it changes what the helper or the per-driver step starts,
and it saves the 39 s of the lock build's 801 s and 37 s of the forced act's 1,128 s that lie outside `cargo`
(apt and rustup),
at the cost of an image to build,
tag and publish per toolchain change.
So "the helper now,
a published image later" is reachable,
and the owner may take it in that order.

Ranking:
one shared helper > a step per driver,
because both deliver the same artifacts and minutes,
and the helper leaves one copy of the image,
the toolchain,
the packing and the floor check to keep correct,
while a step per driver leaves eighteen.

What a yes leaves undecided:
whether a published image follows,
who owns the image constant,
and how the helper reports a build that fails.

Question five:
which image builds the binaries?

- `docker.io/library/ubuntu:24.04` on its `24.04` tag,
  with the recipe's pinned Rust 1.100.0 installed inside every build.
  How:
  the helper names the image by its tag,
  installs the packages the crate's build needs,
  then the recipe's pinned toolchain,
  and builds at the driver's crate path.
  Stores for good:
  one image constant carrying a tag,
  and a Rust version that must move with `RUST_TOOLCHAIN` in `run-fixture.ts`.
  Gives up:
  an exception to `AGENTS.md` rule `BXD`,
  which sends every container to the newest CachyOS image the host runs,
  under which test binaries a guest runs are none of the recorded exceptions,
  and a departure from "Base images carry no version tag and no digest",
  which the release images already depart from for exactly this reason:
  "the tag is what fixes the glibc floor".
- The newest CachyOS image the resolver picks,
  which is `docker.io/cachyos/cachyos-v4:latest` on this host,
  with `cargo-zigbuild` targeting glibc 2.39.
  How:
  the helper names the image the repository's resolver answers,
  installs `zig` and `cargo-zigbuild` from the image's own packages,
  installs the recipe's pinned toolchain,
  and builds with `--target x86_64-unknown-linux-gnu.2.39`,
  which writes under `target/x86_64-unknown-linux-gnu/release/`.
  Stores for good:
  no exception at all,
  a base on the `latest` tag like every other base here,
  and the target triple inside the artifacts' paths.
  Gives up:
  80 to 83 s more of the container's wall time per lock build (834.4 s and 836.5 s against 754 s),
  a path that names the triple,
  and the two measurements this image has.
- `docker.io/library/ubuntu:24.04` by digest.
  How:
  the same as the tag option,
  with the image named by its digest.
  Stores for good:
  a digest that never moves.
  Gives up:
  the same `BXD` exception as the tag option,
  and a second departure from the base-image rule,
  which the record's own words make for no gain the digest shows over the tag.

CachyOS's own glibc with no cross-linker is not offered:
its binaries would need symbols the guest's 2.39 has not,
and the helper's floor check would refuse them.

Ranking:
Ubuntu 24.04 on its tag > CachyOS with `cargo-zigbuild` > Ubuntu 24.04 by digest,
because the tag delivers the measured binaries with four builds and two arms behind them and 80 s less per build than CachyOS,
CachyOS delivers a starting binary from two builds and one arm without any exception,
and the digest delivers the same binaries as the tag while departing from the base-image rule twice where the tag departs once under a precedent the record already keeps.

What a yes leaves undecided:
which digest or tag is written into the helper,
whether the `BXD` exception is recorded in `doc/decision/container-base-distro.md`,
how the image follows the recipe's `RUST_TOOLCHAIN`,
and who re-measures the floors when a base image moves.

#### How the crate split moves these figures

The owner shelved this document because "the crate split will move the figures",
and the split moves these in particular:

- the inside build's 950 s and its 2.88 GiB of `gb-i1`'s `AnonPages`,
  which measure today's single wrapper crate;
- the container build's 754 s (Ubuntu) and 834.4 and 836.5 s (CachyOS),
  whose `cargo` time is what a smaller crate shortens;
- the 18 drivers,
  which is a count of drivers that build this one crate today and may build several after the split;
- the 46 compile-time path sites,
  the 27 and 97 occurrences of the lock crate path in its pair,
  and the artifacts' sizes.

The recommendation is expected to survive it,
because the reason for it does not depend on the crate's size.
A smaller crate makes the guest's build and the container's build cheaper by the same kind of amount,
and the part of the container's time that does not shrink is the fixed one outside `cargo`,
which was 39 s of the lock build's 801 s and 37 s of the forced act's 1,128 s on this host.
For the outside route to lose,
the split would have to cut the guest's build below that fixed cost,
which at these figures is an order of magnitude,
and no round here says it will.
The ranking between the two routes could change if the split moved a driver's build so far down that a round's own wait for a container build,
rather than its rented minutes,
decided the round;
the wait measured in "What this revision measured,
on `b3-8-flex`" is the number to compare then.

#### The paste texts

Each question,
ready to paste into the question tool.
Each says how every option it ranks works,
what it gives up,
and why it ranks where it does.

Question one:

```text
# doc/planning/mvm-guest-memory-held-for-a-rounds-life.md: does the build of the crate's test binaries leave the guest?
Measured on b3-8-flex, the size rounds name now, one run each. Inside: the machine is billed 29.3 minutes, CA$0.0479,
for a 950 s build and pays nothing on this machine. Outside: 13.0 minutes, CA$0.0213, with this machine compiling for
754 s at 3.08 GiB for the lock driver and 1,128 s at 7.48 GiB for the forced act; the arm from those binaries passed
three times, on d2-4, on b3-8-flex and on b3-8-flex again. Like for like the outside round is 16.6 minutes, CA$0.0271,
cheaper and frees one of five machine slots that much sooner. The owner reopened this question for room on this machine
and then moved guests to OVHcloud, where a guest uses none of this machine's memory, so outside now spends this
machine's memory instead of buying it.
Build outside for every arm (Recommended): how, a helper builds in a container on this host when the round issues its
create, packs the binaries, and the guest starts its arm from them. Pro, 16.6 minutes less rent and a slot freed 16.6
minutes sooner on every round. Con, every driver's arm step changes, and a compile per driver per commit runs on this
machine.
Build outside only where the build is longer than the create and preparation: how, both paths stay and only the forced
act's kind of driver builds outside. Pro, the saving on the heavy rounds and no host compile on the light ones. Con,
the lock driver's rounds give up the 16.6 minutes to save a build this machine would absorb, and nothing measured
which driver is which.
Keep building inside: how, nothing changes. Pro, no host compile. Con, 16.6 minutes more rent per round and a slot held
that much longer, and whether the forced act's build fits b3-8-flex is unshown, so the record's next size up,
b3-16 at about twice the hour, is in play for that driver.
Ranking: outside every arm > outside only where the build outlasts the create and preparation > inside, because outside
delivers the saving on every round, the gated option only on the heavy drivers, and inside delivers none.
A yes also leaves open: how an arm starts, how many builds a commit pays for, where the code lives, which image, the
container's job count, whether the guest's preparation keeps its compilers, and whether the crate split moves this.
```

Question two:

```text
# doc/planning/mvm-guest-memory-held-for-a-rounds-life.md: how does an arm start from the container's binaries?
Start the pushed test binary directly (Recommended): how, the driver runs the test binary the container reported, with
its own variables, its test name as libtest's one substring filter, its marker checks, and --include-ignored where the
arm runs ignored tests. Pro, it has run three times and keeps the SKIP check the test prints itself. Con, nextest's
filterset language, its one process per test, its status levels and its slow-timeout are gone.
cargo nextest run --archive-file, no remap: how, the container builds a nextest archive and the guest runs it, so each
driver's nextest words stay and its cargo words drop out, which an archive refuses. Pro, no filterset changes and the
guest needs no target folder. Con, it has never run, and it needs the guest's nextest and the archive's format to
agree.
Push the whole target folder: how, the container's target folder travels and the drivers' words stay. Pro, the words
stay. Con, the largest push, and nothing shows cargo judges such a folder fresh in a guest.
Ranking: direct > archive > whole target, because the direct start is the only shape that has run, the archive would
keep every arm's nextest words and has never run, and the whole folder gives nothing the archive does not.
A yes leaves open: which arms take the shape, what each filterset becomes, what happens to a test that hangs, and
whether the archive is tried later.
```

Question three:

```text
# doc/planning/mvm-guest-memory-held-for-a-rounds-life.md: how many builds does a commit pay for?
One build for each driver now, the shared build once it is measured (Recommended): how, the per-driver shape ships and
one container build of the shared shape is timed before anything moves to it. Pro, it reaches the owner's "once per
commit" on evidence. Con, it changes the same steps twice.
One build for each driver for good: how, every driver asks for its own path, words and target. Pro, each driver keeps
its narrowed target, which is what fits a small guest. Con, a commit pays eighteen builds on this machine.
One shared build per commit: how, one crate path, --release --tests --bins with the features and a debug --tests build,
and every driver's arm starts from it. Pro, the owner's shape and one compile a commit. Con, it ranks on a build nobody
has run, every driver moves to one path, and it gives up the narrowed target measured at 2.88 GiB.
Ranking: sequence > per driver > shared now, because the sequence reaches the owner's shape without ranking on an
unmeasured build, per driver delivers the same binaries for eighteen compiles, and shared now ranks on a build whose
peak is unmeasured.
A yes leaves open: the job count, the feature superset, the shared build's peak, and whether every driver can move to
one crate path.
```

Question four:

```text
# doc/planning/mvm-guest-memory-held-for-a-rounds-life.md: where does the container build live?
One shared helper, bin/mvm-guest-test-binaries.ts (Recommended): how, every driver's build step calls it with its crate
path, its cargo words and the executables it expects. Pro, the image, the toolchain, the packing and the floor check are
written once. Con, a driver no longer reads its own build end to end.
A step inside each driver: how, each driver carries its own copy. Pro, each driver reads whole. Con, eighteen copies of
the image and the floor check to keep correct, which is the shape issue 6612 collapsed.
Ranking: helper > per-driver step, because both deliver the same artifacts and minutes and the helper leaves one copy
to keep right.
A yes leaves open: whether a published image with the toolchain follows, who owns the image constant, and how a failed
build is reported.
```

Question five:

```text
# doc/planning/mvm-guest-memory-held-for-a-rounds-life.md: which image builds the binaries?
Ubuntu 24.04 on its tag (Recommended): how, the helper names ubuntu:24.04, installs the crate's packages, then the
recipe's pinned Rust 1.100.0, and builds at the driver's crate path. Pro, four builds and two arms of evidence, and 80 s
less per build than CachyOS. Con, an exception to BXD, and a departure from "Base images carry no version tag and no
digest" under the release images' own precedent, "the tag is what fixes the glibc floor".
CachyOS v4 latest with cargo-zigbuild targeting glibc 2.39: how, the resolver's image, zig and cargo-zigbuild from its
packages, and --target x86_64-unknown-linux-gnu.2.39. Pro, one build and one arm of evidence, and no exception at all.
Con, 834.4 s against 754 s, and the target triple in the artifacts' paths.
Ubuntu 24.04 by digest: how, the tag option with a digest. Pro, an image that never moves. Con, the same BXD exception
and a second departure from the base-image rule, for no measured gain over the tag.
Ranking: Ubuntu on its tag > CachyOS with zigbuild > Ubuntu by digest, because the tag has four builds and two arms and
is 80 s faster, CachyOS delivers a starting binary with no exception from one build, and the digest departs twice where
the tag departs once.
A yes leaves open: the digest or tag written into the helper, whether the BXD exception is recorded, how the image
follows RUST_TOOLCHAIN, and who re-measures the floors when a base image moves.
```

### The route with the fewest minutes

This part measures the routes the section above leaves open,
and answers which of them puts a guest round on the clock for the fewest minutes.
It belongs to that section:
it is the measurement the owner's rule asks for,
and it stands as a part of its own so the section's questions stay questions.
It is unapproved and non-final,
written by an agent,
and the owner declares it complete.
Its first version was read by a gate read of 2026-11-29,
and the revision that answered that read stands at commit `074895a261`.
A second gate read of that revision came back on 2026-11-29,
and this revision answers the second read:
what the second read found stands in "What the second gate read found in this part",
with what this revision does about each finding,
and the first read's findings stand in "What the first gate read found in this part".
Where this revision's own check found a carried statement false,
it is corrected in place with the date of the correction.

The owner's rule,
whole
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"Where the wrapper's test binaries are built:
the owner's rule,
in the owner's own words"):

> Wherever results in fewest total minutes overall to build and release features.
> Budget on OVH Cloud is no constraint.

The record's reading of it,
which the owner may correct,
is that the route is the one that takes the fewest minutes on the clock from a change to its release,
and that rented money does not weigh against time.
Nothing here weighs money against minutes,
except where it prices what a kept state costs.

A round's minutes in this part are the machine's billed window:
OVHcloud's meter starts at the line that reads `running` and stops when the project's listing lets the instance go
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
the billing passage),
so every figure is read from the round's own `mvm` lines.
Every figure is one run,
named with the machine that produced it,
and read from that machine's own files,
which are in `doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/`.
Each arm ran in the same hours as a control arm of today's route:
the round's own runs began at 02:56Z and ended at 07:25Z on 2026-11-29,
and no arm ran more than two and a half hours from a control.
No arm alternated with its control,
so every figure here is a window beside another window in the same hours,
never a ratio to a control run between the arms.
This machine is shared with other rounds:
each of the four container builds that ran with no machine of their own has a `*-host-load-before.txt` file,
and the spread of the one-job builds is what a job count's figure is held beside.

What the evidence covers,
and what it does not.
Every arm measured here is one driver's one arm:
the lock driver's `zfs_managed_lock_guest`,
which is one test of 1,397 (`1396 filtered out`,
`fm-o7-guest-lock-arm-direct.log.txt`),
run from the narrowed target `--test native_binary`,
which builds two executables and peaked at 4.97 GiB in a container at four jobs.
Seventeen other drivers under `package/git-policy/cli/e2e/` build in their guests today,
and two of them build the library's test binary,
which reached `AnonPages` 6.59 and 6.67 GiB at one job in a guest of the default 8,192 MiB,
13m 59s and 14m 35s long,
with 0.69 and 0.60 GiB left,
in this document's part on a guest build's job count and one set of guest steps.
One `rustc` of that build takes 7.0 GiB of a 7.76 GiB guest,
so a guest of 15.25 GiB holds two of them and not four,
and the four jobs derived for the lock driver's build do not carry over to them.
The forced act's container build at one job took 1,128 s and peaked at 7.48 GiB
(`container-build-forced-act-2026-11-28T12-07Z.txt`:
`Finished` in 18m 09s,
8,031,784,960 bytes).
So wherever this part says "a round" or "the route",
it means the lock driver's round,
and the heavier drivers' builds are named in that sentence as measured outside only at one job,
with the run that would settle each named in "What is still unmeasured and the run that would settle each".

#### What changed since the read, and what a round meets today

Recorded 2026-11-29T19:07:56-05:00,
against `main` as this worktree holds it.
The second read read the repository at `9a5ef68dbb` (2026-11-29T07:08:08-05:00).
Four merges have landed since,
and each is named here with what it does to the options this part offers.

- **A create takes the first region whose quota holds it**,
  commit `22e65a572b` in merge `01a530cc86` (2026-11-29T13:01:55-05:00).
  A create walks the project's instance regions,
  in the order `package/mvm/cli/src/backend/ovh/regions.ts` gives,
  takes the first whose memory quota holds the machine without asking the owner again,
  and every command finds the machine wherever it stands;
  `--location` and `MVM_OVH_REGIONS` still name regions
  (`package/mvm/cli/src/backend/ovh/config.ts:121`).
  What it does to this part:
  a round today meets the second of the two states this part set side by side,
  the one across the regions.
  The state this part called today,
  a create landing in Canada unless its caller names another region,
  is over:
  the record of 2026-11-29 said "Until the round that makes `mvm` walk every region has merged,
  a create still lands in Canada unless its caller names another region,
  so Canada's quota is what a round meets first",
  and that round has merged.
  So the figures in Canada stand as the comparison that shows what the merge bought,
  and the figures across the regions are the ones a round meets.
  Questions two,
  three and four are rewritten from that one state.
  Option B of Question two no longer says "two of the five Canadian places":
  a machine holds a place in the region whose quota holds it,
  and the project's places are twenty-nine of the small size and ten of the large.
- **A clone stands in its source's region,
  and refuses before it snapshots when that region has no room**,
  the same commit,
  with its test in `d8a31d580d` (2026-11-29T08:26:56-05:00).
  `ovhClone` reads the source's own region's quota and refuses
  (`package/mvm/cli/src/backend/ovh/lifecycle.ts:399`).
  What it does to this part:
  Question four's kept snapshot cannot be copied to another region,
  so the machine it makes holds a place in its source's region and in no other.
- **A wait reads again after a failure that repeating can mend,
  and a 404 ends it at once**,
  commit `01d34beabd` in merge `cc415896fc` (2026-11-29T18:12:40-05:00).
  `waitForSnapshotReady` reads through `readForWait`
  (`package/mvm/cli/src/backend/ovh/repeatable-reads.ts`),
  which reads again after a 408,
  a 429,
  a 503,
  a 504 or any 5xx inside the wait's own bound,
  and throws on every other status.
  What it does to this part:
  the sentence this part carried from the first read,
  that the read "has no answer for a 404 and gives up at 120 s and then tries to boot the image anyway",
  is no longer true,
  and it is corrected under "The preparation kept".
  The first of the four pieces of work stands as it was:
  a 404 is still refused at once rather than read as "not listed yet".
- **A destroy keeps waiting when a read of the listing fails,
  and the sweep moved file**,
  commits `165ee5adf7` and `b4800e687e` in merge `484d1c8287` (2026-11-29T17:18:01-05:00).
  A destroy reads its listing again inside its bound,
  and `ovhDestroyAll` now stands in `package/mvm/cli/src/backend/ovh/destroy-and-list.ts:141`,
  where the test for the `mvm-` prefix is at `destroy-and-list.ts:181`.
  What it does to this part:
  the sweep that Question four's exemption would have to reach still deletes every `mvm-` snapshot,
  no line of the part's argument changes,
  and every citation of the old file and line is corrected.

Two things this part said about today are withdrawn with the first of those merges,
not because they were wrong when written:
the two states side by side,
and the sentence that "no round has yet met a region's quota other than Canada's".
No round has met another region's quota yet either,
but a create now walks to one,
which is why the count of rounds that waited for room is owed as evidence.

And the question this part called the one to put was put,
and came back as a correction of its own options.
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Four parked questions put to the owner on 2026-11-29 at about 19:20",
recorded 2026-11-29T19:25:38-05:00,
put the guest-build question in four ways,
and the first of the four was this part's first way,
moving one driver at a time to a container build.
The owner typed,
in place of a pick:

> What gives?
> You didn't even try allocating bigger machines on OVH,
> and "fewest total minutes ... features" implied penalizing non-concurrency.

So nothing was chosen.
What the record says follows,
taken by the session and open to the owner's veto,
in its words:
"bigger machines are measured,
every driver is measured at once and not in turn,
and the ways are ranked again on those measurements with a wait counted as a cost".
What it does to this part:
the question is withdrawn,
and the options written below are what it will offer when the measurements return;
the way that moved one driver at a time is struck out and not ranked,
a bigger rented machine joins its options,
and the order below puts measurement before the question.
It also says of the same thing:
"a measurement round names the bigger sizes it measures,
and no GPU size is ever named".
The record also says the standing size for a guest round is not changed by it,
and it names that size "Cheapest that fits (Recommended)",
which is the answer for the size `mvm` picks when several fit an ask
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"The size taken among those that fit,
2026-11-28");
guest rounds name `b3-8-flex` because that is the owner's separate answer,
under "The size guest rounds name" in the same record,
and this part does not repeat the record's naming.
Corrected 2026-11-29,
in the record and not here:
that is the same mix-up the second read's Low 4 found in this page.

What is measured now,
beside this revision,
and where its figures go.
The measurements the correction names were started this evening,
in rounds of their own beside this one,
and no figure of theirs is in this part:
each round commits its figures in a folder of its own under the section's evidence folder,
`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/`,
named `measured-2026-11-29-<label>-...`,
and that naming is where a reader looks for them.
What they measure:

- bigger rented sizes,
  several steps above `b3-8-flex`,
  flexible twins only and never a GPU size,
  with a round of the lock driver's arm on each;
- every driver,
  all at once,
  each in a round of its own,
  one round with that driver's build inside the machine and one with its build outside;
- one rented build machine that builds every driver's test binaries once.

This part states none of their figures,
and what it states stays what its own evidence folder holds.
Which of the sizes they measure can stand where is bounded by the provider's quota,
which the size section states.

#### The order the questions are answered in

No question is put to the owner now.
Question one was put on 2026-11-29 and came back as a correction of its own options,
which the section above quotes,
so what comes before any question is the measurement the owner named.
The reasons the other three are held are the second read's own.

Measured first,
by rounds started this evening beside this one,
and then Question one asked again.
Their figures are committed in folders of their own under the section's evidence folder,
named `measured-2026-11-29-<label>-...`,
and this part states no figure of theirs.
What they measure:

- bigger rented sizes,
  several steps above `b3-8-flex`,
  flexible twins only and never a GPU size,
  which the owner's correction names and no round here ever tried,
  with a round of the lock driver's arm on each;
- every driver,
  all at once,
  each in a round of its own,
  with its build inside the machine and with its build outside,
  since the owner's correction counts a driver moved in turn against the rule;
- one rented build machine that builds every driver's test binaries once;
- a wait counted as a cost,
  so that a round queued behind a region's quota is a minute in the comparison.
  This part has no figure for a wait:
  the count of rounds that waited for room is owed,
  and one of those rounds is owed too.

What a serial order costs,
wherever a way uses one.
The owner's rule counts a serial order against a way,
so a way that moves or measures drivers in turn states what the turn costs.
A driver left on the inside route costs 15.8 to 17.1 more minutes on every round it runs,
measured on the pairs that share their hours:
32.2 and 32.3 inside against 16.4 and 15.2 outside,
and 29.3 against 13.0 for the pair measured in an earlier round.
Seventeen drivers moved one after another pay that on every round each of them runs until its own turn,
and no record holds how many rounds that is.

Then Question one,
whether a guest round's test binaries are built outside the guest.
The record says why it comes before any build:
"so no helper and no driver change is built until the owner accepts the measured design through a question".
A yes to it settles the four choices its own text names:
how an arm starts,
how many builds a commit pays for,
where the build code lives,
and which image builds.
The record of 2026-11-28 says of those four:
"They are not decided.
They go to the owner with the measured design,
each with what the session proposes",
and that wording stands over the handover's older "picks with the veto open".

Held,
with what ends the hold:

- Question two,
  the size a round may name.
  Which of its answers is right turns on how many rounds are alive at once,
  and no record holds that count:
  one day of the rounds' own create logs ends the hold.
  Nothing else waits on it:
  rounds keep naming `b3-8-flex` meanwhile,
  which the owner's answer of 2026-11-28 already says,
  and the helper works at either size.
- Question three,
  a machine kept alive between rounds.
  It needs a design for the pools and locks one round hands the next,
  and it is priced at both sizes only once Question two is answered.
- Question four,
  a snapshot kept at the provider.
  It needs the diagnosis of the clone's 404 and the three other pieces of work named under "The preparation kept",
  and no reading of a create from a kept snapshot exists.

Settled by records,
and so not questions:

- rounds keep naming `b3-8-flex` until Question two is answered;
- the job count of the container build is one parameter of the helper,
  set by the lowest processor count that keeps the build hidden behind the create,
  the preparation and the pushes;
- the defect in `mvm`'s clone is work,
  not a permission:
  a tool of this repository that stops at a 404 while reading an image it has just asked for
  is this repository's to diagnose and fix;
- more runs of the measured shape are billed runs inside the standing yes,
  and the owner's rule counts minutes,
  so the spread of the best route is measured rather than assumed;
- the order in which regions are tried is the session's to measure under the owner's rule,
  which the record of 2026-11-29 already says;
- a measurement round may name the sizes it measures above `b3-8-flex`,
  which the record of 2026-11-29 says beside its answer on guest builds,
  so the sizes above `b3-16-flex` can be measured without Question two being answered,
  and no GPU size is ever named.

#### What the first gate read found in this part

A gate read of the first version came back on 2026-11-29
(`~/temp/agent/gate-review-of-the-route-with-the-fewest-minutes-section-2026-11-29/keep/review.md`,
with its probes beside it),
reading the repository at `b7c3fd3320`.
It is a second pass by a reader of the same vendor as this project's coordinating session,
so it is not an independent review.
It found three High,
nine Medium and six Low findings,
and its verdict was that the four questions it found were not ready to be put to the owner.
Each finding is stated here in this reader's words,
under the number and the rank the read gave it,
with what this revision does about it.
The scratch folder that holds the review expires a day after its last change,
which is why the findings are carried here.

- High 1,
  the fewest minutes of one round,
  alone,
  are not the fewest minutes overall.
  The owner's rule counts the total minutes to build and release features.
  This part measured one round in a project with nothing else alive:
  the listings before `fm-o5`,
  `fm-o6`,
  `fm-l1`,
  `fm-i2`,
  `fm-s1` and `fm-o7` read `no VMs found`,
  and only `fm-i1` began with two other machines listed.
  Corrected 2026-11-29:
  the list is the first read's,
  and it holds of the `fm` rounds only:
  `gb-o7` began with three other machines listed,
  at lines 6 to 8 of its own create and destroy file,
  and `gb-i2` with two,
  at lines 6 and 7 of its own.
  The read computed that once the project's 44000 MiB quota is full,
  five `b3-8-flex` machines finish more rounds a minute than two `b3-16-flex` ones.
  This revision recomputes that from the same figures,
  states the quota and where it is recorded,
  and sets the two sizes side by side beside the size question
  (see "What each size delivers for one round and for a full quota").
  The recommendation that `b3-16-flex` is the route with the fewest minutes is withdrawn:
  it is the route with the fewest minutes for one round,
  alone,
  and the figures do not carry it for a full quota.

- High 2,
  one driver's one arm stood for every guest round.
  The read named the arm's size,
  the seventeen other drivers,
  the two heavier builds' 6.59 and 6.67 GiB peaks,
  and the fact that 463 s of the 492 s the best route gained came from a preparation that halved on four cores,
  so the build only has to stay hidden behind it.
  This revision says "the lock driver's arm" at every place the first version said "a guest round",
  names the heavier builds that were not measured at four jobs,
  and names the one run that would settle each.
  Corrected 2026-11-29:
  that is true of this part's body and not of its questions,
  which said "a round" without naming the arm;
  each question now names the lock driver's arm and what a round is.

- High 3,
  the four questions were not in a form the owner could answer.
  The read found no ranking,
  no options with how each works and what it gives up,
  separable questions bundled into one (the outside build,
  the size and the job count),
  a question asking the owner to permit the repair of a defect in `mvm`,
  and wording that could not be read without the rest of the document.
  This revision splits them into four questions in the order they depend on each other,
  gives each option its mechanism,
  what it stores for good,
  what it gives up and an example from this project's own rounds,
  ranks them with the reason for every adjacent pair in minutes delivered,
  and makes the clone's defect work rather than a question.
  Corrected 2026-11-29:
  the ranking in minutes delivered held of Question one's A over C and of Question two,
  and not of Question one's C over B,
  of Question three or of Question four;
  each of those is corrected where it stood.

- Medium 1,
  the spread the first version reported was not the spread of its own runs.
  It used two runs a shape and called 0.1 and 1.2 minutes the yardsticks,
  where the committed windows of one shape range 3.0 minutes inside and 3.4 minutes outside,
  and part of each range is harness shape rather than noise:
  the `gb` rounds have no sampler steps and `gb-i2` has no pool,
  arm or pull step.
  The read also recomputed the gain as 4.8 to 8.2 minutes rather than 8.2,
  and found the outside control ending 2h08m before the best arm began.
  This revision restates both spreads from every committed window of the shape
  (see "The control arms and the spread of every committed window"),
  gives the gain as 4.8 to 8.2 minutes,
  and says that no arm alternated with its control.

- Medium 2,
  figures with no committed line,
  and load averages that disagree with the files.
  The read found no container-build log in the folder for `fm-o2`,
  `fm-o3` or `fm-o4`
  (832.3,
  763.2 and 716.7 s,
  three of the six one-job runs),
  no line for a 216.4 s four-job build inside `fm-k1`,
  no load figure behind "four of the six one-job builds ran above 10",
  a pair said to start at 2.50 where its file reads 2.75 and has no end reading,
  and a four-job load of 1.60 where the file reads 1.31.
  This revision drops the figures the folder holds no line for,
  replaces the six-run spread with the three committed one-job builds' own 43.6 s,
  states each load average from its `*-host-load-before.txt` file with no end reading claimed,
  and keeps the one-job pair's figure as the one to trust.

- Medium 3,
  four jobs is not separated from two,
  and the host's side of several builds is not stated.
  The read measured the slack on `b3-16-flex` (263.9 s at four jobs,
  110.0 s at two,
  none at one),
  noted that no round ran two jobs on that size,
  that `gb-r1`'s CachyOS build left 81 ms of slack,
  and that a batch of eighteen builds issued together would ask 72 processors,
  and about 90 GiB,
  of a host with 32 processors and 61.7 GiB,
  beside the night of 2026-11-27 when fourteen rounds started together and 23 build scopes ended `oom-kill`.
  This revision states the slack for each job count,
  turns the job count into a helper setting with its own run named as owed,
  states this host's capacity and what a killed build costs a round,
  and says it does not know what the round's `gate` step checks.

- Medium 4,
  the first version said the record adopted the outside route.
  The owner-answers record corrected exactly that:
  "That is a criterion applied and not a design accepted",
  and no driver pushes binaries today.
  This revision says "the outside route at one job,
  measured and not adopted" wherever it named an adopted route,
  and quotes the correction.

- Medium 5,
  the two floors were computed by different rules.
  The kept machine's sum put the build on the path and the snapshot's floor left it off,
  so the snapshot's 2.0 minutes was a window with no build in it.
  The read recomputed about 220 s of billed window with the create issued alongside the build,
  and about 260 s on the clock from the build's issue,
  and noted that the only kept preparation was on `b3-8-flex` while the floor used `fm-o7`'s `b3-16-flex` window,
  and that a clone that names no size takes the default floors of 4 vCPUs and 8 GiB
  (`package/mvm/cli/src/backend/size-request.ts`,
  `DEFAULT_FLOOR_VCPUS` and `DEFAULT_FLOOR_MEMORY_GIB`).
  This revision recomputes both floors from the same rule,
  states both the billed window and the clock,
  and says at which size a clone of `fm-s1` would be made.

- Medium 6,
  the kept snapshot's stated cause,
  need and bound did not hold up.
  The two clones failed 2.2 s after the snapshot line,
  not "6 to 12 s after the snapshot was requested";
  the 404 is a committed line,
  but that it means "not listed yet" is this reader's hypothesis;
  retrying it would not deliver a kept snapshot,
  because the wait gives up at 120 s,
  the clone deletes its snapshot as its scope exits
  and `destroy --all` sweeps every `mvm-` snapshot;
  and the first version's own quotation of the provider prices snapshots per GB per month,
  against the standing yes's "hourly billing and never monthly".
  This revision states the times as committed,
  separates what is known from what is hypothesised,
  names the four pieces of work a kept snapshot needs,
  and puts the monthly billing beside the bound.

- Medium 7,
  the kept machine's "what a yes changes for good" was not said.
  The read named the upkeep (2.35 and 4.31 CAD a day),
  the isolation a kept machine gives up (the arms test ZFS pools,
  clones and locks),
  the standing yes's own cleanup duty,
  the quota's arithmetic,
  and the fact that a kept machine's round is the one that wins when the quota is full.
  This revision says each of those beside the question,
  and states what one round leaves for the next.

- Medium 8,
  three machines have no destroy line and no billed window.
  `fm-s1`,
  `fm-o1` and `fm-o4` have no `*-mvm-destroy.log.txt` in the folder,
  and `fm-o4`'s round ended on an unsettled wait.
  The read noted,
  from the measuring round's own report,
  that each was destroyed by name,
  so what is missing is the line and not the deletion.
  This revision says so,
  gives no billed window for those three,
  and states what a round costs when it stops before its arm (`fm-o2` and `fm-o3`).

- Medium 9,
  the preparation is three quarters of the winning window and the first version never opened it.
  It is 370.8 s of `fm-o7`'s 491.1 s,
  and the outside arm does not use the guest's compiler.
  This revision says the preparation is 0.75 of the window,
  states that nothing here shortens it except a kept state,
  and names the two ways that would need no bound changed as unmeasured work.
  Corrected 2026-11-29:
  only one of the two was tied to the preparation,
  which is the preparation by part;
  the other item was about build jobs.
  Question three states the rate the kept machine's round wins at.

- Low 1,
  the listed steps sum to more than the window,
  not less.
  They sum to 49.8 and 54.2 s more,
  because the first part of a create is `BUILD` and is not billed.
  Corrected.

- Low 2,
  "30 to 60 times" and "under 50 s on either route" did not hold.
  The tail is 42.0 to 56.5 s over the six tables,
  and the preparation and build are 14.1 to 43.4 times it.
  Restated with the measured ratios.
  Corrected 2026-11-29:
  the range is 8.1 to 43.4 times,
  because the outside route on `b3-16-flex` is its lowest.

- Low 3,
  small figure and citation slips.
  `createSnapshot` is declared at `api-resources.ts:378` and the clone at `lifecycle.ts:337`;
  the wide build's release step started at 05:42:56Z;
  its peak is 9.60 GiB;
  the narrowed build's four-job tarball is 20,544,814 bytes;
  the job count's memory gain is 0.36 GiB;
  the lowest committed preparation on `b3-8-flex` is 671.3 s;
  the delete's own wait is 15.6 to 22.1 s;
  `fm-o3`'s 500 is on a `GET .../instance` call in `fm-o3-guest-build.log.txt`.
  All corrected.
  Corrected 2026-11-29:
  the two citations were right at the commit this read read and are not right today;
  `createSnapshot` is at `api-resources.ts:606` and the clone at `lifecycle.ts:399`.

- Low 4,
  the size is not one field in the guest's `meta.json`.
  Nothing under `package/mvm/cli/src/backend/ovh/` touches a `meta.json`,
  which belongs to local guests;
  a round names the size with `MVM_OVH_FLAVOR` in front of its task command
  (`package/git-policy/cli/e2e/README.md`).
  Corrected:
  what a yes stores is one value in each brief or task command.

- Low 5,
  money was given by the hour only.
  A round costs CA$0.0245 (`fm-o7`),
  CA$0.0268 (`fm-o6`),
  or CA$0.0213 (`gb-o7`,
  at the hourly price the same size's other create lines state),
  against CA$0.0526 for the inside control.
  The per-round money is stated beside the hourly ratio.

- Low 6,
  two comparators were mislabelled.
  `fm-l1` built inside at four jobs,
  not at one;
  and no inside round ran two jobs on `b3-8-flex`,
  where the first version's own rule (memory,
  capped by processors) allows two.
  Both corrected,
  and the inside route at two jobs on `b3-8-flex` is named as unmeasured.

#### What the second gate read found in this part

A second gate read came back on 2026-11-29
(`~/temp/agent/second-gate-review-of-the-route-with-the-fewest-minutes-2026-11-29/keep/review.md`,
with its probes beside it),
reading this part at commit `9a5ef68dbb` (2026-11-29T07:08:08-05:00).
It is a second pass by a reader of the same vendor as this project's coordinating session,
so it is not an independent review.
It found three High,
seven Medium and nine Low findings,
and its verdict was that the four questions were not ready to be put to the owner as they stood.
Each finding is stated here in this reader's own words,
with what this revision did about it,
so that it outlasts the scratch folder that holds the review.
A finding is marked **held** where this worktree's own check found it true of the part.

- High 1,
  Question two's ranking was unconditional,
  its figures give a crossover,
  and the "eighteen equal rounds" times were wrong.
  The rates a minute reproduce,
  but they are arithmetic on windows measured with at most five machines alive,
  and the question never said "computed".
  The eighteen-round times divided eighteen by a rate:
  eighteen rounds fit in twenty-nine places,
  so across the regions they all start together and take one window,
  13.0 to 16.4 minutes and not 10.2 or 8.1;
  in Canada they take four waves,
  52.1 to 65.6 minutes and not 59.0 or 46.9.
  In whole waves the order alternates with the count of rounds alive at once,
  and the demand on record sits where it turns.
  The read also found option B priced as a house of large machines only,
  which strands memory in every region.
  Held.
  The wave times are recomputed from the part's own windows under
  "What each size delivers for one round and for a full quota",
  the condition is stated beside the figures and in Question two,
  option B is priced as a mixed house,
  and the eighteen-round times are gone.
  One detail is not held:
  the read computed a mixed house at 1.771 rounds a minute,
  level with twenty-nine small ones,
  and this worktree's arithmetic gives 1.649 at `fm-o6`'s window and 1.791 at `gb-o7`'s,
  against 1.769 and 2.228 for twenty-nine small ones,
  so the mixed house is closer than all-large and still short of all-small.
- High 2,
  Questions three and four were priced at the size Question two does not recommend,
  and ranked on reasons other than minutes.
  A kept machine's 4.3 minutes was set against `fm-o7`'s 8.2,
  a `b3-16-flex` round,
  where the recommended answer's windows are 13.0 to 16.4;
  "844.8 s of create and preparation" is `fm-s1`'s on `b3-8-flex`,
  longer than the round of its own example,
  where `fm-o7`'s are 444.0 s;
  both questions ranked by upkeep,
  isolation,
  a keeper and effort to build;
  and neither computed rounds a minute a place for the kept machine.
  Held.
  Both are now priced at both sizes,
  the two sums are separated,
  the kept machine's 0.230 rounds a minute a place is computed against 0.061 to 0.077 for a fresh small place and 0.122 for a large one,
  and each adjacent pair is ranked by minutes delivered,
  with money and effort stated as costs.
- High 3,
  Question one was not the only question that unblocks work,
  and it did not stand alone.
  The record it quoted says four other questions "go to the owner with the measured design",
  the page's earlier section still carries all five with its own rankings,
  and the part never said which set stands;
  every measured window used `docker.io/library/ubuntu:24.04`,
  which departs from `doc/decision/container-base-distro.md` and from the record's own pick of CachyOS with `cargo-zigbuild`;
  no CachyOS build at four jobs exists;
  option A's "Gives up" omitted this machine's 4 processors and about 5 GiB;
  option B bundled every driver with the wider target set;
  "15.8 to 24.0 minutes" mixed two sizes;
  and the `gb-r1` example said a build that does not fit the window saves nothing.
  Held.
  Question one now says it replaces the section's first question and quotes the record's wording for the other four;
  it names the image the windows were measured with and the record's pick,
  with the departure from the base-image rule in the option's own text;
  it gives the host cost;
  it unbundles option B and adds the sequence;
  and it corrects the range and the example.
- Medium 1,
  the premises were not stated where the figures stand,
  and one was false for two rounds.
  "Every arm began in a project with nothing else alive" is false for `gb-o7`,
  which began with three other machines listed,
  and for `gb-i2`,
  which began with two;
  every committed create line reads `in BHS5`;
  and every round is the lock driver's arm with the round started together.
  Held.
  The premises stand beside the figures,
  in "What each size delivers for one round and for a full quota",
  the Canadian claim is corrected there,
  and the two rounds' company is named.
  This worktree counts eighteen create lines,
  all `in BHS5`,
  where the read counted sixteen.
- Medium 2,
  the full-house figures assume the host can hide that many container builds at once.
  With one build per round and a build of four processors and about 5 GiB,
  twenty-nine places ask for more processors and memory than this host holds free.
  Held,
  as an unstated premise.
  The premise is stated beside the rates,
  with this host's 32 processors and 61.7 GiB,
  of which 21.6 to 23.1 GiB were free before each build,
  and no order of the sizes is claimed to rest on the full house alone.
- Medium 3,
  Question one's options bundled separable choices,
  one example did not show what it said,
  and one range mixed sizes.
  Option B held every driver at once and the wider target set together,
  so "A,
  then every driver with its own narrowed build" was not offered;
  `gb-r1`'s build fit the window and waited 81 ms;
  and "15.8 to 24.0 minutes" took 24.0 from a `b3-16-flex` round in a question that says it is not about the size.
  Held.
  Option B is now the sequence the read asked for,
  the wider set is its own option,
  the example says what an overrunning build costs (the overrun,
  and not the whole saving),
  and the range is 15.8 to 17.1 minutes.
- Medium 4,
  Question two did not say what the larger size buys,
  and option B named a criterion that does not apply.
  Under the outside route no round's build runs on the guest,
  so "where its build needs four cores" names nothing;
  what the larger size buys is the preparation,
  which halves on four cores (411.3 s against 758.3 and 765.5 s).
  Held.
  The mechanism is stated in Question two,
  and option B is withdrawn rather than dressed with a rule nothing measured,
  with the withdrawal named in the question.
- Medium 5,
  figure and label slips inside Questions three and four.
  "3.9 minutes" subtracts a clock from a billed window;
  the kept machine's 4.3 and the snapshot's 4.3 are two different sums;
  Question four's "gives up 3.4 to 3.7 minutes of billed window" is that option's own round length;
  the "per GB per month" quotation occurs only in this page;
  and the count of 52 images has no committed line.
  Held,
  all five.
  The two sums are separated and each is labelled;
  the gain is given as the read asked;
  the monthly period is stated as what the record's own quotation shows,
  which speaks of an instance,
  against the page's rate per GB per month;
  and the count of images is dropped and marked as a reading of the project's image list
  that cannot be repeated here,
  because reading it again is a call to the provider.
- Medium 6,
  the questions did not stand alone for a reader who had read nothing else.
  "The lock driver" appeared in none of Questions two to four,
  terms such as "arm",
  "preparation" and "the standing yes" went unexplained,
  and examples were named by internal round labels.
  Held.
  Each question now says what a round is and names the arm once,
  and each example says what that round did and when.
- Medium 7,
  three claims about what the revision did were not borne out.
  "The reason for every adjacent pair in minutes delivered" was not true of Question one's C over B,
  of Question three or of Question four;
  the kept machine's rate when the quota is full was not stated;
  and "the two ways that would need no bound changed" named one.
  Held.
  Each is corrected where it stood,
  and Question three states the kept machine's rate.
- Low 1,
  stale line citations.
  `waitForSnapshotReady` was cited at `instances.ts:510`,
  `ovhClone` at `lifecycle.ts:337`,
  the sweep at `lifecycle.ts:551`,
  `createSnapshot` at `api-resources.ts:378`
  and the image field at `api-resources.ts:107`.
  **Held,
  and they moved again after the read**:
  the wait is at `instances.ts:632`,
  the clone at `lifecycle.ts:399`,
  the sweep at `destroy-and-list.ts:141` with the `mvm-` test at `destroy-and-list.ts:181`,
  `createSnapshot` at `api-resources.ts:606`,
  and the field's doc at `api-resources.ts:295`.
  All five are corrected here.
- Low 2,
  "the preparation and the build are 14.1 to 43.4 times that" lists 8.1 two lines on.
  Held.
  Restated as 8.1 to 43.4.
- Low 3,
  "CA$0.0248" set beside `gb-o7`.
  **Held**:
  CA$0.0248 is `fm-o5`'s and `gb-o7`'s is CA$0.0213.
  Corrected.
- Low 4,
  the owner's answers were mixed up.
  Guest rounds name `b3-8-flex` because that is the owner's answer "b3-8-flex (Recommended)",
  not because it is "Cheapest that fits",
  which is the answer for the size `mvm` picks when several fit an ask.
  Held.
  Corrected.
- Low 5,
  "No recommendation is made here" is followed by recommended options.
  Held.
  The sentence now says no recommendation is made among the routes for one round alone,
  and the one recommendation this part makes is Question one's option A.
- Low 6,
  six evidence files were cited without their `.txt` suffix.
  Held.
  Corrected to `fm-l1-lock-arm.log.txt`,
  `fm-s1-lock-arm.log.txt`,
  `fm-o2-mvm-destroy.log.txt`
  and the three container build logs' own names.
- Low 7,
  "each region's own memory binds first".
  **Held**:
  the picture of the other eight regions shows three dimensions (3 servers,
  6 vCPUs,
  25 GB),
  and the counts 29 and 10 survive every dimension.
  Corrected,
  and the sentence about a create landing in Canada is replaced by the state the merge of 2026-11-29 left,
  with `--location` and `MVM_OVH_REGIONS` naming regions
  (`package/mvm/cli/src/backend/ovh/config.ts:121`).
- Low 8,
  the quoted mixed house holds only at `fm-o6`'s window.
  **Held**,
  and it is not a tie at any of the three windows.
  Recomputed under "What each size delivers for one round and for a full quota".
- Low 9,
  the handover entry states the withdrawn recommendation.
  Held.
  `doc/handover/` is not this round's to edit;
  the text that should replace that entry is written in this revision's report,
  for the coordinating session to carry over.

What this revision does with the verdict.
The read's verdict was that the four questions were not ready,
and its fewest changes were three,
in order.
The first is made before anything else here:
Question one is repaired and stands alone,
and a yes to it would unblock the helper,
because the image,
this machine's cost and the four choices all stand in the option's own text.
Corrected 2026-11-29,
after this revision was written:
the question was then put to the owner and came back as a correction of its own options,
which the head of this part quotes,
so it is withdrawn until the measurements named there return.
The repair stands,
and it is what the question will offer when it is asked again.
The second is done:
Questions two,
three and four are held,
repaired where the read asked,
and each says what ends its hold.
The third is done in place:
every Low above is corrected,
and the two corrections of the part's own arithmetic are named.

#### What a round's minutes are made of today

A round is a sequence of steps and almost none of them overlap.
Its minutes are the machine's billed window,
which begins a few seconds inside the create and ends with the delete,
and the steps below come to slightly **more** than the window when they are added up,
because the create's first part is `BUILD`,
which is not billed:
1,809.0 s of steps against a 1,759.2 s window inside,
and 835.1 s against 780.9 s outside.

The inside route,
the one every driver under `package/git-policy/cli/e2e/` runs today,
from `gb-i2-inside-lock-steps.txt` (one run,
`b3-8-flex`):

- the create:
  88.1 s;
- the preparation,
  its OpenZFS 2.4.4 build and its Rust and `cargo-nextest` install:
  712.8 s;
- the shared folder and the source push:
  4.6 s and 10.3 s;
- the crate build inside the guest:
  960.6 s;
- pulling the build's log:
  6.5 s;
- the destroy:
  26.0 s;
- the billed window those steps sit in:
  1,759.2 s,
  or 29.3 minutes.

The outside route,
from `gb-o7-outside-lock-steps.txt` (one run,
`b3-8-flex`):

- the create:
  81.5 s;
- the preparation:
  671.3 s;
- the shared folder and the source push:
  6.3 s and 19.9 s;
- the artifacts push:
  7.4 s;
- the unpack at the crate path:
  5.6 s;
- the pool:
  3.8 s;
- the arm from the pushed test binary:
  6.3 s;
- pulling the arm's log:
  5.4 s;
- the destroy:
  27.7 s;
- the billed window:
  780.9 s,
  or 13.0 minutes.

One thing overlaps:
the container build on this host runs while the rented machine is created and prepared,
and a round waits for it only where the build outlasts the create,
the preparation and the pushes.
Everything else is one step after another,
and the machine bills through all of it.

Two steps are worth an arm and the rest are not.
The pool,
the arm,
the pull and the destroy together come to 42.0 to 56.5 s over the six step tables of this round,
and the preparation and the build are 8.1 to 43.4 times that:
43.4 on `fm-i1`'s inside round at one job,
32.8 on `fm-i2`'s,
14.8 and 14.1 on `fm-o6`'s and `fm-l1`'s,
and 8.1 on the outside route on `b3-16-flex`,
where the build is a container's own 214.3 s and the preparation 370.8 s.
So the arms below are the preparation (kept rather than repeated),
the size the build runs on,
the job count of the build on either side,
and the number of target sets one build has to make.

#### The control arms and the spread of every committed window

The control of today's inside route on `b3-8-flex` is the lock driver's own arm,
with its crate built in the guest at one job.
Three committed windows of that shape exist:

- `fm-i1`:
  1,934.2 s,
  or 32.2 minutes (`fm-i1-steps-table.txt`);
- `fm-i2`:
  1,937.7 s,
  or 32.3 minutes (`fm-i2-steps-table.txt`);
- `gb-i2`:
  1,759.2 s,
  or 29.3 minutes (`gb-i2-inside-lock-create-and-destroy.txt`).

The three range 3.0 minutes,
of which 3.5 s is the difference between the two `fm` runs.
The gap to `gb-i2` is harness shape as well as noise:
that round ran no sampler step,
no pool,
no arm and no pull,
so its steps are not the same list as the two later runs'.
So the yardstick for this route is 3.0 minutes over the committed windows,
and no more than that.

The control of the outside route at one job on `b3-8-flex`
(the route measured and not adopted,
see "What the first gate read found in this part",
Medium 4) has four committed windows:

- `gb-o7`:
  780.9 s,
  13.0 minutes (`gb-o7-outside-lock-create-and-destroy.txt`);
- `gb-r1`:
  836.8 s,
  13.9 minutes,
  with a 836.5 s container build of the CachyOS image and `cargo-zigbuild` that the round waited 81 ms for
  (`gb-r1-create-and-destroy.txt`,
  `gb-r1-overlapped-steps.txt`);
- `fm-o5`:
  909.4 s,
  15.2 minutes,
  whose arm passed with `1 passed` in 0.62 s but whose log held none of the fifteen `LOCK` lines,
  because that run started the test binary without libtest's `--nocapture`
  (`fm-o5-guest-lock-arm-direct.log.txt`);
- `fm-o6`:
  983.6 s,
  16.4 minutes,
  its arm green with its fifteen `LOCK` lines in 0.61 s (`fm-o6-guest-lock-arm-direct.log.txt`).

The four range 3.4 minutes,
and the `gb` pair differs from the `fm` pair in harness shape as well:
the `fm` rounds have a sampler step and a sampler pull,
about 23 to 27 s together.
So a difference between arms on this route smaller than 3.4 minutes is no finding,
and of the two runs the first version compared (74.2 s apart,
1.2 minutes) neither set the yardstick.

A machine whose step failed early bills for no arm at all:
`fm-o2` billed 798.9 s,
because its round stopped at the unpack after the whole preparation,
and `fm-o3` 134.1 s,
because the provider answered a `GET .../instance` call with a 500 and the recipe stopped
(`fm-o3-guest-build.log.txt`);
each was destroyed by name within seconds of the failure,
which is what the standing yes asks of a run
(`fm-o2-mvm-destroy.log.txt`).
Three machines of that round left no destroy log in the folder,
`fm-s1`,
`fm-o1` and `fm-o4`,
so the folder gives no billed window and no delete wait for them.
What a failed round costs is its billed window until its destroy plus a rerun,
and `fm-o2`'s 798.9 s is that cost for a round that stops at the unpack.

#### The preparation kept

The backend can start a machine from another machine's snapshot,
and the means `mvm` offers for it is `mvm create --from <source>`,
which `ovhClone` runs as four calls:
a snapshot of the running source,
a wait for that snapshot to become a bootable image,
a create that boots the snapshot's image identifier,
and a delete of the snapshot once the clone is made.
The four stand in `package/mvm/cli/src/backend/ovh/`,
read on 2026-11-29 at the commit this revision names at its head:
`createSnapshot` is declared at `api-resources.ts:606`,
`waitForSnapshotReady` at `instances.ts:632`,
`createInstance` takes an `imageId` the schema describes as "a system image or a snapshot" (`api-resources.ts:295`),
`ovhClone` is declared at `lifecycle.ts:399` and deletes its snapshot as its scope exits at `lifecycle.ts:488`.
A clone stands in its source's region and in no other,
because it boots the snapshot that region holds,
and it refuses before it snapshots anything when that region's quota has no room
(`lifecycle.ts:472`).

Measured:
the preparation was made once and kept,
in `fm-s1`,
whose create was 84.1 s and whose preparation was 760.6 s
(`fm-s1-steps-table.txt`),
and the clone was then asked for twice.
Both attempts failed at the same call,
2.2 s after the snapshot was requested:

```text
# fm-k1-step-clone.out: the clone's own line, 2026-11-29T06:35:42Z
mvm: OVHcloud GET /v1/cloud/project/<project>/image/<instance id> answered 404: Object not found
```

```text
# fm-k1b-step-clone.out: the second attempt, 2026-11-29T06:41:50Z
mvm: OVHcloud GET /v1/cloud/project/<project>/image/<instance id> answered 404: Object not found
```

The clone steps themselves took 8.7 and 12.0 s,
and the second attempt made a fresh snapshot,
so it adds nothing about timing.

What is known,
and what is a hypothesis.
Known,
from the committed lines above:
`mvm` asked for a snapshot of `fm-s1` and then read an image identifier
that the provider answered with a 404,
twice,
2.2 s after each request.
Known,
from the source:
that read is inside `waitForSnapshotReady`,
which reads again after a read the provider could not answer and ends at once on a 404,
because `readForWait` repeats only the statuses that say nothing about the image
(`package/mvm/cli/src/backend/ovh/repeatable-reads.ts`);
it gives up at 120 s (`SNAPSHOT_TIMEOUT_MS`) and then tries to boot the image anyway;
`ovhClone` needs a live source and deletes its snapshot as its scope exits;
and `ovhDestroyAll` sweeps every snapshot whose name starts with `mvm-` (`destroy-and-list.ts:141`,
where the test for the prefix is at `destroy-and-list.ts:181`).
Corrected 2026-11-29:
this paragraph said the read "has no answer for a 404 and gives up at 120 s",
which the merge of `cc415896fc` made false;
the part of the sentence that matters to this question is unchanged,
because a 404 still ends the wait at once and is not read as "not listed yet".
Hypothesis,
and nothing here can test it without a call to the provider:
that the 404 means "not listed yet" rather than "never served there".
Also unshown:
whether the project's image list holds its own private snapshots,
which is what would decide whether a create can boot one by name,
because `selectImage` matches the images it is offered by name (`images.ts:278` and its `matchesShorthand`).

So on this project a machine could not be started from a kept snapshot by any command `mvm` has,
and the time from a create's issue to a guest that can run the arm is not measured for that route.
Keeping one needs four pieces of work,
not the one the first version named:

1. a read of the snapshot image that treats a 404 as "not listed yet" and keeps asking;
2. a wait that fits a 50 GB image,
   where today's gives up at 120 s;
3. a command that snapshots and keeps the snapshot,
   which nothing runs,
   because `ovhClone` deletes it as its scope exits;
4. an exemption for that snapshot from `destroy --all`'s sweep of every `mvm-` snapshot.

That is work,
and the defect in the read is the first piece,
not the whole of it.
The provider's own billing guide prices what keeping one would cost,
quoted here as this page has quoted it since the first read of this question:
"Both snapshots and images of instances (excluding the catalogue of images supplied by OVHcloud) are billed at a flat
rate per GB per month,
regardless of the original instance and image type"
(`https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing`).
The rate itself is in no record this round read,
and neither is the billing period:
the quotation states a rate per month and not whether a commenced month is charged as a whole.
The record holds a dated text fragment for that question about an instance's monthly price
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
the billing passage,
whose quoted text is "each commenced month is billed"),
and none about a snapshot.

The other way to keep a preparation is to keep the machine,
and it was measured,
because it is what a round can do today without a change to `mvm`.
`fm-s1` was prepared and left running,
and a round ran on it with no create and no preparation:

- the source push:
  14.7 s;
- the crate build inside it at one job:
  1,062.3 s (the guest's `cargo` reads `16m 57s`);
- the pool,
  the arm and the pull of its log:
  6.1 s,
  6.9 s and 7.3 s;
- the sampler's pull:
  11.6 s;
- the round's clock from its first step to its last:
  1,110.3 s,
  or 18.5 minutes
  (`fm-s1-steps-table.txt`,
  whose later steps are that round).

The arm passed with its fifteen `LOCK` lines in 0.58 s (`fm-s1-lock-arm.log.txt`).
What the kept state costs to keep is the machine's own hour,
CA$0.097985 on `b3-8-flex` and CA$0.179685 on `b3-16-flex`,
which is CA$2.35 and CA$4.31 a day for as long as it stands;
and what it costs to make again,
when the recipe's preparation changes,
is one create and one preparation,
844.8 s measured on `fm-s1`,
plus whatever the change itself costs.
A machine kept alive holds one place in the region it stands in,
which is one of the three of the small size in each region other than Canada's,
and two of the ten large places if it is a `b3-16-flex` machine,
and it is nothing a clone copies to another region,
which is the bound priced under "What each size delivers for one round and for a full quota".

#### A larger size, building inside at more jobs

The named size is two virtual CPUs,
and the build is the step that wants more of them,
so the same in-guest build ran on the next flexible size up,
`b3-16-flex` (4 vCPUs,
16000 MiB of memory,
50 GB of disk,
CA$0.179685 an hour),
in `fm-l1`,
at four jobs.

The job count is derived from the size,
not chosen:
the one-job build's own peak on `b3-8-flex`,
from `fm-i1-memory-peaks.txt`,
was `AnonPages` 2,646,952 kB (2.52 GiB),
a reserve of 2.0 GiB is left for the rest of the guest and the page cache `MemAvailable` counts,
and the machine's 15,989,964 kB of `MemTotal` (15.25 GiB) therefore holds five jobs,
which its four virtual CPUs cap at four.
So this arm builds at `--jobs 4`,
and it is the only inside build measured at four jobs.

Measured (`fm-l1-steps-table.txt`,
one run):

- the create:
  90.7 s;
- the preparation:
  411.3 s,
  against 758.3 and 765.5 s on two cores;
- the source push:
  9.4 s;
- the crate build:
  354.5 s (the guest's `cargo` reads `5m 02s`),
  against 1,045.4 and 1,056.2 s on two cores at one job;
- the pool,
  the arm,
  the pull and the destroy:
  8.3 s,
  8.3 s,
  6.3 s and 31.3 s;
- the billed window:
  892.7 s,
  or 14.9 minutes,
  which is CA$0.0446 at that size's hour.

The guest's own samples put the build's peak at `AnonPages` 3,028,992 kB (2.89 GiB),
its `MemAvailable` never below 12,423,556 kB (11.85 GiB),
and its swap never written to:
73 samples fall in the build window,
the first has no swap file yet,
and no sample after it has `SwapFree` below `SwapTotal`
(`fm-l1-memory-peaks.txt`).
Four jobs therefore hold 0.36 GiB more than one job did and leave 11.85 GiB free,
so on this size the job count was capped by the virtual CPUs and not by memory;
whether a fifth job would help is not measured,
and the two heavier drivers' builds would not fit four `rustc`s of 7.0 GiB in this machine at all.
The arm passed with its fifteen `LOCK` lines (`fm-l1-lock-arm.log.txt`).

#### The container build at more jobs

Every build below is the same target from the same snapshot of the same commit
(`build --release --test native_binary --locked --features test-only-switches`,
at `/opt/git-policy-cli-lock`),
one build at a time,
each in its own `podman run` inside its own `systemd-run --user --scope --slice=agent-work.slice`,
and the container's own `memory.peak` is what is read.
A round asks for these with `--cpus 2` at one and two jobs and `--cpus 4` at four,
and its `--memory` is 10 to 12 GB.

The one-job builds are the control,
and the folder holds the logs of three:

- `fm-o6`'s round:
  590.2 s whole,
  the compiler 9m 19s,
  `memory.peak` 4,957,380,608 bytes (4.62 GiB);
- `container-build-lock-1-job-pair`:
  608.9 s whole,
  the compiler 9m 36s,
  4,834,955,264 bytes (4.50 GiB),
  started at a load average of 2.75
  (`container-build-lock-1-job-pair-host-load-before.txt`);
- `fm-o5`'s round:
  633.8 s whole,
  the compiler 9m 55s,
  3,759,198,208 bytes (3.50 GiB).

Three further one-job builds of the same shape ran in that round,
and their own logs are not in the folder,
so this part states no figure from them.
The three committed runs spread 43.6 s,
and the only load reading beside a one-job build is the pair's,
2.75;
the folder holds no reading of the load any of them ended at.

Two job counts above one were measured,
each one run:

- two jobs:
  368.2 s whole,
  the compiler `5m 36s`,
  `memory.peak` 5,059,440,640 bytes (4.71 GiB),
  started at a load average of 2.50 (`container-build-lock-2-jobs-container-build.log.txt`);
- four jobs:
  232.6 s whole,
  the compiler `3m 19s`,
  `memory.peak` 5,339,062,272 bytes (4.97 GiB),
  at a load average of 1.31 (`container-build-lock-4-jobs-container-build.log.txt`).

The narrowest comparison is the pair in one window:
608.9 s at one job against 368.2 s at two,
their builds started at 05:22:11Z and 05:13:27Z,
nine minutes apart,
a ratio of 0.60,
at load averages of 2.75 and 2.50;
and four jobs take 232.6 s of the same window,
a ratio of 0.38,
at 1.31.
The gap between one job and two is 240.7 s,
which is 5.5 times the 43.6 s spread of the three committed one-job runs of this round,
and the gap between one job and four is 376.2 s.
What the arms do not separate is load from job count:
the three one-job runs' own spread comes from this machine's other rounds,
so the pair run in one window is the figure to trust and the single runs beside it are context.
No arm measured a second build beside the first,
and none ran two builds at once.
This host has 32 processors (`nproc --all`) and 61.7 GiB of memory,
with 21.6 to 23.1 GiB available before each build (the same `*-host-load-before.txt` files),
so one round's build takes 4 processors and about 5 GiB for 233 to 633 s;
a set of builds issued together is what the night of 2026-11-27 holds,
when fourteen rounds started together and "23 build scopes ended `oom-kill` between 22:34 and 23:20"
(`doc/handover/questions-for-the-owner.md`,
the night's record),
and a killed build costs a round its billed minutes until its destroy and a rerun.

Each `fm` steps table also begins with a `gate` step of 4.0 to 8.2 s.
What that step checks is not read by this round,
so this part says nothing about a shut gate.

#### One build for every driver

One build for every driver is the wider target set the section names,
`--release --tests --bins --features test-only-switches` and the debug `--tests` build one driver needs,
made in one container at four jobs,
with the lock driver's narrowed build as its control in the same window.

The narrowed build:
232.6 s whole,
`memory.peak` 4.97 GiB,
two executables,
and a 20,544,814-byte artifacts tarball.

The wider build (`container-build-wide-4-jobs-container-build.log.txt`):

- the container's whole run:
  516.5 s;
- the release tests and bins:
  `cargo` reads `5m 11s`,
  from 05:42:56Z to 05:48:08Z;
- the debug library tests:
  `cargo` reads `2m 43s`,
  from 05:48:08Z to 05:50:52Z;
- `memory.peak`:
  10,310,918,144 bytes (9.60 GiB),
  1.93 times the narrowed build's 4.97 GiB and above the 8 GiB a `b3-8-flex` machine holds;
- the executables:
  six,
  in both profiles,
  against the narrowed build's two;
- the artifacts tarball:
  130,564,120 bytes,
  6.36 times the narrowed pair's,
  which a round would push into its guest at the rate the section measured for 35,041,511 bytes,
  13.2 s.

So one build for every driver costs 2.22 times the narrowed build's wall time and 1.93 times its peak,
and 6.36 times its push,
which is the price of the owner's "once per commit" in this section's shape.
It gives up each driver's narrowed target as well:
the narrowed build is what fits a small machine as a guest build,
and this wider set is the one measured at 7.29 GiB inside a guest
(the section's 2026-11-26 cell).

#### The combinations the measured parts make

Each combination below adds the steps its own arms measured,
and each is marked as computed because no arm ran it end to end.
A round's window is the create,
the preparation,
the pushes,
the wait for a build that outlasts them,
the tail steps and the delete's own wait,
and the delete's wait is that of the machine's own size in the runs that measured it,
15.6 to 22.1 s.

- The outside build at four jobs on `b3-8-flex`.
  Computed from `fm-o6`'s steps and the four-job build:
  the 232.6 s build is hidden inside the create and the preparation,
  which took 914.0 s,
  so the round's window is the control's 16.4 minutes and no fewer.
  This is what the job count buys on this size:
  nothing,
  because the preparation already outlasts every build measured here
  (957.4 s from the create's issue to the artifacts push,
  against 608.9 s at one job).
- The inside build at four jobs on `b3-16-flex`,
  kept preparation.
  Not computable:
  the create from a kept snapshot never ran.
- The machine kept alive,
  with the four-job outside build.
  Computed from `fm-s1`'s kept round and `container-build-lock-4-jobs`:
  the 232.6 s build,
  the artifacts push of 6.0 s and the tail measured on `fm-o7` (28.1 s),
  with no create and no delete of a machine of the round's own:
  260.8 s,
  or 4.3 minutes of the round's clock,
  with the kept machine's own hourly charge running underneath it.
  That is a clock from the first step to the last,
  not a billed window,
  and it is not the same measure as the 8.2 minutes beside it.
- The machine kept alive,
  with the inside build at one job:
  measured,
  1,110.3 s,
  or 18.5 minutes (`fm-s1`).
#### Which route takes the fewest minutes for one round and by how much

All of these are one run each,
the size named where it is not `b3-8-flex`,
and each is a billed window beside another in the same hours,
never a ratio to a control run between the arms:

- the inside build at one job,
  `b3-8-flex`:
  32.2 and 32.3 minutes,
  and 29.3 in an earlier round of the same shape (`fm-i1`,
  `fm-i2`,
  `gb-i2`);
- the inside build at four jobs,
  `b3-16-flex`:
  14.9 minutes (`fm-l1`),
  17.3 minutes fewer than `fm-i1`;
- the outside build at one job,
  `b3-8-flex`:
  13.0,
  13.9,
  15.2 and 16.4 minutes (`gb-o7`,
  `gb-r1`,
  `fm-o5`,
  `fm-o6`);
- the outside build at four jobs,
  `b3-16-flex`:
  8.2 minutes (`fm-o7`).

So the route with the fewest minutes for one round of the lock driver's arm,
with no other machine alive in the project,
is the outside build at four jobs on `b3-16-flex`:
8.2 minutes,
21.1 to 24.0 fewer than the inside control on the size rounds name now,
8.2 fewer than the slowest outside window of that route,
and 4.8 to 8.2 fewer than its four committed windows,
which is 1.4 to 2.4 times the 3.4-minute spread of those windows.
Its arm passed with all fifteen `LOCK` lines in 0.48 s (`fm-o7-guest-lock-arm-direct.log.txt`),
its container build took 214.3 s at a 4.87 GiB peak,
and its window holds the create's 73.2 s,
the preparation's 370.8 s,
the two pushes' 16.1 s,
the unpack and the pool's 12.1 s,
the arm's 5.4 s,
the pull's 4.5 s and the destroy's 29.7 s
(`fm-o7-steps-table.txt`).

What it stores for good:
the size each round names,
which is one value in each brief or task command that starts a round,
and the job count in the container's words.
What it gives up:
four of the project's five large-slots against small-slots,
because a `b3-16-flex` machine of 16000 MiB is two of the 44000 MiB a Canadian region holds
and 16000 of the 25000 a region elsewhere holds,
so the project holds ten of them where it holds twenty-nine of the small size;
about 1.8 times the money an hour,
although no figure here weighs money;
the guarantee that a round fits the smallest size;
and,
for a batch of equal rounds,
the order turns with the count alive at once,
which the next part of this section measures.

No recommendation is made among the routes for one round alone.
The first version said this was the route with the fewest minutes by the owner's rule.
It is the route with the fewest minutes for one round,
with nothing else alive.
The owner's rule counts the minutes to build and release features overall,
and most arms that measured this route began in a project with nothing else alive:
the listings before `fm-o5`,
`fm-o6`,
`fm-l1`,
`fm-i2`,
`fm-s1` and `fm-o7` read `no VMs found`.
Corrected 2026-11-29:
two did not,
`gb-o7`,
which began with three other machines listed,
and `gb-i2`,
which began with two,
and `gb-o7`'s window is the fastest of the small size's four.
What a quota full of rounds delivers is a different figure,
it is stated beside the size question,
and there the order is not the same in both states:
the one recommendation this part makes is Question one's option A.

#### What each size delivers for one round and for a full quota

The quota is the memory of the region a create meets,
44000 MiB in Canada today and 25 GB in each of the other eight regions,
and where it is recorded is two places:
the decision record's account of what the size question carried,
`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"The size guest rounds name",
which states the number while saying what five `b3-8-flex` machines fit inside;
and the refusal OVHcloud gave a `b3-8-flex` create:

```text
# gb-o5-outside-lock-quota-refusal.txt: the create OVHcloud refused, 2026-11-28T22:33:48Z
mvm: OVHcloud POST /v1/cloud/project/<project>/instance answered 403: Quota exceeded for ram:
Requested 8000, but already used 40000 of 44000 ram
```

and the decision record says what the choice of `b3-8-flex` was made with beside it:
"five fit inside the quota at once",
and "half the cores,
so each build takes longer than on four",
in `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
its part "The size guest rounds name".
That record also holds what the quota has already cost:
"which held two rounds of 2026-11-28 waiting more than an hour each for room,
while other rounds' machines,
two of them of 16000 MiB,
filled it".
The record's reading of the owner's rule says the rule "does not move the provider's quota",
so the quota stands as it is and the arithmetic is the owner's to weigh.

That quota is one region's,
and since 2026-11-29 it is not the only one.
The owner typed,
while rounds ran:

> For mvm:
> quotas might be becoming a problem on ovh.
> Make mvm use any region.

and the session's reading of it,
with the veto open,
is that a machine `mvm` makes may stand in any region of the one project,
every other bound of the standing yes standing as it was written
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"`mvm` on OVHcloud may make its machines in any region").
The picture that came with the words reads:
Beauharnois (`BHS5`),
4 of 8 servers,
8 of 34 vCPUs and 32 GB of 44 GB of memory in use,
so 12 GB free and one more `b3-8-flex` machine place that day;
and eight more regions,
each with nothing in use of 3 servers,
6 vCPUs and 25 GB of memory.

How many machines may be alive at once was asked of the owner that morning,
and answered:
"The quotas are the bound (Recommended)",
whose text says:
"I and the rounds keep no count of our own;
a create goes to whichever region has room,
and when every region is full the round waits."
It also holds that "up to 29 machines of the usual size could be alive at once"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The provider's quotas bound the rented machines alive at once").
So the standing yes's "at most six alive at once" is replaced by the provider's quota in each region,
and the other bounds stand as they were written.

Which bound binds first is now a question of three numbers and not one:
a region's quota holds instances,
cores and memory,
and a create asks all three before it picks a size
(`package/mvm/cli/src/backend/ovh/room.ts`,
`roomFor` at line 142,
whose own example line 139 is `cores: 6 of 6 used`).
The quota is what `mvm --backend ovh update` reports,
each region's used of its maximum
(`package/mvm/cli/src/backend/ovh/update.ts`).
It was read at 2026-11-30T00:31:32Z by the coordinating session,
which got:
the first region holds 8 instances,
34 cores and 44000 MB of memory,
and each of the other eight holds 3 instances,
6 cores and 25000 MB.
This round did not read it again,
because a read of the provider's quota is a call to OVHcloud's API and its brief forbids one;
so those numbers are that reading,
they are the provider's to change,
and `mvm --backend ovh update` is the one command that repeats them.
What they mean for the sizes this part measured:

- in the first region,
  memory binds first for both:
  five `b3-8-flex` machines of 8000 MiB fit in 44000,
  and two `b3-16-flex` ones of 16000 MiB,
  with 8 instances and 34 cores leaving room to spare either way;
- in each of the other eight regions,
  a 2-vCPU machine of 8000 MiB meets all three numbers at once:
  3 instances,
  6 cores and 24000 MB of 25000,
  which is three machines;
- in each of the other eight regions,
  a 4-vCPU machine of 16000 MiB meets the cores first:
  one machine of 4 cores leaves 2 of 6,
  which takes no second,
  and 16000 MB of 25000 leaves 9000,
  which takes no second either,
  so cores and memory bind together at one machine there;
- a size of 8 vCPUs or more cannot stand outside the first region at all,
  because 8 cores is more than the 6 a region holds there;
  whether it fits the first region depends on its memory and on that region's 8 instances.

So the places are unchanged as counts,
29 `b3-8-flex` machines (five in the first region and three in each of the other eight)
and 10 `b3-16-flex` ones (two and one),
but the number that binds is not memory alone,
a bigger machine buys its cores with the whole of a region's quota,
and the bigger sizes a measurement round is running now can stand in one region only.

Where a round's machine lands is one state now.
A create walks the project's instance regions and takes the first whose quota holds it,
merge `01a530cc86` (2026-11-29T13:01:55-05:00),
and `--location` or `MVM_OVH_REGIONS` names regions instead
(`package/mvm/cli/src/backend/ovh/regions.ts`,
`package/mvm/cli/src/backend/ovh/config.ts:121`).
Every window this part measured was measured in Canada,
and every create line in the evidence reads `in BHS5`,
so the Canadian figures are what an arm measured
and the figures across the regions are the same windows carried to the other regions' quotas,
which no round has met.
Side by side,
with that said once for every figure below:

In Canada,
where every window used here was measured:

- `b3-8-flex`,
  8000 MiB,
  five places,
  4000 MiB of the quota left over:
  one round alone takes 16.4 minutes (`fm-o6`),
  15.2 (`fm-o5`),
  13.9 (`gb-r1`) or 13.0 (`gb-o7`);
  at a full quota,
  five machines deliver 0.305 rounds a minute at `fm-o6`'s window,
  0.330 at `fm-o5`'s and 0.384 at `gb-o7`'s,
  which is 18.3,
  19.8 and 23.1 rounds an hour;
  eighteen equal rounds fall into four waves,
  which is 65.6 minutes at `fm-o6`'s window,
  60.9 at `fm-o5`'s,
  55.8 at `gb-r1`'s or 52.1 at `gb-o7`'s;
  a round costs CA$0.0268 or CA$0.0213.
  Corrected 2026-11-29:
  this said "eighteen equal rounds take 59.0 minutes at `fm-o6`'s window or 46.9 at `gb-o7`'s",
  which divided eighteen by a rate and so gave a time below four of the same rounds' own windows,
  and it paired CA$0.0248,
  which is `fm-o5`'s,
  with `gb-o7`.
- `b3-16-flex`,
  16000 MiB,
  two places,
  12000 MiB of the quota left over:
  one round alone takes 8.2 minutes (`fm-o7`);
  at a full quota,
  two machines deliver 0.244 rounds a minute,
  14.7 rounds an hour,
  and eighteen equal rounds fall into nine waves,
  73.7 minutes;
  a round costs CA$0.0245.
- two `b3-16-flex` and one `b3-8-flex`,
  40000 MiB:
  0.305 rounds a minute at `fm-o6`'s window,
  the same as five `b3-8-flex` machines at that window,
  and 0.321 at `gb-o7`'s against the five small machines' 0.384,
  and 0.310 at `fm-o5`'s against their 0.330.
  Corrected 2026-11-29:
  this said the mixed house was "the same as five `b3-8-flex` machines" without saying that it is so at one window only.

Two further facts bound the Canadian arithmetic.
A `b3-16-flex` create is refused in Canada while more than 28000 MiB of that region's quota is in use,
so four `b3-8-flex` machines alive there block it;
and the 4000 MiB a full Canadian quota leaves takes no machine of either size.

Across the regions together,
where a create lands today,
with each region's own quota as the only bound and the Canadian windows carried to the other eight:

- `b3-8-flex`,
  8000 MiB,
  29 places over the nine regions:
  at a full house,
  1.769 rounds a minute at `fm-o6`'s window,
  1.913 at `fm-o5`'s and 2.228 at `gb-o7`'s,
  which is 106.1,
  114.8 and 133.7 rounds an hour;
  eighteen equal rounds fit in the twenty-nine places and take one wave,
  16.4 minutes at `fm-o6`'s window,
  15.2 or 13.0;
  a round costs CA$0.0268 or CA$0.0213.
  Corrected 2026-11-29:
  this said 10.2,
  9.4 or 8.1 minutes,
  which is below one round's own window.
- `b3-16-flex`,
  16000 MiB,
  10 places over the nine regions:
  at a full house,
  1.222 rounds a minute at `fm-o7`'s window,
  73.3 rounds an hour;
  eighteen equal rounds fall into two waves,
  16.4 minutes;
  a round costs CA$0.0245.
- one `b3-16-flex` and one `b3-8-flex` in each of the nine regions,
  24000 MiB and 6 vCPUs a region:
  1.649 rounds a minute at `fm-o6`'s window against 1.769 for twenty-nine small machines,
  and 1.791 at `gb-o7`'s against 2.228.
  This is the house option B of Question two names,
  and it is closer to twenty-nine small machines than ten large ones are,
  and short of both.

So the two sizes do not order the same way in every load,
and what decides the order is how many rounds are alive at once.
In whole waves,
across the regions,
with every batch a batch of equal rounds started together:

- one to ten rounds:
  the large size takes one wave of 8.2 minutes and is ahead of the small size's one wave of 13.0 to 16.4 by 4.8 to 8.2 minutes;
- eleven to twenty:
  the large size takes two waves,
  16.4 minutes,
  and the small size one of 13.0 to 16.4,
  so the two tie at `fm-o6`'s window and the small size is ahead by up to 3.4,
  which is the part's own yardstick,
  below which a difference between arms is no finding;
- twenty-one to twenty-nine:
  the large size takes three waves,
  24.6 minutes,
  and the small size one,
  so the small size is ahead by 8.2 to 11.6 minutes.

In Canada the order alternates with the count the same way,
and this part states no single order for it.
For one round alone `b3-16-flex` saves 4.8 to 8.2 minutes and leaves the machine's memory-time per round where it was
(130,960 MiB-minutes at `fm-o7`'s window against 131,147 at `fm-o6`'s).
For a queue that never empties,
`b3-8-flex` finishes 1.25 to 1.57 times as many rounds a minute in Canada
and 1.45 to 1.82 times as many across the regions (1.769 to 2.228 against 1.222),
because 8 GB packs three times into a region of 25 GB where 16 GB packs once,
so the project's memory holds 29 small machines and 10 large ones.
Which of the two the owner's rule asks for turns on whether rounds queue at the quota.
The demand on record is four machines alive on the morning of 2026-11-29,
five at the refusal of 2026-11-28,
and two rounds of that day that waited more than an hour each for room,
all of which sit in the band where the large size delivers the fewer minutes;
and the fourteen rounds that started within five minutes of each other on the night of 2026-11-27 were local guests,
which shows rounds wanted at once and not rented machines.
The count of rounds that waited for room in a recent day is owed as evidence,
under "What is still unmeasured and the run that would settle each",
and it is what ends Question two's hold.
Every figure above is arithmetic on a window this part states and a count of places,
so a reader can check each one against the tables here,
without anything this round did not commit.

#### The bounds that keep a faster route out of reach

Two routes are faster than the measured one on paper and neither is crossed here.
The first is kept out by a bound of the standing yes and is the owner's to change;
the second is kept out by work of this repository's and by a bound of the standing yes that the owner has not yet read.

- The machine kept alive,
  with the outside build at four jobs:
  4.3 minutes of a round's clock,
  computed under "The combinations the measured parts make",
  which is 3.8 fewer than the fastest route an arm ran,
  `fm-o7`'s 8.2-minute billed window,
  and 8.7 to 12.1 fewer than the four committed windows of the small size.
  Corrected 2026-11-29:
  this said "3.9 minutes fewer than the fastest route an arm ran",
  which subtracts a clock from a billed window;
  measured like for like from the first step to the last,
  `fm-o7`'s round is 557.5 s,
  or 9.3 minutes,
  so the gap is 5.0 minutes against a window of 8.2 and 4.9 against a clock of 9.3.
  What keeps it out of reach is the standing yes itself:
  "only machines named `mvm-*` in the one project",
  "each deleted by the run that made it",
  and its own duty,
  "I list the project's machines and delete leftovers when a round ends and before I end a turn"
  (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  "A standing yes for billed runs,
  2026-11-28").
  A kept machine is not deleted by the run that made it,
  and it holds one place in the region it stands in,
  which is one of three of the small size in each region other than Canada's
  and one of two of the large size in Canada
  (see "What each size delivers for one round and for a full quota").
  The count of machines is no longer the owner's to keep,
  since the quotas are the bound;
  what the deletion bound keeps out is a machine that outlives the round that made it.
- The preparation kept as a snapshot at the provider:
  no reading of the create from a kept snapshot exists,
  so the only figures are floors.
  `fm-o7`'s window is 491.1 s and its preparation is 370.8 s of it.
  With the preparation gone the build is no longer hidden behind it,
  so a round issuing its create alongside its build bills 205.0 s,
  or 3.4 minutes,
  and 220.2 s with the sampler's pull;
  and on the clock from the build's issue the same round takes 260.2 s,
  or 4.3 minutes,
  which is the kept machine's own 4.3 by coincidence and not by the same sum:
  the kept machine's 4.3 is a round with no create and no delete,
  and the snapshot's 4.3 is a round whose create boots a copied image.
  2.0 minutes is reachable only by issuing the create late,
  when the build is nearly done,
  which lengthens the clock to about the same 4.6 minutes.
  What keeps it out of reach is the four pieces of work named under "The preparation kept",
  and then the standing yes's "hourly billing and never monthly",
  which the provider's guide sets against a snapshot whose rate is stated per GB per month,
  though whether a commenced month is charged as a whole for a snapshot is in no record this round read.
  What such a route would remove from each round is the preparation,
  370.8 s on `b3-16-flex` and 671.3 to 833.8 s on `b3-8-flex`,
  and what it would add is the build's own 214.3 s no longer hidden.

The snapshot's floor is also conditional on a first boot from a copied image costing what the catalogue's create costs,
which nothing measured,
and on a clone of `fm-s1` being made at a size nothing names:
`fm-s1` is a `b3-8-flex` machine,
and a clone that names no size takes the default floors of 4 vCPUs and 8 GiB
(`package/mvm/cli/src/backend/size-request.ts`),
which no committed listing shows it being made on.

#### What is still unmeasured and the run that would settle each

- Rounds a minute at a full quota.
  The figures under "What each size delivers for one round and for a full quota" are computed
  from windows measured with at most five machines alive,
  in Canada,
  by the lock driver's arm,
  and the count of rounds that waited for room in a recent day is in no record this round read.
  No round has yet met a region's quota other than Canada's,
  although a create now walks to one,
  and the windows across the regions are the Canadian ones carried to the other regions' memory.
  What would settle it:
  one day of the rounds' own create logs,
  read for the time each round waited for room,
  or one batch of five rounds of `fm-o6`'s shape started together inside the 44000 MiB quota,
  with each round's create and its wait logged.
- A second and third run of `fm-o7`'s shape,
  each alternating in the same hours with a round of `fm-o6`'s shape.
  The best route is one run,
  and its gain is 4.8 to 8.2 minutes against windows that did not alternate with it.
- A batch of rounds at the quota that is not all of one size,
  which is the house Question two's option B names:
  one large and one small machine fit each of the eight regions other than Canada's,
  and no round has run two sizes at once.
- A four-job build of the CachyOS image the resolver picks,
  with `cargo-zigbuild` targeting the guest's glibc.
  The only two CachyOS builds of this target are at one job,
  782 s and 836.5 s,
  and every window in this part was measured with `ubuntu:24.04`,
  which `doc/decision/container-base-distro.md` does not name for containers this repository builds.
  What would settle it:
  one four-job build of that image,
  timed whole and with its container's `memory.peak`,
  beside a four-job Ubuntu build in the same hours.
- A two-job round on `b3-16-flex`:
  the computed slack is 109.9 s against 263.7 s at four jobs,
  and whether two jobs keep the build hidden is what decides the helper's job count.
- The forced act's outside build at four jobs,
  with its wall time and its peak.
  Its one-job container build took 1,128 s and peaked at 7.48 GiB,
  which is 18m 09s against the lock driver's 9m 19s and 2.9 GiB more,
  and no round ran it outside at any job count.
- One round of a heavier driver on `b3-16-flex`,
  inside or outside:
  the two heavier drivers' in-guest builds reached `AnonPages` 6.59 and 6.67 GiB at one job,
  and a machine of 15.25 GiB holds two `rustc`s of 7.0 GiB and not four.
- An end-to-end round on a kept machine with the outside build,
  which is computed at 4.3 minutes and never ran.
- A timed clone after the four pieces of work under "The preparation kept",
  being what a create from a kept snapshot costs.
- The preparation by part.
  It is 370.8 s of the winning window and the outside arm uses no compiler from the guest,
  so which parts of it a pushed-binary round needs is unmeasured work that needs no bound changed.
- A build at more than four jobs,
  and a machine larger than `b3-16-flex`:
  four jobs left 11.85 GiB free on that size,
  so the job count was capped by the virtual CPUs and not by memory.
- The wider target set as a guest build:
  its 9.60 GiB container peak is above the 7.29 GiB the same set was measured at inside a guest,
  and no `b3-16-flex` machine ran it.
- What a kept machine's idle hours do to the quota's arithmetic across a day of rounds.
- The money any of these routes costs,
  beyond the hourly prices and the per-round figures quoted:
  the owner's rule puts time first and rented money does not weigh against it.

#### The decisions that already bind these options

Each line below is quoted from its file,
and the file and line are named so a reader can check it;
the script that checked every one of them against its file is described in this revision's report.
No `SPEC.md` bears on any option here:
`package/mvm/` holds none.
The binding rules are records of this project and one rule of `AGENTS.md`.

##### The owner's rule, which every option answers to

`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
line 2305:

> Wherever results in fewest total minutes overall to build and release features.

and line 2306:

> Budget on OVH Cloud is no constraint.

No option amends it.
It is why every ranking here is in minutes and why money is a cost stated rather than a reason.
The session's reading of it,
which the owner may correct,
is at line 2327:
"and it does not move the provider's quota."
So no option here may assume a larger quota.

##### The same record's correction, which binds every rank in this part

Line 2348:

> That is a criterion applied and not a design accepted.

and line 2352:
"so no helper and no driver change is built until the owner accepts the measured design through a question."
No option amends it:
it is why Question one is a question and why nothing is built before its answer.

##### The four choices Question one's text names

The same record,
lines 2373 to 2375:

> They are not decided.
> They go to the owner with the measured design,
> each with what the session proposes

This binds Question one's shape:
a yes to it covers those four because its own text names them.
No option amends the sentence;
the handover's older "picks with the veto open" is the wording that gives way.

##### The standing yes for billed runs

`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"A standing yes for billed runs,
2026-11-28" holds,
at lines 328 to 333:

> - only machines named `mvm-*` in the one project,
> - hourly billing and never monthly,
> - each deleted by the run that made it,
> - at most six alive at once,
> - and I list the project's machines and delete leftovers when a round ends and before I end a turn.

Each option's relation to these:

- the names and the listing duty stand for every option in this part;
- "hourly billing and never monthly" is amended by Question four's option B and by no other;
- "each deleted by the run that made it" is amended by Question three's option B and by no other;
- "at most six alive at once" is already replaced,
  by the record of 2026-11-29 named below,
  so no option amends it.

##### The provider's quota as the bound

`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The provider's quotas bound the rented machines alive at once",
lines 347 to 351:

> I and the rounds keep no count of our own;
> a create goes to whichever region has room,
> and when every region is full the round waits.

> up to 29 machines of the usual size could be alive at once.

No option amends it,
and every count of places in this part rests on it.
Its companion,
line 301,
is "a machine `mvm` makes may stand in any region of the one project.",
which no option amends either,
and which Question four's option B is limited by:
a clone stands in its source's region and in no other.

##### The size guest rounds name

`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"The size guest rounds name",
line 645 chosen and line 648 its text:

> The owner chose "b3-8-flex (Recommended)":

> every guest round's brief names `b3-8-flex`:

and its closing sentence,
"A round whose arm does not fit says so and takes the next flexible size up.".
Question two's option A and its option D keep it,
option B amends the size it names,
and option C keeps it and rests on the closing sentence.
The quota that answer rested on,
line 653,
is "five fit inside the quota at once.",
which is the Canadian region's count and no longer the project's.

##### The container's base image

`doc/decision/container-base-distro.md`,
line 5:

> Containers this repo builds start from the newest CachyOS image the building host's CPU can run,
> always on the `latest` tag:

and line 35:

> Base images carry no version tag and no digest;

with `AGENTS.md` rule `BXD` at line 1535 sending every container to that image.
Question one's options name the CachyOS image,
so a yes to any of them amends nothing here;
naming `ubuntu:24.04` instead,
as every measured window did,
would be an exception to this decision,
and the read's point was that the option's text must say so rather than leave it to the helper's implementation.
The record's own pick for this build,
at lines 2387 to 2391 of the 2026-11-28 record,
is CachyOS with `cargo-zigbuild`,
"because `doc/decision/container-base-distro.md` decides the base and that route needs no exception to it".

#### The four questions for the owner

No question is put now:
Question one was put on 2026-11-29 and returned a correction of its options,
so it is asked again after the measurements the owner named,
and the other three are held,
for the reasons at the head of this part under "The order the questions are answered in".
Each question stands here in the form it would be put in.
Each question stands alone:
a reader who has read nothing else should be able to answer it,
so each says what a round is,
names the arm it measures,
and describes each example by what that round did and when.
Each option says how it works,
what it stores or changes for good,
what it gives up,
and gives an example from this project's own rounds.
Each is then ranked,
with the reason for every adjacent pair in minutes or rounds delivered,
and money and effort to build stated as costs rather than as reasons.

#### Question one: are a guest round's test binaries built outside the guest

What a round is,
in this question.
One run of one driver's `mise` task:
it makes one OVHcloud machine,
prepares it by building OpenZFS and installing Rust and `cargo-nextest` in it,
pushes the source in,
gets the Rust test binaries by one of the two routes below,
runs the lock driver's arm in the machine,
pulls its logs and destroys the machine.
The lock driver is `managed-git-lock-guest`,
and its arm is one test of 1,397 (the log reads `1396 filtered out`).
A round's minutes,
here and everywhere in this part,
are the machine's billed window.

What is asked,
and what came back when it was put.
Today all eighteen drivers under `package/git-policy/cli/e2e/` compile their Rust test binaries
inside the rented machine;
on the size rounds name now that costs a round 29.3 to 32.3 minutes (`gb-i2`,
`fm-i1`,
`fm-i2`).
The other way compiles the same binaries in a container on this machine,
while the machine is created and prepared,
and pushes them in;
measured in four rounds on the same size,
one of them the lock driver's,
that costs 13.0 to 16.4 minutes
(`gb-o7`,
`gb-r1`,
`fm-o5`,
`fm-o6`),
and 8.2 minutes on the larger size in one round (`fm-o7`).
Which of the two builds a round's binaries is the question,
and it is the one that blocks work,
because the record says
"so no helper and no driver change is built until the owner accepts the measured design through a question".

The question was put on 2026-11-29 and the owner answered with a correction of its options,
quoted at the head of this part:
"What gives?
You didn't even try allocating bigger machines on OVH,
and \"fewest total minutes ... features\" implied penalizing non-concurrency."
So nothing was chosen.
This question is withdrawn until the measurements above are in,
and this part asks the owner nothing about it meanwhile.
The options below are what it will offer then,
with the correction's two conditions met:
a bigger rented machine is among them,
no way is ranked for moving drivers in turn,
and a wait is stated as a cost.
None of them is put while the rounds beside this one are running,
and nothing of theirs is claimed here.

What a wait costs,
and why it is a figure this part does not have.
A round that finds every region full waits,
which the owner's quota answer of 2026-11-29 makes the bound,
and none of the four measured windows was measured with a round waiting.
A bigger machine takes more of a region's memory and so leaves fewer places:
`b3-16-flex` is 16000 MiB where `b3-8-flex` is 8000,
so the project holds 10 places of the large size against 29 of the small one,
and a size of twice the large one's memory,
32000 MiB,
fits one place in Canada's 44000 MiB and none at all in a region of 25 GB.
Fewer places with the same rounds wanted is more waiting,
which the rule counts as minutes and this part cannot yet price.
So a ranking here is a ranking of the minutes measured,
and the owner's correction is right that it is not yet the full rule.

A yes also settles four choices,
which this question names so that the yes covers them.
The record of 2026-11-28 says of exactly these four:
"They are not decided.
They go to the owner with the measured design,
each with what the session proposes",
and this question is that asking.
The four,
with what the session proposes:

- how an arm starts:
  the pushed test binary is started directly,
  with the driver's own variables,
  its test name as libtest's one substring filter,
  and its own marker checks after it.
  It is the only shape that has run:
  three arms,
  `gb-o1`,
  `gb-o7` and `gb-r1`.
- how many builds a commit pays for:
  one for each driver,
  since the owner's correction counts a driver moved in turn against the rule,
  and the wider build that serves every driver stays among what a round has timed (516.5 s,
  9.60 GiB).
- where the build code lives:
  one shared helper in `package/git-policy/cli/bin/`,
  called by each driver's build step with its crate path and its cargo words.
- which image builds,
  which is the one of the four that bears on the minutes,
  and is stated next.

The image,
and what it departs from.
Every container build behind this part's windows used `docker.io/library/ubuntu:24.04`,
which ten files of the evidence folder print,
against the two CachyOS builds that print their own image.
`doc/decision/container-base-distro.md` decides otherwise for containers this repository builds:
"Containers this repo builds start from the newest CachyOS image the building host's CPU can run,
always on the `latest` tag",
and "Base images carry no version tag and no digest".
The record's own pick for this build is therefore CachyOS with `cargo-zigbuild` targeting the guest's glibc,
which needs no exception to that rule.
Two CachyOS builds of the same target exist,
both at one job:
the stand-alone one,
whose build ran from 00:13:15 to 00:26:17 on 2026-11-29 (782 s,
`cargo` reading `12m 57s`),
and the one inside `gb-r1`,
836.5 s whole,
with peaks of 3.17 GiB and 3.12 GiB against the Ubuntu four-job build's 4.97 GiB.
No CachyOS build at four jobs exists,
so no window on `b3-16-flex` was measured with the image the rule names.
What keeps that from changing the minutes is the hiding:
the build runs while the machine is created and prepared,
which took 914.0 s in `fm-o6` and 957.4 s from the create's issue to the artifacts push,
and even the longest measured CachyOS build,
836.5 s,
fits inside the first by 77.5 s.
So a four-job CachyOS build is owed as a run before its own minutes are claimed,
and it is not owned as a factor in the window while the build stays hidden.

What this question replaces,
and what becomes of the section's other questions.
It replaces the first question of the earlier section "The questions for the owner",
which also carried four others.
Those four are the four choices above;
the record says they "go to the owner with the measured design,
each with what the session proposes",
and that wording stands.
The handover entry's older "picks with the veto open" is superseded by the record's,
and correcting that entry is named as work under "The work this part hands to the repository".
The page's own summary of this document,
in its second section,
still recommends the outside route "for every arm whose subject is not the build",
and it still says five questions go to the owner.
That summary is outside this part,
so this revision leaves it,
neither repeats nor relies on it,
and names replacing it in its own report as work for the coordinating session.

- Option A,
  outside for every driver at once,
  each with its own narrowed build (recommended on the minutes measured).
  How:
  a helper issues `podman run --cpus 4` on this machine when the round issues its create,
  builds that driver's own narrowed target in the CachyOS image the resolver picks,
  with `cargo-zigbuild` targeting the guest's glibc,
  packs the executables cargo reported,
  and the round pushes the artifacts and starts the arm from the pushed binary;
  all eighteen drivers call it,
  each for its own target,
  from the same commit.
  Stores for good:
  eighteen call sites,
  one container build a driver a commit on this machine,
  one image constant,
  one helper,
  one arm step changed in each driver,
  and the four choices above.
  Gives up:
  the guest's own build of the target each arm runs;
  the evidence for seventeen of the eighteen drivers,
  whose outside builds no round has run at any job count;
  this machine's four processors and about 5 GiB for 214.3 to 836.5 s for each build a round issues
  (4.97 GiB at the four-job build of 214.3 to 232.6 s,
  3.12 to 3.50 GiB at the one-job builds of 590.2 to 633.8 s);
  and the image the measured windows used.
  Example:
  `fm-o6`,
  the lock driver's arm on `b3-8-flex`,
  billed 16.4 minutes against `gb-i2`'s 29.3 on the same size in an earlier round,
  its arm green in 0.61 s with its fifteen `LOCK` lines;
  and `gb-r1`,
  whose build took 836.5 s and which waited 81 ms for it,
  shows what a build longer than the create and the preparation costs:
  the round pays the overrun and no more.

- Option B,
  a bigger rented machine,
  with the build inside it.
  How:
  the round names the next size up in its brief,
  as the measuring round's arms did,
  and the extra virtual CPUs go into the guest's own build at more jobs.
  What it buys is measured at one size:
  `fm-l1`,
  a `b3-16-flex` round building inside at four jobs,
  took 14.9 minutes,
  which is 17.3 to 17.4 fewer than `fm-i1`'s and `fm-i2`'s 32.2 and 32.3 on the small size,
  and 17.3 of those minutes are the guest's build and the halved preparation
  (411.3 s against 758.3 and 765.5 s).
  Sizes above `b3-16-flex` were never tried,
  which is the owner's correction's first point.
  Stores for good:
  one value in each brief or task command,
  and the job count derived from the size.
  Gives up:
  the places a bigger machine takes,
  which is the wait the correction counts:
  10 places of the large size against 29 of the small,
  and four of a size twice as large again;
  and the measured figures for any size above `b3-16-flex` and any job count above four.
  Example:
  `fm-l1`,
  14.9 minutes,
  the one inside round measured at four jobs,
  and `fm-o7`,
  8.2 minutes,
  the outside build on the same size.

- Option C,
  outside for one driver at a time,
  the lock driver first.
  This is the way the question offered first,
  and it is set down here as struck out rather than as an option to pick:
  the owner's words above name its serial order.
  How:
  the same helper as option A,
  called by the lock driver alone.
  Stores for good:
  the lock driver's call site and one helper,
  and each other driver keeps whichever route it has.
  Gives up:
  the minutes for the other seventeen drivers for as long as they are untimed,
  and the turn itself is a cost in minutes,
  which the section on a serial order states.
  Example:
  `fm-o6`'s 16.4 minutes against `gb-i2`'s 29.3,
  as in option A.

- Option D,
  outside for every driver at once through one wider build.
  How:
  the same helper,
  called from all eighteen drivers,
  building `--release --tests --bins --features test-only-switches` and the debug `--tests` build
  in one container at four jobs.
  Stores for good:
  eighteen call sites,
  both profiles from one build,
  130,564,120 bytes of artifacts a commit,
  and one crate path every driver moves to.
  Gives up:
  each driver's narrowed target;
  2.22 times the narrowed build's wall time (516.5 s against 232.6 s);
  9.60 GiB of this machine at the build's peak,
  above what a `b3-8-flex` guest holds;
  6.36 times the artifacts to push;
  and the evidence that any guest runs that set:
  no guest has run it at any job count.
  Example:
  the wider build ran once,
  516.5 s,
  six executables in both profiles.

- Option E,
  keep building inside,
  on the size rounds name now.
  How:
  nothing changes;
  each guest compiles its own target behind a 6 GiB swap file.
  Stores for good:
  nothing.
  Gives up:
  15.8 to 17.1 minutes a round for the pairs measured in the same hours
  (32.2 against 16.4,
  and 32.3 against 15.2),
  and 16.3 for the pair measured in an earlier round (29.3 against 13.0);
  it keeps the preparation as the only step worth shortening.
  Example:
  `fm-i1` and `fm-i2`,
  32.2 and 32.3 minutes.

Ranking on the minutes measured:
A > B > D > E,
and no way ranked for a serial order.
A ranks first because it delivers 15.8 to 17.1 fewer minutes a round for the driver measured,
and it asks for every driver in one change rather than in turn;
for the seventeen unmeasured drivers it delivers what E delivers until each is timed.
B ranks second because it delivers 17.3 to 17.4 fewer minutes a round on the size it was measured at,
with no container build at all,
and its unmeasured part is the sizes above `b3-16-flex`;
it stands below A because its figures are one round on one size
and because it spends the places that make rounds wait,
which this part cannot yet price.
D ranks below B because what D delivers beyond the lock driver is unmeasured,
no guest having run its wider set,
and because it takes 9.60 GiB of this machine and 2.22 times the wall time where A takes each driver's own narrowed build.
E ranks last because it delivers none of the minutes any of the other three delivers.
The way that moves one driver at a time is not in the ranking.
It is what the question offered first and what the owner struck out:
it delivers A's minutes for the lock driver and nothing for the other seventeen until each is timed,
and its serial order is itself a cost,
which the section on that cost states in minutes.
That the ranking is not the rule's ranking is the correction's own point,
and what makes it the rule's is named in the order at the head of this part:
a round on each bigger size,
every driver timed at once,
a rented build machine timed,
and a wait priced.
No value of that ranking is put to the owner before those runs return.

#### Question two: what size may a guest round name

Held until the count of rounds alive at once is read from a day of the rounds' own create logs.
It is repaired here as the second read asked,
and it blocks no work:
rounds keep naming `b3-8-flex` meanwhile,
which the owner's answer of 2026-11-28 already says.

What a round is,
in this question.
One run of one driver's `mise` task,
as in Question one:
one OVHcloud machine,
prepared,
the source pushed in,
the lock driver's arm run in it,
its logs pulled,
the machine destroyed.
Its minutes are the machine's billed window,
read from the round's own `mvm` lines.

What is asked.
A round's brief or task command names its size,
`MVM_OVH_FLAVOR=b3-8-flex mise run ...` today.
The owner answered "b3-8-flex (Recommended)" for that on 2026-11-28,
whose text is:
"every guest round's brief names `b3-8-flex`:
2 vCPUs,
8000 MiB,
50 GB of disk,
about CA$0.098 an hour;
five fit inside the quota at once.
A round whose arm does not fit says so and takes the next flexible size up."
It also left a measuring round's arms free to name larger sizes.
Whether rounds in general may name `b3-16-flex` is the owner's to say,
and the question turns on one thing:
how many rounds are alive at once against how many places a region has for each size.

What each size delivers,
and the premises behind every figure.
A machine holds memory in the region whose quota takes it:
44000 MiB in Canada,
and 25 GB with 6 vCPUs and 3 servers in each of the other eight.
So the project holds 29 `b3-8-flex` places and 10 `b3-16-flex` ones,
five and two of them in Canada.
Every window below was measured in Canada by the lock driver's arm,
one run each,
with at most five machines alive in the project and not one round at a full house;
the figures across the regions are those windows carried to the other regions' quotas,
which no round has met.
The rates are computed from those windows and from the count of places,
and they assume rounds of equal length started together and a queue that refills at once,
each round with its own container build,
on a host with 32 processors and 61.7 GiB,
of which 21.6 to 23.1 GiB were free before each build,
so a full house of 29 builds at once is more than this host holds free.

- one round,
  with nothing else alive,
  across the regions:
  the large size takes 8.2 minutes (`fm-o7`) and the small size 13.0 to 16.4
  (`gb-o7`,
  `gb-r1`,
  `fm-o5`,
  `fm-o6`),
  so the large size is ahead by 4.8 to 8.2 minutes.
- a queue that never empties,
  across the regions:
  the small size delivers 1.769 to 2.228 rounds a minute and the large size 1.222,
  so the small size is ahead by 1.45 to 1.82 times.
- a batch of equal rounds started together,
  across the regions,
  in whole waves:
  up to ten rounds the large size takes one wave of 8.2 minutes and is ahead by 4.8 to 8.2;
  eleven to twenty it takes two waves,
  16.4,
  and the two tie at `fm-o6`'s window with the small size ahead by up to 3.4,
  which is the part's own yardstick;
  twenty-one to twenty-nine it takes three waves,
  24.6,
  and the small size one,
  so the small size is ahead by 8.2 to 11.6.
- the demand on record:
  four machines alive on the morning of 2026-11-29,
  five at the refusal of 2026-11-28,
  and two rounds that waited more than an hour for room that day,
  which all sit where the large size delivers fewer minutes.

- Option A,
  rounds name `b3-8-flex`,
  and an arm that does not fit takes the next flexible size up (recommended,
  for a queue that refills).
  How:
  unchanged from the owner's answer,
  in the owner's own words above.
  Stores for good:
  nothing new.
  Gives up:
  4.8 to 8.2 minutes a round while ten or fewer rounds are alive at once,
  and the 4000 MiB Canada's quota leaves over,
  which takes no machine of either size.
  Example:
  `fm-o6`,
  the lock driver's arm on `b3-8-flex`,
  billed 16.4 minutes,
  and `fm-o5`'s and `gb-o7`'s rounds of the same shape at 15.2 and 13.0.

- Option B,
  a round may name `b3-16-flex`,
  which is the same value as naming it in every round.
  How:
  one value in each brief or task command,
  set to the larger size for every round.
  What that buys is measured:
  the guest's preparation halves on four cores
  (411.3 s in `fm-l1` against 758.3 and 765.5 s on two cores),
  and 463 of the 492.5 s `fm-o7` gained on `fm-o6` is that preparation,
  so under the inside route the larger size is also the guest's build at four jobs.
  Under the outside route the build is this machine's,
  so the preparation is all that is left to buy.
  Stores for good:
  one value in every brief or task command,
  for every round.
  Gives up:
  the memory the larger size cannot pack:
  a region of 25 GB holds one large machine where it holds three small ones,
  so the project holds 10 large places against 29 small,
  and Canada holds two against five with 12000 MiB it cannot use;
  and for a batch of eleven to twenty-nine rounds,
  8.2 to 11.6 minutes a batch against the small size.
  Across the regions one large and one small machine fit each region together (24000 MiB and 6 of 6 vCPUs),
  and that mixed house delivers 1.649 rounds a minute at `fm-o6`'s window against 1.769 for twenty-nine small machines,
  so this option is closer to the small size's rate than ten large machines are and short of it.
  Example:
  `fm-o7`,
  the lock driver's arm on `b3-16-flex`,
  billed 8.2 minutes,
  one run,
  whose preparation is 370.8 s of it.

- Option C,
  the size is asked and answered per round,
  which is where the record already leaves it.
  How:
  a round whose arm or preparation is measured not to fit `b3-8-flex` names the next size up in its own brief,
  as the measuring round's arms did,
  and every other round names `b3-8-flex`.
  Stores for good:
  the rule,
  which the owner's answer already carries ("A round whose arm does not fit says so and takes the next
  flexible size up"),
  and one value per brief.
  Gives up:
  nothing measured,
  and it needs the measurement it names:
  no round has recorded an arm that does not fit,
  and the weight the larger size would carry is the preparation,
  which only the outside route changes.
  Example:
  `fm-l1`,
  the one inside round measured at four jobs on `b3-16-flex`,
  14.9 minutes,
  against `fm-i1`'s 32.2 on two cores and one job.

- Option D,
  leave it as it is:
  `b3-8-flex` in every brief,
  and no round may name another size.
  How:
  the owner's answer as it stands,
  with the sentence about an arm that does not fit withdrawn.
  Stores for good:
  one value,
  one size,
  everywhere,
  and the question closed.
  Gives up:
  the 4.8 to 8.2 minutes a round the larger size delivers while ten or fewer rounds are alive,
  and it forecloses the preparation's halving without a further question.
  Example:
  the two heavier drivers' in-guest builds,
  which reached `AnonPages` 6.59 and 6.67 GiB at one job in a guest of 8,192 MiB,
  are the case the withdrawn sentence was written for.

Ranking,
and it depends on the load.
For a queue that refills and a full house,
**A > C > B > D**:
A delivers 1.45 to 1.82 times the large size's rounds a minute across the regions,
C delivers A's rate wherever a round fits and needs one measurement to say where that is,
B delivers 1.222 against A's 1.769 to 2.228 and costs Canada 12000 MiB it cannot use,
and D delivers A's rate and forecloses a size the rule may need.
For a batch of ten or fewer rounds alive at once,
**B > C > A > D**:
B delivers 4.8 to 8.2 fewer minutes a round,
C delivers them for the rounds whose preparation or arm does not fit,
A delivers them for no round,
and D closes the door on them.
Both orders put D last,
because the rule counts minutes and D gives up minutes in both loads.
The count that chooses between the two orders is the one the hold asks for.

#### Question three: may a machine be kept alive between rounds

Held until Question two is answered and a design exists for what one round leaves the next.

What a round is,
in this question.
One run of one driver's `mise` task,
as in Question one,
with the lock driver's arm in it.
Its minutes are the machine's billed window,
and a kept machine's are the round's clock,
which is a different measure and is labelled as one wherever it appears.

What is asked.
A bound of the owner's standing yes reads "each deleted by the run that made it"
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"A standing yes for billed runs,
2026-11-28").
A machine kept alive between rounds would be prepared once and used by round after round,
with no create,
no preparation and no delete,
which needs that bound changed.
The question is whether that bound stands.

What the two deliver,
per place.
Rounds a minute a place is the figure that compares them,
because a fresh machine and a kept machine each hold one place in a region.
A fresh small machine delivers 0.061 to 0.077 rounds a minute a place
(13.0 to 16.4 minutes a round,
`gb-o7`,
`gb-r1`,
`fm-o5`,
`fm-o6`),
a fresh large one 0.122 (`fm-o7`'s 8.2 minutes),
and a kept machine 0.230 on a round of 4.3 minutes computed from `fm-s1`'s kept round and the four-job outside build.
So a kept machine delivers 3.0 to 3.8 times what a fresh small place delivers,
and 1.9 times what a fresh large one does.
In minutes a round it is 8.7 to 12.1 fewer than a fresh small machine and 3.8 fewer than a fresh large one.
The 4.3 minutes is computed and has never run end to end;
a kept machine also serves one round at a time,
so rounds alive at once need one kept machine each.

- Option A,
  leave it as it is:
  every machine is deleted by the run that made it.
  How:
  unchanged;
  each round creates its machine,
  prepares it,
  runs its arm and destroys it.
  Stores for good:
  nothing.
  Gives up:
  8.7 to 12.1 minutes a round against a kept machine on the small size and 3.8 on the large one,
  and a place's rate of 0.061 to 0.077 rounds a minute against 0.230;
  it pays the create and the preparation on every round,
  444.0 s on `b3-16-flex` in `fm-o7` and 844.7 s on `b3-8-flex` in `fm-s1`,
  which is what the kept machine does not pay.
  Example:
  `fm-o7`,
  the lock driver's arm on `b3-16-flex`,
  8.2 minutes,
  every machine the measuring round made destroyed by name.

- Option B,
  one prepared machine is kept alive between rounds.
  How:
  one machine is prepared once and kept;
  each round pushes its source,
  gets its binaries from the container build on this machine,
  and runs its arm on the kept machine,
  with no create,
  no preparation and no delete.
  Stores for good,
  and each of these is a term the standing yes has no place for:
  its upkeep,
  CA$2.35 a day on `b3-8-flex` or CA$4.31 on `b3-16-flex`,
  around the clock,
  including the hours no round uses it,
  where a round costs CA$0.0245 to CA$0.0268;
  a keeper,
  since a run is the only thing the standing yes lets delete a machine,
  and its duty to "delete leftovers when a round ends and before I end a turn" then reaches a machine every round shares;
  one place in the region it stands in,
  permanently;
  one round's pools,
  clones and locks as the next round's starting state,
  because the arms test exactly those,
  so its pool step would become a cleanup step;
  and the 844.7 s it costs to make again when the recipe's preparation changes.
  Gives up:
  the standing yes's "each deleted by the run that made it",
  the isolation a round has today,
  and whatever a round's own pools and locks cost the next one,
  which nothing measured.
  Example:
  `fm-s1`,
  prepared once and kept,
  whose round ran 18.5 minutes with the build inside the machine
  and which nothing has run with the outside build.

Ranking:
B > A.
B delivers 8.7 to 12.1 fewer minutes a round on the small size and 3.8 on the large one,
and 0.230 rounds a minute a place against 0.061 to 0.077,
which is what the owner's rule counts.
A delivers the isolation and the bound as written.
The costs B carries are stated above and none of them is a minute:
the upkeep is money,
which the rule sets aside,
the keeper and the cleanup step are work this repository would do,
and the four pieces do not change the round's length.
What keeps B from being recommended now is that its 4.3 minutes is computed and never ran,
and that the cleanup step has no design;
both are named under "What is still unmeasured and the run that would settle each".

#### Question four: may a snapshot of a prepared machine be kept at the provider

Held until the clone's 404 is diagnosed and the three other pieces of work exist.

What a round is,
in this question.
One run of one driver's `mise` task,
as in Question one,
with the lock driver's arm in it.
Its minutes are the machine's billed window;
a snapshot round's clock from the build's issue is a different measure and is labelled so.

What is asked.
A machine's preparation could be made once,
snapshotted,
and kept as an image,
and each round's create could boot a copy of it instead of repeating the preparation.
`mvm` has the means (`mvm create --from <source>`) and it does not work on this project today,
for the reasons under "The preparation kept":
a read that ends on a 404 rather than waiting for the image to be listed,
a wait that gives up at 120 s where a 50 GB image needs longer,
no command that keeps a snapshot,
since `ovhClone` deletes its own,
and a sweep that deletes every `mvm-` snapshot.
The question is whether the project may keep such an image at all,
because the owner's standing yes says "hourly billing and never monthly",
and the provider's guide prices snapshots at a flat rate per GB per month.
Whether a commenced month is charged as a whole for a snapshot is in no record this round read;
the record's dated text fragment for that rule is about an instance's monthly price.

- Option A,
  leave it as it is:
  no snapshot is kept,
  and each round repeats the preparation.
  How:
  nothing changes.
  Stores for good:
  nothing.
  Gives up:
  the seconds a kept image would save,
  which are 370.8 s of a `b3-16-flex` round's 491.1 s (`fm-o7`)
  and 671.3 to 833.8 s of a `b3-8-flex` round in `gb-o7` and `fm-o6`,
  and which the round bills for;
  against a round booting a kept image at 3.4 to 4.3 minutes that is 4.5 minutes a round on the large size
  and 9.3 to 12.7 on the small one.
  Example:
  `fm-o7`,
  8.2 minutes,
  of which the preparation is 370.8 s.

- Option B,
  one snapshot of a prepared machine is kept,
  and rounds boot from it.
  How:
  one machine is prepared once,
  snapshotted and kept,
  and each round's create boots its image in that machine's region,
  since a clone stands in its source's region and in no other.
  Stores for good:
  an image at the provider that outlives its round,
  billed at a rate per GB per month over the machine's 50 GB that no record this round read holds;
  a keeper;
  and one more image in the project's image list,
  listed in its own region.
  Gives up:
  "hourly billing and never monthly" as the owner wrote it;
  the preparation,
  370.8 s on the large size and 671.3 to 833.8 s on the small,
  and the build is no longer hidden behind it,
  so a round issuing its create alongside its build bills 205.0 s,
  or 3.4 minutes,
  and 220.2 s with the sampler's pull,
  and takes 260.2 s,
  or 4.3 minutes,
  on the clock from the build's issue;
  and it needs the four pieces of work before any figure can be measured at all.
  Example:
  the two clone attempts' 404s,
  2.2 s after each snapshot request (`fm-k1-step-clone.out`,
  `fm-k1b-step-clone.out`),
  and the provider's guide as this page quotes it:
  "Both snapshots and images of instances (excluding the catalogue of images supplied by OVHcloud) are billed at a flat
  rate per GB per month,
  regardless of the original instance and image type".

Ranking:
B > A.
B delivers 4.5 to 13.0 fewer minutes a round on the two sizes measured
(9.3 to 12.7 on the small size against its 13.0 to 16.4,
and 4.5 against the large size's 8.2),
and it is the only one of the two that shortens the preparation at all.
A delivers the bound as the owner wrote it.
B's costs are stated above and none of them is a minute:
the monthly rate is money,
which the rule sets aside,
the keeper and the four pieces are work,
and the image is one more row in a list.
What keeps B from being recommended now is that no reading of a create from a kept snapshot exists,
so its 3.4 to 4.3 minutes is a floor computed from `fm-o7`'s steps,
and that the four pieces do not work today;
both are named under "What is still unmeasured and the run that would settle each".

The defect in `mvm`'s clone is not part of this question.
It is work:
something this repository owns stops at a 404 while reading an image it has just asked for,
and its diagnosis is the first of the four pieces.
What is known of it and what is hypothesised stand under "The preparation kept".

#### The work this part hands to the repository

These are not the owner's to decide,
and none of them is a permission:

- the clone's 404,
  diagnosed and fixed,
  with the wait that fits a 50 GB image;
- the handover entry in `doc/handover/questions-for-the-owner.md` that still states the withdrawn recommendation
  (the outside build at four jobs on `b3-16-flex`) and that no gate read of this part had been made;
- one day of the rounds' own create logs,
  read for the time each round waited for room,
  which is what ends Question two's hold;
- a four-job build of the CachyOS image,
  and the wider build in a guest,
  before either figure is claimed;
- a second and third run of `fm-o7`'s shape,
  alternating in the same hours with `fm-o6`'s,
  so the best route is a spread rather than one run.

### Should mvm's guests be smaller than 8,192 MiB?

What it would change:
`DEFAULT_MEMORY_MIB` in `package/mvm/cli/src/config.ts:38`,
and every driver's expectations,
because every arm here ran in a guest of the default size or larger.
A per-guest flag with a `meta.json` field would be a separate change,
not part of this question.

What is measured,
one run per guest:

- the one guest that built the crate used 7,641,948 kB (7.29 GiB) of its own `AnonPages` of a 7,941 MiB `MemTotal`,
  with `MemAvailable` down to 88,740 kB (86.7 MiB).
  That is what the build used with cargo's default jobs,
  not what it needs:
  four drivers cap the compiler's parallelism,
  and no run here built the crate in a guest smaller than 8 GiB;
- the 4 GiB guest on container-built binaries peaked at 4.04 GiB,
  its whole 4,096 MiB request,
  from 01:55:30Z to 01:57:42Z,
  so that reading measures the ceiling and not the guest's need;
- a 4 GiB guest does hold the preparation:
  `mem-second-4g` ran the ZFS binding's recipe with OpenZFS built in the guest
  and stayed up,
  its charge at that same ceiling;
- the 8 GiB guest on the same binaries peaked at 6.17 GiB during its preparation,
  two runs under unlike pressure and at different stages,
  so no difference between the guest sizes is claimed from the two.

The guest that only ran prebuilt binaries peaked at 1,541,700 kB (1.47 GiB) of its own `AnonPages` over its whole life,
so it used far less than its 7,941 MiB;
no run here gave that guest less.
What would make a smaller default affordable is therefore the build's location,
which "Should the crate's test binaries be built outside the guest?"
asks about,
and this question is answerable without it only as "keep 8,192 MiB".

What it would cost:
every driver changes,
and an arm that builds the crate in the guest would have to be re-measured in the smaller guest,
which no run here did.

Recommendation:
keep 8,192 MiB.
No run here shows a smaller guest building the crate,
the only smaller guest that ran an arm was fed binaries built outside it,
and the measured saving of a smaller guest is not established.
The scope is every guest `mvm` creates today,
which the default covers.

Ranking:
keep 8,192 MiB > 4,096 MiB.
Keeping costs nothing and leaves every arm runnable;
a 4,096 MiB default would block every arm that builds the crate in the guest,
and its memory saving is unmeasured for the guests that would gain it.

Question for the owner,
ready to paste
(this one is under 1,500 characters):

```text
# doc/planning/mvm-guest-memory-held-for-a-rounds-life.md: the guest-size question
Should mvm's default guest memory stay at 8,192 MiB?
Keep 8,192 MiB (Recommended): pro, every arm stays runnable and nothing changes. Con, a guest that only
runs prebuilt binaries peaks at 1.47 GiB of its own pages, so 8 GiB is more than it uses.
4,096 MiB for every guest: pro, the preparation fits (a 4 GiB guest ran it, its charge at 4.04 GiB, its
ceiling). Con, an arm that builds the crate in the guest would need re-measuring in the smaller guest,
every driver changes, and the saving is unmeasured (the 8 GiB guest on the same binaries peaked at
6.17 GiB, a different run and stage).
Ranking: keep 8,192 MiB > 4,096 MiB, because keeping leaves every arm runnable at no cost, while 4,096
blocks every in-guest build for a saving nothing measured.
```

### Should the host turn KSM on so a round can measure it?

What it would change:
a host setting (`/sys/kernel/mm/ksm/run`),
which the kernel's KSM documentation says is writable only by root,
and a host where `ksmd` scans while guests run.
A round that wanted merged pages would also need guests whose RAM is private,
which today means the guest-agent route,
because a memfd's page cache is never merged.

What is measured:

- the memfd guests' RAM mapping carries no `mg` flag and is `rw-s` on a memfd;
  `mem-c`'s private mapping is `rw-p`,
  carries `mg`,
  and its bytes are charged to `anon`;
- KSM read 0 throughout every run and merged nothing,
  so the saving is unmeasured;
- the guest-agent route has no `/mnt/shared`,
  through which every driver copies its subject tarball and pulls its logs
  (the section "How a round uses guests today"),
  and that round pushed its snapshot through the guest agent instead of the share;
  the durations of that push are not kept in the evidence folder;
- the kernel's KSM documentation states that KSM "only merges anonymous (private) pages,
  never pagecache (file) pages",
  and that "KSM's scans may use a lot of processing power:
  some installations will disable KSM for that reason."
  It also states what each `run` value does:
  0 stops the daemon and keeps merged pages,
  2 stops it and unmerges every page it merged,
  and 1 runs it,
  so the revert is `2` followed by `0`.

What it would cost:
the host's `ksmd` scans every registered range while it runs,
spending CPU on the whole host;
and the guests that could merge are the guest-agent ones,
which no driver can run today,
so a measurement round owes the drivers another transfer route first.

Recommendation:
no.
The reason is measured and quoted:
the route every guest uses today cannot be merged,
because its RAM is page cache and KSM merges only anonymous pages,
and a round that chose guest-agent guests to merge would have to replace the
`/mnt/shared` transfers every driver depends on first.
So this is not a host switch with a measurement behind it;
it is a driver change followed by a measurement.
The scope is every guest `mvm` creates today,
which is the memfd route unless libvirt finds no `virtiofsd`.

Ranking:
no > yes,
for one measurement round.
No costs nothing and leaves every driver's transfers working;
yes would begin with a driver change every arm needs,
spend CPU host-wide on scans,
and measure a saving that no arm here could use today.

Question for the owner,
ready to paste
(this one is under 1,500 characters):

```text
# doc/planning/mvm-guest-memory-held-for-a-rounds-life.md: the KSM question
Should the host turn KSM on so a round can measure what it merges between guests?
No (Recommended): pro, no root-owned host-wide switch, no ksmd scans, no driver change. Con, the
saving stays unmeasured. Every guest mvm creates today holds its RAM as a memfd, and the kernel's
KSM documentation states that KSM only merges anonymous pages, never page cache.
Yes, for one measurement round: pro, it would measure pages_shared and pages_sharing between two
private-RAM guests. Con, only the guest-agent route has private RAM, and that route has no /mnt/shared,
which every driver copies its tarball and logs through, so the drivers need another transfer route
first; ksmd also scans host-wide (run=1 on, run=2 unmerges, run=0 stops).
Ranking: no > yes, because no costs nothing and yes begins with a driver change every arm needs.
```

## What is not measured, and is owed

- The run-to-run spread of every figure:
  each is one run,
  and the host's pressure changed between all of them.
  Until a spread exists,
  no difference between two runs here is an effect.
- The host-charge effect of building outside the guest:
  only the guest's own `AnonPages` separates the two routes,
  and its two prebuilt readings are one run each.
- The outside arm's second run,
  on the revision of 2026-11-28:
  its create reached `ready` and the round took the machine away before its sampler push,
  so that machine ran no arm
  ("Should the crate's test binaries be built outside the guest?",
  "The outside arm,
  on a rented 4 GiB machine").
  The revision that answered the gate read ran the arm once more,
  on `b3-8-flex`,
  and that run passed.
- A machine of 4 listed GiB running this driver's narrowed build:
  the revision that answered the gate read built it once on `b3-8-flex`,
  which is smaller than 8,192 MiB (8000 MiB stated,
  7,752 MiB of `MemTotal`) and fits,
  so what stays unmeasured is the 4 GiB size and not "a smaller guest".
- A driver run of the container's binaries through the driver's own code:
  this round's outside arm ran the container's test binary with the driver's own flags on a rented machine,
  but it ran from the round's own script and not from the driver,
  so the driver's step was not exercised on that route.
- The cache drop on a guest without reporting:
  reporting is unconditional now,
  so that arm cannot be run again,
  and `mem-a`'s single reading is all there is.
- The gap between two arms of one driver run,
  which is what the guest-per-arm question turns on.
- `mem-c`'s create and destroy durations,
  whose logs are not in the evidence folder,
  and the guest-agent push's duration.
- A prepared image cloned per arm,
  which the guest-per-arm question names and nothing measured.
- KSM's saving,
  for the reason under "Should the host turn KSM on so a round can measure it?".
- The page-fault cost of reporting:
  a reported page is gone from the host,
  so the guest's next touch allocates and zeroes a fresh page,
  and no arm here shows it.
- A 6 GiB middle ground,
  large enough to build and small enough to give memory back.
- The container build's time against the guest build's,
  at more than one run of each:
  five container builds and the guest runs behind them are all this round has.
- Windows and Fedora guests,
  and the Hetzner backend.
- The nextest archive route of the section "What can place them where the guest finds them",
  which is documented and not measured on this crate.

## What shipping a choice would change in mvm

- Free page reporting:
  shipped as commit `269b812807`,
  one element in the domain XML,
  and every new guest has it from its next create.
- Building the crate's test binaries outside the guest:
  no `mvm` change at all,
  and a change to every driver under `package/git-policy/cli/e2e/`,
  plus a container build per commit or per round.
- A smaller guest:
  the memory constant in `package/mvm/cli/src/config.ts:38`,
  and a per-guest value would need a flag and a `meta.json` field too.
  It would need the build to move off the guest first,
  because nothing here shows an in-guest build fitting a smaller guest.
- A cache drop between arms,
  or a guest per arm:
  no `mvm` change at all;
  both are changes to the drivers named in their questions.

## Options considered and not measured

### Ballooning the guest down from the host

`virsh setmem` (libvirt's balloon) would make the guest give pages back on the host's command.
It reaches the same discard path as free page reporting
(`balloon_inflate_page` calls `ram_block_discard_range`),
so it would work with the shared backing too,
but it needs the guest's own balloon driver to find the pages,
it leaves the inflated pages unusable to the guest until they are deflated,
and `mvm` exposes no command that would carry it:
a probe would have to run `virsh` itself,
which no agent round here may do.
Free page reporting reaches the same place without asking the guest to surrender pages it might use.

### virtio-mem

QEMU's virtio-mem would let the host add and remove memory from a running guest in 2 MiB blocks.
It needs a virtio-mem device and a guest driver,
and libvirt's domain XML has to name it.
No run here measured it;
it is the one alternative that could shrink a guest's memory while it runs,
which reporting cannot do,
and it is the only alternative that would make the guest's own size a live number rather than a boot-time one.

### Huge pages for the guest

`<memoryBacking><hugepages>` would make the guest's RAM 2 MiB pages.
QEMU's discard path handles huge pages with `fallocate` as well,
and the host would then have to hold a preallocated huge-page pool,
which is memory held for guests that no other process can use.
Not measured,
and the direction is away from the goal.

### Spreading the ARC instead of the guests

The ARC was not at its floor when the readings were taken:
the opening reading of the 2026-11-25T22:00:41+00:00 sample found it at 2,088,789,208 bytes against a `c_min` of
2,069,377,152,
19,412,056 bytes above the floor,
and `mem-a`'s samples hold it anywhere from 1.55 GiB,
below that floor of 1.93 GiB,
to 13.92 GiB.
So the ARC is not a fixed cost,
but the gate's own sum treats only `size` minus `c_min` as reclaimable,
and nothing in the guests' measurements moves with it.
Not a lever for guest memory.

### Swapping guest memory out under pressure

The host already does this:
one of the guests in the opening reading had 8.03 GiB charged with 7.97 GiB of it in swap.
It is not an option among the others because it is not free:
it costs zram's compression CPU and the guests' latency,
it happens only under pressure,
and swapping does not make the charge go away:
the three guests in the opening reading still held 24.03 GiB charged,
most of it swapped.
`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md` records what that costs this machine.
