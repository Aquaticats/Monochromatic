# What the mark a scope start writes costs

**Unapproved and non-final.**
Measured on 2026-12-01 on this workstation,
in this package's worktree,
by the round that made a second run of a command rest on a mark its own start writes
(`fix/cargo-shadow-cli-a-command-runs-a-second-time-only-when-its-first-start-is-shown-not-to-have-run-it`).

The mark is one byte written on a pipe the command never holds,
by a shell this tool puts between the scope launcher and the command
(`src/scope_start_mark.rs`).
The shell writes the byte,
closes the descriptor,
and replaces itself with the command,
so every scope start now runs one more program than it did.
This page is the record of what that program costs.

## How it was taken

Two measurements,
both in one scope started with
`systemd-run --user --scope --slice=agent-work.slice`,
`MemoryMax=2G`,
`CPUQuota=200%`,
`TasksMax=256`,
`IOWeight=1` and `RuntimeMaxSec`,
on a host with two processors.

The first is the whole start a run pays:
a round started three scopes,
two with the launcher line a run makes today (`systemd-run` and then `/bin/true`) and one with the marker in it
(`systemd-run`,
then `/bin/sh -c '<the marker's line>' sh /bin/true`),
25 rounds,
each round timed with `process.hrtime.bigint()` around the call.
The two control starts of a round are the same line twice,
so their ratio is the spread of unchanged input.

The second is the marker alone,
with no manager in it:
a round ran `/bin/true`,
again `/bin/true`,
and then the marker in front of `/bin/true`,
40 rounds,
the descriptor opened by the parent in both arms so its cost is in both.

The rounds are `rounds.tsv` and `rounds-of-the-marker-alone.tsv` beside this file,
and the summaries are `summary.txt` and `summary-of-the-marker-alone.txt`.

## What it reads

The whole start is about 89 ms today and about 95 ms with the marker in it,
a ratio of 1.063 by median:

- today,
  first start of the round:
  median 89.129 ms
- today,
  second start of the round:
  median 89.110 ms
- with the marker:
  median 94.750 ms

That ratio is not a finding on its own,
because the unchanged control moves more than it:
the same line twice in one round has a median ratio of 1.000 and a range of 0.783 to 1.287,
and the marked arm's range is 0.604 to 1.507.
The per-round difference is no better:
the control arm's own median difference is 3.132 ms (range -25.188 to 20.853),
and the marked arm's is 2.038 ms (range -56.421 to 37.154).
So the extra program is below what 25 interleaved rounds of a manager start can resolve on this host.

The marker alone is resolvable,
and small:

- `/bin/true` alone:
  median 2.284 ms
- the marker before `/bin/true`:
  median 3.294 ms
- ratio by median:
  1.384,
  with the unchanged arm's own median ratio 1.036
  (its range 0.649 to 1.800,
  the marked arm's 0.892 to 2.207)
- the median difference is 0.773 ms,
  against the control arm's own 0.084 ms

So the common case pays about 1.0 ms more per scope start,
which is 1.1 percent of the 89 ms start measured above,
and the mark itself is what the second table times.

## What it does not say

The first table is the start of a manager that did nothing but make the scope and run `/bin/true`,
which is not a cargo call:
a real command's own work dwarfs both numbers,
and the second table is where the added cost is attributable.
Both were taken on a host with two processors and other sessions on it
(`NQH`,
`NHR`),
so the ranges are wide and only the medians are used.
