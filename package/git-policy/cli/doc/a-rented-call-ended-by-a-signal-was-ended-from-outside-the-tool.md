# A rented call ended by a signal was ended from outside the tool

Status:
**unapproved and non-final**.
Written by the round that traced the end of a rented call,
from five kept logs of 2026-12-08,
from a control and its plant,
from three real calls under a strace trap,
and from the user manager's journal.
The owner declares completion.

What it answers:
what the notice's line proves and what it does not,
which sentence a call ended by the tool's own bound prints instead,
how a trace of a real call names the sender when there is one,
and what a round does when its call is ended by a signal.
It does not name the sender,
and the section "What this page does not settle" says why.

## The five logs of 2026-12-08

Five rounds' kept logs were last written within 33 milliseconds of each other (`stat`,
07:49:55.595 to .628),
so the five ends are one event of this machine.
None of them holds a `Summary` line,
and every one ends with the notice's line rather than with the action's own status.

- `final-binary-whole-ij-r3.txt`:
  186,615 bytes,
  1,180 lines,
  last test `PASS [ 7.873s] (1082/1557)`.
- `rented-test-binary-at-4e4b569e81.log`:
  435,890 bytes,
  2,227 lines,
  last test `PASS [ 0.642s] (1422/1557)`.
- `rented-test-whole-library-at-0510f91655.log`:
  1,609,255 bytes,
  9,194 lines,
  last test `PASS [ 0.062s] ( 9151/12587)`.
- `resume-test-whole-library-on-the-final-tip.log`:
  2,222,208 bytes,
  12,626 lines,
  last PASS line `(12584/12587)`.
- `resume-subvolume-parallel-alone-at-2e84212f35.log`:
  2,814 bytes,
  36 lines,
  `RENTED-MACHINE: prepared`,
  then the snapshot push,
  then the notice.

The sharpest of the five is the last:
its call was ended 47 seconds after it started,
while the snapshot was still being pushed and before any test ran,
so no bound of the tool was running at all.
An action's own bound is 2,400,000 ms,
and the push is one host command under 120,000 ms.

## What the tool does with a signal, and what it never does

`announceTheMachineOnInterrupt` in `bin/native-rented-machine-interrupt-notice.ts` is installed for the whole call from `main` on,
which is the `using _watch = ...` in `bin/native-rented-machine.ts`.
For three signals,
`SIGHUP`,
`SIGINT` and `SIGTERM`,
it prints

```text
git-policy rented machine: <signal> ended this call, so '<machine>' stands; delete it with: mvm <words> destroy <machine>
```

on standard error,
and then re-raises that signal to its own process.
`stopEveryLiveStepAndEndAsTheSignalEnds` in `bin/mvm-guest-live-steps.ts` does the same for the step commands a call holds.
So the notice's line is proof of a signal received,
and never of one the tool sent.

The tool's only sends are two,
and neither can start an end:

- the re-raise of a signal it has just received,
  to its own process,
  which is `announced` in `bin/native-rented-machine-interrupt-notice.ts`;
- `SIGKILL` to the process group of a command the call itself started,
  when that command passes its bound,
  which is `stopProcessGroup` in `bin/process-group-stop.ts`,
  the one place a group is signalled,
  and `stopAtDeadline` in `bin/command-deadline.ts`,
  which decides when.

No line of the package reads a process number from a file,
and no line of it signals a process it did not start.

## The tool's own bounds, and the sentence each prints

An action's own script runs inside the machine under one bound,
and this host follows its log under one margin more:

- `ACTION_TIMEOUT_MS` is `2_400_000` in `bin/native-rented-machine.ts`;
- `FOLLOW_FINISH_MARGIN_MS` is `120_000`,
  and the follower is given the first bound plus this one,
  which `runInTheMachine` does.

A bound that fires prints its own sentence and no notice,
because no signal arrived:

```text
<step> was still running after <n> ms, the bound it is given, so it and everything it started were stopped.
```

That text is the caller's,
and two callers give it:
`runStartedCommand` in `bin/native-verification-process.ts`,
and `awaitStepCommand` in `bin/mvm-guest-step-command.ts`.
The follower has a third end of its own,
for a log that never shows the end mark,
which is `followed` in `bin/native-rented-machine-log-follow.ts`:

```text
<log>: the action wrote no status line inside the bound this call gave it, so this call stopped following it and the machine keeps it; read <log> in the machine's shared folder, or delete the machine
```

The end mark is the line the detached script appends last,
which is `ENDED_MARK` in `bin/mvm-guest-command-line.ts`,
and every call reads its own log,
named `rented-action-<action>-<call token>.log` by `bin/native-rented-machine-log-names.ts`,
so no line of an earlier action can stand in this call's log.

## The control: a call its own bound ends prints its own sentence, and no notice

`bin/native-rented-machine-log-follow.unit.test.ts` holds two cases under `a call ended by its own bound`.
Each runs as its own child process,
because installing a signal watch changes a fact of the whole process.

- `ends with the tool's own bound sentence, and prints no interrupt notice` is the case that arms the notice as `main` does,
  and hands `followGuestLog` the package's own `readPage` seam with a reader that never writes a status line.
  It requires the refusal's sentence,
  requires no line holding `ended this call`,
  and requires the `mvm` stand-in to have recorded no call at all.
- `prints the interrupt notice, and ends by the signal, when the same watch meets a signal` is the positive control of that requirement:
  the same watch meets a `SIGTERM`,
  prints the notice's line,
  and the child ends by the signal.

The plant that shows the control can be red:
a `console.error` of the notice's own sentence put on the follower's deadline branch made the first case fail by name,
from an assertion and not from a build,
on the line `expect(run.stderr,).not.toContain('ended this call',)`.
The plant was then taken out,
and the file was green again.

## The trap, and the positive control that shows it prints a sender

The trap is `strace` in front of the call's own command,
with only signals kept:

```sh
# run from this package's worktree; <the round's label> is the round's own machine name
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  -p MemoryMax=8G -p CPUQuota=700% -p TasksMax=2048 -p IOWeight=1 -p RuntimeMaxSec=1800 \
  -- strace --follow-forks --trace=signal --output=<the round's kept trace file> \
  mise run //package/git-policy/cli:native:rented:<action> -- <the round's label>
```

One line of such a trace is worth reading only if the trap prints a sender when there is one,
so the trap has a positive control of its own,
which is `bin/native-rented-machine-the-trace-of-a-signal-names-its-sender.unit.test.ts`.
Its signaller starts the tracer over `sleep` as its own process group,
sends `SIGTERM` to that group,
and prints its own process number;
the case requires the trace's line for the signal to carry that number as `si_pid`.
Run by hand on 2026-12-08,
with the signaller at process 1136170,
the trace held

```text
1136173 --- SIGTERM {si_signo=SIGTERM, si_code=SI_USER, si_pid=1136170, si_uid=1000} ---
1136173 +++ killed by SIGTERM +++
```

The second case of that file runs the same trap over a program that ends at once,
and requires no `si_pid` and the tracer's own `+++ exited with 0 +++` line,
so a trace with no signal in it is told from a trace that never traced anything.

## What the three real calls' traces say

Three calls were trapped,
each once,
each in its own capped scope,
on one `c3-16-flex` machine the round made and then destroyed.

- `native:rented:check`,
  10:11:04 to 10:15:28,
  exit 0,
  trace 1,526,871 bytes.
- `native:rented:clippy`,
  10:15:33 to 10:19:03,
  exit 0,
  trace 1,112,261 bytes.
- `native:rented:test` with the filter `foundation::iso_time`,
  10:19:07 to 10:23:08,
  exit 0,
  7 tests run of 7,
  trace 1,396,930 bytes.

Each trace holds the call's whole process tree:
121,
85 and 109 signal lines,
every one of them a `SIGCHLD` of a process the call itself started,
and each trace ends with the tree's own `+++ exited with 0 +++`.
**Not one line of the three traces is a `SIGTERM`**,
so no signal reached any of the three calls,
and **no sender was shown**.

The trap was armed,
and the traces say so in their own lines:
a `SIGCHLD` line is a signal the tracer saw inside the tree,
and the exit line is the tracer's report of the call's own end.
The positive control above is what says such a tracer prints `si_pid` for a signal that is delivered.

## What the journal says about the instant, and what it rules out

Read from the user manager's journal for 07:35 to 08:05 on 2026-12-08,
and for the 21 minutes the three trapped calls ran.

- 24 transient scopes ended within five seconds of 07:49:55,
  and their wall times run from 9.0 s to 470.9 s,
  so no one per-scope bound ended them.
- Six scopes carrying the same kind of agent command were alive at that instant and kept running past it,
  ending at 07:50:19,
  07:50:28,
  07:53:40,
  07:55:29,
  07:59:33 and 08:00:56.
  So the instant took most of the slice and not all of it,
  and the sender is not a stop of the whole slice.
- The counts of the morning of 2026-12-08 read by the survey round that gathered these logs are these:
  seven lines for a unit that reached its runtime limit,
  and none of them names one of the killed calls' units;
  `agent-work.slice` named nowhere in the journal of the day,
  so no request to stop the slice stands there;
  `Stopping` nowhere in the half minute around the instant;
  and no kernel cgroup out-of-memory line in that minute.
  An out-of-memory end would be `SIGKILL` anyway,
  which prints no notice at all.
- In the 21 minutes of the three trapped calls,
  348 scopes of the run's slice ended,
  and no second holds more than three of them.

So the shape the journal names is this:
an outside sender ended most scopes of `agent-work.slice` in one instant,
left others of the same kind running,
and did it with a signal the tool handles,
not with a bound,
a runtime limit,
a slice stop or the kernel's out-of-memory end.
A sender that hits one process and not the outer scope of the round that started it is no signal of the tool:
every send of the tool is `SIGKILL` to a group it started,
or the re-raise of a signal it received.

## What a round does when its call is ended by a signal

The action runs detached inside the machine,
and that is why a killed call's work survives it.
The package's guide says it in these words,
in `how-to-write-this-packages-code-and-tests.md`,
"What one call does":

```text
The output is the machine's own, streamed to the call's output while it is written,
and the call ends with the action's exit status. `mvm exec` answers only once its command has ended,
so the action runs detached in the machine, and the call reads its log a page at a time.
```

So a round whose call was ended by a signal does this,
and does not run the action again first:

1.  The machine stands,
    and the notice's line names it and the command that deletes it.
    Nothing of the machine is lost by the end of the call.
2.  The action's own log in the machine holds the action's end.
    It is the log the call printed its own name for,
    which is `<the shared folder>/rented-action-<action>-<call token>.log`,
    and its last line is `DONE=<status>` when the action has ended.
3.  Read that log before anything is run again.
    A finished action needs no run:
    its status is in the log,
    and its output is there whole.
4.  Run the action again only when the log holds no `DONE=` line,
    and then only after reading what the log's last lines say.
    A second call compiles only what changed,
    because the machine keeps its build folder.

## What this page does not settle

The sender is not named.
Three real calls under the trap met no signal,
and the journal's shape narrows the sender to something outside the tool,
which ends most scopes of the run's slice in one instant and leaves others running,
but no record of 2026-12-08 names it.
A round that catches one names it from the trace's `si_pid` line,
by the program and process that number belonged to at that moment.

The control covers the follower's own bound and the notice's silence at it.
It does not cover a call ended at the host command bound,
which is `runStartedCommand` in `bin/native-verification-process.ts`,
and that bound prints the same kind of sentence and no notice,
so its own control would be a second case of the same shape.

No Rust of this package changed for this page,
so no check,
clippy or test run of the crate was owed for it.
