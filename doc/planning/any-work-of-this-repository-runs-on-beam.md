# Any work of this repository runs on Beam

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-17,
with no owner acceptance cited.
What is done:
`mvm --backend beam run-commit` runs any command line on a Beam machine in a
checkout of the current pushed commit,
streams its output and returns its exit
code,
and a dozen real repository tasks were run through it or through
`task-run` and `mise run` on the same machine.
What is checked:
the real Beam commands in the run's log folder,
the package's built tests,
type check and lint,
and the machine listings the run ended with.
What is open:
the owner's decision on the recommended shape,
named result files,
pruning persistent worktree machines when their worktrees disappear,
and the remaining toolchain preparation for Android and ZFS/Btrfs guests.

## What the command does

`mvm --backend beam run-commit [--name NAME] [--prefix LETTERS] [--vcpus N] [--memory GIB] -- COMMAND...`
lives in `package/mvm/cli/src/backend/beam/`.
It reads the worktree's `HEAD`,
its configured remote and the anonymous URL
with credentials removed,
refuses uncommitted or untracked changes and a
commit the remote does not hold,
and only then creates or reuses a Beam
machine.
The guest checks out the exact commit with a shallow anonymous fetch,
resets tracked files,
deletes untracked non-ignored files and keeps ignored files,
so dependency and build folders survive on a named machine.
The command streams the guest command's output unchanged and exits with its
status;
its own progress goes to standard error.
It brings back no named files.
A run without `--name` derives its machine name from the canonical path of its
worktree as a twelve-character hash under `wt-` or the two-letter `--prefix`:
the same worktree finds its warm machine again and another worktree never does,
and the name shows no account or folder path.
A run with `--name` uses that name;
either way a machine is created only when
its listing lacks it and is left standing.
A failed,
interrupted or unreadable create removes no machine because it cannot
know whether a machine of that name is its own;
its message names `mvm --backend beam list` and `mvm --backend beam destroy <name>`.
A second local caller on one machine is refused before it writes the checkout,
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
  a prepared named machine is the cheapest repeated-run shape.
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
  ZFS tests still need a guest with its own kernel (`mvm --backend libvirt`) or a host with ZFS;
  the same module mechanism could build OpenZFS later.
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

1. Add named result files through one binary transport (a Beam volume,
   a raw stream,
   or a file upload/download API) rather than base64 over exec;
   a 1 MB pull cost 11.684 s and a 100 MB pull 22.667 s here,
   while a 1 MB push
   cost 7.143 s and a 100 MB push 162.312 s.
2. Decide how persistent worktree machines are pruned when their worktree
   disappears,
   and make the second caller's message name the machine a person
   can inspect or remove.
3. Build prepared machine images or volumes once per toolchain (Node/pnpm,
   Rust/nextest,
   podman,
   browser,
   Android SDK/NDK) and restore from them,
   so a first run does not repeat the 21 s,
   156 s and longer setup steps.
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
