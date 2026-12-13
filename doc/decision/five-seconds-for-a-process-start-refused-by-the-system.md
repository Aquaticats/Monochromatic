# Five seconds for a process start refused by the system

## Decision at 2026-12-13T11:56:47+00:00

The owner chose to keep the five-second ceiling for Git and mpm when the system
refuses a new process with `EAGAIN`.
Reassess it when a real refusal supplies timing and limit evidence.
This leaves the pause schedule unchanged.
The ceiling bounds the sum of requested pauses.
Scheduling and other work can make the elapsed time longer.

Git uses the `START_RETRY_BUDGET` in `package/starting-and-watching-programs/core-rust`.
The mpm shadow has its own in `package/mpm-shadow/cli/src/start_retry.rs`.
Keep the two values in step.
The separate wait for an executable that is being written has a different cause and a different limit.

## Evidence and limits

Codex checked the published programs in disposable homes with controlled process start refusals.
The programs requested 4,630 ms of whole pauses.
The next pause would take the sum past five seconds.
After 14 refusals the command could still run.
With 15 refusals the command did not start.
See [the Git diagnostic checks][start] and [the distinction from a busy executable][busy].
These checks exercise the retry decision.
They do not measure how long a real shortage lasts.

A cumulative refusal count alone gives no duration.
If a normal workload encounters another refusal,
record the affected command,
the elapsed interval through recovery or failure,
the process and task limits in force,
and changes to the relevant kernel counters.
Do not manufacture host load.
The implementation references and this account await owner review.

[start]: ../troubleshooting/git-recommends-reinstalling-after-a-refused-start-or-lost-wait.md
[busy]: ../troubleshooting/mpm-shadow-a-start-refused-because-the-program-is-being-written.md
