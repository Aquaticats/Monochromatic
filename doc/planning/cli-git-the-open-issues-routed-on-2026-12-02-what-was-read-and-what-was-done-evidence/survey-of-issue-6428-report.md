# Report: what `main` does for each finding of issue 6428

Unapproved and non-final;
the owner declares completion.
What was done:
a read-only survey of `main`,
and two files under this run's `keep/`.
What was checked:
every quotation against its file and line by a script,
and both Markdown files through the repository's linter and its renderer.
What is open:
every verdict is a reading,
and the four limits below name what would settle what a reading cannot.

## The count of findings by verdict

Nineteen findings.

- `ROUND`:
  nine,
  findings 1 to 4 and 8 and 10 and 15 and 18 and 19.
- `SENTENCE`:
  two,
  findings 14 and 16.
- `KEPT`:
  eight,
  findings 5 to 7 and 9 and 11 to 13 and 17.

## Each `ROUND`, one line

1.  A typed removal refuses a worktree a process works in.
   Lost:
   the working folder and open files of a running build,
   agent session or pager that stood in the worktree.
   Reached by one `git worktree remove <path>`,
   the person typing it need not be the process that loses the folder.
   Cheapest change:
   one call to `process_working_inside` in `worktree_remove_when_every_condition_holds.rs` before the hand-over,
   answering `RemoveOutcome::Refused`,
   plus the control that names the process.
2.  A typed removal logs each ignored file it deletes.
   Lost:
   the files inside an ignored directory,
   and afterwards nothing names which ones went.
   Reached by every merge that lands a branch,
   whose sweep removes a worktree holding such a directory.
   Cheapest change:
   one appending line per entry inside the single `take` that `SPEC.md:4377-4379` already names as where the log joins,
   plus the control that names each entry.
3.  The landed sweep drops every detached-HEAD registration.
   Lost:
   an edit to a tracked file of a nested worktree that exists nowhere else,
   and a commit only its `HEAD` names.
   Reached by `git worktree add --detach` inside a worktree,
   an edit,
   then a merge that lands the outer branch.
   Cheapest change:
   read the nested-worktree look from `registered_worktrees`,
   which keeps every registration,
   and take the branch only where a candidate needs it,
   plus the control of a detached nested worktree with a changed file.
4.  A nested worktree whose path is not UTF-8 is invisible to the guard and the record.
   Lost:
   the same edit as finding 3,
   in a narrower state.
   Reached only where a worktree path already holds a byte that is not UTF-8,
   which nothing forces and nothing prevents.
   Cheapest change:
   keep the record's bytes at `worktree_landed_registrations.rs:156` instead of its lossy text,
   the same one change as finding 3,
   plus the control under a name that is not text.
8.  The guard's own-parent-chain answer records a guard `main` does not have.
   Waits:
   nothing;
   what is wrong is a record a coordinating session read as evidence this issue was closed.
   Reached by anyone reading `SPEC.md:7759` against the code.
   Cheapest change:
   correct that sentence to say this release counts the command's own process and does not skip its parents,
   naming `worktree_process_inside.rs` and `this_command_working_in_the_folder_keeps_it`;
   making the code match the sentence is the owner's decision,
   because it re-opens a defect a review reproduced.
10. A subvolume is taken on the strength of its name.
    Lost:
    every file of a person's subvolume whose name is the program's leaving shape,
    and the destroy cannot be undone.
    Reached by one `git worktree remove` of a clean worktree holding such an entry,
    or a merge's sweep of one,
    and the name has to exist first.
    Cheapest change:
    compare the id the walk already reads against the sixteen digits of the name,
    refuse and name the directory when they differ,
    plus the control of a subvolume carrying another id's digits.
15. With one attempt left and eight commands at once,
    the delete was queued again two to five times.
   Lost:
   nothing;
   a queue item's attempts are spent two to five times over,
   and the service runs destroys the budget said it would not.
   Reached by several wrapper commands in one repository at once,
   which this machine runs all day.
   Cheapest change:
   make the count and the queue one step,
   a compare-and-swap on the leaving record or an exclusive create of the queue record that carries the attempt,
   plus the control of eight commands at once with one attempt left.
18. A control judges its fixture's path.
   Lost:
   nothing;
   a real run went red for a name.
   Reached by any run whose scratch folder is named for the removal that refuses,
   which is what this repository's own branch name does.
   Cheapest change:
   compare only the wrapper's words,
   with the fixture's own paths removed,
   as `98629b3061` does in fifteen lines,
   plus the same assertion under a planted path.
19. Four settle-command controls failed once beside another program with a relative `--journal`.
   Waits:
   `git ... settle` refuses and changes nothing for as long as that program lives,
   and running it again does not help.
   Reached by any program of this account alive with a relative `--journal` whose folder went.
   Cheapest change:
   drop the `absolute &&` at `earlier_service_process_start_arguments.rs:165`,
   plus the branch's own control.

## Each branch, one line

- `5db8e64c00`:
  holds findings 1 to 4,
  and three behaviours no finding names (the same-group narrowing of the hidden-process gap,
  a process running a program from the worktree keeping it,
  and the deletion record with its own `begun` line).
- `c878269337`:
  its integration pass of the same work,
  whose two failing mount controls the issue records;
  nothing the newer tip lacks but its own merge record.
- `6195681670`:
  holds findings 14 and 15 and the mark on a leaving subvolume;
  superseded by `5d4e355e36`.
- `5d4e355e36`:
  holds findings 15 to 17 and the four things the Sonnet review found on the first tip,
  mended.
- `b60102dea9`:
  holds finding 19 alone.
- `98629b3061`:
  holds finding 18 alone,
  and issue 6385 lists it as one of three test-only branches.

## My reading of the issue

The routing round's verdict does not stand.
Nine of nineteen findings are not on `main`,
four of them in the first section's own subject,
and the round's four decisive citations do not survive a reading of the code they name.
`main` does eight of the nineteen,
and two of those eight rest on controls older than the issue,
so the code is what decides them.
A closing would have to show a busy-guard on the typed route,
a per-entry deletion log,
a nested-worktree guard that keeps every registration and every byte of a path,
and a specification that does not describe a guard `main` lacks.
`main` shows none of the four.

## The verdicts a reading could not settle, and what would settle each

All nineteen were reached,
and four of them rest on something other than a reading of `main` alone.

- Finding 15 rests on the issue's own measurement of 300 rounds with eight commands at once;
  I built and ran nothing.
  What would settle it:
  the same measurement on a built wrapper of this `main`.
- Findings 14 and 16 stand at `SENTENCE` because no record under `doc/` or in the issues shows a run meeting them.
  What would settle them:
  a `btrfs subvolume list` over this machine's checkouts,
  which needs a privilege this run does not use,
  showing whether a leaving whose record is gone stands now.
- Finding 2's loss rests on the owner's answer and on the code,
  not on a record of a person losing a file inside an ignored directory.
  What would settle it:
  a search of this machine's checkouts for a removal since 2026-11-12 whose ignored directory held a person's file.
- Finding 8 offers two remedies that are not the same kind of thing,
  and which one is owed is the owner's decision,
  not a reader's.

## Seen on the way

- `monochromatic-lint` finds no config for a file outside the repository,
  prints that,
  and exits 0,
  which a round could mistake for a clean run.
- The Git wrapper prints two lines about another worktree's owed copy of ignored state before the output of every command in this worktree,
  which is normal here and not a finding.
- Issue 6385 is open and lists `98629b3061`,
  the branch that mends finding 18,
  among three test-only branches it holds.
- A sibling survey of issue 6373 stands in `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/`,
  and this table follows its shape.

## What I chose that the brief did not decide

- I committed nothing and pushed nothing.
  The brief says both "commit each step and push" and "you change no file of the repository and commit nothing";
  the second is the specific instruction for this task,
  and the two files it asks for are outside the worktree.
- I moved the worktree to `origin/main` again with `git merge --ff-only`,
  which creates no commit,
  as the brief's "merge `origin/main` again" asks and its "commit nothing" allows.
- I ran the linter with `--config` naming the worktree's own configuration,
  because these files are outside the repository and the tool refuses a file with no configuration near it.
- I learned the linter's break-point set from three fixture files under this run's scratch,
  because the rule is not written where the files are,
  and my two files are formatted to it.
- Besides the two files the brief names,
  `keep/` holds the citation-check script and its log,
  the two rendered pages,
  and `commands-and-dates.log`,
  the commands whose output the table cites,
  because a reader needs them to check the reading.

## What I did not read, and why

- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`:
  its table of contents and its first section only,
  as the brief says.
- The six tips' whole diffs:
  I read their stats,
  the module docs of the files they add,
  and every test name and assertion the table cites,
  not all 6,000 added lines,
  because the question per finding is what `main` does.
- The bodies of issues 6427 and 6385 beyond the parts the issue and this table need.
- The ZFS-route records,
  since no finding here is about that route.

## The two outputs

- The table:
  `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/survey-of-issue-6428-table.md`
- This report:
  `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/survey-of-issue-6428-report.md`

Both are unapproved and non-final,
and both stood in a scratch folder, which expires a day after a file's last change;
what must outlast them belongs in the branch's own records,
and nothing here was written there because this round changes no file of the repository.

## Nothing of mine is left

No process,
unit,
scope,
container or guest of mine is left.
This round started no build,
no test,
no `systemd-run`,
no container and no guest:
every command was a foreground `git`,
`gh`,
`rg`,
`sed`,
`python3`,
`pandoc` or `monochromatic-lint` that ended.
The only process whose working folder is this worktree is `pi` itself,
which is this run.
