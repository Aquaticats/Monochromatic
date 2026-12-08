# The eight placement rows that took the entry folder's shared vocabulary out, and the thirteen folder pairs they ended

Status:
unapproved and non-final.
Only the owner declares completion.
Every row here is the coordinating session's to answer for,
under the owner's "Make decisions yourself until after the split.",
and each is open to the owner's veto:
a veto of one move is that file's row put back.

A placement row says which target folder the tool that moves folders will later put a source file in
(`layout-placement/README.md`,
"Where a file's placement comes from").
No file moved with this round:
it writes rows and nothing else,
no Rust file and no file under `bin/` changed,
and everything under `package/git-policy/cli/src/` stands as it did.

This page continues the placement-rows pages before it,
`the-ten-files-a-round-of-placement-rows-gave-another-target-folder-and-the-six-it-left-2026-12-08.md`
and the two pages that one continues.
It rests on `bd733cf537`,
the commit that writes the eight rows,
merged with `main` as `207c459ff5`,
`main` standing at `99c6d34038` when the last reading was taken,
and the page itself lands in a commit after that merge.
A path below is written as it stands under `package/git-policy/cli/src/`.

## What the command reads before and after

`mise run //package/git-policy/cli:split:loops` on `main` at `99c6d34038` reads
72 pairs of target folders that use each other,
19 of them ended only by a change of code and 53 by a placement row,
two loops between files holding 7 of the 2,562 release files,
one loop between target folders holding 109 of the 125 folders the placement data gives the release files,
and one loop between groups of 34 groups,
and it exits 1.
With the eight rows it reads 59 pairs,
7 ended by a change of code and 52 by a placement row,
with those two loops between files,
one loop between target folders holding 108 folders,
and that one loop between groups,
and it exits 1.

The thirteen pairs it reads as gone are:

- `cli/answering_questions_without_starting_git` with `cli/finding_the_git_folders`
- `cli/asking_the_commit_service_to_save_a_commit` with `cli/what_happens_when_you_type_a_command`
- `cli/finding_the_real_git_program` with `cli/what_happens_when_you_type_a_command`
- `cli/landing_commits` with `cli/what_happens_when_you_type_a_command`
- `cli/running_git_for_a_transaction` with `cli/what_happens_when_you_type_a_command`
- `cli/running_git_push_until_it_ends_or_stalls` with `cli/what_happens_when_you_type_a_command`
- `cli/running_policies_and_settling_their_corrections` with `cli/what_happens_when_you_type_a_command`
- `cli/starting_git_and_describing_a_run` with `cli/what_happens_when_you_type_a_command`
- `cli/the_built_in_policies` with `cli/what_happens_when_you_type_a_command`
- `cli/the_commit_command` with `cli/what_happens_when_you_type_a_command`
- `cli/the_hidden_second_git_folder` with `cli/what_happens_when_you_type_a_command`
- `cli/the_list_of_checks_every_commit_runs` with `cli/what_happens_when_you_type_a_command`
- `cli/the_words_meant_for_this_wrapper` with `cli/what_happens_when_you_type_a_command`

The fourteenth pair the brief names,
`fix-packages-after-copying-a-folder/repairing_installed_packages` with
`text-time-and-log-line-formats/lines_printed_for_the_person`,
no longer stands on the `main` this branch took:
the tracing layer that reached `main` as `a04a59f34c` took the 12 uses by `repairing_installed_packages` of
`diagnostic_log`,
which was one of the two directions that made that pair,
and `main` reads it gone before any row of this round.
So the rows end thirteen of the brief's fourteen pairs,
and the standard error descriptor's row stands on its two sentences alone.

No pair is new,
each of them read against the whole graph with the command's own uses and the pairs counted again.
No standing pair gained a use;
two lost one,
`cli/merging_without_touching_your_files` with `cli/what_happens_when_you_type_a_command` from 12 uses to 10
and `cli/rerunning_a_merge_word_by_word` with `cli/what_happens_when_you_type_a_command` from 17 to 16.
No pair's ending word turned:
the 12 pairs whose word was `CODE` are gone,
the 7 that still read `CODE` read it before,
and the 52 that read `ROW` read it before.

Three further readings stand where they stood.
The two loops between files hold the same 7 files on both arms:
`foundation/a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`,
`foundation/scratch_location.rs`,
`foundation/wrapper_names_old_and_new.rs`,
`landing/service_scratch_abandonment.rs` in one of 4 files and 10 uses,
and `invocation/entry.rs`,
`lock/index_writer_forward_after_the_run.rs`,
`lock/index_writer_forward_step.rs` in the other of 3 files and 10 uses.
The folders in a loop fall from 109 to 108,
no folder stands in a loop now that stood outside one before,
the one loop of 109 stays one loop,
and `text-time-and-log-line-formats/lines_printed_for_the_person` leaves every loop.
The one loop between groups holds the same 34 groups on both arms.

## The eight rows

Six of them send one file of `invocation/` out of the entry folder,
and together they end the twelve pairs the entry folder had with other folders.
The entry folder keeps its own direction,
and its sentence says why:
"The first stop of every command:
reads what was typed,
then hands it to the real Git,
runs one of the other folders,
or refuses and says why.",
and what leaves is the vocabulary the other folders named it for.
Every use the twelve folders made of the entry folder named one of these six files' items,
which is why each of those pairs loses its second direction only when all six have gone:

- `cli/asking_the_commit_service_to_save_a_commit`:
  2 uses,
  of `repository_selection`'s items
- `cli/finding_the_real_git_program`:
  11 uses,
  of `start_marker`'s and `chain_starts_record`'s items
- `cli/landing_commits`:
  4 uses,
  of `repository_selection`'s items
- `cli/running_git_for_a_transaction`:
  4 uses,
  of `start_marker`'s and `alias_value`'s items
- `cli/running_git_push_until_it_ends_or_stalls`:
  1 use,
  of `start_marker`'s items
- `cli/running_policies_and_settling_their_corrections`:
  1 use,
  of `repository_selection`'s items
- `cli/starting_git_and_describing_a_run`:
  3 uses,
  of `chain_starts_record`'s and `start_marker`'s items
- `cli/the_built_in_policies`:
  1 use,
  of `guarded_forwarded_command`'s items
- `cli/the_commit_command`:
  6 uses,
  of `repository_selection`'s items
- `cli/the_hidden_second_git_folder`:
  3 uses,
  of `repository_selection`'s items
- `cli/the_list_of_checks_every_commit_runs`:
  3 uses,
  of `guarded_forwarded_command`'s items
- `cli/the_words_meant_for_this_wrapper`:
  2 uses,
  of `management_arguments`' items

The six pairs the entry folder still has with other folders
(`after_commit_work_of_the_service`,
`making_a_clone_of_a_worktree_with_zfs`,
`merging_without_touching_your_files`,
`rerunning_a_merge_word_by_word`,
`the_references_kept_for_unlanded_commits`,
`working_out_what_a_typed_push_would_send`) stand because the items they name stand in files that stay:
`invocation/action.rs`,
`invocation/management_service_repository_selection.rs`,
`lock/index_writer_forward_run_types.rs`,
`worktree_copying/worktree_copy_forward.rs` and `worktree_copying/worktree_copy_forward_outcome.rs`.

- `invocation/repository_selection.rs`:
  its row `repository_selection` in `doc/planning/cli-git-source-layout-groups.json` named
  `cli/what_happens_when_you_type_a_command`,
  and names `cli/the_words_meant_for_this_wrapper` now.
  Its own What line:
  "The global options that select the repository one invocation works on,
  as the arguments that name it by absolute paths."
  The receiving folder's sentence:
  "The control words that only this wrapper understands,
  and which worktree a command targets."
  Why it belongs there:
  `--git-dir` and `--work-tree` are words this wrapper reads and resolves itself,
  and what they choose is the worktree a command targets,
  which is that folder's second half.
  It carries 16 uses of the entry folder by five of the twelve,
  and 3 more by `merging_without_touching_your_files` and `rerunning_a_merge_word_by_word`,
  whose pairs stand through other files.
- `invocation/management_arguments.rs`:
  its row `management_arguments` named `cli/what_happens_when_you_type_a_command`,
  and names `cli/the_words_meant_for_this_wrapper` now.
  Its own What line:
  "The grammar of `git monochromatic-git-policy-cli <command>`,
  the wrapper's own management namespace."
  The receiving folder's sentence is the one quoted above.
  Why it belongs there:
  the words it parses are the ones only this wrapper understands,
  which is that folder's first half;
  its 2 uses by `the_words_meant_for_this_wrapper` end that pair with the five rows beside it.
- `invocation/guarded_forwarded_command.rs`:
  its row `guarded_forwarded_command` named `cli/what_happens_when_you_type_a_command`,
  and names `cli/rules_about_where_a_command_may_run` now.
  Its own What line:
  "The guarded decision about the command a forwarded invocation really runs,
  ordinary Git alias expansion included."
  The receiving folder's sentence:
  "Rules that say a command may run only in a certain kind of worktree."
  Why it belongs there:
  its guard is the rule that decides whether a command runs at all,
  and the alias expansion it resolves is what Git really runs,
  which is what that folder's rules are about.
  Its 4 uses by `the_built_in_policies` and `the_list_of_checks_every_commit_runs` end those two pairs.
- `invocation/start_marker.rs`:
  its row `start_marker` named `cli/what_happens_when_you_type_a_command`,
  and names `cli/finding_the_real_git_program` now.
  Its own What line:
  "The marker every start of the real Git carries:
  its value,
  the way it is read back,
  and the one lookup of it in an environment."
  The receiving folder's sentence:
  "Finds the real `git` on the computer and checks its version."
  Why it belongs there:
  the marker is written by every start of the real Git and read by the guard of a wrapper started as Git,
  both of which are that folder's,
  and its own Why line names the builders that start Git as the speakers of that text.
  Its 11 uses by four of the twelve end those four pairs with the rows beside it.
- `invocation/chain_starts_record.rs`:
  its row `chain_starts_record` named `cli/what_happens_when_you_type_a_command`,
  and names `cli/finding_the_real_git_program` now.
  Its own What line:
  "The marker the last wrapper start wrote for its Git,
  carried in a small memory file whose descriptor every child inherits."
  The receiving folder's sentence is the one quoted above.
  Why it belongs there:
  it is the record the same guard reads when a launcher has cleared the environment,
  so it stands with the marker and the guard that read it.
  Its 5 uses by `finding_the_real_git_program` and `starting_git_and_describing_a_run` end those two pairs.
- `invocation/alias_value.rs`:
  its row `alias_value` named `cli/what_happens_when_you_type_a_command`,
  and names `cli/running_git_for_a_transaction` now.
  Its own What line:
  "The value of a Git alias:
  the value Git keeps,
  read from one `git config --null --list`;
  that value split the way Git splits it;
  and the words of a `!` shell alias's value."
  The receiving folder's sentence:
  "Runs real Git for a commit,
  with its limits and the rules for running a step again."
  Why it belongs there:
  the reading of an alias is one captured Git query,
  which is that folder's own act,
  and it has no other folder as a reader.
  Its 3 uses by `running_git_for_a_transaction` end that pair.
- `repo_read/the_switch_that_turns_the_answers_off.rs`:
  it had a decided row of its own in `layout-placement/decided/native__repo_read.json`,
  which named `cli/answering_questions_without_starting_git`,
  and names `cli/finding_the_git_folders` now,
  with its `why` rewritten:
  "It is the switch that says whether the in-process readers run at all,
  which the reader that finds the Git folders without starting Git asks before it answers,
  and every file that asks it is a caller of this one."
  Its own What line:
  "The environment switch that turns the in-process answers off,
  and the overlay entry a control writes to set it."
  The receiving folder's sentence:
  "Finds the Git folder and the shared Git folder of a command without starting Git."
  Why it belongs there:
  its own Why line says "The switch belongs to neither" of the two files that used to hold it,
  and what it decides is whether the in-process readers run,
  which is the finding of the Git folders that folder does.
  It ends one pair:
  `cli/answering_questions_without_starting_git` with `cli/finding_the_git_folders`,
  which stood with 3 uses by `finding_the_git_folders` of what the switch defines,
  in `repo_read_layout.rs`,
  `repo_read_layout_beside_a_pathspec_mode.rs` and `repo_read_layout_from_identity.rs`,
  and 7 the other way;
  the move takes those 3,
  and the 7 stand.
  The decided row's old `why` named the folder it left,
  which this round mends.
- `foundation/standard_error_descriptor.rs`:
  its row `standard_error_descriptor` named `fix-packages-after-copying-a-folder/repairing_installed_packages`,
  and names `text-time-and-log-line-formats/lines_printed_for_the_person` now.
  Its own What line:
  "The process's own standard error descriptor as a stream,
  written without Rust's shared standard-error lock."
  The receiving folder's sentence:
  "Debug and warning lines written on standard error without making the writer wait for the reader,
  and how many older copies of a log are kept."
  Why it belongs there:
  it is the unlocked standard-error stream every warning of that folder is written through,
  and its own Why line names the ceiling the warning thread is abandoned at,
  which is that folder's own subject.
  The pair it was chosen to end,
  `fix-packages-after-copying-a-folder/repairing_installed_packages` with
  `text-time-and-log-line-formats/lines_printed_for_the_person`,
  stood on `main` at `32b2d9e7bc` with 1 use by `lines_printed_for_the_person` of what the descriptor defines,
  in `diagnostic_lines_off_the_calling_thread.rs`,
  and 12 the other way,
  of `diagnostic_log`,
  and the tracing layer took that 12 before this branch was made,
  so the row ends no pair and stands on its two sentences.

### Why the row's crate is the receiving library's

`fix-packages-after-copying-a-folder` and `text-time-and-log-line-formats` are both library crate names of the
placement data,
and the second folds into the program while the first is lifted.
A row's folder is read as `crate/folder`,
so a row that kept the old crate name and wrote the receiving folder's
own key would name no target folder the data holds.
Measured both ways on the two arms of the mover's dry run:
with the receiving library's own crate the file is placed in
`waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/standard_error_descriptor.rs`
and the run reads `placements: 4561 placed, 7 refused`;
with the old crate kept and the receiving key written whole,
the file lands at
`fix_packages_after_copying_a_folder/text-time-and-log-line-formats/lines_printed_for_the_person/standard_error_descriptor.rs`
and the run reads `placements: 4561 placed, 8 refused`,
the extra refusal being
"The target folder 'text-time-and-log-line-formats/lines_printed_for_the_person' of 'foundation' receives material
and the caller handed it no sentence for its top doc,
so its index opens with the marker".
So the row keeps a library's crate,
as the brief asks,
and that crate is the one the receiving folder's key names.

## The rules the round applies

`AGENTS.md`,
rule `LYL`:
"Two source folders never use each other,
and the package's lint fails when a folder's `uses/` folder of links and its code disagree."

The plan's section "Round 9's real size:
the folder loop,
and the group level the move must create":
"A pair of folders whose files share no file loop is ended by a placement row,
which costs a move of that file and no change of code."
A row costs the move of a file and no change of code,
which is why this round writes data only.

The decision that switched the layout rules on:
"The loops and mutual uses that exist today go on an allow-list that may only shrink,
so new code cannot add one,
and later rounds untangle the crate folder by folder."
That allow list's lines are the source tree's own uses,
which no file move of this round changed;
the thirteen pairs that leave are pairs of target folders,
and the lines that record them are the move's to write and round 9's to withdraw.

## What the mover reads of the eight

`mise run //package/git-policy/cli:native:move:every-source-folder -- --dry-run`,
run on a clone of `main` at `99c6d34038` and on a clone of this branch at `207c459ff5`,
each handing the command all five paths (`--crate-root`,
`--repository-root`,
`--data`,
`--decided`,
`--target-tree-files`) because its data paths default from its own crate root,
reads the same closing lines on both arms and exits 0 on both:

```text
folders: 70 read, 0 refused, 0 already at their target, 4 not in this crate, 0 left, 0 unnamed
placements: 4561 placed, 7 refused
```

`main` moved once more while this round ran,
and that move took the round that owns the mover,
so these figures are that round's mover and not the one the first readings met:
`main` at `a04a59f34c` refused 46 of 4,459 files and named one folder `UNNAMED`,
and `main` at `99c6d34038` refuses 7 and names none.
The two arms at `99c6d34038` differ in 26 content lines of 72,
and every one of them is a target line of the eight files or their five sidecars:
no refusal line differs at all.

Each of the eight stands in the folder its row names on this branch,
and stood in the old one on `main`:

- `repository_selection.rs`:
  `what_happens_when_you_type_a_command/` before,
  `understanding_the_git_command_you_typed/the_words_meant_for_this_wrapper/` now
- `management_arguments.rs`:
  `what_happens_when_you_type_a_command/` before,
  `understanding_the_git_command_you_typed/the_words_meant_for_this_wrapper/` now
- `guarded_forwarded_command.rs`:
  `what_happens_when_you_type_a_command/` before,
  `rules_about_what_a_command_may_do/rules_about_where_a_command_may_run/` now
- `start_marker.rs`:
  `what_happens_when_you_type_a_command/` before,
  `running_the_real_git_program/finding_the_real_git_program/` now
- `chain_starts_record.rs`:
  `what_happens_when_you_type_a_command/` before,
  `running_the_real_git_program/finding_the_real_git_program/` now
- `alias_value.rs`:
  `what_happens_when_you_type_a_command/` before,
  `running_the_real_git_program/running_git_for_a_transaction/` now
- `the_switch_that_turns_the_answers_off.rs`:
  `running_the_real_git_program/answering_questions_without_starting_git/` before,
  `reading_what_git_saved_on_disk/finding_the_git_folders/` now
- `standard_error_descriptor.rs`:
  `fix_packages_after_copying_a_folder/repairing_installed_packages/` before,
  `waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/` now

Their five sidecars follow them (`standard_error_descriptor_tests.rs`,
`chain_starts_record_tests.rs`,
`management_arguments_tests.rs`,
`repository_selection_tests.rs`,
`guarded_forwarded_command_tests.rs` among them),
and no refusal line names a file this round placed.

### Every file the dry run refuses, and why

7 lines on each arm,
and the same 7 on both:

- `'testing/fixture_repository_copy_tests.rs' has no placement:
  no row of the planning data, no module of its folder whose name it begins, no one target for its folder,
  and no row in `layout-placement/decided/`;
- the same refusal for `'worktree_copying/one_mended_command_of_each_program_tests.rs'`;
- the same refusal twice for `'testing/fixture_root_taking_any_name_of_unit_tests.rs'`;
- `The index of 'testing' holds the line 205 that this reading cannot split, because it names no placed module`;
- `The index of 'testing' holds the line 269 that this reading cannot split, because it names no placed module`;
- `The index of 'worktree_copying' holds the line 883 that this reading cannot split, because it names no placed module`.

None of the 7 is a file this round placed,
none names a folder this round touches,
and none differs between the arms.

## What the round left alone

No target folder this round names stands yet,
so no folder holds a `uses/` folder of links,
and `src/invocation`,
`src/repo_read` and `src/foundation` hold none either:
the tool that writes them,
`bin/native-write-uses-links.ts`,
writes a link only inside a folder that stands,
and round 9 owns those links.
`layout-allow-list/file-rule.txt` and `layout-allow-list/folder-rule.txt` name no folder this round touches,
so no line left either.
A link and its allow-list line leave with the last use of it,
and no use of this round's ended pairs stands after the move.

## What was not verified

- No file moved,
  so nothing here shows what the tree reads like after the move;
  round 7's sweep is what moves the files,
  and the dry run above is what this round could check without it.
- The ordering with the round that owns the mover is now on `main`,
  not in a merge to come:
  `fix/git-policy-cli-the-mover-places-a-sidecar-with-no-subject-two-indexes-on-one-target-and-needs-no-further-change`
  reached `main` as `99c6d34038` while this round ran.
  This branch merged that `main` with no conflict in either data file,
  and both sides' rows stand:
  its `native/repo_read/reader_fsmonitor_tests.rs` row and this round's switch row are both in
  `layout-placement/decided/native__repo_read.json`,
  and the seven planning rows are where this page says.
- The closing lines of the mover's dry run on `main` are this round's own reading at `99c6d34038`,
  not the figures an earlier note quoted from `1c3cfb16e1`
  (`placements: 4460 placed, 45 refused`),
  because `main` moved between the two.
- The pair the standard error descriptor's row was chosen to end no longer stands on `main` at `99c6d34038`,
  so this page cannot show that row ending a pair;
  what it shows is the row's two sentences
  and the pair's uses as they stood at `32b2d9e7bc`.
