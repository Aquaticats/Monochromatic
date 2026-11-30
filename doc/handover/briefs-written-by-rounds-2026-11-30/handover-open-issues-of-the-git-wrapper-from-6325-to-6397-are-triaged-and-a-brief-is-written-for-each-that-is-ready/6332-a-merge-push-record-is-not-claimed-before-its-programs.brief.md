<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-a-merges-push-record-is-not-claimed-before-its-programs-arrive
KIND: fix
ISSUES: 6332
TITLE: A push record a merge writes is not claimed by the commit service before the wake that carries the committing shell's programs reaches it.
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/SPEC.md :: A merge's, a cherry-pick's or a pull's own push is written as a record before the wake that carries its values, so a round that claims the record in that moment runs the push with the service's own list, and a push whose command chose a transport stops with those words rather than speaking another one.
QUOTE: package/git-policy/cli/SPEC.md :: That window is issue 6332, which carries the ranked shapes of a fix and waits for its own round
QUOTE: doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md :: the two command lines go to the commit service with each request and are held in memory, never written;
QUOTE: package/git-policy/cli/src/native/landing/push_record_of_a_moved_branch.rs :: The record is written into the queue before anything asks whether a service can be reached,
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail: commit it, remove the guard, rebuild, run, restore; restoring discards uncommitted work on that file.
REPORT: whether the window holds and what showed it; the shapes weighed and why the one you built ranks where it does; the control that shows the window closed, red and then green; what a person reads when a push now runs with the service's own list; what the reverted reorder broke and what protects it now; each task you ran and what it answered; what you did not verify, and why.
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
When a command it forwards moves a branch,
a merge for instance,
the push that would land that branch is not run by the command:
the wrapper writes a push record into the commit service's queue,
and then wakes the service with the programs that push must run with.
Those programs are `PATH`,
`GIT_EXEC_PATH`,
`GIT_SSH`,
`GIT_SSH_COMMAND` and `GIT_PROXY_COMMAND`,
and they travel in memory with the request because the project decided they are never written:
"the two command lines go to the commit service with each request and are held in memory,
never written;"
(owner's answer of 2026-11-12,
`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
"The LFS push fix and its record file").

The code is `push_record_of_a_moved_branch.rs`:
`enqueue(work_directory(git_dir).as_path(), &item)` at
`package/git-policy/cli/src/native/landing/push_record_of_a_moved_branch.rs:114`,
then `wake(...)` at `:163`.
Its module doc says the order and why:
"The record is written into the queue before anything asks whether a service can be reached,"

A service that is running,
and watching the queue,
can therefore claim the record in the moment between the enqueue and the wake's arrival.
The issue (6332) is that window:
"for the push after a merge or pull,
the pending push record is written before the wake that carries the committing shell's programs arrives,
so the commit service can claim the record first.
In that window the push runs with the service's own environment (what `main` does for every push today),
or,
when the command chose a transport,
stops visibly and names the one command that pushes."
The reviewer who found it "ran 100 fast-forward merges against a warm service and 100 against a cold one in the gate image:
all 200 reached the remote,
none stopped;
production cold start (socket activation) is unmeasured.
Ruled not blocking."
The reviewer also ranked fix shapes:
"The reviewer ranks the fix shapes:
(C) a service-side wait while the record is young,
then (A) the wrapper sending values first without waiting for confirmation,
then (D) accept and document,
then (B) held-then-promote."
and the reorder was tried:
"The reorder "record into held,
values,
promote,
wake" broke `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes` and was reverted."

`SPEC.md` records the window as the state of `main` and points at this issue:
"A merge's,
a cherry-pick's or a pull's own push is written as a record before the wake that carries its values,
so a round that claims the record in that moment runs the push with the service's own list,
and a push whose command chose a transport stops with those words rather than speaking another one."
and "That window is issue 6332,
which carries the ranked shapes of a fix and waits for its own round".
`doc/troubleshooting/git-policy-cli-commit-service-cannot-find-the-shells-programs.md`,
"Limits",
carries the same.

## Your task

One thing:
a merge's,
a cherry-pick's,
a revert's,
an applied patch's or a pull's push is not run by a service round that claimed its record before the programs arrived,
and the project's memory-only decision is kept.
Read the ranked shapes and weigh them yourself,
then build the best one that needs no decision the project has not made.
A shape that writes the values anywhere,
or that makes a push speak a transport the committing shell did not choose,
is outside the decision and is not yours to build.

## What the build has to meet

1. **The window,
   and the shape that closes it.**
   Where the record becomes claimable and where the values arrive,
   with the lines.
   For each shape you weigh:
   how it works,
   what it stores or holds for how long,
   what it gives up,
   and what it costs a push that lands normally.
   Rank them by what each delivers for a person whose merge's push must run with that shell's programs,
   with the reason for every adjacent pair,
   and never by the work each takes.
2. **The control that holds it,
   red first.**
   A control that makes the service claim the record before the values arrive and shows today's behaviour,
   with no load and no race left to the scheduler:
   the seam is the test's own,
   and the project has a shape for it in `doc/troubleshooting/git-policy-cli-commit-service-cannot-find-the-shells-programs.md`.
   Red on today's code,
   green after your change,
   and the green run's own output names the control (`AGENTS.md` `GFP`:
   "A guard test proves nothing until shown to fail:
   commit it,
   remove the guard,
   rebuild,
   run,
   restore;
   restoring discards uncommitted work on that file.").
3. **The shape that was reverted.**
   The reorder "record into held,
   values,
   promote,
   wake" broke
   `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`.
   Read that control and the code it holds before you choose,
   and if a shape of yours touches the held-commit path,
   say what that control shows now,
   with its own red and green where you change that path.
4. **What a person reads.**
   In the window today,
   a push whose command chose a transport stops and names the one command that pushes;
   after your change,
   say what a person sees when a push runs with the service's own list and when one cannot run.
   Quote both lines before and after,
   and keep the words `SPEC.md` already promises.
5. **The record.**
   `SPEC.md`'s two sentences quoted in the header say what `main` does and where the window is;
   after your change they must say what the code does,
   and the "Limits" section of `doc/troubleshooting/git-policy-cli-commit-service-cannot-find-the-shells-programs.md` must stop calling the window open.
   Correct both,
   and add there what the round measured:
   which runs,
   at which warm or cold start,
   and what each printed.

## Your task's own limits

A control of yours starts the service and the wrapper it needs,
as children of the control,
and ends them;
nothing of yours signals a process it did not start,
mounts anything,
or touches ZFS.
The values a push carries can hold a password:
a control's values are its own made-up strings,
and nothing of yours prints a real environment.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both before your first change.

**The tasks to run once,
after the last change**:
`mise run //package/git-policy/cli:native:clippy`,
and `mise run //package/git-policy/cli:native:clippy:test-only-switches` where a line you wrote is behind that switch,
and `mise run //package/git-policy/cli:native:test:host -- service_push_programs_held_in_memory` and
`mise run //package/git-policy/cli:native:test:binary:host -- push_trigger`,
and the control you add.
A round runs no whole container gate (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"A round runs no whole container gate").

## What the report must say

Whether the window holds and what showed it;
each shape weighed,
with how it works,
what it stores for how long,
what it gives up,
and its rank with each adjacent pair's reason;
the control,
quoted red and then green;
a person's lines before and after;
what the held-commit control shows after your change;
the two `SPEC.md` sentences and the troubleshooting record's "Limits" as they now read;
each task you ran and what it answered;
what you did not verify,
and why.
Every claim about behaviour says what it rests on:
a real invocation,
the producer's source,
or a stand-in.
