# What a route discovery costs, before and after the version question was removed

**Unapproved and non-final.**
Measured on 2026-12-01 on this workstation,
by the round that removed the manager-version gate
(`fix/cargo-shadow-cli-a-manager-that-refuses-the-scopes-deadline-is-learned-from-its-refusal-and-no-run-asks-its-version`).

The measurement answers one question:
what one process pays for discovering its route when the discovery asks the manager its version,
and what it pays when the refusal of the scope's deadline is read instead.
The two arms differ in that one thing and in nothing else.
The before arm is `origin/main` at the commit `47676aee56`,
which the main branch held when that arm was made,
and whose `detect_route` asks `systemctl --user --no-ask-password show --property=Version`.
The after arm is this branch,
whose `detect_route` asks nothing about the version.
The two arms' discovery code is the same apart from that question:
`git diff --stat` between the before arm and this round's base names only three files,
all of them under `src/shadow_identity`,
none of them on the discovery path,
and the gate's removal is the whole of what this round changed there.

## How it was taken

Twenty rounds after three warm-up rounds,
one discovery in each arm per round,
alternated in that order inside one scope,
so both arms met the same host state.
The before arm was a `git worktree add --detach origin/main` of this repository,
with its own build warm before the first round.
The scope was `systemd-run --user --scope --slice=agent-work.slice`,
with `CPUQuota=150%`,
`MemoryMax=6G`,
`TasksMax=512`,
`IOWeight=1` and `RuntimeMaxSec=2400`.

One discovery is one run of `cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope`,
which calls `delegated_route()` once and prints the slice it found.
So the reading is a whole discovery and not one call of it.
That run is the question about the slice,
the reading of the cgroup v2 mount,
the slice's directory and its `cgroup.kill`,
the limits of the caller's groups,
and the question about the version in the before arm alone.
The reading is the duration `nextest` reports for the test,
which is that test's own wall clock.
The command of each arm was the same,
run from that arm's `package/cargo-shadow/cli`:

```sh
# in <arm>/package/cargo-shadow/cli
mise exec -- cargo nextest run --no-fail-fast \
  -E 'test(=cgroup_probe_tests::probe_0_the_host_can_give_the_tests_a_delegated_scope)'
```

The table is `the-discovery-of-a-route-timed-2026-12-01.tsv` beside this file.
It holds one row per round,
and one reading per arm in microseconds.

## What it reads

Twenty rounds,
per-arm medians:

- the discovery that asks the version:
`127.0` ms
- the discovery that reads the refusal instead:
`66.0` ms
- the ratio of the first to the second:
`1.92`

Per-arm ranges:
`116` ms to `154` ms and `60` ms to `75` ms.
Every one of the twenty rounds read slower in the before arm.
The ratio of the two readings of one round ranged from `1.69` to `2.33`,
with a median of `1.94`.
So the difference is wider than the spread between rounds.

## What it does not say

It does not say the version question costs `61` ms anywhere but here.
That figure is what the discovery paid for it on this host on this day,
under the load this workstation carried then (`AGENTS.md` rule `TVC`).
The earlier page timed two `systemctl` calls alone,
and put both near `83` ms;
its table and its reading are in `doc/the-manager-version-question-measured-2026-11-30.md`.
A whole discovery that asks one question reads `66` ms today.
So those two readings are of different things,
and neither is added to or subtracted from the other here.

It does not say the after arm asks nothing.
It asks the manager where the slice is,
as every discovery did before the gate existed,
and it starts no program to learn what the manager takes.
A run on a manager whose scopes take no `RuntimeMaxSec=` pays one refused start per process,
once,
and then runs in a process group of its own
(`README.md`,
"A killed wrapper's cargo").
