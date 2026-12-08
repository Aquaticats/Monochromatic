# One row each for the three files the two readers of the placement data placed differently

Status:
unapproved and non-final.
Only the owner declares completion.
Every row here is the coordinating session's to answer for,
and each is open to the owner's veto:
a veto of one row is that file's decided row put back and the planning row taken away.

This page records the decision a round took at 2026-12-08T04:57:20-05:00
on the branch `fix/git-policy-cli-three-files-the-two-readers-of-the-placement-data-place-differently-get-one-row-each`,
from `main` at `f01451a054`.
The decision itself is in the data:
`doc/planning/cli-git-source-layout-groups.json`,
and the three rows the round removed from `layout-placement/decided/`;
this page holds the reasons,
which a planning row has no member for.

## The two orders, and the three files they placed differently

The placement data says,
for every source file of the crate,
which target folder a tool later moves it to,
and `layout-placement/README.md` gives the order that answer is found in:
a planning row,
then the split rule (a child module joins the folder of the module it was split from),
then the one target of the file's source folder,
and last a decided row under `layout-placement/decided/`.
The split's two commands and the tool that moves folders read that order,
and `bin/the-crate-split-rounds-left-placements.ts` is the one reading of it.

The crate's source guard `src/native/source_guard/no_lifted_library_file_names_a_program_text_helper_tests.rs`
reads a decided row before any of those four,
and its own `ThePlan::place` says so in a sentence:
"The row a round decided for this exact file comes first in that order's reading of the file's own name."

So a file with a decided row that an earlier source of the README's order also answers is placed in two folders,
and the decided row is a decision nothing carries out.
Three files stood that way on `main`,
each because the split rule answered before the decided row:

- `native/service/service_commit_starts_the_server.rs`:
  `cli/the_commit_command` by the split rule,
  joining `service_commit`;
- `native/testing/pid_namespace_controls_that_ran_elsewhere.rs`:
  `cli/who_owns_a_transaction_folder` by the split rule,
  joining `pid_namespace`;
- `native/testing/real_git_lfs_the_run_requires.rs`:
  `cli/finding_the_real_git_program` by the split rule,
  joining `real_git`.

The disagreement is a fact of one reading of the README's order,
not of both.
A placing told no tree,
which is the reading `split:loops` makes
(`bin/the-crate-split-loops-reading.ts` hands `placementsIn` no tree),
lets the split rule join a module of any folder,
and that is the reading that answered those three files by the split rule.
A placing told the tree's facts,
which is what round 5 and the tool that moves folders get,
lets the split rule join only a module of the file's own source folder
(`layout-placement/README.md`,
"Where a file's placement comes from"),
and no module of `native/service` or `native/testing` is one of the three names,
so the same three files were placed by their decided rows there.
A planning row is read first by both readings and by the guard,
so one planning row each ends the disagreement under every reading,
and this round wrote no reading and changed no Rust.

## The folder each file's one row names, and the three tests

Each file was decided by the two tests the placement rounds use,
and by the pair test this round had to leave green.

Test one:
the file's own `//!` doc names the subject of the folder,
read from that folder's one sentence of `what_it_holds` in `layout-placement/the-group-of-each-target-folder.json`.

Test two:
a row may not bring the program into a library.
A file goes to a library the plan lifts only if it names nothing of the program,
measured with round 5's own reading of that file's paths,
`countedPathsOfACrateFile`,
the reading `roundFive` makes of every library file,
on a copy of the data with the row applied.

Test three:
no row may open a pair of target folders that use each other,
measured with `mise run //package/git-policy/cli:split:loops`.

### `native/service/service_commit_starts_the_server.rs`

The row names `cli/the_commit_command`,
the folder the README's order already answered with.

The folder's sentence:
"The `git commit` command:
prepares the commit aside,
asks the service to land it,
and reports."

The file's top doc:
"The first thing a commit does about the service when it needs one:
makes sure the worktree's service exists,
starting it when nothing answers,
and says why when it does not come up."

The doc names a step of the `git commit` command,
which is the folder's subject,
and it names nothing of `cli/landing_commits`,
whose sentence is "Lands a batch of prepared commits on a branch and updates the index without starting Git."
The folder the row names holds the commit command's own modules:
`service_commit`,
`service_commit_args`,
`service_commit_saved_message`,
`service_commit_tree_ownership`
and `service_prepare`,
among others.
Its own reason names `service_commit` among its files.

Both folders stand in the program crate,
so test two has nothing to decide here:
the file writes no path into any library the plan lifts.

Its `why` is the decided row's sentence rewritten,
because the sentence the decided row held named the folder the row no longer names.
The decided row said:
"The first thing a commit does about its service when it needs one,
at the first submission and nowhere else,
is a step of the commit that folder lands."
This page keeps:
"The first thing a commit does about its service when it needs one,
at the first submission and nowhere else,
is a step of the `git commit` command that folder holds."

Test three holds:
the folder pair `cli/landing_commits` and `cli/the_commit_command` uses both ways on `main`,
and at this round's tip as well,
so the row opens no pair.
The `split:loops` reading placed this file in `cli/the_commit_command` before this round as well,
by the split rule,
so the pair counts of its reading did not move (measured below).

### `native/testing/pid_namespace_controls_that_ran_elsewhere.rs`

The row names `disposable-test-folders/folders_child_processes_and_sinks_a_test_throws_away`,
the folder the decided row named:
the file stays in the library the plan lifts,
and this is the one of the three whose row brings a file into a library.

The folder's sentence:
"The folders,
helper processes and output streams a test throws away when it ends,
and the guards that keep one of them from outliving the test that made it."

The file's top doc:
"The four controls of this crate that mount a procfs of a PID namespace of their own,
and the one statement that lets a run which cannot make that mount say where the four ran instead."

The doc names controls that mount a procfs of a PID namespace of their own,
which is the subject the folder already holds,
in `native/testing/mounting_the_proc_of_this_pid_namespace.rs`,
whose doc opens with a sentence of the same subject:
"The one way a control of this crate mounts the procfs of the PID namespace it made for itself,
as the restricted view `subset=pid` shows it."
and whose decided row names the same folder.
The folder the split rule's answer names,
`cli/who_owns_a_transaction_folder`,
is "The record of which process owns a commit-transaction folder,
and the rule for owners in other containers.",
and this file names neither a transaction folder nor an owner:
its one `crate::` path names its own module,
and the rest of it is the names of four controls and the words of one statement.

Test two is the one that had to be measured,
because the decided row sends the file into a library the plan lifts.
Round 5's own reading of the file's paths finds one path,
`crate::testing::pid_namespace_controls_that_ran_elsewhere`,
written in the file's own top doc,
and it makes the file's own crate's use,
not the program's.
On a copy of the data with the row applied,
round 5 reads the same figures as on `main`:
280 library files,
1920 paths,
343 of them naming the program,
5 naming a library the order puts below their own,
55 it cannot place,
216 naming a library above their own,
and 1301 naming the file's own crate.
So the row names nothing of the program and the library may hold the file.

`split:left` prints that same round 5 line at the tip as on `main`,
character for character (the whole thirteen lines are equal).

Test three holds:
no pair is new,
and every pair of the tip is a pair of `main`,
by unordered identity and by direction.

The file's `why` is the decided row's own sentence,
kept word for word:
"Records where a control that cannot mount a procfs ran instead:
it names no Git command,
no program module and no wrapper type,
so the test-folders library holds it."

### `native/testing/real_git_lfs_the_run_requires.rs`

The row names `cli/the_real_git_and_the_stand_ins_a_control_starts`,
the folder the decided row named.

The folder's sentence:
"The real Git a control starts,
the stand-in that writes one line per start and then runs the real Git,
and the fixture repositories,
servers and programs a control needs."

The file's top doc:
"The real `git-lfs` a control proves the upload against,
and what a control does in a run that has none."

The doc names the real program a control runs and what that control does when the program is absent,
which is the folder's subject.
The folder the split rule's answer names,
`cli/finding_the_real_git_program`,
is "Finds the real `git` on the computer and checks its version.",
and its files are the wrapper's own resolution of Git,
`real_git`,
`real_git_candidate`,
`real_git_record` and `real_git_resolution`;
this file resolves nothing for the wrapper and checks no version,
and its own siblings in the folder it keeps,
`recording_git.rs` and `test_support.rs`,
are the stand-in and the fixture hub a control starts.

Both folders stand in the program crate,
so test two has nothing to decide here,
and the file writes no `crate::`,
`super::` or `self::` path at all.

Test three holds:
no pair is new.

The file's `why` is the decided row's own sentence,
kept word for word:
"Answers whether this run has the real `git-lfs`,
and what a control does when it has none,
so it stays with the program."

## The rows as written, and the decided rows deleted

`doc/planning/cli-git-source-layout-groups.json`,
under `after_the_reformat.placements`,
three rows added in the map's own name order:

- `pid_namespace_controls_that_ran_elsewhere`:
  `disposable-test-folders`,
  `folders_child_processes_and_sinks_a_test_throws_away`,
  `pid_namespace_controls_that_ran_elsewhere`;
- `real_git_lfs_the_run_requires`:
  `cli`,
  `the_real_git_and_the_stand_ins_a_control_starts`,
  `real_git_lfs_the_run_requires`;
- `service_commit_starts_the_server`:
  `cli`,
  `the_commit_command`,
  `service_commit_starts_the_server`.

`layout-placement/decided/`,
three rows removed and nothing else:

- `native__service.json`:
  `native/service/service_commit_starts_the_server.rs`;
- `native__testing.json`:
  `native/testing/pid_namespace_controls_that_ran_elsewhere.rs` and `native/testing/real_git_lfs_the_run_requires.rs`.

So the decided rows number 354 where `main` held 357,
the planning rows 1605 where `main` held 1602,
and every one of the 354 decided rows is now the source the README's order answers with.
No place in the data is named by two rows,
on `main` or at the tip.

The sidecar `native/service/service_commit_starts_the_server_tests.rs` follows its subject,
so it moves with it from `cli/landing_commits` to `cli/the_commit_command`.
No other file's placing changed:
4196 of the 4572 source files are placed on `main` and 4196 at the tip,
and the four files above are the only ones whose answer differs.

## What was measured, and what it rests on

Every figure below is from a command this round ran on this branch,
once on `main`'s data and once at the tip,
each in its own capped scope.
Each rests on a real invocation.

- The list of decided rows the README's order never reaches:
  the kept script of the coordinating session,
  `every-decided-row-and-where-the-two-orders-place-its-file.ts`,
  run unchanged over all 357 rows of `main`:
  three rows,
  the three files above.
  A script of this round asked the same question of every source file at the tip:
  none.
- The placing of every file:
  `placementsIn` of `bin/the-crate-split-rounds-left-placements.ts`,
  with the tree's facts and without them,
  at the base's data rebuilt in memory and at the tip's:
  the four files above,
  and no other.
- The pairs:
  `mise run //package/git-policy/cli:split:loops -- --json <file>` on `main`'s data and at the tip:
  105 pairs on both,
  77 ended by code and 28 by a row on both,
  none new by unordered identity,
  none new by direction,
  and none whose kind changed.
  The twelve file loops,
  the one folder loop,
  the one group loop and the 77 unplaced files are the same sets on both.
- Round 5:
  `mise run //package/git-policy/cli:split:left` on `main`'s data and at the tip:
  all thirteen lines character for character equal,
  3 rounds read done and 10 not done on both.
- The control:
  `mise run //package/git-policy/cli:test:unit -- package/git-policy/cli/bin/the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts`
  named the three files with both answers on `main`'s data,
  and passes at the tip.
- The whole `test:unit`,
  `lint:types`,
  `lint:oxlint` and the repository's linter:
  the round's report names each run,
  its log and its status.

## What a reader should know, and what this round did not verify

- The guard's decided-row lookup is keyed by a path under `src/native`
  (`ThePlan::read` reads the decided rows verbatim,
  and `place` looks one up by the path `release_sources_in` answers),
  while every decided row in the data is keyed by a path under `src`,
  such as `native/lock/index_lock_evidence.rs`.
  Read literally,
  the guard therefore finds no decided row at all today,
  and answers a file that no earlier source places with nothing.
  This round changed no Rust and left that reading as it stands;
  the control beside the command names the two orders as the guard's own comment states them.
- Whether the guard's decided-row lookup matches any row is a matter of its source alone here:
  no Rust was built and no control of the crate ran.
- The test-folders library's lift runs in another round tonight and moves the files the command's placing gives
  `disposable-test-folders`,
  `native/testing/pid_namespace_controls_that_ran_elsewhere.rs` among them.
  This round keeps the file in that library,
  but its row is now a planning row:
  a lift that lists its files from `layout-placement/decided/native__testing.json` alone no longer sees it,
  and that round takes the file's place from the placing or from `after_the_reformat.placements`.
