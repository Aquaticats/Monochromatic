<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-a-service-that-says-it-ends-now-ends-by-the-signal-that-stopped-it
KIND: fix
ISSUES: 6382
TITLE: A service whose stop wait reaches its bound ends by the stopping signal, however long the step after that line takes.
CPU: 400
MEMORY: 24G
QUOTE: package/git-policy/cli/SPEC.md :: a standard error that is a full pipe or stream loses the line, and the service still ends by the signal.
QUOTE: AGENTS.md :: A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise; report the measured cause, never host load.
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail: commit it, remove the guard, rebuild, run, restore; restoring discards uncommitted work on that file.
REPORT: whether the failure stood on today's `main` and what you ran; which step after the line did not return, from the lines and the measurement; the plant and its red run; the order the shutdown now uses and the bound it adds; the branch `e353f89140` and what of it you took or left; each task you ran and what it answered; what you did not verify, and why.
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
Commits it cannot finish itself are handed to a long-lived commit service.
When the account's service manager stops that service,
the handler records the stop and wakes a shutdown task,
which tells every waiter,
waits a bounded time for the Git processes and the landing in flight to end,
writes one line if the bound was reached,
and then ends the process by the signal that stopped it.

The shutdown is `shut_down_after_a_stop`,
at `package/git-policy/cli/src/native/service/service_server_shutdown_after_a_stop.rs:80`:
`tell_the_stop_and_wait_for_the_work(SETTLE_CEILING)`,
then the line,
then `crate::service_index_prestage::remove_the_file_made_ahead()`,
then `end_by_the_signal(signal)`.
The bound is `SETTLE_CEILING` (`package/git-policy/cli/src/native/process/stop_of_the_service_noticed_by_its_children.rs:69`),
and the kernel's last resort,
`LAST_RESORT` (`:81`),
is that bound plus `STOP_GRACE`.
`SPEC.md` states the rule this task is about,
beside the shutdown's own line:
"a standard error that is a full pipe or stream loses the line,
and the service still ends by the signal."
The line is the one the issue quotes:

```text
stopped: 2 pieces of work were still unfinished after 24 seconds, so the service ends now
```

The code builds that sentence with its own log prefix and two more words,
in the `format!` at `package/git-policy/cli/src/native/service/service_server_shutdown_after_a_stop.rs:83`.

In the full container gate on release `0.6.1-alpha.44` (commit `0f07c4f0ee`,
2026-11-15),
two controls of `package/git-policy/cli/src/native/binary/binary_service_stop_ends_its_gits_tests.rs` failed:
the service printed that line and then did not end until the control's own alarm,
so the control read signal 14 (`SIGALRM`) where it expects 15 (`SIGTERM`).
The gate on alpha.43 failed three of 9,148 tests and alpha.44 six of 9,173;
a full run of the suite outside the container passed these tests.
That is the issue's text (issue 6382).

A comment of 2026-11-24 the issue carries adds two things and asks that they be checked against today's `main`:
"The service-stop controls do not fail on `main` by themselves:
they need memory pressure (about three in a hundred with the container's cap lowered,
none of eight at the gate's own two GiB),
and the stack of a stuck service was never obtained."
And a branch exists and is not merged:
`fix/git-policy-cli-service-stopped-during-a-hung-branch-write-ends-by-its-own-shutdown-in-the-gate-container`,
tip `e353f89140`,
four commits ahead of `main`,
which "makes the shutdown wait for its last sweep within a ceiling,
and names the abandoned sweep in the service's last line".

The project's rule for a control that passes alone and fails in its suite is `AGENTS.md` `SUF`:
"A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
report the measured cause,
never host load."
A service that prints "so the service ends now and leaves them" and then does not is a defect in the product,
whatever load made it show.

## Your task

One thing:
the shutdown whose bound has run out ends by the stopping signal,
whatever the step after its line does.
Find first why the shutdown that had written the line did not reach the signal,
by reading every step between the two and by a plant that makes one of them slow;
nothing after the line may be unbounded,
and nothing after it may be skipped where the product owes it.

## What the build has to meet

1. **The step,
   named.**
   Which step after the line took the time,
   with the lines that decide it,
   and the plant that forces it without load:
   a step made to block past `LAST_RESORT` shows the shape in a few runs rather than in a hundred.
   `AGENTS.md` `GFP`:
   "A guard test proves nothing until shown to fail:
   commit it,
   remove the guard,
   rebuild,
   run,
   restore;
   restoring discards uncommitted work on that file."
2. **The order after the bound.**
   The line,
   everything the product owes after it,
   and the signal,
   each with its own bound or with a shape that cannot block;
   and the last resort stays the last resort,
   so a shutdown whose worker is blocked still ends.
   Where a step can be neither bounded nor skipped,
   say what the product gives up and why that is right.
3. **The controls.**
   A control that makes the shutdown meet its bound and proves it ended by `SIGTERM` within the bound,
   in a few runs,
   with no lowered memory cap needed;
   and the two controls that failed in the issue's gate run again,
   at the gate's own cap.
   `AGENTS.md` `SUF` is quoted in the header for what a failure of theirs means:
   name the cause,
   never the load.
4. **The abandoned sweep.**
   Issue 6382's branch `e353f89140` takes a shape where the shutdown waits for its last sweep within a ceiling and names it.
   Read that branch's commits,
   say what of the shape still fits today's code,
   and take it only where your own reading of `main` agrees;
   the line the branch prints must not promise more than the service did.
5. **What a person sees.**
   The stop line,
   before and after,
   for a service that met its bound:
   it must say what was left unfinished,
   that the service ends now,
   and what a person does about it.
   Quote both.
6. **The gate record.**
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
and `mise run //package/git-policy/cli:native:test:host -- stop_of_the_service_noticed` and
`mise run //package/git-policy/cli:native:test:host -- service_server_shutdown`,
and the control you add or move.
The controls of `binary_service_stop_ends_its_gits` start a real service and end processes they started:
they run in the gate's image,
so run the two you touch by name through `mise run //package/git-policy/cli:native:test:binary:host -- service_stop_ends_its_gits`.

A round runs no whole container gate (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"A round runs no whole container gate").

## What the report must say

Whether the failure stands on today's `main` and by what you saw;
the step after the line and the lines that decide it;
the plant,
quoted red;
the order after the bound,
each step with its bound,
and what the last resort still covers;
the stop line before and after;
what you took and left of `e353f89140`;
the part you added to the gate's record;
each task you ran and what it answered;
what you did not run,
and why.
Every claim about behaviour says what it rests on:
a real invocation,
the producer's source,
or a stand-in.
