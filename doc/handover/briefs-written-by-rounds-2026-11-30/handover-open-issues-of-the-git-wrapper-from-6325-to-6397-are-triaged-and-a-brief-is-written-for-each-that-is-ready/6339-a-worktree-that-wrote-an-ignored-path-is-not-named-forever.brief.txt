<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-a-worktree-that-wrote-an-ignored-path-itself-is-not-named-on-every-command-forever
KIND: fix
ISSUES: 6339
TITLE: A worktree whose own program wrote an ignored path before its owed copy finished is not named as one that never finished on every command of every session.
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/SPEC.md :: Never overwrite or remove a differing destination entry.
QUOTE: package/git-policy/cli/src/native/worktree_copying/worktree_copy_unfilled_record.rs :: Nothing in that worktree was changed by this command, and the files it did not receive are still in {source}.
REPORT: whether the permanent notice still reproduces and what showed it; the state the worktree and its record are in, from the lines; the shapes weighed and why the one you built ranks where it does; the control that shows the entry tolerated, red and then green; the line a person reads now; what you did not verify, and why.
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
When a person adds a worktree,
the wrapper copies the main checkout's Git-ignored files into it:
`node_modules`,
`.cache`,
`target` and the like.
The copy is staged and installed entry by entry,
and before it writes anything it refuses a destination that already holds a different file at one of those paths:
`preflight_destination` at `package/git-policy/cli/src/native/worktree_copying/worktree_copy_install.rs:107`,
whose refusal is at `:131` and whose rule is `SPEC.md`:
"Never overwrite or remove a differing destination entry."

If the add is interrupted,
the copy it owed is made by a later command.
If a program writes an ignored path in the new worktree before that copy finishes,
the destination then holds a file the source's copy differs from,
the copy refuses,
and the refusal is recorded.
From then on every `git` command in that worktree,
from every session,
prints one line.
That line is built in `package/git-policy/cli/src/native/worktree_copying/worktree_copy_unfilled_record.rs:404`,
and it says of itself:
"Nothing in that worktree was changed by this command,
and the files it did not receive are still in {source}."
Its way out is `git worktree remove --force <worktree>`.

The issue (6339) was filed when two worktrees had `pnpm install` run inside them straight after an add,
and carried these two causes,
abridged here only where the issue's own text is longer:

```text
Rollback retained: ... filesystem identity changed ... Directory not empty (os error 39)
ignored-state copy would overwrite differing destination entry "node_modules/.bin/browserslist"
```

and its comment of 2026-11-27 widened the cause:
"So the cause is not `pnpm install` in particular:
any program that writes an ignored path in the new worktree before the owed copy finishes (here the build wrapper,
on the first `cargo` command) leaves a copy that can never complete and a notice on every command.
Not measured:
whether the copy could skip an entry the worktree already wrote itself,
which is the question a fix has to answer."
Its last comment,
of 2026-11-30,
measured that the notice still appears on this checkout with a toolchain cache file as the differing entry,
and that the merge `059db1f982` "does not settle this entry's case:
the file is on the same file system and it differs in content."

`main` holds that state today,
and holds it on purpose:
the merge `059db1f982` makes a copy that ended stay ended rather than be retried at every command,
because a retry costs every command in the worktree the copy's whole ceiling.
So a fix here has to settle what is owed without making a command pay again for a copy that just ended.

## Your task

One thing:
a worktree whose own program wrote an ignored path before its owed copy finished is not left named as one that never finished,
on every command,
for the life of the worktree.
Answer the issue's own question first,
from the code and not from a guess:
can the copy leave the entry the worktree itself holds,
and what does it owe the person when it does.
The two other things the issue lists as owed are not this brief's:
telling a person when a queued relink has finished,
which `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md` pins to the add's own relink,
and the launcher's install straight after an add,
which is issue 6418's.
Leave both,
and say in your report that they are outside your task.

## What the build has to meet

1. **The state,
   named.**
   Which state the worktree is in when this happens,
   read from `worktree_copy_owed_copy_records.rs`,
   `worktree_copy_unfilled_record.rs` and `worktree_copy_owed_copy_making_it.rs`:
   whether the owed copy runs again at all,
   and where the record's reason keeps the differing entry.
   A walk over this checkout's own worktrees and the wrapper's state,
   reading only,
   says how many stand in that state here now.
2. **The shapes weighed.**
   At least:
   an owed copy that leaves out a destination entry the worktree itself wrote,
   names it once,
   and fills the rest;
   a copy that compares the two files and takes the worktree's where it is newer;
   a copy that still refuses but tells the record's reader why in words the person can act on,
   and offers a way to make the copy without removing the worktree;
   and whatever the code makes possible.
   For each:
   how it works,
   what it stores or changes for good,
   what it gives up (a source file the person wanted is not copied,
   and what they lose if they wanted it),
   and what it costs a command that meets it.
   Rank them by what each delivers for a person standing in a worktree whose ignored state is partly there,
   with the reason for every adjacent pair,
   and never by the work it takes.
3. **The constraint the merge `059db1f982` set.**
   Nothing you build may make a command pay again for a copy that just ended at the ceiling,
   and a copy that ended for a reason the person has not removed stays ended.
   Say how the shape you build keeps both,
   and where a plant shows it.
4. **The control,
   red first.**
   A fixture repository,
   a worktree whose owed copy is interrupted,
   a program of the control's own that writes one ignored path in it,
   then the next command:
   today it prints the notice every time and the record stays;
   after your change it does what you decided.
   Red on today's code,
   green after (`AGENTS.md` `GFP`:
   "A guard test proves nothing until shown to fail:
   commit it,
   remove the guard,
   rebuild,
   run,
   restore;
   restoring discards uncommitted work on that file.").
   Every fixture is the control's own,
   with its own `HOME` and `XDG_RUNTIME_DIR`;
   nothing adds,
   removes or repairs a worktree of this repository.
5. **The line a person reads.**
   It must name the worktree,
   the entry,
   what the wrapper did about it,
   and every real way forward,
   in words true of the state.
   If `git worktree remove --force` stays among them,
   the line says plainly what it discards,
   because it discards the uncommitted and untracked work in that worktree.
   Quote the line before and after,
   whole.
6. **The records.**
   `SPEC.md`'s sentence "Never overwrite or remove a differing destination entry."
   and every `SPEC.md` or `README.md` sentence about a copy that ended must say what the code now does;
   a rule change here is a change to the project's own words,
   so state it as such and keep it as narrow as the shapes allow.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both before your first change.

**The tasks to run once,
after the last change**:
`mise run //package/git-policy/cli:native:clippy`,
and `mise run //package/git-policy/cli:native:clippy:test-only-switches` where a line you wrote is behind that switch,
and `mise run //package/git-policy/cli:native:test:host -- worktree_copying` and
`mise run //package/git-policy/cli:native:test:host -- worktree_copy`.
A round runs no whole container gate (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"A round runs no whole container gate").

## Rounds beside yours

Rounds of 2026-11-30 take the released `0.6.1-alpha.58` copy route apart:
one takes what stands after a copy ended before it finished,
one how a copy decides that an entry stands on another file system,
and one the quoting of paths in printed commands.
They touch `worktree_copying/` as you do.
Leave their files' other parts alone,
and when your merge of `origin/main` meets theirs,
keep both.

## What the report must say

Whether the notice still reproduces and what showed it;
the state the worktree and its record are in,
with the lines;
each shape weighed,
with how it works,
what it changes for good,
what it gives up,
and its rank with each adjacent pair's reason;
how the shape keeps the merge `059db1f982`'s constraint,
with the plant;
the control,
quoted red and then green;
the line a person reads,
whole,
before and after;
every `SPEC.md` and `README.md` sentence you changed;
how many worktrees of this checkout stand in that state,
with the command that counted them;
what you did not verify,
and why.
Every claim about behaviour says what it rests on:
a real invocation,
the producer's source,
or a stand-in.
