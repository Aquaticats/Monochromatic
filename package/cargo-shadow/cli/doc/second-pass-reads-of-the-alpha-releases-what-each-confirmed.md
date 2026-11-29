# Second-pass reads of the alpha releases: what each confirmed

What the second pass over each alpha release of this package confirmed with the released binaries,
one section per release.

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
`the_summary_counts_trees_removed_on_a_gone_lead_whose_files_also_list_relative_prerequisites`,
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
