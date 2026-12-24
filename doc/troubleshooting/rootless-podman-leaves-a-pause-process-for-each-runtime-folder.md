# Rootless Podman 6.2.1 leaves a catatonit pause process for every runtime folder, and nothing ends the orphans

Unapproved and non-final:
written by an agent session on 2026-12-24 from host observations and source reading.
Host measurements,
guest checks and the proposed changes are being filled in below.

## Symptom

On 2026-12-24T05:13:54-05:00 this account had 114 live processes named `catatonit -P`.
Of them 99 sat in transient `podman-pause-<hex>.scope` units,
7 in transient `container-of-*.service` units whose jobs had ended,
7 in active `run-p*.scope` command scopes,
and 1 in the `claude-code-bash` cgroup.
The oldest had run since 2026-12-19T20:53:43-05:00.
Only one of the 114 PIDs appeared in a live `pause.pid` file,
`/run/user/1000/libpod/tmp/pause.pid` naming 3312297.

Each pause process held its own user and mount namespaces,
and its mount namespace carried a copy of every mount that stood when it was created,
including the ZFS mounts of worktrees under `.claude/worktrees/`.
That is how one of them kept an overlay of a finished build alive and made
`git worktree remove` fail with `dataset is busy`
(`doc/troubleshooting/buildah-context-overlay-keeps-a-zfs-worktree-busy.md`).

## Root cause

### When Podman starts one

Podman 6.2.1 (`3471162efb28760529d852706c493c29245def6d`) creates the process once per
rootless state directory when no live pause process can be joined.
The state directory is fixed by `XDG_RUNTIME_DIR`:

```go
// pkg/util/utils_supported.go:28-41 (podman v6.2.1, commit 3471162efb28760529d852706c493c29245def6d)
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

`homedir.GetRuntimeDir()` reads `XDG_RUNTIME_DIR`,
else `/run/user/<uid>`,
else
`/tmp/storage-run-<uid>` (`vendor/go.podman.io/storage/pkg/homedir/homedir_unix.go:143-181`).
The pause state directory therefore moves with `XDG_RUNTIME_DIR` alone.
`--root`,
`--runroot` and `--tmpdir` do not create separate pause processes.
The comment in `GetRootlessStateDir` says so,
and the pause PID file path is built from `state_dir` in C
(`pkg/rootless/rootless_linux.c:976-983`).
A different runtime folder gives a different `pause.pid` and a different pause process;
changing `--root`,
`--runroot` or `--tmpdir` alone keeps the same one.

`pkg/domain/infra/abi/system_linux.go:69-110` shows the rootless setup path:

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
		// TryJoinFromFilePaths fails with ESRCH when the PID are all not valid anymore
		// In this case create a new userns.
		if errors.Is(err, unix.ESRCH) {
			logrus.Warnf("Failed to join existing conmon namespace, creating a new rootless podman user namespace. If there are existing container running please stop them with %q to reset the namespace", os.Args[0]+" system migrate")
			became, ret, err = rootless.BecomeRootInUserNS(stateDir)
		}
	} else {
		logrus.Info("Creating a new rootless user namespace")
		became, ret, err = rootless.BecomeRootInUserNS(stateDir)
	}

	if err != nil {
		return fmt.Errorf("fatal error, invalid internal status, unable to create a new pause process: %w. Try running %q and if that doesn't work reboot to recover", err, os.Args[0]+" system migrate")
	}
	if !noMoveProcess {
		systemd.MovePauseProcessToScope(rootless.GetPausePidPath(stateDir))
	}
```

The C setup creates the process with `clone(CLONE_NEWUSER|CLONE_NEWNS)`,
forks a child
that clears its environment,
sets `_PODMAN_PAUSE=1` and re-executes Podman,
which then
executes `catatonit -P` (`pkg/rootless/rootless_linux.c:1306-1464`,
`:976-1112`,
`:527-530`,
`:711-746`).
`pkg/rootless/rootless_linux.go:34-75` removes `pause.pid` when a join fails,
so the next call creates a fresh pause process while the previous one stays alive.
The C shortcut at `pkg/rootless/rootless_linux.c:810-900` joins an existing pause
process directly for most commands;
commands it skips (`mount`,
`machine`,
`version`,
`context`,
`search`,
`compose`,
`container mount`,
`image mount`,
`container scp`,
`image scp`,
per `can_use_shortcut` at `:594-643`) and failed shortcuts go through
Go setup and replace the state.

`MovePauseProcessToScope` puts the new pause process in a transient
`podman-pause-<hex>.scope` under `user.slice` with `DefaultDependencies=false`
(`vendor/go.podman.io/common/pkg/systemd/systemd_linux.go:72-100` and `:110-140`).
These scopes have no `RuntimeMaxSec` and are not stopped when the command that created
them ends.

### What ends one, and what does not

- `podman system migrate` ends only the pause process named by the current account
  state directory's `pause.pid`:
  `libpod/runtime_migrate.go:104-119` calls
  `stopPauseProcess`,
  and `libpod/runtime_migrate_linux.go:17-47` removes
  `ns_handles` and `pause.pid` and sends `SIGKILL`.
  It also stops every running
  container of that account first (`runtime_migrate.go:33-39`).
- `podman system reset` also calls `stopPauseProcess` (`libpod/reset.go:155`).
- A reboot ends all processes and their scopes.
- Ending the unit ends the processes in its cgroup.
  For a pause process moved to its own `podman-pause-*.scope` with
  `DefaultDependencies=false`,
  no unit end happens by itself.
  For a pause process left in a dead transient service or run scope,
  the unit end
  did not kill it when `KillMode=process` applied,
  or the unit is still active.
- A pause process whose runtime folder was deleted has no `pause.pid` left to name it.
  No `podman system migrate` or `reset` from the account runtime can find it,
  because both read `$XDG_RUNTIME_DIR/libpod/tmp/pause.pid`.
  Nothing of Podman's own ever ends it again.

## Verification

Version under test:
Podman 6.2.1 (`podman --version`),
source tag `v6.2.1`
at commit `3471162efb28760529d852706c493c29245def6d`.
Source clone is `containers/podman` at that tag.
Host inventory commands are read-only and never read a process environment.

### Pause processes on this host, 2026-12-24T05:13:54-05:00

- `ps -eo pid=,comm=,args=` with `comm == catatonit` and `-P` in `args`: 114.
- Unit classes by `/proc/<pid>/cgroup`:
  99 `podman-pause-*.scope`,
  7 `container-of-*.service`,
  7 `run-p*.scope`,
  1 `claude-code-bash`.
- Unique mount namespaces: 73.
  Unique user namespaces: 73.
- `mountinfo` lines summed over the 73 unique mount namespaces: 6577.
  Summed over all 114 processes: 10299.
  A later read of the same kind gave 6431 lines and 1680 lines naming
  `.claude/worktrees/` mounts across the 73 namespaces.
- `smaps_rollup` `Pss:` total over the 114:
  456 kB;
  `VmRSS:` total 912 kB.
- Only `/run/user/1000/libpod/tmp/pause.pid` existed,
  naming PID 3312297.
  Its process was in `podman-pause-ff3e2831.scope`,
  started 2026-12-22T21:02:40-05:00.
- 73 mount namespaces for 114 processes means 41 processes share a namespace
  with another pause process,
  for example 10 in `mnt:[4026533770]`,
  8 in `mnt:[4026533804]`,
  7 in `mnt:[4026533798]`.
  Some of those namespaces also held `fuse-overlayfs` helpers.

### Which repository programs start Podman, and with which runtime folder

Being completed:
a line per package and script,
its `XDG_RUNTIME_DIR`,
whether it creates or removes a runtime folder,
and whether it ends the pause process.

### The hundred's cost

Being completed:
mount counts,
memory in a guest,
and mount/unmount timing with
and without 100 following mount namespaces in a guest.

### Telling a dead pause process from a live one

Being completed:
the check shown on both kinds in a guest.

### What goes wrong when a live one is ended

Being completed:
guest check of stopping a pause process that has a running container.

## Verified workarounds

### Who should end them, ranked

Being completed:
the program that made the runtime folder,
`cargo-shadow lean run`,
and a setting that avoids them.

## What does not work

Being completed.

## Upstream filing decision

Being completed:
the 6-constraint audit and a draft,
not filed.
