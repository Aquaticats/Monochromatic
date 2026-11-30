<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-the-start-probes-group-control-holds-its-child-until-its-kill
KIND: test
ISSUES: 6349
TITLE: The control of a forked child's process group depends on nothing but the kill for the ending it reads.
CPU: 400
MEMORY: 24G
QUOTE: AGENTS.md :: A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise; report the measured cause, never host load.
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail: commit it, remove the guard, rebuild, run, restore; restoring discards uncommitted work on that file.
QUOTE: package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md :: so a round runs the modules it touched and the whole container gate stands in for a whole-library run.
REPORT: whether the failure held and what showed it; the order the plant forces and its red run; how the control now holds its child until the kill; whether the product's own use of the same call can meet the same order and what it does then; each task you ran and what it answered; what you did not verify, and why.
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
Before it starts the work a Git command needs,
it probes the repository for the processes and locks that stand in the way,
and that probe forks children and puts them in a process group of their own so it can end the whole group.

The control is `a_process_group_is_made_and_its_kill_is_a_signal`,
at `package/git-policy/cli/src/native/start_probe/probe_processes_tests.rs:58`.
Its child,
forked from the test,
reads one byte from standard input and then exits with status 0;
its parent calls `set_process_group(pid)`,
then `kill_process_group(pid)`,
then `wait_blocking(pid)` and expects `Exit::Signaled { signal: SIGKILL }`.
The control's own doc says the ending of a killed group is a signal and never an exit status.

It failed once,
on 2026-11-22,
in one whole container gate,
at test 6393 of 9879,
after 0.057 s:

```text
thread 'start_probe::probe_processes::tests::a_process_group_is_made_and_its_kill_is_a_signal' panicked at src/native/start_probe/probe_processes_tests.rs:57:26:
Ok(Exited { status: 0 })
```

which is the issue's kept text (issue 6349).
The control passed in every other gate of that day,
including the gate the integration pass of the same branch ran afterwards.

That message is what the parent reads when the child has already exited with status 0 at the moment the parent reaps it,
so the group's kill found no child to end.
The child needs nothing to finish:
its read of standard input returns at end of file and it exits,
so which of the two runs first is left to the scheduler.
The project's rule is `AGENTS.md` `SUF`:
"A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
report the measured cause,
never host load."

## Your task

One thing:
the ending this control reads must be the kill's and nothing else.
Hold the child until the parent has killed its group,
and keep the control showing what it means to show:
a killed group's ending is a signal,
never an exit status.
Whether the product's own use of the same two calls can meet the child-exits-first order,
and what it does then,
is the second half,
and its answer may be that the product already reads it correctly;
say which,
from the code,
before you change anything in it.

## What the build has to meet

1. **The order forced by a plant.**
   The child made to exit before the kill,
   under a seam that needs no load:
   the plant is a change to the control,
   not to the product.
   The control red under it with this message,
   quoted,
   and green after the change.
2. **A child nothing but the kill can end.**
   The child's hold is a thing the parent owns:
   a pipe it writes one byte to after the kill attempts,
   a lock,
   or a marker file the parent removes last.
   `AGENTS.md` `GFP`:
   "A guard test proves nothing until shown to fail:
   commit it,
   remove the guard,
   rebuild,
   run,
   restore;
   restoring discards uncommitted work on that file."
3. **The rule the guide already states.**
   The guide's section "Show that a guard works" lists which child starts and which signal targets the tree's own source guard refuses,
   and the section "Own every child,
   end it on every path" says how a child a control starts is ended.
   Read both;
   a fork of the test's own process is one of the shapes the guard accepts,
   but the child you leave has to be ended on every path of the control,
   including a failing assertion.
4. **The product's own order.**
   Read the product's use of `kill_process_group` and `wait_blocking`.
   Where the product can meet a child that ended before the kill,
   say what it reads then,
   and add the control that holds it if one is missing;
   where it cannot,
   say why from the lines.
5. **What a person sees.**
   Nothing of this is a person's line.
   What changes is that the gate no longer fails a control on the scheduler's order;
   say in your report what the control printed before and after.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both before your first change.

**The tasks to run once,
after the last change**:
`mise run //package/git-policy/cli:native:clippy`,
and `mise run //package/git-policy/cli:native:clippy:test-only-switches` where a line you wrote is behind that switch,
and `mise run //package/git-policy/cli:native:test:host -- start_probe::probe_processes` and,
if you change the product's own path,
`mise run //package/git-policy/cli:native:test:host -- start_probe`.
The guide settles why no whole-library run stands in for those:
"so a round runs the modules it touched and the whole container gate stands in for a whole-library run."

## What the report must say

What was measured and what rests on a reading of the code;
the plant,
quoted red;
how the child is held and that it is ended on every path,
including a failing assertion;
what the product does when a child ended before its kill,
from the lines;
each task you ran and what it answered;
what you did not run,
and why.
Every claim about behaviour says what it rests on:
a real invocation,
the producer's source,
or a stand-in.
