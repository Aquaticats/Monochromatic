# Step 7's policy folder split needs 30 more allow-list lines than it empties

Unapproved and non-final.
A round measured the move the layout plan asks for at step 7 for one source folder,
`package/git-policy/cli/src/native/policy/`,
applied it whole,
and found that landing it means adding about 30 lines to the allow list,
`package/git-policy/cli/layout-allow-list/folder-rule.txt`,
where the owner's decision lets a round add none.
So the round built nothing and names here what it measured and what closes the move.
The owner declares completion.

## What the plan asks, and the state on `main`

The move is step 7 of [`cli-git-source-layout-target-tree.md`](cli-git-source-layout-target-tree.md),
lines 6982 to 6992:
"Group the files into the target folders of the same package",
as `src/<group>/<folder>/<file>.rs` under the owner's one level of groups,
"and `src/<crate>/<folder>/<file>.rs` for the eight libraries while they still live inside it".
The folders of one source folder are its line at lines 886 to 892.
The files are the 31 rows of
[`cli-git-source-layout-target-tree-files.md`](cli-git-source-layout-target-tree-files.md),
each beginning `<- src/native/policy/`.
The group of each target folder is `after_adopted_crates.program_groups.groups` of
[`cli-git-source-layout-groups.json`](cli-git-source-layout-groups.json).

Read at `87af40364c` (2026-12-07T18:26:21-05:00),
with every path under `package/git-policy/cli/`:

- `src/native/policy/` holds 95 `.rs` files:
  57 production files,
  which are `mod.rs` and 56 modules,
  and 38 `_tests.rs` sidecars,
  beside one data folder,
  `name_description_agreement/verdict-per-name.tsv`.
  `src/native/` holds 67 source folders,
  and none of step 7's target folders stands yet.
- The six targets are `the_built_in_policies` with 15 rows,
  `running_policies_and_settling_their_corrections` with 10,
  `the_list_of_checks_every_commit_runs` with 3,
  `putting_corrected_files_into_the_private_index` with 1,
  `the_words_meant_for_this_wrapper` with 1,
  and the library `safe-file-saving` with 1.
- The plan's second rule,
  lines 777 to 779,
  places 14 more modules by their longest prefix:
  ten beside `policy_final_newline`,
  `policy_forbidden_strings` and `policy_linked_worktree` in `the_built_in_policies`,
  two beside `policy_content` and `policy_events` in `running_policies_and_settling_their_corrections`,
  and two beside `direct_fix_install` in `putting_corrected_files_into_the_private_index`.
- Eleven production modules have no recorded target:
  `name_description_characters`,
  `name_description_markers`,
  `name_description_namespace`,
  `name_description_refusal`,
  `name_description_thresholds`,
  `name_description_verdict`,
  `name_description_words`,
  `policy_name_description`,
  `the_answers_a_policy_gives`,
  `policy_test_support` and `policy_test_support_answers`.
- The three group folders step 7 opens are `running_every_check_in_order/` at lines 2873 to 2892,
  `reading_what_a_commit_would_save/` at line 2763,
  and `understanding_the_git_command_you_typed/` at line 2648,
  each holding the child folders its own entry lists.

## What the round applied

The round moved all 95 files into the six target folders.
It renamed the 16 sidecars whose subject a row renames.
It rewrote the 659 `crate::policy::` paths in 241 files of the tree.
It rewrote the 214 `policy::` lines of the list beside the guard,
`src/native/source_guard/items_nameable_from_outside_release.txt`.
It wrote each child's `uses/` links from its code,
and each group's summary from its children.
It wrote six child indexes and four group indexes.
It updated `SPEC.md` on 8 lines,
`README.md` on 1,
`Cargo.toml` on 1,
`bin/native-planted-controls-landing.ts` on 2,
`src/native/source_guard/test_waits_not_yet_bounded.txt` on 2,
and the agreement table's reader in `package/oxlint-plugin/`.
The applied tree is a patch a reader can replay against `87af40364c`,
and it was measured rather than committed.

## What the allow list does under the split

The list may only shrink
([`../decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`](../decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md),
line 20:
"The loops and mutual uses that exist today go on an allow-list that may only shrink").
The session's answer of 2026-12-07 reads that as "a round deletes the lines its change empties and adds none".

Measured in the worktree,
with `mise run //package/git-policy/cli:lint:monochromatic-lint` before and after:

- `folder-rule.txt` holds 952 lines at the base,
  70 of them naming `src/native/policy`,
  which are 33 `missing-link`,
  36 `uses` and 1 `names-group`.
- The split empties all 70:
  no use,
  link or group they record survives the move,
  because the folder they name no longer stands.
- The split needs 100 lines in their place.
  Ninety-five are the ones the lint demands once the 70 are deleted,
  and five record the loop the move's own `candidate` and `commit` ends make.
  The file ends at 982 lines,
  30 more than the base.
- One line becomes several because of the fan-out.
  A consumer folder outside the split reaches 1 to 6 of the new folders,
  and 42 pairs of a consumer folder and a new folder exist in all.
  `commit` reaches 6 of them,
  `candidate`,
  `dependent_version` and `invocation` 4 each,
  `landing` 3,
  and six folders 2.
  On the base,
  each of those consumers owes the one folder `policy` a single line.

## What the split leaves the lint printing

`main` prints 37 `rust/folder-uses-links` findings that no line records,
read at `87af40364c`:

- 36 are the use one folder makes of another inside a loop the list tolerates,
  which the linter keys with nothing,
  so no line may record one
  (`package/linter/monochromatic-lint/src/layout_folder_links_tolerated_uses.rs`,
  whose `use_joining_a_tolerated_loop` writes `key: String::new()`).
- One is a loop of two folders,
  `worktree_clone_mount_handler` and `worktree_clone_shutdown_unmount_pass`.

With the move applied and the allow list re-keyed as above,
3 findings stand:

- the same `worktree_clone_mount_handler` loop,
  which this round did not touch;
- a loop between `commit` and the new folders,
  because `commit/commit_convergence.rs` line 27 names `putting_corrected_files_into_the_private_index`,
  and the new folders name `commit` back at `content_offered_to_policies.rs` line 396;
- the same loop read over entries rather than folders.

So the move turns 36 unrecorded uses into two loops and one entry reading.
Tolerating such a loop needs every one of its edges recorded,
and 18 of those edges have no line yet.
Recording them would put the file at about 1,000 lines,
48 more than the base,
and would leave `main` with 2 findings instead of 37.

## What closes it

Allow the lines the fan-out needs.
Pros:
the split lands now,
the 36 unrecorded uses of the old folder leave with it,
and the two new loops are named rather than hidden.
Cons:
it amends "may only shrink" from the count of lines to the count of loops,
because the loops do not grow while 30 tolerated uses join the list.
Cost:
`folder-rule.txt` goes from 952 to 982 lines,
or to about 1,000 once the last loop is recorded,
and the owner's decision takes a new section saying so.

Write the consumer folders' `uses/` links instead of lines.
Pros:
no line is added at all.
Cons:
the decision of 2026-11-25 says a folder's links are written when its uses stop looping
([`../decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`](../decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md),
"What it costs"),
and every consumer of the old folder sits inside the crate's one big loop today.
Cost:
nothing now,
because the state cannot be reached before the loop breaks,
so this way is not available to a step-7 round.

Break the crate's big loop first.
Pros:
it is the rule's own cure,
and the 36 unrecorded uses and both new loops go with it.
Cons:
the 2026-11-25 measurement put 29 of the crate's 55 folders in one strongly connected set,
with 97 pairs using each other,
so it is a larger effort than the rest of step 7.
Cost:
step 7 waits for it,
and every source folder moved before it meets the same fan-out.

Ranking:
allow the lines,
then break the loop first,
then write the links.
Allowing the lines is the only way that lands step 7 under today's tree.
Breaking the loop removes the state but pauses step 7 behind a much larger round.
Writing the links is not reachable at all while the loop stands.

## What the round ran, and what it did not

The crate's check ran on a rented machine at the base and ended 0.
The layout lint ran on this workstation at the base,
and once with the move applied.
Both logs are the evidence this page's numbers come from.
The applied move was then reverted,
so the tree this page is committed from holds `main`'s Rust unchanged.

The two controls a landing round needs stand in the tree as ledgers.
The source guard's ledger tolerates the folder and the allow-list lines that name it,
and the registry's own control reads the same ledger for the loop it still makes.
Each control is red the moment its ledger stops naming what the tree holds,
which is the run that lands the move,
and the evidence of that is the empty-ledger run the round kept.
A round that lands the move deletes the ledger's lines in its first commit.

## Corrections this page owes the round's brief

- The brief says the allow list holds 952 lines,
  70 of them naming `src/native/policy`,
  and 14 naming `src/native/dependent_version`.
  That holds at `87af40364c`.
- The brief says `main` prints the findings that the handover's list records.
  That list was read at `b9761aef43` and holds 46 bullets,
  of which 27 still name a file and a line the lint prints at `87af40364c`,
  while 10 findings the lint prints now are in no bullet.
  The list needs a pass of its own.
- The brief's 11 modules without a target hold.
  The plan's third rule at line 780 gives them the source folder's line,
  which names no file of theirs,
  so a round places them by what they serve.
