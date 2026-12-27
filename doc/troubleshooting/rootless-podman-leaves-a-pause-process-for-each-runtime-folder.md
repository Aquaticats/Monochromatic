# Rootless Podman 6.2.1 leaves a catatonit pause process for every runtime folder, and nothing ends the orphans

Unapproved and non-final:
written by an agent session on 2026-12-24 from source reading and measurements.
Host readings and guest checks are recorded here.
No host process was ended,
no unit was stopped,
and no `podman system migrate`,
`podman system prune` or mount change ran on this computer.

## Symptom

On 2026-12-24T05:13:54-05:00 this account had 114 live processes named `catatonit -P`.
Their cgroups held 99 in transient `podman-pause-<hex>.scope` units,
7 in transient `container-of-*.service` units whose jobs had ended,
7 in active `run-p*.scope` command scopes,
and 1 in the `claude-code-bash` cgroup.
The oldest had started at 2026-12-19T20:53:43-05:00.
Only one of the 114 PIDs was named by a live `pause.pid` file:
`/run/user/1000/libpod/tmp/pause.pid` named PID 3312297.

The 114 processes held 73 distinct user and mount namespaces.
Each pause process carried a copy of the mounts present when it was created,
including ZFS mounts under `.claude/worktrees/`.
One such process held the overlay of a finished build and kept its worktree busy.
That case is recorded in
[buildah-context-overlay-keeps-a-zfs-worktree-busy.md](buildah-context-overlay-keeps-a-zfs-worktree-busy.md).

## Root cause

### When Podman starts one

Podman 6.2.1 is commit `3471162efb28760529d852706c493c29245def6d`,
tag `v6.2.1`.
The rootless state directory is fixed by `XDG_RUNTIME_DIR`:

```go
// pkg/util/utils_supported.go:28-39 (podman v6.2.1, 3471162efb28760529d852706c493c29245def6d)
// GetRootlessStateDir returns the directory that holds the rootless state
// (pause.pid and ns_handles files).
func GetRootlessStateDir() (string, error) {
	runtimeDir, err := homedir.GetRuntimeDir()
	if err != nil {
		return "", err
	}
	// Note this path must be kept in sync with pkg/rootless/rootless_linux.c
	// We only want a single pause process per user, so we do not want to use
	// the tmpdir which can be changed via --tmpdir.
	return filepath.Join(runtimeDir, "libpod", "tmp"), nil
}
```

The source is [pkg/util/utils_supported.go:30-38][utils_supported].
`homedir.GetRuntimeDir()` reads `XDG_RUNTIME_DIR`,
else `/run/user/<uid>`,
else `/tmp/storage-run-<uid>`
([homedir_unix.go:143-181][homedir_unix] in the same tree).
So the pause state directory moves with `XDG_RUNTIME_DIR` alone.
`--root`,
`--runroot` and `--tmpdir` do not create separate pause processes;
the comment in `GetRootlessStateDir` states that `--tmpdir` must not change it,
and the C code builds the pause PID path from that state directory
([pkg/rootless/rootless_linux.c:975-983][rootless_linux_create]).
A different runtime folder gives a different `pause.pid` and a different pause process.
Changing `--root`,
`--runroot` or `--tmpdir` alone keeps the same one.
A call from a nested user namespace can delete the `pause.pid` of a live pause
process and fail with status 125 while the old pause process stays alive,
as shown in [the pause.pid deletion page][pause-pid-deletion];
whether that left any pause process counted here is not established.

On rootless setup,
`SetupRootless` tries to join the pause process,
otherwise joins a running container's conmon namespace,
otherwise creates a new user and mount namespace and a pause process:

```go
// pkg/domain/infra/abi/system_linux.go:69-110 (podman v6.2.1)
	stateDir, err := util.GetRootlessStateDir()
	if err != nil {
		return fmt.Errorf("could not get rootless state directory: %w", err)
	}

	became, ret, err := rootless.TryJoinPauseProcess(stateDir)
	if err != nil {
		return err
	}
	if became {
		os.Exit(ret)
	}
...
	if len(paths) > 0 {
		became, ret, err = rootless.TryJoinFromFilePaths(stateDir, paths)
		if errors.Is(err, unix.ESRCH) {
			logrus.Warnf("Failed to join existing conmon namespace, creating a new rootless podman user namespace. If there are existing container running please stop them with %q to reset the namespace", os.Args[0]+" system migrate")
			became, ret, err = rootless.BecomeRootInUserNS(stateDir)
		}
	} else {
		logrus.Info("Creating a new rootless user namespace")
		became, ret, err = rootless.BecomeRootInUserNS(stateDir)
	}
...
	if !noMoveProcess {
		systemd.MovePauseProcessToScope(rootless.GetPausePidPath(stateDir))
	}
```

The source is [pkg/domain/infra/abi/system_linux.go:69-110][system_linux].
`TryJoinPauseProcess` removes `pause.pid` when joining fails,
so the next setup creates a fresh pause process while the old one stays alive
([pkg/rootless/rootless.go:34-75][rootless_go]).

The C setup is
`reexec_in_user_namespace` ([pkg/rootless/rootless_linux.c:1306-1464][rootless_linux_reexec]),
`create_pause_process` ([pkg/rootless/rootless_linux.c:975-1112][rootless_linux_create]),
and `do_pause` ([pkg/rootless/rootless_linux.c:527-534][rootless_linux]).
The child clears its environment,
sets `_PODMAN_PAUSE=1`,
re-executes Podman,
and `do_pause` executes `catatonit -P`;
when no catatonit binary is installed it falls back to naming the process
`podman pause` and calling `pause()`.

Most commands enter through the C shortcut that joins an existing pause process directly
([pkg/rootless/rootless_linux.c:812-870][rootless_linux_shortcut]).
`can_use_shortcut` skips `mount`,
`machine`,
`version`,
`context`,
`search`,
`compose`,
`container mount`,
`image mount`,
`container scp` and `image scp`
([pkg/rootless/rootless_linux.c:594-643][rootless_shortcut_list]).
A command that skips the shortcut or whose shortcut fails reaches the Go setup.
The observed 114 live processes with 73 namespaces also show pause processes created inside
an already joined namespace,
which matches the `create_pause_process` call in the join path
([pkg/rootless/rootless_linux.c:1237-1255][rootless_join]).

The new pause process is moved into its own transient scope under `user.slice`:

```go
// vendor/go.podman.io/common/pkg/systemd/systemd_linux.go:74-123 (podman v6.2.1)
func MovePauseProcessToScope(pausePidPath string) {
...
		err = moveProcessPIDFileToScope(pausePidPath, "user.slice", fmt.Sprintf("podman-pause-%x.scope", randBytes))
...
	properties := []systemdDbus.Property{
		systemdDbus.PropSlice(slice),
		newProp("PIDs", []uint32{uint32(pid)}),
		newProp("Delegate", true),
		newProp("DefaultDependencies", false),
	}
```

The source is [systemd_linux.go:74-123][systemd_linux],
with `DefaultDependencies=false` at [systemd_linux.go:118-123][systemd_linux_default].
These scopes have no `RuntimeMaxSec` and do not end when the command that made them ends.

### What ends one, and what does not

`podman system migrate` ends only the pause process named by the account's current
`pause.pid`.
`Migrate` stops every running container of that account first,
then calls `stopPauseProcess`
([libpod/runtime_migrate.go:36-50][migrate_containers],
[libpod/runtime_migrate.go:103-119][migrate_stop]).
`stopPauseProcess` removes `ns_handles` and `pause.pid` and sends `SIGKILL` to the PID
([libpod/runtime_migrate_linux.go:17-47][migrate_linux]).
`podman system reset` also calls `stopPauseProcess`
([libpod/reset.go:155-157][reset_go]).
A reboot ends all processes and their scopes.
Ending a unit ends the processes in its cgroup.
For a pause process moved to its own `podman-pause-*.scope` with
`DefaultDependencies=false`,
no unit end happens by itself.
For one left in a dead transient service or run scope,
the unit end did not kill it when
`KillMode=process` applied,
or the unit is still active.
A pause process whose runtime folder was deleted has no `pause.pid` left to name it.
No `podman system migrate` or `reset` from the account runtime can find it.

## Verification

Version under test:
Podman 6.2.1 (`podman --version`),
source tag `v6.2.1`
at commit `3471162efb28760529d852706c493c29245def6d`.
The upstream source clone is `containers/podman` (now `podman-container-tools/podman`)
at that tag.
Host inventory commands are read-only and never read a process environment.
The measurements are dated with the time they were taken.

### Pause processes on this host, 2026-12-24T05:13:54-05:00

The read-only harness was:

```sh
# doc/troubleshooting/rootless-podman-leaves-a-pause-process-for-each-runtime-folder.md
ps -eo pid=,comm=,args= | awk '$2 == "catatonit" && $0 ~ /-P/ { print $1 }'
for pid in $(ps -eo pid=,comm=,args= | awk '$2 == "catatonit" && $0 ~ /-P/ { print $1 }'); do
  awk -F: '$1 == "0" { print $3 }' "/proc/$pid/cgroup"
  readlink "/proc/$pid/ns/user" "/proc/$pid/ns/mnt"
  wc -l < "/proc/$pid/mountinfo"
  awk '/^Pss:/ { print $2 }' "/proc/$pid/smaps_rollup"
done
find /run/user/"$(id -u)" /tmp -maxdepth 5 -name pause.pid -print -exec cat {} \;
```

Results:

- `ps` found 114 processes with comm `catatonit` and `-P` in `args`.
- Cgroup classes:
  99 `podman-pause-*.scope`,
  7 `container-of-*.service`,
  7 `run-p*.scope`,
  1 `claude-code-bash`.
- Unique mount namespaces:
  73;
  unique user namespaces: 73.
- `mountinfo` lines summed over the 73 unique mount namespaces: 6577.
  Summed over all 114 processes: 10299.
- `Pss:` summed over the 114:
  456 kB;
  `VmRSS:` summed:
  912 kB.
- A later read at 05:14 found 6431 mount lines over the same 73 namespaces,
  with 1680 lines naming `.claude/worktrees/`;
  every one of the 73 namespaces held worktree mounts.
  Another read after worktrees had been added found 1972 worktree mount lines,
  27 to 28 per namespace.
  The worktree set moved while it was measured.
- Only `/run/user/1000/libpod/tmp/pause.pid` existed,
  naming PID 3312297.
  Its process was in `podman-pause-ff3e2831.scope`,
  started 2026-12-22T21:02:40-05:00.
- 73 namespaces for 114 processes means 41 processes share a namespace with another pause process.
  Examples:
  10 processes in `mnt:[4026533770]`,
  8 in `mnt:[4026533804]`,
  7 in `mnt:[4026533798]`.
  Some of those namespaces also held `fuse-overlayfs` helpers.

### Groups of pause processes and what caused each

The groups by `/proc/<pid>/cgroup` on 2026-12-24T05:13:54-05:00:

- 99 in `podman-pause-<hex>.scope`:
  These are pause processes that Podman created and `MovePauseProcessToScope` moved
  into their own user scope.
  The repository programs that invoke rootless Podman under the account runtime
  caused them with their Podman commands.
  A Pi run intercepts `podman` through
  `package/pi-shared/subagent-driver/src/hand-a-podman-command-to-the-manager.ts`,
  which hands each command to a transient container service;
  direct invocations from package tasks and scripts also start Podman.
  Journal at 2026-12-22T21:02:40 shows three concurrent
  `podman image inspect --format {{.Id}} localhost/monochromatic/terminal-recording:latest`
  services starting at 21:02:40.735,
  0.736 and 0.737,
  followed at 21:02:40.863,
  0.864 and 0.864 by
  `Started podman-pause-d792d782.scope`,
  `Started podman-pause-e5bdc984.scope` and
  `Started podman-pause-ff3e2831.scope`.
  The three inspections are the image check made by the terminal recording recorder
  (`package/terminal-recording/recorder/src/environment-process.ts:93`,
  `runPodman({ args: ['image', 'inspect', image] })`) through the hand-over service.
- 7 in `container-of-<run>-<hex>.service`:
  These were created by the Podman command inside a transient container service that
  `package/pi-shared/subagent-driver/src/hand-a-podman-command-to-the-manager.ts`
  created for a Pi run.
  `package/pi-shared/subagent-driver/src/container-service-lifecycle.ts:47-55`
  sets `KillMode=process` on that service,
  so ending the service leaves the pause process in the dead service cgroup.
  Journal at 2026-12-20T11:15:52.907 shows
  `Started podman-pause-e35a6015.scope.`
  and at 11:15:52.964
  `container-of-run-p4108303-i16652883-2526e929.service`,
  `Unit process 4111730 (catatonit) remains running after unit stopped.`
  The same message appeared at 11:15:55 for
  `container-of-run-p4114021-i16681580-c4ae9765.service` and its `catatonit` process.
- 7 in `run-p<pid>-i<id>.scope`:
  These were created by Podman commands run directly in agent command scopes,
  not through the Pi hand-over.
  Examples from the active scopes at 05:20:
  `run-p61819-i33653323.scope` ran a scratch prototype
  `/usr/bin/python3 .../keep/proto/run_cases.py`;
  `run-p177954-i33759824.scope` and `run-p359915-i33808289.scope` ran the same kind of
  scratch `run_cases.py`;
  `run-p1656373-i18345584.scope` and `run-p1868616-i18541454.scope` ran
  `/usr/bin/podman exec pi-zsh-repaint-proto-2026-12-20 ...`.
  These scripts are scratch files under `~/temp/agent`,
  not packages of this repository.
- 1 in `claude-code-bash`:
  It was created by a Podman command run in the Claude Code Bash cgroup.
  It is not a repository package program.

### Repository programs that start Podman, and whether they end a pause process

- `package/cargo-shadow/cli/bin/test-suite.ts`:
  It creates a disposable host runtime folder under `target/test-runs`
  (`cargo-shadow-tests-runtime-<timestamp>-<pid>`) at lines 96-104,
  sets `XDG_RUNTIME_DIR` to it for host `cargo nextest` children,
  and deletes it in the `finally` block at lines 517-522.
  It never reads `$disposableRuntime/libpod/tmp/pause.pid`
  and never ends a pause process.
  Its real `podman` container fallback calls `spawnSync('podman', ...)` with the
  script's own environment (the account runtime),
  not `hostEnvironment`.
  This is the one repository script found that gives Podman a host runtime folder of
  its own.
- `package/mutation-test/cli-cargo-mutants`:
  `bin/mutation-parallel.ts:47-54` passes the launcher's `XDG_RUNTIME_DIR`
  to `ensureUnitImages`;
  `src/unit-images.ts:52-60` and `src/mutation_units_environment.rs:118-133`
  build the `podman image inspect` environment with that directory.
  It does not create a runtime folder and does not end a pause process.
- `package/git-policy/cli.mutation`:
  `src/run_parallel_git_commands_shared_launcher.rs:444` and
  `src/git_mutation_parallel_launch.rs:343` read `XDG_RUNTIME_DIR` and pass it to
  `inspection_environment`;
  `src/run_parallel_git_commands_shared_launcher.rs:328-360` runs
  `podman image inspect` with it.
  It does not create a runtime folder and does not end a pause process.
- `package/pi-shared/subagent-driver`:
  `src/hand-a-podman-command-to-the-manager.ts:388-464` hands each `podman` command to a
  transient service.
  `src/container-service-environment.ts:14-19` passes only `HOME`,
  `PATH`,
  `TMPDIR`
  and `XDG_RUNTIME_DIR`;
  `managerEnvironmentOf` at lines 285-302 fills `/run/user/<uid>` when the variable is
  absent and the manager socket is there.
  `src/container-service-lifecycle.ts:207-225` ties the service to the run unit and
  removes its container with `ExecStopPost`,
  but `KillMode=process` leaves the pause process in the dead service cgroup.
  `src/unit-command-of-a-run.ts:336-341` passes a runtime directory to a run unit only
  when the manager's socket is in it (lines 599-632).
  It does not create a runtime folder and does not end a pause process.
- `package/mvm/cli`:
  The Podman backend in `src/backend/podman/` drives the account's Podman.
  `src/backend/podman/dev-tools-image-bake-start.ts:53-61` passes `XDG_RUNTIME_DIR`
  into the background image bake unit;
  `start-an-image-bake-in-its-own-unit.ts` starts that unit.
  It does not create a host runtime folder and does not end a pause process.
  Guest routes run inside a guest,
  whose pause processes die with the guest.
- `package/terminal-recording/recorder`:
  `src/environment-process.ts:93-108` runs `podman`;
  `src/environment-arguments.ts:268-269` sets `XDG_RUNTIME_DIR=/home/recorder/.run`
  inside the recording container only.
  The host Podman client uses the account runtime.
  It does not end a pause process.
- Tests,
  gates,
  fuzz and end-to-end tasks:
  `package/test-container/core/src/native-verification-process.ts:455-460`
  gives `podman build` only `TMPDIR=/dev/shm` and otherwise inherits the environment.
  Pants `BUILD` tasks in packages such as
  `package/music-player/desktop-app/BUILD`,
  `package/terminal/app/BUILD`,
  `package/linter/monochromatic-lint/BUILD`,
  `package/nested-wayland-session/cli/BUILD`,
  `package/upstream-fork/deepmerge-ts.fuzz/BUILD`,
  `package/linter/monochromatic-lint.fuzz/bin/container.ts`,
  `package/forbidden-strings/cli/bin/observe-guards-container.ts`,
  `package/zfs/request-to-openzfs-kernel-device.fuzz/bin/container.ts` and
  `package/git-policy/cli.container-tests` call `podman` with the inherited account
  runtime.
  Some pass `XDG_RUNTIME_DIR` only inside the container
  (`package/music-player/desktop-app/BUILD` uses `/run/user/0`;
  `package/zfs/request-to-openzfs-kernel-device/e2e/the-gate-image-serves-an-offline-check.check.ts:285`
  sets the account runtime for the host check and `/runtime` at line 361 inside the
  container).
  Fixture tests in `package/git-policy/cli.container-tests`,
  `package/git-policy/cli.e2e`,
  `package/mutation-test/cli-cargo-mutants`,
  `package/mvm/cli/src/fixture.cli-harness.ts` and
  `package/cargo-shadow/cli/tests/shim.rs` give their wrapper or stand-in a disposable
  runtime folder;
  the wrapper source does not run Podman and those fixtures use stand-in
  Podman programs.
  None of these programs ends a pause process with its run.
- What ends a pause process with the run:
  none of the repository programs.
  Podman moves a pause process into `podman-pause-<hex>.scope` under `user.slice`
  with `DefaultDependencies=false`;
  `package/cargo-shadow/cli/bin/test-suite.ts` deletes its runtime folder without
  stopping anything,
  and the Pi hand-over uses `KillMode=process`,
  which leaves the pause process in the dead service cgroup.
  Ending a pause process is left to `podman system migrate`,
  `podman system reset`,
  a reboot or ending its unit.

### The cost of the hundred

Mounts and memory on this host:

- 6577 `mountinfo` lines over the 73 distinct mount namespaces at 05:13:54,
  or 10299 lines counted once per pause process.
- 1680 to 1972 lines naming `.claude/worktrees/` in the same 73 namespaces as
  worktrees came and went,
  with 27 to 28 per namespace in the later read.
- 456 kB `Pss` total and 912 kB `VmRSS` total for all 114 processes.
  This is about 4 kB of private memory each and 8 kB resident each in this reading.

Guest readings:

The guest was a fresh `mvm --backend libvirt` Ubuntu machine
(kernel `6.8.0-155-generic`,
2 vCPUs,
4 GiB,
Podman 6.2.1).
It had no ZFS tools (`command -v zfs` printed `no-zfs`),
so the timing used tmpfs,
which the brief allows instead of a ZFS dataset.
The host's ZFS pool was not touched.

- One live rootless pause process in `/var/tmp/rt-live` held 29 mounts,
  had `Pss: 76 kB` and `VmRSS: 76 kB`.
- One dead rootless pause process in a deleted `/var/tmp/rt-dead` held 24 mounts,
  had `Pss: 48 kB` and `VmRSS: 76 kB`.
  The dead one had fewer mounts because it was created by a simple `podman images`
  command after the guest had a smaller mount tree;
  no worktree mounts existed in the guest.

Mount and unmount time of a tmpfs with and without 100 following mount namespaces:

- Setup:
  a private tmpfs base `/var/tmp/mountbench`,
  shared tmpfs `/shared` made `rshared`,
  private tmpfs `/private`,
  private tmpfs `/copied`.
  100 processes ran `unshare --mount --propagation shared sleep 600`
  and 100 ran `unshare --mount --propagation private sleep 600`.
  A mount under `/shared` was verified to appear in the first following namespace
  (`findmnt` printed `tmpfs`,
  status 0).
  Timed calls used `mount("tmpfs", "tmpfs", 0, "size=4096")` and `umount2`,
  with CPU time from `CLOCK_PROCESS_CPUTIME_ID`.
  The arms alternated in 30 rounds;
  ratios are per-round to the private arm.
- Mount with 100 following shared namespaces:
  median CPU 174039.5 us,
  range 101000 to 395530 us;
  control median CPU 26005 us,
  range 13570 to 321951 us;
  ratio of medians 6.69,
  per-round ratio range 1.13 to 14.83.
  Wall medians:
  209152 us with followers,
  27190.5 us control.
- Unmount with 100 following shared namespaces:
  median CPU 76709.5 us,
  range 52219 to 202011 us;
  control median CPU 13099.5 us,
  range 9660 to 156778 us;
  ratio of medians 5.86,
  per-round ratio range 0.52 to 9.41.
  Wall medians:
  140164.5 us with followers,
  27525.5 us control.
- Mount with 100 independent namespace copies and no propagation:
  median CPU 25789.5 us,
  range 11869 to 161920 us;
  ratio of medians 0.99,
  per-round ratio range 0.06 to 2.19.
- Unmount with 100 independent namespace copies and no propagation:
  median CPU 13820.5 us,
  range 9571 to 26479 us;
  ratio of medians 1.06,
  per-round ratio range 0.1 to 2.6.
- Unmount of a tmpfs mount copied by 100 mount namespaces:
  median CPU 84090 us,
  range 66520 to 100930 us;
  without copies median CPU 15980 us,
  range 13240 to 26430 us;
  ratio of medians 5.26.
  Wall median with copies 994133 us against 165075 us without copies.
  This arm started 100 namespaces after the tmpfs was mounted,
  so the copies existed before the unmount.
- Reading:
  sharing one mount through 100 following namespaces made mount and unmount
  about six times more expensive in CPU time.
  Holding 100 independent copies without shared propagation did not slow a new
  mount or unmount in the root namespace.
  The guest ran on a loaded host,
  so wall numbers are context only;
  the CPU ratios are the comparison.

### Telling a dead pause process from a live one

The check needs no process environment and was shown on both kinds in the guest.
The rule used is:

- Live or possibly needed:
  a `pause.pid` in an existing runtime folder names it,
  or another process shares its user or mount namespace,
  or a container of its storage runs.
- Dead and safe to consider ending:
  its runtime folder is gone,
  so no `pause.pid` names it;
  no container of its storage runs in its user namespace;
  and no other process shares its user or mount namespace.

The guest harness created both kinds:

```sh
# doc/troubleshooting/rootless-podman-leaves-a-pause-process-for-each-runtime-folder.md
# live: runtime folder stays, container runs
runuser -u ubuntu -- env HOME=/home/ubuntu XDG_RUNTIME_DIR=/var/tmp/rt-live \
  podman --cgroup-manager=cgroupfs run --detach --name probe-live busybox sleep 300
# dead: runtime folder removed after the pause process starts
runuser -u ubuntu -- env HOME=/home/ubuntu XDG_RUNTIME_DIR=/var/tmp/rt-dead \
  podman --cgroup-manager=cgroupfs images
rm -rf /var/tmp/rt-dead
# for each catatonit -P process, compare ns/user and ns/mnt with every other process
# and check whether a live pause.pid names it
```

The guest output:

- Live pause PID 1314:
  `catatonit -P`,
  in `/var/tmp/rt-live`,
  named by `/var/tmp/rt-live/libpod/tmp/pause.pid`,
  user namespace `user:[4026532300]`,
  mount namespace `mnt:[4026532301]`,
  29 mounts.
  Its container process PID 1346 shared the user namespace,
  and its `conmon` PID 1344 shared both the user and mount namespaces;
  `passt.avx2` PID 1340 also shared the user namespace.
  `podman ps` showed `probe-live Up`.
  So three kinds of evidence marked it live.
- Dead pause PID 1367:
  `catatonit -P`,
  runtime folder `/var/tmp/rt-dead` gone,
  no `pause.pid` named it,
  user namespace `user:[4026532371]`,
  mount namespace `mnt:[4026532372]`,
  24 mounts,
  and `other_shared=none`.
  No process shared either namespace,
  and its own storage had no running container.
  Ending it in the guest with `kill -9 1367` removed it and left `podman ps` working
  (`ps_status=0`).

On this host the same check applies without reading `/proc/<pid>/environ`:
collect all `catatonit -P` PIDs,
read every existing `pause.pid`,
and compare `ns/user` and `ns/mnt` against `/proc/[0-9]*`.
One caveat from the 73 namespaces for 114 processes:
a namespace shared by several pause processes is shared by another process,
so that namespace is not counted as dead until all its tasks are gone or checked.

### What goes wrong when a live one is ended

The guest checked a live pause process with a running container.
After `kill -9 1314`:

- the pause process was gone;
- the container process PID 1346 was still alive,
  and `podman ps` showed `probe-live Up`;
- `podman exec probe-live true` exited `0`;
- `podman stop --time 2 probe-live` exited `0`,
  `podman rm --force probe-live` exited `0`;
- the next Podman command printed
  `pause.pid file refers to PID 1314 which is not a pause process`,
  `the process may have exited and the PID been recycled`,
  `Removing /var/tmp/rt-live/libpod/tmp/pause.pid`,
  and created a new pause process PID 1984;
- `podman stop` printed
  `StopSignal SIGTERM failed to stop container probe-live in 2 seconds, resorting to SIGKILL`.

The stop warning was not caused by killing the pause process:
a control container `probe-control` stopped with its pause process left alive printed
the same `SIGTERM failed ... resorting to SIGKILL` warning in that guest.
The earlier idea that ending the pause process caused that warning is retracted.

What does go wrong:

- `conmon` PID 1344 was in the pause process's mount namespace
  (`mnt:[4026532301]`),
  so killing the pause process alone does not release that mount
  namespace or the mount copies it holds while the container lives.
  A worktree mount copied into that namespace stays held until `conmon` and the container
  end.
- The next Podman command replaces `pause.pid` and starts a new pause process in a new
  namespace.
  That new namespace does not gain mounts that were absent when it started,
  which is the failure recorded in
  [the pause-process visibility record][podman_cannot_see].
- If the ended pause process shared its namespace with another pause process,
  the namespace remains until the other process ends.

## Verified workarounds

### Ending one dead pause process

Using the dead check in the Verification section,
a dead pause process with no runtime folder,
no container in its user namespace,
and no other process in its user or mount namespace can be ended by the account owner
with `kill -9 <pid>` or by ending its unit.
By hand this was done only in the disposable guest (`kill -9 1367`);
on the host `podman-shadow lean` does it.
The tradeoff:
the process is gone and cannot be reused,
so the check must pass before the signal;
ending a dead process releases only its own namespace references,
and ending it while another process shares its namespace does not release that namespace.
A `podman-pause-*.scope` unit holds one pause process and can be stopped instead of
signalling by PID,
but the unit name is random and must be read from the process's cgroup.

### Who should end them, ranked

**Options 1 and 2 are built**,
in `podman-shadow lean` since the pause pass moved out of `cargo-shadow`
(where it entered in `0.1.5-alpha.65`,
`package/podman-shadow/cli/src/lean/pause_processes.rs` and its folder).
`podman-shadow lean` ends the ones shown to be dead in each pass,
and `podman-shadow lean end-pause-process --runtime-folder <folder>` does it for a folder that is about to be deleted.
Its first pass on this host,
on 2026-12-24 after 07:36-05:00,
ended 112 of 114 and kept two:
one that a `pause.pid` names,
and one that shares a namespace with another program.

A process of another program in the same namespace is not always a leftover of a container.
The `fuse-overlayfs` processes here belong to `profile-sync-daemon`,
which keeps the owner's browser profiles in memory:
they are in use,
and a pause process that shares a namespace with one stays.

The options as they were ranked before one was chosen,
by how well they end the processes already here and prevent new ones without harm:

1.  `podman-shadow lean` with a new pause-process pass:
    It is the only option that can end the account-runtime pause processes that no live
    `pause.pid` names and that pass the dead check.
    The Podman mechanism already lists images,
    containers and volumes,
    scans `/proc` for running builds
    (`package/podman-shadow/cli/src/lean/podman_cleanup/running_builds.rs`),
    and judges what no container uses
    (`package/podman-shadow/cli/src/lean/podman_cleanup/judgement.rs`).
    The change named here is a pass beside `run_podman` in
    `package/podman-shadow/cli/src/lean/pass.rs`,
    with the checks in `package/podman-shadow/cli/src/lean/podman_cleanup.rs`:
    collect processes named `catatonit` with `-P` or `podman` named `pause`,
    collect PIDs from every live `pause.pid` under the account's runtime folders,
    scan `/proc/*/ns/user` and `/proc/*/ns/mnt`,
    and select a pause process only when no existing `pause.pid` names it,
    no other process shares either namespace,
    and no container of its storage is in its user namespace.
    Log the proof for each selected PID,
    support `--dry-run`,
    check the run's deadline between removals,
    and send `SIGKILL` to a selected PID.
    Pros:
    one place reaches old and new orphans;
    cons:
    it is a periodic sweep with new code and must stay conservative around live
    containers.
2.  The program that made the runtime folder:
    `package/cargo-shadow/cli/bin/test-suite.ts` creates a disposable runtime folder at
    lines 96-104 and deletes it at lines 517-522.
    The change named here is to read
    `$disposableRuntime/libpod/tmp/pause.pid` before the `rmSync`,
    verify that PID is the pause process,
    check that no other process shares its user or mount namespaces,
    and kill it (or stop its unit),
    then delete the folder.
    Pros:
    exact ownership,
    no global scan,
    works on any kernel;
    cons:
    covers only disposable runtime folders made by this script and similar runners,
    not the account-runtime processes already here that no live `pause.pid` names.
3.  The setting `PODMAN_NO_PAUSE_PROCESS`:
    Podman's manual says a value other than `0` makes rootless Podman keep namespace
    file handles instead of a pause process
    ([docs/source/markdown/podman.1.md:326-329][podman_man]).
    The change named here is to set `PODMAN_NO_PAUSE_PROCESS=1` in the environments that
    start rootless Podman on this host:
    `VARIABLES_A_SERVICE_GETS` in
    `package/pi-shared/subagent-driver/src/container-service-environment.ts`
    (and the start unit's `--setenv`),
    `package/cargo-shadow/cli/bin/test-suite.ts`,
    the mutation launchers and Pants task environments.
    On this host a read-only probe of the kernel calls succeeded:
    `name_to_handle_at` on `/proc/self/ns/mnt` returned 0 (handle type 241,
    16 bytes),
    and `open_by_handle_at(-10003, ...)` returned an open descriptor.
    On the guest kernel `6.8.0-155-generic`,
    the same probe returned errno 95
    (`Operation not supported`),
    and `PODMAN_NO_PAUSE_PROCESS=1 podman run` still created a pause process
    (PID 4420) and left `ns_handles.lock` without `ns_handles`,
    so the setting fell back
    to the pause process there.
    Pros:
    one environment setting can prevent new pause processes on this host's kernel
    and avoids their mount copies;
    cons:
    it ends none of the 114 existing processes,
    is kernel-dependent,
    and its host Podman behavior was not run here because starting Podman on this host
    was outside the brief.
    The upstream commit that introduced the feature says it needs Linux 6.18
    ([commit f172ff789b14226b51cea39f9373e7de2a35905a][commit_nsfs]).

Ranking:
`podman-shadow lean` > program that made the runtime folder > setting.
The lean run ranks first because only it can end the account-runtime pause processes
that no live `pause.pid` names and that pass the dead check;
the owner program ranks above the setting because it ends its own processes
on every kernel and owns the folder it deletes,
while the setting only prevents future ones and depends on kernel support.

## What does not work

- Killing a live pause process to free its worktree mounts:
  the guest showed `conmon` in the same mount namespace,
  so the container and `conmon` keep the copies alive after the pause process dies.
- Expecting `podman system migrate` to end the account-runtime processes no live
  `pause.pid` names:
  it acts only on `pause.pid` in the account's current `XDG_RUNTIME_DIR`
  (`libpod/runtime_migrate_linux.go:17-47`),
  and the account runtime had only one live `pause.pid`.
  It also stops every running container.
- Looking up a pause process's runtime folder by reading its environment:
  the brief forbids reading another process's environment;
  the check here uses `pause.pid` files,
  cgroup,
  user namespace and mount namespace
  instead.
- Waiting for the scopes to end:
  a `podman-pause-*.scope` has `DefaultDependencies=false` and no `RuntimeMaxSec`,
  so nothing ends it by itself.
- Terminating a live pause process whose container is still running and expecting
  `podman stop` to behave differently:
  the guest control showed the same SIGTERM timeout warning with the pause process
  alive.

## Upstream filing decision

Nothing is filed,
commented on or opened upstream by this record.
This section's draft is kept as an audit record marked "do not file as-is".

- `.out-of-scope/` was read.
  No file in it exempts Podman,
  rootless mode or the pause process;
  `cargo-workspace.md` mentions Podman only for package builds.
- Duplicate search on 2026-12-24 in `podman-container-tools/podman`:
  `gh search issues` for `pause process leak`,
  `orphan pause process`,
  `catatonit pause`,
  `pause.pid rootless`,
  `pause process remains after unit stopped`,
  and `gh search prs` for the same plus `podman-pause scope`.
  Results:
  [PR 18083][pr18083] merged `rootless: make sure we only use a single pause process`;
  [issue 29650][issue29650] and [issue 29986][issue29986] closed about
  `is_pause_process` reading `/proc/<pid>/environ`;
  [issue 30047][issue30047] open about a config load failure hiding the joined mount
  namespace;
  [PR 27604][pr27604] merged about `podman system migrate` when the pause process and
  conmon were killed.
  No issue or pull request describes many orphan pause processes accumulating across
  replacement.
- In-progress check:
  commits touching `pkg/rootless/rootless_linux.c` on the default branch ended at
  `5760e9ae7b38ffd68eb427dea8ce70736a890f66` on 2026-11-07,
  about `connection` in `can_use_shortcut`,
  not pause-process lifetime.
  `gh pr list --state all --search "pause process in:title"` held no open fix.
- Constraint 1,
  is it really upstream's fault:
  partly.
  The source shows Podman removes `pause.pid` when a join fails and creates a new pause
  process while the old one is not stopped (`rootless.go:69-73`,
  `system_linux.go:93-110`),
  but the exact join failure that made 114 processes on this host was not captured.
- Constraint 2,
  can upstream fix it:
  yes.
  A fix that stops the previous pause process before replacing `pause.pid`,
  or that does not create a second pause process in the join path,
  is within the rootless code.
- Constraint 3,
  does upstream support the use case:
  rootless Podman with a per-user `XDG_RUNTIME_DIR` is a documented mode,
  and rootless pause scope handling is in the tree.
  Multiple concurrent rootless commands in one runtime folder are common.
- Constraint 4,
  would the repository welcome our contribution:
  no for an agent-authored report.
  `.github/PULL_REQUEST_TEMPLATE.md:9` requires the PR description,
  commit message and GitHub comments to be human-written per the LLM Policy
  ([pull request template][pr_template]),
  and `LLM_POLICY.md:3` in the checked tree points to the organization-wide policy
  ([LLM_POLICY.md][llm_policy]).
  The filing is therefore not ours to make.
- Constraint 5,
  will they likely fix it:
  no position found in the searches;
  no recent commit in the pause path and no open duplicate.
- Constraint 6,
  prototyped minimal fix:
  not run.
  Version and reproducer were not narrowed to one Podman code path,
  and constraint 4 already stops an agent-written filing.
  The guest check demonstrates one dead pause process whose runtime folder was
  removed while the process survived,
  which is the disposable-folder case in the source.
  No upstream patch was built.

Draft upstream issue,
do not file as-is:

```markdown
# Rootless Podman leaves orphan catatonit pause processes when it replaces pause.pid

## What I see

After many rootless Podman commands or after deleting a disposable XDG_RUNTIME_DIR,
several processes named `catatonit -P` remain alive, each in its own
`podman-pause-<hex>.scope` or in a dead service cgroup.

On one host (Podman 6.2.1, commit 3471162efb28760529d852706c493c29245def6d)
114 live `catatonit -P` processes existed, 73 distinct mount namespaces,
only one `pause.pid` existed in the account runtime,
and the oldest process had run for days.

## Reproduction

In a guest with rootless Podman 6.2.1:

1. Create `/var/tmp/rt-dead` owned by the user and set `XDG_RUNTIME_DIR` to it.
2. Run `podman --cgroup-manager=cgroupfs images` as the user.
3. Read `/var/tmp/rt-dead/libpod/tmp/pause.pid` and check the named process.
4. Delete `/var/tmp/rt-dead`.
5. The named `catatonit -P` process is still alive, no `pause.pid` names it,
   and no other process shares its user or mount namespace.

## Source path

- `pkg/util/utils_supported.go:30-38` sets the state directory to
  `$XDG_RUNTIME_DIR/libpod/tmp`.
- `pkg/rootless/rootless.go:34-75` removes `pause.pid` when a join fails.
- `pkg/domain/infra/abi/system_linux.go:69-110` then creates a new pause process
  and calls `MovePauseProcessToScope`.
- `pkg/rootless/rootless_linux.c:975-1112` creates the pause process,
  and `:1237-1255` calls `create_pause_process` from the join path.
- `vendor/go.podman.io/common/pkg/systemd/systemd_linux.go:74-123` moves it into
  a scope with `DefaultDependencies=false`.

## Expected

Either the old pause process is stopped when it is replaced or becomes unreachable,
or a deleted runtime folder does not leave a live pause process.
```

## Status

Unapproved and non-final;
the owner declares completion.
No host process was ended and no unit was stopped.

[pause-pid-deletion]: rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace.md

[podman_cannot_see]: podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md
[utils_supported]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/util/utils_supported.go#L30-L38
[system_linux]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/domain/infra/abi/system_linux.go#L69-L110
[rootless_go]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless.go#L34-L75
[rootless_linux]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L527-L534
[rootless_linux_create]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L975-L1112
[rootless_linux_reexec]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L1306-L1464
[rootless_linux_shortcut]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L812-L870
[systemd_linux]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/go.podman.io/common/pkg/systemd/systemd_linux.go#L74-L123
[systemd_linux_default]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/go.podman.io/common/pkg/systemd/systemd_linux.go#L118-L123
[migrate_linux]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/runtime_migrate_linux.go#L17-L47
[migrate_stop]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/runtime_migrate.go#L103-L119
[migrate_containers]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/runtime_migrate.go#L36-L50
[reset_go]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/reset.go#L155-L157
[podman_man]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/docs/source/markdown/podman.1.md#L326-L329
[pr_template]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/.github/PULL_REQUEST_TEMPLATE.md#L7-L18
[commit_nsfs]: https://github.com/podman-container-tools/podman/commit/f172ff789b14226b51cea39f9373e7de2a35905a
[homedir_unix]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/go.podman.io/storage/pkg/homedir/homedir_unix.go#L143-L181
[rootless_shortcut_list]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L594-L643
[rootless_join]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L1237-L1255
[llm_policy]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/LLM_POLICY.md#L1-L5
[pr18083]: https://github.com/podman-container-tools/podman/pull/18083
[issue29650]: https://github.com/podman-container-tools/podman/issues/29650
[issue29986]: https://github.com/podman-container-tools/podman/issues/29986
[issue30047]: https://github.com/podman-container-tools/podman/issues/30047
[pr27604]: https://github.com/podman-container-tools/podman/pull/27604
