# The three-file loop between the two looks at a worktree removal is gone

Unapproved and non-final.
The owner declares completion.
This page records what one round changed about the loops between the crate's files,
and the reading it rests on is the command's own,
which a reader can run again.

## What the command printed before the change

`mise run //package/git-policy/cli:split:loops` printed this loop on `main` at `3fb311df2f`:

```text
loops between files: 12 of two or more, holding 103 of the 2574 release files
  file loop 7: 3 files and 3 uses; native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one.rs, native/worktree/worktree_removal_git_work_it_would_destroy.rs, native/worktree/worktree_removal_second_look.rs
```

The three uses are one three-cycle:

- `worktree_removal_a_worktree_inside_keeps_the_outer_one.rs` uses `worktree_removal_second_look.rs`,
  for `nested_worktree_reason_of_every_registration`
- `worktree_removal_git_work_it_would_destroy.rs` uses `worktree_removal_a_worktree_inside_keeps_the_outer_one.rs`,
  for `a_worktree_inside_keeps_the_outer_one`
- `worktree_removal_second_look.rs` uses `worktree_removal_git_work_it_would_destroy.rs`,
  for `git_work_it_would_destroy`

An exact search over those uses,
which tries every one and then every pair,
finds that one use ends the loop,
and each of the three edges is one such use.
This round took the edge from `worktree_removal_a_worktree_inside_keeps_the_outer_one.rs`
to `worktree_removal_second_look.rs`.

The linter's `rust/file-order-in-folder` rule reported the same three files as a loop,
naming the same three uses.

## The change

The name moves to the file that uses it.
`worktree_removal_second_look.rs` is the proof that a removal may go,
and `worktree_removal_a_worktree_inside_keeps_the_outer_one.rs` is the question whether another worktree this
repository registers stands inside the one a removal names.
The sentence a person reads when one does belongs to that question,
which is what that file's own top doc already promised,
so the sentence stands there now,
and the two files that write it reach it there.

Three names move with it,
all for the same reason,
that one state has one answer in one file:

- `nested_worktree_reason`,
  the same sentence for the sweep's early reading
- `worktrees_inside`,
  the search that early reading makes
- `SHOWN_INSIDE`,
  the count both sentences read,
  which becomes `pub(crate)` because two files read it

The commits are `67b7575bea`,
which moves them,
`bb7fab7e0d`,
which takes out the import the rented machine's check found unused,
and `709a264309` with `52a91f7815`,
which write this page,
beside the merges of `main`.

The loop's other two edges are untouched:
`worktree_removal_second_look.rs` keeps its write of `worktree_removal_git_work_it_would_destroy.rs`,
and that file keeps its write of `worktree_removal_a_worktree_inside_keeps_the_outer_one.rs`.
What is left of the three files is a chain that no loop holds.

`native/worktree/mod.rs` lists the folder's files in the order each uses the ones above it,
and the loop was what let the old order stand,
so the nested-worktree file's entry now stands before the Git-work file's and before the proof's.

No file is added,
so no placement row is added.

## What the command printed after the change

The same command on the last merged tip prints eleven loops between files instead of twelve,
holding 100 release files instead of 103,
and the loop it no longer prints is the three-file one above.
Every other loop is the one it printed before,
and no loop it printed before holds any of these three files.
The rest of its reading is `main`'s own:
4,572 source files,
2,574 the build compiles,
24,724 uses followed,
121 pairs of target folders that use each other,
one folder loop and one group loop.
The command still exits 1,
because the other eleven loops between files and the folder loop and the group loop stand,
and none of those is this round's to end.

## The ledger, and the control that reads it

No name this round moves is one the library publishes:
all four are `pub(crate)`,
so `source_guard/items_nameable_from_outside_release.txt` holds the bytes it held,
and there is no line that moves.
`source_guard::nothing_becomes_nameable_from_outside_tests` ran green in the whole `source_guard` module on the
merged tip,
290 of 290 tests passing.

## What was run, and what each run answered

Every build,
clippy run and test ran on a rented machine,
never on the workstation,
and each ran in its own `systemd-run --user --scope --slice=agent-work.slice` scope here.

- `native:rented:check`:
  exit 0
- `native:rented:clippy`:
  exit 0
- the whole library target,
  `native:rented:test` with no filter:
  exit 0,
  `12578 tests run: 12578 passed (1 slow), 61 skipped` before the last merge of `main`,
  and `12585 tests run: 12585 passed (1 slow), 61 skipped` after it
- the whole executable target,
  `native:rented:test:binary` with no filter,
  once before the last merge and once after it:
  exit 100 both times,
  `1557 tests run: 1551 passed (4 slow), 6 failed, 4 skipped` and then
  `1557 tests run: 1553 passed (5 slow), 4 failed, 4 skipped`,
  and the reds are the fault-tracing and the pruned-content controls,
  a family whose code neither run compiled differently and that lost a different member in each run
- `worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one::`:
  4 tests,
  all passing
- the modules `worktree::worktree_removal_second_look::`,
  `worktree::worktree_kept_notices::`
  and `worktree::worktree_remove_hand_over::`:
  `73 tests run: 73 passed, 12573 skipped`
- `worktree_removal_git_work::` in the executable's target:
  `7 tests run: 7 passed, 1554 skipped`
- `source_guard::`:
  `290 tests run: 290 passed, 12356 skipped`
- `format:rust -- --check`:
  exit 0,
  printing nothing
- on the last commit `e68e78bec4`,
  after the last merge of `main`:
  `native:rented:check` exit 0,
  `source_guard::` `290 tests run: 290 passed, 12356 skipped`,
  the four controls of the nested-worktree question,
  the `73` controls of the five modules above,
  and the `7` of the executable's target,
  which are the same figures the merged tip answered because the crate's Rust did not change between them,
  printing nothing

The five reds of the executable's target that the brief names are where the brief puts them:
`fault_trace::a_service_killed_at_each_pwrite64_leaves_a_recoverable_repository`,
`fault_trace::a_service_killed_at_each_rename_leaves_a_recoverable_repository`,
and the three `service_pruned::content_removed_*` controls.
A whole run of the same target on `main`'s own tip failed five controls of the same families,
and a member of the fault-tracing family that neither of this branch's runs failed,
which is what says that family varies between runs of the same code.

## The machine, and what this round left behind

The rented machine was destroyed,
and the listing of the round's own prefix answered `no VM begins this round's prefix` after it.
The branch scan over `main` found 286 added lines,
one new file name,
53 commit message lines,
0 machines alive in the listing it read,
and nothing of a refusing class.
No process,
unit,
scope or container of the round is left,
and the extra worktree this round made to read `main`'s tip has been removed.

## What this page does not prove

It does not say this cut ends the other eleven loops between files,
nor the folder loop nor the group loop.
It rests on the command's own reading and on the controls named above,
and it is unapproved until the owner says otherwise.
