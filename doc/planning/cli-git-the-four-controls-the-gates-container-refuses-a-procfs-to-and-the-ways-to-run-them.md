# The git wrapper's four refused controls: the ways to run them, laid out and ranked for the owner

Unapproved and non-final:
 the owner declares completion.
A planning page,
 written on 2026-12-01 local time,
 from measurements made on rented machines on 2026-12-01 local time.
Every timestamp below is UTC and ends in `Z`,
 and every bare date below is UTC's,
 so the clock's `2026-12-01T22:03:53-05:00` at the page's first command and the `2026-12-02T03:17:22Z`
 of the first measurement are the same evening.
The clock's own reading was `date --iso-8601=seconds` before and after each measurement,
 and the file names in the evidence folder carry the local time the shell wrote them at.
Beside those measurements stand the records this page cites.
It changes no source file,
 no task and no existing record.

## What the four controls are, and what fails

The git wrapper's gate runs the crate's whole suite in containers on a rented machine,
 and four of those controls want a `/proc` of a PID namespace of their own.
Each starts a child under `unshare --user --map-root-user --pid --fork --mount --propagation private`,
 and that child mounts `proc -o subset=pid` at `/proc`.

The four are:

- `worktree_clone_forced_removal::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number`,
  whose inner half is `worktree_clone_forced_removal::blocker_end::tests::the_stage_ends_nothing_whose_number_another_task_took`;
- `worktree_clone_forced_removal::blocker_end::tests::the_pin_names_the_process_and_not_its_number`,
  whose inner half is `worktree_clone_forced_removal::blocker_end::tests::a_pinned_childs_number_is_taken`;
- `lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone`,
  whose inner half is `testing::a_writer_a_nested_namespace_gives_its_number::tests::a_writer_of_the_number_the_control_asks_for`;
- `service_commit::a_commit_from_a_pid_namespace_lands`,
  whose inner half is the same test name inside the PID namespace.

The three that belong to the library's target run under `mise run //package/git-policy/cli:native:rented:test`.
The fourth belongs to the executable's target,
 which is why it runs under `native:rented:test:binary`
 (`src/native/binary/binary_service_commit_tests.rs`).

What the gate prints today for one of the three,
 from the record `package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md`,
 section "The six controls,
 by name":

```text
a procfs of this PID namespace is mounted at /proc: Operation not permitted (os error 1)
```

That sentence is `mount_the_proc_of_this_pid_namespace`'s own assertion
 (`package/git-policy/cli/src/native/testing/mounting_the_proc_of_this_pid_namespace.rs`),
 in the child half,
 and the child exits 101.

Why the mount is refused is two facts meeting,
 both in `doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`:

- the kernel refuses a procfs a user namespace mounts when the instance it would mount is not fully visible
  (`FS_USERNS_MOUNT_RESTRICTED`,
  `proc(5)` "Mount restrictions"),
  and the exemption the restricted view `subset=pid` has in newer kernels
  (Alexey Gladkov's `proc: subset=pid: Relax check of mount visibility`)
  is not in the release the gate's machine boots;
- the engine overmounts paths under the container's `/proc`,
  `/proc/sys` and `/proc/sysrq-trigger` among them,
  so the instance a control would mount is never fully visible there.

The record's own dates need one note here,
 said once:
 its file name and its module's doc say `2026-12-02`,
 while the measurements in it were made on 2026-12-01 local time,
 because the record dates them by UTC.
Neither its name nor its doc is changed by this page.

## Step 1: the decisions found that bear on the gate's container, its bounds, or where the gate runs

The searches were run from the worktree over `doc/decision` and `doc/planning` only,
 with `rg --count-matches --ignore-case`,
 and the counts are of matches:

- `gate.*container`:
  94 matches in 27 files;
- `container.*gate`:
  164 matches in 44 files;
- `gate.*bound|bounds.*gate`:
  66 matches in 29 files;
- `rented.*machine`:
  228 matches in 46 files;
- `podman`:
  481 matches in 138 files;
- `AppArmor`:
  475 matches in 34 files;
- `seccomp`:
  16 matches in 6 files;
- `procfs|subset=pid`:
  82 matches in 11 files;
- `user namespace`:
  241 matches in 34 files;
- `rootless`:
  79 matches in 38 files;
- `unmask`:
  121 matches in 16 files;
- `blkio|io\.weight`:
  60 matches in 32 files;
- `pids-limit|pids\.max`:
  90 matches in 49 files;
- `gate.*runs on|where the gate runs`:
  8 matches in 7 files;
- `container-base-distro|CachyOS image`:
  66 matches in 28 files;
- `gate.*test container`:
  1 match in 1 file.

The log of that run is `decision-searches-2026-12-02T03-2*.log` in this page's evidence folder.

The records and pages that decide something about the gate's container,
 its bounds,
 or where the gate runs,
 each stated as the project's own:

**The gate's containers are built from CachyOS `latest`,
 by CPU level.**
 `doc/decision/container-base-distro.md`,
 section "Decision":
 containers this repo builds start from the newest CachyOS image the building host's CPU can run,
 `docker.io/cachyos/cachyos-v4:latest` first,
 then `-v3`,
 then the plain image;
 the reason is the owner's directive of 2026-10-29 that CachyOS "be the de-facto distro for this repo from now on",
 always on `latest`.
What follows for the four controls:
 the gate's suite image is a CachyOS one,
 so the `podman` the machine runs is not from the distribution and the image's own programs are Arch ones.

**The gate's suite and Clippy containers run under four bounds,
 and the bound values are measured.**
 `doc/planning/git-policy-cli-cachyos-test-containers.md`,
 section "The bound on each check" and the two measured-bound sections before "What is left":
 the gate's checks get one hour each,
 and the memory bounds are `8g` for the image build,
 `4g` for the suite and `8g` for Clippy,
 each read from its own measurement.
The code holds the values:
 `bin/native-gate-container-limits.ts` gives `gateContainerCpus` 4,
 `processesPerTestThread` 256,
 `gateSuiteMemory` `4g`,
 `gateClippyMemory` `8g` and `gateBuildMemory` `8g`,
 and `runLimitArguments` adds the lowest disk weight,
 so the suite's container is started with
 `--memory=4g --cpus=4 --pids-limit=1024 --blkio-weight=10 --cgroup-conf=io.weight=10`
 (`package/container-limit/core/src/index.ts`,
 `containerLimitArguments`).

**The gate's whole suite runs on a rented machine,
 one command per run.**
 `doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md`,
 section "No unit,
 no review,
 and no mutation run is a merge condition",
 and the package's guide,
 `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
 section "The whole gate runs on a rented machine,
 one command per run":
 the gate's steps are run by `bin/native-rented-gate-program.ts` on a machine the round rents,
 and no workflow on `main` runs the gate
 (`rg --count 'native:gate' .github/workflows/` finds nothing in that folder's files,
 `gate-runs-in-a-workflow.out` in the evidence folder).
What follows:
 the gate's container is on a machine a round made and destroys,
 never on this workstation's engine,
 and never on a GitHub runner.

**The four everyday rented actions and the gate both rent their machines through `mvm`,
 on OVHcloud.**
 `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
 section "The decision":
 a machine is billed by the second and found by `mvm`'s name prefix inside one Public Cloud project.
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 section "Demanding work goes to rented machines,
 the firewall is opened beforehand,
 and paused rounds resume by search":
 the crate's check,
 clippy and tests,
 and by the guide's own words the gate too,
 run on a rented machine rather than on this workstation.
What follows:
 a way that needs another machine has one provider to rent it from,
 and a way that needs another image has the catalogue that provider publishes.

**A destroyed machine's label may stay in evidence.**
 `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
 section "A destroyed machine's label may stay in evidence":
 a machine that no longer exists may be named,
 and a machine that stands may not.
What follows for this page:
 every machine this page measured was destroyed before the page was committed,
 and the evidence folder names none of them by label.

**A control that needs a facility fails unless the run acknowledges its absence.**
 `doc/decision/cli-git-strace-controls-fail-unless-the-absence-is-acknowledged.md`,
 section "Answer":
 on a run without `strace` the control fails,
 and it prints a line naming itself and passes only when the run states the absence is known,
 through one acknowledgement variable,
 on the shape `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED` and `CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED` already have.
What follows:
 the way the record calls "state the absence" is the shape this project has already chosen twice,
 and its cost is the same both times:
 the control stops proving anything on that machine.

**The gate's images are CachyOS ones and the gate is a local task,
 not a CI job.**
 `doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md`,
 section "Read from the owner's later words on 2026-11-29:
 the hold no longer binds work outside the ZFS route (veto open)":
 the hold that once serialised heavy worktree use no longer binds work outside the ZFS route,
 so a gate may rent its own machine.

The questions file's section "Veto open:
 the gate's container on a rented machine starts with its AppArmor confinement off"
 (`doc/handover/questions-for-the-owner.md`) is the one opened decision that touches the gate's container and is not yet answered:
 the gate's containers are started with `--security-opt apparmor=unconfined`
 (`bin/native-rented-gate-images.ts`,
 `containerBoundsOf`),
 the owner has three ways open,
 and writing nothing keeps the confinement off.

## Step 2: each way the record names

The record's section "The ways to make those four run,
 for the project's owner" names five,
 and every one of them is below with how it works,
 what it stores or changes for good,
 what it gives up,
 and one example that says what the gate prints.

### Way R1: stop the engine masking the paths under `/proc`

How it works,
 step by step:

1. The gate's containers gain one start option,
   `--security-opt unmask=ALL`.
2. The engine then overmounts nothing under the container's `/proc`,
   so `/proc` is the machine's own procfs seen through the PID namespace,
   and a procfs mounted into a namespace of a test's own is fully visible.
3. The kernel's visibility check passes,
   the child's `mount("proc", "/proc", "proc", MS_NOSUID|MS_NODEV|MS_NOEXEC, NULL)` answers zero,
   and the four controls run.

One condition the record does not name,
 and the measurement turned up:
 the container's root must be able to make a user namespace at all,
 and on this kernel that is refused for an unconfined container's root
 unless `kernel.apparmor_restrict_unprivileged_userns` reads `0`
 (measured:
 `machine-ubuntu-26-04-arms-of-the-container-options.out`,
 arm K1,
 `unshare: write failed /proc/self/uid_map: Operation not permitted`).
The gate's machines already answer `0`,
 because the shared preparation writes it before the gate's own preparation runs
 (read:
 `bin/native-rented-machine-prepare.ts:441-443`,
 which writes `kernel.apparmor_restrict_unprivileged_userns=0`,
 and `bin/native-rented-gate.ts:195`,
 which calls that preparation before every gate);
 so the one start option is enough on a gate machine
 (measured:
 the same file,
 arms K0 and K3,
 `SUBSET_MOUNTED` and `FULL_MOUNTED`,
 on both `7.0.0-28-generic` and `7.0.0-44-generic`).
Adding `--cap-add=SYS_ADMIN` buys independence from that sysctl,
 at a price the measurement names below.

What it stores or changes for good:
 one start option in `bin/native-rented-gate-images.ts`,
 and in the list of container start sites
 (`package/container-limit/core/src/container-start-sites.unit.test.ts`),
 plus the record that says why.
Nothing on a machine is prepared differently,
 because a machine needs nothing re-prepared to change its mind,
 and it rests on the sysctl the shared preparation already writes.

What it gives up,
 measured on a machine of the gate's image on 2026-12-02
 (`machine-ubuntu-26-04-what-unmasking-every-path-reaches.out`),
 for a container whose root holds `CapEff: 00000000800405fb`:

- the machine's own `/proc/keys` and `/proc/timer_list` read,
  where a masked container shows an empty tmpfs (`0` lines of `/proc/keys` masked,
  `75` unmasked);
- the machine's `/proc/acpi`,
  `/proc/scsi` and `/proc/interrupts` read;
- `/proc/sys` is the machine's own and is readable,
  and a write of `kernel.ns_last_pid` from the container's root is refused there,
  `write exit=1`,
  because the root holds no `CAP_SYS_ADMIN`;
- `/proc/kcore` exists again and a read of it is refused,
  `dd: failed to open '/proc/kcore': Operation not permitted`;
- `/proc/sched_debug` exists on neither arm,
  because this kernel does not build it.

And with `--cap-add=SYS_ADMIN` added
 (`machine-ubuntu-26-04-unmask-all-with-the-capability.out`),
 the container's root writes the machine's own sysctls:
 `kernel.ns_last_pid` took the value written (`101` read back),
 and `kernel.printk` took `4 4 1 7`,
 while `/proc/kcore` stayed unreadable.
So the capability is what turns "reads the machine's `/proc`" into "changes the machine",
 and one whole gate's machine is destroyed after the gate.

One example:
 the four controls run,
 and the gate's suite log holds their own lines,
 `the pin's signal=esrch` and `the taker=alive` for the pin control,
 `the stage's kills=0` for the signal control,
 `the lock a pid file names that number for=left, and its judgement is Unproven` for the writer control,
 and `PID NAMESPACE CONTROL RAN:` for the commit control,
 with none of the four printing `a procfs of this PID namespace is mounted at /proc: Operation not permitted`.

### Way R2: state the absence, as the crate already states a btrfs or a ZFS one

How it works,
 step by step:

1. Each of the four controls asks a question first:
   did the restricted procfs mount succeed,
   or did the kernel refuse it?
2. On a refusal the control prints one line naming itself and the refusal,
   and returns,
   as `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED` and `CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED` already work,
   under a variable the gate's container sets.
3. The gate's image sets that variable,
   so the four print and pass on every machine,
   and a run without it fails.

What it stores or changes for good:
 an acknowledgement variable beside the three the crate has,
 four `CONTROL NOT RUN` sites,
 and the gate image's environment.
The shape is the project's own already,
 so nothing new is invented.

What it gives up:
 the four controls stop proving anything on the gate's machine,
 and their proof becomes a machine whose kernel has the exemption.
A green gate would then mean four controls never ran,
 which the printed line is what keeps visible,
 so a person has to read the line to know.
The record's own words for this way are "the gate stops proving those four controls".

One example:
 a gate run prints,
 once per control,
 `PROCFS CONTROL NOT RUN: ... (a procfs of this PID namespace is mounted at /proc: Operation not permitted)`,
 and passes,
 so the same log a green gate prints today prints a line naming what it did not prove.

### Way R3: a kernel that carries the exemption

How it works,
 step by step:

1. The image the gate's machine is made from changes to one whose kernel carries
   `proc: subset=pid: Relax check of mount visibility`
   (the kernel's `fs/proc/root.c` sets the mount context's `skip_visibility`,
   which `fs/mount.c`'s `mount_too_revealing` reads).
2. The gate's machine boots that kernel.
3. The restricted mount succeeds in a container of the gate's bounds with no start option changed,
   and the four controls run.

What it stores or changes for good:
 one constant,
 `RENTED_GATE_GUEST_IMAGE` in `bin/native-rented-gate-machine-image.ts`,
 and the record that says which kernel that image answers.
The recipe's own default for the four everyday actions does not move.

What it gives up:
 nothing in the gate's reach,
 and one thing in the gate's meaning:
 the exemption is a kernel change of 2026,
 so a gate run on it proves the four controls on a kernel like the ones people run only if that kernel is one people run.
The cost the record states is a bounded wait,
 because the catalogue held no such image on the record's measurement day,
 or a kernel built into an image of the project's own.

One example:
 the same four controls print the same four lines as in way R1,
 and the gate prints the kernel it boots in its own line,
 `git-policy rented gate: the machine boots kernel <release>, ...`,
 which is the line that has to name a release with the exemption.

### Way R4: run the engine rootless on the gate machine

How it works,
 step by step:

1. The gate's machine installs `uidmap`,
   so `newuidmap` and `newgidmap` exist.
2. The machine's `user@.service` gets a drop-in that delegates the `io` controller,
   which the image's own does not delegate.
3. The gate's call gets a login session of the account's own,
   because without the delegated controller the engine refuses `--blkio-weight=10`
   with `crun: open io.weight for writing: No such file or directory`.
4. Both images are rebuilt in an image store in the account's home,
   because a rootless engine has no access to root's store.
5. The gate's containers start from that engine.

What it stores or changes for good:
 three preparation steps on the machine,
 an image store moved into the account's home,
 and a gate that can no longer assume a rootful engine anywhere.

What it gives up:
 it does not give up the refusal.
The exemption is the kernel's and not the engine's mode,
 so on `7.0.0-28-generic` a rootless container meets the same rule over the same masked paths,
 which is what the record says and what this page's own measurement of the kernel confirms:
 the refusal is `VFS: Mount too revealing`,
 answered before any engine option is read.
It also costs the three preparations above,
 each of which is a step that can fail on its own.

One example:
 the gate's suite still prints
 `a procfs of this PID namespace is mounted at /proc: Operation not permitted (os error 1)`
 for the four controls,
 on a machine that now also needs `uidmap`,
 an `io` delegation and a login session before its first container starts.

### Way R5: a looser start option or a procfs at another path

How it works,
 step by step,
 and why each variant fails:

1. `--cap-add=SYS_ADMIN` or `--cap-add=ALL`:
   the kernel's check is about the mount namespace's user namespace and not about a capability,
   so a full procfs stays `VFS: Mount too revealing`,
   with `CapEff: 000001ffffffffff` inside.
2. `--security-opt seccomp=unconfined`:
   the same refusal,
   because the gate's own seccomp profile already allows `mount` and `unshare`.
3. `--security-opt apparmor=unconfined` and `--security-opt label=disable`:
   the same refusal.
4. `--pid=host`:
   the start itself is refused,
   `Error: cannot add init binary as PID 1 (PID namespace isn't private)`.
5. A procfs at a folder of the process's own:
   refused in the same words.
6. `--privileged`:
   it works and gives away every capability and every mask,
   which is far more than the question needs.

What it stores or changes for good:
 nothing,
 if the variant fails,
 and everything,
 if the variant is `--privileged`.

What it gives up:
 for the variants that fail,
 a round's time;
 for `--privileged`,
 the container's whole confinement,
 which is more than way R1 gives up.

One example:
 a gate run with `--cap-add=ALL` prints the same four refusals as today,
 and a gate run with `--privileged` prints the four controls passing,
 in a container whose root may change the machine's kernel parameters and read its memory.

## Step 3: the ways widened before the ranking

The record's five ways are not the space.
Below is every program and service the repository already runs,
 every image the provider's catalogue offers,
 and what an unconstrained budget buys,
 each designed until a disqualifying problem surfaced or none did.

### The programs and services the repository already runs

**The gate on this workstation's engine.**
 The gate has a local task,
 `native:test:container`,
 and this workstation's engine is rootless,
 so the AppArmor profile that refuses mounts is not loaded there
 and the gate's containers mount a tmpfs in a namespace of their own today.
Measured on this workstation by `doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`,
 section "The symptom" and "Verified workarounds",
 the host passes the pin control and the container on this host's kernel has the exemption:
 `7.3.6-3-cachyos` carries it.
Status:
 it works,
 and it is the state the project left behind when it moved the gate to a rented machine
 (`doc/decision/owner-answers-of-2026-11-29-...`,
 section "Demanding work goes to rented machines"),
 so taking it back would undo a decision and put a 963-second suite on the machine every round shares.

**The gate on a GitHub-hosted runner.**
 `doc/decision/ci-provider.md` and `doc/decision/releases-run-in-ci.md` decide that releases run in CI,
 and `.github/workflows` holds no gate job.
A runner's kernel is a 6.x Azure kernel
 (read from GitHub's own runner images documentation,
 not measured here),
 and the runner's engine is rootful,
 so it meets the same two facts.
Status:
 it falls for the same reason as way R3 without the exemption,
 and it is a bigger change than any way above.

**The gate on a machine of the provider's own bare-metal range.**
 The provider's catalogue prices bare-metal servers beside the instances `mvm` rents,
 and a bare-metal server boots whatever the project installs,
 including a kernel with the exemption.
Status:
 it stands,
 and its cost is a monthly bill where the gate now costs 0.307985 CAD an hour for the one whole gate this record measured,
 and a preparation the project has never run.

**The ZFS guest recipe's arm runner.**
 `package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts` runs a suite inside a guest,
 with `--guest-image` for a catalogue image and `--image` for a template.
Status:
 it is the runner that already runs a suite on a rented machine of a chosen image,
 so it is a precedent for the way below and not a way of its own.

**`podman` machine,
 `krun`,
 `qemu` inside the gate's machine.**
 A container cannot create a user namespace whose uid map it may write in the gate's arrangement,
 but a virtual machine's kernel is that machine's own,
 and a nested VM would boot a kernel the project chose.
Status:
 it stands in principle and costs a hypervisor inside a rented machine,
 a nested-virtualisation flag the provider does not grant on every size,
 and a second kernel to keep.
It is the same answer as building an image (way W2) at a higher price.

### Every image the provider's catalogue offers

The catalogue was read on 2026-12-02 with `mise exec -- mvm --backend ovh sizes --image <shorthand> --location GRA11`
 (the log is `catalogue-image-shorthands-*.log` in the evidence folder),
 and the shorthands that have an active image there are `ubuntu`,
 `debian`,
 `fedora`,
 `rocky`,
 `alma` and `freebsd`,
 with `centos`,
 `oracle`,
 `opensuse`,
 `tumbleweed`,
 `arch`,
 `alpine` and `nixos` absent.
The versions present were read the same way:
 `ubuntu 22.04`,
 `24.04` and `26.04`,
 `debian 12` and `13`,
 `fedora 43` and `44`,
 `freebsd 14`,
 and `windows` (a server image,
 which is out of scope for this crate's tests).
What was measured (see "Step 4") is `ubuntu 26.04`,
 once as it comes and once after the newest kernel its own archive offers was installed,
 and `fedora 43`;
 the machines of the other images are listed in "What nobody measured".

A way built on an image of another distribution stands or falls on the kernel release it boots
 and on the `mvm` preparation's four pieces:
 `curl` and its digests,
 `tar`,
 the static `podman` archive,
 and the Node and pnpm tarballs,
 all of which the preparation downloads itself,
 so a distribution needs only those two programs.
Measured on the Fedora machine (see "Step 4"):
 the static `podman` release installed and answered `podman version 6.2.1`,
 and the arms ran under it.
The `mvm` README records one caveat for Fedora
 (`package/mvm/cli/README.md`,
 section "Fedora guests and SELinux"):
 SELinux refuses the confined guest agent the virtiofs share,
 so the template starts it through `/usr/bin/env`,
 which is why `mvm push` and `mvm exec` reach a Fedora guest at all.

### What an unconstrained budget buys

- A bare-metal machine of the provider's range,
  with the project's own kernel:
  way W1 below.
- An image of the project's own,
  baked once and uploaded to the provider as a private image:
  way W2 below.
- The four controls run on the machine outside the container,
  as a step of the gate:
  way W3 below.
- A gate that reports their absence and a control that proves them elsewhere:
  way W4 below.

### The four further ways, designed until one problem ended each or none did

**Way W1:
a bare-metal machine of the provider's own range.**
How it works:
 the gate's machine is a bare-metal server the provider rents by the month;
 the round installs the distribution and a kernel with the exemption,
 then runs the gate as it does today.
What ends it:
 nothing forbids it,
 and it costs a monthly bill where the gate now costs 0.307985 CAD an hour
 (read:
the record's section "One whole gate on that image,
and its cost"),
 plus a preparation the project has never run.
It stands,
and it is not ranked because it delivers nothing the ranked ways do not deliver for a gate.

**Way W2:
an image of the project's own,
made the way `mvm` makes its templates.**
How it works:
 a round bakes a qcow2 image with a kernel that carries the exemption and the guest agent a template needs,
 and uploads it to the provider's project as a private image;
 `mvm create --image <its whole name>` then boots it,
 because `selectImage` prefers a published image only when names collide
 (read:
`package/mvm/cli/src/backend/ovh/images.ts`,
`selectImage`,
 whose `isPublic` filter moves aside only a name a public image also carries).
What it gives up:
 the provider's own userland,
so the gate's image drifts from the one every other rented action boots,
 and a build-and-upload route the project has none of today:
 `mvm`'s cloud backend has calls that list and read images and none that add one
 (read:
`package/mvm/cli/src/backend/ovh/api-resources.ts`,
section "Flavors and images").
One example:
 the gate prints its own line naming the image and the kernel it booted,
 and the four print their own lines inside a container of the gate's bounds.
This is the way the record's own third way names as its second half.

**Way W3:
the four on the rented machine itself,
outside any container.**
How it works:
 one step of the gate runs the four by name in the tree the call already pushed,
 with the machine's own `/proc`,
 before the suite's container starts;
 the machine is destroyed after the gate.
What it gives up:
 the four run outside the gate's container and its bounds,
 so what they exercise is the machine's kernel and not the container the other controls run in,
 and the step needs the crate's test binary built on the machine.
It stands,
and it is ranked.

**Way W4:
the four where the exemption exists,
beside a gate that states their absence.**
How it works:
 a local task runs exactly the four on this workstation,
 whose `7.3.6-3-cachyos` carries the exemption,
 and the gate's container sets the acknowledgement of way R2 so the gate stays green.
What it gives up:
 a test binary built on the machine every round shares,
 which is the work the decision to rent machines took off it,
 and a proof on a rolling desktop kernel.
It stands,
and it is ranked.

## Step 4: what was measured on rented machines

Every machine was made by `mise exec -- mvm --backend ovh create`,
 with `--image` naming the catalogue image,
 and destroyed by `mise exec -- mvm --backend ovh destroy` before the next was made.
The commands and their whole output are in this page's evidence folder,
 under the names this section gives.

### `Ubuntu 26.04`: the kernel the gate's machine boots, and the refusal as it stands

Measured 2026-12-02T03:17:22Z to 2026-12-02T04:00:00Z,
 on one `c3-16-flex` machine (8 vCPUs,
 16 GiB),
 image `Ubuntu 26.04`,
 destroyed before the next machine was made.
The output is `machine-ubuntu-26-04-arms-and-mounts.out`,
 `machine-ubuntu-26-04-which-layer-refuses.out`,
 `machine-ubuntu-26-04-which-layer-refuses-second-read.out`,
 `machine-ubuntu-26-04-arms-of-the-container-options.out`,
 `machine-ubuntu-26-04-arms-unmask-alone.out`,
 `machine-ubuntu-26-04-upgraded-kernel-arms.out` and `machine-ubuntu-26-04-upgraded-kernel-arms-with-the-knob-answered.out`.

- The machine answers `Ubuntu 26.04 LTS` and kernel `7.0.0-28-generic`,
  which is the release the record's own measurement gives.
- The image carries `/usr/lib/sysctl.d/10-apparmor.conf`,
  whose line `kernel.apparmor_restrict_unprivileged_userns = 1` sets the knob on every boot
  (`machine-ubuntu-26-04-knob-writers.out`),
  and it read `1` for the first two hours of this machine's life.
- On the machine's own kernel,
  outside any container,
  all five arms succeed:
  `subset=pid` mounts (`SUBSET_MOUNTED`),
  a full procfs mounts at `/proc` (`FULL_MOUNTED`) and at a folder of the process's own (`FULL_ELSEWHERE_MOUNTED`),
  a tmpfs mounts (`TMPFS_MOUNTED`),
  `unshare --mount-proc` answers zero,
  and `/proc/sys/kernel/ns_last_pid` is writable (`COUNTER_WRITTEN`).
- Inside a container of the gate's own bounds,
  with `--security-opt apparmor=unconfined`,
  while the knob read `1`,
  the refusal was **not** the procfs rule:
  `unshare --user --map-root-user` failed before any mount,
  `unshare: write failed /proc/self/uid_map: Operation not permitted`,
  while `unshare --user` alone answered zero.
  That is the AppArmor restriction on unprivileged user namespaces:
  the container's root holds `CapEff: 00000000800405fb`,
  which has no `CAP_SYS_ADMIN`,
  and it carries the label `unconfined`,
  and `/etc/apparmor.d/unprivileged_userns`,
  the profile unconfined tasks transition to on that path,
  refuses every capability (`audit deny capability,`).
  Measured again with `--cap-add=SYS_ADMIN` and the same knob:
  the namespace is made and the refusal is the kernel's own later,
  `mount: /proc: fsmount() failed: VFS: Mount too revealing.`
- With the engine's own profile on (`containers-default-0.70.0 (enforce)`),
  the user namespace is made and the refusal is the engine's profile at the first mount,
  `unshare: cannot change root filesystem propagation: Permission denied`.
- With `--security-opt unmask=ALL` and the knob at `1`,
  the user namespace is still refused.
  With `unmask=ALL`,
  the capability added and the knob at `1`,
  the mount is refused as `VFS: Mount too revealing`.
- With the knob at `0`,
  as the shared preparation leaves a machine,
  `unmask=ALL` alone makes both mounts succeed
  (`SUBSET_MOUNTED`,
  `FULL_MOUNTED`),
  and so does `unmask=ALL` with the capability added.
  Unmasking only `/proc/sys` and `/proc/sysrq-trigger` is not enough:
  the restricted mount is still refused as `VFS: Mount too revealing`,
  because the tmpfs overmounts the engine makes over `/proc/kcore`,
  `/proc/keys`,
  `/proc/timer_list`,
  `/proc/acpi`,
  `/proc/scsi`,
  `/proc/interrupts` and `/proc/latency_stats` remain
  (`machine-ubuntu-26-04-what-unmasking-two-paths-reaches.out`).
- With `--privileged` and `apparmor=unconfined`,
  every arm succeeds,
  and the container's `/proc` carries no overmount at all.
- The newest kernel this machine's own archive offers was installed and booted
  (`machine-ubuntu-26-04-kernel-upgrade-and-restart.out`,
  `machine-ubuntu-26-04-kernel-after-upgrade.out`):
  `7.0.0-44-generic`,
  and the arms there answer exactly as `7.0.0-28-generic` does
  (`machine-ubuntu-26-04-upgraded-kernel-arms.out`),
  so the exemption is in neither 7.0 release.

What that means for the ways:
 the refusal the four meet has two layers on a gate machine,
 the AppArmor restriction on user namespaces and the engine's masking,
 and both must be answered before the mount is allowed.
The shared preparation answers the first on every gate machine;
 `unmask=ALL` answers the second;
 and no kernel in the catalogue was measured to answer both by itself.

### `Debian 13`: the catalogue's other Debian-family image

Not measured.
The machine was not asked for:
 its kernel is older than `7.0.0-28-generic`,
 which this page measured to refuse,
 and the question the way rests on is whether a kernel carries the exemption,
 which a release before the 2026 series cannot
 (read:
the troubleshooting record's section "A kernel without the `subset=pid` exemption refuses both views",
 whose source date for the series is 2026-04-27).
What would have to be run for it:
 `mise exec -- mvm --backend ovh create --image 'Debian 13' <a fresh name>`,
 then the `probe.sh` of this page's evidence folder,
 then `mise exec -- mvm --backend ovh destroy <that name>`.

### `Fedora 43`: the newest kernel a catalogue image was measured to boot

Measured 2026-12-02T03:48:20Z to 2026-12-02T04:05:00Z,
 on one `c3-16-flex` machine in the region `GRA11`,
 image `Fedora 43`,
 destroyed before the next machine was made.
The output is `machine-fedora-43-arms-and-mounts.out`.

- The machine answers `Fedora Linux 43 (Cloud Edition)` and kernel `7.1.5-101.fc43.x86_64`,
  which is newer than either Ubuntu 26.04 build this page measured.
- It carries no `kernel.apparmor_restrict_unprivileged_userns` and no `kernel.unprivileged_userns_clone`,
  and `user.max_user_namespaces` reads `62172`.
- The gate's static `podman` 6.2.1 installed and answered on it.
- On the machine's own kernel the five arms all succeed.
- In a container of the gate's bounds with nothing unmasked,
  the restricted mount and a full procfs are both refused,
  `mount: /proc: fsmount() failed: VFS: Mount too revealing.`,
  while a tmpfs in a namespace of the process's own mounts (`TMPFS_MOUNTED`).
- In the same container with `--security-opt unmask=ALL`,
  both mounts succeed (`SUBSET_MOUNTED`,
  `FULL_MOUNTED`).

So a 7.1 kernel refuses exactly as the two 7.0 ones do,
 and the exemption is in no kernel the catalogue was measured to boot.
A `Fedora 44` machine was asked for and never came up:
 it stayed in the provider's `BUILD` state for fourteen minutes and was destroyed,
 so it is listed in "What nobody measured".

### The four controls on a rented machine's own kernel, outside any container

Measured 2026-12-02 on a `c3-16-flex` machine of image `Ubuntu 26.04`,
 by four `native:rented:test` calls,
 each with one filter word,
 the log of each call in the evidence folder:

- `machine-ubuntu-26-04-four-controls-1-the-signal-goes-to-the-pinned-process.out`:
  1 test run,
  1 passed,
  12,121 skipped,
  `PASS [   0.051s] (1/1) monochromatic-git-policy-cli worktree_clone_forced_removal::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number`;
- `machine-ubuntu-26-04-four-controls-2-the-pin-names-the-process.out`:
  1 test run,
  1 passed,
  `PASS [   0.091s] (1/1) ... worktree_clone_forced_removal::blocker_end::tests::the_pin_names_the_process_and_not_its_number`;
- `machine-ubuntu-26-04-four-controls-3-the-stale-lock-writer.out`:
  1 test run,
  1 passed,
  `PASS [   0.124s] (1/1) ... lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone`;
- `machine-ubuntu-26-04-four-controls-4-the-commit-from-a-pid-namespace.out`:
  1 test run,
  1 passed,
  1,457 skipped,
  `PASS [   2.408s] (1/1) monochromatic-git-policy-cli::native_binary service_commit::a_commit_from_a_pid_namespace_lands`.

Each call took its own bound,
 and the four together took 627 seconds of the machine's time,
 most of it the crate's own cold build.
The whole log of a call is 431,014 bytes,
 almost all of it the `openssh` build the preparation runs;
 the file kept here holds the call's own lines,
 from its own `PASS` and `Summary` onward,
 and the byte count of the whole.

### The kernel packages a machine of `Ubuntu 26.04` can install

Measured 2026-12-02 with `apt-cache policy` on that machine
 (`machine-ubuntu-26-04-kernel-packages.out`):

- `linux-image-generic-hwe-26.04` and `linux-image-generic-7.0` both answer a candidate of `7.0.0-44.44`,
  from `resolute-updates` and `resolute-security`,
  with `7.0.0-14.14` from `resolute`.
So the archive a machine of that image can reach offers newer 7.0.x builds than the release it boots,
 and each of those is the same 7.0 series,
 whose exemption this page did not find in `7.0.0-28-generic`.

## Step 5: the ranking

### How every reason is graded

A reason below is one of three things,
and the grade is written beside it:

- **measured**:
  by a command whose output is in this page's evidence folder,
  or by a record this page names;
- **read**:
  from a named source at a named version,
  which for this repository means a path and a line;
- **inferred**:
  from the shape of the code or of the provider's offering,
  with no measurement of it.

The ranking is by what each way delivers for the gate's purpose:
 the four controls really run before a release,
 on a kernel like the ones people run.
What a way costs to build,
 and how closely it resembles what exists today,
 are stated and never decide a place.

### The ranking, with every reason

1. **A container that runs the four controls with the gate's bounds plus `--security-opt unmask=ALL`,
   with no capability added.**
   It delivers a container whose `/proc` carries no overmount,
   so the restricted mount the four make succeeds,
   on the gate's own image and on both kernels this page measured
   (measured:
   `machine-ubuntu-26-04-arms-of-the-container-options.out` and `machine-ubuntu-26-04-arms-unmask-alone.out`,
   arms K0 and K3,
   `SUBSET_MOUNTED` and `FULL_MOUNTED`).
   It gives up reading the machine's own `/proc/keys`,
   `/proc/timer_list`,
   `/proc/acpi`,
   `/proc/scsi` and `/proc/interrupts` from a container's root,
   which masking refuses today
   (measured:
   `machine-ubuntu-26-04-what-unmasking-every-path-reaches.out`,
   `75` lines of `/proc/keys` against `0` masked).
   It rests on the sysctl the shared preparation already writes on every gate machine
   (read:
   `bin/native-rented-machine-prepare.ts:441-443` and `bin/native-rented-gate.ts:195`;
   measured:
   the knob read `0` after a `native:rented:test` call,
   `machine-ubuntu-26-04-knob-and-package-log.out`).
2. **The four run on the rented machine itself,
   outside the container,
   as a step of the gate.**
   It delivers the four running today,
   on the kernel the gate's machine boots,
   with no start option changed
   (measured:
   `machine-ubuntu-26-04-four-controls-*`,
   four calls each passing on `7.0.0-28-generic`).
   It gives up the gate's container as the place they run,
   so what they prove is about the machine's kernel rather than about the gate's container
   (read:
   `src/native/testing/mounting_the_proc_of_this_pid_namespace.rs`,
   which mounts at `/proc` of whatever process runs it).
   *It ranks below way 1 because way 1 keeps the four inside a container of the gate's bounds,
   which is the environment every other control of the suite has,
   and way 2 puts them outside it*
   (read:
   the four read `/proc` and the gate's fixture root,
   which a container start replaces;
   measured:
   the fixture root is a `--tmpfs` the gate's start makes,
   `bin/native-gate-fixture-root.ts`).
3. **A kernel that carries the exemption,
   taken from the catalogue or from the image's own archive,
   with the gate stating the absence until one is found.**
   It delivers the four running with the container's reach unchanged,
   which no other way here does.
   It delivers nothing today:
   no catalogue image measured carries the exemption,
   and one of them runs a 7.1 kernel (`machine-fedora-43-arms-and-mounts.out`),
   while the image's own archive offers only 7.0.x builds
   (measured:
   `machine-ubuntu-26-04-kernel-packages.out`).
   *It ranks below way 2 because a way that runs the four today beats a way that waits for an image nobody has measured*,
   and it ranks above way 4 because the wait costs one constant and no new pipeline (read:
   `bin/native-rented-gate-machine-image.ts`,
   `RENTED_GATE_GUEST_IMAGE`).
4. **An image of the project's own,
   with a newer kernel,
   uploaded to the provider's catalogue.**
   It delivers the four running with the container's reach unchanged,
   on a kernel the project chooses and can name.
   It gives up the catalogue's own userland,
   and needs a build-and-upload route the project has none of:
   `mvm`'s cloud backend boots a catalogue image and has no command that adds one
   (read:
   `package/mvm/cli/src/backend/ovh/api-resources.ts`,
   whose image calls list and read,
   and `package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`,
   whose `--image` is the local backend's template).
   *It ranks below way 3 because way 3 asks one constant of the code the gate has,
   where way 4 asks a pipeline the project would have to build and keep,*
   and above way 5 because it keeps the four in the gate's container at all.
5. **The four run here,
   on this workstation's kernel,
   beside a gate that states their absence.**
   It delivers the four running today,
   on the one kernel in this account that was measured to carry the exemption
   (`7.3.6-3-cachyos`,
   read:
   `doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`,
   section "A kernel without the `subset=pid` exemption refuses both views"),
   and it keeps the gate green with four printed lines
   (read:
   `src/native/binary/binary_service_commit_tests.rs`,
   `entered_a_pid_namespace`,
   which is the shape).
   It gives up the machine the decision moved demanding work off
   (read:
   `doc/decision/owner-answers-of-2026-11-29-...`,
   section "Demanding work goes to rented machines"),
   and it proves the four on a rolling desktop kernel,
   which is unlike the kernels a release is meant for
   (inferred:
   no measurement of which kernels the project's users run exists).
   *It ranks below way 4 because way 4 keeps the proof inside the release's own machine,
   and above way 6 because it proves the four somewhere.*
6. **State the absence and prove the four nowhere.**
   It delivers a green gate.
   It gives up the four entirely,
   which the printed line only makes visible
   (read:
   `doc/decision/cli-git-strace-controls-fail-unless-the-absence-is-acknowledged.md`,
   section "Answer").

### The ways that fall, and the measurement that ends each

- **The engine's own AppArmor profile left on.**
  The user namespace is made and the profile refuses the first mount of the control's own,
  `unshare: cannot change root filesystem propagation: Permission denied`,
  which is the refusal 68 controls of the crate already answer
  (measured:
  `machine-ubuntu-26-04-which-layer-refuses.out`,
  arm B;
  read:
  `bin/native-rented-gate-images.ts`,
  `containerBoundsOf`).
- **Rootless engine on the gate machine (the record's way 4):**
  the refusal is the kernel's and the engine's,
  and a rootless engine's mode changes neither of them
  (measured:
  the container's `/proc` in a gate-bounds container carries twelve overmounts,
  `machine-ubuntu-26-04-arms-and-mounts.out`,
  and the mount is allowed only where they are gone,
  arm K3 of `machine-ubuntu-26-04-arms-of-the-container-options.out`;
  read:
  the troubleshooting record's section "The kernel restricts a procfs mount in a user namespace").
  It also costs three preparations the record names.
- **A looser start option or a procfs at another path (the record's way 5):**
  each variant was measured by the troubleshooting record's round,
  and this page adds one:
  `--cap-add=SYS_ADMIN` alone reaches the mount and is refused there
  (measured:
  `machine-ubuntu-26-04-arms-of-the-container-options.out`,
  arm K2,
  `mount: /proc: fsmount() failed: VFS: Mount too revealing.`).
- **`--security-opt unmask=ALL` alone,
  on a machine whose preparation has not run:**
  it does not make the four run,
  because the container's user namespace is refused before any mount
  (measured:
  `machine-ubuntu-26-04-which-layer-refuses.out`,
  arm A,
  `unshare: write failed /proc/self/uid_map: Operation not permitted`).
  On the machine the gate prepares the same option does make them run,
  which is why it is the first way of the ranking and not one that falls.
- **Unmasking only `/proc/sys` and `/proc/sysrq-trigger`,
  which would give up less:**
  the restricted mount is still refused
  (measured:
  `machine-ubuntu-26-04-what-unmasking-two-paths-reaches.out`,
  `... fsmount() failed: VFS: Mount too revealing.`),
  because the tmpfs overmounts over `/proc/kcore`,
  `/proc/keys`,
  `/proc/timer_list`,
  `/proc/acpi`,
  `/proc/scsi`,
  `/proc/interrupts` and `/proc/latency_stats` are what the kernel counts.
- **A rewrite of three of the four so they read the container's own `/proc` rather than mounting one:**
  it stands for the pin control and the writer control,
  whose numbers the container's own table carries in each process's `NSpid` line,
  and it falls for the commit control,
  whose claim is that a client reads a procfs with no `/proc/sys`
  (read:
  `src/native/binary/binary_service_commit_tests.rs`,
  which asserts `ProcessIdentityError::BootUnavailable` from inside the namespace).
  So it reaches three of four and is not an option of the question below.

### The same ranking with every inferred reason set aside

One place in the ranking rests on an inferred reason:
 way 5's place rests on "a rolling desktop kernel is unlike the kernels people run",
 and every other reason of that pair is read or measured.
Set that reason aside and way 5 delivers more than way 3 does today:
 the four run,
 against a wait that has no measured endpoint.
So the ranking with inferred reasons set aside is 1,
 2,
 5,
 3,
 4,
 6,
 and the two rankings differ in one place,
 where way 5 and way 3 swap.

## Step 6: the question as it would be asked

Two questions,
 because they are separable:
 the way the four should run,
 and what `main` should read until that way lands.
Either can be answered first,
 and taking the second does not settle the first.

### Question 1: how should the four controls run?

The git wrapper's gate runs the crate's whole suite in containers on a rented machine
 (12,122 controls in the library's target and 1,458 in the executable's target,
 counted by nextest's own skip lines on the tree this page was measured against).
Four of its controls want a `/proc` of a process-ID namespace of their own:
 they start a child that makes a namespace of its own and mounts a restricted procfs there,
 and they then read and signal processes through it.
Three of the four prove that a signal goes to a pinned process rather than to a task that took its number,
 and that a lock file naming a number nobody else answers for is not judged stale;
 the fourth proves that a commit made by a client whose procfs holds no `/proc/sys` still lands.
On the gate's machine that mount is refused,
 `a procfs of this PID namespace is mounted at /proc: Operation not permitted`,
 for two reasons:
 the machine's kernel `7.0.0-28` does not let a user namespace mount a procfs whose instance the mount can see part of,
 and the container engine mounts files over parts of the container's `/proc`,
 so the instance is never fully visible there.
Until one of the options below is taken,
 every gate on `main` reads red on those four,
 and no release is gated on a green suite.

The options,
 best first:

**Option A (Recommended):
 a container that runs only those four controls,
 started with the gate's own bounds plus `--security-opt unmask=ALL`.**
How it works:
 the gate's suite container starts as it does today;
 a second container,
 with the same four bounds and its own image start,
 runs exactly the four controls;
 `--security-opt unmask=ALL` stops the engine mounting anything over the container's `/proc`,
 so the restricted procfs a control mounts is fully visible to the kernel and the mount is allowed;
 the container's root can make the user namespace because the shared preparation writes
 `kernel.apparmor_restrict_unprivileged_userns=0` on every machine before the gate starts.
If you want the four to run even when that sysctl reads `1`,
 one more flag,
 `--cap-add=SYS_ADMIN`,
 answers the restriction directly.
What it stores for good:
 two start lines in the gate's program,
 a second container in the start-sites list,
 and the record that says why the four have a container of their own.
What it gives up:
 that one container's root reads the gate machine's own `/proc/keys`,
 `/proc/timer_list`,
 `/proc/acpi`,
 `/proc/scsi` and `/proc/interrupts`,
 which the engine masks today,
 and its `/proc/kcore` exists again (unreadable without `CAP_SYS_RAWIO`),
 while a write to the machine's `/proc/sys` is still refused;
 with `--cap-add=SYS_ADMIN` added,
 that root instead writes the machine's sysctls,
 which this page measured (`kernel.printk` and `kernel.ns_last_pid` both took the value written).
The machine is destroyed after the gate,
 and the four controls' proof then rests on a container that is less confined than the suite's.
What it rests on:
 the preparation's sysctl;
 a machine whose knob reads `1` during the gate refuses the user namespace and the four fail again.
One example:
 the suite's own thirteen thousand tests print what they print today,
 and the second container's log holds `the pin's signal=esrch`,
 `the taker=alive`,
 `the stage's kills=0`,
 `the lock a pid file names that number for=left, and its judgement is Unproven`
 and `PID NAMESPACE CONTROL RAN:`,
 with no line saying a procfs could not be mounted.
Measured on a machine of the gate's image on 2026-12-02,
 on `7.0.0-28-generic` and on `7.0.0-44-generic`:
 with `unmask=ALL` the restricted mount and a full procfs both succeed,
 with the gate's options as they stand today neither does,
 and without the preparation's sysctl the user namespace itself is refused.

**Option B:
 run the four on the rented machine itself,
 outside the container,
 as a step of the gate before the suite.**
How it works:
 the gate's program gains one step that runs those four by name in the tree it already pushed to the machine,
 with the machine's own `/proc`,
 before the suite's container starts.
What it stores for good:
 one step in the gate's program and the machine's own test tree,
 and no container option anywhere.
What it gives up:
 the four no longer run in a container,
 so they run without the gate's memory,
 CPU and process bounds and without the engine's confinement,
 and a failure there says nothing about the container the other thirteen thousand tests run in.
One example:
 the step's log prints `PASS` for each of the four by name and the suite's container then starts as today.
Measured on 2026-12-02:
 each of the four passes on a machine of the gate's image,
 run outside any container.

**Option C:
 take a kernel that carries the exemption,
 and let the gate print the four as not run until one exists.**
How it works:
 the gate's machine keeps its image;
 when the provider's catalogue publishes an image whose kernel carries the exemption,
 or the image's own archive offers such a kernel,
 the gate's image constant moves and the four run with no start option changed;
 until then the four print one line each naming the refusal and pass under an acknowledgement the gate's container sets.
What it stores for good:
 one constant,
 and four `CONTROL NOT RUN` sites with their acknowledgement variable.
What it gives up:
 the four today,
 and their proof is then a kernel that exists rather than one that exists here;
 a green gate means four controls never ran,
 which only the printed line keeps visible.
One example:
 a gate run prints four lines naming what they did not prove and passes;
 on the day a kernel with the exemption lands,
 the same four print their own lines instead.
Measured on 2026-12-02:
 the image's own archive offers `7.0.0-44.44`,
 still the 7.0 series,
 and no catalogue image measured carries the exemption.

**Option D:
build the project's own image with a newer kernel and boot it from the provider's catalogue.**
How it works:
 a round bakes a disk image with a kernel that carries the exemption,
 uploads it to the provider as a private image,
 and the gate's `--guest-image` names it.
What it stores for good:
 an image recipe,
an image the provider keeps,
and a constant naming it.
What it gives up:
 the catalogue image's userland,
 which then drifts from the one `Ubuntu 26.04` gives every other rented action,
 and a build-and-upload route the project has none of today.
One example:
 the gate prints its own line naming the image and the kernel,
and the four print their own lines inside the container.
Not measured:
 no such image was built or booted.

**Option E:
run the four here on this workstation,
and let the gate print them as not run.**
How it works:
 a local step runs exactly those four on this workstation's kernel,
 which carries the exemption,
and the gate keeps running on its rented machine with the four acknowledged as not run there.
What it stores for good:
 one local step and the four `CONTROL NOT RUN` sites of Option C.
What it gives up:
 a build of the crate's test binary on the machine every round shares,
 which is what the decision to rent machines exists to avoid,
 and a proof on a rolling desktop kernel rather than on a release kernel.
One example:
 the local step prints the four controls' own lines and the gate's log prints four lines naming their absence.

**Option F:
state their absence and prove them nowhere.**
How it works:
 the four print one line each and pass under an acknowledgement the gate sets.
What it stores for good:
 four `CONTROL NOT RUN` sites and one variable.
What it gives up:
 the four controls' proof entirely.
One example:
 every gate is green and four lines say what did not run.

The ranking with the reason for each adjacent pair,
 as the reason stands without this page:

- A above B:
  A keeps the four inside a container of the gate's bounds,
  like every other control,
  and B does not;
  A's reach is one container's,
  while B's is the machine's own session.
- B above C:
  B runs the four today,
  which was measured,
  and C runs them on no measured kernel today.
- C above D:
  C asks one constant of the code the gate has,
  and D asks a build-and-upload route the project would have to keep.
- D above E:
  D keeps the four in the gate's own machine and kernel,
  and E moves the proof to the workstation.
- E above F:
  E proves the four somewhere,
  and F proves them nowhere.

One thing this question does not offer as an alternative,
 because it reaches only three of the four:
 a rewrite of the pin control and the writer control so they read the container's own `/proc` instead of mounting one
 (see "Step 5").
It is a real saving for three of them and it cannot reach the commit control,
 whose claim is that a client reads a procfs holding no `/proc/sys`.

### Question 2: what should `main` read until the chosen way lands?

This is separable from Question 1 and can be answered in either order.

**Option 2A (Recommended):
 the four print one line each and pass,
 under a variable the gate sets,
 and the line is removed when the chosen way lands.**
How it works:
 each of the four asks whether its mount succeeded,
 prints `CONTROL NOT RUN` naming the refusal when it did not,
 and passes;
 the gate's container sets the variable.
What it stores for good:
 four lines and one variable,
 which the way's own commit removes.
What it gives up:
 a green gate that means four controls did not run,
 which a person reads from the four lines.
One example:
 today's gate log holds four `CONTROL NOT RUN` lines and one summary line saying the suite passed.

**Option 2B:
`main` keeps reading red on those four until the chosen way lands.**
How it works:
 nothing changes;
 every gate on `main` fails those four.
What it stores for good:
 nothing.
What it gives up:
 the gate's green signal for everything else,
 because a suite with four known failures cannot tell a new failure from the four.

2A above 2B:
2A keeps the gate able to show a new failure,
and 2B cannot.
Taking 2A does not settle Question 1,
 and taking 2B does not either.

## Step 7: what nobody measured, and what this page did not check

### What nobody measured

- **Whether the four controls pass in a gate container that has `unmask=ALL`.**
  This page measured the restricted mount and a full procfs succeeding in such a container,
  on three kernels,
  not the four controls running in it.
  Bears on the pair A above B:
  the mount is the four's first act,
  and the four's own run is one step past it.
- **Whether `7.0.0-44.44`,
  the newest kernel the image's own archive offers,
  carries the exemption.**
  This page installed that build and ran the arms on it,
  and the mounting was refused there exactly as on `7.0.0-28-generic`
  (`machine-ubuntu-26-04-upgraded-kernel-arms.out`),
  so the exemption is in neither 7.0 build the image's archive offers.
  Bears on the pair B above C.
- **Whether a Ubuntu point release beyond `7.0.0-44.44` carries it,
  and whether any other catalogue image does.**
  Debian 12 and 13,
  Rocky 9 and 10,
  and Alma 9 and 10 were not measured;
  their kernels are older than the `7.0.0-28` this page measured,
  and a Fedora 44 machine stayed in the provider's `BUILD` state for fourteen minutes and was destroyed unmeasured,
  so the only newer kernel measured is Fedora 43's `7.1.5`,
  which refuses.
  Bears on the pair B above C.
- **Whether an image the project built could be booted by the provider.**
  No such image was built,
  uploaded or booted.
  Bears on the pair C above D.
- **What a gate costs with a second container.**
  One whole gate was measured at 1,494 seconds on a machine a `checks` call had prepared
  (read:
  the record,
  section "One whole gate on that image,
  and its cost"),
  and the second container's own start was not measured inside a gate.
  Bears on nothing in the ranking,
  and a person choosing A wants it.
- **Whether the four controls pass in a gate container that has `unmask=ALL`.**
  This page measured the restricted mount and a full procfs succeeding in such a container,
  on three kernels,
  not the four controls running in it.
  Bears on A:
  the mount is the four's first act,
  and the four's own run is one step past it.

### What this page did not check

- It ran no whole gate,
  and it compiled no part of the crate on this workstation.
- It did not read the kernel's source for `mount_too_revealing` beyond what the troubleshooting record quotes.
- It measured no machine of the recipe's own default image `Ubuntu 24.04`,
  whose kernel the guide and the record both name,
  and whose `NS_GET_ID` refusal the guide records.
- It did not measure the provider's quotas or what a larger size changes,
  because a size changes no kernel.
- It did not verify the date the record's measurements were made beyond the record's own note;
  the local date of its own measurements is the clock's,
  and the page says so where it cites them.
- It ran the crate's own `native:rented:check` and `native:rented:clippy` on one of its machines,
  both exit 0,
  to show that the tree it measured against builds and lints there,
  and its logs are in this page's evidence folder;
  neither of those runs is a whole gate,
  and neither compiles anything on this workstation.

## The evidence, and where each piece of it lives

Every command this page measured with,
 and its whole output,
 are in the folder beside this page:
 `doc/planning/cli-git-the-four-controls-the-gates-container-refuses-a-procfs-to-and-the-ways-to-run-them-evidence/`.
Its `README.md` names each file,
 the command that made it and the question it answers.
The folder holds no listing of any machine but this round's own,
 and every machine it names was destroyed before the page was committed.
A reader who wants to repeat a measurement starts at the README,
 which names the script,
 the image and the arguments for each.

## The way that was taken, and who took it (note of 2026-12-02T01:52:28-05:00)

The round named by the branch
 `fix/git-policy-cli-the-gate-runs-its-four-pid-namespace-controls-on-the-rented-machine-outside-the-containers`
 took the way Option 1 of Question 1 names,
 which is the way W3 and Option B of "Step 2" and "Step 3" name:
 the four run on the rented machine itself,
 outside the containers,
 as a named step of the gate,
 and the suite's image states the absence of the place it cannot give them,
 as its btrfs and ZFS controls already do.
The owner may veto this choice,
 and nothing of the other ways this page measures is foreclosed by it:
 no start option,
 no capability and no AppArmor setting of any container changes,
 and a later way that puts the four back inside a container of the gate's bounds removes one step and one variable.

The second pass read of 2026-12-02,
 kept beside this page as `review-of-2026-12-02-a-second-pass-read-that-was-not-ready.md`,
 returned "not ready" with nine findings and recommended this way as the one that is measured and widens nothing.
Its other findings were left as they are because the choice is made:
the round corrected no line of this page,
 added this note and nothing else,
 and the review's nine findings remain open for the page a later round rewrites.
