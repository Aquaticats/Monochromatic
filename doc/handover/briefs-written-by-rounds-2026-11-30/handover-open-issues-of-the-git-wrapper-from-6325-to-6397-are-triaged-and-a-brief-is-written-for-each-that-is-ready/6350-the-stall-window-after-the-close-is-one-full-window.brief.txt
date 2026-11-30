<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-the-push-waits-stall-window-is-one-full-window-after-the-close
KIND: fix
ISSUES: 6350
TITLE: The push clock starts a full stall window at the moment the connection closes, and the control shows the window it got.
CPU: 400
MEMORY: 24G
QUOTE: AGENTS.md :: A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise; report the measured cause, never host load.
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail: commit it, remove the guard, rebuild, run, restore; restoring discards uncommitted work on that file.
REPORT: whether the failure held and what showed it; where the window's start was taken and what the lines say; the plant and its red run; what the clock does at a close now, in the control and in a real push; each task you ran and what it answered; what you did not verify, and why.
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
An automatic push is watched by a clock,
`Clock` in `package/git-policy/cli/src/native/push/push_progress.rs`:
while the push is waiting for the remote it must not be stopped for time,
and once the remote closes the connection a whole stall window must pass with no progress before the push is stopped as stalled.

The control is `a_wait_ends_when_the_connection_closes_and_the_stall_window_runs_again`,
at `package/git-policy/cli/src/native/push/push_wait_tests.rs:310`.
It starts a probe that connects to a listener the control holds,
drives the clock for three stall windows with the connection open and asserts no stop,
drops the connection,
then drives the clock for `PATIENCE` and asserts the stop is `StopCause::Stalled`.
Its last assertion is at `:326`:

```text
    assert!(
        closed.elapsed() + SAMPLE_INTERVAL >= STALL_WINDOW,
        "a full window after the close, not before: {:?}",
        closed.elapsed()
    );
```

The control's own doc says the connection closing ends the wait,
the stall window applies again from that moment,
and the push is stopped as before.

It failed once,
on 2026-11-22 at 18:49:06-05:00,
in one whole container gate,
at test 4977 of 9880:

```text
push_wait_tests.rs:269:5: a full window after the close, not before: 5.537408ms
```

which is the issue's kept text (issue 6350),
at the line number the file held then.
The same gate's other failures were the two the gate's record already names as cause H,
in `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`.
The pass then ran the control alone in the gate's own image with the gate's limits and its fixture tmpfs,
one test,
one passed,
5.8 s.

Five and a half milliseconds is not a shortened window,
it is a window that was already most of the way through when the connection closed.
The project's rule is `AGENTS.md` `SUF`:
"A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
report the measured cause,
never host load."

## Your task

One thing:
after the connection closes,
the stall window the push is given is a full one,
and this control shows the window it was given.
Find first where the window's start is taken:
which moment the clock resets at,
whether the close is seen at the sample that follows it or later,
and whether the wait was ended by something other than the window.
Nothing outside this clock and this control is your change unless the lines show the clock cannot hold the rule alone.

## What the build has to meet

1. **The cause,
   measured from the lines and forced.**
   Say from `push_progress.rs` where the window's start is taken and what the clock reads at the moment the socket closes;
   then make the clock take a start the control can name,
   so that a stall ends a full window after the close.
   A plant that makes the wait end early on demand,
   the control red under it with this message,
   quoted,
   and green after the change (`AGENTS.md` `GFP`:
   "A guard test proves nothing until shown to fail:
   commit it,
   remove the guard,
   rebuild,
   run,
   restore;
   restoring discards uncommitted work on that file.").
2. **The control holds the rule,
   not the previous window.**
   The assertion has to fail when the window starts before the close,
   whichever way the scheduler orders the close and the sample:
   a plant that resumes the open-connection window across the close is red,
   and the same plant is what a shorter pause between looks must not be able to hide.
   Where the control's own patience is the thing a broken clock meets,
   keep it the control's and never the product's bound.
3. **The other controls of the same clock.**
   `a_push_that_sent_its_pack_and_holds_its_connection_is_waiting_not_stalled` (`:294`) and `a_connected_push_is_not_stopped_for_time_however_long_it_waits` (`:367`) share the clock,
   and `assert_stalled_at_the_window` (`:249`) is used by several.
   Say for each whether your change moves it,
   and run them.
4. **What a person sees.**
   A push that holds its connection is still waited for and never stopped for time,
   and a push whose remote closed is stopped with the sentence it prints today,
   a full window after the close;
   quote that sentence before and after.
5. **The gate record.**
   Add what you found to `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md` as a cause of its own,
   headed by what it covers and the clock's time,
   in the shape the file's other causes use,
   with the control that holds it.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both before your first change.

**The tasks to run once,
after the last change**:
`mise run //package/git-policy/cli:native:clippy`,
and `mise run //package/git-policy/cli:native:clippy:test-only-switches` where a line you wrote is behind that switch,
and `mise run //package/git-policy/cli:native:test:host -- push::push_wait` and
`mise run //package/git-policy/cli:native:test:host -- push::push_progress`.
A round runs no whole container gate (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"A round runs no whole container gate").

## What the report must say

Where the window's start is taken,
with the lines;
what the clock does at a close,
before and after;
the plant,
quoted red;
each neighbouring control and whether it moved;
the sentence a person reads on a stalled push,
before and after;
the part you added to the gate's record;
each task you ran and what it answered;
what you did not run,
and why.
Every claim about behaviour says what it rests on:
a real invocation,
the producer's source,
or a stand-in.
