# What one question about the manager's version costs

**Unapproved and non-final.**
Measured on 2026-11-30 on this workstation,
in this package's worktree,
by the round that added the manager-version gate to the route discovery
(`fix/cargo-shadow-cli-the-sweep-reads-a-units-age-on-one-clock-has-a-bound-of-its-own-and-the-deadline-it-sets-is-held-by-a-control`).

What it measured is gone:
the version question was removed on 2026-12-01,
in the round that made a manager's refusal of the scope's deadline the thing a run reads
(`doc/the-discovery-of-a-route-timed-2026-12-01.md` holds what that did to the discovery's cost).
This page stays as the record of what the question cost while it existed.

The question was the one the gate asked:
`systemctl --user --no-ask-password show --property=Version`.
The control arm is the question the discovery already asked before this round:
`systemctl --user --no-ask-password show app.slice --property=ControlGroup --property=Job`.

## How it was taken

Twenty rounds,
alternated in the same scope,
one call of each arm per round,
each call timed with `date +%s%N` around it,
so both arms met the same host state.
The scope was `systemd-run --user --scope --slice=agent-work.slice`,
with `CPUQuota=100%`,
`MemoryMax=2G`,
`TasksMax=256`,
`IOWeight=1` and `RuntimeMaxSec=300`.
Both arms started `systemctl` from `PATH`,
which in a run points at the driver's stand-in that passes the call on unchanged,
so each reading carries that stand-in's own work as well as `systemctl`'s.

The table is `the-manager-version-question-timed-2026-11-30.tsv` beside this file.

## What it reads

Twenty rounds,
per-arm medians:

- the version question:
`83.9` ms
- the discovery's question about the slice:
`83.5` ms
- the ratio of the first to the second:
`1.00`

Per-arm ranges:
`60.0` ms to `130.2` ms and `57.1` ms to `95.8` ms.

Corrected 2026-12-01,
recomputed from the table beside this file rather than transcribed from the printed figures:
this page printed `84.4` ms,
`83.4` ms and a ratio of `1.01` where its own table holds `83.9` ms,
`83.5` ms and `1.00`,
and it printed the version arm's floor as `67.0` ms where the smallest reading of that arm is `60.0` ms.
The conclusion the page draws does not move:
the two arms cannot be told apart at this resolution.

## What it does not say

The two arms cannot be told apart at this resolution,
so what the table supports is one statement:
the extra question costs what the question the discovery already asks costs,
which makes a discovery two questions instead of one.
It is not a claim that the discovery is slower by a measured number of milliseconds,
because the arms' ranges overlap and the host's own spread is wider than their difference
(`AGENTS.md` rule `QNB`).
Both figures are of a host under other rounds' load (the load average was not recorded this time),
and the absolute times are context and not the finding (`AGENTS.md` rule `TVC`).
