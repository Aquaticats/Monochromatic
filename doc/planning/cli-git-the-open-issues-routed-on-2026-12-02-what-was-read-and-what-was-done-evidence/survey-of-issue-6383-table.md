# What the two unmerged discarding-guard branches do that `main` does not

Unapproved and non-final:
a read-only survey for issue 6383,
written by an agent on 2026-12-02.
The owner declares completion.
Nothing was built,
run from source,
or changed:
every verdict rests on reading the code,
the controls,
and the repository's records,
and each claim names which.
`main` here is the worktree's copy at `4a34cde743`.
`origin/main` has since advanced (`c0191d8a0f` when this was last checked):
every source file this table cites is byte-identical in the two (`git diff --quiet HEAD origin/main -- <each>`),
and the package's `README.md` moved by ten lines without changing the sentences cited,
so the four `README.md` line numbers here are `origin/main`'s and the source line numbers are both.

Two branches are cited by their number throughout:

- branch 1 is `origin/fix/git-policy-cli-discarding-guard-reads-a-command-line-and-a-path-as-git-does`,
  tip `54733be64c`,
  107 commits ahead of `main`.
- branch 2 is `origin/fix/git-policy-cli-discarding-guard-refuses-nothing-git-runs-safely-and-a-failed-question-is-never-a-no`,
  tip `be13e799eb`,
  115 ahead.
  Branch 1 is an ancestor of branch 2 (`git merge-base --is-ancestor`,
  exit 0;
  `git log origin/branch1..origin/branch2` = 71 commits,
  the reverse 0).

The 191 test names no file of `main` holds (the list this round was given) all resolve on branch 2 (`git grep -n 'fn <name>' origin/branch2 -- package/git-policy/cli/src`,
191 of 191);
188 of them are on branch 1 as well.
The three branch 2 alone holds are:

- `a_word_git_refuses_as_no_commit_is_left_to_git`,
- `a_word_that_names_no_commit_writes_no_path_through_a_whole_tree_form`,
- the fixture `repository_with_a_branch_whose_tree_has_a_file`.

## The count of states by verdict

Twenty-four state rows,
filed from the 167 of those 191 names that name a state.
The other 24 name a fixture or a helper rather than a state,
and `keep/groups.ts` files each of them under `X_fixtures` (for example `worktree_with_a_nested_repository`,
`refused_by_letter_or_guard` and `logged_nested_repositories_line`),
so the 191 names of `keep/branch-test-names.txt` are each in exactly one group:

- `KEPT` (main covers it today):
  8 rows,
  holding 54 tests.
- `ROUND` (main loses work,
  or a branch state a recorded decision requires is missing):
  10 rows,
  holding 88 tests.
- `SENTENCE` (nothing is lost,
  and no record shows a real run meeting it):
  6 rows,
  holding 25 tests.

The three counts are read from this file's own state headings,
which alone begin with a `K` or an `R` and a number:
`rg --count '^### [KR][0-9]+.*\| KEPT$' keep/table.md` (8),
`rg --count '^### [KR][0-9]+.*\| ROUND$' keep/table.md` (10),
`rg --count '^### [KR][0-9]+.*\| SENTENCE$' keep/table.md` (6),
and `rg -c '^### [KR][0-9]+' keep/table.md` (24).
Step 1's three headings begin `1a`,
`1b` and `1c`,
so none of these counts sees them.

Measured by this round's own files `keep/groups.ts` and `keep/branch-test-names.txt`,
which prints `listed 191 assigned 191`,
an empty `missing` and an empty `duplicated`,
and these counts (`node keep/groups.ts`,
whose source and input are kept there so a reader can re-run the count):

```text
K1_grammar 37            R1_entry_in_the_way 24     R9_clean_delete_and_log 6
K2_caller_directory 2    R2_hidden_edits 17         R10_repeated_spellings 6
K3_ignored_tracked 3     R3_failed_dry_run 6        R11_unreadable_option 2
K4_printed_name 2        R4_bare_repository 11      R12_revision_words 4
K5_aliases 2             R5_subdirectory_clean 5    R13_opt_out 1
K6_clean_allowed 6       R6_submodules 1            R14_ceilings 7
K7_links 2               R7_tree_and_guess 11       R15_source_scans 6
                         R8_shell_alias 6           X_fixtures 24
```

## Step 1: the three things, read on `main` as it stands

What `main` promises in its own words,
before any state is judged:
`package/git-policy/cli/README.md:4355` says `linked-worktree-only` rejects a command form that can overwrite or delete uncommitted work by itself,
and `:4360` narrows a linked worktree to a worktree that "holds uncommitted tracked changes",
with a clean's untracked files counted beside them (`:4361` to `:4362`).
Everything outside that scope is a documented limit of `main`,
which is why the states in step 2 have no control here:
the code does what its README says.

### 1a: A command line is read as Git reads them | KEPT

The grammar is one parser and one table per command:

- `package/git-policy/cli/src/native/command/command_options.rs:117` `parse_options` reads every token once,
  consumes an option's value (attached or separated),
  stops its option scan at the first `--`,
  records the tokens after it as paths,
  and refuses a suffix that matches no row.
- The per-command tables are `command_checkout_table.rs` (`CHECKOUT_TABLE`,
  `SWITCH_TABLE`),
  `command_discard.rs:398` (`READ_TREE_TABLE`),
  `command_reset.rs` (`RESET_TABLE`),
  `command_clean.rs` (`CLEAN_TABLE`),
  `command_stash.rs`.
- Abbreviations and clusters:
  `command_discard.rs:244` `spells_long` (a prefix of at least a minimum length) and `:266` `has_short` (a cluster such as `-rf`).
- `--` and what follows it:
  `command_discard.rs:214` `options_of` reads nothing after the first `--` as an option,
  and `checkout_discard` treats a `--` boundary as "overwrites".
- `-C` and every other global option:
  `invocation/global_arguments.rs` splits the prefix from the subcommand,
  and every repository fact is asked with that prefix (`repo_read/repository_facts.rs:200` `dirty_query_arguments(self.global_prefix.as_slice(), scope)`),
  so a query runs where Git will run.
- Aliases:
  an ordinary alias is decided on its expansion (`invocation/guarded_forwarded_command.rs:235` to `:245`),
  which is what branch 2 also asserts in `an_alias_and_a_builtin_are_decided_on_the_words_git_receives`.
- A path through a link:
  links are not followed where Git would not follow one (`command/command_clean_nested_repositories.rs:227` reads `.git` with `symlink_metadata`,
  and `:246` skips a non-directory entry),
  asserted by main's `command_clean_nested_repositories_tests.rs` `a_link_to_a_repository_is_not_a_repository_the_clean_deletes`.

Controls on `main`,
with their assertions:

- `command/command_discard_tests.rs:142` `force_in_any_spelling_overwrites` asserts each spelling,
  including that a value after `--` is a path:
  `(vec!["--", "-f"], Discard::Harmless)`.
- `command/command_discard_tests.rs:281` `real_git_accepts_the_shortest_abbreviations` runs real Git on the same spellings and asserts `!stderr.contains("unknown option")`.
- `command/command_discard_tests.rs:349` `an_option_value_is_not_a_restore_flag` asserts `(vec!["--source", "-W", "--staged", "--", "f"], true)`,
  a value that looks like a flag.
- `invocation/forwarded_command_tests.rs` and `invocation/guarded_forwarded_command_tests.rs` hold the alias readings;
  `invocation/global_arguments_tests.rs` the global-option readings.

Two of the things the issue's clause names are not in this row,
because `main` gets them wrong:

- a path that differs by case:
  neither `main` nor either branch has a control or a code path for it (`rg -i 'ignorecase|ignore-case|case-insensitive'` over `package/git-policy/cli/src` finds nothing,
  and over branch 2's sources nothing either).
  Both sides read paths as the exact bytes Git printed,
  which is right on a case-sensitive filesystem and untested on a case-insensitive one.
  No verdict is reachable by reading;
  what would settle it is one control on a case-insensitive filesystem,
  and neither branch has it.
- a revision read as Git resolves it:
  rows `R7` and `R13`.

The eight rows of step 2 marked `KEPT` are this clause's evidence,
and they are listed there with their tests.

### 1b: Nothing Git runs safely is refused | NONE

`main` refuses commands Git runs,
in five separate ways,
and none of them loses work:

- a force written twice,
  the second negated:
  `main`'s forced-form reading scans tokens and never consults a table (`command_discard.rs:367` `force_discard`),
  so `git rm -f --no-force <path>` is read as a forced removal (row `R10`).
- a forced move into an existing directory:
  `main` reads the form as overwriting whatever stands at the destination (`command_discard.rs:367` read for `mv` at `rule_linked_worktree.rs:515`),
  so a safe `git mv -f a.txt dir` is refused while the worktree is dirty (the first half of the test filed under `R1`,
  whose second half is that same move over an untracked file).
- a word Git refuses itself,
  in front of a whole-tree form:
  `revision_before_paths` (`command_discard.rs:113`) hands the word to `ls-tree`,
  which peels `other^{tree}`,
  so `main` refuses `git checkout -f other^{tree}` over a file the tree holds while Git refuses the command and writes nothing (row `R13`).
- the guard's own opt-out:
  the ignored-files transform adds `--no-overwrite-ignore` before any policy runs and is not skipped by `--no-enforce-worktree` (`policy/policy_transforms.rs:313` `keep_ignored_files(after_status.as_slice())`,
  then `:320` `if worktree_escaped`),
  so the remedy a refusal prints is refused by Git (row `R14`).
- a `!` shell alias:
  `main` decides about the nested `git` command it reads out of the alias value (`invocation/guarded_forwarded_command.rs:188` to `:211`),
  which the owner answered on 2026-11-15 is not to be judged (row `R8`).

A sixth:
the index-file question answered by a lookup that failed is read as "the index is present" (`command/rule_worktree_dirty.rs:504` to `:519`,
which returns `false` on any error),
so a `git clone --no-checkout` worktree on a mount that stopped answering is refused where Git runs.
That is inside row `R15`.

### 1c: A question the guard asks that fails is never read as "nothing would be discarded" | NONE

`main` asks eleven questions.
Seven of them stop the command when their answer fails,
two are read as an answer (4's inner reader and 6,
and both lose work),
one is a file-system read with no ceiling,
one loses nothing because Git then runs what the alias says,
and one is not asked at all.
The two that are read as an answer are the loss.

The questions and what `main` does when each fails:

1.  Where the command runs,
    and which repository it is in (`facts.location()`).
    Failure:
    `policy/policy_linked_worktree.rs:171` `fact_unavailable` gives `PolicyOutcome::Failed { code: ContentUnavailable }`,
    and the engine ends that stage as `StageEnd::Failed` (`policy/policy_engine.rs:501`),
    whose exit code is `ENGINE_FAILURE_EXIT_CODE` (`:619`).
    Refused;
    nothing runs.
2.  Is the worktree dirty (`git status --porcelain=v1 --untracked-files=no|normal`,
    `repo_read/repository_facts.rs:196` to `:203`,
    read by `command/rule_worktree_dirty.rs:462` `dirty_from_output`).
    Failure:
    the message `format!("Git could not read the worktree status: {detail}")` (`rule_worktree_dirty.rs:470`),
    then `policy_linked_worktree.rs:404` `fact_unavailable`.
    Refused.
    Control:
    `policy/policy_checks_tests.rs:1062` `an_unreadable_status_is_reported` asserts `PolicyOutcome::Failed` carrying `code: EngineFailureCode::ContentUnavailable`.
3.  Does the repository hold a stash (`repo_read/repository_facts.rs:205`,
    read by `command/rule_repository_stash.rs:66` `stash_from_output`).
    Failure:
    any exit but 0 and 1,
    or no exit status,
    gives `format!("Git could not read the repository stash: {detail}")` (`:79`),
    then `fact_unavailable`.
4.  Which ignored files the tree a forced form writes also tracks (`repo_read/repository_facts_ignored_files.rs:98`).
    Failure:
    the outer answer is an `Err` for a tree Git could not read (`:112`),
    which `policy_linked_worktree.rs:370` turns into `fact_unavailable`;
    **but** the inner reader maps every nonzero `ls-tree` to "no such revision" (`:77` to `:79`:
    `if !output.success {` and then `return Ok(None);`),
    and the caller then asks `HEAD`'s tree instead (`:109`).
    So a tree Git knows and cannot list,
    a read a signal ended,
    and a name Git could not resolve are one answer,
    and the guard measures `HEAD`'s tree while Git writes another tree.
    Row `R7`;
    this is a loss.
5.  Does the Git directory have an index file (`command/rule_worktree_dirty.rs:504` `index_file_is_absent`,
    a plain `symlink_metadata`).
    Failure:
    any error but `NotFound` answers `false` ("the index is present"),
    and there is no ceiling,
    so a stalled mount holds the process in the kernel.
    `false` makes the guard ask the status,
    which in the initial-checkout state calls every committed file a staged deletion,
    so the answer is a refusal,
    not a loss.
    Row `R15`.
6.  What a `git clean` would delete (`command/command_clean_nested_repositories.rs:71` `dry_run_lines_from_answer`).
    Failure with no exit status:
    the message `Git never answered {what}: the read ended without an exit status, so the clean was not judged` (`:79`),
    which `policy/policy_linked_worktree_nested_repositories.rs:203` turns into a refusal and `command/rule_clean_interactive_nested_repositories.rs:153` into a stop.
    Failure **with** an exit status:
    the message `dry_run_lines_from_answer` builds at `:89`,
    `Git could not read {what}: {detail}`,
    whose text begins with the constant `UNREADABLE_CLEAN_DELETION` (`command/command_clean.rs:65`),
    and the caller reads exactly that prefix as Git's own refusal of the clean:
    `policy_linked_worktree_nested_repositories.rs:188` to `:190` (`Err(message) if message.starts_with(UNREADABLE_CLEAN_DELETION) => return NestedRepositories::Nothing`).
    Row `R3`;
    this is a loss,
    and `main`'s own control asserts the reading:
    `policy/policy_checks_tests.rs:1262` `a_clean_with_a_second_force_asks_what_git_would_delete` feeds that message and asserts `assert_eq!(refused_outcome, clean(), "{refused_questions:?}")`.
7.  Which paths a clean's own `-e`/`--exclude` patterns add (`policy/policy_linked_worktree_work_a_form_would_discard.rs:76`).
    Failure:
    `?` on both dry runs (`:86`,
    `:97`),
    so an `Err` reaches `fact_unavailable` through `policy_linked_worktree.rs:404`.
    Refused.
8.  What the operation an abort or skip would end is (`conflict/abort_discard_guard.rs:117`).
    Failure:
    `unreadable(operation, ends, message)` gives `AbortVerdict::Refused` (`:93` to `:99`).
    Control:
    `conflict/abort_discard_guard_tests.rs:126` `an_unreadable_answer_is_refused_naming_the_reason` asserts `text.contains("git merge --abort is refused because the wrapper could not read")`.
9.  Which untracked files the restored tree tracks,
    for an abort (`abort_discard_guard.rs:165`).
    Failure:
    `unreadable(operation, ends, message)`,
    a refusal.
    Control:
    `:417` `an_unreadable_ignored_file_answer_is_refused`.
10. Is the word on the command line an alias,
    and what does it expand to (`invocation/forwarded_command.rs`).
    Failure:
    the alias is left to Git and judged by nothing (`guarded_forwarded_command.rs:177`),
    which loses nothing,
    because Git then runs what the alias says.
11. Which paths a form writes.
    `main` asks no such question;
    its scope is the ignored file at a tracked path,
    which is row `K3`.
    Row `R1`.

Two of the eleven are read as an answer (4's inner reader and 6),
and both lose work;
question 5's file-system read has no ceiling,
which is a stop,
not a loss.

## Step 2: every state the branches' tests name

The rows are the states;
each lists the branch tests that assert it,
and then whether `main` does the same,
with the code path and a control under any name,
or `NONE` with the direction `main` errs.

### K1: A guarded form's options, values and paths are read as Git reads them | KEPT

Branch tests (37):
`every_row_consumes_a_value_exactly_when_git_does`,
`every_guarded_table_is_the_list_git_prints`,
`a_separated_stage_value_is_no_pathspec`,
`a_separated_checkout_index_prefix_is_no_pathspec`,
`a_source_written_twice_is_the_last_one`,
`a_pathspec_file_is_read_in_every_spelling`,
`a_pathspec_file_named_like_the_revision_is_still_the_revision`,
`a_pathspec_file_named_like_its_revision_is_read_as_that_revision`,
`a_quoted_entry_is_the_name_git_reads`,
`a_quoted_pathspec_entry_names_the_file_git_writes`,
`a_word_that_is_a_path_or_a_revision_keeps_its_bytes`,
`a_word_that_is_not_text_is_the_word_git_reads`,
`a_name_that_is_not_utf8_is_found_and_refused`,
`a_name_that_is_not_text_is_still_named`,
`a_path_that_holds_a_newline_is_read_whole`,
`a_chunk_that_is_no_entry_names_nothing`,
`an_entry_is_read_with_its_mode_object_and_path`,
`two_entries_are_both_read`,
`a_pipe_the_form_names_is_read`,
`the_bytes_of_a_pathspec_file_the_guard_read_are_what_git_is_given`,
`a_prefix_names_the_entry_git_writes_from_the_worktree_root`,
`a_prefix_write_from_a_subdirectory_is_refused_over_the_entry_git_writes`,
`a_source_with_a_trailing_separator_is_read_as_its_name`,
`a_forced_move_with_a_trailing_separator_renames`,
`an_empty_pathspec_file_is_the_whole_tree_git_writes`,
`an_empty_or_badly_quoted_line_is_a_refusal`,
`a_checkout_writes_what_its_own_words_name`,
`a_reset_writes_the_tree_it_names`,
`a_restore_writes_the_paths_it_names_over`,
`a_read_tree_writes_the_trees_it_names_below_its_prefix`,
`a_forced_switch_writes_the_whole_tree`,
`a_forced_checkout_index_writes_the_index_below_its_prefix`,
`a_forced_move_names_its_sources_and_its_destination`,
`a_whole_worktree_listing_names_entries_above_the_directory_it_runs_in`,
`every_read_of_the_guard_answers_the_same_under_every_global_pathspec_mode`,
`a_repeated_guess_is_the_last_spelling_in_git_and_in_the_guard`,
`a_repeated_pathspec_file_nul_is_the_last_spelling_in_git_and_in_the_guard`.

`main`:
the same parser and the same tables decide the same forms,
and its controls are the six rows of step 1 plus `command/command_discard_tests.rs:42` `checkout_regions_are_read_by_what_they_overwrite`,
`:86` `switch_regions_are_read_by_what_they_overwrite`,
`:115` `every_restore_form_overwrites_except_usage`,
`:182` `read_tree_writes_in_every_form_git_accepts`,
`:247` `abort_in_any_abbreviation_overwrites`,
`:320` `staged_alone_restores_the_index_only`.
`main` reads no pathspec file at all (no `--pathspec-from-file` handling outside the option tables),
so the pathspec-file states it does not cover are rows `R1` and `R15`,
not this one.
The `--pathspec-file-nul` and `--guess` last-spelling readings are in this row because `parse_options` records one occurrence per spelling with `negated`,
and `is_enabled` reads the last (`command/command_options_query.rs`).

### K2: The caller's `-C` chain decides the directory a command runs in | KEPT

Branch tests (2):
`a_command_of_the_callers_own_runs_where_its_chain_ends`,
`a_process_directory_that_is_gone_is_an_error`.

`main`:
every fact is asked with the caller's own global prefix (`repo_read/repository_facts.rs:200`,
`command/command_clean.rs:309` `global_prefix.to_vec()`),
so a query runs where Git will run;
a directory that cannot be named is a `Failed` outcome.
Control:
`invocation/global_arguments_tests.rs` and `policy/policy_checks_tests.rs:256` `require_root_direct_check_always_measures`.

### K3: An ignored file the written tree tracks is refused for a forced move or a reset | KEPT

Branch tests (3):
`a_forced_head_move_refuses_an_ignored_file_the_target_branch_tracks`,
`a_forced_switch_to_the_previous_branch_refuses_an_ignored_file`,
`a_tree_that_tracks_an_ignored_path_is_refused_in_a_clean_linked_worktree`.

`main`:
`policy/policy_linked_worktree.rs:361` to `:390` asks `ignored_files_the_tree_tracks(revision)` and rejects,
naming the paths,
when the answer is not empty;
`revision_before_paths` (`command/command_discard.rs:113`) supplies the revision,
and `previous_branch_expression` (`:142`) turns `switch -` into `@{-1}`.
Controls,
with their assertions:

- `binary/binary_discard_tests.rs:1527` `a_forced_head_move_keeps_an_ignored_file_the_target_branch_tracks` asserts a refusal with the message `"{arguments:?} replaced the ignored file: {}"` and then `std::fs::read(linked.join(".env")).expect("ignored file")` beside `person_value` with the message `"{arguments:?} replaced the ignored file"`.
- `binary/binary_discard_tests.rs:2562` `a_forced_form_keeps_an_ignored_file_where_the_target_needs_a_directory` asserts the same for a path where a directory must go,
  and reads the audit fact `assert!(last.contains("\"ignoredAndTracked\":\"private\""), "{last}")`.
- `policy/policy_checks_tests.rs:1084` `a_tree_that_tracks_an_ignored_path_is_rejected_in_a_clean_linked_worktree` asserts `assert_eq!(findings[0].code, "linked-worktree-required", "{values:?}");` and `findings[0].message.contains("ignores .env")`.

### K4: A name Git printed is read as a path below the worktree, never above it | KEPT

Branch tests (2):
`a_name_above_the_command_but_below_the_worktree_is_read`,
`a_name_that_steps_above_the_worktree_names_nothing`.

`main`:
`command/command_clean_nested_repositories.rs:160` reads every printed name with `plain_components` (`crate::fs_beneath`) and refuses one that leaves the worktree,
then walks `repositories_beneath` below it (`:215`).
Control:
`command_clean_nested_repositories_tests.rs:241` `a_removed_name_that_leaves_the_worktree_names_nothing`.

### K5: An ordinary alias is decided on the words Git receives | KEPT

Branch tests (2):
`an_alias_and_a_builtin_are_decided_on_the_words_git_receives`,
`an_undefined_name_is_left_to_git`.

`main`:
`invocation/guarded_forwarded_command.rs:235` decides on the alias expansion and returns `Pass` for a name nothing defines.
Control:
`binary/binary_discard_tests.rs:1660` `an_alias_reaches_the_guard_of_the_command_it_expands_to` asserts,
for `-c alias.wipe=reset --hard wipe`,
a refusal with the message `"{arguments:?} reached no guard: {}"`.
(A `!` shell alias is a different state,
row `R8`.)

### K6: A clean that deletes only ignored files runs, leaves one line, and asks nothing else | KEPT

Branch tests (6):
`a_clean_of_ignored_files_deletes_and_leaves_one_line`,
`a_clean_without_the_ignored_modes_keeps_an_ignored_file`,
`a_clean_without_descents_takes_no_repository_and_asks_git_nothing`,
`a_clean_that_takes_no_repository_leaves_the_allowed_line`,
`a_clean_at_one_force_names_the_bare_repository_it_takes`,
`the_merge_and_keep_modes_ask_about_the_ignored_entries`.

`main`:
`worktree_dirty` scope by form (`command/rule_linked_worktree.rs:242` `dirty_question`;
`CleanIgnoredOnly` with no exclusions asks `None` at `:258` to `:266`),
then `policy/policy_linked_worktree.rs:303` `allow_a_discarding_form`.
Control:
`binary/binary_discard_tests.rs:653` `a_clean_that_deletes_ignored_files_runs_and_is_logged_in_a_linked_worktree` asserts that the one audit line holds `String::from("\"outcome\":\"allowed\"")`.
The one-force row is here only for the shape of the question:
a bare nested repository at one force is row `R4`,
which is a loss.

### K7: A link is an entry, and nothing behind it is walked | KEPT

Branch tests (2):
`an_entry_is_its_own_answer_and_a_link_is_not_followed`,
`a_path_is_followed_when_the_caller_asks_through_links`.

`main`:
`command/command_clean_nested_repositories.rs:227` reads an entry's own type (`symlink_metadata`,
`entry.file_type()`) and never walks a link.
Control:
`command_clean_nested_repositories_tests.rs:223` `a_link_to_a_repository_is_not_a_repository_the_clean_deletes`.

### K8: A question put to Git is bounded by a ceiling | KEPT

No branch test is in this row:
the ceilings the branches add to their own readers are row `R15`.
`main` bounds every fact it asks Git (`repo_read/git_metadata.rs:88` `pub const READ_CEILING: Duration = PLUMBING_STEP_CEILING;`),
and the wrapper does not start a child without one.
Control:
`repo_read/git_metadata_tests.rs` and `process/child_awaited_until_it_exits_the_stop_or_the_ceiling_tests.rs`.

### R1: An entry Git did not put there is never replaced or deleted | ROUND

Branch tests (24):
`every_form_over_an_untracked_file_is_refused_and_the_opt_out_runs_it`,
`every_form_over_an_ignored_file_is_refused_and_the_opt_out_runs_it`,
`a_forced_form_refuses_an_ignored_file_where_the_target_needs_a_directory`,
`a_forced_form_refuses_an_ignored_directory_the_target_replaces_with_a_file`,
`a_destination_no_word_names_is_refused_and_named`,
`a_forced_move_into_a_directory_is_allowed_and_a_move_over_a_file_is_refused`,
`a_pathspec_file_names_the_files_the_guard_refuses`,
`read_tree_in_every_writing_form_is_refused_with_the_file_named`,
`a_written_path_holds_the_entries_at_below_and_above_it`,
`a_collapsed_directory_is_kept_beside_an_unrelated_file`,
`only_the_outermost_entry_of_each_path_is_kept`,
`one_entry_stays_one_entry`,
`a_written_path_names_what_lies_inside_a_collapsed_directory`,
`a_written_tree_or_path_asks_and_names_what_stands_there`,
`forms_that_write_no_tree_ask_nothing`,
`the_other_forms_write_no_tree_path`,
`the_advice_a_refusal_prints_runs_as_printed`,
`one_entry_is_named_with_the_command_that_runs_it_anyway`,
`several_entries_are_named_and_spoken_of_as_more_than_one`,
`a_long_list_is_named_and_counted`,
`a_name_with_a_space_is_quoted_and_an_empty_region_still_prints_a_command`,
`a_value_that_looks_like_a_flag_is_quoted_into_the_pasted_command`,
`every_row_names_the_place_of_a_file_git_writes`,
`every_shape_of_a_forced_move_is_read_the_way_git_writes_it`.

`main`:
`NONE`.
The question "which entries stand where this form writes" is `policy/policy_linked_worktree_refused_overwrite.rs` on branch 2 and does not exist here:
`rg -n 'paths_in_the_way'` over `main`'s sources finds nothing.
`main` asks only about an ignored file whose path the written tree also tracks (`repo_read/repository_facts_ignored_files.rs:98`),
which by construction cannot see an untracked file,
an ignored file the tree does not track,
a bare directory where the tree needs one,
or a nested repository at the written path.
`main` errs by letting a discarding command through:
work can be lost.

One test in this row asserts two answers at once:
`a_forced_move_into_a_directory_is_allowed_and_a_move_over_a_file_is_refused` has a first half that `main` fails the other way (it refuses the safe move into a directory),
which is step 1b.

### R2: An edit the index mark hides is a tracked edit | ROUND

Branch tests (17):
`a_marked_edit_is_treated_as_the_edit_it_is`,
`a_marked_edit_is_named_and_an_unmarked_one_is_not`,
`a_same_length_edit_with_its_time_put_back_is_named`,
`two_marked_edits_are_compared_in_one_batch`,
`a_marked_path_the_worktree_does_not_hold_is_no_edit`,
`a_lookup_that_fails_for_another_reason_is_a_failure_and_not_an_unchanged_path`,
`the_assume_unchanged_tag_is_a_mark_and_skip_worktree_only_when_asked`,
`a_hidden_edit_at_the_root_is_refused_from_a_subdirectory`,
`a_marked_edit_above_the_caller_is_read_from_a_subdirectory`,
`the_written_paths_pick_the_edit_a_mark_hides`,
`the_skip_worktree_mark_is_read_only_for_the_forms_that_write_over_it`,
`a_skip_worktree_edit_is_refused_where_git_writes_over_it`,
`a_removal_that_reaches_a_hidden_edit_is_refused_and_the_opt_out_deletes_it`,
`an_unforced_removal_that_reaches_a_hidden_edit_is_refused`,
`a_removal_asks_about_hidden_edits_only_where_it_reaches_them`,
`every_kind_of_difference_git_reports_is_kept_or_refused`,
`every_option_of_every_guarded_table_leaves_the_hidden_edit_alone_or_is_refused`.

`main`:
`NONE`.
The guard's only dirtiness reading is `git status` (`command/rule_worktree_dirty.rs:67` `dirty_query_arguments`),
and every status form reads an `assume-unchanged` entry as "do not compare the worktree copy",
which is what branch 2's own header says (`repo_read/repository_facts_edits_the_status_hides.rs:1` to `:20`).
`main` has a marks reader for merges only (`merge/merge_isolation_marks_the_status_hides.rs`),
and nothing in the discarding guard calls it (`rg -n 'assume-unchanged|skip-worktree'` over `policy/`,
`command/`,
`repo_read/` finds no non-test hit).
`main` errs by letting a discarding command through.

### R3: A clean whose dry run failed is not read as Git's refusal | ROUND

Branch tests (6):
`a_clean_whose_dry_run_failed_keeps_the_nested_repository`,
`a_dry_run_that_failed_stops_the_clean`,
`a_failed_reading_stops_the_command`,
`reports_the_one_region_git_refuses_itself`,
`a_clean_git_refuses_names_no_nested_repository`,
`a_clean_git_refuses_names_no_repository`.

`main`:
`NONE`;
the code and its control are step 1 question 6:
`policy/policy_linked_worktree_nested_repositories.rs:188` reads the whole `UNREADABLE_CLEAN_DELETION` prefix as "Git refuses this clean itself",
and `policy/policy_checks_tests.rs:1262` asserts that reading (`assert_eq!(refused_outcome, clean(), "{refused_questions:?}")`).
`main` errs by letting a discarding command through.

### R4: A bare nested repository a clean would delete is found and named | ROUND

Branch tests (11):
`a_bare_repository_is_found_below_a_removed_path`,
`a_bare_repository_whose_head_is_a_dangling_link_is_found`,
`a_clean_names_a_bare_nested_repository`,
`a_clean_with_no_force_names_the_bare_repository_git_deletes`,
`a_clean_is_read_at_every_force_count`,
`an_interactive_clean_that_would_offer_a_bare_repository_is_refused`,
`an_interactive_clean_at_one_force_names_the_bare_repository_it_would_offer`,
`an_interactive_clean_at_one_force_is_still_read`,
`a_repository_shape_is_the_walks_own_answer`,
`the_shape_a_clean_reports_is_the_one_its_walk_found`,
`the_bare_repository_sentence_names_the_repository_and_the_two_ways_to_run_it`.

`main`:
`NONE`.
`command/command_clean_nested_repositories.rs:227` recognises a repository by a `.git` entry alone (`if std::fs::symlink_metadata(directory.join(".git")).is_ok()`),
and a bare repository holds `HEAD`,
`objects` and `refs` and no `.git`,
so `main` finds nothing and moves nothing.
`main` also asks only at two or more forces (`policy/policy_linked_worktree_nested_repositories.rs:167` `if !parsed.deletes_ignored || !parsed.descends || parsed.forces < 2`),
and Git's own hold does not keep a bare repository at one force (branch 2's measurement,
`binary/binary_discard_tests.rs` `a_clean_at_one_force_names_the_bare_repository_it_takes`,
`git clean -fXd` at one force "deletes the bare repository with its whole history").
`main` errs by letting a discarding command through.

### R5: A clean started below the worktree top reads the names Git printed there | ROUND

Branch tests (5):
`a_clean_names_a_nested_repository_it_takes_from_a_subdirectory`,
`the_paths_a_subdirectory_clean_prints_are_read_below_the_command`,
`an_interactive_clean_names_a_repository_below_the_command`,
`an_interactive_clean_without_descent_asks_what_it_would_delete`,
`a_dry_run_starts_where_the_clean_runs`.

`main`:
`NONE`.
`command/command_clean.rs:245` `clean_dry_run_arguments` builds the dry run from the caller's prefix and sets no run directory (no `run_in`,
no `current_dir` in that file),
so the dry run runs in the caller's directory and prints names relative to it,
while `policy_linked_worktree_nested_repositories.rs:196` hands those names to a reader that walks them from the worktree root (`command/command_clean_nested_repositories.rs:160` to `:215`).
`main` errs by letting a discarding command through,
and reads the wrong directory.

### R6: Uncommitted work inside a submodule a form recurses into | ROUND

Branch test (1):
`a_recursive_form_never_replaces_a_submodules_uncommitted_work` (its readings are `repository_facts_submodules.rs` on branch 2).

`main`:
`NONE`.
`main` reads `--recurse-submodules` as an option of a `read-tree` (`command/command_discard.rs:398`) and asks nothing inside a submodule:
the outer status is the whole question,
and `submodule.<name>.ignore` hides what is inside it (branch 2's own header,
`repo_read/repository_facts_submodules.rs:1` to `:20`).
`main` errs by letting a discarding command through.

### R7: A tree Git knows and cannot list is a failure, and the guess is Git's guess | ROUND

Branch tests (11):
`a_tree_git_cannot_list_is_refused_rather_than_read_as_nothing`,
`a_tree_that_cannot_be_listed_is_a_failure`,
`a_reading_that_failed_is_the_failure`,
`a_remote_tracking_branch_of_the_name_is_the_tree_a_checkout_writes`,
`a_remote_whose_name_holds_a_slash_is_read_whole`,
`a_repository_that_turns_the_guess_off_resolves_nothing`,
`two_remotes_are_ambiguous_unless_the_default_remote_names_one`,
`the_guess_the_guard_makes_is_the_guess_git_makes`,
`a_forced_form_over_a_remote_only_branch_is_refused_and_the_opt_out_runs_it`,
`a_name_git_does_not_know_writes_no_path`,
`a_query_a_signal_ended_is_a_failure_and_never_an_answer`.

`main`:
`NONE`.
Step 1 question 4 is the code:
`repo_read/repository_facts_ignored_files.rs:77` to `:79` maps every nonzero `ls-tree` to `Ok(None)` and `:109` substitutes `HEAD`'s tree.
`main` errs by letting a discarding command through when the written tree is the one Git reaches only through its own branch guess:
`git checkout -f topic` where `topic` exists only as `refs/remotes/origin/topic` is refused today for an ignored file the `HEAD` tree tracks,
and runs for one only `origin/topic` tracks.
Where Git refuses the word itself the same fallback only costs a refusal,
which is what `a_name_git_does_not_know_writes_no_path`,
`the_guess_the_guard_makes_is_the_guess_git_makes` and `a_repository_that_turns_the_guess_off_resolves_nothing` assert.

### R8: Every `!` shell alias is forwarded as it is and judged by nothing | ROUND

Branch tests (6):
`a_shell_alias_is_forwarded_as_it_is_and_judged_by_nothing`,
`a_clean_a_shell_alias_runs_deletes_the_nested_repository_with_no_line`,
`a_clean_a_shell_alias_runs_is_forwarded_as_it_is`,
`a_path_form_inside_a_shell_alias_writes_what_git_writes`,
`an_interactive_clean_a_shell_alias_runs_is_forwarded`,
`every_shell_alias_is_forwarded_with_no_line`.

`main`:
`NONE`;
`main` decides them (`invocation/guarded_forwarded_command.rs:188` to `:231`),
and its control asserts the decision:
`invocation/entry_shell_alias_judged_where_its_words_point_tests.rs:350` asserts `assert_eq!(behind, direct,` with the message `"the alias spelling of {command:?} toward {} is judged as the direct spelling is"`.
The owner answered on 2026-11-15,
"Same answer:
forward (Recommended)" (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`,
"Answers on waking,
third round"),
so `main` refuses a command the project has decided Git may run.
`main` errs by refusing;
nothing is lost.

### R9: A forced clean deletes the nested repository and logs it, keeping no copy | ROUND

Branch tests (6):
`a_clean_that_would_delete_a_nested_repository_deletes_it_and_names_it`,
`a_clean_that_deletes_untracked_files_names_the_nested_repository_too`,
`a_clean_names_a_nested_repository_below_an_untracked_directory`,
`a_clean_names_the_nested_repository_it_takes_before_git_runs`,
`several_repositories_are_named_in_the_plural_and_counted`,
`the_notice_names_the_repository_that_stays_and_the_two_ways_to_delete_it`.

`main`:
`NONE`.
`main` moves the repository to the saved-copies folder and prints a notice (`policy/policy_linked_worktree_nested_repositories.rs:216` to `:246`),
and its control asserts the saved copy:
`binary/binary_discard_tests.rs:869` `a_clean_that_would_delete_a_nested_repository_keeps_it_whole` asserts `place.join(".git").exists()` with the message `the kept repository lost its own history`.
The owner answered on 2026-11-15,
"Delete and log (Recommended)" (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`,
"Answers on waking,
third round"),
so `main` does something the project has decided against.
`main` errs by keeping a copy where a line was decided;
nothing is lost,
and the copy `main` keeps is one the owner's answer says is not wanted.

### R10: A force written twice is the last spelling Git reads | SENTENCE

Branch tests (6):
`a_repeated_all_is_the_last_spelling_in_git_and_in_the_guard`,
`a_repeated_checkout_index_force_is_the_last_spelling_in_git_and_in_the_guard`,
`a_repeated_clean_force_is_the_last_spelling_in_git_and_in_the_guard`,
`a_repeated_remove_force_is_the_last_spelling_in_git_and_in_the_guard`,
`a_repeated_remove_sparse_is_the_last_spelling_in_git_and_in_the_guard`,
`a_separated_checkout_index_prefix_runs_when_git_writes_nothing_in_the_way`.

`main`:
`NONE`,
and it errs by refusing a command Git refuses itself:
`force_discard` (`command/command_discard.rs:367`) stops at the first `-f`,
so `git rm -f --no-force m.txt` is read as a forced removal and refused by `main` with its own message where Git would say the file is modified.
Control on `main` for the other direction only:
`command/command_discard_tests.rs:142` `force_in_any_spelling_overwrites` asserts `(vec!["-f", "a.txt"], Discard::Overwrites)` and has no row for a negated force.
Nothing is lost.

### R11: A word no option table holds is refused, naming it | SENTENCE

Branch test (1):
`an_option_no_table_holds_is_refused_naming_it`.

`main`:
`NONE`.
`command/rule_linked_worktree.rs:588` `decide_guarded_word` ends with `guarded_decision(word, region).unwrap_or(LinkedWorktreeDecision::Pass)`,
so a region whose options a table cannot read is passed to Git unguarded.
`main` errs by letting a discarding command through if the guard's copy of a table ever lacks an option Git has,
and by nothing else:
a word Git does not know is refused by Git itself,
so the command Git runs there writes nothing,
and branch 2's own rows for the table-to-table comparison (`every_guarded_table_is_the_list_git_prints`,
`every_row_consumes_a_value_exactly_when_git_does`) are row `K1`'s,
since `main`'s tables match Git 2.56's list today.

### R12: A mistyped word is never corrected into a discarding form | ROUND

Branch test (1):
`a_mistyped_word_is_never_corrected_into_a_discarding_form`.

`main`:
`NONE`.
`main` forwards the caller's arguments unchanged for a name that resolves to no command (`invocation/guarded_forwarded_command.rs:177` to `:184`),
so `help.autocorrect=immediate` in the person's configuration makes Git run the command it guessed,
which for `git rset --hard` is a hard reset with no guard and no line.
`rg -n 'autocorrect'` over `main`'s sources finds nothing;
branch 2 forwards `-c help.autocorrect=0` for exactly this case (`invocation/entry_forward_action_planning.rs:84` on branch 2).
`main` errs by letting a discarding command through.

### R13: A word Git refuses as no commit is left to Git, and every revision spelling is Git's | SENTENCE

Branch tests (4):
`a_word_git_refuses_as_no_commit_is_left_to_git`,
`a_word_that_names_no_commit_writes_no_path_through_a_whole_tree_form`,
`every_documented_revision_spelling_is_read_as_git_reads_it`,
`no_documented_revision_spelling_is_refused_where_git_runs_it`.

`main`:
`NONE`.
`revision_before_paths` (`command/command_discard.rs:113`) takes the first positional token before `--` and hands it to `ls-tree`,
which peels `other^{tree}` and `other:`,
so `main` refuses `git checkout -f other^{tree}` over a file that tree holds while Git refuses the command before writing anything.
Control on `main` for the reading itself:
`command/command_discard_tests.rs:380` `the_previous_branch_shorthand_becomes_the_expression_git_resolves` asserts `assert_eq!(previous_branch_expression(b"-"), Some(&b"@{-1}"[..]))`.
`main` errs by refusing a command Git refuses;
nothing is lost.
The guess that loses work is row `R7`,
not this one.

### R14: The opt-out forwards the command as it was typed | SENTENCE

Branch test (1):
`the_opt_out_switches_where_real_git_switches_over_an_ignored_file`.

`main`:
`NONE`.
`policy/policy_transforms.rs:313` runs the ignored-files transform before the escape hatch is read at `:320`,
and `command/rule_keep_ignored_files.rs:122` `keep_ignored_files` takes no escape flag at all,
so `git checkout --no-enforce-worktree tracks` is forwarded with `--no-overwrite-ignore` and Git refuses it.
`main` errs by refusing a command Git runs;
nothing is lost,
and the remedy `README.md:4303` documents (`--no-enforce-worktree`) is what fails.

### R15: A storage step on the file system answers at its ceiling | SENTENCE

Branch tests (7):
`a_lookup_held_past_its_ceiling_leaves_the_question_unanswered`,
`a_head_move_is_refused_when_the_index_question_gives_no_answer`,
`a_read_held_past_its_ceiling_answers_nothing`,
`a_look_inside_that_does_not_answer_stops_the_clean`,
`a_look_that_does_not_answer`,
`a_pathspec_file_that_never_yields_bytes_is_refused_at_its_ceiling`,
`a_pathspec_file_larger_than_the_bound_is_refused_by_its_size`.

`main`:
`NONE` for the file-system steps:
`command/rule_worktree_dirty.rs:515` is a bare `symlink_metadata`,
and `command/command_clean_nested_repositories.rs:231` to `:262` walks with `std::fs::read_dir` and no ceiling,
so a mount whose server stopped answering holds the command.
`main` errs by waiting,
not by discarding:
nothing is lost,
and the repository's own rule that nothing may wait forever is what it breaks.
The pathspec-file rows cannot arise here,
because `main` reads no pathspec file.

### R16: Every storage step of the guard is named with the ceiling that holds it | SENTENCE

Branch tests (6):
`every_storage_step_of_the_guard_runs_under_a_ceiling`,
`every_entry_states_the_ceiling_that_holds_it`,
`every_entry_names_a_storage_call_the_guard_still_makes`,
`the_scan_reads_every_guard_file`,
`the_scan_reads_every_guard_reader`,
`no_query_argument_the_guard_hands_to_git_is_a_lossy_conversion`.

`main`:
`NONE`;
there is no such scan in `main`'s source guard (`source_guard/` holds the other scans).
No person meets this state:
it is a control on the guard's own code shape,
and it loses nothing.

## Step 3: each state `main` does not cover

For every `ROUND` and `SENTENCE` row:
how a command or a sweep reaches it,
what is lost,
whether a record shows a real run meeting it,
and the verdict with the cheapest change and its one control.

`R1`,
an entry Git did not put there.
Reached by `git restore --source=other -- b.txt` with no force flag at all,
where `b.txt` is untracked:
`restore_discard` (`command/command_discard.rs:285`) answers `Overwrites`,
and the only question asked is the tracked status (`command/rule_linked_worktree.rs:269`),
which does not list an untracked file,
so `main` allows it and Git writes over the file.
The same holds for `git checkout -f other`,
`git switch --force other`,
`git read-tree --reset -u other`,
`git mv -f a.txt b.txt` over an existing untracked `b.txt`,
and `git checkout-index -f --prefix=out/ --all` over an untracked `out/a.txt`.
Lost:
the bytes of that file,
and for a nested repository at that path its whole history and its uncommitted work;
no copy exists anywhere.
Records:
branch 2's own matrix header says two independent audits of 0.6.1-alpha.12 found this hole "from two directions" and that an untracked file,
an ignored file,
a nested repository's work and an edit behind an `assume-unchanged` mark "were all lost with no refusal and no copy" (`binary/binary_discard_in_the_way_matrix_tests.rs:1` to `:14` on branch 2).
Issue 1791 records the neighbouring incident of 2026-10-20,
where an agent's staged renames and unstaged edits vanished with no guard and no log.
Verdict `ROUND`:
cheapest safe change is to refuse,
before Git runs,
when any entry stands at,
below or above a path the form writes,
naming the entries and the opt-out;
one control is branch 2's `every_form_over_an_untracked_file_is_refused_and_the_opt_out_runs_it` row for `restore --source=other -- b.txt`,
which asserts the file keeps its bytes and that the opt-out leaves what real Git leaves.

`R2`,
an edit the index mark hides.
Reached by any guarded form after `git update-index --assume-unchanged <path>`:
`git reset --hard` in the same worktree reverts the edit and the status the guard reads was empty.
Lost:
the person's bytes at that path.
Records:
branch 2's `repo_read/repository_facts_edits_the_status_hides_tests.rs:150` records the seventh review's run:
"the seventh review replaced `base\n` with `evil\n`,
restored the time,
saw an empty status,
and a wrapped `git reset --hard` replaced the edit with no refusal".
Verdict `ROUND`:
refuse while a marked entry's bytes differ from the object the index holds,
and read `skip-worktree` only for the forms Git writes over it;
one control is `a_same_length_edit_with_its_time_put_back_is_named` beside `a_marked_edit_is_treated_as_the_edit_it_is`.

`R3`,
a clean whose dry run failed.
Reached by `git clean -ffdX` in a linked worktree when the dry run exits nonzero for a reason that is not Git's refusal of the region:
`main` reads it as Git's refusal and lets the clean run with both forces,
and Git then deletes the nested repository.
Lost:
the nested repository,
its history and its uncommitted work.
Records:
branch 2's test header says "a transient failed read followed by that clean deleted a repository no copy held" (`binary/binary_discard_tests.rs`,
`a_clean_whose_dry_run_failed_keeps_the_nested_repository`).
Verdict `ROUND`:
keep the one region Git refuses recognisable from the region itself (`command/command_clean.rs` on branch 2 adds `both_ignored_modes`) and stop on every other failure;
one control is `a_clean_whose_dry_run_failed_keeps_the_nested_repository` beside `reports_the_one_region_git_refuses_itself`.

`R4`,
a bare nested repository.
Reached by `git clean -ffdX` over an ignored directory that holds a bare repository,
or the same at one force or with `clean.requireForce=false`,
and by the interactive menu at one force,
which offers what Git's own hold does not keep.
Lost:
the bare repository with every object and ref it holds;
no copy,
and on `main` no line.
Records:
none of a loss on this machine;
branch 2's tests cite measurements of Git's own behaviour (2026-11-13 and 2026-11-14,
native Git 2.56.0),
not a run that lost one.
Verdict `ROUND`:
the shape is already decided (2026-11-15,
"Delete and log"),
so the change is to find a bare repository in the walk and name it before Git runs;
one control is `a_clean_names_a_bare_nested_repository`.

`R5`,
a clean started below the worktree top.
Reached by `git clean -ffdX` from a subdirectory of a linked worktree whose configuration sets `policies.require-root` to `off` (which this package's own controls do);
`main`'s dry run prints `./container` from there and the reader walks `container` from the root.
Lost:
a nested repository below the subdirectory,
deleted unsaved.
Records:
none;
the reach needs a non-default setting.
Verdict `ROUND`:
start the dry run at the worktree top and read every printed name from the directory it was printed in;
one control is `a_clean_names_a_nested_repository_it_takes_from_a_subdirectory`.

`R6`,
uncommitted work inside a submodule.
Reached by `git checkout -f --recurse-submodules other`,
or by any recursive form while `submodule.<name>.ignore` is `all`,
because the outer status then names nothing.
Lost:
the submodule worktree's tracked edits.
Records:
none of a loss;
branch 2 cites the ninth review's fifth finding.
Verdict `ROUND`:
ask each submodule,
in its own repository,
for the tracked changes the recursive form would replace,
before the form runs;
one control is `a_recursive_form_never_replaces_a_submodules_uncommitted_work`.

`R7`,
a tree Git reaches only by its own guess,
or cannot list.
Reached by `git checkout -f topic` in a clone where `topic` exists only as `refs/remotes/origin/topic`:
`ls-tree topic` exits nonzero,
`main` reads that as "no such revision",
compares `HEAD`'s tree,
and allows the form,
which Git runs by creating the local branch and writing its tree.
Lost:
an ignored file that only `origin/topic` tracks,
and (with the same fallback) an edit behind a mark in a tree that could not be listed.
Records:
none of a loss;
branch 2's fixture `repository_with_only_a_remote_tracking_branch` cites the 2026-11-13 measurement of Git's guess (`git ls-tree topic` fails while `git checkout -f topic` writes the tree).
Verdict `ROUND`:
tell "Git does not know the name" from "Git could not read it",
and resolve the guess as Git resolves it;
one control is `a_remote_tracking_branch_of_the_name_is_the_tree_a_checkout_writes` beside `a_tree_that_cannot_be_listed_is_a_failure`.

`R8`,
a `!` shell alias.
Reached by any `git <name>` whose configuration defines `alias.<name> = !git reset --hard` (or the same with the caller's own words after the name) in a worktree holding uncommitted work:
`main` reads the nested command and refuses.
Lost:
nothing;
the person is stopped and can reach the work with `--no-enforce-worktree`.
Records:
the decision in force is the record (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`,
"Answers on waking,
second round" and "third round"),
and any `!` alias that ends in a guarded command meets this refusal on `main`.
Verdict `ROUND`,
because the shape is decided:
forward every `!` alias unguarded and state the hole in `SPEC.md`;
one control is `every_shell_alias_is_forwarded_with_no_line`.

`R9`,
a forced clean that takes a nested repository.
Reached by `git clean -ffdX` over an ignored nested repository in a linked worktree:
`main` moves it to the saved-copies folder and prints a notice.
Lost:
nothing;
the repository is kept,
where the owner's answer of 2026-11-15 decided it is deleted and logged.
Records:
the decision in force,
in "Answers on waking,
third round" of `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`.
Verdict `ROUND`,
because the shape is decided:
replace the move with one audit line written before Git runs;
one control is `a_clean_that_would_delete_a_nested_repository_deletes_it_and_names_it`.

`R10`,
a force written twice,
and a separated prefix value.
Reached by `git rm -f --no-force m.txt` on a modified file,
`git checkout-index -f --no-force a.txt` and `git checkout-index -f --prefix out/ -- a.txt`;
`main` refuses all three where Git refuses the first two itself and runs the third.
Lost:
nothing.
Records:
branch 2's third review's defect 1 (`command/command_repeated_options_tests.rs` on branch 2).
Verdict `SENTENCE`,
and the sentence belongs under "Discarding commands" in `package/git-policy/cli/README.md`,
after the bullet on a form that only moves `HEAD`:
"`main` reads a force by its first spelling,
so a form whose last spelling takes the force back is refused with the guard's message where Git refuses or runs the command itself."
The reason it is a sentence and not a round:
the states are stops,
and the only record is a review of a branch.

`R11`,
a word no option table holds.
Reached by nothing today:
`main`'s tables match Git 2.56's own list,
so the state needs a Git newer than the guard or a table with a mistake in it.
Lost:
nothing today;
a future table drift would let one form through unguarded.
Records:
none.
Verdict `SENTENCE`,
under "How this package's tables are kept" in `package/git-policy/cli/README.md`:
"`decide_guarded_word` passes a region its tables cannot read to Git unguarded (`src/native/command/rule_linked_worktree.rs`),
so a table behind Git's own list is a hole until the comparison test runs."

`R12`,
a mistyped word under `help.autocorrect`.
Reached by `git rset --hard` in a worktree whose configuration sets `help.autocorrect` to `immediate` or a number;
`main` forwards the words unchanged and Git runs the command it guessed.
Lost:
whatever that guessed command discards,
with no refusal and no line.
Records:
none of a loss;
branch 2 cites a measurement of Git's own autocorrection.
Verdict `ROUND`:
forward `-c help.autocorrect=0` for a word that resolves to no command,
as branch 2 does;
one control is `a_mistyped_word_is_never_corrected_into_a_discarding_form`.

`R13`,
a word Git refuses as no commit.
Reached by `git checkout -f other^{tree}` or `git reset --hard other:` over a file that tree holds;
`main` refuses while Git refuses the command before writing.
Lost:
nothing;
the person is stopped.
Records:
the twelfth review's eighth finding,
on branch 2's own words.
Verdict `SENTENCE`,
under the bullet in "Discarding commands" that describes a forced form:
"`main` reads the first positional word as the tree,
so `other^{tree}` and `other:` are refused where Git's own command refuses them;
the words `HEAD` and a branch are the ones it must read."

`R14`,
the opt-out.
Reached by `git checkout --no-enforce-worktree tracks` over an ignored file:
the transform adds `--no-overwrite-ignore` and Git refuses,
so the printed remedy does not do what the refusal says.
Lost:
nothing.
Records:
branch 2's own control `the_opt_out_switches_where_real_git_switches_over_an_ignored_file`,
and `README.md:4703`,
which promises that `--no-enforce-worktree` "runs the abort as Git runs it" for the abort forms.
Verdict `SENTENCE`,
under the `--no-enforce-worktree` bullet in `package/git-policy/cli/README.md`:
"the ignored-files transform runs before the opt-out is read,
so a `checkout` or `switch` under `--no-enforce-worktree` still carries `--no-overwrite-ignore` and Git may refuse it;
`--overwrite-ignore` is the spelling that gets past it."

`R15`,
a file-system step with no ceiling.
Reached by a mount whose server stopped answering while `main` stat's `<git dir>/index` (`command/rule_worktree_dirty.rs:515`) or walks a directory a clean would delete (`command/command_clean_nested_repositories.rs:231`).
Lost:
nothing;
the command waits in the kernel until the mount answers or the person ends it.
Records:
none of a wait on `main`;
branch 2's own header cites a review's wrapped `restore --pathspec-from-file=<fifo>` that waited until the run killed it,
which is a wait `main` cannot reach because it reads no pathspec file.
Verdict `SENTENCE`,
under "Discarding commands" in `package/git-policy/cli/README.md`:
"every fact the guard asks Git is bounded,
and the two file-system reads beside it,
the index file's existence and the walk of a directory a clean would delete,
are not;
a stopped mount holds the command there."

`R16`,
the source scans over the guard's own files.
Reached by nothing a person does;
it is a control on the guard's code shape.
Lost:
nothing.
Verdict `SENTENCE`,
under "How this package's code is written" in `package/git-policy/cli/README.md`:
"no scan reads the discarding guard's files for a storage call with no ceiling or for an argument built through a lossy conversion;
branch 2's `source_guard/a_storage_step_of_the_guard_is_bounded_tests.rs` is that scan."

## Step 4: each branch, state by state

### Branch 1, `reads-a-command-line-and-a-path-as-git-does`

Not every state it guards is `KEPT` on `main`:
it holds `R1` to `R16` as well,
because branch 1 is an ancestor of branch 2 and every one of the 188 tests of this list branch 1 carries is in one of those rows.
It holds nothing branch 2 lacks (`git log origin/branch1..origin/branch2` = 71 commits,
the reverse 0),
so its own 107 commits add no state that is not on branch 2.

### Branch 2, `refuses-nothing-git-runs-safely-and-a-failed-question-is-never-a-no`

Not every state it guards is `KEPT` on `main`.
The states it alone holds are the sixteen `ROUND` and `SENTENCE` rows of step 2,
and the three tests it alone holds among the 191 are the two no-commit-word controls and their fixture.
The eight `KEPT` rows are states `main` covers under another name,
and branch 2's own tests for them are the re-readings that keep the two in step.

## Step 5: my reading of issue 6383

The issue's "What would count as done" is one sentence with three clauses:
"A review of the final tip finds it fit,
the branches are merged,
and a release carries the guard."

- "A review of the final tip finds it fit":
  **not shown by `main`**.
  The tip `be13e799eb` is unmerged,
  and the only review state in the issue's own comments is a sorter's draft that says what it adds is "not rerun;
  check against current `main` before building on it".
  This round is a read,
  not a review of the tip:
  I read the tests and the code paths they assert,
  and I did not review branch 2's implementation for defects beyond the states it names.
- "the branches are merged":
  **not shown**.
  `main` holds neither branch (`git merge-base --is-ancestor origin/branch2 origin/main` fails,
  and each is 107 and 115 commits ahead),
  and of the branch states,
  ten rows are `ROUND`,
  six are `SENTENCE` and eight are `KEPT` under other names.
- "a release carries the guard":
  **not shown**.
  The guard `main` ships is the narrower one its README describes;
  nothing of branch 1 or branch 2's readings is in it.

The issue's second recorded requirement,
the owner's rule that "a branch may not make anything `main` does well worse",
is the one place `main` is ahead of branch 2:
`R9` would replace a saved copy with a log line,
which the owner decided on 2026-11-15 but which removes a safety `main` has today.
Whoever merges branch 2 should say so in the merge,
and `R9` is where the two records disagree.

A closing would therefore have to show,
sentence by sentence:
a review of `be13e799eb` that finds it fit (nobody has written one since the sorter's draft),
the merge of both branches (not done),
and a release that carries them (not done).
`main` shows none of the three.

## What I could not reach by reading

- A path that differs by case:
  no control or code path on either side,
  so whether `main` reads such a path as Git does cannot be answered without a run on a case-insensitive filesystem.
- Whether any `ROUND` state has been reached by a run on this machine after 2026-11-16:
  the repository's `doc/` holds no incident record for `R1` to `R7` beyond the branch headers' own citations,
  and `gh issue list --state all --search 'discarding guard untracked file lost'` returned nothing.
  A search of the closed issues for `reset --hard` found issue 6641 (a `!git` alias judged for the wrong place,
  closed) and issue 1791 (the 2026-10-20 incident,
  closed as the guard's origin),
  neither of which is one of these states.
  What would settle each is one wrapped run of the row's own command against a fixture,
  which this round was told not to make.

## Seen on the way

- `main`'s `policy/policy_checks_tests.rs:1265` stands a synthetic `UNREADABLE_CLEAN_DELETION` message for Git's own refusal,
  so the code hole row `R3` names is pinned by a control that cannot tell the two apart.
