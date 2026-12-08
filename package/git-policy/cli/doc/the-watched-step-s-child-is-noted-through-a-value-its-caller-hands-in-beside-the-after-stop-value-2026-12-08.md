THE ROUND THIS BRANCH WAITED ON HAS MERGED:
`main` took that tip as `a04a59f34c` at 2026-12-08T17:05:58-05:00,
read by a merge owner who changed nothing in it.
This branch holds it,
and this resume's merge of `main` stands on `6c7d621cce`,
whose tree the runs below were made on with one code move after them:
**the six runs stand on `804ff728f5`**,
and each log's first line is that commit.

The six summary lines,
from the logs named under "The resume":

```text
check, every target:      EXIT=0
clippy, every target:     EXIT=0 (warnings denied)
the format check:         EXIT=0
the whole library:        12575 tests run: 12575 passed (1 slow), 61 skipped; EXIT=0
the whole source_guard:   315 tests run: 315 passed, 12321 skipped; EXIT=0
the whole executable:     1567 tests run: 1567 passed (5 slow), 4 skipped; EXIT=0
```

# The watched step's child is noted through a value its caller hands in, beside the after-stop value

Written by the round
`refactor/git-policy-cli-the-watchers-take-a-value-that-notes-the-child-they-start-beside-the-after-stop-value`
on 2026-12-08.
**Unapproved and non-final:
the owner declares completion.**
Every number here was measured by a command this report names,
and the commit each run was made on stands in its log's first line.

## What stood at the base, and what the search printed

This round's base is `d11fa352cf`,
`main` at `15f9e6cc92` merged with the base round that logs through `tracing`.
The two calls stood there at:

- `package/git-policy/cli/src/push/child_watch_one_shot_run.rs:247`,
  inside `output_watched_within_for_a_stop`,
  on the line after `let child: Child = spawned?;` and before its id is read into any cell.
- `package/git-policy/cli/src/push/child_watch_output_watched_on_the_runtime.rs:253`,
  the same call in `output_watched_within_for_a_stop_awaiting`.

The brief names `:225` and `:252` and says the paths carry a `native/` segment.
The tree moved under it twice and each move is the tree's to win:
`9741d0e94d` took the level `native/` out of the crate's sources,
so both paths lost that segment,
and the base round's `tracing` line and import block moved the first file's call down 22 lines.
Both of the brief's numbers were measured on `846740539b`,
before either.

The brief's search,
run from the repository's top level on this base,
printed exactly two lines:

```text
package/git-policy/cli/src/push/child_watch_one_shot_run.rs:247:    crate::lock::lock_holder_records::note_child_started(child.id());
package/git-policy/cli/src/push/child_watch_output_watched_on_the_runtime.rs:253:    crate::lock::lock_holder_records::note_child_started(child.id());
```

Nothing a third file of a lifted library names.
The release files of this crate that name `crate::lock::lock_holder_records` outside the two watchers
are `landing/service_hold_retry.rs`,
`invocation/forwarding.rs`,
`invocation/typed_network_command_relay/the_relay_for_a_typed_network_command.rs`,
`service/service_server_pid_note_of_an_instance.rs`,
`subvolume/subvolume_run.rs`,
`subvolume/subvolume_tree_proof.rs` and the record and its reader in `lock/`,
and the placement data puts every one of them in `cli`:
`landing/service_hold_retry`,
`invocation/forwarding` and `subvolume/subvolume_run` take a row of
`doc/planning/cli-git-source-layout-groups.json` (`after_the_reformat.placements`),
`subvolume/subvolume_tree_proof` and `lock/lock_holder_records` take a decided row
(`layout-placement/decided/native__subvolume.json`,
`native__lock.json`),
and the two files with no row fall to the only target of their source folder,
which is a `cli/...` target for `native/invocation/typed_network_command_relay` and for
`native/service` (`after_the_reformat.folder_placement`).
The list the 2026-12-07 read kept,
`doc/the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-every-path-the-split-command-counts-for-round-5.json`,
holds two entries whose `module` is `lock_holder_records` and whose `test` is false,
one for each watcher,
and no other entry of that file names the module.

At the tip the brief's search prints nothing:
`rg --line-number 'note_child_started'` over the two watcher files finds no line,
because both now say `note_the_child_started`,
the trait's own method.

The plan's check,
`mise run //package/git-policy/cli:split:left`,
prints this for round 5 at the base (`split-left-at-base-d11fa352cf.txt`)
and at the tip (`split-left-on-the-final-tip-5736953165.txt`):

```text
base: 148 name the program (crate::145, super::2, self::1, a crate name::0)
tip:  142 name the program (crate::139, super::2, self::1, a crate name::0)
```

The count fell by six and this round's two are part of that:
the four merges this round made carried other rounds' moves of items between files,
so the drop is not this round's alone,
and the per-file search above is what says the two uses are gone.

## Step 1: what this round read, and what each merge brought

Read whole before the first edit:
`.agents/skills/dum-dum-non-ts/SKILL.md`,
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md` (its table of contents and
the sections "Tests hold as threads of one process",
"Own every child,
end it on every path",
"Show that a guard works",
"A published name takes a line in the list beside the surface control",
"A guard over part of the tree states its scope,
its excuses and its anchor",
"One round's check,
clippy and tests run on a rented machine" and "The size budget,
and cutting as you go"),
and the plan's passages at their headings:
"The crate split" (`:1242` to `:1245`),
"Round 5's rest:
the uses no change of the plan names,
decided" (`:7271` to `:7273`) and "Round 5's rest:
five questions of the round that wrote its briefs,
decided,
and the rows measured" (`:7496` to `:7501`).
The tree was read again at the base,
and every use of the files this round touched names the module
that defines the name it uses.

Five merges,
and what each brought into files this round touches:

1. `git merge origin/main` fast-forwarded `50f3eba596` to `15f9e6cc92`:
   five files of the binary test target and its fixture support,
   and two deleted wait ledgers.
   No file this round changed.
2. `git merge origin/refactor/git-policy-cli-a-lifted-library-logs-through-tracing-...` merged the
   base round at `4fc24190db` (tree `d11fa352cf`):
   33 files,
   among them the `tracing` line of both watchers
   (`child_watch_one_shot_run.rs` lost an `eprintln` for a `tracing::debug!` in the abandon arm,
   `child_watch_clock_marks_and_stopping.rs` took six changed lines),
   `foundation/diagnostic_log.rs` with the output layer,
   and `src/main.rs`.
3. `git merge origin/main` to `7cb5f75659`,
   the round that bounds 47 test waits:
   73 files,
   three ledger files deleted.
   It rewrote `push/child_watch_tests.rs` (238 lines) and `push/child_watch_drop_time_measurement_tests.rs` (41),
   and both merges kept this round's added `None,` arguments in place (no conflict).
4. `git merge origin/refactor/git-policy-cli-a-lifted-library-logs-through-tracing-...` again,
   at `d7f53d843f`:
   eight files,
   `foundation/diagnostic_log.rs`,
   `src/main.rs`,
   `service/service_timing_log_entry.rs`,
   `repair/package_repair_toolchain_copy_removal_tests.rs`,
   two source-guard test files,
   a new `service/service_the_route_of_a_library_line_tests.rs`,
   and one line of the published list.
5. `git merge origin/main` to `644f3ac218`,
   the round that moves sixteen items:
   57 files,
   three files gone (`commit/commit_accounting.rs`,
   `commit/commit_reach_trace.rs`,
   `landing/held_push_holder_and_verdict.rs`) and 64 lines of the published list re-pathed.
   None of this round's files but the published list met it,
   and that list kept both sides' lines.
6. `git merge origin/main` to `5098a88e07`,
   after the runs of "Step 6":
   eighteen files,
   six of them of this crate (`bin/the-crate-split-rounds-left-*` and one page,
   from the round that teaches the split's command to read a library root) and one Rust file of the crate,
   `src/lfs/lfs_upload_child_run.rs`,
   which the LFS round's merge `c9ea5f6d92` left changed;
   none of them is a file this round changed.
   Then `git merge origin/refactor/git-policy-cli-a-lifted-library-logs-through-tracing-...` again,
   at `28d02c7da6`,
   and that one brought two files,
   `repair/package_repair_toolchain_copy_removal_tests.rs` (one line,
   the clippy shadow the round's `1939aa8ce6` mended) and the published list (two lines,
   `EntryOfTheServiceLog` and `say_it_as_the_service_log_says_it`,
   which the round's `28d02c7da6` added).
   That merge is the one that closes the two reds "Step 6" reports;
   no run was made after it,
   and "Step 6" and "What this round did not verify" say so.

## Step 2: the two controls, and the logs of their reds

**`no_library_file_names_the_lock_records_of_a_child`** stands in
`src/push/child_watch_one_shot_through_pipes_tests.rs`,
beside the watched run it judges.
It reads `child_watch_one_shot_run.rs` and `child_watch_output_watched_on_the_runtime.rs` with
`include_str!` and fails on a code line of either that names `lock_holder_records`.
Its own doc states its scope (the two files,
read by name),
what it cannot see
(a third release file of the library that names the module,
because it reads two files rather than the placement data),
why a comment line is no finding,
and its anchor (each file's text must hold `child.id()`,
the number every note is given,
so a moved or emptied file stops the control instead of passing it).

Its red log is `control-red-no_library_file_names_the_lock_records_of_a_child.txt`,
made by putting the program's note back into `child_watch_one_shot_run.rs` for one run and taking it
out again after it.
The plant it refused:

```text
thread 'push::child_watch::one_shot_through_pipes_tests::no_library_file_names_the_lock_records_of_a_child' panicked at src/push/child_watch_one_shot_through_pipes_tests.rs:262:13:
child_watch_one_shot_run.rs:306 names the program's record of a started child, so this library cannot stand alone
     Summary [   0.366s] 7 tests run: 6 passed, 1 failed, 12621 skipped
```

**`the_note_of_a_started_step_is_written_before_its_child_is_published`** stands in the same file.
It hands the run a value that keeps,
at the moment the note asks it,
what the caller's cell held and the number the note was given;
the step is `echo $$`,
so the number the note was given is proved against the number of the process the run started,
and not against another one.
It fails if the note is written after the cell publishes the child,
and it fails if the note is never asked.

Its red log is `control-red-the_note_of_a_started_step_is_written_before_its_child_is_published.txt`,
made with the note's own line taken out of `child_watch_one_shot_run.rs` for one run.
The plant it refused:

```text
thread 'push::child_watch::one_shot_through_pipes_tests::the_note_of_a_started_step_is_written_before_its_child_is_published' panicked at src/push/child_watch_one_shot_through_pipes_tests.rs:383:5:
assertion `left == right` failed: the note was written while the cell still held no child: a note written after the publication names a process a client may already have ended
  left: -1
 right: 0
     Summary [   0.367s] 7 tests run: 6 passed, 1 failed, 12621 skipped
```

Both are red by name,
from a failed assertion and never from a build that did not compile,
and both are green in the whole library run quoted in "Step 6",
where each stands with a `PASS` of its own;
the module those two controls belong to has 7 `PASS` lines in that log
(`push::child_watch::one_shot_through_pipes_tests`).

A third log is kept and it holds no control's red:
`build-failed-on-a-mid-edit-snapshot-at-34247199e2.txt`.
The rented machine's tree is pushed a minute after a call starts,
so a call started before this round's edits and pushed after them built a half-edited tree and
failed on 33 call sites with the new signatures and the old argument lists.
It is kept because it happened,
and it says that a call's tree is not the commit its log names.

## Step 3: the trait, its doc, and the parameter

`NoteTheChildStarted`,
published at `push::child_watch_clock_marks_and_stopping trait NoteTheChildStarted`,
stands beside `AfterTheStop` in `src/push/child_watch_clock_marks_and_stopping.rs`:

```text
pub trait NoteTheChildStarted: Send + Sync {
    /// Write down that this process started `pid`,
    /// before its number can reach a client that ends it.
    fn note_the_child_started(
        &self,
        pid: u32,
    );
}
```

Its doc says what it is for and why the order the comment above the call defends is kept:
a lock a killed Git left behind is explained by the program's record of the children this process started,
and the run writes the note between the child's start and the publication of its number,
because a client that ends the child signals the number it finds in the cell and a note written after
that signal names a process that has already exited,
for which the platform reports no birth identity (issue 6535).

The parameter is `Option<std::sync::Arc<dyn NoteTheChildStarted>>`,
spelled with its full path in each signature as `after_the_stop` is.
It stands right after `after_the_stop`,
so the pair reads `after_the_stop` then the note,
in:

- `output_watched_within_for_a_stop` (`src/push/child_watch_one_shot_run.rs`,
  parameters 9 of 10);
- `output_watched_within_for_a_stop_awaiting`
  (`src/push/child_watch_output_watched_on_the_runtime.rs`,
  parameter 9 of 9);
- `output_watched_within` (`src/push/child_watch_one_shot_run.rs`,
  parameter 7 of 7);
- `output_watched_stopping` (parameter 7 of 7) and `output_watched` (parameter 5 of 5),
  which have no `after_the_stop` value of their own and hand the note on.

The note's call stands on its own line,
between the spawn and the publication,
in both watchers:

```text
    note_the_child_started.inspect(|note| note.note_the_child_started(child.id()));
```

`Option::inspect` keeps it one line and one call,
which is what the brief asks ("the call stays on its line and asks the value").
The note was not moved and no local repository lookup was added.

The published name takes one line,
the last line of `src/source_guard/items_nameable_from_outside_release.txt` (`:13669`):

```text
push::child_watch_clock_marks_and_stopping trait NoteTheChildStarted
```

under a reason of its own that names this round's branch.
`TheNoteOfAStartedChild`,
the program's value,
takes `pub(crate)` and no line.

## Step 4: the program's three callers

The program hands the value in at the three call sites,
beside the `SweepTheLocks` each already builds there:

- `src/transaction/transaction_git.rs:473`,
  in `run_git_watched`;
- `src/transaction/transaction_git_awaiting.rs:317`,
  in `run_git_watched_awaiting`;
- `src/repo_read/git_metadata.rs:464`,
  in the watched arm of the metadata read.

The value is `src/push/bounded_push::TheNoteOfAStartedChild`,
which writes the note through `crate::lock::lock_holder_records::note_child_started(pid)`.
It stands in that file for the three readings the split makes of a use:
the file is `cli` and in `cli/running_git_push_until_it_ends_or_stalls`;
it names `crate::lock` already,
so the record's use is a use the folder already has;
it stands after `child_watch_clock_marks_and_stopping.rs` in `push/mod.rs`'s order,
so it may use the trait's file;
and all three callers already name this folder.
The first pass put the value in `push/sweeping_the_locks_a_stopped_step_left.rs`,
whose folder made a pair with `cli/holding_the_index_lock_for_the_commit_service` that did not stand on `main`;
the note below "The resume" says what that was and what the move measured.
The record and its reader in `src/lock/` are untouched.

The rule at all three is the same:
hand the value in.
Where no repository is remembered,
`note_child_started` answers at once and writes nothing
(`src/lock/lock_holder_records.rs`,
the `let Some(common_dir) = REPOSITORY.get() else { return; }` at the head of `note_child_started`),
so the read path costs one branch and writes no line it should not.
The read at `repo_read/git_metadata.rs` gets the same rule as the two step callers because it starts a Git of its own,
and a lock that Git leaves behind is explained by the same record.

## Step 5: every call site the compiler named

The compiler named 43 call sites,
and each took (or kept) its `None,` in the position the parameter sits at,
or hands the value:

- `src/push/child_watch_tests.rs`:
  24 (18 `output_watched_within`,
  6 `output_watched`);
- `src/push/child_watch_one_shot_through_pipes_tests.rs`:
  7 (2 `output_watched_within_for_a_stop`,
  5 `output_watched`),
  plus the new control's own call,
  which hands the value;
- `src/push/child_watch_output_watched_on_the_runtime_tests.rs`:
  7 (6 `output_watched_within_for_a_stop_awaiting`,
  1 `output_watched_within_for_a_stop`);
- `src/push/sweeping_the_locks_a_stopped_step_left_tests.rs`:
  2 (`output_watched_within_for_a_stop`);
- `src/lock/git_stop_lock_tests.rs`:
  2 (`output_watched`);
- `src/push/child_watch_drop_time_measurement_tests.rs`:
  1 (`output_watched`).

No test's subject and no fixture's arrangement changed:
every one of those lines is a bare `None,` added to an argument list.
The first `check` run found one the search had missed,
the synchronous face's own call inside `child_watch_output_watched_on_the_runtime_tests.rs` (commit `ab17c5a2ce`),
and it is counted above.

## Step 6: the first pass's runs, on `5736953165`

These were superseded by "The resume" below,
which made each of them again on `804ff728f5` after one code move.
Every run below was made once,
on `5736953165`,
the tip that holds this round's code and the last merge of `main`,
by the package's own tasks on a rented `c3-16-flex` machine of the round's prefix,
and each log's first line is `git rev-parse HEAD` and its last line is the exit status.
The machine was destroyed after the last of them
(`destroy-of-the-rounds-machine.txt`:
"nothing of the prefix 'hr-' is left standing:
1 ended,
and the listing read again named none").

- `native:rented:check` (`check-on-the-final-tip-5736953165.txt`):
  `EXIT=0`,
  and the crate and the fuzz sidecar were built:
  ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 15.87s``.
- `native:rented:clippy` (`clippy-on-the-final-tip-5736953165.txt`):
  `EXIT=101`,
  with one error and it is not this round's:
  ``error: `said` shadows a previous, unrelated binding``
  at `src/repair/package_repair_toolchain_copy_removal_tests.rs:377`
  (`-D clippy::shadow-unrelated`),
  a line of the `tracing` base round's commit `d7f53d843f`,
  in a file this round's brief forbids it to touch.
  The error stops the compile,
  so no target behind it was reached.
- the whole library target (`whole-library-on-the-final-tip-5736953165.txt`):
  `Summary [ 275.031s] 12575 tests run: 12574 passed (1 slow), 1 failed, 61 skipped`,
  `EXIT=100`.
  The one failure is
  `source_guard::nothing_becomes_nameable_from_outside_tests::the_list_of_published_names_holds_every_published_name_and_no_other`,
  and its message names two names,
  both of the `tracing` base round's commit `81cca2e246`,
  which is not on `main`:
  `foundation::diagnostic_log type EntryOfTheServiceLog` (`foundation/diagnostic_log.rs:110`)
  and `service::service_timing_log_entry fn say_it_as_the_service_log_says_it`
  (`service/service_timing_log_entry.rs:251`).
  Neither is this round's,
  and the name this round published has its line and is not named.
  The brief's module filters were read from this log by module path:
  `push::` 595 `PASS` and no `FAIL`,
  `transaction::` 87 and none,
  `repo_read::` 258 and none.
- the whole `source_guard` module (`source-guard-module-on-the-final-tip-5736953165.txt`):
  `Summary [ 24.884s] 315 tests run: 314 passed, 1 failed, 12321 skipped`,
  `EXIT=100`,
  the same one failure.
- the whole executable target (`whole-binary-target-on-the-final-tip-5736953165.txt`):
  `Summary [ 339.535s] 1567 tests run: 1567 passed (4 slow), 4 skipped`,
  `EXIT=0`.
- the format check,
  `mise run //package/git-policy/cli:format:rust -- --check`:
  `EXIT=0` before the report's commit and again after it;
  nothing to rewrite.
- the repository's linter on every file this round changed,
  from the worktree's root
  (`lint-on-the-working-tree-before-the-fix-commit.txt` and the report's own run):
  no finding on a line this round wrote.
  The four findings whose line the diff calls new are lines that came with the merges,
  and each stands byte for byte on `origin/main`
  (`process/child_awaited_through_a_pidfd_tests.rs:37`,
  `process/member_signalled_through_its_pidfd_tests.rs:33`,
  `push/child_watch_tests.rs:67`,
  `repair/package_repair_toolchain_copy_removal_tests.rs:355`).
- the plan's check,
  `split:left` at the tip (`split-left-on-the-final-tip-5736953165.txt`):
  round 5 reads `142 name the program` where the base read `148`,
  and the search over the two watcher files prints nothing.

## Step 7: what the change refactored, and what it costs

The change refactored one thing in the library and one in the program:

- the library stopped writing the note itself and takes the value,
  so a face of the watched run can write a note without naming the program:
  this is the shape the plan's round 5 decided,
  "a library takes what it needs from the program as a value its caller hands it",
  and it is the shape `AfterTheStop` already had;
- the program's own value for that note was added in `push/bounded_push.rs`,
  so the three callers build it and name neither the lock folder nor the record,
  and the watcher library still stands.

It cut nothing:
the record,
its reader,
the sweep and the after-stop value stand as they were.
The two watchers still say the note at the same point in the start's order they said it at the base,
between `let child: Child = spawned?;` and the publication of the child's number,
on one line each.

The lines,
the net change of this round's own work against its base
(`git diff -U0 d11fa352cf HEAD -- <the files this round changed>`,
counted line by line):
**outside test files,
192 lines added and 8 removed over 7 Rust files,
of which the added and removed lines that are code (no comment and no blank) are 74 and 4**;
the published list took 7 lines (a reason block and one entry);
this round's own `_tests.rs` changes took 284 added and 25 removed,
which holds both controls and the 43 added `None,` arguments.
The rest of the `_tests.rs` diff the base names is the merges' own work.
No file was cut and no state's code was cut:
the record,
its reader,
the sweep and the after-stop value stand as they were.

## The lines the note still stands on, quoted from this round's tip

`src/push/child_watch_one_shot_run.rs:306`:

```text
    note_the_child_started.inspect(|note| note.note_the_child_started(child.id()));
```

`src/push/child_watch_output_watched_on_the_runtime.rs:264`:

```text
    note_the_child_started.inspect(|note| note.note_the_child_started(child.id()));
```

Each stands on the same line in the start's order it stood at the base:
after `let child: Child = spawned?;` and before the cell that publishes the child's number,
in the first file between the pipes' release and `let published_child`,
in the second between the pipes' release and the stop's arm.

## The resume of 2026-12-08: the merge of `main`, the runs, and the split's two commands

The session that started this round resumed it after the round it was stacked on merged,
for the merge of `main` and the runs and for nothing else.
`main` took that round's tip as `a04a59f34c` at 2026-12-08T17:05:58-05:00,
read by a merge owner who changed nothing in it.

**The merge.**
`git fetch origin` named `origin/main` at `a04a59f34c`,
and plain `git merge origin/main` made `6c7d621cce` with no conflict.
What it brought beside the base:
eighteen files,
among them one test file of the executable
(`binary/binary_push_queued_after_a_killed_wrapper_tests.rs`),
one of the push folder (`push/push_progress_tests.rs`),
the split command's reading tools and their unit tests,
a page,
and the driver's own tools.
`git show --remerge-diff 6c7d621cce` prints the commit's header and no hunk,
which is what a clean merge prints.

**The move the split's readings asked for.**
The three readings were made before the runs,
and the first of them found a pair that did not stand on `main`:
with the note's value in `push/sweeping_the_locks_a_stopped_step_left.rs`,
that file's folder (`cli/clearing_leftover_reference_locks`) named `lock_holder_records`,
in `cli/holding_the_index_lock_for_the_commit_service`,
and that folder's files name the clearing folder,
so the two became a mutual pair (`split:loops` at the first pass's tip read 71 pairs with 1 new and 1 gone).
The value moved to `push/bounded_push.rs` (commit `804ff728f5`),
which names `crate::lock` already and stands after the watcher file in `push/mod.rs`'s order;
the file the value left and the file it passed through on the way are back to their committed text.
That is the only code this resume changed,
and it is a move of eight lines of code.

**The six runs,
each once,
on `804ff728f5`.**
Each log's first line is `git rev-parse HEAD` and its last line the exit status:

- `native:rented:check` (`check-on-the-moved-tip-804ff728f5.txt`):
  `EXIT=0`,
  the crate and the fuzz sidecar built (`Finished` twice,
  once per target set).
- `native:rented:clippy` (`clippy-on-the-moved-tip-804ff728f5.txt`):
  `EXIT=0` with warnings denied.
  The first pass's one clippy error,
  on the base round's line,
  is gone:
  that round's `1939aa8ce6` mended it and this branch holds it.
- the format check (`format-check-on-the-moved-tip-804ff728f5.txt`):
  `EXIT=0`.
- the whole library target (`whole-library-on-the-moved-tip-804ff728f5.txt`):
  `Summary [ 282.264s] 12575 tests run: 12575 passed (1 slow), 61 skipped`,
  `EXIT=0`.
  Both controls of this round pass by name in it
  (`push::child_watch::one_shot_through_pipes_tests::no_library_file_names_the_lock_records_of_a_child`
  and `...::the_note_of_a_started_step_is_written_before_its_child_is_published`).
  The first pass's one red,
  the base round's two missing published-name lines,
  is gone:
  its `28d02c7da6` added them and this branch holds it.
- the whole `source_guard` module (`whole-source-guard-on-the-moved-tip-804ff728f5.txt`):
  `Summary [ 27.632s] 315 tests run: 315 passed, 12321 skipped`,
  `EXIT=0`.
- the whole executable target (`whole-binary-target-on-the-moved-tip-804ff728f5.txt`):
  `Summary [ 369.151s] 1567 tests run: 1567 passed (5 slow), 4 skipped`,
  `EXIT=0`.

The machine was destroyed after the last of them
(`destroy-of-the-machine-after-the-resume-runs.txt`:
"nothing of the prefix 'hr-' is left standing:
1 ended,
and the listing read again named none"),
and a listing of the round's prefix read at the end printed one line,
"no VM begins this round's prefix".

**The split's two commands,
once each on an export of `origin/main` and on an export of this tip.**
Each run stood alone in a `systemd-run --user --scope` whose `MemoryMax` and `MemorySwapMax` are both
3G (`CPUQuota=200%`,
`TasksMax=1024`,
`RuntimeMaxSec=1000`),
and each export was `git archive` of the commit piped into a folder of this round's scratch.

- `split:left` (`split-left-on-the-export-of-main.txt`,
  `split-left-on-the-export-of-my-tip-after-the-move.txt`):
  every one of the thirteen lines is equal between the two arms except round 5,
  and the difference there is this round's:
  `144 name the program` on `main` (crate::141,
  super::2,
  self::1) and `142` on this tip
  (crate::139,
  super::2,
  self::1).
  No line is worse on this tip,
  and the two paths round 5 stopped counting are the two watcher files' uses of `lock_holder_records`.
  Round 2's line differs only in the export's own path,
  and is equal once that path is normalised.
- `split:loops` (`split-loops-on-the-export-of-main.txt`,
  `split-loops-on-the-export-of-my-tip-after-the-move.txt`,
  and the two `--json` files beside them):
  `71` pairs of target folders on `main` (CODE 19 ends them,
  ROW 52) and `70` on this tip
  (CODE 19,
  ROW 51);
  **no pair is new**,
  and the one gone is `cli/holding_the_index_lock_for_the_commit_service` with
  `starting-and-watching-programs/watching_a_started_program_until_it_stops_making_progress`,
  which is the pair this round exists to end.
  Of the 142 direction lines the command prints for `main`,
  140 stand on this tip with the same count
  and none with more;
  the two that left are that pair's two directions.
  The folds between files are the same two holding the same 7 of 2562 release files,
  the folder loop is the same one holding 109 of 125 folders,
  the group loop is the same,
  the 78 unplaced files are the same 78,
  and `usesFollowed` rises by 11 (`24515` to `24526`) over `pathsWritten` 29700 to 29711,
  which are this round's own added paths inside one library and none of them a pair's.

**`main` moved after the runs,
and this round did not merge it.**
The merge this resume was for is the one that took the base round's tip:
`origin/main` at `a04a59f34c`,
which `git merge` made `6c7d621cce`.
The note that resumed this round puts the six runs on the tip after that merge,
"with no commit after them but your report's",
so the runs stand on `804ff728f5`.
A fetch before this report was written found `origin/main` at `32a798c0c2`,
which took a great deal beside `a04a59f34c`:
round 9's mover and its moves of source folders,
the placement data and `SPEC.md`,
and the published-names list,
which is one of this round's files.
Merging it here would stand after the runs and would move the folders the runs were made on,
so this round leaves that merge to the session that merges the branch,
and says here that the branch is one `main` behind and by how much.

**What this resume did not verify.**
The first pass's own logs are kept but they stand on an earlier commit and none of them is evidence about this tip;
the report says so where they appear.
No run was made on a tree that holds a commit after `804ff728f5`,
so the report's commit is the one the runs name.

## What this round chose that its brief did not decide

- **The parameter stands on five faces,
  not four.**
  The brief names `output_watched_within_for_a_stop`,
  `..._awaiting` and `output_watched_within`.
  The two simplest faces,
  `output_watched` and `output_watched_stopping`,
  also start a child and would otherwise lose the note with no way for their caller to hand it:
  before this round the library wrote that note for every face.
  The way not taken is the three faces only:
  15 fewer test call-site edits and two public signatures untouched,
  at the price of two faces whose child is never noted
  and whose caller cannot note it.
- **The program's value stands in `push/bounded_push.rs`.**
  The first pass put it in `push/sweeping_the_locks_a_stopped_step_left.rs`,
  the file whose subject is "a value a caller outside this folder hands the watch";
  the split's loop reading then made a pair that did not stand on `main`,
  so this resume moved it.
  `push/bounded_push.rs` satisfies all three readings the tree makes of a use:
  its folder names `crate::lock` already,
  it stands after the watcher file in `push/mod.rs`'s order,
  and all three callers already name its folder.
  The way not taken is a file of its own named for the note:
  the placement data has no row for a new file,
  so it would fall to its folder's default and stand unplaced in the split's readings.
  Second way not taken:
  a `landing/` file of the folder that holds the record,
  `cli/holding_the_index_lock_for_the_commit_service`;
  it makes no pair either,
  and it costs a use from each caller into a folder none of them names today.
- **The rule at the three callers is "hand the value in",
  including the repository read.**
  The way not taken is handing `None` at `repo_read/git_metadata.rs`:
  six fewer lines,
  and a Git started by a read that a stop ends would leave a lock with no note explaining it.
- **The trait's name and the call's shape.**
  The brief named neither:
  `NoteTheChildStarted` mirrors `AfterTheStop`,
  and the call is `Option::inspect`,
  one line,
  where `if let Some(note) = ... { ... }` is three.

## What this round did not verify, and why

- **This resume's runs stand on one commit and no later one.**
  The tree the report's commit holds is the tree the six logs name,
  and the only commit after it is the report's own.
- **The first pass's runs are not evidence about this tip.**
  They stand on `5736953165`,
  from which this tip's files differ,
  and the report says so where it quotes them.
- **The branch scan was not made again after this resume's merge.**
  The first pass's scan read the whole tree and found 56 `live-machine-label` findings on `main`'s own bytes,
  none on a line this round wrote (`the-branchs-privacy-scan.txt`);
  this resume wrote no line a machine label could stand on.
- **Clippy was not green on the commit the runs were made on**,
  and the one error was the `tracing` base round's
  (`src/repair/package_repair_toolchain_copy_removal_tests.rs:377`).
  This round did not mend it:
  its brief forbids touching that round's files beyond the lines this change needs.
  That round's commit `1939aa8ce6` mended it,
  and this round's last merge of the branch brought that commit,
  so the merged tip's line 377 reads `.filter(|event| return !event.route.is_empty())`;
  no run was made on the merged tip.
- **One red stood in two of the runs**,
  the whole library's and the whole `source_guard` module's,
  and it was the same red:
  two `pub` names of the base round's commit `81cca2e246` had no line in the published list.
  Neither is this round's;
  no run of the two runs' logs names a name this round added.
  That round's `28d02c7da6` gave them their lines,
  and this round's last merge of the branch brought it:
  `:2265` holds `foundation::diagnostic_log type EntryOfTheServiceLog`
  and `:7467` holds `service::service_timing_log_entry fn say_it_as_the_service_log_says_it`.
  No run was made on the merged tip,
  so this report does not claim those runs are green there.
- **The executable's target exercises none of this round's lines.**
  Both controls are library-target controls,
  and the 1567-test executable run is owed for its own sake rather than as evidence about them.
- **The branch scan is red on `main`'s own tree,
  and none of its findings is this round's.**
  `mise run //package/mvm/cli:scan:branch -- --base origin/main --live-listing <the listing of this
  round's prefix>` (`the-branchs-privacy-scan.txt`) exited 1 with 56 findings,
  and every one is `live-machine-label` and `in the tree`.
  The listing the scan read held one machine alive,
  of another round,
  which is why the class fired at all.
  No finding names a file this round changed,
  and the files the findings do name are byte-identical to `origin/main`
  (`sha256sum` of three of them against `git show origin/main:<path>`).
  The listing of this round's own prefix printed one line and it says no VM begins the prefix,
  so no machine of this round stood when the round ended
  (`the-listing-of-the-rounds-prefix-read-at-the-end.txt`).
- **No wait,
  window,
  bound,
  condition or constant of release code changed**,
  so no run could show a timing this round moved.
- **The container gate and a mutation campaign were not run**:
  the brief asks for the check,
  clippy,
  the two test targets,
  the format check and the linter,
  and this package runs no whole container gate in a round.
- **The size was not measured with `tokei`**:
  the 204 added and 18 removed lines are `git diff --numstat` counts,
  and no `tokei` count of the package was taken before or after this round.

## What the round left running

Nothing.
No process,
no `systemd-run` unit,
no container and no guest of this round is left:
the machine was destroyed after this resume's runs,
and a listing of the round's prefix read "no VM begins this round's prefix",
`ps` names no process of the round but the driver that ran it,
`systemctl --user list-units` holds no unit this round made,
and no `podman` container of this round was ever made.
