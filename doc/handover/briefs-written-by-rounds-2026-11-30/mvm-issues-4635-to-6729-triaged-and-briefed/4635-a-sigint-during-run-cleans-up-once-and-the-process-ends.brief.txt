```text
NAME: mvm-cli-a-sigint-during-run-cleans-up-once-and-the-process-then-ends
KIND: fix
ISSUES: 4635
TITLE: A SIGINT or SIGTERM during `mvm run` cleans up once, re-raises the signal with no listener of its own left, and the process ends.
 CPU: 400
MEMORY: 16G
QUOTE: package/mvm/cli/src/backend/ephemeral-run.ts :: Signal handler that runs cleanup then re-raises the signal.
QUOTE: package/mvm/cli/src/backend/ephemeral-run.ts :: Disposable guard that detaches the signal handlers and destroys the ephemeral VM on scope exit.
QUOTE: AGENTS.md :: A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
REPORT: the handler's shape before and after with the lines, each control red and then green with the child it started and the number it signalled, the printed lines of one interrupted run, the tasks run, and what you did not verify
```

BODY:

## What this is

`package/mvm/cli` builds `mvm`,
the tool this repository uses to make,
run commands in,
copy files to and destroy virtual machines.
`mvm run` makes an ephemeral machine,
runs one command in it,
and destroys it again.
The lifecycle of that machine is `package/mvm/cli/src/backend/ephemeral-run.ts`:
`ephemeralRun` creates the machine,
runs the command,
and destroys the machine on the way out through `await using _guard`,
whose `asyncDispose` removes its two signal listeners and calls `cleanup()`.

The interruption path is broken today.
`onSignal` logs,
runs `cleanup()`,
and then re-raises the signal with `process.kill(process.pid, signal)`;
but the SIGINT and SIGTERM listeners are still registered at that moment,
because the only code that removes them is the guard's `asyncDispose`,
which cannot run while `ephemeralRun` is still pending.
A re-raised signal with a listener attached re-enters that listener,
so the sequence cleanup,
destroy,
re-raise repeats:
the process never dies,
never regains the default signal behaviour,
and on a cloud backend it sends repeated destroy requests at a machine that is already gone.
The first cleanup does destroy the machine,
so nothing leaks;
what is lost is the teardown the code was written for,
and the person's Ctrl+C.

What the issue records,
in its own words:

> Fix shape:
> remove both listeners before re-raising,
> or exit explicitly.

and:

> The first cleanup does destroy the VM,
> so nothing leaks,
> and the intended fail-loud teardown is defeated by the hang.

The issue says nothing about a case for it,
and there is none:
`package/mvm/cli/src/backend/ephemeral-run.unit.test.ts` covers the two size floors,
the clone,
and the refusal of a floor beside a source,
and no signal at all.

## Your task

One thing:
an interruption of `mvm run` ends the process,
once cleanup has run.

1. **Read the whole path first,
   and say what you found.**
   Who else registers a SIGINT or SIGTERM listener in this process (`rg -n "process.on|signal" package/mvm/cli/src/`)?
   What runs after `ephemeralRun` returns (`cli.ts`'s dispatch,
   the failure report at its end)?
   A handler that removes only its own two listeners re-raises into whatever is left,
   and if something else in the process listens,
   the process still may not die;
   say in your report what the process's listener set is at the moment of the re-raise.
2. **Fix it so the re-raise reaches the default behaviour**,
   by the smallest shape that is true of that listener set:
   - remove both listeners before re-raising,
     as the issue's first shape says,
     and re-raise only when nothing else in the process speaks for that signal;
     or
   - exit explicitly with the status the signal's default would produce (`128 + the signal number`),
     which is deterministic and needs no listener bookkeeping;
     or
   - whatever the code makes possible that is simpler and true.
     Weigh the candidates and say why the one you took is right for this process,
     not only for this function.
     Rule `PP6` of `AGENTS.md` holds:
     the message goes in the thrown error or the documented exit,
     not in a `console.error` before it,
     and `process.exitCode` is set only for a non-standard status.
3. **Clean up once,
   and say so once.**
   The guard's `asyncDispose` also calls `cleanup()`,
   so an interrupted run must not destroy the machine twice:
   either the handler takes the guard's work over (and the guard does not run it again) or the handler waits for the same promise.
   Say in your report how many destroy calls one interruption makes,
   and why that is the number it is.
4. **A control that sends a real signal to a process it started.**
   Rule `GFP` of `AGENTS.md` says a control proves nothing until it is shown to fail,
   and the red here is the hang itself.
   The shape:
   - the case starts a child of its own:
     a small program that calls `ephemeralRun` with stand-in operations (a create and a destroy that record their calls,
     and a command that waits),
     so the child is in the middle of the run when the signal arrives;
   - the case sends SIGINT to **that child**,
     by the process number the start answered,
     and never to itself,
     never to its own process group and never by name;
   - the case asserts the child exits within a deadline,
     and that the stand-in's destroy was called exactly once,
     and that the child's status is the one the fix promises (the signal's death if it re-raised,
     or `128 + the signal number` if it exited);
   - the red is the same case against the code as it stands:
     the child does not exit within the deadline and must be killed by the case,
     which then reports the timeout.
     Show that,
     quote it,
     then make it green.
     A signal sent to the suite's own process,
     or to a process the case did not start,
     is not a control here:
     it would end the run that is reading the result.
5. **Say what a person sees.**
   The lines an interrupted run prints:
   the received-signal line,
   the destroy line,
   and then the shell's own report of the signal.
   Quote the whole output of one interrupted run of the child.

## What the work has to meet

- **The control shown red first**,
  with the deadline that makes it red and the kill the case had to send.
- **The control green,
  once**:
  the child exits on its own,
  the destroy happened once,
  and the case does not have to kill anything.
- **Two signals,
  not one**:
  an interruption can be SIGINT (a person's Ctrl+C) or SIGTERM (a manager's stop).
  Both reach `onSignal` today,
  so both get the same case or the same case run twice,
  and your report says which.
- **No loop left behind**:
  after the change,
  the process that gets a second SIGINT while it is cleaning up still ends;
  say what happens,
  because a person who presses Ctrl+C twice is the common case.
  If the second signal's behaviour is worth a sentence in the report only,
  say why.
- **Nothing of this machine is signalled.**
  The only process any control signals is its own child.
  No guest is made for this task:
  the stand-in operations record what a create and a destroy would do.

Run once after your last change,
from your worktree's root,
in a scope of its own as your rules require:

```sh
# run in the worktree root
mise run //package/mvm/cli:lint
mise run //package/mvm/cli:test:unit -- src/backend/ephemeral-run.unit.test.ts
```

The first runs the type check and the oxlint run after the build both read;
the second builds the package and then runs the file that holds this helper's cases,
plus whatever file you add.
A case that starts a child makes the file slower;
keep it to the SIGINT and SIGTERM arms and do not run the file in a loop to make a rare hang common.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written;
read it before your first edit,
and note what it says about a case that starts a child:
the child is the case's own,
its stdin and stdout are the case's,
and it is ended by the case before the case ends.
`package/mvm/cli/README.md`'s "Running commands" section is where a person reads what `mvm run` does;
if it says nothing about an interruption and the behaviour now deserve a sentence,
add one and name it.

## What your report must say

- the handler's shape before and after,
  with the lines,
  and the full listener set at the moment of the re-raise;
- the candidates for the fix,
  what each gives up,
  and why you took the one you did;
- how many destroy calls one interruption makes,
  before and after the change,
  and why;
- each control (SIGINT,
  SIGTERM),
  red and then green,
  with the child it started,
  the number it signalled,
  the deadline,
  and the output of each;
- what a second signal during cleanup does,
  and what a person sees in the whole output of one interrupted run;
- the tasks you ran and what they answered,
  and what you did not verify,
  and why.
