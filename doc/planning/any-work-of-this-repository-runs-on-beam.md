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
shared-machine locking,
and the remaining toolchain preparation for Android and ZFS/Btrfs guests.

## What the command does

`mvm --backend beam run-commit [--name NAME] [--vcpus N] [--memory GIB] -- COMMAND...`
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
An unnamed run makes an ephemeral machine and destroys it;
a named run creates
the machine only when its listing lacks it and leaves it standing.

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

Two simultaneous ephemeral calls with different names both succeeded,
each on its own machine,
in about 49 s each including a 5 s sleep and a fresh
checkout;
Beam accepted both 4 vCPU machines and no account limit was hit.
Two simultaneous calls with the same name raced before either machine was
listed:
one made the machine,
the other got Beam's `name already exists`
refusal,
and the existing removal path then removed the first caller's machine;
both calls exited 1 (`Deadline Exceeded` and process-manager unavailable).
Two simultaneous commands on one standing named machine raced on the shared
checkout:
one failed with `fatal: Unable to create .git/index.lock: File
exists`,
exit 128,
while the other ran.
Recommendation:
one machine per worktree,
named from the worktree and round
prefix,
never one machine shared by two live calls;
serialise or refuse a
second live call on one name,
and do not remove a machine that a name-conflict
refusal did not create.
`run-commit` currently leaves both to the caller and
its name check is not a lock.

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

- Btrfs and ZFS tests:
  the Beam kernel reports no `btrfs` or `zfs` in
  `/proc/filesystems`,
  `/lib/modules/6.18.64` holds metadata but no module
  files,
  and `modprobe` is absent;
  a module cannot be loaded there.
  Such tests need a guest with its own kernel (`mvm --backend libvirt`) or a host with
  the filesystem.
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

1. Give `run-commit` a per-worktree machine name or prefix and a refusal or lock
   for a live second caller,
   and stop a name-conflict refusal from deleting
   another caller's machine.
2. Add named result files through one binary transport (a Beam volume,
   a raw stream,
   or a file upload/download API) rather than base64 over exec;
   a 1 MB pull cost 11.684 s and a 100 MB pull 22.667 s here,
   while a 1 MB push
   cost 7.143 s and a 100 MB push 162.312 s.
3. Build prepared machine images or volumes once per toolchain (Node/pnpm,
   Rust/nextest,
   podman,
   browser,
   Android SDK/NDK) and restore from them,
   so a fresh ephemeral run does not repeat the 21 s,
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
