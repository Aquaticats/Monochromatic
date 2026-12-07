# The states issue 6383 leaves free, and what this round mended

Written 2026-12-02 from the round on issue 6383,
whose base was `0cbbc41348`.
This page is the round's durable record;
its full report,
with every log and measurement,
sits in the run's kept folder,
which expires.

## What was mended

Three of the states the survey of 2026-12-02 marks `ROUND` were mended,
each with one control committed red before its change.

- R1,
  an entry Git did not put there.
  A forced form now refuses an untracked file at a path the tree it writes tracks,
  and the path a forced `git mv` or `git checkout-index` writes that holds such an entry.
  The tree questions come from `restore_source`,
  `read_tree_discard` and `target_tree`;
  the path questions from `checkout_index_written_paths` and `move_written_paths`;
  the reading is `repository_facts_entries_in_the_way.rs`;
  the refusal is `policy_linked_worktree_entries_in_the_way_refusal.rs`,
  which records one audit line and names the entries and the opt-out.
  Control:
  `discard::a_forced_form_never_writes_over_an_entry_git_did_not_put_there`.
- R3,
  a clean whose dry run failed.
  Only the one region Git refuses itself is read as Git's refusal:
  `-x` written with `-X`,
  which Git answers `fatal: options '-x' and '-X' cannot be used together`,
  measured with Git 2.56.1.
  Every other failed dry run stops the clean,
  because a nested repository can stand behind it.
  Control:
  `policy::policy_checks::tests::a_clean_whose_dry_run_failed_is_refused_rather_than_run_as_git_refusal`.
  The flag that tells the two apart is `CleanRegion::both_ignored_modes`.
- R4,
  a bare nested repository.
  The walk that finds the repositories a clean would delete now also reads the three entries
  Git's own `is_git_directory` asks about:
  `HEAD` naming a ref or an object,
  and `objects` and `refs` directories.
  Control:
  `command::command_clean_nested_repositories::tests::a_bare_repository_below_a_removed_directory_is_found`.

## What stands unchanged, and where the record decides it

- R8,
  a `!` shell alias.
  `main` still reads the one plain `git` command inside such an alias,
  and refuses it where the direct spelling is refused.
  The record of 2026-11-15 says "forward (Recommended)" for the discarding guard,
  and the same reading also carries the bound-slot refusals an owner's answer of 2026-11-26 keeps.
  The round leaves it for the owner rather than remove both.
- R9,
  a forced clean that takes a nested repository.
  `main` moves the repository below the clone's lost-and-found folder,
  where the record of 2026-11-15 says "Delete and log (Recommended)".
  The move also serves the clone route's preflight,
  so removing it is a wider decision than this issue.

## What is open

R2,
R6 and R12 were open when this page was written,
and each one's remaining work is named in the round's report;
the sections after this one name the rounds that mended them.
No whole-library run and no container gate ran;
the round ran the modules it touched on a rented machine,
`1457 tests run: 1457 passed`,
and its check and Clippy exited 0.

## What a later round mended, not this one

Written 2026-12-04 by the round on states R5 and R7 of this page.
UNAPPROVED AND NON-FINAL:
the owner declares completion.
The two states this page left open are mended on the branch that writes this section,
and this page's own round measured neither.

- R5,
  a clean started below the worktree top.
  The names a clean's dry run prints are now resolved against the directory the clean runs in,
  which is where Git printed them,
  so a nested repository below that directory is found before Git deletes it.
  Control:
  `discard::a_clean_typed_below_the_top_finds_the_nested_repository_it_deletes`,
  with `command::command_clean_nested_repositories::tests::a_name_printed_below_the_top_is_read_from_where_it_was_printed`.
- R7,
  a tree Git reaches only by its own guess.
  A word `git ls-tree` does not list is no longer read as `HEAD`'s tree:
  it is a `fact-unavailable` finding that names the word,
  Git's own line about it and the opt-out,
  and a word that names an entry of the worktree keeps the reading this page's round gave it.
  Control:
  `discard::a_forced_form_of_a_name_a_remote_tracking_ref_holds_keeps_the_ignored_file_its_tree_tracks`,
  with `discard::a_checkout_of_a_path_still_runs_where_the_guard_reads_head_s_tree_for_it`.

## What a third later round mended, R2 and R6

Written 2026-12-04 by the round on states R2 and R6 of this page.
UNAPPROVED AND NON-FINAL:
the owner declares completion.
Both states are mended on the branch that writes this section,
and this page's own round measured neither.

- R2,
  an edit an index mark hides.
  The guard now compares,
  itself,
  every tracked entry whose index mark hides it from `git status`,
  hashing the worktree file the way Git hashes it when it fills the index,
  so the bytes decide and a modification time put back proves nothing.
  It asks only the forms Git writes such an entry over,
  measured with Git 2.56.1:
  `git reset --hard`,
  `git checkout -f`,
  `git checkout -- <path>`,
  `git switch --discard-changes`,
  `git restore`,
  `git read-tree -u`,
  `git checkout-index -f` in the worktree,
  `git rm -f` and `git mv -f` write an `assume-unchanged` entry,
  and only `--ignore-skip-worktree-bits` spells write a `skip-worktree` one.
  The reading is `repo_read/repository_facts_the_marks_the_index_hides.rs`,
  the forms are decided in `command/rule_worktree_the_marks_the_index_hides.rs`,
  and the refusal is `policy/policy_linked_worktree_work_the_status_cannot_name.rs`,
  which records one audit line and names the paths,
  the mark and the opt-out.
  Control:
  `discard::a_form_never_writes_over_an_edit_the_index_mark_hides`.
- R6,
  a submodule's own tracked work a recursive form replaces.
  The guard now asks each submodule it would move,
  in that submodule's own repository,
  for the tracked changes alone,
  and refuses naming each submodule and the paths its own status lists.
  Untracked and ignored files inside a submodule are left where they are by such a form,
  so they are not asked about,
  and a region that spells no `--recurse-submodules` is answered by `submodule.recurse`,
  which Git honours for all five forms.
  The reading is `repo_read/repository_facts_submodules_with_changes.rs`,
  the forms are decided in `command/rule_submodules_a_form_recurses_into.rs`,
  and the refusal is the same one R2 uses.
  Control:
  `discard::a_recursive_form_never_replaces_a_submodules_own_tracked_edit`.

The states this page's own round left open are named here by the survey's own words:
R8,
"Every `!` shell alias is forwarded as it is and judged by nothing";
R9,
"A forced clean deletes the nested repository and logs it,
keeping no copy";
and R12,
"A mistyped word is never corrected into a discarding form",
which the round of 2026-12-03 mended:
`33cf2f3438` forwards such a word with Git's autocorrection switched off,
and that round's page is `doc/a-mistyped-word-never-runs-a-guessed-command-2026-12-03.md`.

What the policy does with a repository a clean finds is unchanged:
`main` moves it aside,
which is state R9 and not R8 or R12.

## The six sentences

The sentences the survey asks for sit where their subjects are:

- a force read by its first spelling,
  a first positional word read as a tree,
  and the two file-system reads with no ceiling,
  under "Discarding commands" in `README.md`;
- the ignored-files transform running before the opt-out is read,
  under "Wrapper-only options" in `README.md`;
- a region no table can read going to Git unguarded,
  in `SPEC.md`,
  under "Command facts and classification";
- no scan over the guard's own files,
  in `SPEC.md`,
  under "What never discarding a person's data means".
