# `pi-shared-subagent-driver` reports `pi-not-stopped` when a tool Pi started still holds Pi's output after `SIGKILL`

FOUND 2026-11-27T23:00:17-05:00,
when the run that cut part D of the handover's landed history ended `pi-not-stopped`
after its work had already been pushed
(`~/temp/agent/pi-runs/handover-landed-history-part-d-cut-to-open-work-by-its-ledger-1/summary.json`,
kept as `keep/pi-not-stopped/` of this round's scratch folder;
issue 6651,
filed 2026-11-28T07:38:15Z).
REPRODUCED 2026-11-30T03:03-05:00 on a fixture,
where Pi's own process was gone 40 ms after the `SIGKILL`
and the driver still reported it alive after 5000 ms.

This record is unapproved and not final:
the owner declares completion (rule `SGO`).
It says what the summary said,
what the driver's code does with the events it had,
and what the fixture showed.
It decides nothing about the fix,
which belongs to issue 6651.

## Symptom

A round's work is pushed and the round reads as a failure.
The run folder's `summary.json` says:

```json
{
  "endReason": "pi-not-stopped",
  "totalMilliseconds": 3174820,
  "turns": 193,
  "settled": 1,
  "feedProblem": "Error [ERR_STREAM_WRITE_AFTER_END]: write after end"
}
```

and the run's feed carries the driver's own words at `t` 3174806 ms:

```text
{"t":3174806,"kind":"problem","problem":"Pi was still running 5000 ms after SIGKILL."
```

while `sessionAtRest` adds "Pi's leaving could not be confirmed,
so the session may still be written under /home/user/.pi/agent/sessions/…".
The summary's `lastAssistantText` is the round's finished report,
so nothing of the work was lost,
and the launcher still saw a non-zero exit:
`pi-not-stopped` is one of the reasons that exit non-zero
(`package/pi-shared/subagent-driver/README.md:2021`).

The host was out of memory that hour.
Issue 6651 records the session's reading of it,
not a measurement of this run:
"`MemAvailable` read 0 kB several times between 23:07 and 23:20,
the swap device was full,
and `systemd-oomd` was ending build scopes".
The journal that would confirm it has since rotated away on this machine
(the user journal holds one boot,
2026-11-29T11:22:35-05:00 onward),
so the figure in section `Symptom` rests on the issue's own text.

## Root cause

Four facts,
in the order the code meets them,
then the state that decides between them.

1.  Ending a run gives Pi four stages of 5000 ms:
    closing its input,
    `SIGTERM`,
    `SIGKILL`,
    and a fourth stage for its standard error.
    `package/pi-shared/subagent-driver/src/driver-constants.ts:155` and `:161`:

    ```ts
    export const SHUTDOWN_GRACE_MILLISECONDS = 5_000;
    …
    export const SHUTDOWN_STAGES = 4;
    ```

    `put-the-run-away.ts:123-129` hands each stage what the teardown has left,
    which is the whole 5000 ms whenever 20 s of the 35 s teardown remain
    (`driver-constants.ts:175-176`).

2.  Each stage asks one question:
    has the connection heard that Pi is gone?
    `connection-to-pi.ts:308-320`:

    ```ts
    async function wentWithin(grace: number,): Promise<boolean> {
      const outcome = await Promise.race([
        closed.promise,
        wait(grace, 'still-running' as const, { ref: false, },),
      ],);
      return outcome === 'closed';
    }
    ```

    and `closed` is resolved in exactly one place,
    `markExited` (`connection-to-pi.ts:196-210`),
    which only two events reach:

    ```ts
    child.on('exit', function onChildExit() {
      // A tool Pi started can keep Pi's output open after Pi has gone, and then 'close' never comes.
      setTimeout(
        function stopWaitingForOutput() {
          releaseHandles();
          markExited(exitOfChild(),);
        },
        graceMilliseconds,
      ).unref();
    },);
    child.on('close', function onChildClose() {
      markExited(exitOfChild(),);
    },);
    ```

    (`connection-to-pi.ts:440-459`),
    whose comment names the very state this record is about.

3.  The `SIGKILL` stage and the fallback in section `Root cause` are given the same 5000 ms,
    and the stage's timer starts first.
    `leavePi` sends the signal and then waits
    (`connection-to-pi.ts:383-384`):

    ```ts
    signalPi('SIGKILL',);
    return await wentWithin(stageMilliseconds,);
    ```

    The fallback is only armed when the child's `exit` event arrives,
    which is after the signal was sent,
    so its 5000 ms run out a moment later than the stage's.
    The arithmetic is 40 ms:
    a Pi whose exit event arrives a fraction of a millisecond after the signal
    has its fallback fire a fraction of a millisecond after the stage's wait ends,
    and the fixture measured that fraction at 40 ms,
    from the signal to the witness seeing the parent gone.
    `exitDetails()` answered `{"signal":"SIGKILL"}` in that same probe.
    The repair the driver already holds for a child holding its output
    therefore lands just too late to be the answer the verdict reads.

4.  The verdict becomes the run's reason.
    `end-reasons.ts:79-81`:

    ```ts
    if (!stopped) {
      return 'pi-not-stopped';
    }
    ```

    so a run whose Pi is gone,
    but whose output a tool of Pi's still holds,
    is recorded as a run whose Pi may still be running.

The state that decides it is the pipe,
not the process.
`SIGKILL` ends Pi;
it does not end a descriptor Pi's child inherited,
so the child's `close` event can be long after its `exit` event,
which is why the driver carries the fallback at all
(`connection-to-pi.ts:443`,
"A tool Pi started can keep Pi's output open after Pi has gone,
and then 'close' never comes.");
the fixture is the measurement of that sentence.
The 2026-11-27 run's Pi had answered 192 tool calls in 193 turns
and was working with 331 338 tokens of a 1 000 000-token window
(`sessionStats` in the summary),
on a host out of memory;
whether it also sat in uninterruptible sleep is not established,
and nothing here needs it to be.

## Verification

Version under test:
`@monochromatic-dev/pi-shared-subagent-driver` at `main`'s `cfec607dfd`
(2026-11-29T21:20:17-05:00),
whose `connection-to-pi.ts`,
`driver-constants.ts` and `put-the-run-away.ts` hold no commit since 2026-11-26,
so the code read here is the code that ran on 2026-11-27.
The newest commit touching `connection-to-pi.ts` is `bfe26b49c6` of 2026-11-14T23:10:30-05:00
(`git log --since=2026-11-01 -- package/pi-shared/subagent-driver/src/connection-to-pi.ts`),
so the file that ran on 2026-11-27 is the file read here.
`driver-constants.ts` and `put-the-run-away.ts` were touched on 2026-11-27 and 2026-11-28,
and the grace arithmetic they hold is the same at `df3536d484`,
the head of `main` when the 04:21 start of that day ran.
Node 26.13.1,
the version Pi printed in its own crash of the same night.

The harness is `keep/harness/harness.ts` of this round's scratch folder,
with its stand-in Pi in `keep/harness/stand-in-pi.ts`.
It opens the driver's real channel
(`startConnectionToPi`,
from the package's built `dist/final/node/index.mjs`) to a stand-in `pi` on a fixture `PATH`,
sends one `get_state`,
and ends the run with the shipped grace of 5000 ms per stage.
The stand-in ignores its input closing and `SIGTERM`,
and in one arm starts a child that inherits its standard output and error and keeps them,
which is the shape of a Pi with a tool still running.
That child watches its own parent and writes the moment the parent is gone,
so the killed process is timed by a process that outlives it.

What works cleanly,
which is the control that the harness can see a stopped Pi at all
(`keep/measurements/pi-not-stopped-arms.log`):

```json
{ "arm": "alone", "stopped": true, "reason": null, "problems": [], "endOfEndingMs": 207,
  "exitDetails": { "code": 0 } }
```

What fails,
the same harness with the child holding the output:

```json
{ "arm": "keeps-output", "stopped": false,
  "reason": "Pi was still running 5000 ms after SIGKILL.",
  "problems": ["could not keep Pi's standard error: Error [ERR_STREAM_PREMATURE_CLOSE]: Premature close"],
  "endOfEndingMs": 15076, "exitDetails": { "signal": "SIGKILL" } }
```

and the stand-in's own record of the same 15 seconds,
times as its processes wrote them:

```text
2026-11-30T03:02:59.573Z stand-in-pi started a child that keeps the output, pid=3730948
2026-11-30T03:02:59.574Z stand-in-pi started pid=3730926
2026-11-30T03:02:59.588Z witness: watching parent 3730926
2026-11-30T03:03:04.498Z stand-in-pi SIGTERM received, staying
2026-11-30T03:03:09.538Z witness: parent 3730926 is gone
```

The `SIGKILL` was sent 5000 ms after the `SIGTERM`,
so Pi's own process was gone within about 40 ms of it,
and the driver's verdict still read "still running".

The positive control for how long a `SIGKILL`ed child takes on this host
(`keep/harness/measure-kill-to-exit.ts`,
five rounds of four arms interleaved,
`keep/measurements/kill-to-exit-latency.log`):

```json
{ "idle":    { "runs": 5, "minMs": 1.294, "medianMs": 1.73,  "maxMs": 2.381 },
  "heap":    { "runs": 5, "minMs": 17.821, "medianMs": 21.185, "maxMs": 22.02 },
  "written": { "runs": 5, "minMs": 1.482, "medianMs": 2.062, "maxMs": 3.022 },
  "stopped": { "runs": 5, "minMs": 1.421, "medianMs": 1.614, "maxMs": 2.134 } }
```

A child holding 256 MB took longest at 17.8 to 22.0 ms;
a child stopped with `SIGSTOP` before the `SIGKILL` took 1.4 to 2.1 ms.
The 5000 ms stage is more than two hundred times the slowest of these,
so on an unloaded host it is not the process that spends it.

Not run,
and why:
a real Pi killed on a host out of memory.
That needs memory pressure this machine must not be given (rule `NLG`),
and a process in uninterruptible sleep needs a stalled disk,
a dead network filesystem or a stopped file-system server,
which no probe on this host may arrange
(`doc/troubleshooting/sigkill-does-not-end-a-process-in-uninterruptible-sleep.md`,
"Verification").
What the 2026-11-27 run's Pi did inside its last 5000 ms is therefore still open;
what it did not need to do is die,
since the fixture shows the verdict arriving with Pi already gone.

## Verified workarounds

Each is available today,
and each names what it costs.

1.  **Read the run as finished when its own last words say so.**
    The summary's `lastAssistantText` is the round's report,
    and the branch it pushed is on the remote.
    This is what the coordinating session did on 2026-11-27,
    and the round's 73 cut commits,
    its mends and its merge are in `main`.
    - Tradeoff:
      the exit status stays non-zero,
      so anything keyed on it,
      such as a batch file that retries a failed run,
      still sees a failure and can start the same work twice.
2.  **Start the run as a `systemd-run --user --unit` unit,
    not as a bare command.**
    The package README says what that buys (`README.md:2639`):
    "A run started as a systemd unit gets its processes cleaned up by the unit,
    which is what ends a Pi that outlived these signals."
    - Tradeoff:
      the unit's stop is what ends Pi,
      and the driver's summary still reads `pi-not-stopped`,
      because the driver's own evidence never arrived in time;
      the run is clean on the machine and unclear in its record.
3.  **Give the output fallback a bound shorter than the stage it rescues**
    (a change to `connection-to-pi.ts:440-453`,
    not made by this round).
    A fallback of,
    say,
    half the stage would mark Pi gone at 2500 ms after its `exit` event,
    well inside the stage's 5000 ms,
    and the verdict would read `stopped`.
    - Tradeoff:
      the run's standard-error copy is then cut at that bound,
      so the tail of what Pi printed after it died is missing from `stderr.log`,
      and `settleStandardError` reports the cut as a problem of its own
      (`connection-to-pi.ts:331-350`).
      Which is the smaller loss is the owner's call,
      and issue 6651 asks for a measurement before a bound is chosen.
4.  **Wait on Pi's own exit instead of on the pipes**
    (issue 6651's other half,
    also not made).
    A pidfd for the child answers when the process is gone,
    whatever its children still hold.
    - Tradeoff:
      Pi's exit is not the end of its output,
      so the driver would have to keep the copy's own bound as well,
      and a summary written before the copy ends can be short of Pi's last words.

## What does not work

- Sending `SIGKILL` a second time,
  or sending it earlier:
  the process was gone within 40 ms of the first one,
  and the stage's question is about the pipe.
- `SIGTERM` first:
  the stand-in ignored it,
  as a Pi busy in its own teardown can,
  so that stage spent its whole 5000 ms
  (the fixture's ending took 15 076 ms:
  the stage that closed the input,
  the `SIGTERM` stage,
  the `SIGKILL` stage whose verdict was the false one,
  and 76 ms for the standard-error copy to settle).
- Raising the stage to 15 s or a minute:
  the fallback is given the same number as the stage,
  so the two stay tied and the verdict stays late by the same margin,
  only larger.
  No measurement on this machine supports a longer bound:
  the slowest killed child measured here took 22.0 ms.
- Reading `exitDetails()` as the answer:
  it answered `{"signal":"SIGKILL"}` in the same probe where the verdict said Pi was still running,
  because `markExited` ran 40 ms after the verdict was taken
  (`connection-to-pi.ts:465-467` returns `state.exit`).
- Treating `pi-not-stopped` as "the work was lost":
  this run's 193 turns,
  its report and its pushed branch were all there.

## Where this sits beside the other records

`doc/troubleshooting/sigkill-does-not-end-a-process-in-uninterruptible-sleep.md`
records a different mechanism for the same words:
a process in uninterruptible sleep cannot act on `SIGKILL` at all,
and its parent waits for the kernel.
That record explains a wait that lasts;
this one explains a verdict that is taken 40 ms after the process went,
so neither replaces the other.
The start of the same night's runs,
which ended on the sops store read instead,
is in `doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`.

## Upstream filing decision

Nothing to file,
and nothing is filed.
The tracker for the driver's own part is this repository's issue 6651.

Walked through the six constraints:

1.  Is it really upstream's fault?
    No.
    A `close` event that waits for the child's stdio streams is the behaviour the driver's own comment
    records and the fixture measured,
    and a tool that inherits its parent's pipes and outlives it is ordinary.
    The bound that reads the wrong event is this repository's driver.
2.  Can upstream fix it?
    Not applicable:
    there is nothing for Node or Pi to fix.
3.  Are they supporting this use case?
    Not applicable.
4.  Would the repo welcome our contribution?
    Not applicable,
    since no contribution is proposed to anyone else's repository.
5.  Will they fix it?
    Not applicable.
6.  Have we prototyped a minimal fix?
    No,
    and this round did not:
    the record's task was the write-up,
    and issue 6651 asks for a measurement of how long a killed Pi takes
    before any bound is chosen.
    The fix shape is workarounds 3 and 4 above,
    each with its trade-off written down.

`.out-of-scope/` was not consulted,
because no upstream filing is proposed.

## What was done about issue 6651

Unapproved and not final:
the owner declares completion (rule `SGO`).
On 2026-12-16 the driver kept the 5000 ms bound and took the smaller way in issue 6651.
`connection-to-pi.ts` now reads the status the operating system gave the process as well as the exit its own fallback marked,
asks once more after every stage of the ending,
and only then reports whether Pi went.
`end-reasons.ts` never turns a seen exit into `pi-not-stopped`,
`what-a-run-leaves-behind-when-it-ends.ts` looks once more before writing `summary.json`,
and the summary carries `piExit` and the reason the run earned.
`doc/decision/` names no earlier decision on this bound.

Open and not done:
no measurement was taken under memory pressure (rule `NLG` forbids loading this host),
no pidfd wait was added,
and the summary does not read the run's unit control group,
so it does not say whether that group still holds a process.
The controls are `src/end-reasons.unit.test.ts`,
`src/connection-to-pi.unit.test.ts` and the drive test
in `src/drive-pi-subagent.unit.test.ts`,
using the stand-in of `src/stand-in-pi-ending-with-output-held-fixture.ts`.
