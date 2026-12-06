# Second-pass reads of the alpha releases: what each confirmed

What the second pass over each alpha release of this package confirmed with the released binaries,
one section per release.

The sections stop at `0.1.5-alpha.30`
(a note of 2026-12-06):
each read from `0.1.5-alpha.31` on is a page of its own beside this one,
named `second-pass-read-of-<version>-of-<date>.md`.

Status:
**unapproved and non-final**.
Written by the coordinating session from the second passes' reports,
with the alpha.18 section written by the round that answered that read,
which says so where the section begins.
Each pass was another agent of the same vendor,
so a second pass and not an independent review,
and each is named by the release it read.
Every figure below is one that pass measured;
the behaviour it confirmed is stated where this package's `README.md` states it,
and a section holds what the released binaries themselves showed,
and what that answer changed where its own round answered the read.

## The alpha.13 pass: cost of a trivial call against alpha.11

The pass compared `0.1.5-alpha.13` with `0.1.5-alpha.11`,
and with `0.1.5-alpha.12` beside them.
In six interleaved rounds a trivial shadow call took 1.085 times alpha.11's time at the median (0.667 to 2.205),
against 1.097 (0.776 to 2.364) for a same-binary control and 1.982 for alpha.12.
It asked the manager two questions a call where alpha.12 asked ten,
and no stop in 24 scoped runs.

## The alpha.14 read: cost of a call against alpha.11, and what the harness could not tell apart

The read compared `0.1.5-alpha.14` with `0.1.5-alpha.11`,
and found no decision or output that differs from `0.1.5-alpha.13` beyond what the merges name.
The manager is asked two questions a call in alpha.11,
alpha.13 and alpha.14 alike,
over 260 timed calls.
The cost of a call against alpha.11 had a median ratio of 1.021 for alpha.14
(0.409 to 2.072 over 20 rounds),
with a byte-identical copy of alpha.11 as the control at 0.907
(0.457 to 2.019),
so the harness tells alpha.14 from neither alpha.13 nor alpha.11.

## The alpha.15 read: what the released binaries showed, and the resolution of a timing here

The read compared `0.1.5-alpha.15` with `0.1.5-alpha.14`.
Between the two released binaries nothing differs but the version and the sentences the merges name:
226 of 232 compared outputs were identical,
the rest version lines,
and alpha.12 as the case that must differ did,
in 21.
A trivial call asks the manager two questions in alpha.11,
alpha.14 and alpha.15 against six to ten in alpha.12.
Timing cannot see a small change on this host:
a byte-identical copy's own ratio ranged from 0.414 to 1.500.

## The alpha.16 read: what the released binaries showed across a reexec

The read compared `0.1.5-alpha.16` with `0.1.5-alpha.15`.
Across real reexecs of a container's own manager,
13 of 13 calls per arm that began inside a reexec took the weaker path under
`0.1.5-alpha.15` and the delegated route under `0.1.5-alpha.16`.
The kinds of later run after a kept journal,
and the fast path,
behave the same on both releases.
Where the manager answers at once the two differ in 12 of 240 compared files:
the version lines,
and the help of `install` and `update`,
which now prints the long layout for every option,
a change no record names.

## The alpha.18 read: a stop that outlasted the discovery's bound, a path the manager reports, and controls that could not fail

The read was a same-vendor second pass over `0.1.5-alpha.18`
(sha256 `2cccd94c`),
so a second pass and not an independent review.
It raised no High finding,
two Medium ones and six Low ones.
This section is written by the rounds that answered it,
so it holds what the read found and what each answer changed,
not only what the released binary showed.
The two Medium findings were answered by the round on branch
`fix/cargo-shadow-cli-cargo-shadow-alpha-18-read-a-stop-past-the-bound-is-refused-and-a-reported-path-is-checked`,
whose change is in `src/control_group_route_discovery.rs`,
`src/control_group_route_one_ask.rs` and the refusal those two carry;
the six Low findings by the round on branch
`fix/cargo-shadow-cli-cargo-shadow-alpha-18-read-controls-that-can-fail-and-sentences-that-say-what-runs`,
which changed no release code of the discovery.
The two branches are joined on
`fix/cargo-shadow-cli-the-two-alpha-18-fix-branches-joined-with-both-rounds-controls-green`,
and the measurements,
the controls and the open items of both are in `doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`.

### Medium 1: a stop that outlasts the bound was taken as a route, not refused

The package's records said a slice whose stop outlasts the discovery's bound
"is refused by that bound rather than waited for".
The released binary did the opposite:
its start was killed at the bound,
the job that start had queued stayed in the manager,
the ask after it reported the path and that job,
and the call took the path.
The scope launcher then waited for that job with no bound of this tool's.
The read measured 29.8 s to 29.9 s in six of six calls behind a stop of 30 s,
and a call still waiting at 45 s behind a stop that never ends.

What changed:
a path beside a job after a start that spent `DISCOVERY_BOUND` is no route.
The refusal says it stops the call,
and the call stops before anything is started,
so no lockfile is changed and the person's command does not run with `--locked` added.
Amended on 2026-11-28 by the round that answered the alpha.19 read:
the refusal is asked of any start that did not succeed and left a job on the slice,
not of a start that spent the bound alone,
because a start that lost its client before the bound leaves a job too
(that read's Medium 1,
measured in its container:
`0.1.5-alpha.19` waited 29.85 s to 29.97 s behind a stop of 30 s in 6 of 6 calls of itself and of its copy).
The state was a stand-in's,
and no real trigger for it was staged.

What the round that answered it measured
(2026-11-28,
a rootless container whose own user manager was systemd 262.2,
a service in `app.slice` that ignores SIGTERM under `TimeoutStopSec=30`,
the stop issued about 0.7 s before each call,
three rounds,
one call of each arm in every round and the arms alternated within it,
so three calls an arm,
every call meeting the state):

- `0.1.5-alpha.18`:
  exit 0,
  29.584 s,
  29.579 s and 29.375 s,
  on the delegated route.
- `0.1.5-alpha.19`'s binary:
  exit 1,
  10.027 s,
  10.036 s and 10.026 s,
  with the refusal naming the program,
  the bound and the job.
- the ratio of the released call to the branch's,
  per round:
  2.95,
  2.95 and 2.93.
- without `--dry-run` from the same state:
  the released binary exited 0 after 29.477 s and left the lockfile updated,
  and the branch exited 1 after 10.029 s and left the lockfile exactly as it found it.

### Medium 2: a path the manager reports was used without checking it was the slice's

The discovery accepted any path whose directory exists and holds `cgroup.kill`.
A stand-in answering `/system.slice` or `/init.scope` for `app.slice` gave a call that exited 0,
reported the delegated route and left its straggler alive,
where the same call on the real route killed it.
The read found no real mechanism that reports such a path,
and staged it with a stand-in only.

What changed:
an answer whose last component is not the slice that was asked about is refused as a route,
because a unit's own control group always carries the unit's name.
The run then takes the weaker path and says so,
which is what it does on a host with no manager,
and it claims no quiescence it has not shown.

What the round that answered it measured:
the first of the two stand-in answers was taken as `app.slice`'s route before the change
(`Route { ... slice_dir: "/sys/fs/cgroup/system.slice" }`),
and both are refused after it;
and in the same container,
through a stand-in answering `ControlGroup=/system.slice`,
the released binary exited 0 in 146 ms on the delegated route
where the branch took the weaker path in 32 ms and named the path and the reason.

### Low 1: six edits, each now held by a control that goes red under it

Each edit was applied to the release code of this round's worktree,
the controls named here ran in one nextest invocation,
and the edit was then removed and the file restored.
Under every edit the controls that held the record before stayed green,
which is the finding:
a green suite did not show these edits.
Each pair below is one run of 2026-11-28,
with `cargo nextest run --release --no-fail-fast` and one filter per control.

#### The question's `--property=Job`

Dropped from the question in `src/control_group_route_one_ask.rs`.

Green:
the four controls that read the manager's answers,
`a_path_the_ask_after_a_failed_start_reports_is_the_route`,
`a_start_that_never_reached_the_manager_is_put_again`,
`a_start_that_failed_and_the_ask_after_it_failing_too_is_put_again` and
`a_stop_job_queued_on_the_slice_is_asked_through_before_the_route_is_taken`.

Red:
`control_group_route_one_ask::one_ask_tests::the_question_asks_for_the_slice_s_control_group_and_the_job_queued_on_it`,
with:

```text
the question does not ask for the slice's control group and the job queued on it in one program start: "--user show app.slice --property=ControlGroup\n"
```

#### The middle of the reading of a failed start's words

Two halves of `the_manager_answered_a_start`.

The transport's words deleted:

- green:
  `a_refusal_the_manager_answers_ends_the_asking` and `a_start_that_never_reached_the_manager_is_put_again`;
- red:
  `one_ask_tests::the_manager_answered_a_start_tells_its_refusal_from_a_moment_and_from_other_words`,
  with
  `a start whose reply was lost was read as the manager's refusal, so a call that really started the slice would be refused`.

The slice's name after the verb no longer required:

- green:
  the same two controls;
- red:
  the same control,
  with
  `words that name the slice only in the verb's opening were read as the manager's answer about it, so a refusal that names no unit would end the asking`.

#### `spent` after a start

`!spent &&` dropped from `ask_once`'s failed-start answer in `src/control_group_route_discovery.rs`.

Green:
`a_manager_that_answers_nothing_is_asked_once_and_ends_the_discovery_with_its_own_words`,
which is the `show` that spends the bound,
so no control but this round's makes a start spend one.

Red:
`asking_again_tests::a_start_that_spent_its_bound_is_not_put_again`,
which counted six asks where three are expected:
a first attempt of `show`,
`start` and `show`,
then a second attempt after the question was put again.

#### A sleep longer than the pause

`std::thread::sleep(ASKING_AGAIN_PAUSE * 2)` at the call site in `ask_where_the_slice_is`.

Green:
`reexec_tests::the_gap_between_two_asks_is_the_pause_the_call_site_sleeps`,
whose four gaps were 406.5 ms to 407.5 ms.

Red:
`reexec_tests::the_pauses_of_the_asking_again_are_no_longer_than_the_pause_the_call_site_sleeps`,
with:

```text
the shortest pause between two asks was 404.084351ms, longer than the 200ms the call site sleeps plus the 150ms the work around it is measured to take, so the span is not the 800ms the records name
```

#### The kind of file an address names

`is_a_socket` replaced by a check that the path exists in `src/control_group_route_manager_reach.rs`.

Green:
`a_manager_socket_at_the_runtime_directory_keeps_the_asking_again`,
`a_bus_address_naming_a_socket_keeps_the_asking_again_where_no_runtime_directory_is_set` and
`a_bus_address_naming_a_socket_keeps_the_asking_again_where_a_runtime_directory_is_set`.

Red:
`a_plain_file_at_a_bus_address_is_not_a_transport_the_ask_takes` and
`a_directory_at_a_bus_address_is_not_a_transport_the_ask_takes`,
each with five asks where one is required.

#### A path beside a queued job after a successful start

The final ask's path refused when a job stands on the slice.

Green:
`a_stop_job_queued_on_the_slice_is_asked_through_before_the_route_is_taken`,
whose last ask is the real manager's and answers no job.

Red:
`asking_again_tests::a_path_beside_a_job_after_a_successful_start_is_taken_as_the_route`,
with:

```text
a path the manager reports beside a job, after a start that ran, is the route: GroupUnavailable { reason: "a job is queued on app.slice after the start" }
```

#### What the green arm measured

The controls that stay green in the green arm of every pair are the ones named above,
and each was run in the same invocation as the control that reddened.
The pause's own gaps with the pause in place were 208.0 ms,
207.0 ms,
206.2 ms and 207.9 ms,
so the work around the sleep cost at most 8.0 ms there.
A second run of the same control on the unchanged tree gave 204.2 ms,
204.2 ms,
203.4 ms and 205.5 ms,
so the instrument's own spread between runs is about 4.6 ms at each gap,
against the 200 ms a doubled sleep adds.
`THE_MOST_A_GAP_OUTLASTS_THE_PAUSE` (150 ms) is sized from that and from the earlier run the package document records,
and it does not catch a pause that grew by less than that.

One more control came with them,
for a branch no record read before:
`what_the_manager_reported_reads_the_two_named_lines_and_one_value_alone`.
It reads the answer's two named lines,
the one value a stand-in prints,
an empty path,
a relative one,
a value spanning lines and a name that is not the slice's.

One trap of the method is worth recording.
Each edit was removed by copying the file back with its timestamps preserved,
so the restored file carried its original modification time,
which is older than the build the edit had just made.
Cargo reads that as a source it has already compiled,
so the first run of the restored tree re-ran the edited binary and reddened the very control the removal was meant to green.
The restored files were touched after the last removal,
and the green run is the one made after that.
A round that removes an edit must make the next build see the source again.

What the read named and this round leaves uncovered:

- an address naming an existing socket beside a runtime directory that holds the bus socket:
  the answer is the same either way,
  because the bus socket alone already keeps the asking again,
  so no count of asks can tell an edit that skips the address there;
  only the words of a refusal that appears when nothing is there could,
  and no state prints them;
- the reading of a failed start's words is held for the four shapes this round wrote;
  a refusal of a shape nobody has captured is still read as a moment,
  which is the safe direction and is said in the source.

### Low 5: three sentences, corrected against their own records

#### Every discovery was done before the window opened

The sentence stood in the README's Development section and in the package document's "What the span does not cover".
The record it cites is the alpha.17 read's own log of 24 calls whose reexec was fired 0 to 110 ms after each began,
and it shows the opposite for half of them:

- in 12 of the 24 an ask overlapped the window,
  and every one of those twelve calls exited 0;
- the 11 calls that exited 1 are the ones whose asks had all ended before the window opened,
  being 7 of `0.1.5-alpha.16`'s 12 and 4 of `0.1.5-alpha.17`'s 12;
- one more call of the 24 exited 0 without meeting the window.

Both sentences now say that.

#### 2 of its 24 calls

It stood in the package document twice,
in "What this does not cover" and in the Open list.
The 24 is `0.1.5-alpha.17`'s 12 aligned calls together with the 12 of its byte-identical copy,
and the two are `0.1.5-alpha.17`'s own:

- the state was reached in 2 of its 12 calls;
- in 0 of the copy's 12;
- and in 0 of its 9 calls against a loaded manager.

Both sentences now say that.

#### A program that outlives its run is left alive on that fallback

The sentence stood in the README under "Limits".
Measured by the alpha.18 read on this host with no manager at all:

- a program started with `setsid` was left alive in 4 of 4 calls;
- one that stays in the run's process group was killed in 4 of 4;
- and the same held in both releases.

The README now says that a program staying in the group is killed and one that leaves it is left alive.

### Low 6: what the control of issue 6650 prints when it fails

The control's clean-up wrote `cgroup.kill` and discarded the answer,
then waited twenty seconds for the group below the scope to list no process,
and its failure said only `the nested group's end did not happen in time`.
It now keeps the write's answer and reads the state of every process the group still lists.

The sentence it fails with is this one,
printed by the control of that sentence with a fifty-millisecond bound and a group holding a live process,
a zombie and an id no process of this machine can have:

```text
the nested group <group> still listed a process at the bound of 50ms: the write of <group>/cgroup.kill was refused (Is a directory (os error 21)), and every process it lists: <pid> is alive, so the kill did not take it (state "S" of /proc/<pid>/stat: <the stat line>); <pid> has exited and waits to be reaped, so it can write nothing (state "Z" of /proc/<pid>/stat: <the stat line>); 4294967295 has no process any more (/proc/4294967295/stat could not be read: No such file or directory (os error 2)), so the group's listing has not caught up with a member that left. A member that has exited or is no longer there was slow to leave; one alive in any other state is a member the kill did not take
```

The control's own bound is unchanged at twenty seconds,
so the only difference in a real failure is the bound's figure and the group's own path.
What the sentence still cannot say is why a member stayed:
a member that has exited and a listing that has not caught up look the same from here,
and the sentence names which of the two the state shows rather than guessing.

### Low 2, Low 3 and Low 4: what was left, and the figures

No code changed for these three.
Their figures are restated in the package document's Open list,
and the questions they leave are in the round's report.

#### Low 2: a refusal for good asked fifteen times

A refusal for good whose words do not name the slice after the verb is asked five times,
which is 15 asks where `0.1.5-alpha.17` made 3.
A call's time as a ratio to `0.1.5-alpha.17` in the same round,
with a byte-identical copy of that release as the control:

- 8.47 (6.32 to 10.38) for a dependency that fails every time;
- 8.55 (6.32 to 10.93) for a cyclic transaction order;
- 8.97 (7.60 to 11.69) for a masked dependency;
- 8.87 (5.28 to 9.99) for a missing one;
- 1.05 (0.98 to 1.15) for a masked slice,
  whose words do name it;
- and the copy's own ratio ranged from 0.40 to 2.37.

A dependency that sleeps eight seconds and then fails took 15 asks and 41.9 s to 49.5 s a call against 8.3 s to 10.7 s.

#### Low 3: the early ends that remain

- a dependency of `app.slice` that starts slower than the ten-second bound takes the weaker path in 9 of 9 calls of each of the three releases,
  and the slice is active a few seconds later;
- a `show` that hangs on a busy host spent the bound in one call of 15 and took the weaker path after 18.2 s;
- a slice stopped between a successful start and the final ask takes the weaker path in 9 of 9 calls;
- and a stop job queued after a successful start makes the call exit 1 in 9 of 9 calls,
  because the final ask's path is taken and the scope is then refused as destructive.

#### Low 4: a call's start replaces a person's stop

Nine seconds after a call,
`app.slice` is active under `0.1.5-alpha.18` where it was inactive under `0.1.5-alpha.17`.
That is two calls an arm,
with a service holding the slice for four seconds and the stop issued 0.7 s before the call.
The discovery's `start` uses `replace` mode,
so it cancels the person's queued stop.
The README now says so where the queued stop is described.

### What the two rounds left

- Which account's slice a reported path belongs to.
  The check compares the unit's name and not the `user-<number>.slice` above it,
  because the manager's slice is spelled differently on different hosts.
  It is in the package document's Open list.
- Whether a refused route should instead be the weaker path plus the notice.
  The record's own sentence says the bound refuses it,
  the round read that as the call stopping,
  and the way not taken is in the same Open list with its cost.
- Low 2,
  Low 3 and Low 4's questions,
  each with the figures the read measured:
  whether fifteen asks are worth refusing a person's broken unit configuration at once,
  whether any of the early ends should be tried again,
  and whether a call's start should cancel a person's stop of the slice.
  All three are in the same Open list.

The two controls the Low round added that read `ask_once` pass beside the Medium round's change,
in one run on the joined tree of 2026-11-28
(`mise exec -- cargo nextest run --release --no-fail-fast`
with the four controls the two rounds added to `asking_again_tests` as its filter:
`4 tests run: 4 passed, 1018 skipped`),
so the join rewrote neither of them:

- `asking_again_tests::a_start_that_spent_its_bound_is_not_put_again`
  requires three asks for one attempt and a refusal that names the bound the start spent,
  which is what the joined code does:
  the Medium round's refusal is asked about the path a spent start's last ask reports,
  and a spent start whose last ask reports nothing ends the asking as it did before;
- `...::a_path_beside_a_job_after_a_successful_start_is_taken_as_the_route`
  requires that the path an answer carries is the route where the start ended inside its bound,
  which the Medium round's change leaves as it was:
  that refusal is asked only where the start spent the bound and the job is still queued.

A round that asks again after a start that spent its bound reddens `a_start_that_spent_its_bound_is_not_put_again`,
which is what it is for.
The first sentence of the pair named above was not borne out for a start that failed inside its bound:
the refusal lives in the failed-start branch,
and a path beside a job after such a start is still the route,
which the alpha.19 read named as its Medium 1.
Its round made that refusal the rule for any failed start beside a job,
which reddens
`...::a_path_beside_a_job_after_a_successful_start_is_taken_as_the_route` only for a start that did not succeed
(that control stages a successful start,
and the round left it green),
and added the controls the read's six edits would have left green.

## The alpha.19 read: a start that lost its client before its bound, and six edits the controls would have left green

The read was a same-vendor second pass over `0.1.5-alpha.19`
(sha256 `68c99142`),
so a second pass and not an independent review.
It raised no High finding,
one Medium one and six Low ones,
and it verified the two merges and the release commit that made the release.
Its measurements were made in its own rootless container
(a user manager of its own,
systemd 262.2),
through stand-ins over that manager and through both released binaries on this host.
This section is written by the round that answered it,
so it says what the read found and what the answer changed,
not only what the released binary showed.
That round's branch is
`fix/cargo-shadow-cargo-shadow-alpha-19-read-a-start-that-lost-its-client-says-so-and-the-refusal-says-what-it-left`,
and its measurements,
its controls and its open items are in `doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`.

### Medium 1: a start that queued its job and lost its client before the bound was waited out

The read staged a start that reached the manager,
queued its own job and lost its client at 9.3 s,
beside a stop of 30 s.
The refusal the release asks for was decided by the start's own clock
(`if spent && a_job_is_queued`),
so that start ended inside the bound,
the path beside its own queued job was taken as the route,
and the call waited the stop out:
29.85 s to 29.97 s in 6 of 6 calls of the release and of its byte-identical copy,
and the same in `0.1.5-alpha.18`.
A start that never reached the manager at all,
beside the person's own queued stop,
was refused by the manager at once in all three arms,
because the scope's transaction meets that stop and is refused as destructive.
So the wait needs the job the call's own start left:
it is a job of the call's own start,
and not a stop alone,
that the launcher waits out.
It rated the finding Medium and its own chance of being met low,
because it needs a stop job on the slice and a start that loses its client at once,
and it staged no real trigger.

What changed:
the refusal is asked of any start that did not succeed and left a job on the slice,
and the start's clock no longer decides it.
A start that failed with a transport's words,
or one that spent the bound,
leaves the same queued job behind,
and a scope made beside that job waits for it with no bound of this tool's.
The controls are
`control_group_route_discovery::asking_again_tests::a_start_that_lost_its_client_before_its_bound_leaves_no_route_beside_the_job_it_left_queued`,
which reddens under the edit that asks the refusal only for a start that spent its bound,
and `...::a_path_beside_no_job_after_a_start_that_spent_its_bound_is_the_route`,
which holds the other side of the condition.
A successful start beside a job is still the route,
which `...::a_path_beside_a_job_after_a_successful_start_is_taken_as_the_route` holds.

### Low 1: the refusal said nothing was started

The call's own `systemctl --user start app.slice` is a `replace`-mode job,
so it can still be queued on the slice when the refusal prints,
and the stop it replaced is the person's.
The read measured `app.slice start waiting` in `list-jobs` right after all 28 of its refused calls,
and the slice active again at the stop plus 3 s in 15 of 15 calls of one state.

What changed:
the refusal's words name the start the call asked for,
and the sentence after them says the call ran none of the person's command and left the lockfiles as it found them,
instead of saying that nothing was started.
The `RouteRefused` variant's own documentation says the same.
Whether the call should cancel its own queued job is open:
cancelling it does not bring the person's stop back,
and no measurement here covers what a person would want after a refused call.

### Low 2: the refusal's reach and its cost were in no record

The read measured `update --dry-run` and `update` meeting the same words and the same status 1,
every shadowed cargo command refused with none of the person's command run,
and a stop of 12 s refused a second or so before it would have ended.
It read the rest from the source:
the refusal goes through the one bounded call every program of the process uses,
so the git reads,
`lean` and `tighten` meet it too.

What changed:
`doc/the-route-question-that-is-asked-again-when-one-ask-fails.md` now has a section on what a refused call does and does not do,
naming that reach with the file each caller reads the refusal in,
and the cost of a stop a second longer than the bound.
The git reads and `lean` were not staged by the read (git could not make a repository in its container),
and the section says so.

### Low 3: the name check is a name check, and the root-group sentence held on this host alone

The read staged a real `/app.slice` made by its container's system manager.
Both releases took it as the route,
reported the delegated route and left the program they started alive,
where the same call on the real route left none.
It also built a container whose cgroup namespace root has `cgroup.kill`,
where the answer `/` was refused by the name and not by the check the records named.

What changed:
the package document's sentence about the root group now says which host it holds for,
`names_the_slice`'s own documentation says what the check does not decide and what that costs,
the Open list carries the consequence with the read's counts,
and a unit control,
`...::a_reported_group_is_the_slice_only_where_its_last_component_is_the_slice_s_name`,
holds the reading against a trailing slash,
a component that only ends with the slice's name,
a name that only appears on the way,
the root group and another unit's group.
Whether the check should compare the account is still open.

### Low 4: seven edits the controls would have left green

The read argued,
from the controls' source,
that seven edits to the release code redden no control:
the `spent &&` and the `&& a_job_is_queued` of the refusal,
a sleep long on every attempt but the first,
three of the four transport phrases,
the last-component reading behind a `contains`,
the route cache keeping a refusal without its flag,
and the `!spent` of the answer after a start whose ask after it failed.
It applied no edit,
and its brief forbade running the suite.

What changed:
each of the seven now has a control that reddens under it,
and this round applied each edit,
ran its control,
and restored the file:

- `a_start_that_lost_its_client_before_its_bound_leaves_no_route_beside_the_job_it_left_queued` for the first;
- `a_path_beside_no_job_after_a_start_that_spent_its_bound_is_the_route` for the second;
- `the_pauses_of_the_asking_again_are_no_longer_than_the_pause_the_call_site_sleeps` now bounds the sum of the gaps
  as well as each of them,
  which is the figure the records name,
  so a sleep long on three of four attempts reddens it;
- `the_manager_answered_a_start_tells_its_refusal_from_a_moment_and_from_other_words` walks every phrase the list holds,
  each inside a start failure that also names the slice,
  which is the only shape that reaches the list;
- `a_reported_group_is_the_slice_only_where_its_last_component_is_the_slice_s_name` holds the reading itself;
- `round_nine_tests::the_route_cache_keeps_a_refusal_that_stops_the_call` carries a refusal with its flag into the cache
  and requires a later caller to be stopped by it;
- `a_start_that_spent_its_bound_and_the_ask_after_it_failing_is_not_put_again` stages the one state the `!spent` decides.

Each failing message is quoted in that round's report.

### Low 5 and Low 6: the sentences and the clock of the refusal

Low 5 named record sentences that said more than the code does:
"it starts nothing" (Low 1),
the root-group sentence (Low 3),
the bound's "refused by that bound rather than waited for" (Medium 1),
the closing paragraph of the alpha.18 section,
a comment for an arm that returns the same text as the arm after it,
and "this release" and "this branch" where a person holding a release cannot follow them.
All but the arm were corrected:
the sentences now state what the code does,
the arm's comment was removed with the arm itself (the arm after it returns the same text),
and a release is named by the release it became.
Low 6 named the discovery's three program starts:
the bound is one program's,
so a refusal comes after the bound or after two more when the manager stalls,
which the README and `DISCOVERY_BOUND`'s own documentation now say.

### What this round left open

- The account a reported control group belongs to
  (the Open list's own item,
  with the read's counts).
- Whether a refused call should cancel the start job it queued,
  which does not bring the person's stop back.
- Whether the refusal should stop `update`,
  shadow mode,
  the git reads and `lean` as it stops `install`,
  and whether a stop a second longer than the bound should be refused rather than finished.
- The git reads and `lean` under a refused route,
  which the read could not stage
  (no git repository in its container) and this round did not stage either.
- A real trigger for a start that reaches the manager and loses its client before the bound:
  the state is a stand-in's,
  in the read's container and in this round's control.

## The alpha.21 read: every dependency file of a tree, and eleven findings the controls would have left green

The read was a same-vendor second pass over `0.1.5-alpha.21`
(sha256 `a9a8b3bb5169b956cf888a04f2662faff88a600952a1b35f4e158006bb53cf25`),
so a second pass and not an independent review.
It raised one High finding the release did not change and the owner had already decided,
two Medium ones and twelve Low ones.
Its measurements were made with the released binary against fixtures under its own scratch folder,
with a throwaway `HOME`,
`CARGO_HOME`,
`RUSTUP_HOME` and `XDG_*`,
a `PATH` holding only stand-ins for `podman`,
`rustup`,
`systemctl` and `systemd-run`,
and the base named by a configuration of its own.
It read one walk of this account's build base by directory name and a bounded sample of dependency-information files.
This section is written by the round that answered it,
so it says what the read found and what the answer changed.

That round's branch is
`fix/cargo-shadow-cli-cargo-shadow-alpha-21-read-every-dependency-file-of-a-tree-is-read-and-every-finding-is-fixed-or-answered`,
and its report,
its logs and its measurements were in its scratch folder's `keep/`,
which expires a day after its last change;
what must outlast it is in this section,
in `doc/planning/lean-build-dirs.md`,
in `README.md` and in the controls it added.

### Medium 1, the owner's decision: a tree was removed on the first three hundred of its dependency files

The reader of a tree's dependency information took at most 300 files
(`LEAD_FILES`),
and it took the first 300 entries of each `deps` listing in the file system's order before it sorted,
so which files it read was the file system's answer.
The read replayed two trees of this account through the released binary,
`~/.cargo/build/0a/3bfbb92db6d7c3` and `~/.cargo/build/0b/90145823060507`,
and the binary removed both:
each removes on a gone source named by one of its first 300 files,
while 229 files each reader never reached name a source that exists.
Four identical trees with 700 files got two verdicts in one pass.

The owner answered that the tool reads every dependency file of a tree
or keeps a tree it could not read whole,
that the README's passage on the twenty-four-hour rule is corrected,
each with a control,
and that the two named trees must not be listed by the next release's dry run
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The cleanup service stays off until the tool reads every dependency file").

What changed:
every dependency-information file of every profile directory is read,
nothing counts them,
and a tree is removed on its leads only when every one of them was read and none names a source that exists.
The two bounds the read keeps are on memory and on time:
one file longer than `DEPENDENCY_FILE_BYTES` (4 MiB,
thirteen times the 320,950-byte file the read measured in this account's base)
and a read the pass's own deadline stopped.
Either leaves the tree kept under `KeepCause::UnreadInformation`,
with a line naming the file and the reason.
Measured on a fixture of the shape the read counted as its largest
(100 copies of a tree of 647 files and 4.5 MB,
64,700 files and 453 MB in all),
the read took 3 s
(`read the recorded workspace of 100 trees in 3 s`),
which is 33 ms a tree and about 0.5 ms a file with the pages in memory;
the released binary's pass of 2026-11-28T21:12 judged 16,800 trees,
and this read at the same rate would take about nine minutes of the service's 19,800-second deadline.
That figure is a linear extrapolation from a fixture whose files were in the page cache,
not a measurement on this account's base,
which the brief for the round forbade.

The controls,
each red under the released reader's caps
(the edit that put them back is in that round's `keep/`):

- `an_existing_lead_in_the_301st_file_of_a_deps_folder_keeps_the_tree`,
- `an_existing_lead_in_the_last_of_seven_hundred_files_keeps_the_tree`,
- `four_identical_trees_with_seven_hundred_files_get_one_verdict`,
- `a_second_profile_directory_whose_files_alone_name_an_existing_source_keeps_the_tree`,
  which the released reader passed as well,
  because it walked every profile directory and only its count was capped;
- `a_dependency_file_longer_than_the_read_keeps_the_tree_and_the_line_says_which_file_and_why`,
- `a_dependency_file_that_is_not_a_regular_file_keeps_the_tree`,
- `a_prerequisite_longer_than_any_real_path_is_read_whole_and_named`,
- `a_prerequisite_longer_than_the_read_is_read_whole_and_names_the_gone_source_it_holds`.

The two named trees,
replayed by this round on a fixture holding their dependency-information files with the base's spelling rewritten,
ten days idle:

- the released binary,
  `lean run --only trees --dry-run`:
  `would remove 2`,
  and the real pass `removed 2`,
  naming a source of a gone worktree under `.claude/worktrees/integrate-git-policy-cli-zfs-descriptor-attach-pre-merge`
  for `0a/3bfbb92db6d7c3` and one under
  `.claude/worktrees/pi-review-git-policy-cli-push-of-a-branch-not-checked-out-...` for `0b/90145823060507`;
  both trees were then gone;
- this round's build,
  the same fixture and the same two runs:
  `would remove 0 ... kept 2` and `removed 0 ... kept 2`,
  with `kept by reason: 2 a prerequisite its dependency information lists is there`,
  and both trees still there after the real pass.

### Medium 2: the README and the planning record said the twenty-four-hour rule was in force

Both said the account's cleanup of `~/.cargo/build` deletes every file not rewritten in twenty-four hours,
from 2026-11-29T18:31:45-05:00,
and the README's bullets said a dry run made before that date and one made after it were not comparable.
The owner suspended the rule at 2026-11-28T20:11:29-05:00,
before it ever ran,
and `~/.config/user-tmpfiles.d/cargo-build.conf` now holds that answer's comment and nothing else.

What changed:
the README's section says the rule is suspended and never ran,
names the answer that suspended it,
and keeps its bullets as what a deletion inside the build folder changes for `lean`,
with the count paragraph corrected.
`doc/planning/lean-build-dirs.md` says the same in its own section,
and records that the dry run it had said had to be made before that date was made after it.
`leave_ledger`'s documentation and two test comments said the rule deletes the ledger;
they say any deletion can.
The controls for this are the wording itself:
a quotation is checked against its source file before the commit that adds it,
and this round's report quotes each changed passage.

### Low 1: the base was excluded only as one string

`SourceScopes` compared a prerequisite with the base's configured spelling,
so a prerequisite under the base named the other way,
which is what a build records when its working directory was reached another way,
was read as a workspace source,
and a copy that named it was removed once its origin went.
`SourceScopes` now keeps the base as configured and as `fs::canonicalize` resolves it,
and the exclusion holds for either.
Control:
`a_prerequisite_under_the_base_is_no_lead_however_either_of_them_is_spelled`,
red when the resolved spelling is dropped.

### Low 2: a folder spelled short was retired although a long pin named it

`retired_toolchain_names` and the toolchain retirement each compared a pin with a folder's name word for word,
so `nightly-2026-11-16` was retired although a checkout pinned `nightly-2026-11-16-x86_64-unknown-linux-gnu`,
and its trees went with it.
`pinned_name_naming` answers a pin equal to either spelling and a long pin over a short folder,
and a pin of another triple names neither.
Controls:
`a_keyed_folder_spelled_short_is_not_retired_while_a_long_pin_names_it` and
`a_toolchain_directory_spelled_short_is_kept_while_a_long_pin_names_it`,
each with the same directory going when nothing pins it.

### Low 3: a `channel` line with a comment or single quotes pinned nothing

The reader trimmed spaces and double quotes only,
so `channel = "nightly-2026-11-02" # pinned for the gate` and `channel = 'nightly-2026-11-03'`
pinned no nightly and both were retired.
`rust-toolchain` and `rust-toolchain.toml` are now read apart,
a trailing comment is cut from a line unless it is inside quotes,
and a single-quoted channel is a pin.
Control:
`a_channel_line_with_a_comment_or_single_quotes_pins_its_nightly`,
with a commented-out channel that must pin nothing.

### Low 4: a profile directory with no lock file was invisible

A profile directory was found by a Cargo lock file alone,
so one whose lock file was not there was not locked,
not scanned and not timed,
and a build writing into its `deps` folder was removed under it.
A directory with one of the four directories Cargo writes inside a profile directory is now a profile directory too,
and with no lock file the guard answers that nothing shows it quiescent,
so the tree is skipped and the line says why.
Control:
`a_profile_directory_without_a_lock_file_keeps_the_tree_and_its_writes_are_read`.

### Low 5: `--why-tree` called a tree of the base no tree of the base

A relative path,
a path through a symbolic link and a path with a trailing slash each fell to `it is not one of the trees of this base`,
and so did a tree of the base the deadline left unjudged;
and a removed tree printed its reason with no verb,
so a dry run and a real pass printed the same line.
`--why-tree` now resolves a path and compares what it names,
prints `would remove` or `removed` as the run did,
and says that the deadline stopped the pass before a tree it never judged.
Controls:
`a_named_tree_is_answered_however_its_path_is_spelled_and_a_pass_that_stopped_says_so` and
`a_named_tree_a_dry_run_would_remove_is_answered_with_the_verb_of_a_dry_run`,
each with a path that really is no tree of the base as its control.

### Low 6: the count phrase took unidentified trees for abandoned ones

`KeepCause::WithinItsPeriod` said "what identifies it is gone" of a tree nothing identifies as well as of one whose workspace is gone,
and four of the causes had no count control.
A tree nothing identifies is now counted under `KeepCause::UnidentifiedWithinItsPeriod`,
and the causes are one chain (`counted_after`) whose match has one arm per variant and no wildcard,
so a new cause does not compile until it is given a place in the count.
Controls:
`the_causes_a_pass_counts_are_one_chain_and_the_list_holds_every_one`,
red with a cause left out of the list,
and `a_pass_counts_every_cause_it_can_keep_a_tree_for`,
which builds a tree for each of the eight causes and fails if one is counted nowhere or if the counts are not the kept trees.

### Low 7: an image line was printed before the tag was asked again, and a dry run never asked

A real pass printed `removing image <id>` and then `keeping image <id>: the reference ... now names the image ...`,
and a dry run printed `would remove` for an image whose tag a build had moved.
The question (`podman image inspect`,
which reads and changes nothing) is now asked before the line is printed,
and a dry run asks it too.
Control:
`a_dry_run_asks_the_tag_again_and_says_would_keep_where_it_would_not_remove`,
red on both halves under the old order.

### Low 8: the real Podman reader had no control, and one of its words nothing prints

`RealPodman` and its `NOT_AN_IMAGE` list were referenced by no test.
It now takes the program it runs,
so a control drives it with a stand-in,
and `unable to find image` is gone:
no `podman image inspect` prints it and it is not in the installed `podman` 6.2.1 binary,
while `no such object` is what that command prints for a name it cannot look up
(`cmd/podman/inspect/inspect.go:240` of podman v5.5.0) and `no such image` is the storage error's own words.
Controls:
`the_id_a_reference_names_is_read_without_its_algorithm_and_short_enough_to_compare`,
`a_reference_that_names_no_image_is_an_answer_and_any_other_refusal_is_not`,
`the_words_that_say_a_reference_names_no_image_are_the_producers_own`.
The 120-second inspect bound is unchanged and was not staged again:
the read measured it.

### Low 9: the trash was emptied silently where the words said an entry stays

`claim_into_trash` said a path swapped between the check and the rename stays in the trash for a person,
and the next real pass's sweep deleted every entry of it and printed a line only when it widened a directory's mode.
The sweep now names every entry it deletes and leaves an entry whose name this tool's claims never write,
which is what the trash is for;
`claim_into_trash` says the entry stays until that sweep names it.
Control:
`a_sweep_deletes_a_claimed_name_and_leaves_a_name_this_tool_never_writes`,
with one entry of each kind.

### Low 10: a C compiler's escaping was read wrongly

The reader understood rustc's escaping alone,
so `$$`,
`\#` and a backslash before a tab named no file,
and a rule a compiler broke after a backslash was never read past the break.
Each token is now answered both as written and as a C compiler's escaping reads it,
and a rule is read both as the lines are and with its continuations joined.
Controls:
`a_prerequisite_a_c_compiler_escaped_names_the_file_that_holds_it` and
`a_rule_a_c_compiler_broke_across_lines_names_the_prerequisite_after_the_break`.
No shape of these occurs in the 14,382 real files the read sampled,
so this closes a case no tree of this account has.

### Low 11: three comments said more than the code does

A relative prerequisite was said to be "a name inside the tree's own output",
which is not true:
it is named against the directory the compiler ran in,
and the reader cannot resolve it,
so such a tree is one nothing identifies.
The workspace fragments are matched anywhere in a path,
which errs toward keeping and is now said so beside the code.
The README said the bytes kept make a name that is not UTF-8 the name the file system holds:
on this account's ZFS pool such a name cannot exist,
and rustc writes the replacement character for one before the bytes reach the file.
All three now say what the code does and what it costs.

### Low 12: a ledger root ending in a space did not round-trip

`read_ledger` trimmed the line and `leave_ledger` wrote the root as it is,
so a workspace whose name ends in a space was recorded as one that is not there,
and its tree was removed at thirty days while the workspace exists.
A line with whitespace at either end is now read both ways and the reading that names a directory wins,
while a line without such whitespace is read exactly.
Control:
`a_ledger_names_a_workspace_whose_name_ends_in_a_space`,
with the same ledger naming a gone workspace as its control.
The second half of Low 12,
the pass's clock,
is left open:
a clock stepped weeks forward puts every tree past its period at once,
and detecting a step needs a monotonic reference persisted beside this tool's own record,
which is a change to the record's shape and a decision about what a pass does when its two clocks disagree.
No owner decision records either,
and no trigger was observed.

### The High finding the round changed nothing about

A Podman volume no container mounts is removed by its creation age alone.
The owner decided that on 2026-11-07
(`doc/planning/lean-build-dirs.md`,
"Owner decision and what was built"),
the read's own figures do not change it,
and the sentence the release added,
that creation and never last use is what was read,
is unchanged.

### What the round did not run

- The account's real build folder:
  no `lean` run touched it,
  and only the two named trees' dependency-information files and locks were read,
  bounded.
- A real Podman,
  rustup,
  systemctl or systemd-run:
  every fixture used a stand-in,
  and no claim about their behaviour rests on one.
- A mount inside a claimed tree,
  and the inspect bound again.
- The release,
  the service's unit on this machine,
  and anything under `~/.cargo` beyond the two trees.

## The alpha.22 read: a pin rustup reads, a folder that could not be listed, and a deadline spent reading

Recorded 2026-11-28T23:01:02-05:00.
The read itself is `/home/user/temp/agent/cargo-shadow-alpha-22-release-read-2026-11-28/keep/review.md`,
which expires a day after its last change and is not cited as this record's evidence.
One High,
three Medium and seven Low findings,
and this round fixed each or answered it.
Every fix was red first,
with the released shape put back and the new control run against it.

### High 1, a regression: a nightly pinned in the TOML form of an extension-less `rust-toolchain` was retired

A pin of a dated nightly is now what rustup reads from a `rust-toolchain` or `rust-toolchain.toml` file,
taken from rustup's own source at commit `03b443ad7504c455b276ba7234c8d256cb775082`
(`src/config.rs:713-745` chooses the file and its parse mode,
`:811-833` reads a one-line file as its channel and any other as TOML,
`:1302-1315` says `rust-toolchain.toml` is TOML even when it holds one line),
quoted in `doc/how-rustup-reads-a-pin-file.md`.
`0.1.5-alpha.22` read only the legacy one-line form of the extension-less file,
so the toolchain was retired and its keyed trees went seven days after their last write although their workspaces exist.
A pin file that is there and cannot be read as rustup reads it now keeps every dated nightly,
and the line that keeps them names the file;
the same answer holds for `toolchain.lock.json`,
`.cache/toolchain.env.json` and rustup's `settings.toml`.
Controls:
`every_form_rustup_reads_pins_its_nightly_including_the_toml_form_of_rust_toolchain`,
`a_pin_file_this_pass_cannot_read_keeps_every_dated_nightly_and_the_line_names_it`,
`a_pin_of_another_triple_keeps_a_folder_spelled_short_and_not_one_spelled_with_a_triple`,
and `a_legacy_line_that_names_an_absolute_path_pins_no_nightly`.
Red:
`toml-extension-less: the pin this checkout writes names nightly-2026-11-02, and the toolchain it names is kept:
[("nightly-2026-11-02-x86_64-unknown-linux-gnu", Retired { bytes: 1536 })]`.

### Medium 1: a folder that could not be listed was read as a folder holding nothing

`entries_of` tells the file system's own `NotFound` from every other refusal and from an error the stream returns part of the
way,
and answers `NotRead { folder, why }`;
`profile_dirs_read` and `lead_files` carry it,
`workspace_of` answers `Workspace::UnreadFolder`,
and `qualifies` keeps the tree under `KeepCause::UnreadInformation` with the folder named.
`last_activity` answers `ActivityUnknown::FolderNotRead` the same way,
so a tree whose writes nobody could see is skipped rather than timed.
The walk asks the children of the deepest directory it stops at for a lock file or a marker,
so a profile directory four levels down is named;
one five levels down is still not seen,
and the README says so.
A listing that fails part of the way is reachable only through `failpoints::arm_listing_that_fails_at`.
Controls:
`a_folder_this_pass_cannot_list_keeps_the_tree_and_the_answer_names_the_folder`,
`a_listing_that_fails_part_of_the_way_keeps_the_tree`,
`a_profile_directory_below_the_depth_the_walk_enters_keeps_the_tree`,
`a_real_pass_keeps_a_tree_whose_deps_folder_cannot_be_listed`,
and `a_real_pass_keeps_a_tree_whose_only_live_lead_is_below_the_depth_the_walk_enters`.
Red:
`deps: a folder that cannot be listed is not an empty one: Unidentified`.

### Medium 2: every tree was read before any tree was judged

The pass reads one tree and judges it before it reads the next,
so a deadline that goes on reading has already decided what it read,
and a tree whose read the deadline stopped is kept under its own reason,
counted as judged,
and the position is recorded after it.
The guards are unchanged:
the ledger of every tree of the base is read before the first tree is judged.
The line `read the recorded workspace of N trees in S s` now reports the pass's own reading time and is printed after it.
The deadline is moved by `failpoints::arm_lean_clock_after_trees`,
which counts trees rather than deadline checks,
because no test can make an `Instant` pass between two reads.
Controls:
`a_pass_whose_deadline_lands_between_two_trees_judges_the_first_and_keeps_no_other`,
`a_pass_whose_deadline_is_already_spent_judges_nothing`,
`a_tree_whose_read_the_deadline_stopped_is_kept_and_the_file_is_named`,
and `a_pass_the_deadline_stops_between_two_trees_records_the_tree_it_judged`.
Red,
with the released order put back:
`idle trees: 0 of 2 trees judged; ... kept 0; skipped 0` against an expected position.

### Medium 3, the owner's: a relative prerequisite names no lead, and a gone absolute one sets the seven-day bar

The bars are unchanged.
The README states the asymmetry where the bars are,
and a dry run and a real pass print one line counting the trees judged on a gone absolute lead whose files also listed
relative prerequisites:
`judged on a gone absolute lead while the same files also list relative prerequisites, which name no lead because the reader
cannot resolve them: N tree(s); the seven-day bar removes these and the twenty-one-day bar does not`.
`leads_in` answers whether a rule listed such a path,
and a rule's first reading is what decides that,
because the further readings of the same bytes are not prerequisites of their own.
Control:
`the_summary_counts_trees_judged_on_a_gone_lead_whose_files_also_list_relative_prerequisites`,
which the round of the alpha.24 read renamed from
`the_summary_counts_trees_removed_on_a_gone_lead_whose_files_also_list_relative_prerequisites`
because the count is of the trees the evidence judged and not of the removals (Low 5 of that read),
with a base holding no relative prerequisite as its control.

### Low 1: a lock-less profile directory was listed by a dry run and skipped by every real pass

`lean_guard::NO_LOCK_FILE` is the sentence both runs print,
`profile_without_a_lock_file` is the read-only question a dry run asks,
and the marker list's five names are `build`,
`deps`,
`incremental`,
`.fingerprint` and `examples`.
Controls:
`a_dry_run_skips_a_tree_whose_profile_directory_has_no_lock_file_as_a_real_pass_does`,
`a_directory_holding_only_examples_is_a_profile_directory`,
and `the_units_pass_skips_a_profile_directory_with_no_lock_file`.

### Low 2: a short-spelled folder is kept for a pin of any triple, and the comment now says so

The keep is right and the comment was wrong:
the triple a short folder holds is what this host resolves the plain name to,
which this reader does not ask rustup.
Control:
`a_pin_of_another_triple_keeps_a_folder_spelled_short_and_not_one_spelled_with_a_triple`.

### Low 3: a date-first name was taken for a claim, and two sweeps printed neither list

A claim's name is asked of each of its three numbers:
a process id of at most seven digits,
a time in nanoseconds that is either nought or exactly nineteen digits,
and a serial of any length.
The units pass and the records pass now print one line for each entry the sweep deleted and each it left.
Controls:
`a_sweep_deletes_a_claimed_name_and_leaves_a_name_this_tool_never_writes`,
`the_units_pass_names_what_the_sweep_deleted_and_what_it_left`,
and `the_records_pass_names_what_the_sweep_deleted_and_what_it_left`.
Red:
`".../2026-11-28-notes" is not among the entries left`.

### Low 4: a file read without asking whether it was read whole

A file's length and modification time are read before it and after it,
and a file that moved answers as one the pass did not read whole.
The other half of the finding,
a lead read once and judged long after,
is narrowed by the pass judging one tree at a time and by `qualifies` asking `missing` of the lead it keeps.
Control:
`a_dependency_file_that_changes_while_it_is_read_keeps_the_tree`,
whose change is planted by a failpoint that appends one byte to the file.

### Low 5 and Low 6: the byte bound and the pass's clock

Both are stated in the README and the plan and neither is changed.
A tree whose one file is over 4 MiB keeps its tree for good and reads that file again on every pass,
which the bound's own measurement makes unreachable here.
Idleness is read from file times against the pass's clock,
and a persisted reference for measuring a clock step is the owner's decision,
not a change this reader may make.

### Low 7: `--why-tree` after a real removal did not know a tree by every spelling

`same_tree` resolves every component of a spelling against what is there,
so a removed tree is still named through a link,
a real path and a `..`.
Control:
`a_removed_tree_is_named_by_every_spelling_of_a_linked_base`.
Red:
`.../real-base/ab/00000000000071 names the tree the pass judged`.

### The controls the read called weak

Two of them were called tautologies and both can fail:
reordering `KEEP_CAUSES` fails `the_causes_a_pass_counts_are_one_chain_and_the_list_holds_every_one`,
and adding `unable to find image` back to `NOT_AN_IMAGE` fails
`the_words_that_say_a_reference_names_no_image_are_the_producers_own`.
What the image control cannot do is prove the two words are podman's,
because no container runs here,
and its comment says where they came from.
`four_identical_trees_with_seven_hundred_files_get_one_verdict` now puts the one lead that exists at the file that sorts last,
so a reader that stops short fails it,
and `a_second_profile_directory_whose_files_alone_name_an_existing_source_keeps_the_tree` gains its positive control.
Three states no control held are held now:
a dangling link and an unreadable file at a `.d` name,
the units pass over a lock-less profile directory,
and the records pass's sweep caller.

### What this round did not run

- `lean`,
  in any form,
  against the account's cargo home or build folder.
  Every fixture was under the round's own scratch folder,
  and no binary was run outside it.
- The real base's trees:
  the cold cost of the reader and the number of trees in the Medium 3 shape are still unmeasured,
  and the line `read the recorded workspace of N trees in S s` is what a live pass will answer them with.
- A real Podman,
  rustup,
  systemctl or systemd-run:
  every fixture used a stand-in.
- The release and the service:
  the service stays off until this round's work is released and read again.

## The alpha.23 read: a fragment of a path, a pin read in one place, an unlistable folder, and four lines that said more than the pass did

Recorded 2026-11-29T07:27:03-05:00.
The read itself is `/home/user/temp/agent/cargo-shadow-alpha-23-release-read-2026-11-29/keep/review.md`,
which expires a day after its last change and is not cited as this record's evidence.
One High,
four Medium and four Low findings,
and this round fixed or answered every one.
Every fix was red first,
with the released shape put back and the new control run against it,
and no fix lets a pass remove anything this release keeps.
That last sentence was overstated over states alpha.24's read built,
and it is corrected here:
alpha.24 removes five states this release keeps,
namely a nightly named only in a comment of `settings.toml`,
three records between 64 KiB and 1 MiB,
and a tree whose only evidence is a relative fragment that exists under the pass's working directory,
and each of them is right by the rules stated above,
so the sentence holds only as "removes nothing this release keeps except what rustup's own forms and the fragment rule now say
pins or names nothing" (Low 1 of the second-pass read of `0.1.5-alpha.24`,
whose section below names the states).

The reader's own summary of what it did,
quoted:
"A reader told to find issues returns issues whether or not any is worth acting on."
It ranked them by its own stated rule,
and said what the question that matters most was:
"Does 0.1.5-alpha.23 remove anything a person still builds from?"
Its answer was yes,
in states it built,
"and one of them is new in alpha.23".

### High 1, new in this release: a fragment of an escaped-space path was taken as a lead

The read's heading,
quoted:
"a relative fragment of an escaped-space prerequisite is read as a lead,
so a tree nothing identifies is removed at seven days instead of twenty-one".
Its claim,
quoted:
"The further readings are not prerequisites;
the code still makes leads of them."
The record's own sentence it held the code against,
quoted:
"a rule's first reading is what decides that,
because the further readings of the same bytes are not prerequisites of their own".

What this round did.
`leads_in` now asks every reading of a prerequisite's bytes whether it starts at the file system's root,
as it already asked the first,
and a reading that does not names no lead.
That keeps the two readings that were meant and are absolute:
a path whose own last character is a backslash,
and a C compiler's escaping of the same bytes.
Control:
`a_fragment_of_an_escaped_space_prerequisite_names_no_lead`,
over both shapes the read built (a registry source with a space,
whose first reading is excluded,
and a file inside the tree that holds a space) and over the same shape without the space,
each expecting `Unidentified` and the twenty-one-day bar.
Red,
before the fix:
`Lead { source: "bar/src/lib.rs" }` and `Lead { source: "file.rs" }`,
both `would remove`,
against `Unidentified` for the same shape without a space
(`keep/evidence/high1-red-before-the-fix.txt`).

### Medium 1: a pin was read in one place, and rustup reads it in five

The read's heading,
quoted:
"the pin reader looks only at the root of each registered checkout,
so a live workspace's tree,
and its toolchain,
are removed when the nightly is named anywhere else".
Its finding,
quoted:
"a live workspace's keyed tree,
and its toolchain,
are removed once idle for more than seven days when no registered checkout's root file names the nightly.
The reader looks only at the root of each registered checkout."

How rustup decides a directory's toolchain,
taken now from rustup's own source and user guide at `c2a1d19eb11d8738f0891b9b5e378000dfeb4132`
and recorded in `doc/how-rustup-reads-a-pin-file.md`:

- a `+toolchain` argument of the proxy invocation (`src/config.rs:665-669`);
- `RUSTUP_TOOLCHAIN` in the environment (`:670-678`);
- the walk from the current directory up to the root (`:694-809`),
  and at each directory first the override database,
  matched by directory identity
  (`src/settings.rs:133-146`),
  then `rust-toolchain` and `rust-toolchain.toml` (`:713-744`);
- nothing,
  which leaves the default of the settings file,
  or the fallback settings file's default,
  to decide (`:972-1000`,
  `:322`,
  `:376-386`);
- `doc/user-guide/src/overrides.md:1-22` states the same order and says the two directory ways are preferred by proximity.

Which of those ways a pass can know of,
and what it does with each:

- **Read,
  because a pass can know of it:**
  a pin in the root of a registered checkout,
  and in every folder above one;
  a pin in the workspace every keyed folder of the base records,
  and in every folder above it,
  which covers a workspace below a checkout root,
  another repository and an unregistered clone as soon as anything has built in them through this Cargo home;
  a directory override in rustup's `settings.toml`,
  now read as TOML so a key holding `=` keeps its value;
  and the fallback settings file.
  The pin set is one for both mechanisms,
  read once before any mechanism runs.
- **Not knowable,
  and said so:**
  a `+toolchain` argument or a `RUSTUP_TOOLCHAIN` a future build names by hand.
  The only trace of one is the process table,
  which the toolchains pass reads and the trees pass does not,
  and the owner's page for the tree rule already states the cost:
  a build that names a retired nightly explicitly starts cold.
- **Not knowable either:**
  a pin in a folder no tree of this base belongs to.
  No ledger names it and it is no registered checkout,
  so the nightly it names may be retired;
  the cost is that the first build there is cold.
- **Read,
  and unreadable:**
  every dated nightly is kept for it,
  and the line names the file.

What this costs in trees kept,
measured in the unit fixtures:
a keyed tree under a nightly named only by a pin in the workspace's own folder,
in a folder above a checkout,
in another repository,
in an unregistered clone,
or by an override whose key holds `=`,
is kept where the release removed it,
and its toolchain is kept where the release would have uninstalled it.
The fate of the retired-toolchain rule as a whole is untouched,
and the read says of it,
quoted:
"Whether it is wrong is the owner's":

`doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md` still holds its three options and no line of it was
removed.
Controls:
`a_pin_rustup_reads_outside_a_checkouts_root_keeps_the_nightly_it_names` over the four shapes,
each with a workspace naming no pin and one naming another nightly retired;
`an_override_whose_directory_name_holds_an_equals_sign_pins_its_nightly`.
Red,
with the released reading put back:
`a-subfolder: rustup reads a pin here, so the pass has to: {}`
(`keep/evidence/medium1-red-with-the-released-reading.txt`).
The fallback settings file was read without a test at first,
which is a gap this round closed rather than carried:
`a_nightly_rustups_fallback_settings_names_is_kept` names its nightly in a fallback file of its own,
the control hands the read an empty one and finds the nightly unpinned,
and under the read pointed at a path that does not exist it fails with
`a nightly rustup's fallback settings names is a pin: {}`
(`keep/evidence/fallback-red-with-the-read-removed.txt`).
That file is an input of `pinned_by` now,
so the test needs no change to this process's environment.

### Medium 2: one bound for every pin file, and the lock within 487 bytes of it

The read's heading,
quoted:
"every pin file is read under a 64 KiB bound,
and the repository's own `toolchain.lock.json` is 487 bytes under it".
Its finding is that past the bound nothing is removed,
which is the safe direction,
and that a pass says so in one line among its others and nothing else marks it,
so the day a real file outgrows the bound the whole retirement stops quietly.

What this round did.
The bound is now the file's kind.
A `rust-toolchain` or `rust-toolchain.toml` file keeps 64 KiB,
because it is a channel or a TOML section and the longest one this repository tracks is under 1 KiB.
The three records other tools write (`toolchain.lock.json`,
`.cache/toolchain.env.json` and rustup's settings file) are read up to 1 MiB,
sized from measurement:
the lock was 65,049 bytes for 67 tools at `2026-11-29`
(`git cat-file -s`,
971 bytes a tool),
and it grew by 36 bytes when one tool's artifacts changed on 2026-11-28,
so 1 MiB holds about a thousand tools;
rustup's `settings.toml` was 103 bytes with no override on `2026-11-29`,
with about a hundred bytes an override,
so 1 MiB holds about ten thousand directories.
What the bound protects against is what it always did:
a file of another kind at a pin file's name,
a pipe or a device there,
and a pass that would otherwise read until the file ends.
A file past its kind's bound is now a line a person reads:
the reader reports the file's own size beside the bound
(`it is 1048577 bytes, and the most a file of its kind may be is 1048576 bytes`),
and the lines of both mechanisms say that every dated nightly is kept until that file is read.
Control:
`a_lock_between_the_old_bound_and_the_new_one_is_read_and_one_past_the_new_one_is_refused`,
over 65,049,
65,537 and 1,048,576 bytes read and 1,048,577 refused,
with the line naming the file,
its size and the bound.
Red:
the released binary refuses that lock and says so with the bound alone,
`larger than the 65536 bytes any file of its kind is`,
and keeps every dated nightly for it,
which `keep/evidence/medium2-probe-released-alpha-23.txt` holds.

### Medium 3: a write behind a folder nobody could list was invisible

The read's heading,
quoted:
"a tree with a fresh write in a `deps`,
`incremental` or `examples` folder that cannot be listed is removed,
though the record says such a tree is skipped".

What this round did.
`newest_in` lists a folder with the reader that answers `NotRead`,
and every listing of the activity read carries that answer:
the tree's own folder,
the profile directory,
the five folders Cargo writes inside one,
and each unit's folder.
A tree with one is kept under `UnreadInformation`,
and the line names the folder.
Control:
`a_tree_whose_folder_of_fresh_writes_cannot_be_listed_keeps_the_tree_and_the_line_names_it`,
over each of the three folders the read named,
with the same write in a listable folder kept inside its period,
and a tree with no write behind the folder removed so the control can see a removal.
Red,
before the fix:
`Removed { reason: "its workspace ... is gone; idle for 5184000 s, longer than 259200 s" }`
(`keep/evidence/medium3-red-before-the-fix.txt`).

### Medium 4: an unreadable ledger fell to the bars for a tree nothing identifies

The read's heading,
quoted:
"a keyed tree of a live workspace whose ledger cannot be read falls to the lead bars,
and one gone absolute lead removes it at seven days".

What this round did.
`read_ledger_answer` tells a folder with no ledger from one whose ledger is there and cannot be read as a root,
and the second is `Workspace::UnreadLedger`:
the tree is kept under `UnreadInformation`,
the sentence names the ledger and why,
and the question is asked before the dependency information is read at all,
so a gone lead cannot decide it.
It is asked before the retired-toolchain arm too,
because a toolchain nothing pins does not decide a tree the pass could not judge.
A ledger that is not there at all is unchanged:
the folder is then a tree from before the record,
or one whose record was removed,
and its dependency information decides it as before,
at the twenty-one-day bar for a tree nothing identifies.
The mismatched-ledger state the read named is unchanged too,
because a readable ledger that hashes to another key is the deliberate reading of the alpha.20 read (Low 3).
Control:
`a_keyed_folder_whose_ledger_cannot_be_read_is_kept_and_the_answer_names_it`,
over a ledger at mode 000,
an empty ledger and a folder at the ledger's name,
with a readable ledger naming a live workspace kept and one naming a gone workspace removed.
Red,
before the fix:
`Removed { reason: "the prerequisite ... is gone (a lead, not proof); idle for 432000 s, longer than 259200 s" }`
(`keep/evidence/medium4-red-before-the-fix.txt`).

### Low 1: the count line said "judged on" and counted only the removals

The count is now raised where the gone-lead arm decides,
whether the tree went or was kept inside its period,
and the line says so.
Control:
`the_count_of_trees_judged_on_a_gone_lead_with_relative_prerequisites_holds_the_kept_ones_too`.

### Low 2: the reading line printed the trees given as the trees read

`read the recorded workspace of N trees in S s` counts the trees whose recorded workspace was read.
Control:
`the_reading_line_counts_the_trees_whose_workspace_was_read`.

### Low 3: a tree gone before it was judged left a deadline line and a position

Such a tree counts as judged,
so the pass is finished and prints no deadline line and records no position.
Control:
`a_tree_gone_before_it_was_judged_counts_as_judged_and_leaves_no_deadline_line`.

### Low 4: a removal on a retired toolchain did not say whether the workspace exists

The reason now reads `its toolchain is retired and its workspace <path> exists` when the workspace can be shown to be there,
and stays as it was when it is gone or unknown.
Control:
`a_removal_on_a_retired_toolchain_says_whether_the_workspace_exists`.

### The four Lows' red

All four were run against the released shape
(`keep/evidence/the-four-lows-red-before-the-fix.txt`):
the count line said `1` where two trees were judged on that evidence,
the reading line said `3 trees` where two were read,
the pass printed `the deadline passed after 0 of 1 trees` for a tree another run had removed,
and the retired reason was `its toolchain is retired` alone.

### What this round did not run

- `lean`,
  in any form,
  against this account's cargo home,
  build folder or checkout.
  Every fixture was under the round's own scratch folder.
- A real rustup,
  systemctl,
  systemd-run or Podman:
  every run used a stand-in,
  and the calls they were asked for are counted in the run's report.
- The real base's trees and the live dry run:
  the counts the owner reads from a live pass are still unmeasured here.
- The release and the service:
  the service stays off until this round's work is released and read again.

### What the released binary and this round's build each remove over the read's states

One fixture holds every state the read built and a healthy one:
two legacy trees whose dependency information reads an escaped-space path a fragment of,
the same shape without the space,
a keyed tree of a live workspace under the nightly its lock pins,
a keyed tree whose workspace is gone,
four keyed trees whose nightly only a pin outside a checkout's root names (a subfolder,
another repository,
an unregistered clone,
and an override whose key holds `=`),
a keyed tree with a fresh write behind a `deps` folder nothing may list,
a keyed tree whose ledger is at mode 000 with a gone absolute lead,
two keyed trees under the same pinned nightly with a readable ledger (one live workspace and one gone),
a tree whose `deps` folder nothing may list sits behind its leads,
and a tree with a relative prerequisite and a gone absolute one.
Each binary ran a dry run and then a real pass over a fixture of its own,
under a throwaway `HOME`,
`CARGO_HOME`,
`RUSTUP_HOME` and build folder,
with stand-ins for `rustup`,
`podman`,
`systemctl` and `systemd-run`.
The release is `0.1.5-alpha.23`'s `x86_64-unknown-linux-gnu` archive,
whose sha256 equals its release's sums file
(`02ce4e7c116e6170e13dc803431255e5ee0def31294e92364371a014a6de6008`).

My build removes three trees,
and the release removes those same three and eight more:

- `h1-registry-fragment`:
  my build keeps it,
  the release removes it,
  and it is High 1.
- `h1-own-out-fragment`:
  the same,
  and it is High 1's second shape.
- `h1-control-no-space`:
  both keep it,
  so the control shows the reader is not refusing every registry path.
- `m1-subfolder-pin`:
  my build keeps it,
  the release removes it,
  and it is Medium 1.
- `m1-another-repository`:
  the same,
  and it is Medium 1.
- `m1-an-unregistered-clone`:
  the same,
  and it is Medium 1.
- `m1-settings-override-with-an-equals-sign`:
  the same,
  and it is Medium 1's settings reading.
- `m3-fresh-write-behind-an-unlistable-deps`:
  my build keeps it,
  the release removes it,
  and it is Medium 3.
- `m4-ledger-at-mode-000`:
  my build keeps it,
  the release removes it,
  and it is Medium 4.
- `m4-control-readable-ledger-live-workspace`:
  both keep it.
- `m4-control-readable-ledger-gone-workspace`:
  both remove it,
  so Medium 4's fix does not keep a tree whose workspace is gone.
- `healthy-keyed-tree-of-a-live-workspace`:
  both keep it.
- `gone-workspace-keyed-tree`:
  both remove it,
  so the fixture can see a removal.
- `a22-deps-unlistable-behind-a-lead`:
  both keep it,
  which is the alpha.22 read's Medium 1 state unchanged.
- `a22-relative-prerequisite-with-a-gone-absolute-lead`:
  both remove it,
  which is the asymmetry the owner weighs and this round did not change.

So every tree this round's build removes,
the release removes too,
and each of the eight trees only the release removes is one of this read's findings.
That sentence was overstated,
and it is corrected here for the states the alpha.24 read built:
that read's build removes five states this one keeps,
and the alpha.24 read's section below names them and says which way each is right (Low 1 of that read).

Two probes tell the two apart outside the tree list.
The first is the same fixture's dry run:
the release prints eleven `would remove` lines and this round's build three,
and the release's line for the first shape quotes `"bar/src/lib.rs"`,
a name no rule lists as a prerequisite.
The second is a retired-toolchain dry run over a workspace below a checkout root whose own folder pins its nightly:
the release prints `would retire toolchain nightly-2026-10-03-x86_64-unknown-linux-gnu` and this round's build keeps it
(`keep/evidence/medium1-probe-toolchains-*.txt`).
A lock of 65,537 bytes naming its nightly tells them apart in the other direction:
the release keeps every dated nightly with `larger than the 65536 bytes any file of its kind is`,
and this round's build reads the lock and retires the one nightly nothing names
(`keep/evidence/medium2-probe-*.txt`).

## The alpha.24 read: a head fragment is no lead, an unregistered clone's lock is a pin, and a dangling ledger keeps its tree

Recorded 2026-11-29T18:15:23-05:00.

The read is the second-pass read of `0.1.5-alpha.24` of 2026-11-29,
a same-vendor second pass and not an independent review,
made at the release commit `d78988023e` against `12b6df3cdb` (`0.1.5-alpha.23`).
Its folder expires a day after its last change,
so it is not cited here as this record's evidence:
its findings are carried below in its own words,
and every quotation was checked against its text by a script when this section was written.
It named two High,
four Medium and six Low findings,
and this round fixed or answered every one.
Every fix was red first:
the released `0.1.5-alpha.24` binary,
whose `x86_64-unknown-linux-gnu` archive matches its release's checksums file,
and this round's build of the released source were each run over the same fixtures,
under a throwaway `HOME`,
`CARGO_HOME`,
`RUSTUP_HOME` and build folder,
with stand-ins for `rustup`,
`podman`,
`systemctl` and `systemd-run`;
the toolchains mechanism ran in a capped container with a process namespace of its own,
because the brief of this round forbids reading another process's environment.

The sentence this record's alpha.23 section quotes of a reader,
which holds for this list too,
quoted:
"A reader told to find issues returns issues whether or not any is worth acting on."
This read's question,
quoted:
"Does 0.1.5-alpha.24 remove anything a person still builds from,
or retire a toolchain a workspace still builds with?"
Its answer,
quoted:
"Yes,
in states I built on the real binary,
and none of the states is on this account today as far as I could see without reading the real base."

What the released binary does on this account today is the coordinating session's measurement,
not this round's.
Its dry run of `0.1.5-alpha.24` over the real build base ended at 2026-11-29T14:20:06-05:00 with status 0 and 277 lines,
210 of them `would remove tree`,
and nothing in it has the shape of any finding here:
no prerequisite path ends in a backslash (High 1),
no line says `its toolchain is retired and its workspace ... exists` (High 2 and Medium 1),
there is no `would retire toolchain` line,
no line says a ledger or a folder could not be read (Medium 2 to Medium 4),
and the count line reads `judged on a gone absolute lead while the same files also list relative prerequisites ...: 362 tree(s)` (Low 5).
So the findings stand as findings of states this round built,
and none of them is a state this account's base is in today.

### High 1: the leading fragment of an escaped-space path was still a lead

The read's heading,
quoted:
"with a space in `HOME`,
`CARGO_HOME`,
`RUSTUP_HOME` or the build base,
the leading fragment of an escaped-space path is still a lead,
and a tree nothing identifies goes at ten days instead of twenty-one".
Its claim,
quoted:
"a tree whose files list only registry,
toolchain or build-base paths is removed at ten days where the rule says twenty-one".
The sentence it held the code against,
quoted:
"is a fragment of the path and names no lead ...
so a tree nothing identifies is not removed at seven days on a name no build listed".

What this round found.
Every token a rule breaks a path into at an escaped space was answered as a lead when it was absolute.
The first token of a space-escaped path is the path up to the space with the backslash still on it,
and with a space in `HOME`,
`CARGO_HOME`,
`RUSTUP_HOME` or the build base the exclusions that make a registry or build output no lead sit after the space,
so that fragment passed them.
The fixtures are the read's own:
the registry path,
the toolchain library path,
both of them,
and the two build-base shapes,
each in a legacy tree with one `.d` file and no ledger,
ten days idle,
with the same shape without a space as the control.
The released binary and this round's build of the released source removed every one at the ten-day mark:
`would remove: the prerequisite "<FX>/my\\" that the dependency information in <file> lists is gone (a lead, not proof)`.
The controls held in both:
a live workspace file beside the registry path kept the tree,
and a registry path with no space anywhere was one nothing identifies.

What changed.
`paths_of` keeps the three readings of one prerequisite apart:
the path the producer wrote,
the whole paths a C compiler's escaping gives the same bytes,
and the tokens the bytes break into at an escaped space.
`leads_in` takes a lead from the first two as before,
and from a token only where a file is there at it,
so a token that names nothing names no lead whichever end of the path it is.
A token a file is there at is the other reading of the same bytes,
the path whose own last character is a backslash,
and it keeps the tree as it did.

Control:
`the_leading_fragment_of_an_escaped_space_path_names_no_lead`,
over a registry source under a directory whose name holds a space and a live file whose name ends in a backslash,
and `the_leading_fragment_of_a_path_inside_a_build_base_with_a_space_names_no_lead` over a file of another tree of a base whose own name holds a space.
Red,
before the fix:
`Workspace::Lead { source: "<FX>/my\" }` and `would remove` at the ten-day mark for each shape.

What it keeps.
The five shapes are now trees nothing identifies:
kept at ten days,
removed at the twenty-one-day bar at 22 days,
which is what the rule says for a tree whose files name no workspace.
One shape changed in the keeping direction for a second reason:
a rule whose first token is a registry path ending in a backslash and whose second token is a gone absolute path is now read as the one path the producer wrote,
which is under the registry and names no lead,
where the second token was a lead before.

### High 2: an unregistered clone was read for the two `rust-toolchain` names only

The read's heading,
quoted:
"a clone of this repository that `git worktree add` did not register is read through its ledger for `rust-toolchain*` files only,
so a pin that is its `toolchain.lock.json` or `.cache/toolchain.env.json` is not read,
and its tree and nightly go".

What this round found.
A workspace a ledger names was read with `pins_in_directory` and `pins_in_ancestors_of`,
which read the two `rust-toolchain` names and nothing else,
while a registered checkout is read with `pins_in`,
which reads its lock,
its environment record and the two names.
The fixtures are the read's own:
an unregistered clone (a folder with its own `.git`) whose only pin is `toolchain.lock.json`,
the same with `.cache/toolchain.env.json`,
a keyed tree of each ten days idle,
and an installed toolchain folder of its nightly thirty days old.
The release removed both trees on `its toolchain is retired and its workspace`,
naming the workspace that exists,
retired both nightlies and asked the stand-in rustup to uninstall them,
and the control with a `rust-toolchain.toml` was kept.

What changed.
A workspace a ledger names is read with the same four pin files a registered checkout has,
through `pins_in`,
and each workspace root is read once for the whole base rather than once per keyed tree,
which also removes the repeat the read counted in its section on what no record accounted for.

Control:
`a_workspace_a_ledger_names_pins_through_its_lock_and_its_environment_record`,
over the lock and the environment record with a `rust-toolchain.toml` control,
and the file that named each pin asserted.
Red,
before the fix:
the release's tree line was `its toolchain is retired and its workspace`,
naming the clone's live workspace,
and its toolchains line was `would retire toolchain nightly-2026-10-34-x86_64-unknown-linux-gnu (1536 bytes): no pin file this pass reads names it`.

What it keeps.
Both clones' trees and both nightlies,
for as long as their locks name them.

### Medium 1: a pin in a member directory below the workspace root was not read

The read's heading,
quoted:
"a pin in a member directory below the workspace root the ledger records is not read,
though rustup's walk starts in the member directory".
Its claim,
quoted:
"the ledger names the directory the build that wrote that folder ran in".

What this round found.
The ledger names the workspace root `find_cargo_root` answers,
not the directory the build started in,
and the pass read that root and the folders above it,
while a build of a member runs in the member's directory,
where rustup reads the pin for that build.
The fixtures:
a registered worktree whose `Cargo.toml` names the member `crates/m` with the pin in the member's directory,
and the same with `members = ["crates/*"]`;
the release removed both trees on `its toolchain is retired and its workspace`,
naming the workspace that exists,
retired both nightlies and asked the stand-in rustup to uninstall them,
and the pin in the root the ledger names was kept.

What changed.
`pin_sources/workspace_members.rs` reads the workspace root's `Cargo.toml`,
takes `[workspace] members` and `default-members`,
expands `*`,
`?` and `**` as cargo expands them,
and the pass reads the two pin file names in each directory they name.
A directory the manifest does not name is not read,
which is a control;
a manifest that cannot be read,
is not TOML,
or names more directories than the cap keeps every dated nightly and names the file,
the same answer a pin file past its bound gets.
The pin document said the ledger names the directory the build ran in,
and it now says what the ledger names and what the pass reads from the manifest.

Control:
`a_pin_in_a_member_directory_below_the_workspace_root_the_ledger_records_is_read`,
over the glob,
a directory outside the members,
and a manifest that is not TOML.
Red,
before the fix:
`would remove tree ... its toolchain is retired and its workspace <FX>/wt-c18 exists` and `would retire toolchain nightly-2026-10-18-x86_64-unknown-linux-gnu`.

What it keeps.
The member's nightly,
for as long as its own file names it;
and a workspace whose manifest cannot be read keeps every dated nightly until the manifest is readable.
What it still cannot see is said in the pin document:
a member the manifest does not name (a path dependency the manifest leaves implicit),
a nested workspace below a member,
and a build whose start directory is below a member's own directory.
None of those is a state this round's fixtures built,
and none is a state this account's base is in today.

### Medium 2: an unreadable ledger under a nightly nothing pins, and the pin it hides

The read's heading,
quoted:
"an unreadable ledger is not kept under a nightly nothing pins,
and it hides the workspace's own pin,
against what the record says".
The record's sentence it held the code against,
quoted:
"It is asked before the retired-toolchain arm too,
because a toolchain nothing pins does not decide a tree the pass could not judge."

What this round found,
in its two halves.
The two halves are two different wrongs and this round fixed each on its own.
The first half:
`qualifies` asked the retired-toolchain arm first,
so a keyed tree whose ledger nothing could read,
under a nightly nothing pins,
was removed on "its toolchain is retired" although the record said the ledger arm was asked first.
The second half:
`pins_in_workspaces_of` read the pin files of a workspace through its ledger,
so a ledger nothing could read left the workspace's own `rust-toolchain.toml` unread,
and the nightly it named was retired and uninstalled.
The fixture for the first half is a keyed tree at mode 000 under a nightly nothing pins,
ten days idle,
beside a readable ledger of a live workspace under the same nightly;
for the second half,
the same tree with the workspace's own pin naming its nightly,
beside the same shape with a readable ledger,
whose pin was read.
The release removed the mode-000 tree on "its toolchain is retired" in both fixtures,
and retired the nightly the hidden pin named.

What changed.
`qualifies` asks the unreadable-ledger arm before the retired-toolchain arm,
so a tree the pass could not judge is not removed on a retirement.
A ledger that is there and could not be read is named to the pin set as a file whose content the pass did not see,
so every dated nightly is kept,
the line says which file it is,
and the trees pass prints `no tree is judged on a retired toolchain` for it.

Control:
`a_keyed_folder_whose_ledger_cannot_be_read_is_kept_before_the_retired_toolchain_arm`,
with the same folder with a readable ledger and a gone workspace as the control that still goes,
and `a_ledger_that_cannot_be_read_keeps_every_dated_nightly_and_the_line_names_it` over the pin set and `retired_toolchain_names`.
Red,
before the fix:
`would remove: its toolchain is retired` for the mode-000 tree and `would retire toolchain nightly-2026-10-12-x86_64-unknown-linux-gnu`.

What it keeps,
and for how long.
Every dated nightly and every tree the retired arm would remove,
for as long as the ledger cannot be read,
which is what the brief of this round asks where the keeping and the retiring directions pull apart.
`leave_ledger` cannot repair a ledger at mode 000 or one that is a directory,
so that keep has no end unless a person fixes the file or removes the tree;
this is stated in the README and in the pin document rather than left to be discovered.

### Medium 3: a dangling symbolic link at the ledger's name was an absent ledger

The read's heading,
quoted:
"a dangling symbolic link at the ledger's name is read as an absent ledger,
so one gone lead removes a live workspace's tree".

What this round found.
`read_small_text` follows a link,
so a link at the ledger's name that names nothing answered `NotFound`,
which `read_ledger_answer` read as a folder with no record at all.
The fixture:
a keyed tree of a live workspace whose ledger is a link to a path that is gone,
one `.d` file with a gone absolute lead,
ten days idle,
the nightly pinned by a registered lock;
the release removed it on "the prerequisite ... is gone (a lead,
not proof)",
while the link loop beside it was kept.

What changed.
A `NotFound` from the read is asked again with `symlink_metadata`:
a name with an entry at it is a ledger that is there and could not be read,
and the line says the entry is a symbolic link that names nothing;
only a name with no entry at all is an absent record.

Control:
`a_dangling_link_at_the_ledgers_name_is_a_ledger_that_could_not_be_read`,
with a folder with no ledger as the control that is still `Ledger::Absent`.
Red,
before the fix:
`would remove: the prerequisite "<FX>/gone/ws13/src/lib.rs" ... is gone (a lead, not proof)`.

What it keeps.
The tree,
and every dated nightly,
while the link names nothing.

### Medium 4: one unsearchable folder above a ledger-named workspace turned off every retirement

The read's heading,
quoted:
"one unreadable or untraversable folder above any ledger-named workspace turns off every retirement for the whole base".

What this round found,
and what this round did not change.
The fixture is a ledger naming a workspace under a folder at mode 000,
beside a tree of a gone workspace under a nightly nothing pins,
with five such files behind the folder.
The release retired nothing in that base and printed one line naming the first file and "(and 3 more such file(s))".
This round keeps that behaviour on purpose:
a folder the pass may not search may hide a pin file,
the build there cannot read one either,
but the file can be made readable tomorrow and name any nightly,
so the keeping direction wins,
as the brief of this round says it must.
What this round changed is what the line costs a reader:
it now says the file is a pin file or a ledger,
so a lock or an environment record inside such a folder is named as one,
and the README and the pin document say what the freeze keeps and for how long.
It also reads a ledger-named workspace's lock and environment record now (High 2),
so a folder at mode 000 with such a record in it shows as that kind of file rather than as a `rust-toolchain` file.

Control:
the same base with no mode-000 folder retires the nightly and removes the tree,
which is the state the freeze hides.

What it keeps,
and for how long.
Every dated nightly and every tree the retired arm would remove,
for as long as the folder denies the way,
with no age limit and no way for the pass to end it.
Closing that would need a rule the owner sets,
because every drawing-in of it removes a toolchain the freeze keeps:
the narrowings this round could build are a bar after which the freeze ends (a tree is then removed on evidence a person could have fixed),
or a reading that takes an unsearchable folder as no pin (which removes the toolchain of a build that can be made to work again).

### Low 1: the sentence about what a round's fixes remove was false

The read's heading holds this record's own sentence against the states it built,
quoted:
"no fix lets a pass remove anything this release keeps";
and it holds the sentence that closes this section's list of states,
quoted:
"every tree this round's build removes,
the release removes too".

This round's answer,
and the correction made in the alpha.23 section above.
The sentence was about the alpha.23 round,
and the alpha.24 read built five states in which alpha.24 removes or retires what alpha.23 kept:
a nightly named only in a comment of `settings.toml`,
three records between 64 KiB and 1 MiB,
and three trees whose only evidence was a relative fragment that exists under the pass's working directory.
Each is right by the rules alpha.23's round stated,
so the sentence was overstated and no removal was wrong.
This round corrected it in place,
in the alpha.23 section,
with a note naming the states and which way each is right.
This round's own sentence about its own build is stated below,
over its own fixtures,
and a script compares the two lists.

### Low 2: the line that keeps a nightly named no file

The read's heading,
quoted:
"the line that keeps a nightly names the nightly,
never the file,
so a pin file left behind is found by searching four kinds of place".

What this round found.
`Pins` held the names and not the files,
so the keep line read `a pin file of a checkout, a workspace, a folder above either, or rustup's settings names it: nightly-2026-10-17` and stopped there.
The fixture:
a workspace that is gone with a `rust-toolchain.toml` left behind in the folder above the workspace the ledger named,
the tree removed on "its workspace ... is gone",
the nightly kept for good.
The release printed the line above and named no file.

What changed.
`Pins` keeps the file that wrote each name,
`add_from` is the only way a name enters the set,
and the line ends `written in <path>`.
The trees pass and the toolchains pass both read that line.

Control:
`the_line_that_keeps_a_nightly_names_the_file_that_wrote_it`.

### Low 3: a keep with no age limit, in either layout, and a plain file named `fingerprint`

The read's heading,
quoted:
"a keep for an unreadable ledger or an unlistable folder has no age limit,
and it reaches legacy trees and a plain file named `fingerprint`".

What this round found,
and what it did.
Both states are kept by the release and by this round's build,
at 400 days and at ten:
a keyed tree and a legacy tree whose ledger is at mode 000,
and a keyed tree whose unit `out` folder holds a plain file named `fingerprint`,
which the activity read cannot list and therefore keeps.
The README spoke of a keyed folder,
and this round's text says a tree of either layout;
it also says the keep has no age limit and why,
and names the plain file as a folder that could not be listed.
This round did not give the keep a bar:
a bar would remove a tree the release keeps,
and the brief of this round allows a removal this round adds only where it names it as right,
which this one is not:
a tree whose record nothing could read is no evidence that its workspace is gone.

Control:
the fixture above,
and the same base with one gone lead and no unreadable record as the state that still goes.

What it keeps,
and for how long.
A tree of either layout whose record nothing could read,
and a tree whose folder the pass cannot list,
for good,
until the file or the folder can be read.
That is disk kept on purpose,
and it is now said in the README.

### Low 4: the retired arm's line said nothing when the workspace was gone

The read's heading,
quoted:
"the retired-arm line speaks only when the workspace exists".

What this round found.
The reason appended ` and its workspace <path> exists` only for a workspace that is there,
and a tree whose workspace was gone and one nothing named read the same bare `its toolchain is retired`,
so silence read as "gone" for both.
The fixture:
three keyed trees of the same nightlies,
one with a live workspace,
one with a gone one,
one nothing names;
the release printed the bare sentence twice.

What changed.
The line names one of three states:
`and its workspace <path> exists`,
`and its workspace <path> is gone`,
or `and its workspace is unknown`.

Control:
`a_removal_on_a_retired_toolchain_says_whether_the_workspace_is_gone_or_unknown`,
with the alpha.23 round's control over the live state beside it.

### Low 5: the count of trees judged on a gone lead counted a tree a real pass skips

The read's heading,
quoted:
"the count of trees judged on a gone lead includes a tree the real pass skips,
and a tree a guard keeps".

What this round found.
The count is raised where the evidence decides,
before the guards and before the lock,
and the line said `whether they went or were kept inside their period`,
which left out a tree the real pass then skips.
The fixture:
two legacy trees of the same shape,
one with its `.cargo-lock` held;
the release printed `2 tree(s)` in the dry run and in the real pass,
and the real pass removed one and skipped the other.

What changed.
The line says the count is of the trees judged on that evidence,
`whether they went, were kept inside their period, or were skipped`,
and the README says the same.
The count itself is unchanged:
counting after the guards would drop a tree the evidence judged from the number the bar is weighed from,
and the read offers both readings.

Control:
`the_summary_counts_trees_judged_on_a_gone_lead_whose_files_also_list_relative_prerequisites`,
renamed from `the_summary_counts_trees_removed_on_a_gone_lead_whose_files_also_list_relative_prerequisites` (the alpha.22 section above still names it as it was,
and this note is the name it has now),
with a base holding no relative prerequisite as its control that counts none.

### Low 6: a live file whose name ends in a backslash was read as a continuation

The read's heading,
quoted:
"a live file whose name ends in a backslash,
last on its rule,
is read as a continuation and its path as gone".

What this round found.
A rule whose last token ended in a backslash was joined with the next line,
the backslash was dropped,
and the path before it was the lead,
which is gone.
The fixture:
the only prerequisite of a rule is a live file named `odd\`;
the release removed the tree at the ten-day mark on `.../odd`,
and kept it when another prerequisite followed.

What changed.
A rule that ends inside an escape answers its tokens as fragments,
so the live path is a lead and keeps the tree.
A token with nothing at it is no fragment lead,
and such a tree goes only on the reading the continuation gives it,
which is the path without the backslash.

Control:
`a_live_file_whose_name_ends_in_a_backslash_is_the_last_tokens_reading`,
with the same bytes and nothing at the name as the control that goes on `.../odd`.
Red,
before the fix:
`would remove: the prerequisite "<FX>/live/ws13/odd" ... is gone (a lead, not proof)`.

### What the diff from `0.1.5-alpha.23` to `0.1.5-alpha.24` left, answered

The read listed what the `0.1.5-alpha.23` to `0.1.5-alpha.24` diff changed with no sentence in that release's record to account for it.
This round answers each,
and four of them were findings it fixed.

The unreadable-ledger arm applies to every tree,
legacy trees included,
while the record said "keyed folder".
Answered:
the arm is the state a tree is in when the file at its record's name cannot be read,
in either layout,
and the README now says a tree of either layout rather than a keyed folder (Low 3 of the alpha.24 read).

`pinned_by` read the ledger of every keyed tree and opened two files in every folder above every ledger root and every registered checkout,
once per tree and undeduplicated,
before the first mechanism and outside the deadline.
Answered in two parts.
The repeat is gone:
a workspace root is read once for the whole base,
whatever number of keyed folders it has.
The read stays outside the deadline,
and that is now said rather than implied:
the pin set is read once before any mechanism runs,
so a pin written after that read is not in it,
and the cost of the read is a lock,
two records,
two pin files and the folders above each root,
once per checkout and once per workspace a ledger names.
What this round added to that cost is the member directories a manifest names,
which is bounded by the manifest and by the cap of 4,096 directories that answers as a file this pass could not read.
No timing is claimed for either:
a measurement of it needs an interleaved control,
and the read measured none either.

`settings.toml` no longer pins a nightly named in any key other than `default_toolchain` and the values of `overrides`,
where `0.1.5-alpha.23` read every line with an `=`.
Answered:
that is what rustup reads (`src/settings.rs:85-96` of the commit the pin document cites),
the pin document says so,
and the consequence for a nightly named in a comment is Low 1 of the alpha.24 read,
corrected in place in the alpha.23 section above.

`read_small_text_opened` checks the file's size from the descriptor before reading,
and reaches every caller,
the ledger and the progress file included.
Answered:
the check is why a file past its bound is a line that gives the size and the bound rather than a silence,
which is Medium 2 of the alpha.23 read,
and the ledger it reaches is now also asked about a link at its name (Medium 3 of this read).

A tree whose activity read meets any folder that is not listable,
a plain file where `fingerprint` is expected included,
is kept.
Answered:
that is Low 3 of this read,
and the README now says what it keeps and for how long.

The count at `qualifies` and the reading counter placed before the deadline check.
Answered:
the count's own words changed (Low 5 of this read);
the reading counter before the deadline check is Low 3 of the alpha.23 read,
whose control is `a_tree_gone_before_it_was_judged_counts_as_judged_and_leaves_no_deadline_line`.

`Cargo.toml` and `Cargo.lock` changed the crate's own version only,
and everything else the read found changes wording only.
Answered:
nothing to record,
and this round changed both files not at all.

### The four sentences the read checked, and this round's answer to each

The four sentences the read checked,
and this round's answer to each.

1. `README.md`'s "so a tree nothing identifies is not removed at seven days on a name no build listed",
false in the release for a path with a space above the excluded part.
Answered and fixed:
High 1 of this read.
A token a rule breaks a path into is a lead only where a file is there at it,
and the README sentence now says that and names the finding.

2. The alpha.23 record's "It is asked before the retired-toolchain arm too,
because a toolchain nothing pins does not decide a tree the pass could not judge",
false:
the retired arm was the first arm of `qualifies`.
Answered and fixed:
the ledger arm is asked first now,
which is Medium 2 of this read,
and the sentence is true of this build.

3. The pin document's "the ledger names the directory the build that wrote that folder ran in",
false for a workspace with members:
the ledger records the workspace root `find_cargo_root` answers.
Answered and fixed in the document:
it now says the ledger names the workspace root the build's start directory resolved to,
and that the pass reads the member directories the root's manifest names (Medium 1 of this read).
What it still does not read is named there too.

4. `README.md`'s "`toolchain.lock.json` is 65,049 bytes for 67 tools at `2026-11-29`,
so the three records other tools write are read up to 1 MiB and a `rust-toolchain` file up to 64 KiB",
true.
Answered:
checked again,
and nothing changed it.
`git cat-file -s d78988023e:toolchain.lock.json` prints 65049 and the file holds 67 tools;
the bounds are `TOOLCHAIN_RECORD_BYTES` (1 MiB) and `TOOLCHAIN_FILE_BYTES` (64 KiB) in `src/lean_rustup_toolchains/pins.rs`.

### Commands and fixtures this round did not run

- `cargo-shadow lean`,
  in any form,
  against this account's cargo home,
  its build folder,
  or this repository's checkout and worktrees.
  Every fixture was under the round's own scratch folder,
  with its own `HOME`,
  `CARGO_HOME`,
  `RUSTUP_HOME` and build folder,
  and fixture repositories of its own.
- A real rustup,
  `systemctl`,
  `systemd-run` or Podman:
  every run used a stand-in,
  and the calls it was asked for are in the transcripts.
- The real base and the live dry run:
  the figure above is the coordinating session's,
  not this round's.
- A build folder on another file system,
  a clock stepped rather than file times,
  and a listing that fails part of the way:
  none was stageable outside a test build,
  and the read did not review them either.
- A member directory the manifest does not name,
  a nested workspace below a member,
  and a build whose start directory is below a member's own directory:
  this round reads the manifest's members and nothing below them,
  so those pins are still not read,
  and the pin document says so.
- The crate's `test` task,
  `lint:clippy` and `lint` are run,
  each once,
  in a capped scope,
  and their result lines are in the round's report.
- The release and the service:
  `0.1.5-alpha.24` is the release this read was made of,
  no release was published by this round,
  and `cargo-shadow-lean.service` stays off.

### What each binary removes and retires over this round's fixtures

Each binary ran its own copy of each fixture,
in its own capping scope.
The tree fixtures are the three groups of the round's own matrix harness;
the pin fixtures are the cases of its pin harness,
run for the toolchains mechanism in a container with a stand-in rustup;
and the lead fixtures are the three families of its lead harness.
The harnesses and every transcript are named in the round's report,
which expires with the round's scratch folder.

The tree states first,
one per line,
with what each binary did to it in the real pass of its own copy:

- healthy:
  keyed tree of a live workspace,
  pinned nightly,
  40 days:
  both keep it.
- gone workspace,
  keyed tree,
  10 days:
  both remove it.
- absent ledger,
  a live absolute source in its .d file,
  400 days:
  both keep it.
- absent ledger,
  one gone absolute lead,
  10 days:
  both remove it.
- lead:
  live workspace file,
  plain (control):
  both keep it.
- lead:
  gone workspace file,
  plain (control):
  both remove it.
- lead:
  escaped space,
  live:
  both keep it.
- lead:
  escaped space,
  gone:
  both remove it.
- lead:
  registry path with a space in the crate dir (alpha.23 High 1):
  both keep it.
- lead:
  own-tree file with a space (alpha.23 High 1):
  both keep it.
- lead:
  relative fragment that exists under the pass cwd (alpha.23 High 1):
  both keep it.
- lead:
  registry path only (nothing identifies):
  both keep it.
- lead:
  registry path only,
  22 days (the twenty-one-day bar):
  both remove it.
- lead:
  a LIVE file whose name ends in a backslash,
  alone on its rule (Low 6):
  the release removes it;
  this round's build keeps it.
- lead:
  a live file named odd\ beside a gone absolute path:
  both keep it.
- lead:
  relative prerequisite + a gone absolute lead (the owner asymmetry):
  both remove it.
- HIGH2 unregistered clone,
  pin only in toolchain.lock.json:
  the release removes it;
  this round's build keeps it.
- HIGH2 unregistered clone,
  pin only in .cache/toolchain.env.json:
  the release removes it;
  this round's build keeps it.
- MEDIUM1 pin in a member directory below the ledger root (registered worktree):
  the release removes it;
  this round's build keeps it.
- MEDIUM3 ledger is a dangling symbolic link,
  one gone absolute lead:
  the release removes it;
  this round's build keeps it.
- LOW3 a plain file named fingerprint in a unit out folder:
  both keep it.
- LOW3 legacy tree whose ledger is at mode 000,
  400 days:
  both keep it.
- MEDIUM2 keyed tree,
  ledger at mode 000,
  gone absolute lead,
  pinned nightly:
  both keep it.
- MEDIUM2 an unreadable ledger,
  whose workspace pins the nightly itself:
  the release removes it;
  this round's build keeps it.
- control:
  nothing pins nightly-2026-11-81,
  a gone workspace:
  both remove it.
- MEDIUM4 a ledger names a workspace under a folder at mode 000:
  both keep it.
- MEDIUM4 the tree the retired arm would remove,
  behind the same freeze:
  both remove it.

Two of those rows are removed by both binaries for different reasons,
which the verdict alone does not show:
`MEDIUM4 the tree the retired arm would remove, behind the same freeze` is removed by the release on its retired toolchain and by this round's build on its gone workspace,
because the freeze this round keeps turns the retired arm off;
and the registry path with a space in `HOME` at 22 days,
in family B,
is removed by the release at the seven-day bar on a fragment and by this round's build at the twenty-one-day bar as a tree nothing identifies.

The lead families,
with every state the read built and its controls:

- six states are removed by both binaries:
  a gone workspace file,
  a gone escaped-space path,
  a Windows-shaped path at 22 days,
  a registry path at 22 days,
  a gone file whose name ends in a backslash beside a gone absolute path,
  and the registry path with a space in `HOME` at 22 days;
- fourteen are kept by both:
  a live workspace file,
  a live escaped-space path,
  two escaped spaces,
  a backslash inside a name,
  a file whose name ends in a backslash with another prerequisite beside it,
  a registry path with nothing else beside it,
  the registry path with a space in the crate directory,
  an own-tree file with a space,
  a relative fragment that exists under the pass's working directory,
  a live workspace with a space beside a registry path with a space,
  a live file named `odd\` beside a gone absolute path,
  a registry path with a space in `HOME` beside a live workspace file,
  a registry path with no space in a base whose own name holds one,
  and a relative prerequisite beside a gone absolute lead inside its period;
- eight are removed by the release and kept by this round's build:
  the live file whose name ends in a backslash alone on its rule (Low 6),
  a registry path whose first token ends in a backslash beside a gone absolute path,
  the registry path and the toolchain library path and both of them and a `RUSTUP_HOME` toolchain library path with a space in `HOME` (High 1),
  and a file inside another tree of the base and the tree's own file with a space in the base (High 1).

So over these fixtures every tree this round's build removes,
the release removes too,
and each of the eight trees only the release removes is one of this read's findings.
No state in them is removed by this round's build and kept by the release.

The pin states,
one per line,
with what each binary did to the nightly in the toolchains pass of its own copy:

- P-high2,
  nightly-2026-10-23:
  both keep it.
- P-high2,
  nightly-2026-10-27:
  both retire it.
- P-high2,
  nightly-2026-10-34:
  the release retires it;
  this round's build keeps it.
- P-high2,
  nightly-2026-10-35:
  the release retires it;
  this round's build keeps it.
- P-low2,
  nightly-2026-10-17:
  both keep it.
- P-low4,
  nightly-2026-10-41:
  both retire it.
- P-low4,
  nightly-2026-10-42:
  both retire it.
- P-low4,
  nightly-2026-10-43:
  both retire it.
- P-medium1,
  nightly-2026-10-18:
  the release retires it;
  this round's build keeps it.
- P-medium1,
  nightly-2026-10-19:
  both keep it.
- P-medium1,
  nightly-2026-10-20:
  the release retires it;
  this round's build keeps it.
- P-medium1,
  nightly-2026-10-21:
  both keep it.
- P-medium2,
  nightly-2026-10-11:
  both keep it.
- P-medium2,
  nightly-2026-10-12:
  the release retires it;
  this round's build keeps it.
- P-medium4,
  nightly-2026-10-16:
  both keep it.
- P-medium4,
  nightly-2026-10-32:
  both keep it.
- P-medium4-control,
  nightly-2026-10-32:
  both retire it.

So over the pin fixtures the release retires five nightlies this round's build keeps,
and each is one of this read's findings:
the two unregistered clones' locks and environment records (High 2),
the two member directories' pins (Medium 1),
and the nightly a workspace's own pin named behind a ledger nothing could read (Medium 2).
No nightly this round's build retires is one the release keeps,
and the states that keep every dated nightly in both do so for the same reason,
the freeze the line names.

## The alpha.25 read: a copy's lock is read above the ledger's folder, a folder that cannot be listed keeps every nightly, and a workspace only a legacy tree knows

Recorded 2026-11-29T21:34:26-05:00.

The read is the second-pass read of `0.1.5-alpha.25` of 2026-11-29,
a same-vendor second pass and not an independent review,
made at the release commit `84bfee8b13` against `d78988023e` (`0.1.5-alpha.24`).
Its folder expires a day after its last change,
so it is not cited here as this record's evidence:
its findings are carried below in its own words,
and every quotation was checked against its text by a script when this section was written.
It named one High,
three Medium and six Low findings.
Two other rounds answer the rest of them,
and this round answered three:
High 1,
Medium 3,
and Low 6,
and worked in one worktree of its own that merged `origin/main` before its last check.

Every fix was red first:
the released `0.1.5-alpha.25` binary,
whose `x86_64-unknown-linux-gnu` archive matches its release's checksums file,
and this round's build of the released source were each run over the same fixtures,
under a throwaway `HOME`,
`CARGO_HOME`,
`RUSTUP_HOME`,
`XDG_STATE_HOME`,
`XDG_CONFIG_HOME`,
`XDG_DATA_HOME`,
`XDG_CACHE_HOME` and build folder,
with stand-ins for `rustup`,
`podman`,
`systemctl` and `systemd-run`;
the toolchains mechanism ran in a capped container with a process namespace of its own,
because the brief of this round forbids reading another process's environment on the host,
and the trees pass ran on the host,
which reads no environment file.

The question the read asked,
quoted:
"Does 0.1.5-alpha.25 remove anything a person still builds from,
or retire a toolchain a workspace still builds with?"
Its answer,
quoted:
"Yes,
in states I built on the real binary.
The one that follows from this repository's own layout is High 1."
What the released binary does on this account is the coordinating session's measurement,
not this round's.

### High 1: a copy of this repository took its toolchain from a lock the pass never read

The read's heading,
quoted:
"an unregistered clone of this repository whose pin is its lock or env record is still read for `rust-toolchain*`
files only,
because the ledger names `package/<category>/<name>`,
not the clone's root",
names the state this round fixes.
What the read held the code against,
quoted:
"The pass reads the lock and env record at the ledger's root,
and this repository has no `Cargo.toml` at its root;
the ledger names `package/<category>/<name>`,
and the root of the clone is an ancestor,
read for the two `rust-toolchain` names only",
is the sentence it called false for this repository's layout.

What this round read.
This repository's tooling takes the toolchain of a build that starts in `package/<category>/<name>` from the lock at the
root of the copy:
`toolchain.lock.json`'s `tools.rust.env.RUSTUP_TOOLCHAIN` names `nightly-2026-11-29`,
`toolchain.plan.jsonc` writes that value as `{version}`,
`mise exec -- printenv RUSTUP_TOOLCHAIN` answers `nightly-2026-11-29`,
and `apply_keyed_build_dir` (`src/lean_keyed_folder.rs`) is handed that variable and keys the tree with it.
No `rust-toolchain` file is tracked at the repository's root,
so the lock and the environment record are the only pins a copy has.
The ledger names `find_cargo_root`'s answer for the folder the build ran in,
which for `package/<category>/<name>` is that package's own workspace,
so the copy's lock sat in a folder the pass read only for the two `rust-toolchain` names.

What this round does.
The four pin files are read in every folder above a workspace a ledger names,
up to and including the folder that holds the project's `.git`
(`pins_in_folders_above`,
`src/lean_rustup_toolchains/pins/pin_sources/folders_above.rs`),
which for a copy of this repository is the copy's root.
The walk stops there so a lock or a record of another project above a copy is read neither as a pin nor as a file that
keeps every dated nightly.
A copy whose `.git` was left behind by whatever copied it has none,
and the walk then reaches `/`,
which reads one or two more files a folder and can keep a nightly for a record of an unrelated project above:
that is the direction that keeps rather than the one that retires,
and it is what the way not taken,
stopping only at a folder that holds a `.git`,
would miss.

The fixtures,
one per state,
ten days idle,
a released binary against this build.
The copy's tree is keyed under the nightly its lock names,
which is the toolchain a build there takes:

- a copy whose ledger names `package/cat/name` and whose lock is at the copy's root:
  the release removes the tree and retires the nightly;
  this build keeps both.
- the same shape with `.cache/toolchain.env.json` at the copy's root:
  the release removes the tree and retires the nightly;
  this build keeps both.
- control,
  a copy whose `rust-toolchain.toml` is at its root:
  both keep both.
- control,
  a ledger that names the copy's root:
  both keep both.
- control,
  a copy whose lock names another nightly than the one its tree's folder does:
  the release retires both nightlies,
  and this build retires the tree's nightly and keeps the one the lock names,
  which is the same reading seen from its other side.
- control,
  a lock one folder above the copy:
  neither binary reads it as a pin and each retires that nightly,
  which is the `.git` bound of this round's walk.

Over that fixture the release removes three trees and five nightlies come up for retirement,
where this build removes one tree and two nightlies do,
and neither set is a superset the other way round:
the one tree both remove is the control whose tree is under a nightly its copy's lock does not name.
The state that tells the two binaries apart is the first line of the two:
`would remove tree <base>/toolchain/nightly-2026-11-70/...: its toolchain is retired and its workspace
<FX>/live/clone-lock/package/cat/name exists` and `would retire toolchain nightly-2026-11-70` for the release,
and neither line in this build,
where the tree is kept and the nightly is kept by the lock the walk above the ledger's folder reads.

### Medium 3: a folder of the base that could not be listed hid its ledgers and its trees

The read's heading,
quoted:
"a keyed folder's parent folder that cannot be listed hides its ledgers and their pins,
and nothing says so",
names a state the record had not carried.
Its source,
quoted:
"a shard or toolchain folder that cannot be listed is an empty list,
with no `not_read` call and no freeze",
which is the state this round turns into a keep.
What the read said of the trees pass,
quoted:
"`idle trees: 4 of 4 trees judged` against 5 of 5",
which is the second half of the finding.

What this round does,
in the toolchains pass.
Those three listings answer a folder they could not list,
and the pass names it in the line that keeps every dated nightly
(`folders_read` beside `pins_in_workspaces_of`,
`src/lean_rustup_toolchains/pins/pin_sources.rs`):
`<shard>: it could not be listed: Permission denied (os error 13)`.
Only the file system's own absence is an empty answer,
so a folder that is not there changes nothing,
and what ends the keep is a person making the folder listable or removing it,
so it has no age limit,
as the record already says of a folder a pass may not search.

What this round does,
in the trees pass.
The base is listed with the folders of it that could not be listed
(`list_trees_with_the_folders_not_listed`,
`src/lean_build_trees/list_trees.rs`),
and the report prints one line for each of them,
after the count it qualifies and apart from the words and counts of the `kept by reason` line,
which another round on this read owns:
`a folder of the base could not be listed, so the trees inside it were not judged: <folder>: <why>`.
The count line is unchanged,
so it still says `1 of 1 trees judged`,
and the sentence after it says which folder that one was not.

The fixture:
a live workspace whose own `rust-toolchain.toml` names a nightly,
whose ledger is in a shard folder at mode 000,
and a second live workspace whose tree is under a nightly nothing pins,
in a shard the pass can list,
ten days idle.

- both folders listable:
  both binaries keep the first workspace's tree and the nightly its pin names,
  and both remove the second tree and retire its nightly.
- the shard at mode 000:
  the release judges `1 of 1 trees`,
  removes the second tree and retires both nightlies,
  one of them the nightly whose pin it could not read;
  this build judges `1 of 1 trees`,
  removes nothing,
  retires nothing,
  prints the line that names the shard folder,
  and keeps every dated nightly with that folder in the line.
- control,
  a base with no second shard:
  neither binary names a folder.

Over that fixture,
with the shard at mode 000,
the release removes one tree and retires two nightlies,
and this build removes none and retires none,
while in the listable state the two agree on one tree removed and one nightly retired.
The state that tells them apart is the freeze line this build prints and the release does not:
`no dated nightly is retired until that file is read: ... <base>/toolchain/nightly-2026-11-81/<shard>:
it could not be listed: Permission denied (os error 13)`.

### Low 6: a pin only a build that left no ledger knows is named, not read

The read's heading,
quoted:
"a pin of a workspace that only a legacy tree knows is never read",
names a state the pin document did not list.
Its fixture,
quoted:
"a workspace nothing registers,
with `rust-toolchain.toml` pinning a nightly,
built without `RUSTUP_TOOLCHAIN` (so cargo makes a legacy tree and the shim writes no ledger,
`src/lean_keyed_folder.rs:433`);
the tree is kept on its live source,
and the nightly is retired by both releases",
which is the cost this round states.
The sentence it held against the pin document,
quoted:
"The pin document says the pass never learns of a directory",
continued in the read as a quotation of the document's own words,
`nothing here built in`,
which this round's edit of that document replaces.

What this round does.
It names the state where the pin document lists what the pass cannot know,
with what it costs,
and reads nothing more.
The path not taken reads that pin,
and it costs the trees pass's most expensive walk done before any mechanism runs:
the pin set is read once,
before any mechanism,
and a legacy tree's lead comes from its dependency information,
which the trees pass reads later.
The order makes that too late as well:
`RUN_ORDER` runs the toolchains pass before the trees pass,
so a pin read in the trees pass would come after the nightly it names had already been uninstalled in the same pass.

The fixture:
a workspace nothing registers,
with `rust-toolchain.toml` naming a nightly,
and a legacy tree no ledger names whose `.d` file lists a live file inside that workspace,
ten days idle.
Both binaries keep the tree on its live source and retire the nightly,
which is the cost the pin document names:
the toolchain's download,
and the tree stays.
The control is the same shape whose only lead is gone,
which both remove at the seven-day bar.

### What this round's own checks said

The clippy task finished in 17.03 s with no warning.
The test task read `1133 tests run: 1131 passed, 2 failed, 26 skipped`,
and the three tests this section's fixtures are named in all passed:

- `lean_rustup_toolchains::lean_rustup_toolchains_tests::a_copy_whose_ledger_names_a_package_folder_pins_through_the_lock_and_the_record_above_it`;
- `lean_rustup_toolchains::lean_rustup_toolchains_tests::a_folder_of_the_base_that_cannot_be_listed_keeps_every_dated_nightly_and_the_line_names_it`;
- `lean_run::lean_run_tests::a_folder_under_the_base_that_cannot_be_listed_is_named_and_its_trees_are_not_counted`.

The two failures are another round's,
and both are in `lean_run_steps::lean_age_pass_tests`:
`a_bar_that_has_passed_leaves_the_pass_judging_every_unit_by_its_two_times` and
`the_pass_says_the_bar_has_not_passed_yet_and_names_the_time_left`.
Each prints the line that says the mount records no read at all,
naming `noatime`,
and `findmnt --target /home/user/temp` answers `zfs rw,noatime,xattr,posixacl,casesensitive` for the whole home.
So a test that needs a read time runs on a mount that records none.
This round changed none of that feature's files,
and it reached `main` in `63fed65186` and `993096ecab` before this branch did.

### What the reading adds to one pass

Both arms interleaved in the same rounds,
the cheapest mechanism (`--only records --dry-run`,
so the time is the process,
its scope and the pin read that runs before every mechanism),
over 200 workspaces a ledger names,
each three folders below the fixture root that holds the `.git`:

- this build:
  median 27.8 ms,
  range 25.2 to 410.3 ms;
- the release:
  median 30.2 ms,
  range 23.6 to 96.9 ms;
- this build again:
  median 28.8 ms,
  range 22.6 to 51.9 ms;
- this build against the release,
  per round:
  median 1.02,
  range 0.44 to 4.24;
- this build against itself,
  per round:
  median 0.99,
  range 0.57 to 13.86.

So the added reading does not show above this host's run-to-run spread,
and the spread of identical input is wider than the ratio.
The reading itself,
counted with `strace --trace=%file` over the same fixture:
`toolchain.lock.json` is called 201 times by the release and 801 times by this build,
and `.cache/toolchain.env.json` the same,
which is six more calls a workspace,
every one of them a name that is not there in this fixture.
No tree and no ledger is listed twice,
and the once-per-base `seen` set is unchanged,
so a checkout with many keyed folders still pays for its lock once.

## The alpha.25 read: a member's pin is read where cargo builds the member, and its pattern neither recurses nor hangs

Recorded 2026-11-29T21:45:54-05:00.
This section is **unapproved and non-final**:
the owner declares completion,
and what stands open is listed at its end.

It answers four of the findings of the second-pass read of `0.1.5-alpha.25`
(`84bfee8b13`),
Medium 1,
Low 2,
Low 3,
and the part of Low 4 about the member cap's line.
Two other rounds answer the rest,
and nothing here speaks for them.

Every shape was held against the released `0.1.5-alpha.25` binary,
whose `x86_64-unknown-linux-gnu` archive matches its release's checksums file,
and against this round's build,
each run byte for byte over a fixture of its own,
under a throwaway `HOME`,
`CARGO_HOME`,
`RUSTUP_HOME`,
`XDG_*` and build folder,
with stand-ins for `rustup`,
`podman`,
`systemctl` and `systemd-run`.
The trees pass was run on the host;
the toolchains pass,
which reads another process's environment,
only inside a `podman run --rm` of the read's own image,
in a process namespace of its own.

### Medium 1: eight shapes of one reading, and what each does now

The read's heading,
quoted:
"member patterns are not \"expanded as cargo expands them\",
so a pin in a member that cargo builds in can still go".
What cargo does was read from its own source at `rust-lang/cargo` `dbaabd2d3c045323c87087dcb31f05bdef67aaad`:
`src/workspace/workspace.rs` `members_paths` and `expand_member_path` join each pattern to the
workspace root with `Path::join`
(a pattern that starts at the root stays there),
expand it with the `glob` crate,
and keep a match when `is_dir()` says it is a directory,
which follows a symbolic link
(`src/workspace/workspace.rs:2036-2083`);
`find_members` then adds the path dependencies of the root and of every member
that stay inside the workspace
(`find_path_deps`,
`src/workspace/workspace.rs:927-980`).
The `glob` crate at `rust-lang/glob` `057cef2824f5a96f738e52d7d8ca3e024381bcc6` reads `?` as one
character (`src/lib.rs:528`,
`matches_with` at `src/lib.rs:783`),
`[...]` and `[!...]` as character classes with ranges (`src/lib.rs:541-547`),
and refuses a third `*` in a row,
a `**` that is not a whole component,
and an unclosed class (`src/lib.rs:612-720`).

The fixtures are one per shape,
made twice by one function so the two binaries read the same bytes,
`s-<shape>-rel` for the release and `s-<shape>-new` for this round.
Each holds a registered checkout,
one workspace whose keyed tree sits under the shape's own nightly,
idle for eleven days,
and an installed toolchain for that nightly,
aged past the grace period.
A shape the release does not read ends in one line:

```text
cargo-shadow lean: would remove tree <base>/toolchain/nightly-2026-11-15/52/4a7630dd111d61 (5120 disk bytes): its toolchain is retired and its workspace <FX>/live/ws exists; idle for 950400 s, longer than 604800 s
```

What each shape did on the release,
on a dry run and then a real pass:

- **an absolute member** (case 06 of the read),
  `members = ["<FX>/outside/abs-nightly-2026-11-15"]`:
  the release removed the tree on the line above.
  `expand` dropped the leading empty component and joined the pattern under the workspace root,
  so it opened `<workspace>/<FX>/outside/abs-.../rust-toolchain`,
  which is no file.
  Now the pattern is read from the root of the file system,
  as `Path::join` keeps it,
  and the tree is kept.
- **a glob match that is a symbolic link to a folder** (case 09),
  `members = ["crates/*"]` over `crates/linked`:
  the release removed the tree,
  because its listing asked whether the entry was a folder itself.
  Now a wildcard component counts an entry `is_dir()` calls a directory,
  which is the ask the `glob` crate makes
  (`src/lib.rs:341-357`),
  and the tree is kept.
  The control in the same file,
  a link to a regular file,
  is still no member.
- **a character class** (case 16),
  `members = ["crates/[ab]"]` over `crates/a`:
  the release removed the tree,
  because a `[` was not counted as a wildcard and `[ab]` was read as a folder's name.
  Now the class is read as one character of its list and the tree is kept,
  while `crates/c` beside it is still no member.
- **a `?` over a two-byte name** (case 17),
  `members = ["crates/?"]` over `crates/é`:
  the release removed the tree,
  because it compared one byte of the name with `?`.
  Now `?` is one character and the tree is kept.
- **a path dependency the manifest leaves implicit** (case 15),
  `members = ["app"]` where `app` depends on `../vendored/inner` by path:
  the release removed the tree.
  Now the path dependencies of the root and of every member are followed inside the workspace root,
  transitively,
  and the tree is kept,
  while `../../../far` outside the root is still no member of it.
- **a member's own `toolchain.lock.json`** (case 25) and **its `.cache/toolchain.env.json`**
  (case 26):
  the release removed the tree,
  because it read the two `rust-toolchain` names in a member directory and not the two records.
  Now every member directory is read with the same four files a checkout root is,
  and both trees are kept,
  with the line naming the member's own lock and the member's own record.
- **a registered checkout's member with no keyed folder** (the read's `t32`,
  case c81):
  `pinned_by` read the member directories only for a workspace a ledger named.
  Now every registered checkout's member directories are read too,
  and the tree is kept;
  the control,
  the same checkout with the pin in a folder its manifest does not name,
  is still removed,
  which is the reading following the manifest rather than the tree.
- **`exclude`**:
  the release reads the excluded directory anyway,
  and so does this round.
  That reads more than cargo builds,
  so it keeps a nightly rather than retiring one,
  and the pin document now says so and says why.
- **a manifest cargo's own glob refuses**,
  `members = ["crates/**a"]`:
  the release removed the tree,
  because its matcher read `**a` as two runs of any characters.
  Now a pattern the `glob` crate refuses is refused here too,
  and the manifest is named as a file this pass could not read.
  The release aborted on this shape at 250,000 stars and did not end on it at 1,600
  (Low 2,
  below).

Each fix has its red on the code as this round found it,
and the tests are the controls that hold each one:

- the released binary over the fixtures above is the red of seven of the eight shapes,
  because it is the code as the read found it,
  and the four controls the read named keep their trees on the same fixtures in the same run;
- the two tests of a member's own record and of a registered checkout's member were run against
  this branch with those two changes taken back
  (`git checkout 7a415ac7d7 -- pins.rs pin_sources.rs workspace_members.rs`):
  `a_members_own_lock_and_environment_record_pin_the_nightly_they_name` failed with
  `a member's own lock names its nightly: {}` and
  `a_registered_checkouts_member_directory_is_read_without_a_keyed_folder` with
  `a registered checkout's member directory is read: {}`,
  and each passes with the change;
- the two guards of the expansion were removed one at a time and their controls failed:
  `an_absolute_member_is_read_where_it_names_rather_than_under_the_workspace_root` with the
  pattern joined under the root again,
  and `a_match_that_is_a_symbolic_link_to_a_folder_is_a_member` with the listing back to `file_type().is_dir()`.

The controls the read named are unchanged in both binaries:
a literal member,
`crates/*`,
`crates/**` over a member three levels down,
and a literal member that is a symbolic link each keep their tree,
and a healthy workspace keeps its tree.
`summary-t40-shapes.txt` lists every shape's two answer lines,
`t40-shapes.txt` holds the whole stdout and stderr of every pass.

Over these fixtures this round removes nothing the release keeps and retires nothing it keeps:
the trees are in `summary-t40-shapes.txt`,
the nights in `summary-t41-retire.txt`.
The release would retire eight dated nightlies there:
`nightly-2026-11-15` (an absolute member),
`-11-16` (a glob match that is a link),
`-11-17` (a character class),
`-11-19` (a `?`),
`-11-21` (an implicit path dependency),
`-11-22` (a member's lock),
`-11-23` (a member's environment record),
and `-11-26` (a folder the manifest does not name).
This round would retire one:
`-11-26`,
the folder no manifest names,
which is no member by either reading.
One probe tells the two apart in one line:
`members = ["crates/**a"]` prints the removal line on the release and the manifest's name on this round.

### Low 2: the matcher is one loop, and a manifest cargo refuses is named rather than matched

The read's heading,
quoted:
"the member pattern matcher is recursive and backtracking,
and a manifest's pattern is bounded only by 1 MiB".
`component_matches` called itself once per byte of the pattern,
`descend` called itself once per folder,
and neither was bounded but by the manifest and the cap.

`member_pattern.rs` now reads one pattern component into tokens
(`?`,
`*`,
a class,
a character) in one pass,
refuses the three shapes the `glob` crate refuses,
and matches with one loop over the name's characters,
with a single place to start over from:
a run of `*` that has consumed one more character.
The loop runs at most (name characters + 1) times (tokens + 1) steps,
because each step either advances a character or a token,
or moves the run's mark one character further and never back.
The name is one entry of a folder,
so the file system bounds it at `NAME_MAX`,
255 bytes here (`getconf NAME_MAX`),
and the cost is therefore linear in the pattern for any real name,
with no call of itself and so no growth of the stack.
That argument is written in the function's own documentation.
`descend` keeps the folders still to read on a list of its own,
so a chain of folders as deep as the cap does not grow the stack either.

Red,
on the release,
one run per arm in its own scope with `RuntimeMaxSec=90`
(`summary-t43-pathological-pattern.txt`):

- a manifest of 250,000 `*` then `b`,
  250,001 bytes and inside the 1 MiB bound:
  the release exited `-6` (SIGABRT,
  the stack overflow the read saw),
  this round exits `0` and names the manifest.
- a manifest of 1,600 `*` then `b`,
  the read's pattern that did not end:
  the release exited `-15` (the scope's own bound),
  this round exits `0` and names the manifest.

What a pass does with a manifest cargo would refuse:
it names it as a file this pass could not read,
keeps every dated nightly,
and says nothing about the trees of the base being removable,
which is the same answer a pin file past its bound gets.

### Low 3 and the cap's line: what the reading cannot see, in the pin document

The read's heading,
quoted:
"the record and the README point to a pin document that does not say what they say it says".
The pin document's whole sentence was "A member directory the manifest does not name is not read",
and neither `exclude` nor the three cases the alpha.24 record named were there.

`doc/how-rustup-reads-a-pin-file.md` now has a section,
"What the member reading cannot see",
which lists each shape with its cost:
a member reachable only through a symbolic link below a `**` component,
a build whose start directory is inside a member's own directory,
a workspace nested inside a member's directory,
a path dependency outside the workspace root,
a workspace whose patterns pass the cap,
and a folder under a pattern that cannot be listed.
It also lists the two directions that read more than cargo builds
(an excluded directory,
and a `[workspace.dependencies]` path no member uses),
which keep a nightly rather than retiring one.
The README's sentence now names that section,
and so does this record.

The cap's line said every dated nightly is kept "until that file is read" and named the workspace root,
a folder.
It now names the manifest and says what a person does:

```text
no tree is judged on a retired toolchain: a pin file or a ledger this pass could not read may name any dated nightly, so every dated nightly is kept until that file is read: <FX>/live/ws/Cargo.toml: its `members` and `default-members` patterns visited or matched more than 4096 folders, so the pin files in the folders they name were not all read; a person ends this by narrowing those patterns in this manifest so they visit and match at most 4096 folders, and the next pass then reads them
```

The same shape prints,
on the release,
`... kept until that file is read: <FX>/live/ws: its member patterns name more than 4096 directories ...`
(`summary-t40-shapes.txt`,
the `cap` row).
The cap counts the folders the patterns visit or match rather than the entries of a folder,
and the line says so.
The number is the release's own 4,096,
kept rather than raised while this round reads more shapes,
so no reading of this round visits more folders than the release did.

### What the member reading costs

Four shapes,
each with five arms of the same fixture bytes:
no member reading at all,
two arms of it,
the member reading with this round's build,
two arms of that,
and the release's own member reading.
Every arm is `lean run --only records --dry-run`,
so the time is the process,
its scope,
and the pin read that runs before every mechanism.
Eight rounds,
interleaved,
order rotated by the round number,
and the ratio of two arms of the same round,
then its median and range
(`summary-t44-member-timing.txt`):

- 60 workspace roots of 60 member folders each,
  `crates/*`:
  0.027 s without the reading and 0.073 s with it,
  ratio 3.07 (2.37 to 4.10),
  where two arms of identical input differ by 1.00 (0.54 to 1.22).
  The release reads 0.043 s,
  ratio of this round to it 1.66 (0.52 to 3.25),
  which is the two more files a member directory is read for.
- one root over 4,095 folders,
  `crates/**`:
  0.029 s and 0.079 s,
  ratio 3.53 (1.24 to 22.28),
  spread 1.02 (0.38 to 1.97);
  against the release 0.85 (0.66 to 1.10).
- one root with a chain of 1,500 nested folders,
  `crates/**`:
  0.026 s and 0.309 s,
  ratio 12.52 (8.53 to 18.48),
  spread 0.98 (0.90 to 1.15);
  against the release 1.90 (1.34 to 2.08),
  which is the manifest each of the 1,500 folders is asked for while the path dependencies are followed.
- one root whose `crates` folder holds 100,000 files and one member folder,
  `crates/*`:
  0.023 s and 0.042 s,
  ratio 2.04 (0.55 to 2.66),
  spread 0.99 (0.80 to 1.66);
  against the release 0.85 (0.53 to 1.09).
  The first measurement of this shape was 9.53 (3.25 to 53.53) and 6.70 (5.53 to 19.12) against the release,
  because this round asked the kernel whether every entry was a folder:
  it now reads the kind the listing carries and asks about a symbolic link alone,
  the pair of asks the `glob` crate makes.

In absolute terms the reading costs at most about a third of a second per workspace root in the deepest shape here,
and a base of many such roots would add seconds.
A cold cache was not measured.

### What this round did not run

- cargo itself:
  its member expansion is read from its source,
  not run,
  so the shapes above rest on its text and on the release's own answer to each fixture.
- A real `cargo metadata` over an absolute or a symlinked member.
- A mount,
  a clock change,
  or anything under the real `~/.cargo`,
  the real build folder or this repository's checkouts.
- The toolchains pass on the host:
  it reads another process's environment,
  so it ran only inside a container with a process namespace of its own.
- A base of hundreds of workspace roots,
  and a cold cache.

### What is open

- The cap of 4,096 folders is the release's number:
  it was not measured against this round's wider reading,
  and raising it,
  or sizing it from a measurement,
  is a decision nobody has made.
- The ledger could record the folder each build started in,
  which would remove most of the shapes above at once
  (Medium 1's own suggestion,
  weighed in this round's report and not built,
  because the ledger's format is read by other rounds at the same time).
- A member reached only through a symbolic link below a `**` component is not read,
  and the pin document now says so rather than the code reading it.

## The alpha.25 read: a file system that is not mounted, GCC's doubled backslash, and the trees pass's words and counts

Recorded 2026-11-29T22:10:44-05:00.
This is the section of the round that took Medium 2,
Low 1,
Low 5 and the parts of Low 4 about the trees pass of the second-pass read of `0.1.5-alpha.25`
(`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
and the read itself at `/home/user/temp/agent/cargo-shadow-alpha-25-release-read-2026-11-29/keep/review.md`,
which is scratch and expires).
It is unapproved and non-final:
only the owner declares work complete.
The read's other findings are other rounds' work.

What each finding became,
and what holds it here.

- **Medium 2,
  a path on a file system that is not mounted read as confirmed gone:
  held and fixed.**
  `src/lean_mounts.rs` reads `/proc/self/mountinfo` and `/etc/fstab` once per process and answers one of three states for a path:
  `Present`,
  `Gone`,
  or `MaybeNotMounted`,
  which carries the empty folder that held the path and whether a register names a file system there.
  A path is `Gone` when no entry answers and the nearest existing folder either holds anything or is a mount point of the mount table;
  it is `MaybeNotMounted` when that folder holds nothing and no mount table names it.
  The trees pass reads the workspace of a ledger,
  the source of a lead and the workspace a record guards through it,
  and a tree in that state is kept with a line that names the folder,
  says which two readings it cannot choose between,
  and says what a person does.
  `list_checkouts` keeps a registered worktree whose folder is not confirmed gone,
  and the pin files of a checkout whose folder is in that state are files the pass could not read,
  so every dated nightly is kept and the freeze line names the folder.
  Red,
  on the release binary and on this round's build before the fix:
  a workspace a ledger names under an empty folder that is not a mount point read as `its workspace <path> is gone` and its tree was
  removed at ten days (`keep/evidence/summary-r1-*.txt`,
  case a),
  and an escaped-space lead under such a folder did the same (case d);
  a registered worktree whose mount point was there and empty left the list without a word and its nightly was retired
  (`keep/evidence/summary-r2-*.txt`).
  Green,
  with the controls:
  the tree now reads `its workspace <path> exists or cannot be shown to be gone: no entry answers at it, and the folder <path> that held it
  is empty and is no mount point of a mounted file system, so a file system that is not mounted there answers as this does: mount it and
  run again, or delete what this line keeps if nothing will be mounted there again`;
  the nightly is kept with `no dated nightly is retired until that file is read`,
  naming `<volume>/wt-empty/toolchain.lock.json`;
  and a workspace or registration that is simply gone still reads as gone and its nightly is still retired
  (`summary-r1-*` case b,
  `summary-r2b-*`),
  so the state does not keep every dated nightly for good.
  A mount point that is not there at all reads as gone in both (case c):
  that state cannot be told from a folder that was deleted.
  `ConditionPathIsMountPoint=` and `RequiresMountsFor=` (`systemd.unit(5)`,
  `[Unit] Section Options`) are what a unit can require for the state the pass cannot tell;
  the unit this tool writes (`src/lean_service_units.rs`) names no mount,
  and this round did not change it.
  The build folder itself not being mounted was built too (`summary-r7-*`):
  see the paragraph below.
- **Low 1,
  a C compiler's doubled backslash before a space:
  held and fixed.**
  GCC's `munge` writes every backslash that stands directly before a space or a tab twice and then escapes the space
  (`libcpp/mkdeps.cc:131-186` at `d2ad1dba8cb9d4f2a6a585bf3abca6502300c393`,
  the run counted in `slashes` and flushed at `:159-179`),
  and clang's `quoteMakeTarget` does the same
  (`clang/lib/Basic/MakeSupport.cpp:14-38` at `2768887e5a7482cc8e372ffcbda7a64137076539`,
  whose comment at `:66-82` gives the same folder `a\ b` written `a\\\ b`).
  `c_readings` (`src/lean_build_trees/token_readings.rs`) now halves a run of an even number of backslashes that a space follows,
  and the bytes as written stay the first reading.
  Red:
  the folder named `a\ b` written `a\\\ b` was removed at ten days while the rustc form of the same folder was kept
  (`keep/evidence/summary-r3-rel.txt`);
  green:
  both are kept,
  and the rustc form is the same answer as before.
- **Low 4,
  three sentences of the README:
  each is now true of the code.**
  The token a rule broke into is a lead where something is there at it,
  which the test `!confirmed_gone` makes a file,
  a folder,
  a link that names nothing or a path whose absence cannot be read;
  the retired arm's line names the state of the workspace the tree knows,
  which for a tree whose files list only a gone or a live lead is a sentence of its own rather than `and its workspace is unknown`
  (`keep/evidence/summary-r5-*.txt`,
  where the line now reads `its toolchain is retired and the prerequisite <path> its dependency information lists is gone`);
  and the sentence that a tree the pass could not judge is not removed on a retirement now says what it is true of,
  a ledger that could not be read,
  beside the state it was read as denying,
  a dependency file or a folder that could not be read under a toolchain nothing pins,
  which still goes
  (`keep/evidence/summary-r6-*.txt`,
  both binaries).
- **Low 5,
  the count under a freeze:
  held and fixed.**
  A tree kept only because a pin file or a ledger could not be read switched retirement off is counted under
  `retirement-frozen`,
  `its toolchain would be retired, and a pin file or a ledger this pass could not read may name it`,
  instead of `its workspace is there, or cannot be shown to be gone`.
  The nightlies that state holds back are `Retirement::would_be_names` in `src/lean_run/retired_toolchains.rs`,
  which is what the retired set would be if nothing had gone unread.
  Red:
  `kept by reason: 2 its workspace is there, or cannot be shown to be gone` on a base whose one unreadable lock kept two trees
  (`keep/evidence/summary-r4-rel.txt`);
  green:
  `kept by reason: 2 its toolchain would be retired, and a pin file or a ledger this pass could not read may name it`,
  and the `--why-tree` line of each says the same.

### The build folder itself not mounted

The read never built this state.
Built here with the release binary as an empty folder where the configuration names the base,
and the same trees and ledgers under
the path the base has when its file system is there (`keep/evidence/summary-r7-rel.txt`):

- `lean run` reads no ledger at all,
  judges no tree,
  and removes nothing:
  `idle trees: 0 of 0 trees judged`.
- The toolchains pass retires every dated nightly whose pin only a ledger led to:
  `nightly-2026-10-99` is retired with `no pin file this pass reads names it, no process names or uses it`,
  while `nightly-2026-10-98`,
  whose pin is the registered checkout's own lock on the mounted file system,
  is kept.
- Nothing says the base holds nothing.

This round's build does the same,
and says so:
a folder that the configuration names and that holds nothing is `MaybeNotMounted`,
and the base check in `pins_in_workspaces_of` keeps every dated nightly only when a register names a file system at the base.
On this machine no register does:
`/etc/fstab` holds `/boot` and `none`
(`awk '$1 !~ /^#/ && NF >= 2 {print $2}' /etc/fstab`,
2026-11-29),
while `findmnt --target ~/.cargo/build` shows that folder is a `zfs` mount point of its own.
So this state is **held and left open**:
closing it needs a register of the mounts this machine declares,
which this round did not build because no file it may read says what ZFS mounts at that path.

### Which states the pass tells apart, and which it does not

Measured with `lean_mounts::absence_of` and with the release and this build over one fixture each
(`keep/evidence/summary-r1-*.txt`,
`summary-r2-*.txt`,
`summary-r2b-*.txt`):

- Told apart:
  an absent path whose nearest existing folder holds anything is gone.
- Told apart:
  an absent path whose nearest existing folder is a mount point of the mount table now is gone.
- Told apart:
  a registered worktree whose folder is missing and whose parent holds other worktrees is gone.
- Not told apart:
  an empty folder that is an unmounted mount point from an empty folder on a mounted file system,
  so both keep.
- Not told apart:
  a mount point that is not there at all from a folder that was deleted and never pruned,
  so both read as gone.
- Not told apart:
  a build base that holds nothing and that no register names from a base nothing was built in yet,
  so both read as a base with nothing in it.

### What this round chose, and what it did not

- The register is `/etc/fstab` alone.
  The mount units the user manager knows and ZFS's own list are the other two sources the read named;
  neither is read:
  the first needs the user bus on every pass,
  and the second is `/dev/zfs`,
  which no round on this host opens.
  Cost:
  a ZFS dataset mounted by a generated unit and not by `fstab` is not named in the line,
  though the empty folder still keeps what it holds.
- The rule is about the folder,
  not the file:
  a pin file that is absent inside a folder that holds anything is absent.
  Taking the rule to files froze retirement on any empty workspace folder,
  which two of this crate's own controls met (an empty folder stands for a workspace with no pin).
- `systemd-run` and `findmnt` are not read by the pass:
  the two files are,
  so a pass costs two reads and no process.
- The unit is unchanged:
  `RequiresMountsFor=` would need the build base at install time,
  which `render_service` is not given.

## The alpha.26 read: a base whose file system is not mounted, a mount point that holds a stray file, and eleven call sites no control held

The read is the second-pass read of `0.1.5-alpha.26` of 2026-11-30,
a same-vendor second pass and not an independent review,
made at the release commit `5e4e9f3ec6c265e1658748a0af5f48a9bb1a4bf0` against
`0.1.5-alpha.25`'s `84bfee8b13c36a99c54b39476bccc0818d81d84c`.
It names two removals that should not happen,
both in states that need a fault and that this account does not hold today:
a build base whose dataset is not mounted retires a nightly that only a ledger-named workspace pins,
and a mount point that holds a stray file reads every path under it as confirmed gone.
This section is written by the round that answered it,
so it says what the read found and what the answer changed.

The round's branch is
`fix/cargo-shadow-alpha-26-read-a-base-that-is-not-mounted-and-a-mount-point-holding-a-stray-file-are-not-read-as-gone`;
its report was in its scratch folder's `keep/`,
which expires a day after its last change,
and what must outlast it is in this section,
in `README.md`,
in `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`,
in `doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md`
and in the controls it added.

### Medium 1 and Medium 2: what the rule now asks about the folder above a missing path

`src/lean_mounts.rs` read two files and asked two questions of them:
is this folder a mount point of `/proc/self/mountinfo`,
and does `/etc/fstab` name it.
A ZFS dataset mounts by its own property and no register names it,
so the second question froze nothing here,
and a folder that holds anything was taken as proof that its own file system is mounted,
which is false for a mount point something wrote into while its file system was away.

The rule now answers four facts after the mount table:
a register of mounts names the folder,
a pass of this tool saw a file system mounted there,
the folder holds nothing,
and a mount table or a record this pass could not read.
The third of those is what
`src/lean_mounts/remembered_mount_points.rs` adds:
`lean-mount-points` in this tool's state directory holds every mount point a pass has seen a file system mounted at,
one line each,
and every pass adds the mount points of the table it reads and drops none.
Every mechanism that mounts a file system is covered by it at once,
because it records what the kernel showed,
and `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md` says what each other way of asking costs and reads
wrongly.
A record this pass cannot read keeps every absence it would have qualified open,
and a pass writes it into a staging name it makes for itself and creates,
through the one careful write `lean_progress::save_staged` now owns for three records:
the age rule's own `lean-access-times` was written through a fixed `lean-access-times.new` that an open would have
followed into any file a person put there,
and two passes writing at once would have taken each other's
(Low 2 of the same read).

`pins_in_workspaces_of` no longer needs a register row for the base:
a base that exists and holds nothing is either a base nothing was built in or a base whose file system is away,
and the pass keeps every dated nightly and one line names the base.
A base that is mounted,
or whose folder holds anything no fact names,
is judged as before,
so the state only appears where the base folder is empty and no file system is mounted there.

Both states are held by fixtures of the built binary in `tests/lean.rs`,
each with its own `HOME`,
`CARGO_HOME`,
`RUSTUP_HOME` and `XDG_STATE_HOME`,
and each carries the arm that must not change beside the arm the read names:
the base in place keeps the nightly for the pin of the workspace its ledger names,
and the same mount point holding strays with no record of a mount is removed as before.
Both were red against the released behaviour,
for exactly the reason the read gives:
`toolchains: 1 dated nightlies judged; would retire 1` with no line about the base,
and `its workspace .../mnt/ws is gone; idle for 864000 s, longer than 604800 s`.

What the rule does not cover is stated where its readers meet it:
a folder that holds entries,
that a file system was mounted at once,
and that no pass of this tool ever saw mounted,
still reads as gone.
That state is an accepted limit:
the owner kept the rule and accepted it on 2026-12-01,
and the bar for turning the cleanup service on is amended for this state alone,
so a read that names this state names no removal that should not happen.
The decision is in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "Four answers of the morning of 2026-12-01",
recorded at 2026-12-01T06:15:07-05:00,
where the owner chose `B: keep the rule, accept the limit`.
What it can cost is a build tree a build makes again,
and every other wrong removal still counts against the bar.

### Medium 3: eleven call sites, ten controls, and the one state no control can reach

The round that answered the read before this one changed eleven call sites,
and a revert of any of them would have left the suite green.
Ten now have a control each,
and each was shown red with its own call site put back to `missing`,
reddening exactly that control and leaving the other nine green.
Two findings of the method are worth keeping:

- the count of trees judged on a gone absolute lead with relative prerequisites cannot be reddened by its own revert
  alone:
  a tree whose lead cannot be shown to be gone is kept for that lead before the count is taken,
  so the count is not raised either way,
  and with `qualifies`'s lead arm also reverted the count reads one where zero is required;
- `list_checkouts`'s entry for the main checkout is reached by no state that differs,
  because the main checkout is `common_git_directory`'s parent and that directory is read from a file inside it,
  so a main checkout that is not there cannot be reached there at all.

`MountTable::unread_reason` was the method production never called,
and it is gone:
`MountTable::reading_notes` answers one line per file the table could not read,
`run_lean` prints them before any mechanism judges anything,
and the mounts tests hold both.

### What the round left

- The state the read's Medium 1 and Medium 2 name is closed for a machine whose passes ran while the file system was
  mounted,
  and a first pass that runs during an outage on a machine whose register names no row for the base still reads the strays
  as gone.
  The record is the evidence,
  the line names the folder and the file,
  and a person's remedy is to mount it and run again.
  That first pass is the accepted limit of 2026-12-01,
  in the record's section "Four answers of the morning of 2026-12-01".
- `list_checkouts` returns the main checkout alone when `.git/worktrees` cannot be listed,
  and `collect_references` skips a source file it cannot read,
  so an error there still drops a pin or adds no image tag
  (Low 6 of the read).
  Both need a way to say "this pass could not read a folder" to the pin set,
  which is a channel neither has,
  so the round left them and names them here.
- A registered worktree seen between its `.git` and its lock pins nothing (Low 4),
  and a nested `.git` stops the walk above a copy before the copy's root (Low 5).
  The first window is the time between a registration and a lock reaching disk and costs one download;
  the second is the bound that keeps the walk from reading every ancestor to `/`,
  and no folder of this repository holds a nested `.git`.
- A folder a pass reads that is empty freezes every retirement until it is gone or holds something (Low 1).
  The direction is keep,
  the line names the path,
  and the remedy is `git worktree prune` or removing the empty folder.

## The alpha.27 read: a mount point with a recreated folder in it, a stray folder below a mount point, and two calls no control held

The read is the second-pass read of `0.1.5-alpha.27` of 2026-11-30,
a same-vendor second pass and not an independent review,
made at the release commit `c433e2eb03fc1557f63b7f2d49402f429ca4d6e8` against
`0.1.5-alpha.26`'s `5e4e9f3ec6c265e1658748a0af5f48a9bb1a4bf0`.
It found no High,
confirmed the two removals of the read before it closed in the states that read built,
and named two variants of the same defect one step away from each:
a recorded base that holds a recreated `toolchain/` folder still retires a nightly that only a ledger on the unmounted dataset
pins (Medium 1),
and a recorded mount point is only matched when it is the deepest folder that is there,
so a stray folder below it reads as gone and trees under it go (Medium 2).
It also named two calls that no control held (Medium 3),
sentences that claim more than the code does (Medium 4),
and a standing state on this account in which no dated nightly is ever retired (Medium 5).
This section is written by the round that answered it,
so it says what the read found and what the answer changed.

The round's branch is
`fix/cargo-shadow-alpha-27-read-a-recreated-toolchain-folder-and-a-stray-folder-below-a-mount-point-are-not-read-as-gone`;
its report was in its scratch folder's `keep/`,
which expires a day after its last change,
and what must outlast it is in this section,
in `README.md`,
in `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`,
and in the controls it added.

### The property, and the rule that keeps it

The three reads of the alpha.25,
alpha.26 and alpha.27 releases each found a new variant of one defect,
so this round wrote the property down and built to it:
once a pass has recorded that a path is a mount point with a file system on it,
every later pass judges anything at or below that path by one question,
whether that file system is mounted there now,
and while it is not,
nothing at or below it is evidence of absence,
whatever folders stand on the bare mount point.

Two questions follow from that and they are what changed in `src/lean_mounts/absence.rs`:

- the folders asked about are all the folders at and above the path,
  deepest first,
  and not only the deepest one that is there.
  A folder a register or the record names and the mount table does not is the mount point of a file system that is away,
  and the answer names it.
  A folder the mount table names is passed over:
  what is missing below a mounted file system is missing.
- a path whose entry is there is asked about the same way,
  and answers `Present` only when no folder at or above it is such a mount point.
  A bare mount point is an ordinary folder that holds what a build wrote into it while its file system was away,
  so `Present` there is the copy the outage made and not the file system the base is meant to hold.

`MountTable::absent_file_system_at` asks the same question about a folder that is there,
for the one caller that needs it:
`pins_in_workspaces_of` asks it about the build base before it asks about the folder the ledgers live in,
and keeps every dated nightly with one line naming the base when it fires.
The guard there was widened and not replaced:
the question about `<base>/toolchain` still runs when the base's own question answers nothing.

### The states, as the released binary and this round's build answer them

Each state below is a fixture of its own,
with its own `HOME`,
`CARGO_HOME`,
`RUSTUP_HOME`,
`XDG_STATE_HOME` and `XDG_CACHE_HOME`,
run first with the released `0.1.5-alpha.27` binary (sha256 `2854e82d826084f1d1881a5d9da7a2961a571638757930358783ddb1042c66e4`,
the code `main` holds)
and then with the release build of this round.
A dry pass and a real pass ran in each,
and the real pass of the release-shaped binary is the control that shows a fixture can remove or retire at all.

- The record names a mount point a file system is mounted at now,
  and the ledger names a missing workspace below it:
  both remove the tree.
  The rule does not keep a mount point that is mounted,
  which is the arm that proves these fixtures can still remove.
- The mount point is a bare empty folder and the record names it:
  both keep.
  The record names the mount point and not the folder that held the workspace,
  and the answer names it.
- The mount point holds one file and the record names it:
  both keep.
- A folder something recreated stands in the bare mount point and the workspace lies in it:
  the released binary removes the tree (`its workspace <FX>/mnt/a/ws is gone`),
  and this round's keeps it and names `<FX>/mnt` as the folder a pass saw a file system mounted at.
- The same,
  laid out as this account's cache dataset
  (`M/monochromatic-dev/test-scratch/<run>/package/...`,
  another run's folder standing beside it):
  the released binary removes the tree,
  this round's keeps it.
- A legacy tree whose only lead is `M/a/ws/src/lib.rs`:
  the released binary removes the tree on that lead,
  this round's keeps it.
- A registered worktree at `M/a/wt` whose lock would pin the nightly:
  the released binary drops the worktree and retires the nightly,
  this round's keeps the nightly and names the worktree's folder.
- The record names the base and the base holds an empty `toolchain/` folder something recreated:
  the released binary retires the nightly and says nothing about the base,
  this round's keeps every dated nightly and one line names the base.
- The same with a fresh keyed tree of another workspace in the recreated folder:
  the same two answers.
- The record names the base and the base folder itself went with the dataset:
  the released binary retires the nightly,
  this round's keeps it and names the base.
  The released read of `0.1.5-alpha.26` recorded that state as one the rule could not cover;
  a line of the record covers it now.
- No record and the base holds nothing:
  both keep.
  This is the state the alpha.26 read built,
  and the empty-folder arm is what keeps it.
- No record and a stray file stands at the mount point:
  both remove.
  This is the state no pass of this tool ever saw mounted,
  and it is still open at this round's end;
  the owner kept the rule and accepted it on 2026-12-01,
  and the section "The question the round could not answer" says which decision that is.
- The record names the mount point and cannot be read:
  both keep,
  and one line names the record.
  The silence the record's absence leaves is the same for both.
- The record was written before the mount point was made,
  so it does not name it:
  both remove.
  The record can only close what a pass has seen.
- A pass in a fixture with no records at all leaves the mount points it read:
  both write the same record.
  The call that writes it has a control now (Medium 3).

### The two calls no control held

`run_lean` writes the record and prints the notes of the readings it could not make.
The read found that deleting either call left every test green.
One binary test holds both now:
a pass in a fixture with no record leaves a record naming the table's mount points with `/` among them,
and a pass whose record is mode `000` prints the note that says which file it was and that the next pass reads it again.
Each was shown red with its own call removed,
reddening that test and nothing else.

### What this round tells a person, and what it does not close

- The line that counts the dated nightlies says how many files froze them
  (`retirement frozen by 1232 pin file(s) or ledger(s) this pass could not read`),
  so a pass that retired nothing because it could not read a file is not read as a pass with nothing to retire (Medium 5).
- The sentence for an empty folder tells a person to remove that empty folder,
  not to delete what the line keeps,
  and says that the next pass then reads the file it held as absent.
  On this account 154 ledger workspaces under one empty test-scratch root
  (`package/git-policy/cli/node_modules/.monochromatic/git-policy` of a worktree)
  are the standing instance:
  the folder is empty between test runs,
  no mount point of the machine is there,
  and the keep is right because it is the one shape a bare mount point has,
  so a person removes that folder or runs `git worktree prune`
  and the retirement is judged again.
- A pass with no state directory at all says the mount rule has nowhere to remember a mount point (Low 1 of the read).
- Open,
  and named in `README.md` where its readers meet it:
  a mount point that neither the register nor the record names and no pass saw mounted,
  which the owner accepted as a limit on 2026-12-01
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "Four answers of the morning of 2026-12-01");
  a path reached under a spelling the mount table does not use (Low 3);
  and a folder that will never hold a file system again keeping everything below it until a person removes its line of the record (Low 4).

### What the round left, and why

- Low 3 (a mounted,
  empty folder reached through a symbolic link is kept,
  with a line that calls it no mount point of a mounted file system)
  is left:
  matching a spelling needs `realpath` per answered path,
  and the direction is keep.
  This account's base path holds no symbolic link (`readlink -f` of the home folder,
  `~/.cargo`,
  `~/.cargo/build` and `~/.cargo/build/toolchain` returns each of them).
- Low 4 (the record only grows,
  and the installed unit names no mount) is left and named in `README.md`:
  dropping a line is a person's decision about a file system the tool cannot see,
  and a unit that names a mount this account's ZFS datasets have no row for is a change to the unit and not to this rule.
- Medium 6 of the read (removal by access time,
  and the owner's acceptance of the rule) is untouched by this round:
  no file it decides changed.

## The alpha.28 read: the five fault states of the lean pass, and the four a round could close

The read is the second-pass read of `0.1.5-alpha.28` of 2026-11-30,
a same-vendor second pass and not an independent review,
made at `682b2ad622dd5b63464917a6434aeb5c63175561` against `0.1.5-alpha.27`'s
`c433e2eb03fc1557f63b7f2d49402f429ca4d6e8`.
Its Medium 3 is older than the release and decides whether the cleanup timer may be turned on:
the owner's bar counts a removal a read names in a fault state as any other
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
the section "The cleanup timer's bar"),
except the one state the owner accepted as a limit on 2026-12-01
(the same record's section "Four answers of the morning of 2026-12-01").
The read named five fault states in which the lean pass removes what a person would keep.
This section is written by the round that answered that Medium,
so it says what the read named,
what the round closed,
and what stood as a question at its end.
The owner answered the question this section records on 2026-12-01,
and the answer is in the section "The question the round could not answer".

The round's branch is
`fix/cargo-shadow-cli-the-lean-pass-removes-nothing-in-the-fault-states-its-readme-names-as-open`;
its report was in its scratch folder's `keep/`,
which expires a day after its last change,
and what must outlast it is in this section,
in `README.md`,
in `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`,
in `doc/how-a-pass-tells-its-own-clock.md`,
and in the controls it added.

### The five states, and what each does now

- A path reached under another spelling,
  through a symbolic link,
  removed.
  The deepest folder that was there answered "not a folder" for a link,
  so every path under one read as a deletion,
  with no reading of the mount table,
    the register or the record asked at all,
  and a tree whose ledger named a workspace under a link to a mount point that holds strays went at the seven-day bar.
  Closed:
  the three readings,
    the rule's direct arms,
    and the question about a folder that is there compare the folders,
  rather than the bytes of their spellings,
  following the links of the part of the path that is there.
  What an account the state never happens on loses:
  nothing,
  because the bytes are compared first and the file system is asked only when they differ.
  Left:
  a bind mount of a path written another way,
  which no fixture can build without mounting anything.
- A link that leads nowhere answered `Gone` on no reading at all.
  Closed with a fact of its own (`ALinkLeadsNowhere`),
  which keeps the absence under it and names the link.
- A build base whose own folder went with its dataset retired the nightly a pin file under it names,
  with nothing on standard error about the base,
  because its ledgers were out of reach rather than empty.
  Closed:
  the question the pins pass asks before it reads a ledger answers for a folder that is not there at all,
  keeps every dated nightly,
  and puts one line naming the base.
  What it costs:
  an account whose base folder is gone on purpose keeps its dated nightlies until a build makes the base again.
- A wall clock stepped two days or more forward put every unit and every tree past its bar at once.
  Closed:
  a pass keeps the wall second and this machine's own boot second of its last pass in `lean-clock`,
  and the difference of the two moves is the wall clock's own step,
  which every age is weighed against (`doc/how-a-pass-tells-its-own-clock.md`).
  What an account the state never happens on loses:
  nothing it removed before;
  it reads one small file and `/proc/uptime` once a pass.
  Left:
  a clock set forward across a reboot,
  which no process without privilege can tell.
- No record,
  and a stray file standing on a bare mount point,
  still removes.
  This is the state the read of `0.1.5-alpha.26` recorded and the read of `0.1.5-alpha.27` left open,
  and it is the one state of the five that no reading of this machine's files can close:
  a folder that holds entries and that nothing names is the same folder whether a file system was mounted there once or not.
  The same holds for a record written before the mount point was made,
  which names no line for it.
  It stood as a question for the owner at this round's end,
  and the owner answered it on 2026-12-01 in favour of keeping the rule:
  the section "The question the round could not answer" holds the answer as the record gives it.

### The question the round could not answer

The owner answered it on 2026-12-01 and took the second option:
the rule stays as it is and the state is an accepted limit.
The question and the two answers the round put beside each other:

Whether an absence under a folder that holds entries and that no reading names may keep a tree for good.
The two answers are not a matter of evidence,
so neither is the round's:

- Keep every absence under such a folder:
  no tree is removed again except under a mount point of the mount table,
  so on this account the idle-trees pass would remove nothing at all while the dataset is mounted,
  because the build folder is a ZFS dataset mounted by its own property and `/etc/fstab` names no row for it,
  and the seven-day bar would never be reached again.
  Not chosen.
- Keep today's answer,
  and state it as an accepted limit:
  the state reads as gone with whatever stands on it,
  the record closes it on any machine whose passes ran while the file system was mounted,
  and the first pass after a mount point was created and unmounted within that window removes what lies under it.
  This is what the owner chose,
  so the state is a limit the project accepted and no longer a question,
  and the code is unchanged by the answer.

The decision is in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "Four answers of the morning of 2026-12-01",
recorded at 2026-12-01T06:15:07-05:00;
the question was put at 2026-12-01T04:56:47-05:00 and found answered at 2026-12-01T06:12:19-05:00.
The option's own text is what the yes covers:
nothing changes in the code,
the state is a stated limit,
and the bar for turning the cleanup service on is amended for this one state,
so a read that names it names no removal that should not happen.
What the state can cost is a build tree a build makes again.
The option that was not chosen is the one this list calls "Keep every absence under such a folder",
which the record says would have kept all 216 trees of the last real dry run.

### What the bar still lacks after this round

This round closes four of the five states and leaves the fifth as a question at its own end;
the owner answered that question on 2026-12-01 in favour of keeping the rule,
so the fifth state is an accepted limit and not a gap the bar waits on.
The bar has three parts:
a release installed,
a dry run on the real build folder that lists neither of the two named trees,
and a read that names no wrong removal in any state.
Amended on 2026-12-01 for the fifth state alone:
a read that names an absence under a folder that holds entries and that no reading names as a mount point
names no removal that should not happen,
because the owner accepted that state as a limit and kept the rule.
Every other wrong removal still counts,
including the four the second-pass read of `0.1.5-alpha.29` names as High,
which no decision accepts and which a fix round mends:
a dated nightly weighed against the raw wall clock (H-1),
a path reached through a link to a folder below a recorded mount point (H-2),
a clock put back by less than the step counted (H-3),
and a clock record that cannot be read (H-4).
This round is a fix round rather than the release.
Nothing here is installed,
no dry run was made,
and no read of the whole lean pass has been made at the result.
The owner declares completion.

## The alpha.29 read's H-2: a link to a folder below a recorded mount point

**What stands today is not what this section says about the match's cost,
and the section stays as the round wrote it.**
The round of `0.1.5-alpha.30` that answered M-4 of the read of `0.1.5-alpha.29` prepares each reading once,
when it is read (`src/lean_mounts/a_reading_prepared_for_the_match.rs`),
and a folder is answered by a hash of its bytes rather than by a comparison with every line
(`Spellings` in `src/lean_mounts/one_folder_in_two_spellings.rs`).
So the sentence below about one scan of each reading for every folder of both spellings,
and the two `strace` call counts it gives for one path,
describe the shape the code had before that round;
the match's cost today is measured in
[the-cost-of-the-mount-match-measured-2026-12-01.md](the-cost-of-the-mount-match-measured-2026-12-01.md),
and the round that made it is recorded in
[the-round-that-measured-the-mount-match-and-bounded-the-record-2026-12-01.md](the-round-that-measured-the-mount-match-and-bounded-the-record-2026-12-01.md)
(sections 2 and 3,
and the note at its head).
Everything else here is still what the code does:
an ancestor is asked about under the path's own spelling and under the one the links along it resolve to,
the folders the two spellings share are asked about once,
and a folder a file system is mounted at now is passed over.

The read is the second-pass read of `0.1.5-alpha.29` of 2026-12-01,
a same-vendor second pass and not an independent review,
which ran nothing and said so where it reasoned.
Its H-2 named the shape the link state of that release left open:
a path was matched with the record by the folder a link leads to,
and the walk upward took the ancestors of the path as it is spelled,
never the ancestors of the folder it resolves to.
So a link that stands beside a mount point and points into a stray folder below it was answered `Gone`,
and the tree whose ledger named its workspace through that link went at the seven-day bar.
This section is written by the round that answered it,
so it says what the read named,
what the round mended,
and what the round did not run.

The round's branch is
`fix/cargo-shadow-cli-a-workspace-reached-through-a-link-below-a-recorded-mount-point-is-not-read-as-gone-when-the-file-system-is-away`;
its report was in its scratch folder's `keep/`,
which expires a day after its last change,
and what must outlast it is in this section,
in `README.md`,
in `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`,
and in the controls it added.

### The state, reproduced before anything changed

A unit control built it with `install(MountTable::from_parts(nothing(), nothing(), names(&[&mount_point])))`:
a mount point in the record,
a folder that holds an entry below it,
a link beside the mount point that leads to that folder,
and the file system away.
`absence_of(link.join("ws"))` answered `Gone`;
the read's own shape expected `MaybeNotMounted { folder: mount_point, why: APassSawItMounted }`.
The same state end to end,
with the record naming the mount point and a tree whose ledger names `link/ws`,
had the real pass remove the tree,
and its own line said the workspace under the link is gone
and had been idle for 864000 s,
longer than the 604800 s bar.

### The mend

`src/lean_mounts/one_folder_in_two_spellings.rs` answers a third question,
`ancestors_under_every_spelling`:
every folder at or above a path,
deepest first,
once as the path spells it and once as the links along it resolve,
each at most once.
The three walks of the rule read that list:
the walk about a path whose entry is there,
the walk above the folder that held a missing path,
and the question about a folder that is there,
which is the build base.
The folder the mount table names is still passed over,
so a path under a mounted file system reached through such a link is still `Gone`.

Two things the mend does not do:
it does not resolve the folders above the resolved spelling again,
because a spelling that resolves ends at the folders the kernel writes into the mount table;
and it does not walk the record once per ancestor,
because the record is scanned by the same per-ancestor question as before and the spellings are deduplicated first.

### What the resolution costs for one path

One `realpath` of the path and one of the folder that held it,
each kept for the rest of the process by the cache the module already had,
and then one scan of each reading for every folder of both spellings.
Measured on this machine with `strace --count` over two controls of the rule,
each run before the mend and after it from the same build folder:
- the control whose record line spells the folder another way made 128 file system calls either way
  (61 `readlink`,
  29 `statx`,
  25 `openat`,
  3 `newfstatat`),
  because comparing the two spellings had already resolved the folder and the cache answers the new question;
- the control that asks about one path twice made 69 calls before the mend and 97 after it,
  and the whole difference is `readlink`:
  1 call before,
  29 after,
  which is the one resolution of the path and one of the folder that held it.

### The controls

- `a_mount_point_a_pass_saw_mounted_keeps_a_workspace_reached_through_a_link_to_a_folder_below_it`
- `a_mount_point_a_pass_saw_mounted_keeps_a_workspace_reached_through_a_chain_of_two_links`
- `a_build_base_a_pass_saw_mounted_is_kept_when_a_link_to_a_folder_below_the_mount_point_names_it`
- `a_mount_point_a_pass_saw_mounted_keeps_a_tree_reached_through_a_link_below_it`,
  the same state through the built binary,
  with an arm that has no record and removes the tree.

All four were red before the mend.
The first run of the three new unit controls beside the two guards that must not move:
5 tests run,
2 passed,
3 failed,
each failure `left: Gone` against `MaybeNotMounted { ... why: APassSawItMounted }`.
The same three beside the tree control and the two guards,
run with the release's own sources restored into this worktree:
6 tests run,
2 passed,
4 failed,
and the pass's own line said it removed the tree whose workspace `.../link/ws` is gone.
Two controls hold what the mend must not change,
and both were green before it and after it:
`a_folder_below_a_mounted_mount_point_is_gone_however_the_path_reaches_it`,
which is the same fixture with the file system mounted,
and `a_chain_of_two_links_that_leads_nowhere_keeps_the_absence_under_it`.

### What this round did not run

The release itself,
a dry run on a real build folder,
and a read of the whole lean pass at the result.
Nothing here is installed.
The owner declares completion.

## The alpha.30 read: the bar is not met on states older than the release, and what the release closed

Written by the coordinating session at 2026-12-01T12:28:59-05:00,
from the read itself
(`second-pass-read-of-0.1.5-alpha.30-of-2026-12-01.md`,
beside this page,
the reader's own text).
Unapproved and non-final.
The reader built and ran nothing:
every statement of the read about what the code does is read from the source of the two tags.
No round has answered it yet,
so this section holds what the read said and where each finding went,
and no released binary's behaviour.

The read's answer to the bar for turning the cleanup timer on is no.
Nothing the release added is among its reasons.
Both removals it rates High are in `0.1.5-alpha.29` as well,
and what the release changed in the removal logic only keeps more.

### What the read says the release closed

- The four High findings of the read of `0.1.5-alpha.29` are mended in the code:
  the nightlies' grace is weighed on the pass's own clock,
  a link to a folder below a recorded mount point is resolved,
  a clock put back by less than the counted step keeps the rest of the step,
  and a clock record that cannot be read withholds the pass.
- The record of mount points keeps every line again,
  in the shape `0.1.5-alpha.29` reads.
  A record a build that bounded the record wrote is read,
  and written again plain by the pass that reads it.
- The one shipped change in how a vanishing control-group file is read makes the last look silent where it warned.
  The reader found no path that reports a scope empty or stopped while a member is alive,
  on an assumption about the kernel that it did not check.
- A write of this release cannot leave a cut file at a record's name:
  the staging file is written,
  forced to disk and then renamed.

### The findings, and the issue each went to

- High,
  issue 6842:
  the mount table is read once in a pass that may last five hours,
  so a file system unmounted during the pass still reads as mounted,
  a workspace on it reads as gone,
  and its idle build tree is removed.
  The session read the three places the finding cites on `main` and found them as cited.
- High,
  issue 6843:
  a workspace reached through a bind mount of a path written another way is not matched with the record of mount points.
  The README names this state itself,
  and the read of `0.1.5-alpha.29` listed it.
- Medium,
  issue 6844:
  a record cut short inside its last line still parses,
  for all three of the cleanup's small records,
  and three sentences say no later pass reads a record cut short.
  Only a record an older release wrote can be cut that way.
  What a pass does with such an older record is decided by nobody yet,
  so that round lays the choice out and is merged only after the session has read it.
- Low,
  issue 6845:
  a staging file left for ever by a failed or killed write,
  a link followed at the name of the record of mount points and a mount point split at a line feed,
  an error that nothing constructs,
  and a passing read error called permanent.
- Words,
  issue 6846:
  seven sentences the code does not do,
  two gaps in how the README states the three accepted clock states
  (it does not say "removed by hand",
  and it gives no sentence of its own for what the states cost),
  and one number with no basis written beside it.
  The round that mended it was briefed on 2026-12-01 and its work is in words alone,
  with one control and one measurement control added and no behaviour changed:
  the seven sentences are corrected where they stand
  (`README.md`,
  `doc/how-a-pass-tells-its-own-clock.md`,
  this page and `doc/the-two-steps-that-decide-one-absence-and-the-switch-between-them.md`),
  and the two of them that described withdrawn work carry a note at each such section's head
  naming what replaced it and where.
  The README now names the accepted clock state a person is led into
  (the pass after the file `lean-clock` was removed by hand)
  and gives the cost of the three states in the owner's words,
  and `THE_MARKERS_FIRST_DESCRIPTOR_NUMBER` says what it is a pick beside,
  with the control `the_numbers_a_command_holds_at_its_first_moment_are_below_the_markers_number`
  printing what a command holds at its first moment through this crate's own start.
  The four sentences this issue leaves to other rounds are untouched.
- Not checked by any read,
  issue 6847:
  what `ENODEV` on a control-group file says about the group's tasks,
  and whether every manager from systemd 244 on keeps descriptor 200 open for the start's mark.

### One question of the read answered by measurement

The read asked whether the state directory lies on a file system a pass can find away.
On this account it does not:
the state directory and the home folder answer the same device number
(`stat --format=%d` on both,
compared at 2026-12-01T12:29:10-05:00),
so the three records are away only when the home folder is.

### What is open

Each of the six issues has a round briefed on 2026-12-01.
The round on issue 6843 starts after the round on issue 6842 has merged,
and the round on issue 6845 after the round on issue 6844,
because each pair changes the same files.
The bar stays unmet until a release that holds those mends is read again,
and the cleanup's timer stays off.
