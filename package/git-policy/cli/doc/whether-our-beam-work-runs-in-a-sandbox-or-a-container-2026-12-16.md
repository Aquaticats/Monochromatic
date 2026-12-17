# Whether our work on Beam runs in a sandbox or a container

Status:
unapproved and non-final.
A run wrote this page on 2026-12-16;
the owner declares completion.
The owner asked whether the rented work can run in
Beam's container or its virtual sandbox instead of a virtual machine.
What is done:
all five rented steps of this package ran on the virtual machine,
the virtual sandbox (`use_vm=True`) and the plain container sandbox
(`use_vm=False`),
on commit `271520d426d` on the spot tier with 8 vCPUs and 16 GiB,
cold and warm,
and the gate on the first two.
What is checked:
the real Beam machines and sandboxes the run made,
their logs,
and the package's own preparation and step scripts.
What is open:
the owner's decision whether to adopt a way;
the volume route was probed for start and persistence,
not run through a full step.

## The three ways

The virtual machine is the way this package uses today:
`beam vm new --cpu 8 --memory 16384 --cpu-tier spot --no-desktop --no-ssh`;
it boots kernel 6.18.64 on Ubuntu 24.04.5.
The virtual sandbox boots the same kernel and distribution,
but its `/dev` lacks `stdin`,
`stdout`,
`stderr`,
`fd` and `core`,
and it has no `ubuntu` account,
`curl` or `nft`.
The plain container boots gVisor `4.19.0-gvisor` on Ubuntu 24.04.5 with a 9p root and only cgroup v1;
its `/dev/std*` links,
account and packages are missing in the same way.
Both sandboxes needed prepended lines before the shared preparation:
create the `ubuntu` account,
link the five `/dev` entries to `/proc`,
and install `curl`,
`ca-certificates`
and `nftables`;
they also received the source archive,
as the machine did.
Every create was accepted on spot.

## What ran, and what failed

The package's own generated scripts ran every step:
shared preparation,
each action with the package's cargo and nextest lines,
and gate preparation and the gate script.
Cold figures are before any image or snapshot.

### On the virtual machine

- `check` passed in 115.5 s;
  `clippy` passed in 104.1 s.
- `test` ran 12,562 tests:
  12,350 passed,
  212 failed,
  55 skipped;
  314.4 s total,
  nextest summary 203.4 s.
  `test:binary` ran 1,616 tests:
  1,566 passed,
  50 failed,
  10 skipped;
  324.0 s total,
  summary 236.9 s.
- Of the 212 library failures,
  210 name the missing btrfs fixture root (the Beam kernel has no btrfs);
  two timing tests passed in a filtered rerun
  (`maintenance_run::the_awaited_face_answers_what_the_synchronous_face_answers`,
  `add_fill_conversion_write::a_converted_path_holds_gits_bytes_after_the_conversion_write`).
  All 50 executable failures name the btrfs root.
  The four PID-namespace controls passed 4 of 4.

### On the virtual sandbox

- `check` passed in 92.0 s and 119.1 s;
  `clippy` passed in 62.4 s and 64.4 s.
- `test` ran 12,562 tests:
  12,348 or 12,349 passed,
  213 or 214 failed,
  55 skipped;
  281.0 s and 359.6 s total,
  summaries 239.9 s and 241.2 s.
- `test:binary` ran 1,616 tests:
  1,566 or 1,565 passed,
  50 or 51 failed,
  10 skipped;
  294.6 s and 319.6 s total,
  summaries 266.3 s and 267.4 s.
- The executable failures are the machine's 50,
  plus once `fault_trace::storage_that_fails_during_a_commit_leaves_a_recoverable_repository`.
- The library failures are the machine's 212 plus one or two inode-reuse
  tests (`worktree_removal_leftover_folder` family:
  a removed directory's inode is reused at once) and one varying SIGKILL failure in a test starting
  `git` (once `the_query_readers_equal_git_when_the_monitor_cannot_start`,
  once an overflowing number test);
  the missing `/dev/stderr` failed one trace2 test before the link was added,
  and the link fixed it.
  The four PID-namespace controls passed 4 of 4.

### On the plain container sandbox

The plain sandbox refuses `openat2(2)` with `ENOSYS` (errno 38),
answers `ENOSYS` to `mount_setattr(2)`,
refuses a root tmpfs mount with `EACCES`
(unless inside a user namespace),
and its 9p root refuses some locks.
The same probe on the machine and virtual sandbox returned a file descriptor
for `openat2` and `EINVAL` for `mount_setattr`.

- `check` passed in 153.2 s and 273.2 s;
  `clippy` passed in 71.0 s,
  121.5 s and 147.8 s.
- `test` ran 12,562 tests:
  11,555 passed,
  1,007 failed,
  55 skipped;
  519.8 s total,
  summary 416.1 s.
  797 tests fail only here:
  operations that walk below a held directory (`RESOLVE_BENEATH`),
  worktree conversion and removal,
  stale reference locks,
  service commits and hook controls;
  the failure names `Function not implemented` for `openat2`.
- `test:binary` ran 1,616 tests:
  1,402 passed,
  211 failed,
  3 timed out,
  10 skipped;
  1,267.6 s total,
  summary 990.3 s.
  160 tests fail only here,
  naming `openat2`,
  9p locks,
  signal and child timing,
  and one out-of-memory exit;
  three more time out.
- The four PID-namespace controls passed 4 of 4,
  as they run outside any container.

## The gate on the three ways

- Virtual machine:
  preparation took 17.2 s.
  The gate script took 1,378 s wall
  (gate start to status 1,363 s):
  the four PID-namespace controls passed 4 of 4;
  stages were base image 57.4 s,
  compile 291.9 s,
  suite 924.3 s (status
  100) and clippy 53.5 s (status 0).
  The suite ran 14,179 tests:
  14,177 passed,
  2 failed,
  65 skipped.
  Checks:
  `lint:types` 0,
  `lint:oxlint` 1 (pre-existing max-lines),
  `test:unit` 1 (pre-existing eight-file placement test).
- Virtual sandbox:
  preparation took 13.7 s and 20.1 s.
  The gate script took 1,552.6 s wall (gate start to status 1,431 s):
  the controls passed 4 of 4;
  stages were base image 40.9 s,
  compile 249.7 s,
  suite 901.8 s (status 100) and clippy 49.6 s (status 0).
  The suite ran the same 14,179 tests with the same 14,177 passed,
  2 failed,
  65 skipped;
  the two failures are the same pre-existing commit failures (`management_selection` counts 7 optional
  policies where the test says 6,
  and `WorktreePlace` is `Off` where the repository configuration test says `Error`).
  The three checks have the same statuses as on the machine.
- Plain container:
  the gate cannot run.
  Podman 6.2.1 exits `Cgroups v1 not supported` because the sandbox exposes only cgroup v1;
  gVisor also lacks the calls above.

## Start, preparation and warm states

- Start to first command in five interleaved rounds:
  the machine took 3.72 to 36.53 s (3.72 to 6.64 s in four rounds,
  one 36.53 s),
  the virtual sandbox 0.54 to 0.81 s and the plain container 0.49 to 1.34 s.
  As ratios to the machine per round:
  virtual sandbox 0.021 to 0.160 and plain container
  0.013 to 0.309 (0.090 to 0.160 and 0.084 to 0.309 without the 36.53 s round);
  a later round hit a 180 s `beam vm exec` timeout once.
- Cold shared preparation took 201.8 s on the machine,
  107.3 s and 258.0 s on
  the virtual sandbox (0.53 to 1.28 of the machine) and 124.2 to 264.4 s on the plain container (0.62 to 1.31).
- The machine keeps its prepared disk across `stop` and `start` (5.2 s stop,
  2.6 s start,
  2.2 s to first command) and memory across `pause` and start
  (11.5 s pause,
  16.4 s resume,
  3.1 s to first command).
  `beam vm snapshot create` took 1.75 s (4.7 MB stored of 50 GiB logical);
  `vm fork` failed
  before creating anything because this workstation's AppArmor refuses `ssh-keygen` under `~/.beam/ssh`,
  the recorded limit of `mvm`'s Beam clone.
- Filesystem images took 147.8 s on the virtual sandbox and 29.9 s on the plain container (earlier 21.6 s and 91.2 s).
  Creating from the image took 0.5 to 0.9 s and 1.1 to 1.2 s to first command on the virtual sandbox
  (134.5 s on the first restore);
  on the plain container 0.66 s and 3.4 s.
  A volume probe on the plain container showed 0.14 to 0.45 s to create and 0.3 to 45.6 s to first command,
  with a marker surviving between sandboxes;
  a full step from a volume was not measured because the prepared tools (about 4.6 GB before the project tree) sit outside the mounted tree.
- Warm `check` took 4.8 s on the machine,
  3.1 s on the virtual sandbox and 29.8 s on the plain container.
  Warm `clippy` took 27.5 s on the machine
  (23.8 s compile),
  35.8 s on the virtual sandbox and 2.8 s on the plain container.
  Warm `test` took 257.8 s on the machine (207.1 s summary),
  395.8 s on the virtual sandbox (333.9 s) and 893.3 s on the plain container
  (686.9 s,
  1,006 failed).
  Warm `test:binary` took 1,023.1 s on the plain container (906.8 s summary,
  200 failed,
  2 timed out);
  it was not measured on the other two ways (cold there was 324.0 s and 294.6 to 319.6 s).

## How one would notice a skipped test

Every action and gate log ends with nextest's `Summary` line carrying the skipped count (55 library,
10 executable;
the gate's 65 is their sum) and the tests run (12,562,
1,616,
14,179).
A cfg-gated test changes those totals;
a filtered run prints the filtered-out count instead of passing quietly.
The gate's containerfile passes `--success-output=final`,
so a passing control that checked nothing prints a `CONTROL NOT RUN` line naming itself;
both gate logs had 320 such lines naming 316 distinct controls.
`native-rented-gate-summary.ts` reads those lines,
prints one line per control
and none as passed,
and requires `PID NAMESPACE CONTROLS RAN: 4 of 4` before a green verdict.
The direct action scripts do not pass `--success-output=final`,
so their logs carry 0 `CONTROL NOT RUN` lines;
compare their summary count
and total with the machine's.
A missing PID-namespace control changes the count line,
which `controlsRanCountOf` treats as red.

## Recommendation for each step

The virtual machine stays the recommendation for all five steps.

- `check`:
  machine,
  then virtual sandbox,
  then plain container.
  The machine beats the virtual sandbox because its prepared state survives stop and start
  in 4.8 s against a 147.8 s snapshot and first restore of 134.5 s,
  and its warm check is 4.8 s;
  the virtual sandbox beats the container because both pass,
  the container's cold check is 1.33 to 2.37 times slower,
  and gVisor lacks calls the package may use.
- `clippy`:
  machine,
  then virtual sandbox,
  then plain container.
  The machine beats the virtual sandbox on persistence and its 27.5 s warm clippy;
  the virtual sandbox beats the container because its cold clippy is 0.60 to 0.62
  times the machine against 0.68 to 1.42 times,
  and its warm clippy is 35.8 s against the container's 2.8 s only after its target is warm.
- `test`:
  machine,
  then virtual sandbox,
  then plain container.
  The machine beats the virtual sandbox because the same 12,562 tests give 212 baseline
  failures there against 213 or 214 here (inode reuse and one SIGKILL),
  and its suite is 203.4 s against 239.9 to 241.2 s (0.89 to 1.14 total,
  1.54 warm);
  the virtual sandbox beats the container,
  whose 1,007 failures and 416.1 to 686.9 s suite are 2.05 to 3.32 times the machine and refuse `openat2`.
- `test:binary`:
  machine,
  then virtual sandbox,
  then plain container.
  The machine beats the virtual sandbox because the same 1,616 tests give 50
  failures there against 50 or 51 here and the suite is 236.9 s against 266.3 to 267.4 s (0.91 to 0.99 total);
  the virtual sandbox beats the container,
  whose 1,267.6 s is 3.91 times the machine (4.18 times its suite) with 160 extra failures and 3 timeouts.
- `gate`:
  machine,
  then virtual sandbox;
  the plain container cannot run it.
  The machine beats the virtual sandbox because both give the same suite result and 4 of 4 controls,
  while the machine's gate was 1,378 s against 1,552.6 s,
  its preparation 17.2 s against 13.7 to 20.1 s,
  and its stages needed no sandbox workarounds;
  the virtual sandbox beats the container
  because the container cannot run podman at all.

No other way is plainly better.
The virtual sandbox is the nearest alternative:
it passes every step and the gate,
needs the extra preparation,
and stays within the ratios above,
but adds failures in `test` and loses the machine's stop/start persistence.
In `mvm`,
today's Beam backend shells out to `beam vm` through 16 source files of about 5,000 lines and has no
container or virtual-sandbox path;
`beam container create` has no `--use-vm` flag and no image-from-filesystem command,
so choosing a sandbox would need a new SDK or CLI bridge for create,
exec,
upload/download,
snapshot and list/stop,
roughly the size of the existing backend plus its tests.
In the gate,
preparation would gain about 10 to 15 lines (the `ubuntu` account,
five `/dev` links,
`curl`,
`ca-certificates`,
`nftables`,
and the nft rule that lets `podman build` reach its network in the sandbox);
the gate script itself would not change,
and the plain container stays impossible while podman refuses cgroup v1.
