# The words a refused scope deadline is answered with, from real programs

**Unapproved and non-final.**
Captured on 2026-12-01 on this workstation,
by the round that removed the manager-version gate
(`fix/cargo-shadow-cli-a-manager-that-refuses-the-scopes-deadline-is-learned-from-its-refusal-and-no-run-asks-its-version`).

Two sentences end a run in the weaker path
(`README.md`,
"A killed wrapper's cargo").
Neither could be produced by this host's own manager,
which is systemd 262 and takes the deadline a scope is given,
so what is captured here is the shape of each sentence from real programs,
and the sentence itself from systemd's own source at v243.

## The launcher's sentence

Run inside `systemd-run --user --scope --slice=agent-work.slice`:

```sh
# one command, on 2026-12-01, on this workstation
systemd-run --user --scope --quiet --collect --property=Delegate=yes \
  --property=BogusProp=1 -- true
```

Its whole standard error was one line,
and its status was 1:

```text
Unknown assignment: BogusProp=1
status=1
```

The field name is this host's own invention and stands for no manager's property.
What the capture shows is the launcher's opening `Unknown assignment: `,
the whole output being that one line,
and exit status 1.
The sentence a host whose launcher knows no `RuntimeMaxSec=` prints is built the same way,
with the assignment this run passes,
which is `RuntimeMaxSec=` and the deadline the run derived.
Where that sentence is built in the source is `src/shared/bus-unit-util.c` at v243,
line 1853.

## The manager's sentence

Run inside the same kind of scope:

```sh
# one call, on 2026-12-01, on this workstation
busctl call --user org.freedesktop.systemd1 /org/freedesktop/systemd1 \
  org.freedesktop.systemd1.Manager StartTransientUnit \
  'ssa(sv)a(sa(sv))' cargo-shadow-probe-bogus-1.scope fail 1 BogusProp s 1 0
```

Its answer:

```text
Call failed: Cannot set property BogusProp, or unknown property.
status=1
```

That is this host's systemd 262 answering a property no setter of a scope knows,
from the same code that v243 has at `src/core/dbus-unit.c`,
line 2092,
and it was refused before any unit was made,
so nothing was left behind.
A `systemd-run` that sends such a property prints the manager's sentence after its own opening,
`Failed to start transient scope unit: `,
which is `src/run/run.c` at v243,
line 1409.

## What this capture does not show

Codex added a [real launcher check][matched-launcher] at 2026-12-13T07:15:07+00:00,
pending review.
Ubuntu's version 237 launcher rejected the assignment while the version 259 manager accepted it from a newer client.

[matched-launcher]: what-dash-and-the-user-manager-did-with-the-same-stale-lockfile-2026-12-13.md

This capture does not show a manager older than systemd 244 refusing `RuntimeMaxSec=` itself.
No such manager was run for this round,
in a container or on a rented machine,
so the two sentences are matched from the v243 source alone.
What is captured is that both wordings exist,
that the launcher's is the whole of its standard error,
and that the status of each is 1.
