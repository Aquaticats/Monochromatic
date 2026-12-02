# A commit that outlasts the silence bound still lands: the control, and the measurement behind it

Status:
unapproved and non-final;
the owner declares completion (rule `SGO`).
This page says what was changed and checked,
by whom,
and what is open.

Issue 6851.
Branch:
`fix/git-policy-cli-issue-6851-the-control-of-a-commit-that-outwaits-the-silence-rests-on-what-the-code-does-and-on-no-wall-clock-figure`.
Control:
`src/native/binary/binary_commit_when_the_service_stops_tests.rs`,
`commit_when_the_service_stops::a_commit_that_waits_longer_than_the_silence_still_lands`,
of the executable's target (`native:rented:test:binary`).

## What the control was timing, and against which bound

The old control changed `MANY_FILES` (1,600) files of a fixture repository,
committed them through the built wrapper,
and timed the whole wrapper process around that commit.

```text
let began: Instant = Instant::now();
let ran: Observed = observe(&mut wrapped_commit(&fixture, repo.as_path(), borrowed.as_slice()), b"");
let took: Duration = began.elapsed();
assert!(took > HEARTBEAT_SILENCE, "the landing it waited for is longer than the silence bound: {took:?}");
```

The bound was `HEARTBEAT_SILENCE`,
five seconds,
at `src/native/service/service_protocol_messages_and_name_checks.rs`:87.
That is how long a client hears nothing from the service before it takes the service for a stopped one.
The doc comment above the control said where the premise came from:

> Measured on this host on 2026-11-12:
> the whole commit of 600 changed files took 4.7 s and a landing of 2,500 changed files 52.8 s,
> so a commit of 1,600 of them waits longer than the silence bound for its landing.

That figure was a measurement of one workstation on one day,
and the control read it as a property of the code.

## The measurement on the unchanged code

The machine was one rented OVHcloud `c3-16-flex` with eight vCPUs,
made by this round under its own prefix and destroyed at the end of the round.
The code was the branch's tree as it came from `main`,
before the mend.

Alone,
five separate calls of
`mise run //package/git-policy/cli:native:rented:test:binary -- <this round's machine> 'commit_when_the_service_stops::a_commit_that_waits_longer_than_the_silence_still_lands'`,
each one run of `cargo nextest run --locked --offline --test native_binary --features test-only-switches` with that
filter,
and the span each run printed in its own failing assertion:

- `813.790916ms`;
- `793.678317ms`;
- `839.524488ms`;
- `781.452803ms`;
- `786.451136ms`.

Range 781.45 ms to 839.52 ms,
a spread of 58.07 ms,
which is 7.4 percent of the smallest.
Every one of the five failed,
so this is not one run failing inside a suite:
the control fails alone on this machine as well.

One whole-target call of `native:rented:test:binary -- <this round's machine> --no-fail-fast` on the same unchanged code
measured `820.983998ms`.
Two whole runs of other rounds,
recorded in issue 6851 on machines of the same size,
measured 815.995342 ms (the round on issue 6827) and 767.9 ms (the gate run of the round on issue 6839).
Range across those three whole runs:
767.9 ms to 821.0 ms.

All of those figures sit between a sixth and a seventh of the five-second bound the control compared them with.

## The cause

The control's subject is a wait that outlasts the client's silence bound.
The old control produced that wait from the size of the commit:
1,600 changed files,
which took 4.7 s on the host measured on 2026-11-12.
On a rented `c3-16-flex` the same commit takes about 0.8 s,
so the assertion that the landing waited for is longer than the silence bound fails although the commit landed,
and it fails in the same way alone and inside the whole target.
The failure is neither contention nor ordering:
it is a wall-clock premise about the fixture's workload,
which the machine's speed decides,
and the two rounds that met it had changed nothing the control touches.

## The mend

The wait is now the code's own and not a duration at all.
The control holds Git's own lock on the fixture's index open,
which is the state the landing waits for and names,
and it lets go only when the landing's own notice of that holder has reached the client twice.
The landing repeats its notice every `NOTICE_EVERY`,
ten seconds,
set out in `src/native/landing/the_names_of_the_index_lock.rs`,
and the control gives the service that figure explicitly instead of leaning on a default.
The second notice therefore cannot reach the client sooner than ten seconds after the first,
so the wait the client is carried through is longer than the five-second silence bound by the arithmetic of those two
figures on any machine,
and between the two notices nothing but the service's beats is said to the client.

The verdict reads the commit's own record,
`monochromatic-git-policy-cli-commit-timing.jsonl`,
written by the wrapper,
and the branch:

- one send and no reconnect,
  so the client never ended a wait at the silence bound and never sent the request again;
- at least two waiting notices reached it,
  so the wait was the landing's own;
- the answer wait it recorded is at least `NOTICE_EVERY`;
- the command ended zero,
  the branch is at a new commit,
  and the words never say the service said nothing or stopped answering.

A control beside it,
`a_held_index_carries_the_client_past_the_silence_bound_by_the_code_s_own_notices`,
states the one relation the count leans on,
`NOTICE_EVERY` outlasting `HEARTBEAT_SILENCE`,
so a change to either figure meets a failing control rather than quietly weakening this one.
The release code's own silence bound is unchanged,
and nothing in this round found it wrong.

## Red with the beats taken out, then green with them back

The one behaviour the wait rests on is the beat the service writes every `HEARTBEAT_EVERY`,
`src/native/service/service_reply.rs`:271.
It was taken out of `write_until_answered_noting`,
and the release file was then restored as `HEAD` has it,
so nothing of the plant is committed.
One call of the module alone on the same machine failed with the commit itself,
and the wrapper's own words in the assertion's message are these:

```text
assertion `left == right` failed: a commit whose landing waits longer than the silence bound lands: monochromatic-git-policy-cli: waiting for PID 540857 (native_binary-f), which holds /home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-540857/native-binary-540857-0-service-slow-but-working/repo/.git/index.lock (proven by an open descriptor); this waits until that process lets go, for at most 60 seconds; after that, this commit is withdrawn and its change stays uncommitted, and the lock is left in place.
The holder is PID 540857 (native_binary-f), started 2026-12-01T22:18:54.604Z; if it is stuck, `kill 540857` ends it and Git removes its lock, and a commit still waiting then lands.
The commit service has said nothing for 5 seconds, so the same commit is being sent to it again; a commit cannot land twice, and this command goes on by itself, so there is nothing for you to do.
The commit service of this worktree stopped answering: it said nothing for 5 seconds, the longest a service that is working stays silent. The branch could not be read afterwards, so whether the commit was made is not known: run `git log -1` to see, and `git status` to see what is still staged. Your staged changes and your working files are as they were.
```

The third of those sentences is said five times,
once for each send the client gives a silent service,
and the process numbers in the message are this control's own test process,
which held the lock.
The run's summary is `1 test run: 0 passed, 1 failed, 1457 skipped` in 34.693 s.
Without the beats a landing that outlasts the silence bound does not land,
and the control says which wait it was.
With the beats back the module's nine controls pass,
and this one takes about 11 s because two notices ten seconds apart are what it counts.

## The checks, and the whole runs of the executable's target

On the tree with `origin/main` merged at `c0809408c7`:

- `native:rented:check` answered zero,
  `Finished dev profile ... in 1m 16s`,
  5,725 MiB at its highest;
- `native:rented:clippy` answered zero,
  `Finished dev profile ... in 1m 30s`,
  6,055 MiB at its highest;
- `native:rented:test:binary` with the module's filter,
  three separate calls,
  each `9 tests run: 9 passed, 1449 skipped`,
  and this control passed in every one of them;
- `native:rented:test:binary --no-fail-fast`,
  three separate calls,
  each `1,452 tests run: 1,442 passed, 10 failed, 6 skipped`,
  and this control passed in every one of them in about ten and a half seconds.
- `format:rust -- --check` answered zero and printed its own `cargo fmt --check` line only.

The ten failures are the same ten in all three whole runs:
the eight controls that ask for a ZFS fixture root,
which a rented machine cannot give them,
`fault_limits::a_memory_limit_close_to_exhaustion_on_the_wrapper_leaves_a_recoverable_repository`,
and `push_failure::a_skipped_service_push_is_shown_on_the_next_command`,
whose expectation still spells the remedy `git push <remote> main` where the release now prints
`git push <remote> -- main`,
which is issue 6832's class of printed command and came in with the merge of `origin/main`.
Neither of the two last is this control's or this round's.

After the round's second merge of `origin/main`,
at `54839e8ab2`,
the same checks on the merged tree answered:

- `native:rented:check` zero,
  `Finished dev profile ... in 20.18s`,
  3,711 MiB at its highest;
- `native:rented:clippy` zero,
  `Finished dev profile ... in 30.02s`,
  5,063 MiB at its highest;
- `native:rented:test:binary` with the module's filter,
  `9 tests run: 9 passed, 1449 skipped`,
  and this control 10.642 s;
- `native:rented:test` with the whole `source_guard` module and `--no-fail-fast`,
  `263 tests run: 262 passed, 1 failed, 11821 skipped`,
  the one failure being `every_test_wait_is_bounded`,
  which names `worktree/worktree_process_mount_namespace_tests.rs` and no file of this branch,
  and which the merge message of `main`'s round on issue 6832 already recorded as `main`'s own;
- `format:rust -- --check` zero.

After the round's third merge of `origin/main`,
at `a4dd4e9509`,
the same checks answered on that tree:

- `native:rented:check` zero,
  `Finished dev profile ... in 1m 50s`,
  5,788 MiB at its highest;
- `native:rented:clippy` zero,
  `Finished dev profile ... in 1m 28s`,
  6,023 MiB at its highest;
- `native:rented:test:binary` with the module's filter,
  `9 tests run: 9 passed, 1449 skipped`,
  and this control 11.314 s;
- `native:rented:test` with the whole `source_guard` module and `--no-fail-fast`,
  `263 tests run: 263 passed, 11831 skipped`,
  so the one failure of the tree above was mended by
  another round's merge,
  not by this one;
- `format:rust -- --check` zero.

Every check above was run on a machine of this round's own prefix,
made for that call and destroyed after it,
and `mise exec -- mvm --backend ovh list --prefix vp-` answers
"no VM begins this round's prefix" after the last destroy.

## What is not verified, and what is open

- The release code's silence bound and its beat interval were read and not changed.
- The five-second bound is compared with the client's own record and not with a stopwatch,
  so this page states no figure the machine's speed can move.
- Whole runs of the executable's target fail ten controls that are no part of this issue,
  named above,
  and the `source_guard` module fails one control of `main`'s own,
  named above too.
