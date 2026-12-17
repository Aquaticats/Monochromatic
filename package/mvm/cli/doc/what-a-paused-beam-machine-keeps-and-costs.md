# What a paused Beam machine keeps and what it costs

Status:
unapproved and non-final.
A Pi run wrote this on 2026-12-16T21:30:00-05:00,
and its report cites no owner acceptance.
What is done:
every Beam machine `mvm` makes now carries `--idle-action pause`,
`--auto-resume` and an idle limit of fifteen minutes,
so an idle machine pauses with its memory,
releases compute,
wakes by itself for the next `mvm exec`,
`mvm push` and `mvm pull`,
and is removed whole by `mvm destroy`.
What is checked:
real `beam` invocations against a 1 vCPU,
1 GiB spot machine of the round's
`qb` prefix with `beam-client` 0.2.245,
the installed `beam-client` source,
Beam's Lifecycle page and price page read on 2026-12-16,
and the package's built tests and lints.
What is open:
whether a later Beam release bills the planned storage price for a paused
machine,
and how a machine behaves when its connection is gone for longer than the idle limit.

## What the machine did while idle (2026-12-16T20:45:00-05:00)

A 1 vCPU,
1 GiB spot machine made with
`beam vm new --cpu 1 --memory 1024 --cpu-tier spot --no-desktop --no-ssh --ttl 60
--idle-action pause --auto-resume` answered in 3.4 s with
`spec.idle_timeout: 60`,
`spec.idle_action: "pause"` and `spec.auto_resume: true`.
A machine `mvm --backend beam create` made carried the same three values,
with the idle limit `mvm` asked for.

The idle clock runs from the last use:
an idle machine paused 63.6 s after an exec command ended at `--ttl 60`,
another run found it paused 104.1 s after the last read at `--ttl 60`,
and it paused 17.9 s after an exec command ended at `--ttl 10`.
The pause transition itself showed `pausing` briefly before `paused`.

`beam vm list` and `beam vm get` neither woke a machine nor counted as use:
three paused machines stayed `paused` through `mvm --backend beam list`,
and a paused machine stayed `paused` through every status read.
A Python process inside the guest that rewrote a state file every second did not
count as use either:
the machine paused 61.1 s after the last exec command ended at `--ttl 60`,
while that process was still running inside the guest.

## What counts as use (2026-12-16T20:50:00-05:00)

`mvm exec`,
`mvm push` and `mvm pull` run `beam vm exec --json`.
In the installed `beam-client` 0.2.245,
the exec command's JSON branch wraps the
guest command in `keep_alive` (`beta9/abstractions/vm/__init__.py:866`),
which sends a touch every `ttl / 3` seconds (`:880`)
with a 3 s timeout on each touch (`:888`),
and reconnects through `_sandbox` (`:827`),
which sends `wake` (`:836`) when the machine is not running and its spec carries
`auto_resume`.
So a foreground command run through `mvm` holds an activity lease for its whole
length,
even when it prints nothing.

A command that prints nothing for ten minutes through `mvm --backend beam exec`
was measured at the idle limits below:

- `--ttl 2`:
  a 90 s silent command paused the machine at 3.2 s into the command
  and the client exited 1.
- `--ttl 3`:
  a 90 s silent command paused the machine at 3.9 s into the command
  and the client exited 1.
- `--ttl 4`:
  a 90 s silent command held,
  and a ten-minute silent command held
  through 195 status reads in 606.8 s and exited 0.
- `--ttl 5`:
  a 90 s silent command held,
  and a ten-minute silent command held
  through 202 status reads in 608.5 s and exited 0.
- `--ttl 10`:
  a 120 s silent command held through 52 status reads in 124.2 s and
  exited 0.

Each ten-minute run started from a paused machine:
the first status read before the wake completed still said `paused`,
and every later read said `running`.

Four seconds is the shortest whole second that held the ten-minute silent command above,
and `mvm` does not take it.
Its heartbeat interval `ttl / 3` is 1.33 s against the 0.9 s to 1.5 s steady
control-plane round trip measured on `beam vm get`,
so a touch stalled longer than about 2.7 s would pause the machine and fail the command,
as a silent command was paused and failed at two and three seconds.
A program started in the background of the guest holds no lease,
so a short limit freezes it as well.

Since 2026-12-16T16:50:16-05:00 the default is fifteen minutes.
The owner decided that day:
"Protection:
prefer allow when something useful has to be blocked too."
An idle machine costs a quarter of an hour at most before it pauses,
where the limit before this page was twelve hours.

## What a wake kept and how long it took (2026-12-16T20:50:00-05:00)

A paused machine woke with its memory,
its disk and its running process:
after a pause held 45 s,
`sha256sum --check` over a build folder of a hundred files,
a 32 MiB random file,
a symlink and a mode-755 script reported every checksum intact,
the symlink still pointed at its target,
the script still had mode 755,
and the running Python process kept process id 832.
That process's counter advanced by 101 while the guest clock advanced 151 s,
so it was frozen for the 45 s pause and continued from its saved memory.

Waking took a fraction of a second beyond a running machine:
in three interleaved trials of `beam vm exec --json ... sh -c true`,
a command from paused took 2.6 s to 3.1 s and the running control took 2.1 s to
2.5 s,
and the manual pause itself took 1.1 s to 5.9 s.
A command run from paused through `mvm` took 2.6 s to 4.2 s in one-shot probes,
and the two ten-minute runs added 6.8 s and 8.5 s over their 600 s sleep,
including client startup and the wake.

The next `mvm` command woke a paused machine by itself:

- `mvm --backend beam exec`:
  exit 0,
  3.6 s from paused,
  machine `running` after.
- `mvm --backend beam push`:
  exit 0,
  2.7 s from paused,
  machine `running` after.
- `mvm --backend beam pull`:
  exit 0,
  5.9 s from paused,
  bytes matched the pushed
  file,
  machine `running` after.

`mvm --backend beam list` printed a paused machine as `paused` and left it
paused.
`mvm --backend beam destroy` removed a paused machine in 7.7 s,
two listing reads found it gone,
and neither the machine nor a machine folder on the host was left.

## What a paused machine costs (2026-12-16T21:25:00-05:00)

Beam's price page read on 2026-12-16 says:

- "Virtual Machines:
  Persistent Linux VMs for agents.
  Billed per second while
  running,
  with no compute charges while stopped."
- "Paused and stopped VMs have no compute charge."
- "Concurrent vCPUs is the total CPU running at once across VMs,
  sandboxes,
  and serverless apps,
  not a count of containers.
  ... Paused and stopped VMs don't
  count."
- "Storage is not billed yet.
  Planned:
  $0.0001 per GB-hour of data stored,
  with no free allowance.
  Planned billing covers retained VM disk,
  volume,
  and snapshot data,
  including while compute is stopped".

So a paused machine costs no compute now,
and a running idle machine still pays its hourly tier rate while it waits for
the idle limit.

## What `mvm` does with this (2026-12-16T21:30:00-05:00)

`package/mvm/cli/src/backend/beam/create.ts` passes `--idle-action pause` and
`--auto-resume` beside `--ttl` on every create,
with `DEFAULT_TTL_SECONDS = 900` in
`package/mvm/cli/src/backend/beam/config.ts` and
`MVM_BEAM_TTL_SECONDS` overriding it.
`beam vm exec` wakes a paused machine on its own while that machine carries
`auto_resume`,
so `mvm exec`,
`mvm push` and `mvm pull` need no separate start call,
and `mvm destroy` removes a paused machine whole as it does a running one.
