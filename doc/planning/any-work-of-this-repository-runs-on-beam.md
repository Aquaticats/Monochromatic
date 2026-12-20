# Any work of this repository runs on Beam

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-17,
with no owner acceptance cited.
What is done:
`mvm --backend beam run-commit` runs any command line on a fresh Beam machine
in a checkout of the current pushed commit,
streams its output,
returns its exit code,
brings back files named with `--pull`,
and keeps the prepared toolchain,
checkout and ignored build folders in a per-worktree Beam template between runs
while destroying the machine at the end of every run.
A dozen real repository tasks were run through it or through
`task-run` and `mise run` on the same machine,
and first and second runs of one TypeScript and one Rust package were timed
from the command start to the first test.
What is checked:
the real Beam commands in the run's log folder,
the package's built tests,
type check and lint,
a real run that printed standard output and standard error and exited 7,
which returned 7 and destroyed its machine,
and the machine listings the run ended with.
What is open:
the owner's decision on the recommended shape,
pruning persistent worktree templates when their worktrees disappear,
and the remaining toolchain preparation for Android and ZFS/Btrfs guests.

## What the command does

`mvm --backend beam run-commit [--name NAME] [--prefix LETTERS] [--vcpus N] [--memory GIB] [--pull PATH]... -- COMMAND...`
lives in `package/mvm/cli/src/backend/beam/`.
It reads the worktree's `HEAD`,
its configured remote and the anonymous URL
with credentials removed,
refuses uncommitted or untracked changes and a
commit the remote does not hold,
and only then creates a fresh Beam machine.
The guest checks out the exact commit with a shallow anonymous fetch,
resets tracked files,
deletes untracked non-ignored files and keeps ignored files,
so dependency and build folders stay in the worktree's template.
The command streams the guest command's output unchanged and exits with its
status;
its own progress goes to standard error.
Each `--pull PATH` names a guest file to copy to the caller's working folder
under its file name before the machine is destroyed,
and a run whose command succeeded exits 1 when a named file could not come back.
A run without `--name` derives its template name from the canonical path of its
worktree as a twelve-character hash under `wt-` or the two-letter `--prefix`:
the same worktree finds its warm template again and another worktree never does,
and the name shows no account or folder path.
A run with `--name` uses that name for the template.
Every run makes an ephemeral machine with a random suffix under the prefix,
boots it from the template when the template exists,
replaces the template with the run's root before the end,
and destroys the machine on success,
failure or a signal,
so no machine stays alive between runs.
A template update failure is logged and leaves the command's status and output alone.
A failed,
interrupted or unreadable create removes no machine because it cannot
know whether a machine of that name is its own;
its message names `mvm --backend beam list` and `mvm --backend beam destroy <name>`.
A second local caller of one template is refused before it writes the checkout,
with a message saying to wait or use another `--name`;
the guest script also holds `flock` on the checkout,
and a caller killed in the
middle leaves only a lock the next caller clears when the old owner is gone.

## Which work runs there

All times are wall clock on the round's `qd-` machine,
a 4 vCPU,
8 GiB spot
machine with Node,
pnpm,
Rust,
mise and podman prepared once,
against the same
task run on this workstation.
Ratios are there divided by here.

- `//package/logger/core:build`:
  1.206 s there against 3.024 s here (0.40).
- `//package/logger/core:test:unit`:
  5.454 s against 5.789 s (0.94).
- `//package/logger/core:lint:types`:
  0.433 s against 0.902 s (0.48).
- `//package/logger/core:lint:oxlint`:
  1.313 s against 5.195 s (0.25).
- `//package/jsonc-edit/core-rust:lint`:
  0.724 s against 2.509 s (0.29).
- `//package/jsonc-edit/core-rust:test`:
  1.331 s against 3.553 s (0.37),
  with 91 tests passed.
- `//package/nested-wayland-session/cli:build`:
  120.753 s there in the
  podman container path against 162.462 s here on the host libraries (0.74).
  On Beam the machine has no `pkg-config` dev libraries,
  so the task took its
  container branch;
  `CONTAINER_LIMIT_DISK_WEIGHT=off` was needed because the
  Beam VM cgroup has no `io.weight` file,
  the documented switch for runners
  without the io controller.
  Without it the task failed after 91.684 s.
- `//package/music-player/design:test:offline-pages:render`:
  9.865 s against
  12.905 s (0.76),
  after installing `agent-browser`,
  Chrome and its system
  libraries.
  It reported 97 pages and 906 requests all inside the tree.
- `//package/music-player/android-app:build`:
  failed after 0.296 s because
  `ANDROID_HOME` was unset.
  The task's own documentation names the needed
  preparation:
  JDK 21,
  the Android SDK packages platforms/android-37.2,
  build-tools/37.0.0,
  ndk/29.0.13846066,
  platform-tools,
  cargo-ndk and the
  Rust Android targets,
  about 2.9 GB before Gradle downloads.
- Root `//:lint:oxlint` (`mise run lint:oxlint`):
  the Beam machine finished
  after 287.128 s with exit status 1 and a large existing-finding report;
  the same task did not finish on this workstation within 600 s and was stopped.
  The task is repository-wide and is not a pass/fail of this pilot.
- A podman smoke run (`podman run --rm --cpus=2 --memory=2g` on Ubuntu) passed
  on the Beam VM once podman was installed.
- `//package/env-local-json/core:test:container` failed both here and there:
  here because the container inherited the worktree path as its working
  directory and that path is absent inside the container,
  there also after
  `CONTAINER_LIMIT_DISK_WEIGHT=off` with the same path failure;
  without the switch it failed first on `io.weight`.

First preparation on the round's machine took 21 s for Node and pnpm and a
frozen workspace install,
156 s for Rust and nextest,
and further time for
mise,
podman,
Java,
Chrome and its dependencies.
Warm named machines paid no
preparation again;
a fresh ephemeral machine added roughly 44 s for its first
shallow checkout and podman/browser setup in the larger cases.

## Which kind of machine

Measured on the same simple probe (`id`,
`uname`,
`/etc/os-release`,
filesystems,
`/dev`,
tools) and the same marker file:

- Plain container sandbox (`use_vm=False`):
  create 360 ms,
  first command 5.328 s,
  repeated empty commands 0.285 to 1.570 s,
  snapshot to a filesystem
  image 21.064 s,
  restore create 0.338 s and first command 5.489 s;
  the marker survived.
  Kernel is gVisor 4.19.0,
  cgroups are v1,
  `/dev/core` and `/dev/kvm` and `/dev/dri` are absent,
  and only `tar` was among the tools
  probed.
  It cannot run podman and lacks calls the wrapper's tests need
  (the earlier measurement in `package/git-policy/cli/doc/` records
  `openat2` and cgroup v1 failures).
- Virtual sandbox with its own kernel (`use_vm=True`):
  create 101 ms,
  first command 630 ms,
  repeated 0.254 to 0.279 s,
  snapshot 39.389 s,
  restore create 0.482 s and first command 2.175 s;
  the marker survived.
  Kernel 6.18.64,
  Ubuntu 24.04.5,
  `/dev/stdin`,
  `/dev/stdout`,
  `/dev/stderr` and `/dev/fd`
  absent,
  no `curl`,
  `git`,
  `node` or `podman` preinstalled.
- Virtual machine:
  create about 1.5 s for 4 vCPU,
  8 GiB spot,
  first checkout about 44 s on a fresh machine,
  then command overhead of the order of one to
  three seconds on a warm named machine.
  A paused machine keeps its disk,
  memory and running process and costs no compute on Beam's price page;
  a prepared Beam template with a fresh machine per run is the repeated-run shape
  that keeps no machine alive.
- Price:
  at mvm's published rates read on 2026-12-15,
  4 vCPU and 8 GiB is
  0.0360 USD per hour on spot,
  0.0880 USD per hour on shared and 0.2800 USD
  per hour on performance,
  excluding tax.
  Sandboxes and serverless counts
  share the account's concurrent vCPU allowance.
- Recommendation:
  use the virtual machine for the general runner,
  as today's wrapper steps do.
  It is the only kind that can run podman,
  a browser with
  system libraries,
  a Rust crate and the wrapper's kernel-facing tests
  without extra sandbox workarounds;
  sandboxes are faster at start and image
  restore but lose `/dev` entries,
  tools and cgroup compatibility.
  Use the plain container only for tasks that need neither podman nor container
  internals and can take a prepared image.

## What the template cache costs and saves

Measured on 2026-12-17 on 4 vCPU and 8 GiB spot machines under the round's `hm`
prefix:

- First TypeScript package run (`//package/logger/core:build` then `:test:unit`
  through `run-commit`):
  159.7 s from the first mvm log to the host end,
  with machine create 2.1 s,
  checkout plus toolchain and workspace preparation 102.3 s,
  build 0.23 s,
  tests 5.32 s,
  template save 28.5 s and destroy 20.3 s.
  No C compiler was installed for this package.
- Second TypeScript run of the same worktree template:
  54.6 s total,
  with machine create 4.5 s,
  boot from template plus checkout and checks 6.9 s,
  build 0.66 s,
  tests 14.3 s,
  template removal and save 11.8 s,
  destroy 12.1 s,
  and no toolchain download or `pnpm install`.
- First Rust package run (`package/jsonc-edit/core-rust`,
  `cargo nextest run --release --no-run` then `run --release`):
  171.6 s total,
  with machine create 1.7 s,
  minimal apt `gcc libc6-dev make` plus toolchain preparation 137.2 s,
  build 1.47 s,
  tests 0.12 s,
  template save 14.6 s and destroy 11.3 s.
- Second Rust run:
  87.1 s total,
  of which 51.5 s was the preflight before mvm logged the template lookup
  (a bare `beam vm template list` took 3.84 s afterwards),
  then machine create 4.4 s,
  boot from template and checkout 4.9 s,
  build 1.47 s,
  tests 0.26 s,
  template removal and save 13.4 s,
  destroy 10.2 s.
- Local comparison on this workstation:
  the TypeScript build and unit tests took 6.3 s;
  `mise run //package/jsonc-edit/core-rust:test` took 7.7 s.
- One `--pull /root/pulled-1m.bin` landed as `pulled-1m.bin` in the caller's
  working folder;
  command end to template removal was 11.6 s for the 1,048,576-byte file.
  Direct `mvm pull` measurements were 24.9 s for 1 MB,
  27.1 s for 10 MB and 50.6 s for 100 MB;
  `beam cp` on a Beam volume took 4.3 s up and 6.1 s down for 100 MB.

Findings:

- A Beam template carries the prepared toolchain,
  checkout and ignored build folders without keeping a machine alive,
  and boots in a few seconds instead of repeating preparation.
  Saving the template and destroying the machine cost about 10 to 30 s per run.
- The volume route was rejected:
  a Beam volume mounted at `/root` is virtiofs,
  and checkout and boot stalled on its small writes.
- The Beam machine's cgroup v2 has no `io.weight` file and the kernel has no
  btrfs;
  `container-limit-core` already detects the missing file and omits the weight
  with one stderr line.
  A later probe confirmed Beam's kernel 6.18.64 has no iocost or BFQ and no
  `io.weight` file,
  and `workload.slice` enables only the `memory` controller,
  so `run-commit` keeps sending its guest script with no disk weight;
  the readings and what would change that are in
  `package/mvm/cli/doc/what-disk-weight-a-beam-machines-work-carries.md`.
- A raw `beam vm exec` answer of 100 MB fails with gRPC `ResourceExhausted`
  above 16 MiB;
  `beamPull` reads 6 MiB base64 chunks through exec,
  so a small file pays per-call overhead plus one stat.
- First runs pay about 160 to 170 s of toolchain and workspace preparation;
  later runs of one template pay about 40 to 55 s of machine,
  template and teardown overhead,
  so work that finishes faster locally stays local.

## Unfinished work and pushes

The command refuses a worktree with uncommitted or untracked changes and a
commit the remote does not yet hold,
naming the push command in the refusal.
In this repository a commit's auto-push reached GitHub in 8.9 s from the commit
command's start to `git ls-remote` showing the hash.
Recommendation:
keep the refusal.
Only a pushed public commit may reach a
machine,
so a caller that edited files must commit and push;
the printed command
and the measured auto-push delay make that a short step.
Allowing a dirty
worktree would put unpublished files on a rented machine and break the
anonymous checkout.

## Many callers at once

A call without `--name` gets a stable worktree name:
a hash of the canonical
worktree path under `wt-` or the two-letter prefix (`--prefix qd` gives
`qd-` plus twelve hexadecimal characters,
short enough for Beam's machine-name
limit and hiding the account and folder).
Two real calls in one worktree used the same name,
the first creating it in
47.007 s and the second reusing the standing machine in 6.028 s;
a real call from another clean worktree used a different name and created its
own machine in 37.524 s.
The derived name is 12 hexadecimal characters rather than the first trial's 32:
Beam refused a 40-character full name with its 24-character name limit,
so the name length was shortened until real calls succeeded.

The name-conflict fault measured on 2026-12-16 is fixed:
a real pair of simultaneous `mvm --backend beam create` calls for one name had
one succeed in 2.729 s and the other refuse in 1.947 s with `name already
exists` and the list/destroy commands;
the listing taken before cleanup still held the successful machine,
so the refused caller no longer removed another caller's machine.
The stand-in control `leaves a standing machine alone when a same-name create
is refused` failed without the fix (`expected undefined not to be undefined`
for the standing machine) and passes with it.

Two real callers on one standing machine no longer write its checkout at once:
one caller running a command held the per-machine lock;
the second was refused
in 1.463 s with `already running another command` and the message naming wait
and another `--name`;
the first finished in 15.439 s and the next call then
succeeded in 6.415 s.
After a caller was killed with SIGKILL while holding the lock,
the next call
cleared the dead owner's lock and succeeded in 42.334 s (the normal guest
checkout/reset cost),
so the lock did not stand in the way for good.
The guest script also holds `flock --nonblock 9` around the checkout and
command,
so a caller on another host is kept out by the kernel lock,
which is released when the guest process ends.
The stand-in controls for the local lock and the guest script failed without
the change (`expected +0 to not equal +0` for the second caller and the script
without `exec 9>`/`flock`),
and pass with it.

Beam's own account limit is a plan limit on concurrent vCPUs,
the total CPU
running across VMs,
sandboxes and serverless workloads,
not a container count;
Beam's pricing page read on 2026-12-17 lists the plan ceilings and says paused
and stopped VMs do not count.
No such number is written into this code,
and the Beam CLI's `whoami` and tier catalog do not report the active plan's
limit,
so the runner must take it from Beam's refusal or a configured ceiling
rather than guessing one.

## What cannot run there today

- Btrfs tests now run on a Beam machine.
  The running kernel's `/proc/config.gz` has `CONFIG_MODULES=y`,
  `CONFIG_MODVERSIONS` and `CONFIG_MODULE_SIG` unset,
  and `CONFIG_BTRFS_FS` unset.
  The preparation builds btrfs and the modules its Kconfig selects from the kernel.org tarball of the running
  release with that release's configuration,
  checks the tarball against kernel.org's `sha256sums.asc`,
  builds a fallback for `blkcg_punt_bio_submit` when the running kernel lacks `CONFIG_BLK_CGROUP_PUNT_BIO`,
  keeps them under `/opt/btrfs-modules/<release>` and loads them with `insmod`.
  `native:rented:test` with the filter `btrfs` ran these tests there.
  The ZFS guest recipe now prepares a Beam machine's running release on its own:
  it builds the running kernel's headers from kernel.org's source when the image carries none,
  builds OpenZFS 2.4.4 against them,
  and writes the BTF files the layout gate reads where the kernel exposes none,
  as the record `doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md`
  measured.
  Its root and delegated binding suites ran on one Beam spot machine on 2026-12-19;
  a guest arm that needs a reboot still runs on a backend that can power-cycle its guest.
- Graphics card:
  no `/dev/dri`,
  no `nvidia-smi` and no DRM node on the CPU
  machine.
  A GPU-workload unit or a machine with a passed-through GPU is
  needed;
  the pilot does not request one.
- Desktop session:
  the machine is made with `--no-desktop`,
  and no Xorg,
  GNOME,
  Sway or Weston binary was present;
  the nested Wayland compositor
  task can build in podman but its runtime needs a GPU/display.
  A Beam VM
  made with a desktop flag or a separate display-capable machine is needed.
- Android emulator:
  `/dev/kvm` is absent and `/proc/cpuinfo` shows no
  virtualization flag,
  so hardware emulation cannot start;
  the Android build
  also needs the SDK/NDK,
  JDK 21,
  cargo-ndk and Rust Android targets named
  above.
  Emulator tests stay on a machine with KVM or a real device.
- Anything needing a key or password:
  no key,
  token or password of this
  computer goes to a machine;
  the guest fetches only the public remote
  anonymously,
  so tests needing sops,
  provider APIs or release credentials
  cannot run there without a separate,
  explicitly approved broker.
  Keep them local.
- Running coding agents themselves is not part of this pilot because it would
  put the model providers' keys on a rented machine.
  It would take a broker
  that substitutes placeholders in outbound request headers on approved hosts
  (Beam's brokered secrets are one such surface),
  a host-side network relay,
  or a guest that holds no provider credential;
  that is a separate design and was
  not built here.

## Steps from here to the whole, smallest first

1. Named result files now come back through `--pull` with `beamPull`
   (base64 chunks over exec);
   a binary transfer such as `beam cp` on a volume could still shorten a large
   file,
   though the volume route stalled on checkout.
2. Decide how persistent worktree templates are pruned when their worktree
   disappears,
   and make the second caller's message name the template a person
   can inspect or remove.
3. Prepared toolchain,
   checkout and ignored build folders are kept in the
   worktree's Beam template;
   browser and Android SDK/NDK preparation still repeats on a fresh template.
4. Choose the machine kind per task from a measured capability table,
   keeping the VM as the default and the sandbox only for independently verified jobs.
5. Wire task-run or the future task runner to the command by passing the task
   command line unchanged,
   never by teaching this command task names.
6. Handle the excluded classes explicitly:
   own-kernel guests for Btrfs and ZFS,
   GPU/desktop machines for graphics and display,
   KVM machines for emulators,
   and local execution or an approved broker for credentials.
