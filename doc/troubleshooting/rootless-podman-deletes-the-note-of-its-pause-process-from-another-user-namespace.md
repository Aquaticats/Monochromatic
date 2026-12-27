# Rootless Podman 6.2.1 deletes the pause.pid of its live pause process from a nested user namespace and then fails with status 125

Unapproved and non-final;
written by an agent session on 2026-12-27 from Podman source reading and real invocations.
The owner declares completion.
Evidence is in
[`rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/README.md).

## Status and decisions

- The reproduction used a private `HOME` and `XDG_RUNTIME_DIR` and created and
  ended only its own pause processes,
  named by the private `pause.pid` files.
- Each step that needed a rootless user namespace ran from a transient user
  service outside the agent session's user namespace.
  Each call inside a user namespace ran from a scope that stayed in it.
- The prototype patch is a minimal fix in the three rootless files.
  It keeps deleting a stale `pause.pid` whose process is gone (`ENOENT`).
  The multi-hunk diff is kept beside this page as
  [the patch](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace.patch).
- The draft stays in this repository and is not posted anywhere.
  It is marked not fileable.
- The two nearby open pages each received one sentence with a link to this page.
  Neither says this failure caused their recorded incidents.
- One early `/usr/bin/podman --version` of this run ran against the account
  runtime folder before the private harness was in use.
  It printed the same warning and removed
  `/run/user/1000/libpod/tmp/pause.pid`,
  while the account pause process stayed alive.
  No capture in the evidence folder uses the account runtime folder.

## Symptom

A rootless Podman command inside a nested user namespace whose uid map is
`1000 1000 1` prints the stale-PID warning for a live pause process and removes
its `pause.pid`,
then exits `125` when it cannot make a replacement:

```text
pause.pid file refers to PID 2808475 which is not a pause process, the process may have exited and the PID been recycled. Removing <runtime>/libpod/tmp/pause.pid
Error: fatal error, invalid internal status, unable to create a new pause process: cannot set up namespace using "/usr/bin/newuidmap": exit status 1. Try running "/usr/bin/podman system migrate" and if that doesn't work reboot to recover
```

Basis:
real invocation in
[`00-reproduction-and-control.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/00-reproduction-and-control.txt).

The variant depends on the command:

- `podman unshare true` uses the C shortcut and prints the warning on standard
  error,
  then exits `125`.
  Basis:
  real invocation in
  [`03-inside-userns-c-shortcut-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/03-inside-userns-c-shortcut-removes-pause-pid.txt).
- `podman search` skips the C shortcut,
  reaches the Go setup,
  and prints the
  warning as a logrus line with `time=` and `level=warning`,
  then exits `125`.
  Basis:
  real invocation in
  [`05-inside-userns-go-path-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/05-inside-userns-go-path-removes-pause-pid.txt).
- `podman --version` exits `0` and still removes the `pause.pid` of a live
  pause process,
  with the same warning and no error.
  Basis:
  real invocation in
  [`07-inside-userns-root-flag-version-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/07-inside-userns-root-flag-version-removes-pause-pid.txt).
- `podman version` exits `0` and leaves `pause.pid` alone.
  Basis:
  real invocation in
  [`06-inside-userns-version-subcommand-keeps-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/06-inside-userns-version-subcommand-keeps-pause-pid.txt).

The pause process itself stays alive while its `pause.pid` is gone.
The next call from outside the user namespace exits `0` and writes a new
`pause.pid` for a new pause process,
while the old pause process is still alive.
Basis:
real invocation in
[`00-reproduction-and-control.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/00-reproduction-and-control.txt).

## Root cause

### The state folder and the C shortcut

The rootless state folder is `$XDG_RUNTIME_DIR/libpod/tmp`.
Source:
[`pkg/util/utils_supported.go:30-38`][utils_supported].

```go
// pkg/util/utils_supported.go:30-38 (tag v6.2.1)
func GetRootlessStateDir() (string, error) {
	runtimeDir, err := homedir.GetRuntimeDir()
	if err != nil {
		return "", err
	}
	return filepath.Join(runtimeDir, "libpod", "tmp"), nil
}
```

A `podman` binary runs the C constructor first.
When `argv[0]` contains `podman` and no non-flag argument is one of the
excluded subcommands,
`can_use_shortcut` allows the shortcut.
Source:
[`pkg/rootless/rootless_linux.c:605-643`][rootless_c_can_use_shortcut].

```c
// pkg/rootless/rootless_linux.c:614-627 (tag v6.2.1)
  if (strstr (argv[0], "podman") == NULL)
    return false;

  for (argc = 0; argv[argc]; argc++)
    {
      if (argc == 0 || argv[argc][0] == '-')
        continue;

      if (strcmp (argv[argc], "mount") == 0
          || strcmp (argv[argc], "machine") == 0
          || strcmp (argv[argc], "version") == 0
          || strcmp (argv[argc], "context") == 0
          || strcmp (argv[argc], "search") == 0
          || strcmp (argv[argc], "compose") == 0)
        {
          ret = false;
          break;
        }
```

The shortcut reads `pause.pid`,
opens `/proc/<pid>/ns/user`,
opens `/proc/<pid>/ns/mnt`,
and calls `setns` on the user namespace.
All three failure arms call `check_stale_pause_pid`.
Source:
[`pkg/rootless/rootless_linux.c:870-910`][rootless_c_shortcut].

```c
// pkg/rootless/rootless_linux.c:892-910 (tag v6.2.1)
      userns_fd = open_namespace (pid, "user");
      if (userns_fd < 0)
        {
          check_stale_pause_pid (pid, path);
          return;
        }

      mntns_fd = open_namespace (pid, "mnt");
      if (mntns_fd < 0)
        {
          check_stale_pause_pid (pid, path);
          return;
        }

      if (setns (userns_fd, 0) < 0)
        {
          check_stale_pause_pid (pid, path);
          return;
        }
```

`open_namespace` builds `/proc/<pid>/ns/<file>` and returns `open`'s result.
Source:
[`pkg/rootless/rootless_linux.c:695-709`][rootless_c_open_namespace].

In the reproduction the first arm is the one that fires.
`open` of `/proc/<pid>/ns/user` fails with `EACCES` inside the nested user
namespace,
so `mnt` and `setns` are not reached.
Basis:
real invocation trace in
[`04-inside-userns-strace-open-eacces.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/04-inside-userns-strace-open-eacces.txt);

```text
openat(AT_FDCWD, "/proc/1999214/ns/user", O_RDONLY|O_CLOEXEC) = -1 EACCES (Permission denied)
openat(AT_FDCWD, "/proc/1999214/environ", O_RDONLY|O_CLOEXEC) = -1 EACCES (Permission denied)
unlink("<runtime>/libpod/tmp/pause.pid") = 0
```

### `is_pause_process` treats any read error as not a pause process

`check_stale_pause_pid` calls `is_pause_process`.
That function reads `/proc/<pid>/environ` and returns `0` on open failure or any
read failure,
the same value it returns when the environment has no
`_PODMAN_PAUSE=1` entry.
`check_stale_pause_pid` therefore unlinks `pause.pid` on `EACCES`.
Source:
[`pkg/rootless/rootless_linux.c:645-693`][rootless_c_is_pause];

```c
// pkg/rootless/rootless_linux.c:645-693 (tag v6.2.1)
/* Best-effort check: read /proc/<pid>/environ and look for _PODMAN_PAUSE=1.
   Returns 1 if found, 0 if not found or on any error.  */
static int
is_pause_process (long pid)
{
...
  fd = open (environ_path, O_RDONLY | O_CLOEXEC);
  if (fd < 0)
    return 0;
...
  return 0;
}

static void
check_stale_pause_pid (long pid, const char *path)
{
  if (!is_pause_process (pid))
    {
      fprintf (stderr, "pause.pid file refers to PID %ld which is not a pause process, the process may have exited and the PID been recycled. Removing %s\n", pid, path);
      unlink (path);
    }
}
```

The other two shortcut arms share this check,
so a failed open of
`/proc/<pid>/ns/mnt` or a failed `setns` on the user namespace follows the same
unlink path (source at
[`pkg/rootless/rootless_linux.c:899-910`][rootless_c_shortcut]).

### The 125 that follows the deletion

The shortcut returns after deleting `pause.pid`.
The Go setup calls `TryJoinPauseProcess`,
which now finds no `pause.pid` and
returns without joining.
`SetupRootless` then calls `BecomeRootInUserNS`.
Creating a new user namespace with `newuidmap` fails inside the nested user
namespace,
and the wrapper reports it as fatal.
Source:
[`pkg/domain/infra/abi/system_linux.go:69-107`][system_linux].

```go
// pkg/domain/infra/abi/system_linux.go:74-107 (tag v6.2.1)
	became, ret, err := rootless.TryJoinPauseProcess(stateDir)
	if err != nil {
		return err
	}
	if became {
		os.Exit(ret)
	}
...
	} else {
		logrus.Info("Creating a new rootless user namespace")
		became, ret, err = rootless.BecomeRootInUserNS(stateDir)
	}

	if err != nil {
		return fmt.Errorf("fatal error, invalid internal status, unable to create a new pause process: %w. Try running %q and if that doesn't work reboot to recover", err, os.Args[0]+" system migrate")
	}
```

Basis for the inner error:
real invocation in
[`03-inside-userns-c-shortcut-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/03-inside-userns-c-shortcut-removes-pause-pid.txt),
which prints
`newuidmap: write to uid_map failed: Operation not permitted`.

### The Go twin does the same

When the C shortcut is skipped,
for example for `podman search`
([`can_use_shortcut` exclusion at rootless_linux.c:626][rootless_c_can_use_shortcut]),
`SetupRootless` runs unless the command has `ParentNSRequired`
(see [`cmd/podman/root.go:427-442`][podman_root_go_setup]).
The Go `isPauseProcess` returns `false` on any `os.ReadFile` error.
`TryJoinFromFilePaths` then logs the warning and calls `os.Remove(path)`.
Source:
[`pkg/rootless/rootless_linux.go:427-440`][rootless_go_is_pause] and
[`pkg/rootless/rootless_linux.go:446-476`][rootless_go_join].

```go
// pkg/rootless/rootless_linux.go:427-440 (tag v6.2.1)
func isPauseProcess(pid int) bool {
	data, err := os.ReadFile(fmt.Sprintf("/proc/%d/environ", pid))
	if err != nil {
		return false
	}
...
	return false
}
```

```go
// pkg/rootless/rootless_linux.go:462-472 (tag v6.2.1)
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
```

`TryJoinPauseProcess` also retries once while holding the `pause.pid` lock and
removes the file when the join still fails.
Source:
[`pkg/rootless/rootless.go:34-76`][rootless_go_try_join].

```go
// pkg/rootless/rootless.go:68-74 (tag v6.2.1)
	became, ret, err = TryJoinFromFilePaths("", []string{pausePidPath})
	if err != nil {
		// It is still failing.  We can safely remove it.
		os.Remove(pausePidPath)
		return false, -1, nil
	}
	return became, ret, err
```

Basis:
real invocation of `podman search` in
[`05-inside-userns-go-path-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/05-inside-userns-go-path-removes-pause-pid.txt).

### Why `podman version` works and `podman --version` does not

The `version` subcommand carries `ParentNSRequired`.
Source:
[`cmd/podman/system/version.go:19-28`][podman_version_go].
That skips `SetupRootless`,
and `"version"` is excluded from the C shortcut.
The root flag `--version` starts with `-`,
so `can_use_shortcut` skips it at
[`rootless_linux.c:619`][rootless_c_can_use_shortcut].
The shortcut then runs and deletes `pause.pid` before the flag is handled.
Basis:
source reading and real invocations in
[`06-inside-userns-version-subcommand-keeps-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/06-inside-userns-version-subcommand-keeps-pause-pid.txt)
and
[`07-inside-userns-root-flag-version-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/07-inside-userns-root-flag-version-removes-pause-pid.txt).

## Verification

Version under test:
Podman 6.2.1,
source tag `v6.2.1`,
commit
`3471162efb28760529d852706c493c29245def6d`.
`podman version` in a nested user namespace prints
`Git Commit: 3471162efb28760529d852706c493c29245def6d`.
Basis:
real invocation in
[`06-inside-userns-version-subcommand-keeps-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/06-inside-userns-version-subcommand-keeps-pause-pid.txt).

### Reproduction harness

The harness uses only a private `HOME` and `XDG_RUNTIME_DIR`,
and never reads or
writes `/run/user/1000`.
Run the outside steps from a host shell,
or from a transient user service when
the caller is itself inside a user namespace.
Run the inside step from the nested user namespace.
The exact run recorded in
[`00-reproduction-and-control.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/00-reproduction-and-control.txt)
used a fixed private base folder in place of `mktemp`.

```sh
# doc/troubleshooting/rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace.md
work=$(mktemp --directory)
mkdir --parents "$work/home" "$work/run"
chmod 700 "$work" "$work/home" "$work/run"
P() {
  env --unset=DBUS_SESSION_BUS_ADDRESS --unset=CONTAINERS_CONF_OVERRIDE \
    --unset=XDG_DATA_HOME --unset=XDG_CONFIG_HOME --unset=XDG_STATE_HOME \
    HOME="$work/home" XDG_RUNTIME_DIR="$work/run" /usr/bin/podman "$@"
}
# Outside the user namespace: create the pause process.
P unshare true
# Control: a second outside call keeps the same pause.pid.
P unshare true
# Inside a nested user namespace: deletes the note, then exits 125.
unshare --user --map-user=1000 --map-group=1000 sh -c '
  tr -s " " < /proc/self/uid_map
  env --unset=DBUS_SESSION_BUS_ADDRESS --unset=CONTAINERS_CONF_OVERRIDE \
    --unset=XDG_DATA_HOME --unset=XDG_CONFIG_HOME --unset=XDG_STATE_HOME \
    HOME="$1/home" XDG_RUNTIME_DIR="$1/run" /usr/bin/podman unshare true
' sh "$work"
test -e "$work/run/libpod/tmp/pause.pid" || echo "pause.pid gone"
# Outside again: creates a new pause process while the old one is still alive.
P unshare true
```

The reproductions created and ended only their own pause processes,
by the PIDs
read from the private `pause.pid` files.

### Working and failing catalogs

Working patterns,
all real invocations:

- First call outside the user namespace creates a catatonit pause process and
  exits `0`.
  See
  [`01-outside-create-pause-process.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/01-outside-create-pause-process.txt).
- Second call outside keeps the same `pause.pid`.
  See
  [`02-outside-second-call-keeps-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/02-outside-second-call-keeps-pause-pid.txt).
- `podman version` inside the nested user namespace exits `0` and keeps
  `pause.pid`.
  See
  [`06-inside-userns-version-subcommand-keeps-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/06-inside-userns-version-subcommand-keeps-pause-pid.txt).
- Outside call after the deletion exits `0` and creates a new pause process.
  See
  [`08-outside-call-after-removal-creates-new-pause-process.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/08-outside-call-after-removal-creates-new-pause-process.txt).

Failing patterns,
split by path,
all real invocations:

- C shortcut,
  `podman unshare true`:
  standard-error warning,
  deletion,
  newuidmap error,
  exit `125`.
  See
  [`03-inside-userns-c-shortcut-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/03-inside-userns-c-shortcut-removes-pause-pid.txt).
- C shortcut,
  `podman --version`:
  standard-error warning,
  deletion,
  exit `0`.
  See
  [`07-inside-userns-root-flag-version-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/07-inside-userns-root-flag-version-removes-pause-pid.txt).
- Go setup,
  `podman search`:
  logrus warning,
  deletion,
  newuidmap error,
  exit `125`.
  See
  [`05-inside-userns-go-path-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/05-inside-userns-go-path-removes-pause-pid.txt).
- Separate private runtime inside the nested user namespace:
  no pause process to delete,
  but no pause process can be created either,
  newuidmap error,
  exit `125`.
  See
  [`15-private-runtime-inside-userns-still-cannot-create-pause.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/15-private-runtime-inside-userns-still-cannot-create-pause.txt).

### Prototype fix

The fresh clone was made from
`https://github.com/podman-container-tools/podman.git`,
checked out at tag `v6.2.1`,
commit `3471162efb28760529d852706c493c29245def6d`.
Basis:
real invocation recorded in
[`prototype-source.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/prototype-source.txt).

The minimal probe is a Go program that calls `rootless.TryJoinPauseProcess`
with the private state folder and checks whether `pause.pid` survived:

```go
// probe-pausecheck/main.go (stand-in harness around the rootless package)
package main

import (
	"fmt"
	"os"
	"path/filepath"

	"go.podman.io/podman/v6/pkg/rootless"
)

func main() {
	stateDir := filepath.Join(os.Getenv("XDG_RUNTIME_DIR"), "libpod", "tmp")
	pausePidPath := rootless.GetPausePidPath(stateDir)

	_, _, err := rootless.TryJoinPauseProcess(stateDir)
	fmt.Fprintf(os.Stderr, "probe: TryJoinPauseProcess returned err=%v\n", err)

	if _, statErr := os.Stat(pausePidPath); statErr != nil {
		fmt.Fprintf(os.Stderr, "probe: FAIL pause.pid was removed\n")
		os.Exit(1)
	}
	if err == nil {
		fmt.Fprintf(os.Stderr, "probe: FAIL pause.pid kept but the join reported no error\n")
		os.Exit(2)
	}
	fmt.Fprintf(os.Stderr, "probe: OK pause.pid kept and the join failed with an error\n")
}
```

Built in the clone with:

```sh
# run in the fresh disposable clone of podman v6.2.1
GOTOOLCHAIN=local GOFLAGS=-mod=vendor go build -o ./prototype/podman-pause-probe ./probe-pausecheck
cp ./prototype/podman-pause-probe ./prototype/pause-check
```

Naming the binary `./podman-pause-probe` makes `argv[0]` contain `podman`,
so
the C shortcut runs.
Naming it `./pause-check` and invoking it from its own folder makes `argv[0]`
contain no `podman`,
so only the Go setup runs.

The patch changes three places:

- `is_pause_process` in `rootless_linux.c` returns `-1` when the environment
  cannot be read,
  `0` when the process is gone or has no marker,
  and `1` when
  the marker is found.
  `check_stale_pause_pid` unlinks only on `0` and prints a warning on `-1`.
- `isPauseProcess` in `rootless_linux.go` returns `(bool, error)` and reports
  `os.ErrNotExist` as not a pause process,
  other read errors as unknown.
  `TryJoinFromFilePaths` leaves the file on an unknown result.
- `TryJoinPauseProcess` in `rootless.go` leaves `pause.pid` in place when
  `isPauseProcess` reports a read error other than the process being gone.

Results,
all real invocations on the disposable clone:

- Before the patch,
  C shortcut:
  deletes `pause.pid`,
  probe exits `1`.
  See
  [`09-prototype-before-c-path-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/09-prototype-before-c-path-removes-pause-pid.txt).
- Before the patch,
  Go setup:
  deletes `pause.pid`,
  probe exits `1`.
  See
  [`10-prototype-before-go-path-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/10-prototype-before-go-path-removes-pause-pid.txt).
- After the patch,
  C shortcut:
  keeps `pause.pid`,
  probe exits `0`.
  See
  [`11-prototype-after-c-path-keeps-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/11-prototype-after-c-path-keeps-pause-pid.txt).
- After the patch,
  Go setup:
  keeps `pause.pid`,
  probe exits `0`.
  See
  [`12-prototype-after-go-path-keeps-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/12-prototype-after-go-path-keeps-pause-pid.txt).
- After the patch,
  dead PID in `pause.pid`,
  both paths:
  still remove the stale file.
  The probe exits `1` in these two captures because its check expects a kept
  file.
  See
  [`13-prototype-after-c-path-removes-dead-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/13-prototype-after-c-path-removes-dead-pid.txt)
  and
  [`14-prototype-after-go-path-removes-dead-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/14-prototype-after-go-path-removes-dead-pid.txt).

`gofmt -l pkg/rootless` printed nothing after the patch.
The full diff is in
[the patch file](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace.patch).

## Verified workarounds

### Call Podman from outside the nested user namespace

What it changes:
run the Podman command in the host session,
or hand it to a service the
account's manager starts outside the nested user namespace.
The command joins or creates the pause process as a normal rootless call.

Verified:
outside calls in
[`00-reproduction-and-control.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/00-reproduction-and-control.txt)
exited `0`,
kept the first pause process on the second call,
and created a new
one after an inside call deleted the note.

What it gives up:
a program inside the nested user namespace cannot run rootless Podman itself.
A fresh private `XDG_RUNTIME_DIR` inside the namespace prevents deletion of an
outside note but still fails to create a pause process here,
as
[`15-private-runtime-inside-userns-still-cannot-create-pause.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/15-private-runtime-inside-userns-still-cannot-create-pause.txt)
shows.

### Use `podman version` instead of `podman --version` inside the namespace

What it changes:
the version subcommand checks the version without running the C shortcut or
the Go setup,
so it leaves `pause.pid` alone.

Verified:
[`06-inside-userns-version-subcommand-keeps-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/06-inside-userns-version-subcommand-keeps-pause-pid.txt)
shows exit `0` and `pause.pid` kept;
the root flag in
[`07-inside-userns-root-flag-version-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/07-inside-userns-root-flag-version-removes-pause-pid.txt)
removed it.

What it gives up:
it answers only the version query.
It does not make any command that joins or creates a pause process safe inside
the nested user namespace.

## What does not work

- Treating `podman --version` as a harmless probe inside the nested user
  namespace.
  It exits `0` while deleting the live pause process's `pause.pid`
  (real invocation,
  [`07-inside-userns-root-flag-version-removes-pause-pid.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/07-inside-userns-root-flag-version-removes-pause-pid.txt)).
- Giving the nested user namespace a fresh private runtime folder while still
  expecting rootless Podman to create a pause process there.
  This avoids deleting an outside note,
  but the call still exits `125` because
  `newuidmap` cannot write the uid map
  (real invocation,
  [`15-private-runtime-inside-userns-still-cannot-create-pause.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/15-private-runtime-inside-userns-still-cannot-create-pause.txt)).
- Retrying the same failing command inside the same user namespace.
  The source unlinks `pause.pid` before returning from the shortcut,
  so the next
  call starts from the same missing-file state
  (source at
  [`pkg/rootless/rootless_linux.c:683-693`][rootless_c_is_pause]).
- Writing `pause.pid` back from inside the nested user namespace and retrying.
  The next call reads it and takes the same `EACCES` path to `unlink`
  (source at
  [`pkg/rootless/rootless_linux.c:892-895`][rootless_c_shortcut]).
- Using the error's suggested `podman system migrate` from the nested user
  namespace instead of calling Podman from outside.
  The message itself still comes from the failed setup,
  and the existing page
  [`rootless-podman-invalid-internal-status-when-pause-process-status-is-read.md`](rootless-podman-invalid-internal-status-when-pause-process-status-is-read.md)
  records that migrate stops every running container of the account.
  Not tried here;
  the project's rules place `podman system migrate` outside a
  run's actions.

## Upstream filing decision

Nothing is filed,
commented on,
or opened upstream by this record.
The kept draft is marked "do not file as-is".

`.out-of-scope/` was read on 2026-12-27.
No file in it names Podman,
rootless mode or the pause process;
`cargo-workspace.md` mentions Podman only for package builds.

### Duplicate search and work in progress

On 2026-12-27,
`gh search issues` and `gh search prs` in
`podman-container-tools/podman` used the terms
`"pause.pid" "not a pause process"`,
`pause process user namespace`,
`is_pause_process environ`,
`check_stale_pause_pid`,
`pause.pid rootless permission`,
`invalid internal status pause`,
and `pause.pid unlink user namespace`.
The full output is in
[`upstream-duplicate-search-2026-12-27.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/upstream-duplicate-search-2026-12-27.txt).

The exact duplicate is
[issue 29986](https://github.com/podman-container-tools/podman/issues/29986),
closed as not planned on 2026-10-19 with the state reason `not_planned`.
Its thread was read in full in
[`upstream-issue-29986-thread.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/upstream-issue-29986-thread.txt).
A maintainer wrote that sharing one runroot across different environments or
user namespaces is unsupported and that `EACCES` is an expected error path that
removes the file;
another wrote that running from different user namespaces
cannot be supported.
The reporter who opened it closed it as not a Podman bug after changing to
private runroots.

Work in progress on 2026-12-27:
commits touching `pkg/rootless/rootless_linux.c` on the default branch ended at
`5760e9ae7b38` (2026-11-07,
connection handling),
with the stale-check commit
`a2db18f35c53` (2026-03-19) earlier;
commits touching `pkg/rootless/rootless_linux.go` ended at `25dd7a2d4425`
(2026-12-10,
mountinfo);
`gh search prs` for `rootless_linux.c`,
`pause process`,
`pause.pid` and
`is_pause_process` found no open fix for this path.
The output is in
[`upstream-work-in-progress-2026-12-27.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/upstream-work-in-progress-2026-12-27.txt).
The release list read on that date is in
[`upstream-releases-2026-12-27.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/upstream-releases-2026-12-27.txt).

### The six constraints

1.  Is it really upstream's fault:
    yes for the code behavior.
    The unlink is in Podman's own C and Go pause checks,
    not in our wrapper.
    Upstream's support position on sharing a runtime folder across user
    namespaces is a separate matter under constraint 3.
2.  Can upstream fix it:
    yes.
    The disposable clone's minimal patch changes the pause check to a
    tri-state result in the C and Go paths and keeps `pause.pid` when reading
    the environment is not permitted,
    while still removing a dead PID's file.
    The patch is beside this page and
    `gofmt -l pkg/rootless` was empty.
3.  Are they supporting this use case:
    no.
    Upstream maintainers stated in issue 29986 that sharing one runroot across
    user namespaces is unsupported and cannot be supported because each object
    has a different owner,
    and the issue was closed as not planned.
4.  Would the repo welcome our contribution:
    no for an agent-authored filing.
    `.github/PULL_REQUEST_TEMPLATE.md:9` requires the PR description,
    commit
    message and GitHub comments to be human-written per the LLM Policy,
    and
    `LLM_POLICY.md` points to the organization policy.
    No trust or blocklist system was found in `.github`,
    `CONTRIBUTING.md` or
    `README.md` on 2026-12-27 at the tested commit.
5.  Will they likely fix it:
    no position to expect a fix.
    The exact duplicate was closed as not a Podman bug after maintainers said
    the configuration is unsupported.
6.  Have we prototyped a minimal fix compatible with their architecture:
    yes.
    The patch applies to the three rootless files,
    keeps their existing
    `pause.pid` ownership and stale-PID semantics,
    and was verified before and
    after on both the C and Go paths,
    with a stale-PID control that still
    removes the file.

### Risk to the poster

Filing a comment on a closed-not-planned issue carries risk to the poster's
account:
the repository's policy asks for human-written GitHub comments,
a maintainer already said not to use AI tools to interact there,
and other projects can see public comments.
The kept draft in this document is an additive record only and is not a recommendation to file.
Filing is the poster's decision.

### Readiness check for the kept draft

Not run items say so:

1.  Latest release and other maintained lines:
    Podman 6.2.1 was tested from the installed binary and source tag.
    The maintained 5.8 line was not tested.
    The release list on 2026-12-27 named `v6.2.1` as latest and `v5.8.11` as
    the latest 5.8 release.
2.  Prior art:
    issue 29986 and issue 29650 were read in full;
    issue 29986 is the duplicate and states the same C and Go paths.
3.  Fit the target's intake:
    blank issues are enabled in `.github/ISSUE_TEMPLATE/config.yml`;
    `bug_report.yaml` was read;
    the PR template requires human-written comments per the LLM Policy,
    so an
    agent-authored comment fails that policy.
4.  Automation:
    `.github/workflows/` holds `stale.yml`,
    `needs-info-labeler.yaml`,
    `issue_pr_lock.yml` and `labeler.yml`;
    no trust-list workflow was found.
5.  Duplicate,
    work-in-progress and trust-system searches were run on
    2026-12-27 and recorded in the evidence folder.
6.  The reproduction run in
    [`00-reproduction-and-control.txt`](rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace-evidence/00-reproduction-and-control.txt)
    used the harness sequence with a fixed private base folder in place of the
    `mktemp` line;
    the `mktemp` form itself was not rerun.
7.  A minimal reproduction repository with a CI workflow was not created,
    because this run posts nothing and creates no repository.
8.  Verdict:
    not ready and not fileable.
    The blockers are the unsupported-use position in constraint 3,
    the
    human-written filing rule in constraint 4,
    the closed duplicate,
    and the
    missing public reproduction repository.
    No recommendation to file is made.

Draft additive comment,
do not file as-is:

~~~text
Status on 6.2.1 (3471162efb28760529d852706c493c29245def6d), adding only a
reproduction and patch check beyond the closed report.

Reproduced without bubblewrap using a private HOME and XDG_RUNTIME_DIR and
`unshare --user --map-user=1000 --map-group=1000`:

- `podman unshare true` inside the nested user namespace hits the C shortcut
  and the first failure arm at
  https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L892-L895
  with `open("/proc/<pid>/ns/user") = -1 EACCES`.
  `is_pause_process()` returns 0 on the `environ` EACCES, so
  `check_stale_pause_pid()` unlinks `pause.pid`; the later newuidmap failure
  then exits 125.
- `podman search` skips the shortcut and takes the Go twin at
  https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.go#L429-L440
  and https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.go#L462-L472,
  removes `pause.pid`, and exits 125.
- `podman --version` from the same namespace exits 0 but still removes
  `pause.pid`, because `--version` starts with `-` and is skipped by
  `can_use_shortcut()` at
  https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L619.
  `podman version` exits 0 and keeps `pause.pid`.
- The old pause process stays alive, and the next outside call creates a new
  one while the old one remains.

A minimal patch making the pause check return unknown on non-ENOENT read errors
in the C and Go paths, and keeping `pause.pid` in `TryJoinPauseProcess` on that
unknown result, kept `pause.pid` and returned the join error on both paths,
while still removing `pause.pid` when the named PID is gone (`ENOENT`).
`gofmt -l pkg/rootless` printed nothing.

I understand the maintainers stated that sharing a runtime folder across user
namespaces is unsupported, so this is an additive record for that code path,
not a request to change the support position.
~~~

## Status

Unapproved and non-final;
the owner declares completion.

[utils_supported]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/util/utils_supported.go#L30-L38
[rootless_c_can_use_shortcut]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L605-L643
[rootless_c_shortcut]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L870-L910
[rootless_c_open_namespace]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L695-L709
[rootless_c_is_pause]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.c#L645-L693
[system_linux]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/domain/infra/abi/system_linux.go#L69-L107
[podman_root_go_setup]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/cmd/podman/root.go#L427-L442
[rootless_go_is_pause]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.go#L427-L440
[rootless_go_join]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless_linux.go#L446-L476
[rootless_go_try_join]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/rootless/rootless.go#L34-L76
[podman_version_go]: https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/cmd/podman/system/version.go#L19-L28
