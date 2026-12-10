# What a nested scope's clean-up waits on, measured 2026-12-10

**Unapproved and non-final.**
The owner declares completion.

This measurement answers the second part of issue 6650:
what each step of
`control_group_stop::report_tests::a_member_in_a_group_below_the_scope_is_named_where_it_stands_and_as_one_that_may_still_write`
waits on,
how long each step took on this workstation as found,
and whether a kernel or manager event can replace the waits that are bounded polls.
The raw rows of both arms are in `what-a-nested-scopes-clean-up-waits-on-measured-2026-12-10.tsv`,
beside this file.

## How each step was timed

The test was run one at a time through `cargo nextest run --release --no-capture`,
in a capped `systemd-run --user --scope` of this run,
with no synthetic load on the host (`AGENTS.md` rule `NLG`).
A temporary `Instant::elapsed()` line printed after each step,
the same instrumentation in both arms,
so the two arms are comparable step for step.
The instrumentation was reverted before the change was committed.

The steps are the ones the test itself names:
`compile_fixture` writes and compiles the C fixture with `cc`;
`output_within` runs the fixture through the bounded runner,
and the failpoint `ContainmentStopStuck` makes the stop report at once,
so this step is the run's start and its stop's own report;
`empty_the_nested_group` writes `cgroup.kill` on the scope and waits for the group below it to list no process;
`remove_dir_nested` removes that group's directory,
retrying while the kernel refuses;
`retire` asks the user manager to stop the scope's unit,
which in the as-found arm also discovers the host's route inside the timed step;
`scope_gone` waits for the scope's own directory to go;
and `the_whole_test` is the runner's own figure for the test body.

## What the two arms measured

As found,
eight runs:

- `compile_fixture` took 29.7 ms to 45.2 ms;
- `output_within` took 112.6 ms to 135.4 ms;
- `empty_the_nested_group` took 0.015 ms to 0.039 ms;
- `remove_dir_nested` took 0.024 ms to 0.038 ms;
- `retire` took 101.8 ms to 132.6 ms;
- `scope_gone` took 0.005 ms to 0.024 ms;
- `the_whole_test` took 307 ms to 355 ms.

After the change,
ten runs:

- `compile_fixture` took 29.0 ms to 52.2 ms;
- `output_within` took 114.0 ms to 126.1 ms;
- `empty_the_nested_group` took 0.016 ms to 0.027 ms;
- `remove_dir_nested` took 0.020 ms to 0.041 ms;
- `retire` took 50.8 ms to 56.1 ms;
- `scope_gone` took 0.006 ms to 0.011 ms;
- `the_whole_test` took 307 ms to 337 ms.

The fall of `retire` from about 102 ms to 50 ms is not a saving:
the as-found step discovered the host's route inside it,
and the change resolves the route once before the step,
so both arms pay one discovery per clean-up.
Every other step stayed inside its as-found range,
and the whole test did too,
which is what the two arms were run for.

Every step that ends in a wait ended at its first look in every run of both arms:
the group below the scope was already empty when `empty_the_nested_group` first read it,
the kernel took the removal at the first attempt,
and the scope's directory was gone 5 µs to 24 µs after the manager's question returned.
None of the three twenty-second bounds was ever spent by a healthy run.

## A group that empties wakes a poll, a group taken away does not

Two probes on this host asked whether `cgroup.events` can replace the bounded polls.

A nested group whose only member exits wakes a `poll` for `POLLPRI` on its own `cgroup.events`:
the poll began,
a `sleep 0.15` was the group's only member,
and the poll returned `POLLPRI` after 143.284 ms,
which is the member's end.
A poll with nothing happening returned at its own timeout of 50 ms,
so a bound stays a bound.

A group removed while a poll watches its `cgroup.events` wakes nothing:
the probe removed the group 50 ms into a three-second poll,
and the poll returned only at its own 3002.854 ms timeout.
The read of the removed group's `cgroup.events` after that answered `ENODEV`,
which is the state issue 6650 met when its control failed at 20.177 s.

So an event wait cannot replace these waits:
the state that used to fail,
a group the kernel takes away,
raises no event at all,
and a wait that trusted the event alone would sit out its whole bound on exactly that case.
What the change does instead is keep the bounded wait,
size it from the measurement above,
and make every one of the three name the state it found when its bound passes,
including the group's own `cgroup.events` and `cgroup.procs` and the manager's own words about the unit.

Both probes are Python over the same files a run reads,
so a later reader can repeat them without a control-group fixture,
and each ran under the same capped `systemd-run --user --scope` as the measurements.
The first asks whether a nested group's own `cgroup.events` wakes a poll when its member exits:

```python
# What: proves the kernel wakes a poll() on a nested group's own cgroup.events when it empties.
import os, select, subprocess, time
v2 = [line for line in open('/proc/self/cgroup').read().splitlines() if line.startswith('0::')][0][3:]
group = f'/sys/fs/cgroup{v2}/probe-nested'
os.makedirs(group, exist_ok=True)
events = os.open(os.path.join(group, 'cgroup.events'), os.O_RDONLY)
child = subprocess.Popen(['sleep', '0.15'])
with open(os.path.join(group, 'cgroup.procs'), 'w') as out:
    out.write(f'{child.pid}\n')
poll = select.poll()
poll.register(events, select.POLLPRI)
started = time.monotonic()
ready = poll.poll(5000)
print('woke after ms', round((time.monotonic() - started) * 1000.0, 3), 'revents', ready)
print('after', os.pread(events, 128, 0).decode().replace('\n', ' '))
child.wait()
os.close(events)
os.rmdir(group)
```

The second asks what a poll does when the group is taken away while it watches,
which is the state issue 6650 met:

```python
# What: asks whether removing a group's directory wakes a poll already watching its cgroup.events.
import os, select, threading, time
v2 = [line for line in open('/proc/self/cgroup').read().splitlines() if line.startswith('0::')][0][3:]
group = f'/sys/fs/cgroup{v2}/probe-removal'
os.makedirs(group, exist_ok=True)
events = os.open(os.path.join(group, 'cgroup.events'), os.O_RDONLY)
def remove_soon():
    time.sleep(0.05)
    os.rmdir(group)
threading.Thread(target=remove_soon).start()
poll = select.poll()
poll.register(events, select.POLLPRI)
started = time.monotonic()
ready = poll.poll(3000)
print('woke after ms', round((time.monotonic() - started) * 1000.0, 3), 'revents', ready)
try:
    print('read after the removal:', os.pread(events, 128, 0).decode().replace('\n', ' '))
except OSError as error:
    print('read after the removal failed:', error)
os.close(events)
```
