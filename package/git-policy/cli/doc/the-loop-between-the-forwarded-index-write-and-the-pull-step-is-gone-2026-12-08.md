# The loop between the forwarded index write and the pull step is gone

Unapproved and non-final:
the owner declares completion.

This page records one round of the untangling of the loops between files that
`mise run //package/git-policy/cli:split:loops` prints,
the one the planning page calls a loop between files and `AGENTS.md` rule `LYF` forbids.
The plan that sizes the untangling stands in `doc/planning/cli-git-source-layout-target-tree.md`,
in the sections "Round 9's real size" and "The untangling's first wave".
The round ran on branch `refactor/git-policy-cli-the-four-file-loop-between-the-forwarded-index-write-and-the-pull-step-is-gone`.

## The loop it cut

At `main`'s `6e6aee414c` the command printed this loop as 4 files and 9 uses:

- `native/invocation/action.rs`
- `native/lock/index_writer_forward.rs`
- `native/merge/merge_second_pass_worktree_watch.rs`
- `native/merge/pull_isolation.rs`

Its 9 uses,
each from the file that writes it to the file that defines it:

- `CoordinatedForward` and `CoordinatedRun`,
  both defined in `native/lock/index_writer_forward.rs`,
  written by `native/invocation/action.rs`,
  `native/merge/merge_second_pass_worktree_watch.rs`,
  `native/merge/pull_isolation.rs`,
  `native/invocation/entry_forward_action_planning.rs`,
  `native/lock/index_writer_forward_after_the_run.rs` and `native/lock/index_writer_forward_step.rs`;
- `PullStep` and `pull_step`,
  both defined in `native/merge/pull_isolation.rs`,
  written by `native/lock/index_writer_forward.rs` where a coordinated forward whose word is `pull` asks what to do;
- `REJECTED_EXIT_CODE`,
  `Watch` and `watch_before`,
  which the cut keeps.

## What the round changed

`CoordinatedForward` and `CoordinatedRun` moved out of `index_writer_forward.rs`
into the new file `native/lock/index_writer_forward_run_types.rs`,
which imports none of the four files.
The file that runs a command keeps its own `BeforeTheSecondPass`,
`run_coordinated_forward`,
`from_forwarded`,
`failed_with` and `swept_after_a_merge`.

`CoordinatedRun` had to go with `CoordinatedForward`.
`pull_isolation.rs` builds a `PullStep::Ended(CoordinatedRun)`,
so a file that read only `CoordinatedForward` from the new home would still name `index_writer_forward.rs`,
and a loop of two files would have stood where this one did.

A move of `PullStep` and `pull_step` was weighed and not made:
with both records out of `index_writer_forward.rs`,
the four files use each other in no loop,
so the pull's decision needs no new file and no new placement row.
`mise run //package/git-policy/cli:split:loops` on the round's tip prints this loop gone,
prints no loop holding any of the four files,
and prints no loop that `main`'s own reading does not hold.

## The reading after the level `native/` left the crate's sources

Read on 2026-12-08,
after `main`'s `59ee32d372` was merged (the level left in `9741d0e94d`):

- on this round's own tip,
  `mise run //package/git-policy/cli:split:loops` prints
  `loops between files: 3 of two or more, holding 13 of the 2576 release files`,
  and the 4-file loop above is not among them;
- on `main` at `59ee32d372` it prints `4 of two or more, holding 17 of the 2575 release files`,
  and the loop it holds that this round's tip does not is exactly
  `4 files and 9 uses; invocation/action.rs, lock/index_writer_forward.rs,
  merge/merge_second_pass_worktree_watch.rs, merge/pull_isolation.rs`;
- no loop appears on this round's tip that `main` does not hold;
  the loop between target folders stands at 1
  and the loop between groups at 1 on both;
- 105 pairs of target folders use each other on both,
  and the one pair whose word changes is
  `cli/merging_without_touching_your_files` with `cli/rerunning_a_merge_word_by_word`,
  which 27 pairs end by a change of code on this round's tip against 28 on `main`
  and 78 by a placement row against 77:
  its change of code was this loop,
  so what ends it now is a row;
- the command reads one more source file on this round's tip than on `main`,
  which is the new module.

`mise run //package/git-policy/cli:split:left` reads `thirteen rounds: 4 read done, 9 not done` on both,
line for line,
but for the count of files each round reads,
which is one higher on this round's tip
because of that same new module.

## What a reader can check

The list of published names moved with the names:
the nine lines that began `lock::index_writer_forward ` begin `lock::index_writer_forward_run_types `,
and no other line of the list changed,
which is `src/native/source_guard/items_nameable_from_outside_release.txt`,
and which stands at `src/source_guard/items_nameable_from_outside_release.txt` since the level `native/` left
the crate's sources on 2026-12-08 (`9741d0e94d`),
so `source_guard::nothing_becomes_nameable_from_outside_tests` reads the surface and the list in agreement.
Without those nine lines the control fails by name,
once for each name published and not listed and once for each line listing nothing published,
which is what the round's own log keeps.

The new file has its row under `after_the_reformat.placements` of the planning data,
which is `doc/planning/cli-git-source-layout-groups.json`,
beside the row of the file it was split from,
so the tool that moves folders places it with the file it came out of.

The folder `src/native/lock` lists its files in the order in which each may use the ones before it,
and since the level `native/` left the crate's sources on 2026-12-08 (`9741d0e94d`) that folder is `src/lock`,
and `mod.rs` names the new file before the file that uses it,
which the repository linter reads (`rust/file-order-in-folder`).
