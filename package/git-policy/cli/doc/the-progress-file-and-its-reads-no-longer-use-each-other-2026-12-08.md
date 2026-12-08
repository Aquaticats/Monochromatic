# The progress file and the reads of it no longer use each other

Unapproved and non-final.
The owner declares completion.

This page records one of the twelve loops between files that
`mise run //package/git-policy/cli:split:loops` printed on `main`,
the cut that ended it,
and what the command reads after the cut.
The loop,
the cut and the counts are the round's own measurements;
the plan they serve is `doc/planning/cli-git-source-layout-target-tree.md`,
section "The untangling's first wave:
one round on rows and twelve on loops,
side by side",
whose rule is that a loop between files is ended by a change of code,
one commit per loop edge.

## The loop the command printed

At `main`'s `e843becc3f`,
the command read 4,569 source files,
2,572 of them compiled by the release build,
and printed 12 loops between files holding 103 of those files.
One of them held two files and three uses:

- `package/git-policy/cli/src/native/worktree_clone_forced_removal/removal_progress_file.rs`
- `package/git-policy/cli/src/native/worktree_clone_forced_removal/the_progress_file_reads.rs`

The two paths above are the ones the loop stood at when it was measured.
The level `native/` left the crate's sources in `9741d0e94d`
(2026-12-08T06:06:18-05:00).
From that commit on the two files stand at:

- `package/git-policy/cli/src/worktree_clone_forced_removal/removal_progress_file.rs`
- `package/git-policy/cli/src/worktree_clone_forced_removal/the_progress_file_reads.rs`

Their module paths carry no level and are the same either way.

The three uses,
each followed to the file that defines the item:

- `removal_progress_file.rs` wrote `super::ProgressReading`,
  and `the_progress_file_reads.rs` defines it;
- `the_progress_file_reads.rs` wrote `super::removal_progress_file::ProgressFile`,
  and `removal_progress_file.rs` defines it;
- `the_progress_file_reads.rs` wrote `super::removal_progress_file::ProgressRefusal`,
  and `removal_progress_file.rs` defines it.

The one use in the first direction was not a release read at all:
it stood at line 64 of `removal_progress_file.rs`,
one entry of a `#[cfg(test)] use super::{ ... }` statement whose comment block
said in words that the names were re-exported for the controls.
It existed so the control file named for `removal_progress_file.rs` could
reach a type that lives in the sibling module,
and its own sibling control file already reached that type where it is defined,
at line 79 of `the_detached_child_tests.rs`.

## The cut

The whole test-only `use` in that direction went,
and `removal_progress_file_tests.rs` names the defining module now:

```text
use crate::worktree_clone_forced_removal::the_progress_file_reads::ProgressReading;
```

No name moved.
`ProgressReading` is defined,
documented,
owned and published where it was,
so nothing of the library's published surface changed,
and `src/native/source_guard/items_nameable_from_outside_release.txt` keeps every line it held.
The list moved with its folder too.
Its rows are module paths,
so the move changed no row of it,
and the file stands at `src/source_guard` from `9741d0e94d` on.
No file was added and no placement row changed.
No `pub use`,
`pub(crate) use` or `pub(super) use` was added:
the line removed was a private,
test-only `use`,
and the use left behind names the module that defines the item.

The cut is `d80debc756`.

## What the command reads after the cut

On the branch after `origin/main` was merged into it,
the command reads 11 loops between files holding 101 release files,
prints no loop holding either file,
and prints no loop it did not print before.
The loop that went is exactly the pair above.
The uses between the two files fall from three to two,
and both directions of a loop are gone with it:
the reads file still uses the progress file,
and the progress file uses the reads file no more.

The comparison a reader can repeat was made on one base:
main's tip `375d0df16f` read through the command's `--repository` option,
and the branch's `3f8f9e1dab`,
its tip after its last merge of `main`.
Both read one loop between target folders and one loop between groups,
and both read 105 pairs of target folders that use each other,
so the only difference between the two arms is the loop above.
The 121 pairs of the round's first reading at `e843becc3f` became 105 on `main` by that tip,
because the round that writes placement rows changed that data,
and no file of this round is part of that move.

## What was checked, and on which tree

- The package's check,
  its clippy and its tests ran on a rented machine,
  never on the workstation.
- `native:rented:check` and `native:rented:clippy` ended zero on `d80debc756`,
  and again on `c8c7ac4a39`.
- The whole library target,
  `native:rented:test` with `--no-fail-fast`,
  ran 12,578 tests on `d80debc756`,
  and 12,585 on `c8c7ac4a39`,
  all of them passing,
  with 61 skipped.
  No `.rs` file differs between `c8c7ac4a39` and the tip
  (`git diff --stat c8c7ac4a39..3f8f9e1dab -- '*.rs'` prints nothing),
  so that run is the run of the tip's own Rust.
- The module of the control file beside the changed file,
  `worktree_clone_forced_removal::removal_progress_file::tests`,
  ran its 10 controls and passed all 10 on `4a3424af7c`,
  whose Rust is the tip's,
  the tip after its last merge of `main`.
- The whole source guard module,
  `source_guard::`,
  ran 290 controls and passed all 290 on that same tip.
- The whole executable target,
  `native:rented:test:binary` with `--no-fail-fast`,
  ran 1,557 tests and passed 1,552 on `c8c7ac4a39`.
  Four of its five reds are controls the coordinating session names on `main`:
  `fault_trace::a_service_killed_at_each_pwrite64_leaves_a_recoverable_repository`
  and three of `service_pruned`.
  The fifth is a budget control that passes alone in its own module,
  and in a whole run on main's tip.
- The format check,
  `mise run //package/git-policy/cli:format:rust -- --check`,
  exits 0 and rewrites nothing.

What the two changed files cost:
`removal_progress_file.rs` lost five lines and gained four,
and its control file lost one line and gained six.

## What this page does not prove

- The cut rests on the command's own reading of `uses`,
  not on a compiler.
  That the re-export was only ever a control's path is argued from the text of the two files,
  and from the sibling control file's own import;
  the crate's tests are what hold the two files' behaviour.
- This page states what one round ran.
  Nobody builds the tree `main` holds after the branch is merged,
  and the counts above are the round's own calls on its own trees.
