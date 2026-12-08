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

The three paths that line prints stood one level down when the reading was taken:
the crate's sources lost their `native/` level in the merge `9741d0e94d` of 2026-12-08T06:06:18-05:00,
so those files stand at `package/git-policy/cli/src/worktree/` today,
and the line is kept as the command printed it.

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

Four more names move with it,
all for the same reason,
that one state has one answer in one file:

- `nested_worktree_reason`,
  the same sentence for the sweep's early reading
- `worktrees_inside`,
  the search that early reading makes
- `names_of`,
  the writer of the parenthesis both sentences read
- `SHOWN_INSIDE`,
  the count both sentences read,
  which stays private because no other file reads it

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

`worktree/mod.rs` lists the folder's files in the order each uses the ones above it,
and the loop was what let the old order stand,
so the nested-worktree file's entry now stands before the Git-work file's and before the proof's.

No file is added,
so no placement row is added.

## What the command printed after the change

The command was read from this branch's tree and from the `main` it merged,
each from its own checkout and each in its own transient scope.
On the same tree but for this round's five files,
`main` at the merge prints six loops between files holding 43 release files,
and the tip prints five holding 40:
the loop that is gone is the three-file one above,
and no other loop changes its files or its uses inside.
It is spelled `worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one.rs`,
`worktree/worktree_removal_git_work_it_would_destroy.rs` and `worktree/worktree_removal_second_look.rs`,
and neither reading holds a loop with any of those three files.

The pairs of target folders that use each other are the same 105 on both readings,
and every direction of a pair names the same uses:
2,480 uses inside pairs on both.
One direction names three other paths,
and they are the three names this round moved.
`main` keeps them under the module `crate::worktree::worktree_removal_second_look`,
as `nested_worktree_reason`,
`nested_worktree_reason_of_every_registration`
and `worktrees_inside`;
the tip keeps the same three names in `crate::worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one`.
Three of the 105 pairs change the word that ends them,
from `CODE` to `ROW`,
and the loop this round cut is what held them:
`cli/after_commit_work_of_the_service` with `cli/removing_a_linked_worktree`,
`cli/making_a_worktree_quickly` with `cli/removing_a_linked_worktree`,
and `cli/removing_a_linked_worktree` with `cli/the_snapshots_a_removal_takes_before_it_goes`.
No pair is new and no use inside a pair is new,
so nothing rises here except that word,
which rises because the loop that held those three pairs is gone;
the other rounds of the untangling have cut the others.

Everything else the two readings print is equal:
4,575 source files,
2,575 the build compiles,
24,472 uses followed,
29,629 paths written,
78 files at no placed path,
8 uses the reading cannot follow,
one folder loop and one group loop.
The command still exits 1,
because the other loops between files and the folder loop and the group loop stand,
and none of those is this round's to end.
`main` has cut loops of its own since this branch's last merge,
so a reading of `main` taken later prints fewer loops than the base here;
that is another round's work,
not this one's.

## The ledger, and the control that reads it

No name this round moves is one the library publishes:
`nested_worktree_reason_of_every_registration`,
`nested_worktree_reason` and `worktrees_inside` are `pub(crate)`,
and `names_of` and `SHOWN_INSIDE` are private,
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
The runs below are the ones made after the last commit that changes Rust,
whose Rust is the tip's Rust:
the two merges after them brought TypeScript and documents and no `.rs` file of the crate.

- `native:rented:check`,
  which is `cargo check --all-targets`:
  exit 0,
  two `Finished` lines,
  no warning and no error.
- `native:rented:clippy`,
  which denies warnings:
  exit 0.
- `format:rust -- --check`:
  exit 0,
  printing nothing.
- the whole library target,
  `native:rented:test` with no filter:
  exit 0,
  `12587 tests run: 12587 passed (1 slow), 61 skipped`.
- the whole `source_guard` module,
  `native:rented:test -- 'source_guard::'`:
  exit 0,
  `292 tests run: 292 passed, 12356 skipped`,
  with `source_guard::nothing_becomes_nameable_from_outside_tests::the_list_of_published_names_holds_every_published_name_and_no_other`
  passing by name.
- the whole executable target,
  `native:rented:test:binary` with no filter:
  exit 100,
  `1557 tests run: 1551 passed (5 slow), 6 failed, 4 skipped`,
  and the six by name:
  `budget::a_commit_with_core_fsmonitor_true_costs_what_one_without_costs`,
  `fault_trace::a_service_killed_at_each_pwrite64_leaves_a_recoverable_repository`,
  `fault_trace::a_service_killed_at_each_renameat2_leaves_a_recoverable_repository`,
  `service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref`,
  `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`,
  `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`.
  Every one of the six is a class a later round's page names as `main`'s own:
  the two `fault_trace` verdicts and the `budget` one are `garbage` counts over Git's own temporary pack files
  (`binary_fault_trace_tests.rs:706` and `binary_commit_tests.rs:241`),
  and the three `service_pruned` controls are the ones that page names until their own round merges.

One earlier whole run of the same target failed four controls,
three of them the `service_pruned` ones and one
`a_start_that_takes_no_lock::one_reading_of_the_record_folder_lists_no_more_of_a_large_folder_than_of_a_small_one`,
whose verdict was one record opened more in the larger folder,
517 against 516.
That control passes alone on both trees,
twice on `main`'s tip and twice on this tip,
each run in its own rented-machine call,
so its one failure belongs to the run and not to a tree,
and the files this round changed reach no record folder at all.
Two whole runs on earlier tips failed other members of the `fault_trace` family,
one of them `budget::a_warm_commit_stays_within_its_budget`,
each with the same `garbage` verdict over Git's own temporary pack files,
so that family's verdicts vary between runs of one tree.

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
