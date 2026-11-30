<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-the-doctor-control-lists-nothing-gits-automatic-maintenance-holds
KIND: test
ISSUES: 6351
TITLE: The control that proves the doctor wrote nothing no longer fails on the lock Git's own automatic maintenance takes.
CPU: 400
MEMORY: 24G
QUOTE: doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md :: The file is not one any test wrote: Git's own automatic maintenance creates it and removes it again.
QUOTE: doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md :: the fixture is then not the repository a person's Git makes, which matters here because controls read the fixture's configuration and because a fixture's commits are made by a commit service whose environment the test does not set, so an environment-only setting does not reach the writer.
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail: commit it, remove the guard, rebuild, run, restore; restoring discards uncommitted work on that file.
REPORT: the shape you chose and why the other was not taken; the plant, quoted red; what the control lists now and what it would still catch; whether the fixture you changed belongs to other controls, and what they answered; each task you ran and what it answered; what you did not verify, and why.
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
One of its commands,
`git monochromatic-git-policy-cli doctor`,
is the command documented as changing nothing:
it reports on a repository and writes to none of it.

The control that holds that promise is `the_doctor_changes_nothing_and_still_reports_an_earlier_releases_folder`,
at `package/git-policy/cli/src/native/health/doctor_tests.rs:644`.
It lists every name and every byte below the repository's `.git` before the doctor runs and again after,
and asserts the two listings are equal,
with the message `doctor wrote nothing` at `:677`.
The listing is `written_tree`,
at `:601`,
which walks every directory and records each entry with its byte count.

It failed once,
on 2026-11-22,
in one whole container gate,
in an integration pass of a branch that touches neither `health/` nor `test_support.rs`,
and passed alone five times on that merge and once on `main`.
The issue records what the differing line was (issue 6351):
`objects/maintenance.lock 0 bytes`,
present in the listing taken before the doctor ran and absent from the one taken after.
The fixture's `repository()` (`package/git-policy/cli/src/native/testing/test_support.rs:309`) makes a real `git commit`,
which ends by running automatic maintenance (`builtin/commit.c`,
`run_auto_maintenance`),
and that run holds `<object database>/maintenance.lock` for as long as it runs,
then removes it.
The package's own record,
`doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md`,
measured the same file and says of it:
"The file is not one any test wrote:
Git's own automatic maintenance creates it and removes it again."

So the doctor wrote nothing in either listing,
and the control failed on Git's child.
The issue's reviewer forced the same failure with a plant the lock written before the first listing and removed before the doctor runs,
and that plant was not committed.

## Your task

One thing:
this control no longer fails on a file Git's own maintenance holds and removes.
Find first which of the two shapes is right,
then build it with the plant that shows it.
The two the issue names are the fixture turning automatic maintenance off,
and the listing leaving `objects/maintenance.lock` out;
the record's "Verified workarounds" gives the tradeoffs of the first,
and includes this sentence about it:
"the fixture is then not the repository a person's Git makes,
which matters here because controls read the fixture's configuration and because a fixture's commits are made by a commit service whose environment the test does not set,
so an environment-only setting does not reach the writer."
Design each shape until its disqualifying problem shows,
and say why the one you did not take was not taken.

## What the build has to meet

1. **The plant,
   red first.**
   The lock written before the first listing and removed before the doctor runs,
   forcing exactly the gate's message with the lock as the only differing entry:
   that plant is the control's own and is committed with it.
   Red under the plant,
   green after your change,
   with both runs quoted (`AGENTS.md` `GFP`:
   "A guard test proves nothing until shown to fail:
   commit it,
   remove the guard,
   rebuild,
   run,
   restore;
   restoring discards uncommitted work on that file.").
2. **What the control still catches.**
   Whatever you leave out of the listing,
   or whatever you turn off in the fixture,
   the control must still fail on a doctor that writes one byte into `.git`,
   on a doctor that renames the earlier release's folder,
   and on a doctor that folds the two log files into one.
   Say for each of the three which control catches it after your change,
   and add one if none does.
3. **Where the change lands.**
   `test_support::repository` is every fixture of the package:
   216 `*_tests.rs` files import it from `crate::test_support` today,
   a count you re-measure with `rg`,
   and a change there reaches controls that are about Git's maintenance,
   one of which the record's "What does not work" and third workaround name.
   Prefer the narrowest place this control's fixture can be quietened,
   and say in your report how many controls use `repository()` and what each answered after your change.
4. **The other listing control.**
   `written_tree` is called twice in this file,
   both in this one control.
   Say whether any other control of the package proves a command wrote nothing by listing a tree this way,
   and either hold it with the same change or say from the lines why it cannot meet the lock.
5. **What a person sees.**
   The doctor's own output and exit status do not change;
   quote the control's message before and after,
   and say what a person reading a real `doctor wrote nothing` failure now learns.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both before your first change.

**The tasks to run once,
after the last change**:
`mise run //package/git-policy/cli:native:clippy`,
and `mise run //package/git-policy/cli:native:clippy:test-only-switches` where a line you wrote is behind that switch,
and `mise run //package/git-policy/cli:native:test:host -- health::doctor`,
and,
for each control that uses the fixture helper you changed,
`mise run //package/git-policy/cli:native:test:host -- <its module>`.
A round runs no whole container gate (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"A round runs no whole container gate").

## What the report must say

Which shape you built and what disqualified the other;
the plant,
quoted red,
and the green run;
the three things the control still catches and what catches each;
every control that uses `repository()` and what it answered;
the two other listing controls;
each task you ran and what it answered;
what you did not run,
and why.
Every claim about behaviour says what it rests on:
a real invocation,
the producer's source,
or a stand-in.
