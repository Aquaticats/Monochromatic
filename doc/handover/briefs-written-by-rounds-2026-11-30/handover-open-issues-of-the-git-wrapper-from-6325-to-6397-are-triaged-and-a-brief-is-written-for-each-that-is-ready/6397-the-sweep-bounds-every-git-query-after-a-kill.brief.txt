<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-a-git-query-after-a-killed-merge-answers-inside-the-fixtures-own-bound
KIND: test
ISSUES: 6397
TITLE: Every Git query the fault-trace sweep makes after a kill answers inside the fixture's bound, and the sweep's own end is not the bound's.
CPU: 400
MEMORY: 24G
QUOTE: doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md :: This document's cause N changes the wait for the commit service's after-commit work, and that control never calls it:
QUOTE: doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md :: It is not a requirement on the wrapper: no wrapped command has to finish within 5 seconds.
QUOTE: AGENTS.md :: A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise; report the measured cause, never host load.
REPORT: whether the failure held and what you ran; what the repository a killed merge leaves makes a later Git query do, from the lines; the bound you chose and why; the plant and its red run; each Git query the sweep makes and the bound it now carries; each task you ran and what it answered; what you did not verify, and why.
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
One family of its controls,
the fault-trace sweep,
runs the wrapper under `strace` with a system call injected to kill it at the n-th occurrence,
then asks whether the next command leaves the repository recoverable.
A sweep does that for every occurrence of one call,
which is dozens of wrapper runs in one control.

The control is `a_merge_killed_at_each_pwrite64_leaves_a_recoverable_checkout`,
at `package/git-policy/cli/src/native/binary/binary_fault_trace_tests.rs:1295`,
and the sweep behind it is `sweep_wrapper_kill` at `:1068`,
which asks `merge_flow` (`:1268`) for the calls and the recovery check.
The recovery check is `merge_recovered` (`:1161`):
it runs `status --porcelain=v1`,
then one query through `super::commit::git_text`:

```text
    let merges: String =
        super::commit::git_text(fixture, repo, &["rev-list", "--count", "--merges", "HEAD"]);
```

`git_text` (`binary_commit_tests.rs:112`) runs real Git through `git`,
which runs it under `NATIVE_GIT_BOUND_SECONDS`,
the fixture's own bound of sixty seconds (`package/git-policy/cli/src/native/testing/fixture_git_query_bounds.rs:30`,
whose comment says sixty is more than ten times the longest disk stall one `fsync` of a trivial command showed on this host).

The control failed in one whole container gate on 2026-11-23 (run `native-uN7Nqs`),
after 78.850 s,
in a gate whose summary read `9917 tests run: 9913 passed (13 slow), 4 failed, 36 skipped`;
and its line was

```text
native Git /usr/bin/timeout --signal=KILL 60 /usr/bin/git rev-list --count --merges HEAD ... was ended at its 60 s bound: the control was waiting for Git to answer
```

which is the issue's kept text (issue 6397).
The other three failures of that gate were the two the gate's record names as cause H and a commit-timing control fixed on `main` by `86791c9164`.
The one run of this control alone was its skip path,
on a host without `strace`.
The gate's record,
`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
already places this control beside its causes G and N and says of it:
"This document's cause N changes the wait for the commit service's after-commit work,
and that control never calls it:"
So the merge-wait cause is excluded and nothing else in the record names why.

The project's rule for a control that passes alone and fails in its suite is `AGENTS.md` `SUF`:
"A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
report the measured cause,
never host load."

## Your task

One thing:
a Git query this sweep makes after a kill answers inside the bound the fixture gives it,
and the end of the sweep is not the bound's end.
Find first what a repository a killed merge leaves makes a later short query do,
and what the sweep itself costs,
before you change a bound:
a bound raised to where the gate no longer notices the cost is not this task.

## What the build has to meet

1. **The mechanism,
   from the lines and from a probe.**
   What state a kill at a `pwrite64` of the merge leaves in `merge_isolated/`,
   the index,
   the object database and the merge's own records,
   with the lines that read it;
   and what each of them can make `rev-list` wait on.
   A probe that leaves the same state,
   one tree and one query,
   with the query's own elapsed time printed,
   answers whether a killed merge is what slows the query or whether the tree grew.
2. **The bound this control needs.**
   The control's own bound is not the product's,
   and the fixture's record says what the sixty is for:
   "It is not a requirement on the wrapper:
   no wrapped command has to finish within 5 seconds."
   Decide the bound from a measurement over this control's own queries across the sweep,
   say how many queries the sweep makes and what each took,
   and keep the fixture's shared bound wherever a query does not need its own.
3. **The plant,
   red first.**
   A plant that makes the query past the bound on demand and with no load,
   the control red under it with the message quoted,
   and green after the change (`AGENTS.md` `GFP`:
   "A guard test proves nothing until shown to fail:
   commit it,
   remove the guard,
   rebuild,
   run,
   restore;
   restoring discards uncommitted work on that file.").
4. **The sweep's own length.**
   The failure took 78.850 s,
   and the sweep runs one wrapper per occurrence of the call.
   Say how long the sweep takes with the bound in place,
   how many runs it makes,
   and whether the 78.850 s is the sweep's own length with only its last query over the bound;
   if the sweep is long enough that nextest's slow-test handling reaches it,
   say so and what you did about it.
5. **The other nine sweeps of the same shape.**
   `MERGE_KILL_CALLS` (`:1253`) carries ten calls,
   and `merge_flow` is one of several flows with their own recovery checks.
   Say which other recovery checks make a Git query under the shared bound,
   and either hold them with the same change or say from the lines why they cannot meet it.
6. **What a person sees.**
   Nothing of this is a person's line.
   Say what the control's failure message now names when a query does run past its bound,
   and quote it.
7. **The gate record.**
   Add what you found to `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md` as a cause of its own,
   headed by what it covers and the clock's time,
   in the shape that file's other causes use,
   with the control that holds it.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both before your first change.

**The tasks to run once,
after the last change**:
`mise run //package/git-policy/cli:native:clippy`,
and `mise run //package/git-policy/cli:native:clippy:test-only-switches` where a line you wrote is behind that switch,
and
`mise run //package/git-policy/cli:native:test:binary:host -- fault_trace::a_merge_killed_at_each_pwrite64` and any other control you move.
This control needs `strace`,
and the tasks that provide it are the ones the fixture's own comment names;
a run without it takes the control's skip path and prints one line naming itself.
A round runs no whole container gate (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"A round runs no whole container gate").

## What the report must say

Whether the failure stands and what you ran;
the state a killed merge leaves and what it can make a short query wait on;
what the probe measured;
the bound you chose and the measurements it rests on;
the plant,
quoted red;
each recovery check that makes a query,
and its bound;
the sweep's length and its run count;
what the control's failure message says now;
the part you added to the gate's record;
each task you ran and what it answered;
what you did not run,
and why.
Every claim about behaviour says what it rests on:
a real invocation,
the producer's source,
or a stand-in.
