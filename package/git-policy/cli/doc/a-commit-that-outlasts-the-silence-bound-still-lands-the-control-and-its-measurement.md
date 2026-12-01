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

- 813.790916 ms;
- 793.678317 ms;
- 839.524488 ms;
- 781.452803 ms;
- 786.451136 ms.

Range 781.45 ms to 839.52 ms,
a spread of 58.07 ms,
which is 7.4 percent of the smallest.
Every one of the five failed,
so this is not one run failing inside a suite:
the control fails alone on this machine as well.

One whole-target call of `native:rented:test:binary -- <this round's machine> --no-fail-fast` on the same unchanged code
measured 820.983998 ms.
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

## What is not verified, and what is open

- The release code's silence bound and its beat interval were read and not changed.
- The five-second bound is compared with the client's own record and not with a stopwatch,
  so this page states no figure the machine's speed can move.
- Whole runs of the executable's target fail other controls that are no part of this issue:
  the eight that ask for a ZFS fixture root,
  and one memory-limit control of another folder,
  named where this round reports its runs.
