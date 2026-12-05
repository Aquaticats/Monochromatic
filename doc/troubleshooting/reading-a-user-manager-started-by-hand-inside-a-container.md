# systemd 262 in a container: a user manager started by hand records its units without `_SYSTEMD_USER_UNIT`, and asking it about a unit it has not read changes what a measurement sees

Two things about **reading** such a manager,
met in one container and worth one page:
the journal of its units is found by other selectors than the ones a session's manager answers to,
and its answers about unit files are not read-only.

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
as the container fixture in `package/git-policy/cli/bin/service-manager-machine.ts` starts one,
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
what was measured is the log line above,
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

## Upstream filing decision

Nothing is filed,
and this is a walk of the six constraints for the record:

1. **Is it really upstream's fault?**
   No. `systemd.journal-fields(7)` calls `_SYSTEMD_USER_UNIT` "the unit name in the systemd user manager (if any)"
   (host pages,
   `/usr/share/man/man7/systemd.journal-fields.7.gz`),
   so a record may carry none.
   That a manager started by hand has no such unit of its own is a **reading** of the record quoted above,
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
