# The ten files a round of placement rows gave another target folder, and the six files it left where they were

Status:
unapproved and non-final.
Only the owner declares completion.
Every row here is the coordinating session's to answer for,
under the owner's "Make decisions yourself until after the split.",
and each is open to the owner's veto:
a veto of one move is that file's row put back.

This page continues
`the-nine-files-a-round-of-placement-rows-gave-another-target-folder-and-the-eight-pairs-it-ended-2026-12-08.md`
and,
through it,
`the-files-a-round-of-placement-rows-gave-another-target-folder-and-the-files-it-left-2026-12-08.md`,
the two pages beside it in this folder.
It rests on `fed16b9874`,
the commit that puts two of the first run's rows back and holds the ten,
merged with `main` as `922c16abd8` before the readings below were taken.
It was written under the name `the-twelve-files-a-round-of-placement-rows-gave-another-target-folder-and-the-four-it-left-2026-12-08.md`
and is renamed here,
because its reader held two of the twelve rows and they went back:
its title and its lists now say what the round left standing.
A placement row says which target folder the tool that moves folders will later put a source file in.
No file moved with this round:
this round writes rows and nothing else,
and no Rust file and no file of `bin/` changed.

A path below is written as it stands under `package/git-policy/cli/src/`.

## What the command reads before and after

`mise run //package/git-policy/cli:split:loops` on the merged tree with `main`'s data as it stands read
91 pairs of target folders that use each other,
20 of them ended only by a change of code and 71 by a placement row,
three loops between files holding 11 of the 2,576 release files,
one loop between target folders holding 110 of the 126 folders the placement data gives the release files,
and one loop between groups of 34 groups,
and it exited 1.
With the rows it reads 84 pairs,
20 ended by a change of code and 64 by a placement row,
with those three loops,
that folder loop and that group loop holding the same sets,
and it exits 1.
The first run of this round ended eight pairs here;
seven stand gone now,
because the row of `commit_build_part_durations` went back and
`cli/the_commit_command` with `cli/the_hidden_second_git_folder` came back with it.

The seven pairs it reads as gone are:

- `cli/after_commit_work_of_the_service` with `cli/the_references_kept_for_unlanded_commits`
- `cli/asking_the_commit_service_to_save_a_commit` with `cli/the_service_program`
- `cli/finding_the_git_folders` with `cli/reading_saved_commits_and_files`
- `cli/holding_the_index_lock_for_the_commit_service` with `cli/log_lines_of_the_commit_service`
- `cli/landing_commits` with `cli/log_lines_of_the_commit_service`
- `cli/log_lines_of_the_commit_service` with `cli/work_left_for_the_service_to_finish_later`
- `cli/the_commit_command` with `cli/uploading_large_files`

No pair is new,
each of them read against the whole graph with the command's own uses and the pairs counted again.

Three further readings stand where they stood.
`mise run //package/git-policy/cli:split:left` prints the same thirteen lines before and after,
round 7's among them,
which reads 2,705 files and 2,642 of 2,705 release files standing at another path than the whole path
their placement names,
1,797 sidecars of which 1,757 stand at another folder than their placement names,
and 73 of the 80 old index files in a folder the move has emptied;
round 5 reads 1,863 paths with 171 naming the program,
round 10 reads one entry,
round 11 reads five entries,
and round 9 reads not done with 956 findings tolerated.
`mise run //package/git-policy/cli:native:move:every-source-folder -- --dry-run` reads 66 folders,
refuses 2,
names 2 folders its order does not name and 4 that are not in this crate,
and places 4,480 files with 48 refused on both arms,
and the only lines of its output that differ are the ten files' targets,
the nine files that follow a subject or a split rule,
and no refusal line.
The 28 unit test files of `bin/` that read the placement data or the group file pass,
with no case failing.

The tool that writes a folder's `uses/` links,
`bin/native-write-uses-links.ts`,
writes a link only inside a folder that stands.
Its dry run reads 956 entries,
340 of them its own,
and would write 15 links with 325 refused and no fault,
and none of the 15 names a target folder this round's rows give a file:
no file moves with this round,
so the target folders do not stand yet,
and the links stay with round 9,
which owns them.

## The files whose row names another folder now

- `landing/service_work_common_directory.rs`:
  its row `service_work_common_directory` named `cli/after_commit_work_of_the_service`,
  and names `cli/finding_the_git_folders` now.
  The pair its move ends:
  `cli/after_commit_work_of_the_service` with `cli/the_references_kept_for_unlanded_commits`.
  Why it belongs there:
  Its doc names the common Git directory a drain looks at and whether that directory belongs to a bare repository,
  read from a linked worktree's `commondir` file and from the answer `core.bare` gives;
  that is the receiving folder's shared Git folder,
  and `common_directory_of_a_git_directory`,
  which stands there,
  answers the same question,
  while the folder it leaves holds the work a service does after a landing.
- `repo_read/repo_read_object_format.rs`:
  it had no row,
  and the split rule joined `repo_read_object`'s row,
  which named `cli/reading_saved_commits_and_files`;
  its own row names `cli/finding_the_git_folders` now,
  with the file name `repo_read_object_format`.
  The pair its move ends:
  `cli/finding_the_git_folders` with `cli/reading_saved_commits_and_files`.
  Why it belongs there:
  Its doc names the object name hash a repository's configuration selects and the name and length each one gives,
  which is the repository format the layout read reports;
  the four `repo_read_layout` files of that folder are the users that make this pair,
  and its own why says the readers must agree with the format the layout read found.
  Its other users are object readers:
  47 uses by 44 files,
  4 files in the receiving folder,
  6 files in the folder it leaves,
  and 34 files (37 uses) in ten other folders,
  and nine of those ten already name `cli/finding_the_git_folders` in the plan's `target_folder_uses`,
  so the move adds no folder dependency there for them.
- `service/service_client_connect_within_a_bound.rs`:
  its row `service_client_connect_within_a_bound` named `cli/asking_the_commit_service_to_save_a_commit`,
  and names `cli/naming_the_service_of_one_worktree` now.
  The pair its move belongs to:
  `cli/asking_the_commit_service_to_save_a_commit` with `cli/the_service_program`.
  Alone its row does not end that pair:
  with the row of `service_client_listen_and_ask_to_retire` beside it,
  the two together do.
  Why it belongs there:
  Its doc names connecting to the commit service's address and giving up when the socket takes no
  connection within the bound,
  and the receiving folder names the instance whose socket that address is;
  it does not ask the service to save a commit,
  which is the folder it leaves.
- `service/service_client_listen_and_ask_to_retire.rs`:
  its row `service_client_listen_and_ask_to_retire` named `cli/asking_the_commit_service_to_save_a_commit`,
  and names `cli/naming_the_service_of_one_worktree` now.
  The pair its move belongs to:
  `cli/asking_the_commit_service_to_save_a_commit` with `cli/the_service_program`.
  Alone its row does not end that pair:
  with the row of `service_client_connect_within_a_bound` beside it,
  the two together do.
  Why it belongs there:
  Its doc names the lowest steps of the client of the commit service,
  the connect,
  the one line read as a message,
  the bounded write and the ask to retire,
  and its own why says the client and the start of the service both need them,
  so they belong to neither;
  the receiving folder is the one both sides name an instance through,
  and these three files are the only ones that speak to the address it gives.
- `service/service_client_listen_and_ask_to_retire_write_within.rs`:
  it had no row,
  and the split rule joined `service_client_listen_and_ask_to_retire`'s row,
  which named `cli/asking_the_commit_service_to_save_a_commit`;
  its own row names `cli/naming_the_service_of_one_worktree` now.
  The pair its move ends:
  none by itself.
  Why it belongs there:
  Its doc names what became of writing one line into a connection of the commit service and the write itself,
  the piece the file beside it lends its two names through its own door,
  so it stands where that file stands.
- `service/service_journal_record_age.rs`:
  its row `service_journal_record_age` named `cli/log_lines_of_the_commit_service`,
  and names `cli/landing_commits` now.
  The pairs its move ends:
  `cli/landing_commits` with `cli/log_lines_of_the_commit_service`,
  and `cli/log_lines_of_the_commit_service` with `cli/work_left_for_the_service_to_finish_later`.
  Why it belongs there:
  Its doc names how old the record of a batch that landed is and whether a client of it may still read it,
  and the receiving folder holds `service_journal` and the landing whose record this file judges;
  the folder it leaves holds the lines that say where time went in a commit,
  which this file is not.
- `repo_read/repo_read_adapter.rs`:
  its row `repo_read_adapter` named `cli/what_the_wrapper_asks_git_about_a_repository`,
  and names `cli/answering_questions_without_starting_git` now,
  with the file name `answer_shapes_built_from_a_repository_layout` it already carried.
  The pair its move ends:
  none by itself;
  the pair it belongs to,
  `cli/finding_the_git_folders` with `cli/what_the_wrapper_asks_git_about_a_repository`,
  still stands because `landing_location` is left where it stands.
  Why it belongs there:
  Its doc names the shapes the wrapper's existing queries answer with,
  built from an in-process `RepoLayout`,
  which is the receiving folder's answers to those queries;
  the folder it leaves asks Git where the repository is and which worktree a command targets,
  which the adapter does not.
- `landing/service_index_found.rs`:
  its row `service_index_found` named `cli/holding_the_index_lock_for_the_commit_service`,
  and names `cli/finding_who_holds_a_lock_file` now,
  with the file name `what_waiting_for_the_lock_found` it already carried.
  The pair its move ends:
  `cli/holding_the_index_lock_for_the_commit_service` with `cli/log_lines_of_the_commit_service`.
  Why it belongs there:
  Its doc names what an acquisition of the index lock found when it had to wait,
  the marker on the lock,
  its age,
  whether the holder it names is gone,
  running or unknown,
  and which processes have the lock open,
  which is the receiving folder's finding of the programs that hold a lock file;
  the folder it leaves places and holds the lock,
  which this file does not.
- `landing/service_object_questions_left_to_git.rs`:
  its row `service_object_questions_left_to_git` named `cli/landing_commits`,
  and names `cli/state_shared_by_preparing_and_landing_a_commit` now.
  The pair its move ends:
  none by itself;
  with `service_land_settings` it would have ended
  `cli/asking_the_commit_service_to_save_a_commit` with `cli/landing_commits`,
  which still stands because that row is left.
  Why it belongs there:
  Its doc names the object questions a landing and its client ask Git when the in-process object reader
  declines the database,
  its first words naming the two sides it stands between,
  and the receiving folder is the repository state both sides name;
  its users stand on both sides.
- `lfs/lfs_pre_push.rs`:
  its row `lfs_pre_push` named `cli/uploading_large_files`,
  and names `cli/pushing_what_the_commit_service_saved` now,
  with the file name `when_a_push_needs_the_large_file_upload` it already carried.
  The pair its move ends:
  `cli/the_commit_command` with `cli/uploading_large_files`.
  Why it belongs there:
  Its doc names when a push needs the Git LFS upload and the texts the parent prints around it,
  which is a push's decision;
  the folder it leaves uploads the large files,
  which this file does not do itself,
  and the receiving folder is the push the wrapper makes.
  `lfs_pre_push_host_key_refusal`,
  which has no row,
  follows it by the split rule.

## The files the round left where they were

- `commit/prepare_work_spans.rs`:
  its row names `cli/the_commit_command`.
  The pair its move would have ended:
  `cli/running_policies_and_settling_their_corrections` with `cli/the_commit_command`.
  Why it stays:
  Its What line names the named steps of a preparation's own work,
  each with how often it ran and the whole of its time,
  kept until the commit's timing record takes them,
  which is the preparation the folder it leaves holds and the timing record,
  and not the running of policies;
  and `note_span`,
  one of the three items the row would have moved,
  is used by six files of `the_commit_command` beside the two policy files,
  so the brief's ground that its three items are used only by the policy pass holds for two of the three;
  the three timing files use `PrepareSpan`,
  `spans_json` and `drain_spans`,
  not `note_span`.
- `landing/landing_location.rs`:
  its row names `cli/what_the_wrapper_asks_git_about_a_repository`.
  The pair its move would have ended,
  with the row `repo_read_adapter` that is written:
  `cli/finding_the_git_folders` with `cli/what_the_wrapper_asks_git_about_a_repository`.
  Why it stays:
  Its What line names the two `git rev-parse` runs that report the git directory and the index Git would use,
  which is the asking folder's subject,
  and the folder it would join waits for any program's hold on the lock,
  which this file does not do;
  its one user stands in `cli/what_happens_when_you_type_a_command`.
- `landing/service_land_settings.rs`:
  its row names `cli/landing_commits`.
  The pair its move would have ended:
  `cli/asking_the_commit_service_to_save_a_commit` with `cli/landing_commits`.
  Why it stays:
  Its What line names what a landing starts with,
  how many times its batch may be built again and what it reads once before the first build,
  and five of its six users are the landing's own bodies,
  the sixth naming the attempt count in a failure's text;
  the receiving folder's sentence speaks of repository state both sides name,
  and a count of builds and a landing's start values are the landing's own.
- `repo_read/the_switch_that_turns_the_answers_off.rs`:
  it had no row,
  and this round would have given it one,
  with `cli/spellings_that_switch_the_wrapper_off`.
  The pair its move would have ended:
  `cli/answering_questions_without_starting_git` with `cli/finding_the_git_folders`.
  Why it stays:
  A row under `layout-placement/decided/` already places it:
  `decided/native__repo_read.json` sends it to `cli/answering_questions_without_starting_git`,
  and the two readers of the placement data refuse a planning row and a decided row that disagree.
  The control `the two readers of the placement data` was red by name on exactly this file while the row stood,
  which is why the row was withdrawn,
  and this round may not edit a decided row.
  The brief's words that none of the sixteen stands under `decided/` do not hold for this file;
  a later round that wants it in `cli/spellings_that_switch_the_wrapper_off` changes the decided row.

- `commit/commit_build_part_durations.rs`:
  its row stands at `cli/the_commit_command`.
  The pair its move would have ended:
  `cli/the_commit_command` with `cli/the_hidden_second_git_folder`,
  which it ended in the first run and which stands now;
  the pair its move opens:
  `cli/log_lines_of_the_commit_service` with `cli/the_commit_command`.
  Why it stays:
  Its doc names figures kept until the commit's timing record takes them,
  and since `d184d6830c` the record itself,
  `commit_timing`,
  `commit_timing_record_line` and `commit_timing_record_writing`,
  stands in `cli/the_commit_command`,
  so the row would put the figures in a folder the record does not stand in;
  measured on the merged tree,
  the row alone ends one pair and opens that one.
- `landing/side_reference_written_here.rs`:
  its row stands at `cli/landing_commits`.
  The pair its move would have ended:
  none.
  Why it stays:
  Its own first sentence names the landing as the writer of the reference and nowhere names the preparation,
  and a row follows the file's own doc,
  never against it;
  its three users stand in the folder it leaves,
  and this is the same test by which the round declined `service_land_settings` between these two folders.
