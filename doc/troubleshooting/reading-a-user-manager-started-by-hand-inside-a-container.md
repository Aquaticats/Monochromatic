# systemd 262 in a container: a user manager started by hand records its units without `_SYSTEMD_USER_UNIT`, and asking it about a unit it has not read changes what a measurement sees

Note 2026-12-16T23:25:58-05:00:
`package/mpm-shadow/cli/README.md` is now `package/chromapm/cli/README.md`,
moved 2026-12-14 in `a0f1e99ce6`.

Two things about **reading** such a manager,
met in one container and worth one page:
the journal of its units is found by other selectors than the ones a session's manager answers to,
and its answers about unit files are not read-only.

The unit name in this page's example is the pair an earlier release wrote,
`mpm-shadow-prune.service`.
Since 2026-12-07T05:51:43-05:00 the pair is named for its store,
`mpm-shadow-prune-repo.service` for a checkout's and `mpm-shadow-prune-global.service` for the machine-wide one
(`package/mpm-shadow/cli/README.md`,
"Commands"),
and the example's own text is left as it was written.

## Symptom

A unit is started by a user manager inside a container and its output runs:

```sh
journalctl --user-unit=mpm-shadow-prune.service --since=@<mark> --no-pager
-- No entries --
```

while the same window holds the unit's line under another selector:

```sh
journalctl -t mpm-shadow-prune --since=@<mark> --no-pager --output=short-precise
Dec 05 04:27:38.587020 mpm-shadow-prune[436]: stand-in mpm-shadow: removed the marker, ...
```

And `journalctl --user` in that container answers for the container's **system** manager:

```sh
journalctl --user --lines=5 --no-pager
Dec 05 04:20:18 systemd[1]: dbus-broker.service: Failed with result 'exit-code'.
Dec 05 04:20:18 systemd[1]: dbus-broker.service: Start request repeated too quickly.
```

The second symptom is a measurement that changes itself:
a manager that had never read a unit file answered `LoadState=loaded` for it,
and a later `start` carried no warning,
because the query that asked came first:

```sh
systemctl --user show mpm-shadow-prune.path --property=LoadState
LoadState=loaded            # the unit had been written a second earlier and no reload had run
```

and the manager's own record,
over that window,
holds:

```text
Got message ... member=ListUnitFilesByPatterns ...
Found unit mpm-shadow-prune.path at /root/.config/systemd/user/mpm-shadow-prune.path (regular file)
```

## Root cause

**The journal field.**
journald records a unit's output together with the fields the manager's stream carries.
For a user manager started by `user@.service`,
that is `_SYSTEMD_USER_UNIT=`;
for a manager started by hand,
as `machine_setup_script` in
`package/git-policy/cli.container-tests/src/service_manager_proof_machine.rs` starts one,
the record holds the unit under the system fields instead.
Read with `journalctl --output=verbose -t mpm-shadow-prune` in that container:

```text
_TRANSPORT=stdout
SYSLOG_IDENTIFIER=mpm-shadow-prune
_COMM=mpm-shadow-prun
_SYSTEMD_CGROUP=/app.slice/mpm-shadow-prune.service
_SYSTEMD_UNIT=mpm-shadow-prune.service
_SYSTEMD_SLICE=app.slice
_RUNTIME_SCOPE=system
MESSAGE=stand-in mpm-shadow: removed the marker, ...
```

`_SYSTEMD_USER_UNIT` is not among them,
and `journalctl --field _SYSTEMD_USER_UNIT` in that container prints nothing.
`--user-unit=` selects on exactly that field:
`journalctl(1)` says it adds "a match for messages from the unit (`_SYSTEMD_USER_UNIT=` and `_UID=`)" (host pages,
`/usr/share/man/man1/journalctl.1.gz`),
so a record with no such field answers nothing.
That `--user` answers the wrong manager's lines is a **reading**,
not a measurement:
`journalctl(1)` says `--user` shows "messages from service of current user",
and the current user in that container is 0,
which is also the user its system manager runs as;
what was measured is the log line in section `Root cause`,
and nothing tells the two apart in it.

**The answers that write.**
In `systemd 262`,
a client's question about a unit can make the manager read the unit directory,
and its record says so:

- `systemctl --user show` on a unit the manager does not hold issues a load request,
  after which the manager answers `LoadState=loaded`;
- `systemctl --user list-unit-files` is served by `ListUnitFilesByPatterns`,
  and the manager logs `Found unit ... (regular file)` for every match,
  i.e. it looked at the directory to answer;
- `systemctl --user start` of a unit whose directory changed since the manager's last reload logs
  `Modification times have changed, need to update cache.` and rebuilds the name map before loading it.

## Verification

Version under test:
`systemd 262 (262.2-1-arch)`,
in a container of `localhost/git-policy-native-test-base:b46f4fc3ea37-f3e4511027e0`,
with one user manager started by hand:

```sh
export XDG_RUNTIME_DIR=/run/user/0
export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus
/usr/lib/systemd/systemd --user --log-target=console --log-level=debug >/run/user/0/manager.log 2>&1 &
```

Working selectors,
all measured in that container on units it had run:

```sh
journalctl -t mpm-shadow-prune --since=@<mark> --no-pager --output=short-precise   # the unit's own lines
journalctl --since=@<mark> --until=@<end> --no-pager --output=short-precise        # a bounded window
```

Failing selectors:

```sh
journalctl --user-unit=mpm-shadow-prune.service        # -- No entries --
journalctl --user --lines=5                            # the system manager's lines
journalctl --field _SYSTEMD_USER_UNIT                  # no value at all
```

The observation that changed the measurement,
in the record of the query itself:

```text
Got message ... member=ListUnitFilesByPatterns ...
Found unit mpm-shadow-prune.path at /root/.config/systemd/user/mpm-shadow-prune.path (regular file)
```

and the run that this invalidated:
an arm that was meant to ask `enable --no-reload` then `start` against a manager
that had never read the unit first ran `systemctl --user show`,
which loaded the unit,
so the arm proved nothing and
was thrown away (its log is `step-5-arm-without-a-reload.log` in the round's scratch folder).
The arm was run again against a manager that had never been asked,
and it answered differently.

## Verified workarounds

- **Select a hand-started manager's unit lines by `SYSLOG_IDENTIFIER`** (`-t <unit name prefix>`) or by a bounded
  `--since`/`--until` window.
  Tradeoff:
  `-t` matches the identifier,
  which is the unit name without the suffix,
  so two units whose names share a prefix come back together;
  a window needs both ends,
  or it reads into the next step.
- **Keep the manager's own record.**
  Starting it with `--log-target=console --log-level=debug` and redirecting its
  output to a file gives the reload and cache lines,
  which the unit's journal never holds.
  Tradeoff:
  the debug record is large,
  so each reading needs a line watermark taken before the step.
- **Ask about units after measuring,
  and only with a query that loads nothing.**
  `systemctl --user list-units` answers for the manager's loaded units,
  which is `ListUnits` and loads nothing by definition;
  this round did not measure that it adds no line to the manager's record,
  so the claim rests on what the call is,
  not on a run.
  Tradeoff:
  `list-units` says what is loaded and nothing about what is on disk,
  which is the right question here and the wrong one for "what would the manager load".

## `systemd-analyze --user verify` cannot read a unit file in a container of this image

Measured 2026-12-05 in a container of the native test base image,
as its root,
with the account's user manager running on a private session bus:

```text
$ systemd-analyze --user verify /work/units/mpm-shadow-prune.path
Failed to open "/work/units", ignoring: Permission denied
Unit mpm-shadow-prune.path not found.
$ printf '[Service]\nType=oneshot\nExecStart=/bin/true\n' > /work/a-trivial.service
$ systemd-analyze --user verify /work/a-trivial.service
Failed to open "/work", ignoring: Permission denied
Failed to open "/work/home/.config/systemd/user", ignoring: Permission denied
Unit a-trivial.service not found.
```

The files are root's own,
mode 0644 in a 0755 folder,
and `cat` reads them,
so the refusal is the tool's and not the file system's;
the trivial unit is the control that says so.
Two other shapes fail differently:
with no `XDG_RUNTIME_DIR` it says `Failed to initialize manager: No such device or address`,
and the system-manager form (`systemd-analyze verify <file>`) fails on a directory it cannot open as well.

What works instead,
when the manager itself runs:
`systemctl --user enable` reads and parses the files,
`systemctl --user start` starts them,
and `systemctl --user show <unit> --property=ExecStart --property=WorkingDirectory --property=PathExists`
prints the argv and the paths **the manager parsed**,
which is the evidence a unit written by a tool is really about.
The manager went further in the same run:
the pass ran with the path the file named,
space,
doubled percent sign
and all.

## Ending such a container: `podman stop` on it, never a `timeout` around `podman run`

Measured 2026-12-05 by a round that had started one and could not end it.

What went wrong.
One command of that round was a probe with a twenty-second bound:

```sh
timeout 20 podman run --rm --user=0 --systemd=always <the test base image> \
  /usr/lib/systemd/systemd --system --log-target=console --log-level=info 2>&1 | tail -25
```

It printed nothing and had not ended **thirteen minutes** later.
A container of that round was the only one running on the workstation,
and the coordinating session ended it with `podman stop --time 10 <its id>`;
the call then returned whatever its `tail` held,
which was nothing.

Why.
`timeout` sends `SIGTERM` when its time is up and then waits for its child,
and `podman run` hands that signal to the container's first process.
When that process is a system manager,
`SIGTERM` does not stop it,
and this workstation's own manual says what it does instead
(`man 1 systemd`,
section "Signals",
quoted word for word):

```text
SIGTERM
     Upon receiving this signal the systemd system manager serializes its state, reexecutes itself and
     deserializes the saved state again. This is mostly equivalent to systemctl daemon-reexec.
```

```text
SIGRTMIN+3
     Halts the machine, starts the halt.target unit. This is mostly equivalent to systemctl start
     halt.target --job-mode=replace-irreversibly.
```

So the `podman run` client waited for a container whose first process had re-executed itself,
and nothing the bound could send ended it.
A `timeout --kill-after` is no better on its own:
it kills the `podman run` **client**,
and whether the container goes with it is a question this round did not measure,
because the answer to the standing container was `podman stop`.

What the working end looks like,
on a container started detached under a name of its own
(`--cpus`,
`--memory`,
`--pids-limit`,
`--blkio-weight 10`,
`--systemd=always`,
`--network=none`):

```text
# ending the container: `podman stop --time 10` on a container whose first process is a system manager
2026-12-05T00:55:52-05:00
time="2026-12-05T00:56:02-05:00" level=warning msg="StopSignal (37) failed to stop container <the container> in 10 seconds, resorting to SIGKILL"
<the container>
the stop answered in 10 s
2026-12-05T00:56:02-05:00

## podman ps --all, after the stop
<the container> Exited (137) Less than a second ago
```

Two lines there are worth reading twice.
`StopSignal (37)` is `SIGRTMIN+3`,
the signal podman sends a container it believes runs systemd,
and it did not stop this one inside ten seconds:
the manager acted on it and the container still stood.
`resorting to SIGKILL` is what ended it,
which is why the state is `Exited (137)`.
The container is then removed with `podman rm <name>`,
and `podman ps --all` lists none of the round's own.

How to end one,
then:

```sh
podman run --detach --name <the round's own name> --user=0 --cpus=<n> --memory=<n> \
  --pids-limit=<n> --blkio-weight 10 --systemd=always --network=none \
  <image> /usr/lib/systemd/systemd --system
podman exec <name> sh -c 'systemctl is-system-running'          # running, once it is up
# ... the work ...
podman stop --time 10 <name>                                     # answers in about 10 s, then SIGKILL
podman rm <name>
podman ps --all --format '{{.Names}}' | grep <the round's name>   # and it names nothing
```

A bound around the work goes on the `podman exec` steps,
whose first process is not a manager:
`timeout 60 podman exec <name> <command>` ends such a command.
The container's own life is bounded by the round's `systemd-run --user --scope` `RuntimeMaxSec`,
which must outlast every step
(`a-detached-container-ends-when-the-scope-that-started-it-hits-runtimemaxsec.md`).

## What does not work

- **`--user-unit=` for such a manager.**
  The field it selects on is not set,
  whatever the unit did.
- **`journalctl --user` in a container whose user manager runs as uid 0.**
  It answers the system manager's lines as well,
  because the selector is the user and both are uid 0 in that container.
- **Asking a manager what it knows before measuring what it does.**
  Every question about a named unit is a load request,
  and a list of unit files reads the directory.
- **A `timeout` around `podman run` as the way to end a container whose first process is a system manager.**
  The bound sends `SIGTERM`,
  the manager re-executes itself,
  and the client waits for ever:
  measured at thirteen minutes.
  The container's own stop signal is no better:
  `podman stop` reported `StopSignal (37) failed to stop container ... in 10 seconds` and killed it instead.

## Upstream filing decision

Nothing is filed,
and this is a walk of the six constraints for the record:

1. **Is it really upstream's fault?**
   No. `systemd.journal-fields(7)` calls `_SYSTEMD_USER_UNIT` "the unit name in the systemd user manager (if any)"
   (host pages,
   `/usr/share/man/man7/systemd.journal-fields.7.gz`),
   so a record may carry none.
   That a manager started by hand has no such unit of its own is a **reading** of the record quoted in section `Upstream filing decision`,
   not a separate measurement;
   `--user-unit=` selecting on that field is the field working as defined.
2. **Can upstream fix it?**
   Not without inventing an identity for a manager that has no unit of its own.
3. **Are they supporting this use case?**
   No:
   a user manager is meant to be started by `user@.service`,
   and the hand-started manager is this repository's fixture for a container with no session.
4. **Would the repo welcome our contribution?**
   Not reached:
   no contribution is proposed.
5. **Will they likely fix it?**
   Not reached,
   for the same reason.
6. **Have we prototyped a minimal fix?**
   Not reached.
   No tracker search was run,
   because no filing is proposed.

What changes is where this repository reads such a manager:
by `-t` and by the manager's own record.
