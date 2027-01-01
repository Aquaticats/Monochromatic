# The control of a bound counted from the command's own start is called on the command's own events

Unapproved and non-final:
the owner declares completion.
Written on 2026-12-02 by a Pi round,
on a branch named after the issue,
`test/git-policy-cli-issue-6479-the-control-of-a-bound-counted-from-the-commands-start-holds-its-command-until-it-releases-it`.

## What stood and what it cost

The control stands in `src/native/binary/binary_support_observation_tests.rs`.
Its name is `support_observation::tests::a_bound_counts_from_the_commands_own_start`.
Its command was to live 5.8 seconds:
`SPENT_BOUND_SECONDS` of 4,
plus `STILL_TO_RUN` of 1.8.
The control's own thread then slept 4.2 seconds:
`spent_bound()` plus `SPENT_OVERRUN`.
Only then did it call the wait.
So 1.6 seconds of the command's life was still ahead of that call.
A control thread delayed by more than that finds the command already ended.
It then reads `Ending::Itself` on correct code.

That is finding L5 of the second-pass read of the release `0.6.1-alpha.60`,
whose page sits beside this one.
It is also the margin issue 6479 was closed on a statement,
which said the margin was gone.
A real run had already met the control failing on a loaded host.
On this project's machines a loaded host is the normal state,
so a control that fails under it is a defect of the control.

## What it does now

The command writes two events into its own fixture folder.
The first is `says-started`.
The second is `says-spent`,
and it comes once the bound and the overrun have gone by.
The control waits for each of them through `awaited_event`.
That window is twice the bound,
and it only stops a hang.
The wait is called once the second event is there.
The command then holds on its standard input.
That wait's own input ends the hold.
However late the host wakes the control's thread,
the command is therefore still there to be ended.
Its hold is followed by `STILL_TO_RUN` of its own life.
A wait counted from its own call meets that end.
A wait counted from the command's own start meets the bound instead.

What the control proves is what its name says.
The two ends are told apart by the command's own end,
never by a clock this control reads.
A wait counted from the command's own start ends it at the bound,
and answers `Ending::AtTheBound`.
A wait counted from its own call lets the command end by itself,
and answers `Ending::Itself`.

No release file changed.
No seam in release code was needed.
The input the wait already writes is the release.
The two markers are files of the fixture.

## The evidence this rests on

Four runs were made on a rented machine.
None ran on this workstation.

- The old control under a 3 second delay planted in its own thread.
  That delay is longer than the 1.6 second margin it had.
  One test run was made,
  and none passed while one failed.
  The failure read `left: Itself` against `right: AtTheBound`,
  after the wait answered in 955 microseconds.
- The new control under the same 3 second delay,
  planted in the same place.
  One test run was made,
  and one passed.
- The new control against a wait rewritten to count its bound from its own call,
  rather than from the command's own start.
  One test run was made,
  and none passed while one failed.
  That shows the control still tells the two counts apart,
  now that its own thread no longer fixes the moment of the call.
- The observation module of the executable's target,
  with nothing planted.
  Sixteen tests passed.

## What it does not cover

The claim here is about the moment the wait is called.
Nothing here proves the control could not still fail for a fault of the wait.
The `Ending` the wait answers with is what decides that.
One such state is a host slower than the event window.
That window is `AN_EVENT_IS_WAITED_FOR`.
It is twice the bound.
Such a host fails the control,
and the sentence names the event that was waited for.
That is a bound of the control.
It is never the code's promise.
The command's own `sleep` of the bound and the overrun makes that state.
A host that woke it late would only move the second event later,
which the window covers.
