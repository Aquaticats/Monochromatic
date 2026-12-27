# Evidence for the pause.pid deletion page

Unapproved and non-final;
written by the agent session that wrote the page on 2026-12-27.

All captures use installed Podman 6.2.1
(`/usr/bin/podman`,
Git commit `3471162efb28760529d852706c493c29245def6d`),
a private `HOME` and `XDG_RUNTIME_DIR`,
and only pause processes created for these runs.
No capture reads or writes the account runtime folder.

- `00-reproduction-and-control.txt`:
  full four-step run.
  Outside the user namespace the first call creates a catatonit pause process and
  the second keeps the same PID.
  A nested user namespace with uid map `1000 1000 1` deletes `pause.pid`,
  exits `125` with the newuidmap error,
  and leaves the old pause process alive.
  The next outside call exits `0` and creates a new pause process while the old
  one is still alive.
  The script ends only those two PIDs after the capture.
- `01-outside-create-pause-process.txt` to `03-inside-userns-c-shortcut-removes-pause-pid.txt`:
  the same shape from separate commands,
  showing the first pause PID
  (`1999214`),
  the second outside control,
  and the C-shortcut deletion.
- `04-inside-userns-strace-open-eacces.txt`:
  `strace -f -e trace=openat,setns,unlink,read` around
  `/usr/bin/podman unshare true` inside the working user namespace.
  The open of `/proc/<pid>/ns/user` fails `EACCES`,
  the open of
  `/proc/<pid>/environ` fails `EACCES`,
  and `pause.pid` is unlinked.
- `05-inside-userns-go-path-removes-pause-pid.txt`:
  `podman search` from the same working user namespace.
  This command skips the C shortcut and reaches the Go setup.
  Its warning is a logrus line,
  and it also deletes `pause.pid` and exits `125`.
- `06-inside-userns-version-subcommand-keeps-pause-pid.txt`:
  `podman version` from the same user namespace exits `0` and keeps
  `pause.pid` at `1999214`.
- `07-inside-userns-root-flag-version-removes-pause-pid.txt`:
  `podman --version` from the same user namespace exits `0` but removes
  `pause.pid`.
- `08-outside-call-after-removal-creates-new-pause-process.txt`:
  an outside call after `07` exits `0` and writes a new `pause.pid`.
- `15-private-runtime-inside-userns-still-cannot-create-pause.txt`:
  a fresh private runtime inside the working user namespace has no `pause.pid`,
  so nothing outside is deleted,
  but `podman unshare true` still exits `125`
  because `newuidmap` cannot write the uid map.
- `09-prototype-before-c-path-removes-pause-pid.txt` and
  `10-prototype-before-go-path-removes-pause-pid.txt`:
  the unmodified v6.2.1 tree with the probe.
  `09` invokes `./podman-pause-probe` so the C shortcut runs and unlinks
  `pause.pid`.
  `10` invokes `./pause-check` so argv[0] does not contain `podman`,
  the C
  shortcut does not run,
  and the Go setup removes `pause.pid`.
- `11-prototype-after-c-path-keeps-pause-pid.txt` and
  `12-prototype-after-go-path-keeps-pause-pid.txt`:
  the patched tree with the same probe.
  Both paths leave `pause.pid` in place and return the join error.
  The probe exits `0`.
- `13-prototype-after-c-path-removes-dead-pid.txt` and
  `14-prototype-after-go-path-removes-dead-pid.txt`:
  the patched tree with `pause.pid` naming a PID that does not exist.
  Both paths still remove the stale file.
  The probe exits `1` here because its check expects a kept file;
  the expected stale removal is the point of these two captures.
- `prototype-source.txt`:
  the fresh clone origin,
  HEAD `3471162efb28760529d852706c493c29245def6d`,
  tag `v6.2.1`,
  `gofmt -l pkg/rootless` output (empty),
  and build settings.
  The same patch is beside the page as
  `rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace.patch`.
- `upstream-duplicate-search-2026-12-27.txt`:
  issue and pull-request search queries and hits.
- `upstream-work-in-progress-2026-12-27.txt`:
  recent commits touching the three files and open pull-request searches.
- `upstream-issue-29986-thread.txt`:
  the duplicate issue and its comments.
- `upstream-releases-2026-12-27.txt`:
  the release list read on that date.
