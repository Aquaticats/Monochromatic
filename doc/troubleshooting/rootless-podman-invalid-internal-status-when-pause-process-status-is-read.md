# Rootless Podman 6.2.1 fails with "fatal error, invalid internal status, unable to create a new pause process" when it cannot join or create its pause process

Evidence date 2026-12-17,
from issue 6740 and the surviving polkit-rule planning record,
with Podman 6.2.1 source at tag `v6.2.1`,
commit `3471162efb28760529d852706c493c29245def6d`.

Issue 6740 records that the round
`planning-the-polkit-rule-proposal-is-revised-against-its-gate-read-finding-by-finding-1`
met `invalid internal status` from rootless Podman's pause-process failure
and kept the exact message and two control arms only in its expiring report.
The report is no longer on disk,
so the exact wrapped cause and each arm's full stderr cannot be quoted from it.
A fresh `podman info` on this host on 2026-12-17 ran cleanly,
so this failure was not seen again.

## Symptom

A rootless Podman command stops while setting up its rootless user namespace.
The visible error contains `fatal error, invalid internal status, unable to create a new pause process`.
That text is the wrapper Podman prints for an error from pause-process setup
or namespace creation:

```text
fatal error, invalid internal status, unable to create a new pause process: <inner error>. Try running "<podman> system migrate" and if that doesn't work reboot to recover
```

The surviving planning record from the round says `podman run` failed in every arm,
inside a masked user unit and outside any unit alike,
with the same message about an invalid internal status and a pause process.
The two arms therefore answered the same way:
the masked unit was not the trigger.
The exact inner error after the colon was in the round's report and is not available to quote.
Issue 6740 calls the failure rootless Podman reading the status of a paused process;
the source shows that the pause PID file and the process behind it are input to this path.

On 2026-12-17 this host's `podman --version` printed `podman version 6.2.1`,
and `podman info --format '{{.Host.Security.Rootless}}'` printed `true` and exited `0`.

## Root cause

`pkg/domain/infra/abi/system_linux.go` gets the rootless state directory
(`util.GetRootlessStateDir()`),
tries the pause process through `rootless.TryJoinPauseProcess`,
then joins running containers' conmon namespaces or creates a new user namespace,
and wraps any error left at `pkg/domain/infra/abi/system_linux.go:107`:

[system_linux.go at v6.2.1](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/domain/infra/abi/system_linux.go#L69-L108)

```go
// pkg/domain/infra/abi/system_linux.go (tag v6.2.1)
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
	if err != nil {
		return fmt.Errorf("fatal error, invalid internal status, unable to create a new pause process: %w. Try running %q and if that doesn't work reboot to recover", err, os.Args[0]+" system migrate")
	}
```

`TryJoinPauseProcess` reads the rootless state directory's `pause.pid` file
and asks `TryJoinFromFilePaths` to join the process it names.
If joining fails it locks `pause.pid`,
retries once,
removes the file if it still cannot join,
and returns no error on that removal path;
errors reading or locking the file are returned.
See `pkg/rootless/rootless.go:34-75`:

[rootless.go at v6.2.1](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless.go#L34-L75)

```go
// pkg/rootless/rootless.go (tag v6.2.1)
func TryJoinPauseProcess(stateDir string) (bool, int, error) {
	nsHandlesPath := GetNamespaceHandlesPath(stateDir)
	if err := fileutils.Exists(nsHandlesPath); err == nil {
		return false, -1, nil
	}
	pausePidPath := GetPausePidPath(stateDir)
	if err := fileutils.Exists(pausePidPath); err != nil {
		if errors.Is(err, os.ErrNotExist) {
			return false, -1, nil
		}
		return false, -1, err
	}
	became, ret, err := TryJoinFromFilePaths("", []string{pausePidPath})
	if err == nil {
		return became, ret, nil
	}
	pidFileLock, err := lockfile.GetLockFile(pausePidPath)
...
	became, ret, err = TryJoinFromFilePaths("", []string{pausePidPath})
	if err != nil {
		// It is still failing.  We can safely remove it.
		os.Remove(pausePidPath)
		return false, -1, nil
	}
	return became, ret, err
}
```

`TryJoinFromFilePaths` reads the PID file,
checks the PID is alive with `unix.Kill(pid, 0)`,
and calls `joinUserAndMountNS`.
A failed join is reported with a warning and the path is removed
only when `isPauseProcess(pid)` does not find `_PODMAN_PAUSE=1` in `/proc/<pid>/environ`.
`isPauseProcess` is a best-effort read:
any error reading `/proc/<pid>/environ` returns false.
See `pkg/rootless/rootless_linux.go:429-480`:

[rootless_linux.go at v6.2.1](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.go#L429-L480)

```go
// pkg/rootless/rootless_linux.go (tag v6.2.1)
func isPauseProcess(pid int) bool {
	data, err := os.ReadFile(fmt.Sprintf("/proc/%d/environ", pid))
	if err != nil {
		return false
	}
	for entry := range bytes.SplitSeq(data, []byte{0}) {
		if string(entry) == "_PODMAN_PAUSE=1" {
			return true
		}
	}
	return false
}
...
			if pid > 0 && unix.Kill(pid, 0) == nil {
				joined, ret, err := joinUserAndMountNS(uint(pid), stateDir)
				if err == nil {
					return joined, ret, nil
				}
				if !isPauseProcess(pid) {
					logrus.Warningf("pause.pid file refers to PID %d which is not a pause process, the process may have exited and the PID been recycled. Removing %s", pid, path)
					os.Remove(path)
					lastErr = err
					continue
				}
				lastErr = err
			}
...
	if lastErr != nil {
		return false, 0, lastErr
	}
	return false, 0, fmt.Errorf("could not find any running process: %w", unix.ESRCH)
```

`joinUserAndMountNS` re-executes Podman to join the target's user and mount namespaces
and fails if re-exec or the wait for the child fails
(`pkg/rootless/rootless_linux.go:146-163`):

[rootless_linux.go joinUserAndMountNS at v6.2.1](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.go#L146-L163)

```go
// pkg/rootless/rootless_linux.go (tag v6.2.1)
func joinUserAndMountNS(pid uint, stateDir string) (bool, int, error) {
...
	pidC := C.reexec_userns_join(C.int(pid), cStateDir)
	if int(pidC) < 0 {
		return false, -1, fmt.Errorf("cannot re-exec process to join the existing user namespace")
	}
	return waitAndProxySignalsToChild(pidC)
}
```

So the wrapper at `system_linux.go:107` can report an error while joining an existing pause process,
joining a running container's conmon process,
or creating a new rootless user namespace and pause process.
The round kept no inner error,
so which of those produced the exact line on 2026-11-30 is not established by the surviving evidence.
The evidence does rule out the masked unit as the trigger,
because both control arms failed the same way.
`doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`
records another failure of the same pause-process machinery,
where the running pause process had stale mount visibility and `podman system migrate` replaced it.

## Verification

Version under test:
Podman 6.2.1 on this host (`podman --version`),
source tag `v6.2.1` at commit `3471162efb28760529d852706c493c29245def6d`.

Commands run on 2026-12-17:

```sh
podman --version
# podman version 6.2.1

podman info --format '{{.Host.Security.Rootless}}'
# true
```

The second command exited `0`,
so the pause-process failure is not present on this host now.

Failing catalog from the 2026-11-30 probe as preserved in the planning record:

- `podman run` inside a masked user unit:
  answered the same failure about an invalid internal status and a pause process.
- `podman run` outside any unit:
  answered the same failure.

The exact standard error text of the two arms,
including the wrapped inner error,
was kept only in the round's report and could not be retrieved on 2026-12-17.
No state that reproduces the failure was available to run fresh,
so this record marks the failing arms as not seen again rather than claiming a new run.

## Verified workarounds

### Replace the rootless pause process with `podman system migrate`

What it changes:
run the command as the account that started Podman,
from the host,
with no container running:

```sh
podman ps --quiet
podman system migrate
```

Podman's own error names `podman system migrate` as the first recovery step.
`doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`
verified this command on 2026-12-15 for the pause process,
where `podman unshare` then saw mounts the old pause process could not.
Podman 6.2.1's `libpod/runtime_migrate.go` and `libpod/runtime_migrate_linux.go`
stop the pause process and reset its state.

What it gives up:
`podman system migrate` stops every running container of that account,
so it is safe only when none is running;
the next Podman command starts a fresh pause process;
and the workaround repairs this host's state,
not a defect in a particular Podman invocation.

### Reboot

What it changes:
the error's second recovery step is to reboot,
which removes any stale pause process and user namespace.

What it gives up:
every running container and every process on the machine stops;
commit and push any work first.

## What does not work

- Blaming the masked user unit:
  the same failure occurred outside any unit in the control arm,
  so changing or avoiding the mask does not fix it.
- Retrying the command against the same stale pause process and namespace state:
  the source's wrap at `system_linux.go:107` reports the failure before the command's work starts,
  and `TryJoinPauseProcess` already retries once under the `pause.pid` lock.
- Removing `pause.pid` by hand:
  `TryJoinPauseProcess` locks and removes the file itself when joining a stale pause process fails,
  and a hand removal does not repair a failure in creating the new user namespace.
  It can also orphan running containers that rely on the existing pause process.

## Upstream filing decision

Nothing is filed,
commented on,
or opened upstream by this record.

- `.out-of-scope/` holds no file naming Podman,
  rootless mode or the pause process.
- Constraint 1 (is it really upstream's fault):
  no.
  The message is a generic wrapper around an error from pause-process or user-namespace setup,
  the two control arms show it is not specific to the masked unit,
  and the surviving evidence does not show a Podman defect.
- Constraints 2 to 5:
  not walked for a filing,
  because constraint 1 fails;
  no filing artifact is kept.
- Constraint 6:
  not walked,
  for the same reason.
- Filing is the poster's decision in any case,
  and this record makes no filing.

## Status

Unapproved and non-final;
the owner declares completion.
