# The loop between the recorded real Git and the resolution that finds it

Unapproved and non-final.
The owner declares completion.

This page records one round of the git wrapper's split:
the two-file loop `mise run //package/git-policy/cli:split:loops` printed between
`native/invocation/real_git.rs` and `native/invocation/real_git_resolution.rs`,
the change that ends it,
and what was run to prove it.
It serves `AGENTS.md` rule `LYF`
("Files inside one folder never use each other in a loop")
and the plan's decision that a loop between files is ended by a change of code,
one commit per loop edge
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 9's real size:
the folder loop,
and the group level the move must create").

This round's branch:
`refactor/git-policy-cli-the-two-file-loop-between-the-recorded-git-and-its-resolution-is-gone`,
made from `main` at `6e6aee414c`.
Every command below ran in that worktree,
or on a rented machine the worktree's snapshot was pushed to.

The crate's `src/native/` level went away on 2026-12-08,
in `9741d0e94d` (2026-12-08T06:06:18-05:00),
which stood every file of `src/native/<folder>/` at `src/<folder>/`.
This page records what was measured before that move,
so a path it writes with the level keeps the text it had,
and the note beside it gives the path that path names today.

## The loop at the base

The command is `mise run //package/git-policy/cli:split:loops`
(`package/git-policy/cli/bin/the-crate-split-loops-from-the-tree.ts`).
On `main` at `6e6aee414c` it exited 1,
and its eighth loop of the twelve is this one:

```text
  file loop 8: 2 files and 5 uses; native/invocation/real_git.rs, native/invocation/real_git_resolution.rs
```

The two files that line names stand at `src/invocation/real_git.rs` and
`src/invocation/real_git_resolution.rs` since 2026-12-08.

The whole reading on that tree:

- 4569 source files read,
  2572 of them compiled by the build and 1997 reached only by a test-gated declaration;
- 29882 paths written and 24727 uses followed to the file that defines the item,
  with 8 uses it could not follow,
  each printed with its reason;
- 12 loops between files,
  holding 103 of the 2572 release files,
  the largest holding 47 files and the smallest 2;
- one loop between target folders,
  of 110 of the 126 folders;
- one loop between groups,
  of 34 of the 40 groups;
- 121 pairs of target folders that use each other,
  79 ended by a change of code and 42 by a placement row.

The reading as data (`-- --json`) holds the five uses between the two files of this loop:
one from `real_git.rs` to `real_git_resolution.rs`,
written `crate::invocation::real_git_resolution::RecordedGit`,
and four the other way,
which are `RealGitNotFound`,
`ResolutionInputs`,
`SearchedCandidate`,
and `search_path_for_real_git`.

## The one name the cut moved

`RecordedGit` is the record of a real Git a worktree's commit service was set up with,
read back from a file,
with the verdict the `PATH` candidate checks gave that path.
It is a published struct of two fields,
`record_file: PathBuf` and `candidate: SearchedCandidate`.

Before the change it stood in `native/invocation/real_git_resolution.rs`,
which is `src/invocation/real_git_resolution.rs` since 2026-12-08:

- its definition at line 72,
  with its doc block at lines 59 to 70;
- its only write at line 336,
  `not_found.recorded = Some(RecordedGit {`,
  inside `resolve_real_git`,
  which stores a refused record on the failure;
- its declaration as a field of the failure at `real_git.rs:186`,
  `pub recorded: Option<RecordedGit>,`;
- the one use the command counted,
  at `real_git.rs:28`,
  `use crate::invocation::real_git_resolution::RecordedGit;`;
- the two places the fallback controls make one,
  at `real_git_fallback_tests.rs:292` and at `:336`.

Nothing else in the crate names it.

## The change, and the command's reading after it

`75afc2a2c3` moves the type and nothing else.
It now stands in `native/invocation/real_git.rs`,
which is `src/invocation/real_git.rs` since 2026-12-08,
between `SearchedCandidate` and `RealGitNotFound`,
where the failure that stores one stands.
`real_git_resolution.rs` already named four items of `real_git.rs`,
so the move adds no direction of use,
and it takes the one that made the loop.
The fallback controls name the type through `super::` now,
because the failure they read it out of is `real_git`'s.

The command's reading at `75afc2a2c3`,
by word:

- 4569 source files read and 2572 compiled,
  which are the two counts the base gave,
  because the change adds no file;
- 11 loops between files,
  holding 101 of the 2572 release files,
  and none of the eleven names either file of this loop;
- comparing the two readings as data by their file lists gives one loop gone,
  which is this one,
  and none added;
- the loop between target folders and the loop between groups are the same,
  of the same 110 folders and the same 34 groups;
- of the 121 pairs of target folders that use each other,
  one changes the word that ends it.
  The pair `cli/converting_a_linked_worktree` with `cli/finding_the_real_git_program`,
  read `CODE` at the base,
  because this loop held it,
  and reads `ROW` now,
  ended by moving `native/worktree/worktree_convert_candidate.rs`,
  which is `src/worktree/worktree_convert_candidate.rs` since 2026-12-08.
  That is a placement decision for a later round,
  and it is no loop;
- the command still exits 1,
  because eleven loops between files,
  the folder loop and the group loop stand in other rounds' places.

## The ledger line, red then green

`RecordedGit` is a name the library publishes,
so `src/native/source_guard/items_nameable_from_outside_release.txt` holds three lines for it,
and those lines move with it.
That file is `src/source_guard/items_nameable_from_outside_release.txt` since 2026-12-08,
and the three lines stand at its lines 3594,
3595 and 3612.
The move was committed first,
so the surface control was red by name at `75afc2a2c3`:

```text
FAIL [ 2.104s] (1/1) monochromatic-git-policy-cli source_guard::nothing_becomes_nameable_from_outside_tests::the_list_of_published_names_holds_every_published_name_and_no_other
Summary [ 2.118s] 1 test run: 0 passed, 1 failed, 12638 skipped
```

Its own message names both halves of the disagreement:
`NAMEABLE BUT NOT LISTED: invocation::real_git struct RecordedGit`,
with the two field lines beside it,
and `LISTED BUT NOT NAMEABLE: invocation::real_git_resolution struct RecordedGit`,
with its two field lines.
`ae865cbce3` moves the three lines into that module's block,
with every other line of the file left byte for byte,
and the same control reads:

```text
PASS [ 1.784s] (1/1) monochromatic-git-policy-cli source_guard::nothing_becomes_nameable_from_outside_tests::the_list_of_published_names_holds_every_published_name_and_no_other
Summary [ 1.796s] 1 test run: 1 passed, 12638 skipped
```

## What the round's first run on a rented machine read

The first machine ran the guide's five calls in its order,
and was destroyed after them.

- `native:rented:check` at `75afc2a2c3`,
  exit 0,
  whose cargo line ended `Finished` `dev` in 49.85 seconds,
  and whose machine had 6183 MiB in use at its highest;
- `native:rented:clippy` at `75afc2a2c3`,
  exit 0,
  whose cargo line ended `Finished` `dev` in 1m 33s,
  with 6308 MiB at its highest.
  Both of these read the tree of `75afc2a2c3`;
- `native:rented:test` with the filter `invocation::real_git::`,
  at `ae865cbce3`,
  exit 0,
  `17 tests run: 17 passed, 12622 skipped`,
  which are 17 tests of the module this round changed:
  ten of them in `invocation::real_git::tests`,
  and seven in `invocation::real_git::fallback_tests`;
- `native:rented:test` with the filter `source_guard::` at `ae865cbce3`,
  exit 0,
  `287 tests run: 287 passed, 12352 skipped`;
- `native:rented:test` with no filter at `0fb0ffd04e`,
  which is the branch on `main`'s `be3f05f9f3`,
  `12585 tests run: 12584 passed (1 slow), 1 failed, 61 skipped`.
  The one red is
  `worktree::worktree_removal_leavings_a_command_queues_again::tests::eight_commands_at_once_with_one_attempt_left_queue_the_delete_once`,
  which panicked at `src/native/worktree/worktree_removal_leavings_a_command_queues_again_tests.rs:507`,
  which is `src/worktree/worktree_removal_leavings_a_command_queues_again_tests.rs` since 2026-12-08,
  with `owner=1:ended` and `tries=2`.
  It is nobody's file of this round:
  the same whole run on `main`'s tip `2970f733fa` passed it,
  and so did a second whole run of this branch at `0ae5070065`,
  both `12585 tests run: 12585 passed (1 slow), 61 skipped`.
  It was red once in four whole-library runs of that night,
  and no one has measured its cause;
- `native:rented:test:binary` with no filter at `0ae5070065`,
  `1557 tests run: 1554 passed (4 slow), 3 failed, 4 skipped`.
  The three reds are three of the six the round's brief names as red on `main`:
  `service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref`,
  `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`,
  and `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`.
  The other three the brief names passed in that run.

The merges of `main` after `75afc2a2c3` brought 15 `.rs` paths of this crate,
and 4 of `package/mpm-shadow/cli`,
which this crate does not build,
which this crate does not build,
so those two calls never compiled them.
The whole-library runs of `0fb0ffd04e` and of the later tip compiled and passed them instead.

## The lines added and removed outside test files

`75afc2a2c3` changes seven code lines and adds or removes seven,
the doc block travelling with the type uncounted.
In the three Rust files,
seven code lines are removed,
of which one is in the sidecar,
and seven are added,
of which one is in the sidecar.
What the added code says:
`#[derive(Clone, Debug, Eq, PartialEq)]`,
`pub struct RecordedGit {`,
its two field lines,
its closing brace,
and `RecordedGit,` in the `real_git::{...}` import list of `real_git_resolution.rs`.
What the removed code says:
`use crate::invocation::real_git_resolution::RecordedGit;`,
and the same five lines of the definition from the file it left.
The sidecar's own line moves too,
from the `real_git_resolution` import list to the `super::{...}` one,
which is one removed and one added line there and no line of the release code.

`ae865cbce3` adds three lines and removes three,
which are the three ledger lines and nothing else.

No line of this round adds a `pub(crate) use` or a `pub(super) use`,
and no such re-export stands outside an index file.
No item gains a wider reach:
`RecordedGit` keeps its bare `pub`,
and the `pub mod` chain that publishes it is unchanged.

## Every file this round touched, and why

- `src/native/invocation/real_git.rs`,
  where the type arrives beside the failure that stores one,
  and which is `src/invocation/real_git.rs` since 2026-12-08;
- `src/native/invocation/real_git_resolution.rs`,
  which now names the type from the module that owns it,
  and which is `src/invocation/real_git_resolution.rs` since 2026-12-08;
- `src/native/invocation/real_git_fallback_tests.rs`,
  whose two controls reach the type through `super::`,
  and which is `src/invocation/real_git_fallback_tests.rs` since 2026-12-08;
- `src/native/source_guard/items_nameable_from_outside_release.txt`,
  whose three lines move with the name they name,
  and which is `src/source_guard/items_nameable_from_outside_release.txt` since 2026-12-08;
- this page.

No placement row is written,
because no file is added:
`doc/planning/cli-git-source-layout-groups.json` is as `main` has it,
and so is `layout-placement/`.

## What this round chose that the brief did not decide

The brief says the type moves to `real_git.rs`.
Paying for that move inside the linter's line budget was this round's own call,
and the way taken is to leave the count alone and report it.

- `real_git.rs` read 304 code lines against the linter's limit of 300,
  before this round,
  and reads 308 after it.
  That `rust/max-lines` finding is `main`'s,
  and it stays in the repository linter's output,
  four code lines larger than `main` had it.
- The way not taken is a split of that file into a sibling,
  which the folder rule refuses.
  The folder `src/invocation` holds a child folder (`typed_network_command_relay`),
  so `rust/folder-uses-links` reads it as a group folder,
  and a group folder holds only child folders and its `mod.rs`.
  The measurement is a sibling added,
  with the repository linter run on the files it touches,
  which answered
  `src/native/invocation holds the file real_git_path_spelling.rs, but a group folder holds only its child folders and its mod.rs`,
  whose current spelling is
  `src/invocation holds the file real_git_path_spelling.rs, but a group folder holds only its child folders and its mod.rs`.
  Its 52 module files are 52 lines of `layout-allow-list/folder-rule.txt`,
  and a round may neither add one of those nor grow a tolerated loop.
  The sibling was removed before the first commit.
- The second way not taken is the move the coordinating session ruled on 2026-12-08,
  of `trimmed_root`,
  `lexically_tidied` and `candidate_identity`,
  which stand in `real_git.rs`,
  to `real_git_candidate.rs`,
  which holds `same_file` and the identity checks today.
  The ruling is to make the move if and only if `split:loops` shows no loop,
  and no pair new for it,
  and to leave the three and say why otherwise.
  This run made the move and measured it,
  and left it out.
  The next section is the measurement.

## The ruled move, made and measured, and why it is not here

The three helpers were moved into `real_git_candidate.rs`,
with `pub(super)` visibility,
and the `real_git_candidate::{...}` list of `real_git.rs` gained one line per name.
That is 27 code lines out of `real_git.rs` and three import lines in,
so the file reads about 284 code lines with the move.

`split:loops` on the tree with the move and on the same tree without it,
each as data and compared by a script,
whose logs are `split-loops-at-merged-tip-before-the-plant.log` and
`split-loops-with-the-three-helper-move-planted.log`:

- four uses are added:
  `real_git.rs` naming `candidate_identity`,
  `lexically_tidied` and `trimmed_root` in `real_git_candidate.rs`,
  and `real_git_candidate.rs` naming `Platform` in `real_git.rs`,
  which is the use that turns the arrow back;
- the 24-file loop of `config` and `repo_read` becomes a **33-file** loop,
  holding 110 release files instead of 101,
  because it takes in `real_git.rs`,
  `real_git_candidate.rs`,
  `real_git_record.rs`,
  `repository_selection.rs`,
  `landing/service_route.rs`,
  `lock/stopped_git_locks.rs`,
  `push/sweeping_the_locks_a_stopped_step_left.rs`,
  `repo_read/git_directory_roots.rs`,
  and `worktree/worktree_convert_candidate.rs`,
  so nine files are newly in a loop;
- two pairs of target folders change their word from `ROW` to `CODE`,
  `cli/clearing_leftover_reference_locks` with
  `starting-and-watching-programs/starting_programs_catching_signals_and_keeping_their_output`,
  and `cli/converting_a_linked_worktree` with `cli/finding_the_real_git_program`.

So the ruling's condition fails on its first clause,
because a loop is new for the move,
and nine files join one.
The move was reverted,
both files are byte equal to the commit before it,
and `real_git.rs` keeps its 308 code lines.
The three helpers would leave the file only if `Platform` moved with them,
which is a wider change than the ruling names.

## The reading at the branch's tip at `21af9d2ff8`

The last merge before those runs is `a9b183e238`.
It brought 16 commits of `main`:
14 files under `package/git-policy/cli/bin`,
which are the split command's TypeScript,
and 2 pages under `doc/`,
and no `.rs` file at all.
`1b562afa09` later brought 2 more files under `bin`
and no `.rs` file either.

- 4572 source files read,
  2574 of them compiled by the build.
  The base gave two fewer,
  because those commits added two release files elsewhere.
- 11 loops between files,
  holding 101 of the 2574 release files,
  and this loop is in none of them.
- Comparing the two readings as data by their file lists finds one loop gone,
  which is this one,
  and none added.
- The loop between target folders is the same,
  of the same 110 folders.
- The loop between groups is the same,
  of the same 34 groups.
- 121 pairs of target folders use each other,
  78 ended by a change of code and 43 by a placement row.
- The command exits 1,
  as it does while any loop of any kind stands.

No `.rs` file and nothing under `src` differs between the tree those runs read
and that tip;
the files under `bin` that differ are the split command's TypeScript,
which the crate does not compile.

## The runs at `21af9d2ff8`, after that merge

A second machine ran the three selections that read the files this round changed.

- `native:rented:test` with the filter `invocation::real_git::`,
  exit 0,
  `17 tests run: 17 passed, 12629 skipped`.
- `native:rented:test` with the filter of the surface control,
  exit 0,
  `1 test run: 1 passed, 12645 skipped`,
  and its PASS line names `the_list_of_published_names_holds_every_published_name_and_no_other`.
- `native:rented:test` with no filter,
  exit 0,
  `12585 tests run: 12585 passed (1 slow), 61 skipped`,
  so the whole library is green on that tip,
  and the control that was red once passed here too.

That machine was destroyed after them,
and `mise exec -- mvm --backend ovh list --prefix if-` answered `no VM begins this round's prefix`.

## What this round did not do, and what stands

- The loop between target folders and the loop between groups stand,
  as do eleven loops between files,
  which are other rounds' places.
- `rust/max-lines` on `real_git.rs` stands,
  four code lines larger than `main` had it,
  as the section above says,
  and the ruled move that would take it under the limit is refused by the measurement above.
- The repository linter's folder findings,
  its index-item findings and its dead allow-list entries stand as `main` has them.
  This round's files add no finding of either rule,
  and the semantic-line-break warnings on `real_git.rs` are the same sixteen `main` wrote,
  at the same texts.
- No file of the executable's test target changed,
  and its three reds are three of the six the brief names.
- The label of the rented machine this round used is not written here:
  a label may be written only after `mvm destroy` answered done,
  and `mise exec -- mvm --backend ovh list --prefix if-` answered
  `no VM begins this round's prefix` after that destroy.

## The runs after the re-export removal merged, at this branch's tip

The round that removes the re-exports outside index files merged as `c1d16c93bf`
(2026-12-08T07:24:25-05:00),
and this round merged `main` at `fa5b401da7` on top of it,
which is the merge `ab485fb95b`.
That merge changed no line of this round's files by hand:
its `use` lines already named the module that defines each item,
and `cargo check` found no path that went through a removed re-export.

Every run below is at `ab485fb95b`,
which is this branch's last commit that changes Rust,
and each log's first line is `git rev-parse HEAD`,
and its last line is the call's exit status.

- `cargo check` for every target (`native:rented:check`),
  exit 0,
  two `Finished` lines,
  `in 38.53s` for the crate and `in 7.92s` for the fuzz sidecar,
  with no `E0432`,
  `E0425` or `E0433` line,
  and 5398 MiB in use at the machine's highest;
- clippy for every target with warnings denied (`native:rented:clippy`),
  exit 0,
  `Finished` the dev profile `in 49.37s`,
  with 6236 MiB at its highest;
- the format check on a rented machine,
  whose tree carries `clippy.toml` and no `rustfmt.toml`,
  so this round pushed the repository's own `rustfmt.toml` into it,
  and whose prepared toolchain carries clippy and not rustfmt,
  so this round added that component on its own machine:
  `FMT_EXIT=0`;
- the whole library target with no filter (`native:rented:test`),
  whose own action log ends `DONE=0`:
  `12587 tests run: 12587 passed (1 slow), 61 skipped`,
  so every control of the library is green on this tip,
  and the control that was red once passed here too.
  The local call prints exit 1 because its follower was killed by `SIGTERM`
  after the Summary line,
  which its own refusal names;
- the whole `source_guard` module (`native:rented:test` with `source_guard::`),
  exit 0,
  `292 tests run: 292 passed, 12356 skipped`;
- the executable's test target with no filter (`native:rented:test:binary`),
  `1557 tests run: 1552 passed (5 slow), 5 failed, 4 skipped`.
  The five reds are `main`'s own,
  and none of them is this round's:
  `fault_trace::a_service_killed_at_each_openat_leaves_a_recoverable_repository`,
  `fault_trace::a_service_killed_at_each_rename_leaves_a_recoverable_repository`,
  `service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref`,
  `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`,
  and `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`.

## The two commands, once on this tip and once on `origin/main`

`split:loops` at this tip (`ab485fb95b`):

```text
read 4573 source files: 2575 the build compiles and 1998 only a test-gated declaration reaches
loops between files: 10 of two or more, holding 96 of the 2575 release files
loops between target folders: 1 of two or more, holding 110 of the 126 folders the placement data gives the release files
loops between groups: 1 of two or more, read from package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json; 1 folders of the graph are in no group of that data
pairs of target folders that use each other: 105; CODE ends 76 (76 by a loop between files and 0 because no set of files ends it without moving every file of one folder), ROW ends 29
```

`split:loops` on `origin/main` at `415710dbad`,
read by its own command in a throwaway worktree of it:

```text
read 4573 source files: 2575 the build compiles and 1998 only a test-gated declaration reaches
loops between files: 11 of two or more, holding 98 of the 2575 release files
loops between target folders: 1 of two or more, holding 110 of the 126 folders the placement data gives the release files
loops between groups: 1 of two or more, read from package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json; 1 folders of the graph are in no group of that data
pairs of target folders that use each other: 105; CODE ends 77 (77 by a loop between files and 0 because no set of files ends it without moving every file of one folder), ROW ends 28
```

Comparing the two as data:

- the only loop `main` holds and this tip does not is this round's,
  `invocation/real_git.rs` with `invocation/real_git_resolution.rs`;
- no loop stands on this tip that `main` does not hold;
- the folder loop and the group loop are the same on both,
  of 110 folders and of 34 groups;
- the two arms hold the same 105 pairs,
  and one changes its word,
  which is the pair `cli/converting_a_linked_worktree` with `cli/finding_the_real_git_program`.
  That pair reads `CODE` on `main`,
  because this loop holds it there,
  and reads `ROW` here,
  ended by moving `src/worktree/worktree_convert_candidate.rs`;
- no count rose.
  10 loops stand against 11,
  96 files in loops against 98,
  and 105 pairs on both.

`split:left` at this tip reads thirteen lines,
of which 3 rounds are done:

```text
thirteen rounds: 3 read done, 10 not done
```

and its round-6 line reads:

```text
round 6 split-flat-re-exports: not done (read 4573 source files; 11 re-export lines in 4 files stand outside an index file)
```

`split:left` on `origin/main` at `415710dbad` reads thirteen lines too,
with 4 rounds done,
and its round-6 line reads:

```text
round 6 split-flat-re-exports: done (read 4573 source files; no re-export stands outside an index file)
```

Those two lines differ for the command's version and not for the tree,
measured both ways round:

- this tip's own command reading `origin/main`'s worktree,
  prints the same thirteen lines it prints on this tip,
  round 6 included,
  and the only text that differs is that round 2's file list is printed as an absolute path under the folder given;
- `origin/main`'s own command reading this tip's tree,
  prints `round 6 ... done` there as well.

So no re-export stands outside an index file in either tree by the current reading,
and no line of `split:left` rose by this round.
