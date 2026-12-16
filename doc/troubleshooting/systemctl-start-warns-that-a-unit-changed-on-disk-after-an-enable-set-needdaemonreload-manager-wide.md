# systemd 262.2: `systemctl start` after `enable --no-reload` warns that a unit changed on disk, and `NeedDaemonReload` reads `yes` for every loaded unit

Unapproved and non-final.
Written 2026-11-29 by a round that measured it in a container.
The owner declares completion.

The record answers one question a session hit four times on 2026-11-29:
systemd says a unit's files changed on disk,
the session never reloads the manager,
and the property keeps saying `yes`.
It also answers the question the message invites,
which is whether the unit that starts is the file on disk or the copy the manager loaded:
both happen,
and which one depends on whether the manager still holds a unit of that name.

## Symptom

`systemctl --user start` or `restart` prints one line and exits 0:
the job runs,
and the manager's own copy of the unit files stays what it was.

```text
Warning: The unit file, source configuration file or drop-ins of hardware-error-watch.service changed on disk. Run 'systemctl --user daemon-reload' to reload units.
```

That line is `warn_unit_file_changed()` in `systemctl`,
and the property behind it is `NeedDaemonReload`:

```text
$ systemctl --user --no-ask-password show hardware-error-watch.service --property=NeedDaemonReload,LoadState
LoadState=loaded
NeedDaemonReload=yes
```

Two properties of the symptom separate it from a genuine change to one unit.

- The line and the property appear for a unit whose own files nobody touched,
  and at the same moment for every other loaded unit on the manager
  (the section "The property is one flag for the whole manager",
  below).
- For a unit the manager already holds,
  `start` and `restart` run the definition the manager loaded,
  not the file now on disk,
  so a real change is real and the run is the old one
  (the section "What `start` and `restart` run",
  below).

Where it was seen on this machine,
from the repository's own records (this round did not open a session file):

- `doc/runbook/hardware-error-watch-on-this-machine.md`,
  in "The repository's watcher,
  installed 2026-11-29T13:04:06-05:00":
  the install copied the unit and its drop-in,
  stopped the first watcher,
  ran `systemctl --user enable --no-reload hardware-error-watch.service`
  and then `systemctl --user start hardware-error-watch.service`,
  and `systemctl` printed the line in section `Symptom`.
- The same runbook,
  in "The watcher restarted on its merged fixes,
  2026-11-29T17:22:59-05:00":
  `systemctl --user restart hardware-error-watch.service` printed the line
  for a unit file `cmp` had just found equal to the repository's copy.
- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  in "The repair unit is installed,
  2026-11-29T18:56:08-05:00":
  after `systemctl enable --no-reload ivpn-ipv6-rule-repair.timer` and `systemctl start` of the timer,
  `systemctl start` printed the line
  and "the timer's `NeedDaemonReload` reads `yes`".
- The audit of 2026-11-29 that listed this finding,
  entry 12 of its ledger,
  records one more instance in a round report of the daily update,
  in the daily update's own status text.
  This round did not re-read that report.

What the property reads on this machine now,
read 2026-11-29T23:19:47-05:00 with `systemctl --user --no-ask-password show`:

```text
hardware-error-watch.service    LoadState=loaded     NeedDaemonReload=no
ivpn-ipv6-rule-repair.timer     LoadState=not-found  NeedDaemonReload=no
ivpn-ipv6-rule-repair.service   LoadState=not-found  NeedDaemonReload=no
toolchain-daily-update.service  LoadState=loaded     NeedDaemonReload=no
```

So the marks the records report are not standing at that reading:
a manager reload cleared them between 2026-11-29T18:56 and 23:19,
or the units were reloaded one by one.
Which of the two happened is not established by anything this round read.
The paths that reading printed name the account's home,
which this record writes as `~`.

## Root cause

### The line is printed from one property, after the job is queued

`systemctl start`,
`restart` and the other job verbs queue the job first,
then ask the manager whether the unit needs a reload,
then warn
([src/systemctl/systemctl-start-unit.c:149-150](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/systemctl/systemctl-start-unit.c#L149-L150)
at tag `v262.2`):

```c
/* src/systemctl/systemctl-start-unit.c:149-150 at 63511d7283d7d0e2a2fc28075481afaf1a7be8f5 */
        if (need_daemon_reload(bus, name) > 0)
                warn_unit_file_changed(name);
```

`need_daemon_reload()` reads the unit's `NeedDaemonReload` property through `GetUnit`,
which does not load a unit the manager does not hold,
and every error is ignored because the answer is only a warning
([src/systemctl/systemctl-util.c:417-428](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/systemctl/systemctl-util.c#L417-L428)):

```c
/* src/systemctl/systemctl-util.c:417-428 at 63511d7283d7d0e2a2fc28075481afaf1a7be8f5 */
int need_daemon_reload(sd_bus *bus, const char *unit) {
        ...
        /* We don't use unit_dbus_path_from_name() directly since we
         * don't want to load the unit if it isn't loaded. */

        r = bus_call_method(bus, bus_systemd_mgr, "GetUnit", NULL, &reply, "s", unit);
```

The words are fixed in one place,
and they name the unit,
which is why a manager-wide cause is reported as a fact about that one unit
([src/systemctl/systemctl-util.c:450-459](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/systemctl/systemctl-util.c#L450-L459)):

```c
/* src/systemctl/systemctl-util.c:450-459 at 63511d7283d7d0e2a2fc28075481afaf1a7be8f5 */
void warn_unit_file_changed(const char *unit) {
        assert(unit);

        if (arg_no_warn)
                return;

        log_warning("Warning: The unit file, source configuration file or drop-ins of %s changed on disk. Run 'systemctl%s daemon-reload' to reload units.",
                    unit,
                    arg_runtime_scope == RUNTIME_SCOPE_SYSTEM ? "" : " --user");
}
```

`systemctl status` prints the same line from the same property,
so it is not a way to avoid it
([src/systemctl/systemctl-show.c:958-959](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/systemctl/systemctl-show.c#L958-L959)):

```c
/* src/systemctl/systemctl-show.c:958-959 at 63511d7283d7d0e2a2fc28075481afaf1a7be8f5 */
        if (i->need_daemon_reload)
                warn_unit_file_changed(i->id);
```

### The property is one flag for the whole manager

The manager answers `NeedDaemonReload` with `unit_need_daemon_reload()`,
and its first test is not about the unit at all
([src/core/unit.c:3884-3894](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/unit.c#L3884-L3894)):

```c
/* src/core/unit.c:3884-3894 at 63511d7283d7d0e2a2fc28075481afaf1a7be8f5 */
bool unit_need_daemon_reload(Unit *u) {
        assert(u);
        assert(u->manager);

        if (u->manager->unit_file_state_outdated)
                return true;

        /* For unit files, we allow masking… */
        if (fragment_mtime_newer(u->fragment_path, u->fragment_mtime,
                                 u->load_state == UNIT_MASKED))
                return true;
```

`unit_file_state_outdated` is the manager's own field,
and its comment says it is deliberate
([src/core/manager.h:303-307](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/manager.h#L303-L307)):

```c
/* src/core/manager.h:303-307 at 63511d7283d7d0e2a2fc28075481afaf1a7be8f5 */
        /* We don't have support for atomically enabling/disabling units, and unit_file_state might become
         * outdated if such operations failed half-way. Therefore, we set this flag if changes to unit files
         * are made, and reset it after daemon-reload. If set, we report that daemon-reload is needed through
         * unit's NeedDaemonReload property. */
        bool unit_file_state_outdated;
```

One function sets it,
and only when the install operation actually changed something on disk:
`symlink` and `unlink` changes count,
and a no-op does not
([src/core/dbus-manager.c:2428-2438](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/dbus-manager.c#L2428-L2438),
[src/shared/install.h:60-65](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/shared/install.h#L60-L65)):

```c
/* src/core/dbus-manager.c:2428-2438 at 63511d7283d7d0e2a2fc28075481afaf1a7be8f5 */
static void manager_unit_files_changed(Manager *m, const InstallChange *changes, size_t n_changes) {
        int r;

        assert(m);
        assert(changes || n_changes == 0);

        if (!install_changes_have_modification(changes, n_changes))
                return;

        /* See comments for this variable in manager.h */
        m->unit_file_state_outdated = true;
```

Every install verb that goes through the manager calls it,
`enable` first
([src/core/dbus-manager.c:2580-2583](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/dbus-manager.c#L2580-L2583)):

```c
/* src/core/dbus-manager.c:2580-2583 at 63511d7283d7d0e2a2fc28075481afaf1a7be8f5 */
        r = call(m->runtime_scope, flags, NULL, l, &changes, &n_changes);
        manager_unit_files_changed(m, changes, n_changes);
        if (r < 0)
                return install_error(reterr_error, r, changes, n_changes);
```

`daemon-reload` is what clears it,
inside `manager_reload()`
([src/core/manager.c:4009-4011](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/manager.c#L4009-L4011)):

```c
/* src/core/manager.c:4009-4011 at 63511d7283d7d0e2a2fc28075481afaf1a7be8f5 */
        /* We flushed out generated files, for which we don't watch mtime, so we should flush the old map. */
        manager_free_unit_name_maps(m);
        m->unit_file_state_outdated = false;
```

So `systemctl enable --no-reload` of a new unit,
with no failure anywhere,
leaves the manager reporting `NeedDaemonReload=yes` for every unit it holds
until the next reload.
The session's standing rule never to reload the manager,
written in `package/hardware-error/watch/README.md:373` as
"a session on this machine never reloads or re-executes the service manager",
is why the mark stays for the life of the manager.

### The per-unit half of the message is real

The rest of `unit_need_daemon_reload()` is about the unit:
a fragment or source file newer than the moment it was loaded,
a drop-in list that differs from what the manager holds,
or a drop-in newer than the one it read
([src/core/unit.c:3891-3912](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/unit.c#L3891-L3912)):

```c
/* src/core/unit.c:3891-3912 at 63511d7283d7d0e2a2fc28075481afaf1a7be8f5 */
        /* For unit files, we allow masking… */
        if (fragment_mtime_newer(u->fragment_path, u->fragment_mtime,
                                 u->load_state == UNIT_MASKED))
                return true;
        ...
        if (u->load_state == UNIT_LOADED) {
                _cleanup_strv_free_ char **dropins = NULL;

                (void) unit_find_dropin_paths(u, /* use_unit_path_cache= */ false, &dropins);

                if (!strv_equal(u->dropin_paths, dropins))
                        return true;
```

That half is the claim the sentence makes,
and when it is the half that is true the sentence is accurate.
The reader cannot tell the two apart from the sentence,
which is the quirk this record is about.

## What `start` and `restart` run

The manager keeps the definition it loaded,
and no job verb re-reads the file for a unit it holds:
`unit_load()` returns at once for a unit whose load state is not `UNIT_STUB`.
So the two cases are:

- The manager holds no unit of that name.
  The job loads the file and the drop-ins from disk,
  and that is the definition that runs.
- The manager holds a unit of that name,
  running or stopped but still referenced.
  The job runs the definition it holds,
  and the file on disk waits for a reload.

Both were measured in the container,
and both are in the section "Verification":
the marker a unit's own `ExecStart` writes shows which definition ran.

A stopped unit is a special case of the second,
because the manager collects an inactive unit that nothing references.
Upstream says so in the thread of [issue 31752](https://github.com/systemd/systemd/issues/31752),
where a systemd member answers that the unit "would be GC'd,
and each query for properties actually loads in a new unit into memory,
thus requiring no reload".
The consequence for the reader:
after the collection,
`systemctl show` answers about the file on disk,
not about the definition the last run used.
Ask `systemctl list-units --all` first when the question is what the manager holds.

## Verification

Version under test:
`systemd 262 (262.2-1-arch)`,
the version this machine runs (`systemctl --version`),
read the same way inside the container.
Source cited here is tag `v262.2`,
commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5` (`git log --format=%cI`:
2026-11-04T21:35:14Z),
cloned with `gh repo clone systemd/systemd -- --depth 1 --branch v262.2`
into this round's scratch and advanced to the `v262.2` tag.

The harness is a container whose systemd is the container's own,
never this machine's manager:

```sh
# Container run of both probe scripts, 2026-11-29T23:15 and 23:18 (-05:00).
podman run --detach --rm --name needdaemonreload-probe \
  --systemd=always --cpus=2 --memory=3G --pids-limit=1024 \
  --volume <the run's scratch>/probe:/probe \
  localhost/monochromatic-lint-test:development /usr/lib/systemd/systemd
podman exec needdaemonreload-probe sh /probe/probe-needdaemonreload.sh
podman exec needdaemonreload-probe sh /probe/probe-needdaemonreload-long-running.sh
podman stop --time 5 needdaemonreload-probe
```

The image is `localhost/monochromatic-lint-test:development`,
a CachyOS image that holds systemd 262.2-1-arch;
`/proc/1/comm` inside it read `systemd`.
The manager came up `degraded`:
`dbus-broker.service` fails there,
which does not touch any arm below,
and every `systemctl` call in the arms went through the manager's private socket.

Both scripts are reproduced at the end of this section,
so the catalogue can be re-run without this round's scratch folder.

### The versions and the property before anything changed

```text
=== version under test ===
systemd 262 (262.2-1-arch)
pid 1: systemd
```

### Patterns that work cleanly

A unit nothing changed,
started:

```text
=== arm A: a unit nothing changed, started ===
$ systemctl start probe-a.service
[exit 0]
LoadState=loaded
ActiveState=inactive
NeedDaemonReload=no
marker-probe-a holds: A-first
```

A unit the manager no longer holds,
whose file changed,
started:
the new file runs and no line is printed.

```text
=== arm O: a finished oneshot, whether the manager still holds it, and what the next start runs ===
marker-probe-o holds: O-first
$ systemctl list-units --all --no-legend --plain | grep probe-o.service (does the manager still hold it?)
[grep exit 1]
... 30 seconds later ...
[grep exit 1]
the file now says O-second; nothing was reloaded:
LoadState=loaded
ActiveState=inactive
NeedDaemonReload=no
$ systemctl start probe-o.service
[start exit 0]
marker-probe-o holds: O-second
```

The same after a reload:
the flag is clear,
nothing is printed,
and the changed file runs.

```text
=== arm F: daemon-reload, then the same restart ===
$ systemctl daemon-reload
[exit 0]
LoadState=loaded
ActiveState=inactive
NeedDaemonReload=no
$ systemctl restart probe-c.service
[exit 0]
marker-probe-c holds: C-second
```

### Patterns that fail

The entry's case:
write the unit,
`enable --no-reload`,
`start`.
The manager did not load the unit at the enable
(`list-units` printed nothing and exited 1),
the property was `yes` as soon as the unit was asked about,
`start` printed the line,
and the file ran.

```text
=== arm B: enable --no-reload, then start ===
$ systemctl enable --no-reload probe-b.service
Created symlink '/etc/systemd/system/multi-user.target.wants/probe-b.service' → '/etc/systemd/system/probe-b.service'.
[exit 0]
$ systemctl list-units --type=service --all --no-legend --plain | grep probe-b (did enable load it?)
[exit 1]
after enable, before any command that shows the unit:
LoadState=loaded
ActiveState=inactive
NeedDaemonReload=yes
$ systemctl start probe-b.service
Warning: The unit file, source configuration file or drop-ins of probe-b.service changed on disk. Run 'systemctl daemon-reload' to reload units.
[exit 0]
after start:
LoadState=loaded
ActiveState=inactive
NeedDaemonReload=yes
marker-probe-b holds: B-first
```

Every loaded unit on that manager reads `yes` at the same moment.
The arm asked all of them;
102 of 102 answered `yes`,
and none of their files had been touched.

```text
=== arm C: NeedDaemonReload of every loaded service while the flag from arm B stands ===
unit                                     NeedDaemonReload
archlinux-keyring-wkd-sync.service       yes
audit-rules.service                      yes
dbus-broker.service                      yes
systemd-journald.service                 yes
systemd-tmpfiles-clean.service           yes
(102 units listed, 102 of them yes)
```

`--no-warn` silences the line and leaves the property set:

```text
=== arm G: enable --no-reload, then start --no-warn ===
LoadState=loaded
ActiveState=inactive
NeedDaemonReload=yes
$ systemctl start --no-warn probe-e.service
[exit 0]
NeedDaemonReload=yes
marker-probe-e holds: E-first
```

`enable` of a unit that is already enabled changes the symlink anyway,
so it sets the flag too:

```text
=== arm H: enable --no-reload of a unit already enabled ===
NeedDaemonReload=no
$ systemctl enable --no-reload probe-c.service (already enabled)
Created symlink '/etc/systemd/system/multi-user.target.wants/probe-c.service' → '/etc/systemd/system/probe-c.service'.
[exit 0]
NeedDaemonReload=yes
$ systemctl restart probe-c.service
Warning: The unit file, source configuration file or drop-ins of probe-c.service changed on disk. Run 'systemctl daemon-reload' to reload units.
```

`disable`,
`mask --runtime` and `unmask --runtime` set it as well:

```text
=== arm I: disable --no-reload ===
$ systemctl disable --no-reload probe-b.service
Removed '/etc/systemd/system/multi-user.target.wants/probe-b.service'.
[exit 0] probe-a NeedDaemonReload=yes probe-c NeedDaemonReload=yes
=== arm J: mask --runtime --no-reload, then unmask --runtime --no-reload ===
$ systemctl mask --runtime --no-reload probe-g.service
Created symlink '/run/systemd/system/probe-g.service' → '/dev/null'.
[exit 0] probe-c NeedDaemonReload=yes
$ systemctl unmask --runtime --no-reload probe-g.service
Removed '/run/systemd/system/probe-g.service'.
[exit 0] probe-c NeedDaemonReload=yes
```

A drop-in added to a loaded unit,
with no install verb at all,
also sets it,
and this is the per-unit half:

```text
=== arm K: a drop-in added to a loaded unit, no install verb ===
NeedDaemonReload=no
... the drop-in is written ...
NeedDaemonReload=yes
$ systemctl restart probe-c.service
Warning: The unit file, source configuration file or drop-ins of probe-c.service changed on disk. Run 'systemctl daemon-reload' to reload units.
```

### A real change to a unit the manager holds runs the old definition

A running unit whose `ExecStart` changed on disk,
restarted:
the marker holds the first definition,
which the file no longer holds.

```text
=== arm L: a running unit whose ExecStart changed on disk, then restart ===
the unit file on disk now says probe-l-SECOND; the manager was not reloaded:
$ systemctl show probe-l.service --property=ExecStart (the manager's loaded copy)
ExecStart={ path=/bin/sh ; argv[]=/bin/sh -c echo probe-l-PROBE-$PROBE >> /probe/marker-probe-l; exec sleep 600 ; ... }
NeedDaemonReload=yes
$ systemctl restart probe-l.service
Warning: The unit file, source configuration file or drop-ins of probe-l.service changed on disk. Run 'systemctl daemon-reload' to reload units.
[restart exit 0]
marker-probe-l holds: probe-l-PROBE-
```

A running unit that gains a drop-in,
restarted:
`DropInPaths` stays empty on the manager's copy,
and the variable the drop-in sets is not in the run.

```text
=== arm M: a running unit gains a drop-in, then restart ===
the drop-in now sets PROBE=drop-in; the manager was not reloaded:
LoadState=loaded
ActiveState=active
DropInPaths=
NeedDaemonReload=yes
$ systemctl restart probe-m.service
Warning: The unit file, source configuration file or drop-ins of probe-m.service changed on disk. Run 'systemctl daemon-reload' to reload units.
marker-probe-m holds: probe-m-PROBE-
```

A oneshot a timer references is held while inactive,
so its changed file waits for a reload in the same way.
This is the shape of the timer in the decision record:
the timer was created,
enabled without a reload,
started,
and its service file was never re-read.

```text
=== arm P: a oneshot the manager keeps because a timer names it, and a changed file ===
$ systemctl list-units --all --no-legend --plain | grep probe-p.service
probe-p.service                             loaded    inactive dead      probe p
the file now says P-second; the timer still holds the unit; nothing was reloaded:
LoadState=loaded
ActiveState=inactive
NeedDaemonReload=yes
$ systemctl start probe-p.service
Warning: The unit file, source configuration file or drop-ins of probe-p.service changed on disk. Run 'systemctl daemon-reload' to reload units.
[start exit 0]
marker-probe-p holds: P-first
```

### The property read after the manager dropped the unit answers about the file

A unit that was stopped and collected reads `no`,
and shows the drop-in it never loaded,
because the read loaded the unit again from disk.
This is the arm a reader should not mistake for "the run used the drop-in".

```text
=== arm N: a stopped unit gains a drop-in while the manager still holds it, then start ===
... after stop ...
LoadState=loaded
ActiveState=inactive
DropInPaths=
NeedDaemonReload=no
... the drop-in is written ...
LoadState=loaded
ActiveState=inactive
DropInPaths=/etc/systemd/system/probe-n.service.d/10-probe.conf
NeedDaemonReload=no
```

The arm's name overstates what it shows:
whether the manager still held that unit at the moment the drop-in was written was not measured,
and its first `systemctl show` had already asked the manager for the unit.
What the arm does show is that these four readings are not evidence about a run.
The arms that answer that question are L,
M,
O and P,
which read `systemctl list-units --all` and a marker file.

### The harness, whole

Both scripts were the files that ran:
each block in section `The harness, whole` is byte for byte the script whose output the catalogue in section `The harness, whole` quotes,
checked by extracting the block and comparing it with the file.
Their header comments name the record's working title,
`systemctl-start-after-enable-no-reload-reports-the-unit-changed-on-disk.md`,
written before the file was named for what the measurement showed;
the record is this file.

```sh
#!/bin/sh
# What: the catalogue behind doc/troubleshooting/systemctl-start-after-enable-no-reload-reports-the-unit-changed-on-disk.md
# Why:  systemd 262.2's warning names one unit's files, but the property behind it is set manager-wide by any
#       install verb, and `start` never re-reads a unit the manager already holds.
# Run inside a container whose systemd is 262.2-1-arch, with this directory mounted at /probe.
# This is a probe, not production code: every path in it is a fixture path inside a throwaway container.
set -u

results=/probe/results.txt
: > "$results"

say() { printf '\n=== %s ===\n' "$*" >> "$results"; }
note() { printf '%s\n' "$*" >> "$results"; }
# field prints the properties a reader needs for one unit, one per line.
field() {
    printf '$ systemctl show %s --property=NeedDaemonReload,LoadState,ActiveState\n' "$1" >> "$results"
    systemctl show "$1" --property=NeedDaemonReload,LoadState,ActiveState >> "$results" 2>&1
}
# either prints what the manager holds for one unit beside what the file on disk says.
either() {
    printf '$ systemctl show %s --property=ExecStart (the manager'\''s loaded copy)\n' "$1" >> "$results"
    systemctl show "$1" --property=ExecStart >> "$results" 2>&1
    printf '$ grep ^ExecStart on %s (the file on disk)\n' "$2" >> "$results"
    grep '^ExecStart' "$2" >> "$results" 2>&1
}
# mark prints what a unit's ExecStart appended, then empties the marker.
mark() {
    if [ -s "/probe/marker-$1" ]; then
        printf 'marker-%s holds: %s\n' "$1" "$(cat "/probe/marker-$1")" >> "$results"
    else
        printf 'marker-%s is absent or empty\n' "$1" >> "$results"
    fi
    : > "/probe/marker-$1"
}
# aunit writes a oneshot unit whose ExecStart appends its own argument to a marker file.
# The argument is a bare word: no percent sign, which systemd would read as a specifier.
aunit() {
    name=$1
    written=$2
    cat > "/etc/systemd/system/$name.service" <<EOF
[Unit]
Description=probe $name

[Service]
Type=oneshot
ExecStart=/bin/sh -c 'echo $written >> /probe/marker-$name'

[Install]
WantedBy=multi-user.target
EOF
}
# adropin adds a drop-in to a unit already loaded, which is the change an install makes when it writes one.
adropin() {
    name=$1
    mkdir --parents "/etc/systemd/system/$name.service.d"
    cat > "/etc/systemd/system/$name.service.d/10-probe.conf" <<EOF
[Service]
Environment=PROBE_DROPIN=1
EOF
}
systemctl daemon-reload

say "version under test"
systemctl --version | head --lines=1 >> "$results"
note "pid 1: $(cat /proc/1/comm)"

# ---------------------------------------------------------------- arm A
# A unit started with nothing changed: does start warn?
say "arm A: a unit nothing changed, started"
aunit probe-a A-first
printf '$ systemctl start probe-a.service\n' >> "$results"
systemctl start probe-a.service >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
field probe-a.service
mark probe-a

# ---------------------------------------------------------------- arm B
# The entry's case: write the file, enable --no-reload, then start.
say "arm B: enable --no-reload, then start"
aunit probe-b B-first
printf '$ systemctl enable --no-reload probe-b.service\n' >> "$results"
systemctl enable --no-reload probe-b.service >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
printf '$ systemctl list-units --type=service --all --no-legend --plain | grep probe-b (did enable load it?)\n' >> "$results"
systemctl list-units --type=service --all --no-legend --plain | grep probe-b >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
note "after enable, before any command that shows the unit:"
field probe-b.service
printf '$ systemctl start probe-b.service\n' >> "$results"
systemctl start probe-b.service >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
note "after start:"
field probe-b.service
mark probe-b

# ---------------------------------------------------------------- arm C
# Is the flag behind that warning manager-wide? Every loaded service is asked while it stands.
say "arm C: NeedDaemonReload of every loaded service while the flag from arm B stands"
printf '%-40s %s\n' "unit" "NeedDaemonReload" >> "$results"
for u in $(systemctl list-units --type=service --all --no-legend --plain | awk '{print $1}'); do
    printf '%-40s %s\n' "$u" "$(systemctl show "$u" --property=NeedDaemonReload --value)" >> "$results"
done

# ---------------------------------------------------------------- arm D
# daemon-reload clears that flag for a unit nothing changed.
say "arm D: daemon-reload clears the flag for the unit nothing changed"
printf '$ systemctl daemon-reload\n' >> "$results"
systemctl daemon-reload >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
field probe-b.service

# ---------------------------------------------------------------- arm E
# A unit whose own file really changed after the manager loaded it, with the manager-wide flag clear:
# what does start run?
say "arm E: a unit whose ExecStart changed on disk after it ran, then restart"
aunit probe-c C-first
printf '$ systemctl start probe-c.service\n' >> "$results"
systemctl start probe-c.service >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
field probe-c.service
mark probe-c
aunit probe-c C-second
note "the unit file on disk now says C-second; nothing was reloaded:"
either probe-c.service /etc/systemd/system/probe-c.service
field probe-c.service
printf '$ systemctl restart probe-c.service\n' >> "$results"
systemctl restart probe-c.service >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
field probe-c.service
mark probe-c

# ---------------------------------------------------------------- arm F
# daemon-reload, then the same restart.
say "arm F: daemon-reload, then the same restart"
printf '$ systemctl daemon-reload\n' >> "$results"
systemctl daemon-reload >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
either probe-c.service /etc/systemd/system/probe-c.service
field probe-c.service
printf '$ systemctl restart probe-c.service\n' >> "$results"
systemctl restart probe-c.service >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
field probe-c.service
mark probe-c

# ---------------------------------------------------------------- arm G
# --no-warn on the same case.
say "arm G: enable --no-reload, then start --no-warn"
aunit probe-e E-first
systemctl enable --no-reload probe-e.service >> "$results" 2>&1
field probe-e.service
printf '$ systemctl start --no-warn probe-e.service\n' >> "$results"
systemctl start --no-warn probe-e.service >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
field probe-e.service
mark probe-e

# ---------------------------------------------------------------- arm H
# enable of a unit that is already enabled: is the flag set anyway?
say "arm H: enable --no-reload of a unit already enabled"
systemctl daemon-reload
field probe-c.service
printf '$ systemctl enable --no-reload probe-c.service (already enabled)\n' >> "$results"
systemctl enable --no-reload probe-c.service >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
field probe-c.service
printf '$ systemctl restart probe-c.service\n' >> "$results"
systemctl restart probe-c.service >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
mark probe-c

# ---------------------------------------------------------------- arm I
# disable --no-reload: does it set the flag?
say "arm I: disable --no-reload"
systemctl daemon-reload
printf '$ systemctl disable --no-reload probe-b.service\n' >> "$results"
systemctl disable --no-reload probe-b.service >> "$results" 2>&1
printf '[exit %s] probe-a NeedDaemonReload=%s probe-c NeedDaemonReload=%s\n' "$?" \
    "$(systemctl show probe-a.service --property=NeedDaemonReload --value)" \
    "$(systemctl show probe-c.service --property=NeedDaemonReload --value)" >> "$results"

# ---------------------------------------------------------------- arm J
# mask and unmask of a unit with no file of its own: do they set the flag?
say "arm J: mask --runtime --no-reload, then unmask --runtime --no-reload"
systemctl daemon-reload
printf '$ systemctl mask --runtime --no-reload probe-g.service\n' >> "$results"
systemctl mask --runtime --no-reload probe-g.service >> "$results" 2>&1
printf '[exit %s] probe-c NeedDaemonReload=%s\n' "$?" \
    "$(systemctl show probe-c.service --property=NeedDaemonReload --value)" >> "$results"
systemctl daemon-reload
printf '$ systemctl unmask --runtime --no-reload probe-g.service\n' >> "$results"
systemctl unmask --runtime --no-reload probe-g.service >> "$results" 2>&1
printf '[exit %s] probe-c NeedDaemonReload=%s\n' "$?" \
    "$(systemctl show probe-c.service --property=NeedDaemonReload --value)" >> "$results"

# ---------------------------------------------------------------- arm K
# A drop-in added to a unit already loaded, with no install verb run at all.
say "arm K: a drop-in added to a loaded unit, no install verb"
systemctl daemon-reload
field probe-c.service
adropin probe-c
field probe-c.service
printf '$ systemctl restart probe-c.service\n' >> "$results"
systemctl restart probe-c.service >> "$results" 2>&1
printf '[exit %s]\n' "$?" >> "$results"
field probe-c.service
mark probe-c

say "done"
```

```sh
#!/bin/sh
# What: the second catalogue behind doc/troubleshooting/systemctl-start-after-enable-no-reload-reports-the-unit-changed-on-disk.md
# Why:  the first run left one question open: when the manager still holds a unit, does `start` or `restart` run
#       the definition it loaded or the one now on disk? A long-running unit answers it, because the manager cannot
#       collect it the way it collects a finished oneshot.
# Run inside a container whose systemd is 262.2-1-arch, with this directory mounted at /probe.
# This is a probe, not production code: every path in it is a fixture path inside a throwaway container.
set -u

results=/probe/results-long-running.txt
: > "$results"

say() { printf '\n=== %s ===\n' "$*" >> "$results"; }
note() { printf '%s\n' "$*" >> "$results"; }
field() {
    printf '$ systemctl show %s --property=NeedDaemonReload,LoadState,ActiveState,DropInPaths\n' "$1" >> "$results"
    systemctl show "$1" --property=NeedDaemonReload,LoadState,ActiveState,DropInPaths >> "$results" 2>&1
}
# listed prints whether the manager still lists the unit without being asked to load it.
listed() {
    printf '$ systemctl list-units --all --no-legend --plain | grep %s (does the manager still hold it?)\n' "$1" >> "$results"
    systemctl list-units --all --no-legend --plain | grep "$1" >> "$results" 2>&1
    printf '[grep exit %s]\n' "$?" >> "$results"
}
# mark prints what the unit's ExecStart appended, then empties the marker.
mark() {
    if [ -s "/probe/marker-$1" ]; then
        printf 'marker-%s holds: %s\n' "$1" "$(cat "/probe/marker-$1")" >> "$results"
    else
        printf 'marker-%s is absent or empty\n' "$1" >> "$results"
    fi
    : > "/probe/marker-$1"
}
# alunit writes a long-running unit: it records the value of PROBE it started with, then sleeps.
alunit() {
    name=$1
    cat > "/etc/systemd/system/$name.service" <<EOF
[Unit]
Description=probe $name

[Service]
Type=simple
ExecStart=/bin/sh -c 'echo $name-PROBE-\$PROBE >> /probe/marker-$name; exec sleep 600'

[Install]
WantedBy=multi-user.target
EOF
}
systemctl daemon-reload

say "version under test"
systemctl --version | head --lines=1 >> "$results"

# ---------------------------------------------------------------- arm L
# A running unit whose ExecStart changes on disk: what does restart run?
say "arm L: a running unit whose ExecStart changed on disk, then restart"
alunit probe-l
systemctl start probe-l.service >> "$results" 2>&1
printf '[start exit %s]\n' "$?" >> "$results"
field probe-l.service
mark probe-l
cat > /etc/systemd/system/probe-l.service <<EOF
[Unit]
Description=probe probe-l

[Service]
Type=simple
ExecStart=/bin/sh -c 'echo probe-l-SECOND-PROBE-\$PROBE >> /probe/marker-probe-l; exec sleep 600'

[Install]
WantedBy=multi-user.target
EOF
note "the unit file on disk now says probe-l-SECOND; the manager was not reloaded:"
printf '$ systemctl show probe-l.service --property=ExecStart (the manager'\''s loaded copy)\n' >> "$results"
systemctl show probe-l.service --property=ExecStart >> "$results" 2>&1
field probe-l.service
printf '$ systemctl restart probe-l.service\n' >> "$results"
systemctl restart probe-l.service >> "$results" 2>&1
printf '[restart exit %s]\n' "$?" >> "$results"
field probe-l.service
mark probe-l

# ---------------------------------------------------------------- arm M
# A running unit that gains a drop-in: does restart apply it?
say "arm M: a running unit gains a drop-in, then restart"
alunit probe-m
systemctl start probe-m.service >> "$results" 2>&1
printf '[start exit %s]\n' "$?" >> "$results"
field probe-m.service
mark probe-m
mkdir --parents /etc/systemd/system/probe-m.service.d
cat > /etc/systemd/system/probe-m.service.d/10-probe.conf <<'EOF'
[Service]
Environment=PROBE=drop-in
EOF
note "the drop-in now sets PROBE=drop-in; the manager was not reloaded:"
field probe-m.service
printf '$ systemctl restart probe-m.service\n' >> "$results"
systemctl restart probe-m.service >> "$results" 2>&1
printf '[restart exit %s]\n' "$?" >> "$results"
field probe-m.service
mark probe-m

# ---------------------------------------------------------------- arm N
# A stopped unit that gains a drop-in while the manager still holds it: does start apply it?
say "arm N: a stopped unit gains a drop-in while the manager still holds it, then start"
alunit probe-n
systemctl start probe-n.service >> "$results" 2>&1
systemctl stop probe-n.service >> "$results" 2>&1
printf '[start then stop exit %s]\n' "$?" >> "$results"
field probe-n.service
mark probe-n
mkdir --parents /etc/systemd/system/probe-n.service.d
cat > /etc/systemd/system/probe-n.service.d/10-probe.conf <<'EOF'
[Service]
Environment=PROBE=drop-in
EOF
note "the drop-in now sets PROBE=drop-in; the manager was not reloaded:"
field probe-n.service
printf '$ systemctl start probe-n.service\n' >> "$results"
systemctl start probe-n.service >> "$results" 2>&1
printf '[start exit %s]\n' "$?" >> "$results"
field probe-n.service
mark probe-n
systemctl stop probe-n.service >> "$results" 2>&1

# ---------------------------------------------------------------- arm O
# Does the manager forget a finished oneshot, and does the next start then read the file?
say "arm O: a finished oneshot, whether the manager still holds it, and what the next start runs"
cat > /etc/systemd/system/probe-o.service <<'EOF'
[Unit]
Description=probe o

[Service]
Type=oneshot
ExecStart=/bin/sh -c 'echo O-first >> /probe/marker-probe-o'
EOF
systemctl start probe-o.service >> "$results" 2>&1
printf '[start exit %s]\n' "$?" >> "$results"
mark probe-o
listed probe-o.service
note "waiting 30 seconds for the manager's collection pass:"
sleep 30
listed probe-o.service
cat > /etc/systemd/system/probe-o.service <<'EOF'
[Unit]
Description=probe o

[Service]
Type=oneshot
ExecStart=/bin/sh -c 'echo O-second >> /probe/marker-probe-o'
EOF
note "the file now says O-second; nothing was reloaded:"
field probe-o.service
printf '$ systemctl start probe-o.service\n' >> "$results"
systemctl start probe-o.service >> "$results" 2>&1
printf '[start exit %s]\n' "$?" >> "$results"
mark probe-o

# ---------------------------------------------------------------- arm P
# The same, with a timer that keeps a unit referenced, so the manager cannot collect it.
say "arm P: a oneshot the manager keeps because a timer names it, and a changed file"
cat > /etc/systemd/system/probe-p.service <<'EOF'
[Unit]
Description=probe p

[Service]
Type=oneshot
ExecStart=/bin/sh -c 'echo P-first >> /probe/marker-probe-p'
EOF
cat > /etc/systemd/system/probe-p.timer <<'EOF'
[Unit]
Description=probe p timer

[Timer]
OnCalendar=*-*-* 03:00:00
Unit=probe-p.service

[Install]
WantedBy=timers.target
EOF
systemctl daemon-reload
systemctl start probe-p.timer >> "$results" 2>&1
systemctl start probe-p.service >> "$results" 2>&1
printf '[timer and service start exit %s]\n' "$?" >> "$results"
mark probe-p
listed probe-p.service
sleep 30
listed probe-p.service
cat > /etc/systemd/system/probe-p.service <<'EOF'
[Unit]
Description=probe p

[Service]
Type=oneshot
ExecStart=/bin/sh -c 'echo P-second >> /probe/marker-probe-p'
EOF
note "the file now says P-second; the timer still holds the unit; nothing was reloaded:"
field probe-p.service
printf '$ systemctl start probe-p.service\n' >> "$results"
systemctl start probe-p.service >> "$results" 2>&1
printf '[start exit %s]\n' "$?" >> "$results"
mark probe-p

say "done"
```

Every line-range link in this record was opened in `agent-browser`
(a dedicated session) and checked two ways:
the rows the page highlights were exactly the cited range,
and the code text the page carries for that range equalled the same lines of the `v262.2` clone.
Thirteen line-range links,
and five page checks on the two issues and two pull requests this record names,
passed on 2026-11-29.
GitHub answered some of those loads with its own error page ("Unicorn!")
or without the code view,
so a page that arrived without the cited text was opened again,
at most four times,
and every one of the eighteen passed on a later open;
the check is described in the section "Verification",
above,
and its report was kept with this round's report,
which expires a day after the round's last change.

## Verified workarounds

Each one was measured in the container unless it says otherwise,
and the trade-off is the part that matters.

### Reload the manager

```sh
# Container: clears the flag for every unit at once.
systemctl daemon-reload
```

Measured:
arm D and arm F read `no` after it,
and a restart then ran the new file (arm F's marker holds `C-second`).
It is the only step that makes a changed file take effect for a unit the manager holds.

Trade-off:
it applies every other pending unit change at the same time.
On this machine that is the step `package/hardware-error/watch/README.md` states a session never takes
("a session on this machine never reloads or re-executes the service manager",
line 373),
so a session that keeps that rule cannot use it,
and one that uses it should expect unrelated units to pick up their files at that moment.

### `enable` or `disable` without `--no-reload`

From the source,
not measured here:
`--no-reload` means "Don't reload daemon after en-/dis-abling unit files"
([src/systemctl/systemctl.c:593-594](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/systemctl/systemctl.c#L593-L594)),
so plain `enable` reloads the manager after the symlink work,
which clears the flag and is the same step as the workaround in section `enable or disable without --no-reload`.

Trade-off:
the same session-wide reload,
taken at a moment the caller did not choose.

### Tell `systemctl` to keep quiet

```sh
# Container: the property stays set; only the line goes away.
systemctl start --no-warn probe-e.service
```

Measured:
arm G,
no line,
`NeedDaemonReload=yes` before and after.
The option is `--no-warn`,
"Suppress several warnings shown by default"
([src/systemctl/systemctl.c:569-570](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/systemctl/systemctl.c#L569-L570)).

Trade-off:
it silences a true warning as well as a false one,
and the suppression has to be put on every command that prints it.

### Ask which definition the manager holds, instead of reading the property

```sh
# Container: what the manager would run, beside what the file says.
systemctl list-units --all --no-legend --plain | grep 'hardware-error-watch.service'
systemctl show hardware-error-watch.service --property=ExecStart,DropInPaths
systemctl cat hardware-error-watch.service
```

Measured:
arm L,
where `show --property=ExecStart` printed the first definition
while `grep ^ExecStart` on the file printed the second.
`list-units` is what says whether the first is the definition that will run:
the manager holds a unit until it collects it,
and arms O and P differ only in that.

Trade-off:
three commands and a reading,
and it answers about `ExecStart` and the drop-ins only,
not about every setting a unit file can hold.
Reading the properties of a unit the manager no longer holds loads it from disk,
so the reading is about the file and not about the last run (arm N).

### What is left, when none of those is taken

The unit that starts is the file on disk when the manager holds no unit of that name,
and the manager's copy otherwise.
A session that keeps the no-reload rule can still know which one it has
by reading `systemctl show --property=ExecStart` against `systemctl cat`,
and should not read `NeedDaemonReload` as an answer
while a unit-file operation has run since the last reload.

## What does not work

- Starting or restarting a unit to pick up a changed file it already holds.
  Arms L,
  M and P each ran the old definition,
  and the marker file is what shows it.
- `systemctl status` as a way to avoid the line.
  It prints the warning from the same property
  ([src/systemctl/systemctl-show.c:958-959](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/systemctl/systemctl-show.c#L958-L959)).
- Narrowing the warning by unit name.
  The property carries no name of a changed file,
  and the flag behind it names none either.
- Reading `NeedDaemonReload` as "a file of this unit changed".
  Arms B,
  C,
  H,
  I and J read `yes` with no file of theirs touched,
  and arm K,
  where a drop-in really was added,
  reads the same `yes`.
  The per-unit half exists and the sentence does not say which half it reports.
- A narrower `systemctl` option for reloading one unit.
  None was found in `systemctl --help` on this machine's 262.2,
  and the manager-side property is one flag per manager,
  so a per-unit clear would be a change to systemd,
  not to a command line.

## Upstream filing decision

Nothing was filed.
Filing is the owner's decision,
and the draft in section `Upstream filing decision` is marked do not file as-is.

### Duplicate search

Run 2026-11-29 with `gh`,
against `systemd/systemd`,
on the symptom and on the code:

```sh
gh search issues --repo systemd/systemd "NeedDaemonReload" --limit 15
gh search issues --repo systemd/systemd "\"changed on disk\" daemon-reload" --limit 15
gh search prs --repo systemd/systemd "NeedDaemonReload" --limit 20
gh search prs --repo systemd/systemd "unit_file_state_outdated" --limit 20
gh api "repos/systemd/systemd/commits?path=src/core/dbus-manager.c&per_page=5"
```

What each returned:

- [issue 36785](https://github.com/systemd/systemd/issues/36785),
  "systemd seems to think every service has changed",
  open since 2025-03-18,
  against systemd 255.4 on Ubuntu.
  It carries this record's exact symptom:
  every unit answers `NeedDaemonReload=yes`,
  and `systemctl status` prints the line.
  Its one comment,
  by a contributor on 2025-03-27,
  reads:
  "Some global config changes may flip reload flag (during operation,
  e.g. setting presets,
  setting default target) and if they don't finish the flag may happen set",
  and asks for journal lines from before the last `daemon-reload`.
  The thread does not name an install verb,
  does not say a *successful* `enable` is enough,
  and does not say which definition a later `start` runs.
- [issue 31752](https://github.com/systemd/systemd/issues/31752),
  closed,
  "Set `NeedDaemonReload` when override directory is created".
  Its thread holds the collection answer quoted in section `Duplicate search`,
  and a member's request to reproduce on 255 rather than 252,
  which the reporter did.
- [pull 29347](https://github.com/systemd/systemd/pull/29347),
  merged 2023-09-28,
  "core:
  mark units as need daemon-reload if unit file operations are performed":
  the change that added the manager-wide flag.
- [pull 33963](https://github.com/systemd/systemd/pull/33963),
  merged 2024-08-09,
  the drop-in accuracy work that closed 31752.
- No open pull request touches the flag.
  `gh search prs unit_file_state_outdated` returned PR 37424,
  a struct-layout change unrelated to it,
  and the five newest commits to `src/core/dbus-manager.c` are about reload and re-execute
  (`f51c8ee45c`,
  2026-11-24) and authorisation (`ec10654958`,
  2026-11-06),
  none of them about `unit_file_state_outdated`.
  So no maintainer is writing this fix now,
  and the search should be run again on the day anyone posts.

### The `.out-of-scope/` check

`.out-of-scope/` holds eleven files
(`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`).
None covers systemd or this class,
so the exemption path is empty and the check below decides.

### The six constraints

1.  Fault:
    the behaviour is deliberate,
    not an oversight.
    The comment on the flag
    ([src/core/manager.h:303-307](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/manager.h#L303-L307))
    says the manager over-reports on purpose because enabling and disabling are not atomic.
    What is left to upstream is the wording:
    the line names one unit for a cause that is not about that unit.
2.  Fixability:
    a per-unit answer rather than a manager-wide one is possible in the source,
    since the per-unit checks already exist beside the flag,
    but it is a design change in the directory-state bookkeeping and not a small patch.
    The pursuable fix here is not code;
    it is a sentence in the thread that says how the flag gets set.
3.  Supported use:
    yes.
    Enabling a unit and starting it is the documented path,
    and `--no-reload` is documented
    ([src/systemctl/systemctl.c:593-594](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/systemctl/systemctl.c#L593-L594)).
4.  Contribution policy:
    no ban on outside or assisted reports was found.
    Checked on 2026-11-29 at `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`:
    in the clone this record cites,
    `.github/ISSUE_TEMPLATE/bug_report.yml`,
    `.github/ISSUE_TEMPLATE/config.yml` (blank issues are enabled),
    `docs/CONTRIBUTING.md` and `docs/HACKING.md`.
    `docs/CONTRIBUTING.md:21-22` asks for the version,
    the distribution and how to reproduce,
    and line 16 keeps the tracker to the two most recently released versions,
    which the draft's 262.2 meets.
    No `VOUCHED`-style list and no trust workflow was found in `.github/` or `docs/`,
    and `.github/workflows/claude-review.yml` runs Claude Code as a reviewing assistant there,
    which shows machine assistance is already part of their tooling,
    though it says nothing about issue comments.
5.  Likely correction:
    the maintainer's own comment in 36785 already treats the flag as set by global changes,
    so the premise is accepted upstream and only the detail is missing.
    Nothing in the thread or in the recent commits says the over-report will be narrowed.
6.  Prototype:
    none,
    and none attempted.
    The draft in section `The six constraints` proposes no code,
    so there is no fix to prototype.
    If the owner wanted a per-unit `NeedDaemonReload`,
    the prototype would be a change to `unit_need_daemon_reload()` in a fork,
    built with systemd's meson setup,
    and tested with this record's arms grown to check that a unit's own change still reads `yes`.
    That was not done here.

Constraint 6 as written is not met,
and because the draft is a comment that answers a question the thread asks rather than a fix,
the draft stays marked do not file as-is.

### Risk to the poster

A filing puts a real person's account in front of maintainers and readers.
systemd's tracker is busy and its maintainers close reports that do not carry a version,
a distribution and a reproduction;
this record has all three,
which lowers the risk of the report reading as low-effort and does not remove it.
No trust or blocklist system was found in the repository,
and this skill does not survey the others that exist outside it,
so a reader cannot conclude from this record that none applies.
The comment below adds a reproduction to a thread that asked for one,
which is the shape of contribution that thread invites.
Filing,
and any comment,
is the owner's decision.

### Draft, do not file as-is

An additive comment on issue 36785,
in that issue's language,
with the selections checked on 2026-11-29.

~~~md
The flag does not need a failed operation, and no journal evidence is needed: an ordinary
`systemctl enable` that succeeds sets it, and it stays set until a reload.

`systemctl enable --no-reload foo.service` on systemd 262.2 (a unit the manager had not loaded),
then `systemctl start foo.service`:

    $ systemctl enable --no-reload foo.service
    Created symlink '/etc/systemd/system/multi-user.target.wants/foo.service' → '/etc/systemd/system/foo.service'.
    $ systemctl list-units --type=service --all --no-legend --plain | grep foo
    [exit 1]                      # enable did not load the unit
    $ systemctl show foo.service --property=NeedDaemonReload
    NeedDaemonReload=yes
    $ systemctl start foo.service
    Warning: The unit file, source configuration file or drop-ins of foo.service changed on disk. Run 'systemctl daemon-reload' to reload units.

At that point every loaded service answers `yes`; in the same run 102 of 102 did, and none of
their files had been touched. `disable`, `mask --runtime` and `unmask --runtime` set it the same way, and
`daemon-reload` clears it.

The cause is `unit_file_state_outdated`, which `unit_need_daemon_reload()` tests before it looks
at the unit at all:
https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/unit.c#L3884-L3894
and `manager_unit_files_changed()` sets it for any install change that wrote or removed a symlink:
https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/dbus-manager.c#L2428-L2438

One more thing worth recording while the message is discussed: for a unit the manager already
holds, `start` and `restart` run the loaded definition, not the file on disk. A running unit whose
`ExecStart` was changed and then restarted ran the old command line, with `NeedDaemonReload=yes`
and the warning. So the sentence is right about staleness and wrong about whose staleness it is.
~~~

## What this record does not establish

- Whether a manager reload or a per-unit reload cleared the three marks the records report
  before the reading of 2026-11-29T23:19:47-05:00.
  Nothing this round read says which.
- The watcher's install as it actually ran:
  a transient unit of the same name stood before it,
  and no arm here puts a transient unit in place of an installed file.
  The record says what `start` does for a unit the manager holds and for one it does not,
  and the watcher's case is read from the runbook's account,
  not re-run.
- The point at which the manager collects a stopped unit.
  Arms O and P bracket it (collected after 30 seconds with nothing referencing it,
  held while a timer names it),
  and the collection itself was not instrumented.
- `enable` without `--no-reload` clearing the flag at once.
  That rests on the source's description of the option,
  not on a run.
- Anything about the system manager on this machine.
  Every arm ran in a container's own manager,
  and no unit,
  package or profile of this machine was changed.

## Provenance

- Observed by this round:
  every line of the container output quoted in section `Provenance`,
  the two probe runs of 2026-11-29T23:15:41 and 23:18:10 (-05:00),
  the reading of this machine's properties at 2026-11-29T23:19:47-05:00,
  the source lines (cloned at tag `v262.2`),
  and the link checks in `agent-browser`.
- Taken from the repository's records,
  not re-run:
  the three instances in the section "Symptom",
  from `doc/runbook/hardware-error-watch-on-this-machine.md` and
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.
- Taken from the audit of 2026-11-29:
  the fourth instance,
  which the audit took from a round report this round did not open.
- Taken from upstream:
  the collection sentence in issue 31752's thread and the duplicate search results,
  read with `gh` on 2026-11-29.
- Not run:
  no build of a patched systemd (the section "Upstream filing decision",
  constraint 6),
  no command against this machine's managers that changes or signals a unit,
  and nothing upstream filed.
