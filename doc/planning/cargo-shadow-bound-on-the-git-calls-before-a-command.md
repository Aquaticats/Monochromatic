# What `cargo-shadow` should do when its Git calls before a command pass their bound

**Unapproved and non-final.**
This is a proposal for the project owner to decide from.
It answers [issue 6555][issue],
changes no code,
no test and no SPEC,
and declares nothing complete:
the owner declares completion.

It was written on 2026-11-27T03:52:11-05:00 by an agent in the Pi harness,
which named its model `writer`,
in the worktree of the branch
whose name is `docs/planning-issue-6555-proposal-for-the-bound-on-git-calls-before-a-cargo-command`.
It was revised on 2026-11-29T07:18:00-05:00 by a second agent of the same harness,
which took it against a gate read of 2026-11-29,
and that read was a second pass by a reader of the same vendor as the coordinating session
and is therefore not an independent review.
That read's working folder expires a day after its last change,
so what it found that still bears on the decision is carried into this page,
in the reader's own words where the words are the reader's,
under "What the gate read of 2026-11-29 found".
A third run,
of 2026-11-29T19:06:58-05:00 in the same harness,
marked the work items that were built and in which commit,
under "What is work,
not a question".
It changed no question and no figure.

Every claim here says what it rests on:
a source line in this worktree at `1f09fcc519`,
a record of this repository,
or a measurement under "What was measured".
Every `path:line` this page cites was resolved in this worktree by a script,
and every sentence quoted from a record was found in that record by another script.
A count was given by a command this page names.

## The order these questions go in

Four questions are left,
and they are not answerable at once.

**Question 1 comes first.**
It is the wrapper's share:
each of the four reads before a command starts the repository's Git wrapper,
and on 2026-11-29 that wrapper's own work was most of each call:
76.5 ms to 77.5 ms of an 85.5 ms lockfile read and 32.3 ms to 43.3 ms of a 50.3 ms base read,
against Git's own 8 ms to 9 ms and 7 ms to 18 ms in the 2026-11-04 record.
Until the owner says whether that work belongs inside `cargo-shadow`'s bound,
a size,
a meter or a refusal policy would be sized around work that a wrapper change could delete.

**Question 2 follows Question 1.**
It is what ends a call.
Its options disagree about what counts as work,
and the wrapper has one wait no quiet window can see:
the owed copy of a worktree's ignored state,
which may run for up to six minutes.
A bound chosen without that answer would be chosen against an unknown wait.

**Question 3 follows Question 2.**
It is what a stop leads to.
If no working call is ended,
then a stop means one that showed no work or passed its ceiling,
and the question becomes whether such a call should refuse the command.
Answered before Question 2,
it would have to cover stops that Question 2 may remove.

**Question 4 can wait.**
It is a cache of base lockfiles.
On the path the recorded stops took,
the shim reads one lockfile and only on a fresh pass,
so a cache saves at most one `git show` there and touches none of the 44 base-read stops.
Nothing else on this page depends on its answer.

Two things follow from answers above without being asked:
what the third Git call,
`git check-ignore`,
does,
and who removes a cache if Question 4 allows one.
Both are named under "What is work,
not a question".

## What changed since 2026-11-27

Checked on 2026-11-29 against `main` as this worktree holds it at `1f09fcc519`,
merge by merge over `git log --first-parent 3faca46032..HEAD -- package/cargo-shadow`,
and by reading each file this page cites.

### The part that did not move

None of the strategies below has landed,
and no commit mentions issue 6555 except the proposal and its merge.
`GIT_CALL_SECONDS` is still 60 (`package/cargo-shadow/cli/src/git_refs_environment.rs:103`),
the timed-out text is unchanged (`package/cargo-shadow/cli/src/bounded_run/bound_and_error.rs:146`),
and the four reads sit where they sat:
`git check-ignore` (`package/cargo-shadow/cli/src/shadow_step.rs:557`),
`git cat-file --batch-check` (`package/cargo-shadow/cli/src/git_base_resolution.rs:423`),
`git show` (`package/cargo-shadow/cli/src/git_base.rs:166`) and
`git var GIT_CONFIG_SYSTEM` (`package/cargo-shadow/cli/src/git_system_config_lookup.rs:260`).

### Merge by merge, what bears on this page

- `c59a4f5fd5` (2026-11-27T09:25:54-05:00),
  commit `a7150baede`,
  closes issue 6528:
  a stop that cannot show its processes gone now reports how long it waited and each member's state,
  which is a new `RunError::NotQuiescent` carrying a shortfall.
  It changes no strategy,
  and the statement that a timed-out stop says nothing about what the call was doing stands.
- `5daa8810b9`,
  `6de3eee877` and `d0b821414c`,
  releases `581f7754a8` and `c53db2c4d1` (alpha.12 and alpha.13):
  a run's scope unit is retired when the run ends,
  in new files
  `package/cargo-shadow/cli/src/bounded_run_end.rs` and `package/cargo-shadow/cli/src/control_group_retire.rs`,
  under a retire bound of five seconds.
  Every contained call now has an end step this page counts in one round trip and the old per-call cost model did not.
  No strategy changes shape.
- `aa7b4eb927` and `e595486ec8`,
  releases `4338272860`,
  `2ff68958b1` and `baa801f43a` (alpha.16 to alpha.18):
  the route question rides through a user manager restart and is asked once where no manager can be reached.
  It moved neither bound.
- alpha.19,
  release `59c82e9c5f`,
  merging `b1529e79e1` and `5cdc551979`,
  commits `304833d29d` and `aa88f6fbc5`:
  the one change to what a stopped call does.
  A route discovery that finds a job queued on the slice now stops the call before it runs,
  with `RunError::RouteRefused` (`package/cargo-shadow/cli/src/bounded_run_containment.rs:409`),
  where before the same state ran the call on a bare process group after one notice.
  That text becomes a refusal and the shim prints that the command was not run,
  so this page gains a third stop and Question 3 covers it,
  and no answer to Question 2 can promise that a larger number removes every stop.
- alpha.20,
  release `fe5609fd05` with merge `035f83bbfd`:
  a failed start beside a queued job leaves no route,
  which narrows when the refusal of alpha.19 applies.
- `874699d5a3`,
  `d3e91c5c63`,
  `10ee7911bd` (closes issue 6676) and `43456971c7`,
  releases alpha.20 to alpha.23:
  `lean` was reworked to read every dependency file of a tree before removing the tree.
  It removes build folders and records,
  and nothing it does reaches `.cache/cargo-shadow/`,
  so the old question's "may `lean` prune it by the same rules" still names nothing that exists.
- `7e215a38c2`,
  issue 6609,
  made the identity rule of the four shadow crates' copies agree again:
  it is the recorded cost of a second copy of the wrapper's meter,
  which is what the meter strategy would need.
- `7330e36f03` turned the `systemd-run` expansion off at every call site:
  the scope start is unaffected.
- The daily lock commit,
  the merge commits and the checks of 2026-11-29 touch neither the package's Git calls nor its bound.

### What is no longer true, or no longer unknown

- **The reason the files decline here is known**:
  the repository's configuration sets `extensions.worktreeConfig`,
  `git config --show-origin --get-regexp '^(include|includeif|extensions)\.'` answers
  `extensions.worktreeconfig true` from the common `.git/config`,
  and the reader refuses any `extensions.*` variable
  (`package/cargo-shadow/cli/src/git_settings.rs:245`).
  A test pins it (`package/cargo-shadow/cli/src/git_differential_tests.rs:471`),
  and a committed record says the repository has had it since 2026-11-01
  (`doc/planning/cli-git-btrfs-worktree.md:211`).
  So the base read is on every command here,
  not only on the layouts the reader cannot parse.
- **The counts belong to two different commands**:
  the 39 `git show` starts of 2026-11-27 came from `cargo-shadow install --dry-run`,
  which hands the install every locked crate directory of the tree
  (`package/cargo-shadow/cli/src/commands.rs:481`,
  `package/cargo-shadow/cli/src/commands.rs:519`),
  while a shimmed `cargo check` hands it one
  (`package/cargo-shadow/cli/src/install_step.rs:539`,
  `package/cargo-shadow/cli/src/install_step.rs:564`).
  The tree held 39 tracked lockfiles at `3faca46032` and holds 40 at `1f09fcc519`
  (`git ls-tree --name-only -r <commit> | grep --count 'Cargo.lock$'`).
- **A stop is not always a timeout**:
  a refused route stops the command before it runs,
  with words of its own and a bound of its own,
  since alpha.19.
- **The wrapper's version moved**:
  the page named 0.6.1-alpha.44;
  the installed wrapper answers `0.6.1-alpha.55, shadowing git at /usr/bin/git`
  and the source in this worktree is 0.6.1-alpha.56.
  The installed `cargo-shadow` answers 0.1.5-alpha.23,
  which is the version in the tree.
- **The round folders of 2026-11-26 still exist** on 2026-11-29,
  so the counts below were counted again from them and are not a one-time reading.
- **The `git --version` arm is not a control for these reads**:
  `--version`,
  `-v`,
  `--help` and `-h` take the wrapper's announced-query path
  (`package/git-policy/cli/src/native/invocation/entry.rs:362`),
  and in every row of 2026-11-29 it printed nothing where each read printed 28 or 29 lines
  of the wrapper's owed-copy and stage notices.

### What each change does to each strategy

- The files answering:
  unchanged,
  and the case that makes the reader decline is now named,
  which turns its work list from an unknown delta chain into one configuration file and then whatever is left.
- The cache:
  unchanged,
  and still worth at most the one fresh-pass read on the stopped path.
- The meter:
  unchanged,
  and a contained call now also ends with a retire step,
  which the meter would have to judge like any other end.
- A longer wall clock:
  unchanged,
  and the wrapper's six-minute copy is still inside it.
- Refusing the command:
  partly done for one sub-case only.
  A refused route already stops the command (`package/cargo-shadow/cli/src/shim.rs:294`),
  where a timed-out base read still adds `--locked` (`package/cargo-shadow/cli/src/shim.rs:311`).
- No bound:
  unchanged.
- The base from the environment:
  withdrawn,
  because it does not avoid a Git start.

## What the gate read of 2026-11-29 found

The reader's words are quoted,
and each finding says what this revision did with it.
Where a finding did not hold,
the line it contradicts is named.

### High

#### H1: the first-ranked option's figure came from another command

The gate read of 2026-11-29:

> Option D's headline figure comes from a command the stopped commands do not run

The gate read of 2026-11-29 also says:

> So a stopped shimmed command makes the base read,
> at most one `git show`,
> and a `git check-ignore`
> when its crate is below the root

This holds,
and it reorders the page:
the counts are stated per entry point,
the cache's benefit is restated as at most one `git show` per fresh pass,
and the completion strategies are no longer ranked against a number that belonged to `cargo-shadow install`.

#### H2: the reason the reader declines was known

The gate read of 2026-11-29:

> The reason the file reader declines here is known,
> and it puts the first Git call on every command
> in this repository

This holds.
The reason is `extensions.worktreeConfig` above,
the reader is unchanged,
and the fix that makes the files answer is now the fix the issue names rather than an option of unknown size.
What the reader would do after that file is still unmeasured,
so the page states it as the first step and not as the whole of the work.

### Medium

#### M1: the meter's basis was quoted short, and its reach overstated

The gate read of 2026-11-29:

> Option A's basis is quoted short,
> the nearest precedent is missing,
> and its reach is overstated

This holds,
on three points the page now carries:
the wrapper's rule has ceilings by the owner's own decision
(`package/git-policy/cli/SPEC.md:11346`),
the closest precedent is a read-only query with no wall-clock ceiling at all
(`package/git-policy/cli/SPEC.md:11597`),
and `git check-ignore` is outside the bounded runner,
a plain child with a two-millisecond poll that ends silently and kills only its direct child
(`package/cargo-shadow/cli/src/git_base.rs:249`).
The owner's 2026-11-12 refinement,
that progress means a minimum rate and not one byte,
is quoted where the meter is described.

#### M2: the wall clock's arithmetic was inverted

The gate read of 2026-11-29:

> Option B's con is arithmetically inverted,
> and "every part already written" is not so

This holds.
130.6 s is 2.2 times the 60 s bound and 0.44 of a five-minute bound,
so a bound of five minutes would have stopped none of the readings taken,
and the page now derives the number from a stated rule instead of asserting one.
An announcement,
a child state and the file a child is reading are not in the code,
so the strategy is priced as new procfs reading,
not as one constant.

#### M3: the refusal question folded two stops into one, and a record already decides part of it

The gate read of 2026-11-29:

> Question 5 and Option E:
> a recorded decision exists,
> two stops are folded into one,
> and "cannot be read"
> covers more than a timeout

This holds.
`doc/planning/cargo-shadow-update.md:90` records that an operational failure of the install step
warns and runs the command with `--locked`,
and `doc/planning/cargo-shadow-update.md:169` repeats it,
so the base read's today-behaviour is a recorded decision of the project
that a Question 3 answer would amend.
Question 3 now asks about each stop separately,
and the page states that `git show` ends with status 128 both for a path absent from the base
and for a fatal error,
so a refusal cannot be built before those two are told apart.

#### M4: the environment strategy's premise was false

The gate read of 2026-11-29:

> Option G's premise is false,
> and its example duplicates a line that already prints

This holds.
An explicit `CARGO_SHADOW_TRUST_BASE` goes to `resolve_commit`
(`package/cargo-shadow/cli/src/git_base_resolution.rs:626`),
which runs `git rev-parse --verify --quiet`
(`package/cargo-shadow/cli/src/git_base_resolution.rs:314`),
and `comparing lockfiles with` already prints on every path that reads the base
(`package/cargo-shadow/cli/src/shadow_step.rs:756`).
The strategy is withdrawn rather than re-ranked.

#### M5: the cache question described a mechanism the repository does not have

The gate read of 2026-11-29:

> Question 4 and Option D describe a mechanism the repository does not have

This holds.
`lean` removes build folders and records (`package/cargo-shadow/cli/README.md:1403`),
and no code under `package/cargo-shadow/cli/src/lean*.rs` names `.cache/cargo-shadow/`,
so "the same rules it prunes the rest" has no referent.
The cache question is split:
whether a store may exist,
and separately who removes it,
and the page says what key the base entry would need and why neither key the draft had is one.

#### M6: plausible alternatives were missing, and the wrapper's share had no control arm

The gate read of 2026-11-29:

> Plausible alternatives are missing,
> and the wrapper's share has no control arm of the kind the owner asked for

This holds,
and it is now the first question:
the wrapper's share is measured against Git's own work in the 2026-11-04 record,
the announced-query arm is named as no control,
and starting real Git for these reads is an option of its own.
The batched read is named under "Priced and not offered" as weighed and not worth it on the shim path,
where there is at most one `git show`.

#### M7: the owed-copy inference did not follow from the rows, and a documented wait past 60 s was not weighed

The gate read of 2026-11-29:

> The owed-copy inference does not follow from the proposal's own rows,
> and a documented path past 60 s
> is not weighed

This holds.
In the kept rows of 2026-11-27 every base read of the second window printed the notice,
including the five that took 81 ms to 95 ms,
so the notice does not separate a slow call from a fast one.
And the wrapper documents a copy that may run for six minutes
(`package/git-policy/cli/SPEC.md:6982`),
which is inside a three-second command and would be cut by a bound of 60 s,
so the page now weighs the wrapper's share in Question 1 and what ends a call in Question 2.

#### M8: the questions were not separable

The gate read of 2026-11-29:

> The six questions are not separable and none stands alone

This holds.
The page now has four questions,
each stating what it asks in plain words,
its options with their mechanism,
what each stores or changes for good,
what each gives up,
and an example from this repository's own history,
and the order they must be answered in is at the head.

#### M9: three adjacent ranking pairs were not in delivered terms

The gate read of 2026-11-29:

> Three adjacent pairs of the ranking do not give their reason in delivered terms

This holds.
The single ranking of seven strategies is replaced by a ranking inside each question,
and a section that says which pieces are complements and in what order they go.
No ranking reason now rests on what an option costs to build.

#### M10: the owner queue carried three of the six questions and repeated the weak figure

The gate read of 2026-11-29:

> The owner queue carries three of the six questions and restates D's weak headline

This holds:
`doc/handover/questions-for-the-owner.md:803` lists three questions and repeats the 39-of-40 figure.
The coordinating session holds that file,
so the replacement entry is in the report of this revision
and is not written here.

#### M11: a Git call can now stop the command before it runs

The gate read of 2026-11-29:

> A Git call before a command can now stop the command before it runs,
> on a trigger the proposal does not describe

This holds and the page carries it:
`contain()` refuses when the route question meets a job queued on the slice
(`package/cargo-shadow/cli/src/bounded_run_containment.rs:388`),
the text opens with `ROUTE_REFUSED_OPENING`
(`package/cargo-shadow/cli/src/bounded_run/bound_and_error.rs:120`),
`io_message` turns it into a refusal (`package/cargo-shadow/cli/src/install_error.rs:281`),
and the shim stops the command (`package/cargo-shadow/cli/src/shim.rs:294`).
The discovery spends up to 10 s per program out of the same deadline,
and up to 30 s on a stalled manager
(`package/cargo-shadow/cli/src/control_group_route_discovery.rs:231`),
and the route is asked once per process.
None of the 2026-11-26 stop folders holds the notice the state printed before alpha.19,
so by the logs the recorded stops were not this state.

### Low

#### L1: seven pointers drifted, and the evidence-expiry sentence was wrong

This holds and the pointers are repaired here:
the deadline (`package/cargo-shadow/cli/src/bounded_run.rs:410`),
its test (`package/cargo-shadow/cli/src/bounded_run.rs:488`),
the pidfd (`package/cargo-shadow/cli/src/bounded_run_containment.rs:661`),
the timed-out text (`package/cargo-shadow/cli/src/bounded_run/bound_and_error.rs:146`),
the README's bounds paragraph (`package/cargo-shadow/cli/README.md:1336`),
rule `LQM` (`AGENTS.md:1616`) and the wrapper's rule (`package/git-policy/cli/SPEC.md:11335`).
The remembered-pass path is `package/cargo-shadow/cli/README.md:148`,
not 149,
and the file the alpha.10 stop text lived in before it moved is named without a line.
The round folders still exist,
so the expiry sentence is gone.

#### L2: window figures that did not match the rows

This holds,
and the figures are stated as the rows hold them:
the first window's `io some avg10` ran 17.23% to 92.57%,
not 42% to 93%;
the second window's one-minute load ran 110.77 to 114.33 with 129.47 as the five-minute value;
the `at` column is each call's end,
so the 130.6 s call began at 03:27:33 local and not in the span 03:29 to 03:31;
the reading after it was taken 130.6 s after that call began,
not 23 s;
and the second command of the day began about three and a half minutes after the first.
The rows also hold two arms the draft did not print,
and both ended with status 128 as expected.

#### L3: "stopped 40 times over, in sequence"

This holds:
a stopped base read leaves no commit,
so no lockfile read follows it
(`package/cargo-shadow/cli/src/shadow_step.rs:736`),
and the page now gives the reaches per entry point.

#### L4: "on the path of every command" and "the two calls"

This holds:
the install step runs for the 32 verbs of `INSTALL_STEP_VERBS` only
(`package/cargo-shadow/cli/src/verb.rs:105`),
`git check-ignore` comes before the base read for a crate below the repository root,
and the page says four calls and names the verbs.

#### L5: the no-bound strategy stated Git's lock behaviour from recall

This holds:
`core.filesRefLockTimeout` retries for 100 ms and `core.packedRefsTimeout` for one second
unless a configuration sets otherwise (read from `man git-config` on 2026-11-29),
so Git does not wait on those locks indefinitely,
and the page no longer says it does.

#### L6: example lines that did not match the code

This holds:
`comparing lockfiles with` prints whenever the base reader is built
(`package/cargo-shadow/cli/src/shadow_step.rs:756`),
so no example says nothing is printed on a good day,
and the reader's decline example uses this repository's own reason,
which prints as `the configuration sets extensions.worktreeconfig, a repository extension that only Git applies`
(`package/cargo-shadow/cli/src/git_settings.rs:254`).

#### L7: the exit status 143 and what was scanned

This holds and is kept:
143 appears in the prose of two round reports of that day,
which the draft's scan of `*.log` and `*.txt` could not see,
and whether a stop followed by `--locked` can end in 143 is still unexplained.
The lines after the 44 base-read stops are cargo's own waiting line in 42 of them.

#### L8: snapshots that are stale

This holds and is corrected above:
the wrapper's version moved in both the installed copy and the tree.

#### L9: figures with nothing behind them that still exist

This holds.
The 2026-11-04 figures name two scripts that are gone from this machine,
so they are marked as a one-time reading,
and the four calls were measured again on 2026-11-29 with a control and with the command named.
The 2026-11-26 counts were counted again from the round folders.

## What happens today

### The calls, and where they sit on the path of a command

The base is meant to come from the repository's own files
(`package/cargo-shadow/cli/README.md:156`):

> The base is read from the repository's files without starting git

and Git is meant to answer only what the files cannot
(`package/cargo-shadow/cli/README.md:172`):

> Git is started once for everything the files cannot answer exactly,

With the reader declining in this repository,
four Git starts are possible before a command runs.

- `git check-ignore` (`package/cargo-shadow/cli/src/shadow_step.rs:557`),
  for a crate below the repository root,
  before the base is resolved.
  It runs outside the bounded runner,
  a plain child with a two-millisecond poll and no scope (`package/cargo-shadow/cli/src/git_base.rs:253`).
  Its stop is silent,
  it kills only its direct child,
  and the crate is then treated as not ignored.
- `git cat-file --batch-check` (`package/cargo-shadow/cli/src/git_base_resolution.rs:423`),
  once,
  for the base commit.
  It is asked whenever `trustLockfile` is true
  (`package/cargo-shadow/cli/src/shadow_step.rs:728`),
  which is every command the install step runs.
- `git show <commit>:<crate dir>/Cargo.lock` (`package/cargo-shadow/cli/src/git_base.rs:166`),
  one process per crate directory,
  and only for a lockfile with no remembered pass
  (`package/cargo-shadow/cli/src/install.rs:404`,
  `package/cargo-shadow/cli/src/install_stale_roots.rs:524`).
- `git var GIT_CONFIG_SYSTEM` (`package/cargo-shadow/cli/src/git_system_config_lookup.rs:260`),
  once per Git program,
  cached under `.cache/cargo-shadow/git-system-config` (`package/cargo-shadow/cli/README.md:222`).

The install step,
and with it the base read,
runs for the 32 verbs of `INSTALL_STEP_VERBS`
(`package/cargo-shadow/cli/src/verb.rs:105`):
`fmt`,
`clean`,
`--version` and `help` are not among them.

So a shimmed command makes one base read,
at most one lockfile read,
one `check-ignore` below the repository root,
and one `git var` per Git program.
The whole-repository count of 39 lockfile reads belongs to `cargo-shadow install --dry-run`,
which passes every locked crate directory
(`package/cargo-shadow/cli/src/commands.rs:519`),
where the shim passes one
(`package/cargo-shadow/cli/src/install_step.rs:564`).
That is why a per-call bound multiplies only as far as the starts do on the path being taken.

### Why the files do not answer here

The reader declines on a list of settings and shapes
(`package/cargo-shadow/cli/README.md:174`),
and one of them is set in this repository:
any `extensions.*` variable
(`package/cargo-shadow/cli/src/git_settings.rs:245`),
which here is `extensions.worktreeConfig`.
It declines before it reads a single reference,
so the base read happens on every command in this repository,
whatever the layout of the objects.

That is the first refusal,
not the only possible one.
Whether the reader would then answer for this repository's references and objects is unmeasured,
because the reason is dropped (`package/cargo-shadow/cli/src/git_base_resolution.rs:642`):

```text
// package/cargo-shadow/cli/src/git_base_resolution.rs:641-643
    // The files answer for the plain layouts.
    if let Ok(native) = native_base_counting(root, in_ci, environment, &starts) {
```

`Ok` and `Err` are all the caller keeps,
so the first debugging question anyone asks is unanswerable from a run of the tool.
That is work,
and it is named below.

### The bound, and what stands beside it

The number is `GIT_CALL_SECONDS`,
60 (`package/cargo-shadow/cli/src/git_refs_environment.rs:103`).
It is used for the base read (`package/cargo-shadow/cli/src/git_base_resolution.rs:235`),
the lockfile read (`package/cargo-shadow/cli/src/git_base.rs:193`),
`git check-ignore` (`package/cargo-shadow/cli/src/git_base.rs:266`) and
`git var` (`package/cargo-shadow/cli/src/git_system_config_lookup.rs:260`).

Rule `LQM` (`AGENTS.md:1616`) asks that a shipped limit cite a workload measurement or an owner decision
beside its value,
and what stands beside this one is a measurement of 2026-11-04
(`package/cargo-shadow/cli/src/git_refs_environment.rs:87`):

> The bound of one Git call,
> in seconds.
> Measured 2026-11-04 on this repository (load average 6.2 to 6.9 on 32 CPUs,
> capped scopes,
> 3 runs each,
> `~/temp/agent/bench_bounds.py` and `bench_online.py`):
> `git cat-file --batch-check` with the four inputs took 0.007 s to 0.018 s,
> `git rev-parse --verify HEAD^{commit}` 0.007 s to 0.008 s,
> `git show HEAD:<dir>/Cargo.lock` 0.008 s to 0.009 s and `git var GIT_CONFIG_SYSTEM` 0.006 s to 0.007 s,
> all in a warm repository.
> A minute is about 3,000 times the slowest of these and leaves room for a cold disk or a promisor fetch,
> neither of which was measured.
> The owner's rule of 2026-11-03 justifies that a bound exists;
> the number is a Delegated pick under the owner's "Pick options as if I had picked them and invite veto when I say I'm back"
> (handover "Picks made under the owner's delegation"),
> veto open.

The two scripts that measurement names are gone from this machine,
so it is a one-time reading;
the four calls were taken again on 2026-11-29 under "What was measured".
The README carries the same numbers with the same caveat
(`package/cargo-shadow/cli/README.md:1336`).

Two things the measurement cannot see decide the rest of this page.
It timed Git's own work and not the wrapper's,
and `cargo-shadow` starts plain `git`
(`package/cargo-shadow/cli/src/git_base.rs:181`),
which on this host is the repository's wrapper.
And it timed a host at load average 6.2 to 6.9,
where the readings of 2026-11-26 and 2026-11-27 were taken at load average 103 to 232.

### What a stop is, and what it says

The deadline is a wall clock taken before the route is asked
(`package/cargo-shadow/cli/src/bounded_run.rs:410`,
`package/cargo-shadow/cli/src/bounded_run.rs:420`),
so the discovery of the route,
the start of the scope and the call all come out of the same 60 s.
At the deadline the run is stopped,
its whole control group is killed,
and the call returns once the kernel says nothing is left in it
(`package/cargo-shadow/cli/src/bounded_run.rs:488`).
The text is built at `package/cargo-shadow/cli/src/bounded_run/bound_and_error.rs:146`:

```text
// package/cargo-shadow/cli/src/bounded_run/bound_and_error.rs:146-150
                "{what} did not finish within {limit:?}; it and every process it started were stopped. It may have changed files before it was stopped; this tool did not restore or remove anything because of that. Run {rerun} again when it can finish"
```

`{what}` is the call with its arguments:
the base read (`package/cargo-shadow/cli/src/git_base_resolution.rs:237`) or a lockfile read
(`package/cargo-shadow/cli/src/git_base.rs:195`).
So a stop says which call it was and how long it was given,
and nothing about what the call was doing:
not the child's state,
not the file it was reading,
not whether it had moved a byte.
Of the issue's third ask,
"a stop of either says what it waited for and for how long",
the second half is met and the first is not.

A second stop exists since alpha.19 and is not a timeout at all:
a route discovery that finds a job queued on the user manager's slice refuses the call before it runs
(`package/cargo-shadow/cli/src/bounded_run_containment.rs:409`),
with this opening
(`package/cargo-shadow/cli/src/bounded_run/bound_and_error.rs:120`):

```text
// package/cargo-shadow/cli/src/bounded_run/bound_and_error.rs:120
pub const ROUTE_REFUSED_OPENING: &str = "no delegated control group can be had now: ";
```

Its text ends by saying the call ran none of the command and left the lockfiles as it found them
(`package/cargo-shadow/cli/src/bounded_run/bound_and_error.rs:171`),
and the shim turns it into a refusal.

### What follows each stop

The account of stopped lockfile reads here records the failure that motivated issue 6555.
On `2026-12-11T20:43:12-05:00` the owner
[chose the unreadable-file behavior](../decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md)
for a timeout in either `git show` or `git ls-tree`.
A failed `git show` can mean an absent path or a read error.
Only a successful empty `git ls-tree` establishes absence.
A stopped read can no longer justify treating every version as new.
The duration of the bound remains a separate question.

A stopped base read fails the install step as an operational failure,
and the shim prints the stop text
and then adds `--locked` unless the command already carried it
(`package/cargo-shadow/cli/src/shim.rs:311`):

```text
// package/cargo-shadow/cli/src/shim.rs:316-318
                "cargo-shadow: warning: the install step did not complete, so `--locked` is added to your cargo command; cargo stops with its own lock error where it would have changed Cargo.lock"
```

The rounds of 2026-11-26 pass `--locked` themselves,
so 2 of the 44 recorded base-read stops are followed by that warning and 42 by cargo's own waiting line.
The command also loses its base for the rest of that run:
the remembered-pass key becomes `unresolved:<spelling>` (`package/cargo-shadow/cli/src/shadow_step.rs:736`,
`package/cargo-shadow/cli/src/git_base_resolution.rs:540`),
whatever base actually failed.

A stopped lockfile read degrades instead of failing
(`package/cargo-shadow/cli/src/git_base.rs:208`):

> A lockfile that cannot be read from the base is read as absent there,
> which checks more,
> never less.

with a warning (`package/cargo-shadow/cli/src/git_base.rs:216`) and an empty text,
so every locked version counts as new since the base.
That direction is safe for the policy and unsafe for the command:
[the kept troubleshooting record][troubleshooting] records the round where two old releases,
`cpufeatures@0.3.1` and `rowan@0.15.18`,
refused a build whose own package had not changed,
and the same command run again passed.
Every other failure of that read,
a signalled Git,
a non-zero status,
a refused route,
is read as an absent lockfile with no warning at all,
and `git show` ends with status 128 both for a path that is not in the base and for a fatal error.

A refused route stops the command,
and the shim says so
(`package/cargo-shadow/cli/src/shim.rs:307`):

```text
// package/cargo-shadow/cli/src/shim.rs:307
                    "cargo-shadow: the command was not run: the install step stopped it, for the reason given above"
```

## What was measured

### The stops of 2026-11-26, counted again

Read-only,
over every `*.log` and `*.txt` file of the round folders whose names carry 2026-11-26:

- 49 stop lines in 29 folders;
- 44 of them the base read,
  5 of them a lockfile read,
  none of any other kind;
- 25 folders hold a record of a stop under the `keep/` folder they kept;
- 2 of the 44 base-read stops are followed by the `--locked` warning and 42 by cargo's own waiting line;
- all 5 lockfile-read stops are followed by `verifying <n> versions newly locked since the base`.

Those five counts reproduce the issue's own,
which were taken on 2026-11-27 over the same folders.
They say nothing about why.
No log kept the child's state,
the file it was reading,
or how long the call had been going before the deadline.

### The two windows of 2026-11-27, which cannot be repeated

Every reading ran in a capped scope against this worktree,
with the pressure read before each call,
and the arms were alternated.
The first window (load average 103 to 232,
`io some avg10` 17.23% to 92.57%,
`io full avg10` up to 79.61%) took five rounds and the second (one-minute load 110.77 to 114.33,
`io some avg10` 51.77% to 55.44%) six.

- The base read:
  130.6 s in one round,
  then 1.5 s,
  1.9 s,
  2.7 s and 3.0 s in the same window,
  and 8.6 s then 80 ms to 95 ms in the second window.
- `git show HEAD:package/git-policy/cli/Cargo.lock`:
  1.2 s to 22.7 s in the first window,
  103 ms to 254 ms in the second.
- `git --version`:
  1.4 s to 2.9 s in the first window,
  49 ms to 108 ms in the second.
- The scope start that precedes a contained call:
  18 ms to 460 ms.

The same call gave 80 ms and 130.6 s in the same repository,
minutes apart.
That is an association between a disk stall and these calls,
not a proven cause:
the pressure was read before each call,
so a stall that began inside a call shows only in the next reading.
The 130.6 s call's standard error was not kept,
and the 8.6 s one printed the same wrapper notice the five fast calls of its window printed,
so the notice does not say that call was the wrapper's work.

These rows cannot be made again on this host:
synthetic load is banned,
so no interleaved control at that load can be run.
What is left of them is this section.

### The four calls again, with a control, on 2026-11-29

Six rounds of five arms,
alternated,
in one capped scope,
against this worktree,
with `git` from `PATH` as `cargo-shadow` starts it.
Each row is one call;
each ratio is that call against the control of its own round.
The rows and the ratios were kept in the report of this revision,
with the script that measured them,
which ran `git` from `PATH` under `node` in that scope.

- `git --version` (the control):
  34.2 ms to 59.8 ms,
  median 37.0 ms.
- `git cat-file --batch-check` with the four inputs:
  46.6 ms to 58.6 ms,
  median 50.3 ms,
  and 0.90 to 1.43 times the control of its round.
  Status 128 in every round,
  the fatal on `@{upstream}` a local branch without an upstream gives
  (`package/cargo-shadow/cli/src/git_base_resolution.rs:136`).
- `git show HEAD:package/git-policy/cli/Cargo.lock`:
  77.3 ms to 194.6 ms,
  median 85.5 ms,
  1.87 to 4.34 times the control.
- `git rev-parse --verify --quiet HEAD^{commit}`:
  45.0 ms to 196.3 ms,
  median 48.4 ms,
  0.77 to 5.74 times the control.
- `git var GIT_CONFIG_SYSTEM`:
  43.2 ms to 165.1 ms,
  median 46.7 ms,
  0.76 to 4.83 times the control.
- The host was at load average 20.62/18.99/17.51 with `io some avg10` 26.7% to 26.9%,
  and the last round carried the widest spread,
  which is the run-to-run noise this host has.

Git's own work in these four calls was 6 ms to 18 ms in the 2026-11-04 record,
so each median here is 2.8 to 10.7 times Git's own measured work for the same call.
The two measurements are of different host states,
so that comparison is indicative and not a control.
The control itself is imperfect:
it takes the wrapper's announced-query path,
it printed no notice line where every read printed 28 or 29,
and one arm of the owner's rule (the same call through real Git) was not run,
because this repository's rule is to call Git as plain `git` and never as an absolute path.

### What one command costs in Git starts

- `cargo-shadow install --dry-run` on 2026-11-27:
  40 starts,
  one base read in 98 ms and 39 lockfile reads,
  33 ms as their median and 130 ms as the largest,
  summing to about 1.5 s of the trace's 8.3 s,
  of which 8.29 s is the probe's own `git status --short`.
- The same command a few minutes later:
  one start,
  the base read,
  in 142 ms,
  and no lockfile read at all,
  because the remembered pass held.
  Its 215.3 s of wall clock was almost all cargo.
- A shimmed command makes at most four starts,
  as above.

## The fix the issue names: the files answer the base

How it works:
the reader reads the repository's `config.worktree` in the order it already reads the other configuration files,
so `extensions.worktreeConfig` stops making it decline,
and then it works down its own list of declines one case at a time,
with a log line saying which case each still is.

What it stores or changes for good:
nothing.
It reads more of the same files,
and it answers for a commit only when it has parsed that object whole.

What it gives up:
exactness about which commit a base names becomes this package's to keep.
It is tested against Git itself (`package/cargo-shadow/cli/src/git_differential_tests.rs`),
which is a harness and not a proof,
and each case it accepts is a place it can disagree with Git.

This repository's own example:
44 of the 49 recorded stops were of this call,
and this repository has had `extensions.worktreeConfig` since at least 2026-11-01
(`doc/planning/cli-git-btrfs-worktree.md:211`),
which is why the call is on every command here.

- Pro:
  it removes the dominant stop rather than judging it,
  and the issue asks for it by name.
- Pro:
  when it still declines it can say why,
  which no run of the tool can say today.
- Con:
  the size of the work after `config.worktree` is unknown until the reason is logged and the list is read.
- Con:
  it removes one start,
  and the lockfile read,
  the `check-ignore` and the `git var` stay.

## How the pieces fit

The strategies are not alternatives to each other.
Three of them remove starts:
the files answering,
the cache,
and whatever Question 1 does about the wrapper.
Three of them decide when a remaining call ends:
the meter,
a longer clock,
and no bound at all.
One decides what a stop then leads to:
refusing the command.
So the order a person would build them in is the files first,
because they remove the dominant stop;
the wrapper's share second,
because it is most of what remains;
a completion rule third,
for the reads that stay;
and a refusal policy last,
for the stops that remain.

### Withdrawn: the base in the environment

The 2026-11-27 draft offered carrying the resolved base in `CARGO_SHADOW_TRUST_BASE`.
It does not avoid a Git start:
an explicit base is verified with `git rev-parse --verify --quiet`
(`package/cargo-shadow/cli/src/git_base_resolution.rs:626`),
the README lists it among the cases Git answers (`package/cargo-shadow/cli/README.md:174`),
and the line the draft's example showed already prints
(`package/cargo-shadow/cli/src/shadow_step.rs:756`).
It is withdrawn rather than ranked.

### Priced and not offered: a batched read

One `git cat-file --batch` could answer every lockfile read of one command in a single start.
It would deliver nothing on the shim path,
where there is at most one lockfile read,
and one start where `cargo-shadow install` reads every crate.
It is named so the owner knows it was weighed.

## Decisions that already bind the answer

Six recorded lines decide part of what follows,
and each option either keeps one of them or amends it.
Each is quoted from its file,
and a script found every quotation in the file it names.

The wrapper's own rule for when a step ends
(`package/git-policy/cli/SPEC.md:11334`):

> The rule:
> no run ends because it has taken long.
> A run ends when it has shown no sign of work for its quiet window.

The same section gives that rule a ceiling
(`package/git-policy/cli/SPEC.md:11346`):

> A step that is slow and works is waited for until its ceiling (the owner's later rule,
> "nothing should ever wait forever or indefinitely",
> and `doc/planning/cli-git-no-unbounded-waits.md`,
> "Branch write and tool ceilings,
> 2026-11-04");

The closest precedent to these reads is a read-only query
(`package/git-policy/cli/SPEC.md:11597`):

> - A read-only Git query before the push (`src/native/push/bounded_query.rs`) has no wall-clock ceiling of its own:
>   it is judged by the
>   same
>   meter with the push's stall window (`CLI_GIT_PUSH_DEADLINE_SECONDS`),

and the one ceiling the repository derives from a measurement is the copy's
(`package/git-policy/cli/SPEC.md:6982`):

> The command that makes a copy it did not start holds a ceiling on it
> (`src/native/worktree_copying/worktree_copy_ceiling.rs`):
> six minutes,
> five times the longest copy measured at the scale the wait was found with
> (15,151 ignored entries and 150 MB in 72 s),
> rounded up to a whole minute.

What one stop is allowed to do is the install step's decision
(`doc/planning/cargo-shadow-update.md:90`):

> - An operational failure of the install step (no network,
> a registry lookup that fails,
> a cargo error) warns and runs the
> command anyway,
> with `--locked` added once,
> before any `--`.

The owner refined "progress" once,
for pushes
(`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:293`):

> The owner:
> "Minimum rate (Recommended)".

And a shipped limit has to cite something
(`AGENTS.md:1617`):

> Shipped resource limits (unit caps,
> timeouts,
> size bounds) cite a workload measurement or owner decision beside the value;
> agent-command cgroup rules never size shipped code.

The 60 s itself is a delegated pick with the veto open
(`package/cargo-shadow/cli/src/git_refs_environment.rs:87`,
quoted under "The bound,
and what stands beside it").

What each option does with these:

- **Stay on the wrapper**:
  it amends none of them.
- **The wrapper stops copying before a read-only query**:
  it amends the pending check that runs before every forwarded command
  (`package/git-policy/cli/SPEC.md:6872`) and the copy ceiling (`package/git-policy/cli/SPEC.md:6982`),
  for read-only queries only.
- **Start real Git for these reads**:
  it amends the owner's "Invoke real git as rarely as possible" (`package/cargo-shadow/cli/README.md:158`),
  reading that rule as one about the number of Git starts and not about which Git.
- **The meter with a ceiling**:
  it applies the wrapper's rule (`package/git-policy/cli/SPEC.md:11334`)
  and its ceiling (`package/git-policy/cli/SPEC.md:11346`),
  with the owner's minimum rate as the meaning of progress.
- **The meter with no ceiling**:
  it amends the ceiling of `package/git-policy/cli/SPEC.md:11346`
  and follows the query precedent of `package/git-policy/cli/SPEC.md:11597`.
- **A wall clock of 11 minutes**:
  it amends the delegated pick at `package/cargo-shadow/cli/src/git_refs_environment.rs:87`,
  whose veto is open,
  and keeps a clock.
- **The 60 seconds of today**:
  it keeps that pick.
- **Refuse both**,
  or **refuse only the lockfile read**:
  they amend the install step's warn-and-`--locked` decision (`doc/planning/cargo-shadow-update.md:90`)
  and the sentence that reads an unread lockfile as absent
  (`package/cargo-shadow/cli/src/git_base.rs:208`).
- **Leave it as it is**:
  it keeps both.
- **A cache of base lockfiles**:
  it amends nothing recorded;
  who removes it is a decision the package does not have today,
  since `lean` removes build folders and records (`package/cargo-shadow/cli/README.md:1403`).

## Questions only the owner can answer

### Question 1: does the repository's Git wrapper belong inside this bound?

Every one of the four reads starts `git` from `PATH`,
and on this host that is the repository's wrapper.
Before it forwards a command the wrapper checks for journals and owed copies and prints one line per
worktree it finds in that state (`package/git-policy/cli/SPEC.md:6872`),
and a command run in a worktree that owes a copy makes it,
under a six-minute ceiling (`package/git-policy/cli/SPEC.md:6982`).
Inside a command that takes three seconds,
that work is inside `cargo-shadow`'s bound,
and on 2026-11-29 it was most of each call.

#### Stay on the wrapper

- How it works:
  the four reads keep starting plain `git`,
  so each pays the wrapper's pre-command work
  and may wait for a copy.
- What it stores or changes:
  nothing.
- What it gives up:
  a stop of these reads can be a stop of the wrapper's work,
  which a bound on `cargo-shadow`'s own work cannot distinguish.
- This repository's example:
  25 round folders of 2026-11-26 hold a stop of these reads,
  and six of the 29 stop folders hold the wrapper's owed-copy notice,
  each naming the same other worktree,
  whose copy the wrapper's line says this command does not wait for.
- Pro:
  no new policy about which Git starts,
  and every protection the wrapper gives stays.
- Con:
  each of the four reads took 2.8 to 10.7 times Git's own measured work for that call,
  comparing the 2026-11-29 medians with the 2026-11-04 record,
  so most of what the bound covers is not the work it was sized for.

#### The wrapper stops copying before a read-only query

- How it works:
  the wrapper classifies the four reads as read-only queries and does not make an owed copy
  before one,
  leaving the copy to the first command that needs the ignored state.
- What it stores or changes for good:
  the promise that the first command in a worktree makes its copy becomes the first command that needs it,
  and the wrapper gains a classification it must keep exact.
- What it gives up:
  a read-only command in a worktree whose ignored state is missing proceeds without it,
  which is already what happens to a command in another worktree.
- This repository's example:
  every read measured on 2026-11-29 printed 28 or 29 of the wrapper's notice lines,
  and one of them is the line that says another worktree's copy is still owed,
  while the six-minute ceiling was measured on a copy of 15,151 ignored entries in 72 s.
- Pro:
  it removes the wrapper's share for every read-only query,
  in every package that starts Git.
- Pro:
  the wrapper stays in front of Git,
  so there is no bypass and no second policy about Git starts.
- Con:
  it is the wrapper owner's change,
  not this package's,
  and it changes a documented promise.

#### Start real Git for these four reads

- How it works:
  `cargo-shadow` resolves the real Git once,
  from the wrapper's own record of it,
  and starts it for the four reads.
- What it stores or changes for good:
  a bypass in a package that today starts `git` and nothing else,
  with a new decision for every call added later.
- What it gives up:
  the wrapper's protection on these calls,
  and the one place that decides which Git runs.
- This repository's example:
  the wrapper announces its real program in its own answer,
  and the 2026-11-12 owner answer about the wrapper's added time is the record that the wrapper's work
  is meant to be small.
- Pro:
  it removes the wrapper's share for these calls without waiting for a wrapper release.
- Con:
  it is a second policy about which Git runs,
  in a repository whose rule is one wrapper.

Ranking:
the wrapper stops copying,
then start real Git,
then stay.

- **Stops copying over start real Git**:
  both remove the wrapper's share;
  the first also keeps the wrapper in front of Git,
  so there is one policy about Git starts and every other protection stays.
- **Start real Git over stay**:
  it removes between two thirds and nine tenths of each call's time on a fine host,
  where staying keeps that work inside the bound.

### Question 2: what should end one of these calls?

Today a wall clock of 60 s ends it,
whatever it is doing.
Three recorded answers exist in this repository about when to end a step,
and they do not agree:
a Git step of a commit is judged by whether it shows work and is waited for until its ceiling
(`package/git-policy/cli/SPEC.md:11335`,
`package/git-policy/cli/SPEC.md:11346`),
a read-only Git query before a push has no ceiling of its own
(`package/git-policy/cli/SPEC.md:11597`),
and a command that copies a worktree's ignored state is ended at six minutes
(`package/git-policy/cli/SPEC.md:6982`).

#### The meter, with a ceiling

- How it works:
  the call ends when bytes moved and processor time of the child and everything it started
  have shown no work for a quiet window,
  with the owner's minimum rate,
  and at a ceiling as well because procfs cannot always be read.
- What it stores or changes for good:
  a procfs reader and the observations it keeps per call.
- What it gives up:
  a wait that is not the child's own work is invisible,
  and the wrapper's owed copy is exactly such a wait.
- This repository's example:
  the wrapper's push meter,
  its quiet windows labelled unmeasured,
  and the owner's 2026-11-12 answer that progress means a minimum rate and not one byte.
- Pro:
  a call that is working is not ended by a clock.
- Con:
  `git check-ignore` would have to be moved onto the same runner,
  which it is not on today.

#### The meter, with no ceiling

- How it works:
  the same,
  and where nothing can be measured the call is waited for until it ends,
  as the wrapper does for a read-only query.
- What it stores or changes for good:
  the same reader,
  and no ceiling constant.
- What it gives up:
  a call whose procfs entry cannot be read waits for good.
- This repository's example:
  `QUERY_CEILING` of 120 s was removed for read-only queries before the push.
- Pro:
  it is the owner's own recorded trade for read-only queries.
- Con:
  a hang then holds a build,
  with one line and no end.

#### A wall clock of 11 minutes

- How it works:
  keep the clock and size it by five times the longest measured reading,
  rounded up to a whole minute;
  130.6 s gives 11 minutes.
- What it stores or changes for good:
  one constant.
- What it gives up:
  a heavier day still ends a working call,
  and the news arrives at the end.
- This repository's example:
  the same rule sized the wrapper's six-minute copy ceiling.
- Pro:
  no new mechanism,
  and the recorded worst reading passes.
- Con:
  it cannot tell work from a hang,
  which is the defect the issue names.

#### The 60 seconds of today

- How it works:
  nothing changes.
- What it gives up:
  49 recorded stops in 29 folders of one day,
  44 of them the base read.
- This repository's example:
  2026-11-26.
- Pro:
  it is what the shipped limit cites and what its delegated pick chose.
- Con:
  it ends working calls,
  and the two windows of 2026-11-27 show what it ends.

Ranking:
the meter with a ceiling,
then the meter with none,
then 11 minutes,
then 60 seconds.

- **Meter with a ceiling over meter with none**:
  both spare a working call;
  the first also ends a hang.
- **Meter with none over 11 minutes**:
  a clock still ends a working call on a heavier day,
  and the meter ends only a call that shows nothing.
- **11 minutes over 60 seconds**:
  130.6 s passes an 11-minute bound and fails a 60 s one,
  so the larger number ends fewer working calls.

Whatever answer this gets,
the number that goes with it follows the wrapper's recorded derivation,
five times the longest measured reading rounded up to a whole minute,
and this page takes that rule as the project's unless the owner says otherwise:
it is the rule that sized the one ceiling the wrapper already ships.

### Question 3: what should a stopped call lead to?

Three outcomes are shipped today,
and they are not one policy:
a timed-out base read warns and runs the command with `--locked`
(`doc/planning/cargo-shadow-update.md:90`),
a timed-out lockfile read widens the check to every locked version
(`package/cargo-shadow/cli/src/git_base.rs:208`),
and a refused route refuses the command (`package/cargo-shadow/cli/src/shim.rs:294`).
The troubleshooting record of this repository ends by saying what would end the widening:
a timeout reported as an unknown base that refuses the run
(`doc/troubleshooting/cargo-shadow-base-lockfile-read-times-out.md`).

#### Refuse both

- How it works:
  a base or lockfile read that did not finish is an unknown base,
  and the command is not run,
  with the reason and the command to run again.
- What it stores or changes for good:
  the recorded decision that an operational failure warns and runs with `--locked` is amended for these two failures.
- What it gives up:
  a slow host becomes a refused build a person must rerun,
  in place of a build that checks more than it should.
- This repository's example:
  the round whose two old releases refused a build that had not changed,
  and the same command passing when run again.
- Pro:
  the trust check never silently widens,
  and the person is told the real cause.
- Con:
  it needs absent and unreadable told apart first,
  because `git show` ends with 128 for both.

#### Refuse only the lockfile read

- How it works:
  the base read keeps today's warn and `--locked`,
  and a lockfile read that did not finish refuses the command.
- What it stores or changes for good:
  the widening stops being an outcome at all.
- What it gives up:
  a round's first command in a worktree can be refused for a read that would have finished a second later,
  while the base read stays forgiving.
- This repository's example:
  the same record,
  where the widening and not the base read produced the refusal.
- Pro:
  it removes the one outcome that is unsafe for the command.
- Con:
  two reads that fail the same way then end differently,
  which a person has to learn.

#### Leave it as it is

- How it works:
  warn and add `--locked` for the base read,
  widen the check for the lockfile read,
  refuse on a refused route.
- What it gives up:
  a build refused by two old releases that nobody changed,
  and a command run with a base nobody could read.
- This repository's example:
  2026-11-26,
  where 42 of 44 base-read stops were followed by a bare line and then cargo.
- Pro:
  nothing changes,
  and 42 of 44 recorded stops were survivable.
- Con:
  the unsafe outcome is the one the issue's own record was written about.

Ranking:
refuse both,
then refuse only the lockfile read,
then leave it as it is.

- **Refuse both over refuse only the lockfile**:
  both remove the widening;
  the first also stops running a command whose base nobody could read,
  which is the issue's own account of what a base-read stop costs.
- **Refuse only the lockfile over leave it**:
  it removes the outcome that refuses a build over two releases that did not change,
  where leaving it keeps both outcomes.

### Question 4: may a cache of base lockfiles exist, and who removes it?

This can wait:
on the path the recorded stops took it saves at most one `git show` per fresh pass,
and it touches no base read.
The base commit itself is cacheable by neither key the draft had:
a key over the reference file does not cover the configuration,
the upstream setting or the extension
that made the reader decline,
and a key over the commit it names needs the resolution it means to save.

#### A cache, removed by `lean`

- How it works:
  the text of each crate's base lockfile is stored under the commit and the crate,
  in a directory the package owns,
  and `lean` gains that directory among the ones it removes by its rules.
- What it stores or changes for good:
  a new directory under `.cache/cargo-shadow/`,
  and a second kind of thing `lean` removes.
- What it gives up:
  a store whose staleness has to be argued,
  and `lean` work in a package whose `lean` was just reworked for issue 6676.
- This repository's example:
  the remembered pass under `.cache/cargo-shadow/verified/` is the one store the package keeps today,
  and `lean` removes build folders and records,
  not that directory.
- Pro:
  a repeat command makes no lockfile read at all.
- Con:
  the first command after a base moves still pays every read.

#### A cache, removed by its own rule

- How it works:
  the same store,
  with a retention rule of its own,
  run by the same service that runs `lean`.
- What it stores or changes for good:
  a second owner of cleanup.
- What it gives up:
  one more thing to keep from deleting what another run needs.
- This repository's example:
  `lean`'s own pass over build folders,
  and the 24-hour rule for the shared build folder,
  which the owner suspended on 2026-11-28 before it ever ran
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1927`).
- Pro:
  the cache's retention is argued where the cache lives.
- Con:
  it is a second cleanup path in a repository that keeps trying to have one.

#### No cache

- How it works:
  nothing new is stored,
  and a fresh pass reads its one lockfile.
- What it gives up:
  one `git show` per fresh pass,
  which is what a round's first command pays.
- This repository's example:
  the kept second run of 2026-11-27 made no lockfile read,
  because the remembered pass held,
  which is the store the package already has.
- Pro:
  no store,
  no staleness rule,
  no cleanup.
- Con:
  a fresh pass keeps its one read.

Ranking:
no cache,
then a cache removed by `lean`,
then a cache with its own rule.

- **No cache over a cache**:
  the cache delivers one saved read per fresh pass on the path that was stopped,
  and costs a store,
  a staleness rule and a cleanup,
  so what it delivers is smaller than what it adds.
- **A cache removed by `lean` over a cache with its own rule**:
  both store the same text;
  the first puts the removal where the package's other removal already runs,
  and the second adds a second owner for it.

## What is work, not a question

The four items below carry a line saying what was built and in which commit;
the two after them are not built,
and none of the four questions changes because of any of it.

- **Log the reader's decline reason.**
  One line at `package/cargo-shadow/cli/src/git_base_resolution.rs:642` would have named
  `extensions.worktreeConfig` on the first run and saved this page's largest unknown.
  **Built** at `a1161f869e`:
  the reason now names the configuration file it read and the setting that made it decline,
  which needed each variable to keep the file it came from
  (`ConfigEntry.origin`),
  and the choice prints it on the log the package already writes.
- **Read `config.worktree`.**
  That is the fix the issue names,
  and it removes the base read from every command in this repository.
  What the reader does after it is unknown until the reason is logged,
  so the log line comes first and the rest of the list is read with the reason in hand.
  **Built** at `c32b2b41d7`:
  the working tree's own `config.worktree` is read after the repository's own `config`,
  and only when that file turns `extensions.worktreeConfig` on,
  at `$GIT_DIR/config.worktree` as `git-config(1)` and `git-worktree(1)` describe it,
  which is the shared directory for the main working tree and `$GIT_COMMON_DIR/worktrees/<id>/` for another.
  The same commit counts the Git starts in the issue's state through a stand-in that logs each one:
  one where the reader declines,
  none where it answers.
  What the reader does after this file is still a list and not a measurement:
  an extension in any other file,
  a format other than 0 or 1,
  an `include`,
  and a `core.bare` or a `core.worktree` read from that file,
  are still declined,
  and each such decline now says which file and which setting it was.
- **Tell an absent lockfile from an unreadable one.**
  `git show` ends with status 128 for both,
  and Question 3 cannot be built over that.
  Not built.
- **Give the silent stops a voice.**
  A stopped `git check-ignore` and any non-timeout failure of a lockfile read say nothing today;
  whatever Question 2 answers,
  these two should say what happened.
  **Built** in part at `431d34825d`:
  a `git check-ignore` that runs past its bound now says what was stopped,
  the bound it was given,
  the path it was asked about,
  and that the crate is treated as not ignored.
  The other half is a non-timeout failure of a lockfile read,
  which is not built:
  it cannot be told from a path absent at the base until the item above it is built.
- **Carry the 2026-11-29 measurement beside the shipped limit.**
  The doc comment at `package/cargo-shadow/cli/src/git_refs_environment.rs:87` and the README at
  `package/cargo-shadow/cli/README.md:1336` cite a 2026-11-04 measurement whose scripts are gone,
  so a re-measurement with a control belongs beside it.
  **Built** at `65a998b3ff`:
  the readings of 2026-11-29 are beside the value with their load,
  their ranges and their ratios to the control of the same round,
  the note that these calls start the repository's wrapper,
  and the sentence that what ends one of these calls is still this page's first question,
  so the number is unchanged at 60 s.
- **The acceptance evidence.**
  The issue asks that a run of cargo commands under the load of 2026-11-26 show no stop of either call.
  Synthetic load is banned,
  so the evidence has to come from a real heavy day:
  a kept `GIT_TRACE2_EVENT` trace of the shim's starts at that load,
  before and after the fix,
  and a note that an instrumented run is not a release.
  Whether a refused route counts as a stop of either call is the owner's to say,
  and it is asked here.

## What this page cannot say yet

- What the stopped calls of 2026-11-26 were waiting on.
  No log kept the child's state.
- Whether the 130.6 s reading was Git's work or the wrapper's.
  Its standard error was not kept,
  and the wrapper's notice appears on fast calls in the same window.
- Whether any of the 25 stops cut an owed copy.
  The wrapper writes into a worktree while it copies,
  and no log says whether one was running.
- How wide the reader's work is after `config.worktree`.
  The remaining declines are a list,
  not a measurement.
- Whether a refused route has ever caused one of the recorded stops.
  None of the 2026-11-26 folders holds the notice that state printed before alpha.19,
  and which release each round ran was not recorded.
- The largest lockfile's read cost.
  All reads measured here were between 2 ms and 194 ms,
  and the largest lockfile was not separated out.
- What a bound should be if the owner keeps a wall clock and rejects the recorded derivation:
  that rule gives 11 minutes from 130.6 s,
  and nothing here measures a heavier day.

## Sources

- [issue 6555][issue].
- [the kept troubleshooting record][troubleshooting].
- `package/cargo-shadow/cli/README.md`,
  its `src/` and its `src/bounded_run/` at `1f09fcc519`.
- `package/git-policy/cli/SPEC.md`,
  for the wrapper's meter,
  its ceilings and its copy.
- `doc/planning/cargo-shadow-update.md`,
  `doc/planning/cli-git-btrfs-worktree.md` and `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`.
- `AGENTS.md`,
  rule `LQM`.
- The gate read of 2026-11-29,
  whose findings are carried above.

[issue]: https://github.com/Aquaticats/Monochromatic/issues/6555
[troubleshooting]: ../troubleshooting/cargo-shadow-base-lockfile-read-times-out.md
