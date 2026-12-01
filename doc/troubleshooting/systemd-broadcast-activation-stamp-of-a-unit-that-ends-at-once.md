# systemd 262.2: a unit that ends at once has several PropertiesChanged records, and the one sent before the activation carries an activation stamp of zero

A listener on this account's user bus,
watching the manager's own `PropertiesChanged` signals for a transient scope that lives a fraction of a millisecond,
sees three or four records for that unit.
The first arrives before the unit is active and carries `ActiveEnterTimestampMonotonic=0`,
an activation instant earlier than the unit's own condition check,
and a reader that takes the first record,
or that pairs records to starts by position instead of by unit path,
concludes that the manager's broadcast carries a stamp from before the activation.
The value a record carries once the unit is active is the manager's own stored stamp,
read at the moment the signal is sent,
and every measurement here placed it inside the start's own bracket.
The crate's sweep does not read this channel at all,
so the record itself cannot mislead it,
but the zero the same field answers for a unit the manager has no stamp for does:
it was read as an age and made the sweep stop an active unit at once,
which is mended,
with a control that failed first
(`package/cargo-shadow/cli/src/control_group_sweep.rs`,
`listed_from`).

What is in this file:
the symptom,
the call chain that writes and sends the stamp,
the 2026-11-30 reading that named an earlier stamp and what re-counting its own kept records and this run's
200 starts show,
the verification and its catalogs,
the verified workarounds,
what does not work,
and the upstream filing decision,
which is do not file.

Unapproved and non-final.
The owner declares completion.
Written on 2026-12-01 in the run's worktree;
every measurement is that run's own except the three places that say otherwise.

## Symptom

The measurements in this file were read on this account's user manager
`systemd 262 (262.2-1-arch)` on kernel `7.3.6-3-cachyos`,
cgroup v2,
with the manager reached only through `systemctl --user --no-ask-password` and
`systemd-run --user --scope --slice=agent-work.slice`.

A scope a run starts is a unit the manager creates,
makes active,
and collects within milliseconds:

```sh
systemd-run --user --scope --quiet --collect --property=Delegate=yes --unit=scope-stamp-short-0.scope \
  --slice=agent-work.slice --property=TasksMax=16 --property=MemoryMax=64M -- /usr/bin/true
```

While such a start is made,
one long-lived monitor on the manager's own bus
(`busctl --user monitor --json=short --match=type='signal',interface='org.freedesktop.DBus.Properties',member='PropertiesChanged'`)
records four `PropertiesChanged` signals for that unit,
two on the scope's own interface and two on `org.freedesktop.systemd1.Unit`,
in this order:

```text
Unit   ActiveState=inactive  AE=0             IE=0             SC=0             IX=0
Unit   ActiveState=active    AE=172389764502  IE=0             SC=172389764502  IX=172389764502
Unit   ActiveState=active    AE=172389764502  IE=0             SC=172389764502  IX=172389764502
Unit   ActiveState=inactive  AE=172389764502  IE=172389775096  SC=172389775096  IX=172389764502
```

(`AE` is `ActiveEnterTimestampMonotonic`,
`IE` `InactiveEnterTimestampMonotonic`,
`SC` `StateChangeTimestampMonotonic`,
`IX` `InactiveExitTimestampMonotonic`,
all in microseconds of `CLOCK_MONOTONIC`,
from a run of the probe beside this file,
for the unit `scope-stamp-short-0.scope`,
which was active for 10.6 ms by its own two stamps.
The probe writes one file of these messages per run,
and running it again prints the same four lines for the same unit's shape.)

Three things in that sequence lead a reader to a stamp from before the activation:

- the first record carries `ActiveEnterTimestampMonotonic=0`,
  which is earlier than the activation by construction,
  and it is the record a reader sees first if it takes the first record for the unit;
  the same value is what the manager answers for a name it does not know,
  and for a unit it has loaded and not yet made active;
- two identical `active` records are sent for one activation,
  so a listener that counts records rather than reading them sees four events for two state changes;
- for a unit that ends at once,
  the records of the units of one series are close together:
  this run's starts were 0.50 s to 0.71 s apart in the first run and 0.50 s to 0.70 s in the second
  (`startToStartMicros` of each run's counts),
  and a pairing that slips by one start makes every stamp land before the request that created the unit it is
  attributed to,
  by 0.37 s to 0.55 s for a slip of one start and 5.0 s to 5.9 s for a slip of ten over both runs
  (`theSameRecordsPairedByPosition`).

What a reader of the 2026-11-30 round reported as a defect of the manager is not reproduced by any of this:
in 200 starts of this run's own,
twice over,
every stamp was inside the bracket the harness itself held around the start,
and the live record agreed with the broadcast in all 40 cases of each run where the unit existed long enough to be
asked (see "Verification").

## Root cause

### The stamp is written once, in the same call that changes the state

The property is registered as a dual timestamp read straight out of the unit's own field
([src/core/dbus-unit.c:972-976](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/dbus-unit.c#L972-L976)):

```c
        BUS_PROPERTY_DUAL_TIMESTAMP("StateChangeTimestamp", offsetof(Unit, state_change_timestamp), SD_BUS_VTABLE_PROPERTY_EMITS_CHANGE),
        BUS_PROPERTY_DUAL_TIMESTAMP("InactiveExitTimestamp", offsetof(Unit, inactive_exit_timestamp), SD_BUS_VTABLE_PROPERTY_EMITS_CHANGE),
        BUS_PROPERTY_DUAL_TIMESTAMP("ActiveEnterTimestamp", offsetof(Unit, active_enter_timestamp), SD_BUS_VTABLE_PROPERTY_EMITS_CHANGE),
        BUS_PROPERTY_DUAL_TIMESTAMP("ActiveExitTimestamp", offsetof(Unit, active_exit_timestamp), SD_BUS_VTABLE_PROPERTY_EMITS_CHANGE),
        BUS_PROPERTY_DUAL_TIMESTAMP("InactiveEnterTimestamp", offsetof(Unit, inactive_enter_timestamp), SD_BUS_VTABLE_PROPERTY_EMITS_CHANGE),
```

and the macro makes the monotonic name a property whose buffer is the `monotonic` member of that struct,
with no getter function at all
([src/shared/bus-get-properties.h:103-105](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/shared/bus-get-properties.h#L103-L105)):

```c
#define BUS_PROPERTY_DUAL_TIMESTAMP(name, offset, flags) \
        SD_BUS_PROPERTY(name, "t", bus_property_get_usec, (offset) + offsetof(struct dual_timestamp, realtime), (flags)), \
        SD_BUS_PROPERTY(name "Monotonic", "t", bus_property_get_usec, (offset) + offsetof(struct dual_timestamp, monotonic), (flags))
```

with `bus_property_get_usec` defined as `(sd_bus_property_get_t) NULL` at line 13 of the same file,
so the value sent is the 64-bit field at that offset in the unit.

The field is assigned in `unit_notify` and nowhere else in the manager
([src/core/unit.c:2764-2777](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/unit.c#L2764-L2777)):

```c
        /* Update timestamps for state changes */
        if (!MANAGER_IS_RELOADING(m)) {
                dual_timestamp_now(&u->state_change_timestamp);

                if (UNIT_IS_INACTIVE_OR_FAILED(os) && !UNIT_IS_INACTIVE_OR_FAILED(ns))
                        u->inactive_exit_timestamp = u->state_change_timestamp;
                else if (!UNIT_IS_INACTIVE_OR_FAILED(os) && UNIT_IS_INACTIVE_OR_FAILED(ns))
                        u->inactive_enter_timestamp = u->state_change_timestamp;

                if (!UNIT_IS_ACTIVE_OR_RELOADING(os) && UNIT_IS_ACTIVE_OR_RELOADING(ns))
                        u->active_enter_timestamp = u->state_change_timestamp;
                else if (UNIT_IS_ACTIVE_OR_RELOADING(os) && !UNIT_IS_ACTIVE_OR_RELOADING(ns))
                        u->active_exit_timestamp = u->state_change_timestamp;
        }
```

Three consequences follow,
and each was measured:

- the stamp is the clock read of the same call that makes the unit active,
  so it cannot be earlier than that call;
- nothing else in the manager writes the field,
  so once written it does not move for that activation,
  and the whole property set of a later signal carries the same value;
- the whole block is skipped while the manager is reloading (`MANAGER_IS_RELOADING(m)`),
  which is the one path where a unit's transition to active leaves the field at its previous value,
  zero for a unit that has never been active.
  That path was not exercised here:
  `systemctl --user daemon-reload` changes this account's manager for every other run on the machine.

For a scope the transition is the one `scope_enter_running` makes,
which attaches the processes first and only then sets the state
(`src/core/scope.c` lines 399 to 412,
quoted whole in `systemd-scope-adopting-an-exiting-pid-stays-running-empty.md`).

### The record is sent when the update is flushed, and it carries every changing property at that moment

`unit_notify` queues the unit (`unit_add_to_dbus_queue`) and the queue is flushed by `bus_unit_send_change_signal`
([src/core/dbus-unit.c:1866-1881](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/dbus-unit.c#L1866-L1881)):

```c
void bus_unit_send_change_signal(Unit *u) {
        int r;
        assert(u);

        if (u->in_dbus_queue) {
                LIST_REMOVE(dbus_queue, u->manager->dbus_unit_queue, u);
                u->in_dbus_queue = false;

                /* The unit might be good to be GC once its pending signals have been sent */
                unit_add_to_gc_queue(u);
        }

        if (!u->id)
                return;

        r = bus_foreach_bus(u->manager, u->bus_track, u->sent_dbus_new_signal ? send_changed_signal : send_new_signal, u);
```

`sent_dbus_new_signal` makes the first flush a `UnitNew` signal for a unit the listener has not been told about,
and every later one a `PropertiesChanged`,
which asks for every property of the unit's own interface
and then of `org.freedesktop.systemd1.Unit`
([src/core/dbus-unit.c:1849-1864](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/dbus-unit.c#L1849-L1864)):

```c
        /* Send a properties changed signal. First for the specific
         * type, then for the generic unit. The clients may rely on
         * this order to get atomic behavior if needed. */

        r = sd_bus_emit_properties_changed_strv(
                        bus, p,
                        unit_dbus_interface_from_type(u->type),
                        NULL);
        if (r < 0)
                return r;

        return sd_bus_emit_properties_changed_strv(
                        bus, p,
                        "org.freedesktop.systemd1.Unit",
                        NULL);
}
```

The `NULL` property list is what makes the record carry the whole interface,
and the values are fetched then,
not when the change was queued
([src/libsystemd/sd-bus/bus-objects.c:2437-2440](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-bus/bus-objects.c#L2437-L2440)):

```c
        /* A non-NULL but empty names list means nothing needs to be
           generated. A NULL list OTOH indicates that all properties
           that are set to EMITS_CHANGE or EMITS_INVALIDATION shall be
           included in the PropertiesChanged message. */
```

and each of those properties is appended by calling its getter with the unit as the buffer
(`src/libsystemd/sd-bus/bus-objects.c` lines 2308 to 2338,
`vtable_append_one_property` at line 805 and the getter call at line 843).
So a record cannot carry an older instant than the unit's field holds at the moment the record is sent,
and the harness measured a moment close to it:
in the arm whose unit outlives the harness's own calls,
the records were read 0.17 ms to 0.92 ms after the activation instant in the first run and the second,
with one record 45 ms late under a load average of 20,
while in the other two arms the harness reads them 0.3 s after the activation because its own next call blocked it.

Two other calls force or finish this sequence,
which is why the records of a unit that ends at once still arrive:

- `bus_unit_send_pending_change_signal` is called from every unit's state setter,
  scopes included (`scope_set_state`,
  `src/core/scope.c:83-95`),
  and sends a queued change before the next one so that clients see both
  ([src/core/dbus-unit.c:1888-1907](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/dbus-unit.c#L1888-L1907));
- `bus_unit_send_removed_signal`,
  called when the unit is collected,
  sends the change signal first if one is still queued
  ([src/core/dbus-unit.c:1966-1979](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/dbus-unit.c#L1966-L1979)).

### Only a client that tracks the unit, or a subscriber, receives any of it

`bus_foreach_bus` sends to the API bus only when the manager has a subscribed client or the unit has a tracking
client of its own
([src/core/dbus.c:1219-1223](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/dbus.c#L1219-L1223)):

```c
        /* Send to API bus, but only if somebody is subscribed */
        if (m->api_bus &&
            (sd_bus_track_count(m->subscribed) > 0 ||
             sd_bus_track_count(subscribed2) > 0))
                RET_GATHER(r, send_message(m->api_bus, userdata));
```

`private_buses` are a different matter,
and a bus monitor sees the signals that are sent.
This is why the channel exists for a *listener* and not for a client that only asks questions:
`systemctl show` sends `GetAll` to the unit's own path and receives the same field,
and this is the call the crate's sweep makes.

### The reading of 2026-11-30, and what re-counting it shows

The round that merged on 2026-11-30 wrote down one thing it saw and did not diagnose:
for units that ended within a millisecond,
the `ActiveEnterTimestampMonotonic` its monitor saw the manager broadcast was 51 ms to 80 s earlier than the live value
(that round's report,
its last item under "Not verified").
That reading is not reproduced here,
and the evidence that it belongs to the reading rather than to the manager is:

- **its own kept records hold one stamp per unit.**
  The two files that round kept
  (`the-managers-broadcast-records-2026-11-30.jsonl`,
  8986 lines,
  150 units,
  and `the-managers-broadcast-records-a-start-that-ends-at-once-2026-11-30.jsonl`,
  908 lines,
  50 units) hold exactly one distinct non-zero `ActiveEnterTimestampMonotonic` per unit path,
  in 150 of 150 and 50 of 50,
  read back with the harness's own `records` mode and kept as
  `systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once-the-2026-11-30-records-by-unit-2026-12-01.tsv`.
  No unit there carried a second,
  earlier value,
  so the figure comes from the round's abandoned first harness,
  whose records are not kept.
- **200 starts of this run's own,
  in three arms and twice over,
  carry one stamp each,
  inside the start's bracket**
  (see "Verification").
  Nothing outside the bracket was ever read,
  and no unit carried two stamps.
- **the earlier value a record could be read from exists,
  and it is a stamp of zero.**
  The record sent before the activation carries `ActiveEnterTimestampMonotonic=0`,
  which is the value the manager answers for a stamp it has not written
  (measured,
  and the documentation of the properties says the same:
  "The fields are 0 in case such a transition has not yet been recorded on this boot",
  [man/org.freedesktop.systemd1.xml:2789-2790](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/man/org.freedesktop.systemd1.xml#L2789-L2790)).
- **the magnitude matches an attribution slip,
  not a stamp.**
  One start-to-start gap in this run was 0.50 s to 0.71 s,
  so a stamp paired with the wrong start of the same series lands that far from the right one,
  and a measurement of 150 starts that pairs them wrongly sweeps a range of that order and wider.
  51 ms is smaller than one gap here and 80 s is larger than the whole series,
  so the figure describes a reading whose pairing slipped rather than a stamp that moved.
  Pairing this run's own records by position instead of by path reproduces the shape:
  a slip of one start puts all 39 paired stamps before the request,
  by 0.37 s to 0.55 s,
  and a slip of ten puts all 30 before it,
  by 5.0 s to 5.9 s.
  This is an inference about that harness,
  not a claim about it:
  what is measured here is that the same records,
  paired wrongly,
  produce stamps from before a start,
  and paired by path produce none of them.

The shapes measured here are starts the manager makes itself,
and in all 400 starts of the two runs the activation came 60.9 ms to 186.5 ms after the request,
which is the manager's own latency rather than a stamp that moved.
A unit the manager is told to adopt is a different shape:
`StartTransientUnit` with a `PIDs` entry creates the unit and queues a start job,
the call answers,
and the job activates the unit afterwards,
so that unit's record necessarily comes after the request,
and such a unit answers `active (running)` with an empty group until something stops it,
which is what `systemd-scope-adopting-an-exiting-pid-stays-running-empty.md` records.
No start of this run took that shape.

## Verification

Version under test:
`systemd 262 (262.2-1-arch)` on kernel `7.3.6-3-cachyos`,
`systemctl --user --no-ask-password --version` read on 2026-12-01.
Source cited at tag `v262.2`,
commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`,
cloned with `gh repo clone systemd/systemd ... -- --depth 1 --branch v262.2`;
every excerpt in this file,
and every count it states,
was compared with that clone and with the tables beside this
file by `check-the-quotations-and-counts.py` before the file was committed,
and its output is the run's own check log.

Harness:
`systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once-probe.ts` beside this file,
run as `node <that file> arms <folder> 120 40 40` under
`systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=1G`,
`CPUQuota=60%`,
`TasksMax=256`,
`IOWeight=1` and `RuntimeMaxSec=900`.
It starts every unit with `systemd-run --user --scope --quiet --collect --property=Delegate=yes --unit=<its own name>
--slice=agent-work.slice --property=TasksMax=16 --property=MemoryMax=64M`,
records its own `CLOCK_MONOTONIC` reading before and after each start,
keeps every `PropertiesChanged` message a `busctl --user monitor` saw with the reading of when it was read,
and attributes each record to a unit by that unit's own object path.
Its `records` mode reads a file of another program's `busctl monitor --json=short` messages and prints one line per unit.

Three arms,
because a scope takes three shapes here:

- `short`:
  `/usr/bin/true`,
  so the unit has run and ended before `systemd-run` returns;
  120 starts,
  active for 9.6 ms to 50.8 ms by the manager's own two stamps in the first run.
- `live`:
  `/bin/sleep 0.30` started without waiting,
  so the manager can be asked while the unit exists;
  40 starts,
  and the ask answered `LoadState=loaded` in 40 of 40.
- `limit`:
  `/bin/sleep 5` with `--property=RuntimeMaxSec=1us`,
  so the manager ends the unit a moment after it became active,
  since its timer is armed from the activation instant itself
  (`scope_running_timeout`,
  `src/core/scope.c:62-75`);
  40 starts,
  of which 35 were active for under a millisecond (median 297 µs,
  196 µs to 2.5 ms).

Two runs of the whole measurement,
the second hours later,
are in `systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once-counts-2026-12-01.txt`,
with one row per unit in `systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once-measured-2026-12-01.tsv`.
Both runs answered alike:

```text
run   arm    starts  announced  one stamp  in the bracket  before the request  before its condition check
1     short     120        120        120             120                 0                            0
1     live       40         40         40              40                 0                            0
1     limit      40         40         40              40                 0                            0
2     short     120        120        120             120                 0                            0
2     live       40         40         40              40                 0                            0
2     limit      40         40         40              40                 0                            0
```

Load on this machine while the two runs went,
measured with `/proc/loadavg` before and after each (`nproc` is 2):
20.46 to 12.80 for the first,
11.42 to 9.93 for the second.
The first run's and the second run's own tables hold every count this section states.

What the numbers say,
run by run:

- **every unit was announced,
  and each carried exactly one activation stamp.**
  `announcedByBroadcast` is its arm's whole count in both runs,
  `twoDifferentStamps` is 0 in all six arm-runs,
  and the per-unit table holds one stamp per row.
- **every stamp was inside the bracket the harness held around the start.**
  The distance from the request that created the unit was 60.9 ms to 186.5 ms across the two runs
  (medians 94.107 ms,
  76.316 ms and 120.961 ms in the first run,
  118.998 ms,
  77.370 ms and 80.799 ms in the second),
  so the activation is the manager's own latency and not a stamp from elsewhere.
- **no stamp was earlier than the moment the manager checked the unit's own conditions.**
  `stampBeforeItsOwnConditionCheck` is 0 in all six arm-runs,
  and that check's own stamp is in the same record.
- **the live record and the broadcast agree.**
  In the `live` arm,
  where the ask landed while the unit existed,
  `liveStampEqualBroadcast` is 40 of 40 in both runs,
  and `liveStampZero` is 0.
- **a unit that lives a fraction of a millisecond still has its activation instant on record.**
  35 of the first run's and 39 of the second run's `limit`-arm units were active for under a millisecond
  (196 µs to 2.5 ms over both runs),
  and every one of them carried its stamp and was announced active.
- **the records of one unit are not one per transition.**
  120 `short` units produced 960 records and 40 `limit` units produced 400 in each run,
  because each state change is announced on the scope's own interface and then on `org.freedesktop.systemd1.Unit`,
  and the creation of the unit is announced too.
- **every unit this harness started is gone.**
  All 200 read `LoadState=not-found ActiveState=inactive` in a later ask in both runs,
  and `systemctl --user --no-ask-password list-units --all 'scope-stamp-*'` printed
  `0 loaded units listed` at the end of each run (`the-leftover.txt` in the run's folder).
  The `live` arm's stops are ones the manager carried out (exit 0 in 38 of 40 in the first run and 39 of 40 in the
  second);
  the other arm's stops answered `Unit ... not loaded`,
  which is the manager saying it carried nothing out.

Catalogs that work cleanly:

- a unit that is active long enough to be asked answers the same stamp to `systemctl show` as its record carries
  (40 of 40 in both runs);
- the record of a unit that ended a fraction of a millisecond after it became active still carries that instant,
  and its `ActiveExitTimestampMonotonic` is the end;
- the record sent before the activation is distinguishable from the activation records by its
  `ActiveState=inactive` beside a stamp of zero,
  and by the two identical `active` records that follow it.

Catalogs that fail,
by variant:

- taking the first record of a unit for its activation:
  `ActiveEnterTimestampMonotonic=0`,
  an instant earlier than the activation and also an age no clock can place;
- pairing records to starts by position:
  the record of the start one place earlier lands before this start's request in 39 of 39 pairs
  (by 0.37 s to 0.55 s over both runs),
  and the record of the start ten places earlier in 30 of 30
  (by 5.0 s to 5.9 s);
- asking the manager about a unit that has been created and not yet activated:
  `LoadState=loaded ActiveState=inactive ActiveEnterTimestampMonotonic=0`,
  which is the answer an ask that does not wait for the unit gets;
- asking about a name the manager has collected:
  `LoadState=not-found ActiveState=inactive ActiveEnterTimestampMonotonic=0`,
  which is the answer a reader takes for a unit's record when it asks too late;
  this is what every `short` and `limit` unit's live ask got.

The 2026-11-30 round's own kept records,
read with the harness's `records` mode
(`systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once-the-2026-11-30-records-by-unit-2026-12-01.tsv`,
976 units over both files):

- `the-managers-broadcast-records-2026-11-30.jsonl` (8986 lines) holds 150 `scope-start-probe-*` units,
  each with exactly one distinct activation stamp;
- `the-managers-broadcast-records-a-start-that-ends-at-once-2026-11-30.jsonl` (908 lines) holds 50,
  each with exactly one.
- The two units there with more than one distinct stamp are the session's own `app.slice` and `agent-work.slice`,
  which take the activations of everything under them and are not part of that measurement.

## Verified workarounds

- **Attribute a record by the unit's object path,
  never by its position or its arrival.**
  The path is the manager's own escaping of the unit name
  (every character outside `A-Z a-z 0-9` becomes `_` and two hex digits),
  and every record of one unit carries it.
  Tradeoff:
  the reader must build the escaped path,
  and a name that escapes to the same path as another name
  (which the escaping does not allow for two different unit names) would have to be told apart another way.
- **Ignore a stamp of zero,
  and read the state beside it.**
  A zero is what the manager answers for a stamp it has not written,
  and it is not an instant.
  Tradeoff:
  a listener cannot tell "not yet active" from "a name the manager does not know" by the stamp alone;
  `LoadState` and `ActiveState` in the same record say which.
- **Read the manager's field from the unit while the unit exists,
  if a value is needed rather than a transition.**
  `systemctl --user --no-ask-password show <unit> --property=ActiveEnterTimestampMonotonic` answers the same value the records carry.
  Tradeoff:
  one process per ask,
  61 ms to 149 ms between the ask and its answer in this run's `live` arm,
  which is longer than a short-lived unit lives and is why the ask has to be timed.
- **Read the transition,
  not the value,
  when the question is when a unit became active.**
  The activation record carries `ActiveState=active` and a stamp that equals its `InactiveExitTimestampMonotonic`
  (200 of 200 here),
  and the record of the end carries `ActiveExitTimestampMonotonic`.
  Tradeoff:
  a unit whose records were sent before the listener attached has no readable transition,
  and only the field can be asked for.

## What does not work

- **Taking the first `PropertiesChanged` for a unit as its activation.**
  It is the record of a state change before the activation and carries zeros;
  the same unit's activation records follow it.
- **Counting the records of one unit to follow its transitions.**
  Two records are sent per state change,
  one on the scope's interface and one on `org.freedesktop.systemd1.Unit`,
  and the creation record is one more;
  the three arms of one run here produced 960,
  624 and 400 records for 200 units,
  which is four or more records per unit rather than one per transition.
- **Pairing records to starts by their order in the monitor's file.**
  It is right only while every start produces records and none is missed;
  when it slips,
  the error is silent and looks like a stamp from before the start.
- **Reading `ActiveEnterTimestampMonotonic` from a name the manager has collected.**
  The manager answers a stub:
  `LoadState=not-found`,
  `ActiveState=inactive`,
  and a stamp of zero.
  A zero read as microseconds since boot is the machine's whole uptime.
- **Waiting for a short-lived unit to exist before asking about it,
  to learn its stamp.**
  The unit is created,
  made active and collected in 61 ms to 187 ms here,
  which is the same order as one `systemctl show`,
  so the ask lands before or after the unit and not during it.

## What this means for `cargo-shadow`'s sweep

The sweep does not read the broadcast.
It asks the manager one question per run,
`systemctl --user --no-ask-password show cargo-shadow-*.scope --property=Id --property=ActiveState
--property=ActiveEnterTimestampMonotonic`,
and `systemctl show` sends `GetAll` to the unit's path,
so what it reads is the field and not a signal
(`units_the_manager_loads` in `src/control_group_sweep.rs`).

So the record cannot mislead it,
and this round found nothing in the signal that could.
The zero the same field answers for a stamp the manager never wrote *did* mislead it,
which is the one defect found here:

- `listed_from` turned `since` into an age with `monotonic.checked_sub(Duration::from_micros(since))`,
  and `0` therefore read as "active since boot",
  which is longer than `SWEEP_GRACE` (10 s) for every machine that has been up for more than ten seconds;
- an active unit carrying that zero was stopped at once by the second arm,
  instead of being left as a unit whose age no clock can place,
  which is the rule the function's own doc states for a stamp the clock cannot place,
  and what the same module's fifteenth control holds for a stamp later than the clock's reading;
- the code's own comment called `18446744073709551615` the value the manager writes for a stamp it never set,
  and this manager writes `0`
  (measured;
  the property documentation says so too).

Mended in this round:
`listed_from` now drops a zero stamp before it makes an age,
so such a unit is left to the kernel's proof,
and the comment says what the manager really answers.
The control that was red before the change and green after it is
`control_group::sweep::tests::a_unit_whose_stamp_is_the_zero_the_manager_writes_is_left`,
which plants `ActiveEnterTimestampMonotonic=0` beside `ActiveState=active` and a group that never held a process.
Its red run,
quoted from the log of the run that planted the control before the change:

```text
        FAIL [   0.016s] (1/1) monochromatic-cargo-shadow control_group::sweep::tests::a_unit_whose_stamp_is_the_zero_the_manager_writes_is_left
    thread 'control_group::sweep::tests::a_unit_whose_stamp_is_the_zero_the_manager_writes_is_left' (934610) panicked at src/control_group_sweep_tests.rs:1236:5:
    assertion `left == right` failed: a unit whose stamp the manager answered as zero was stopped
      left: "cargo-shadow-stamp-zero.scope"
     right: ""
```

What the change gives up:
a leftover unit that is active with a stamp of zero stays loaded until something else stops it.
The one path in the source that can produce that state is a manager reloading while the unit becomes active,
where `unit_notify` skips the whole timestamp block,
and such a unit is one whose age nobody can place,
so leaving it is the same rule the sweep already applies to a stamp the clock cannot place.
The sweep's two arms still stop every scope the kernel proves has run,
and every active-empty scope older than the grace.

The sweep's own reading of the field was not exercised on this host:
the shipped sweep stops this account's `cargo-shadow-*.scope` units,
and other rounds were running them while this round measured,
so a real sweep here would have stopped units this round did not start.
The crate's suite holds that path,
and its controls are read out under "the tasks" in the run's report.

## Upstream filing decision

Default policy is do not file.
Nothing here is a defect of the manager,
so the six constraints are walked for the record of what was checked on 2026-12-01,
with the workspace used as it is.

1. **Is it really upstream's fault?**
   No.
   The stamp is the clock read of the call that makes the unit active,
   and the property is read at the moment the signal is sent,
   so the value cannot be older than the activation.
   The record that carries a zero is the state change before the activation,
   which is intended:
   the manager forces a queued change out before the next one "so that clients can follow the full
   state transition" (`bus_unit_send_pending_change_signal`),
   and the property documentation states that a timestamp not yet recorded on this boot is 0.
   This constraint fails,
   so there is nothing to file.
2. **Can upstream fix it?**
   Not applicable once constraint 1 fails.
   The one candidate "fix" (omit the property from the record while it is zero) would remove a documented value from a
   record whose purpose is to let clients follow the whole transition.
3. **Are they supporting this use case?**
   Yes:
   transient scopes started by `systemd-run` are first class,
   `PropertiesChanged` for units is a documented interface,
   and bus monitoring of it is what `busctl monitor` exists for.
4. **Would the repo welcome the contribution?**
   No filing is proposed,
   and the policy was read anyway:
   `docs/CONTRIBUTING.md` at `main` (11703 bytes,
   blob `f6ef4c225`,
   read 2026-12-01) welcomes contributions from everyone,
   asks an issue to name the systemd version,
   the distribution and a reproduction,
   and tracks only the two most recently released non-rc versions;
   its "Policy on the use of Large Language Models (LLMs) and AI tooling" allows AI help with the requirement
   "You are the author".
   No trust or blocklist system was found in the repository's workflows or contribution text,
   and that search was not re-run on any later day.
5. **Will they likely fix it?**
   There is nothing to fix;
   the duplicate search found no issue asking for a change here:
   `gh search issues --repo systemd/systemd "ActiveEnterTimestampMonotonic PropertiesChanged"`,
   `"ActiveEnterTimestamp stale"`,
   `"PropertiesChanged timestamp wrong"`,
   `"scope ActiveEnterTimestamp"`,
   `"PropertiesChanged timestamp"` and `"transient scope timestamp"` each answered no results on 2026-12-01,
   and `gh search prs --repo systemd/systemd "PropertiesChanged emit"` answered none.
   Recent commits touching `src/core/unit.c` (`gh api "repos/systemd/systemd/commits?path=src/core/unit.c"`,
   read 2026-12-01) are `38318cafb`,
   `7ec658732`,
   `1beb55e06`,
   `2d149cb05` and `0b700d3b8`,
   none of them about the timestamps.
6. **Has a minimal fix been prototyped?**
   None is proposed,
   because there is no defect to fix.

`.out-of-scope/` check:
no file there names systemd or this bug class (`rg --fixed-strings systemd .out-of-scope/` found nothing on 2026-12-01),
so no exemption applies.

Risk to the poster:
this file makes no recommendation to file.
Filing anywhere is the poster's decision,
and a filing would put a real account in front of strangers,
where a maintainer can read a report as low effort even when it carries a reproduction and a source trace.

Decision:
do not file,
and no draft issue is kept.
