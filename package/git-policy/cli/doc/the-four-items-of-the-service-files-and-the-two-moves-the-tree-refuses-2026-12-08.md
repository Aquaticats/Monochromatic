# The four items of the service files, and the two moves the tree refuses

Unapproved and non-final:
the owner declares completion.
Written by the round `git-policy-cli-four-items-move-into-the-two-service-files-after-the-push-retry-round-and-two-pairs-end`,
run 1.
This page is for the round that writes this wave's placement rows,
for the round that moves the constant or the check it names,
and for the session planning the next slice of the untangling.
A path below stands under `package/git-policy/cli/`,
and every count is the reading of `mise run //package/git-policy/cli:split:loops`,
whose log is named beside it.

## What the brief asked for

Four items were to be defined once,
each in the file the brief named,
so that two pairs of target folders stop using each other:

- `WatchedRepositories` (`src/landing/service_claim_watch_watched_repositories.rs:58`) and `watched_repositories` there at `:126`,
  into `src/service/service_files_of_a_stopped_instance_journal_entries.rs`;
- `WATCH_DIRECTORY` (`src/landing/service_claim_watch.rs:132`) into `src/service/service_server.rs`;
- `is_a_drawn_tree` (`src/shadow/shadow_drawn.rs:185`) into `src/service/service_server.rs`.

The first move is made and the other two are not.
What each one does to the tree is measured below.

## What the command reads, arm by arm

- `main` as the round found it (`35e012912b`):
  77 pairs of target folders,
  20 of them ended by a change of code and 57 by a row,
  three loops between files holding 11 of the 2577 release files,
  one loop between target folders holding 111 of the 126 the data gives,
  and one loop between groups holding 35.
  The log is `before-split-loops.log`.
- after the first move:
  the same 77 pairs,
  the same three loops holding 11,
  and the same folder and group loops.
  The log is `after-move-1-split-loops.log`.
- the second move as the brief names it:
  77 pairs,
  but 34 ended by a change of code and 43 by a row,
  and four loops between files holding 36.
  The log is `after-move-2-split-loops.log`.
- the third move as the brief names it:
  78 pairs,
  one pair that `main` does not hold,
  and four loops between files holding 18.
  The log is `move-3-attempt-split-loops.log`.
- the third move into `src/service/service_server_scratch_trees_of_a_group.rs` instead:
  77 pairs,
  20 ended by a change of code and 57 by a row,
  and three loops holding 11,
  which is every count of `main`.
  The log is `move-3-variant-split-loops.log`.
- `main` as it stood after this round merged it (`4d944f46bc`):
  74 pairs,
  20 ended by a change of code and 54 by a row,
  three loops between files holding 11,
  a folder loop holding 111 of 126,
  and a group loop holding 35.
  The log is `after-merge-main-arm-split-loops.log`.
- `main` at the round's last merge (`7cb5f75659`,
  which holds the first lift of the crate split and the three waits of that evening):
  73 pairs,
  19 ended by a change of code and 54 by a row,
  two loops between files holding 7,
  a folder loop holding 111 of the 125 the data gives,
  and a group loop holding 35.
  The log is `final2-main-arm-split-loops.log`.
- this branch's merged tip (`ce2a211d9d`,
  which holds `7cb5f75659`):
  the same 73 pairs,
  none gone and none new,
  the same two loops,
  and the same folder and group loops,
  with one pair's use counts moved by the first move alone.
  The log is `final2-tip-split-loops.log`.

The first five arms are readings of `35e012912b` and of that commit with one move made,
and each was taken before the round merged `main` again,
except the last two,
which are readings of the merged tip itself.

## Why the second move is not made

```text
service_server.rs
  uses service_server_after_commit_work_start.rs
  uses service_server_work_loop_awaiting.rs
  uses landing/service_work_run_round.rs
  uses landing/service_round.rs
  uses landing/service_work.rs
  uses landing/service_work_worktree_upkeep.rs
  uses worktree/worktree_remove_hand_over_service_removal.rs
  uses worktree/worktree_removal_clears_the_pool.rs
  uses service_unit_folders_and_the_worktree_of_an_instance.rs
  uses service_server.rs   (the edge this move adds, for WATCH_DIRECTORY)
```

`WATCH_DIRECTORY` has four readers.
One is `src/service/service_files_of_a_stopped_instance_journal_entries.rs`,
which the placement data puts in `cli/naming_the_service_of_one_worktree`.
Three are in `cli/the_service_program`:
`service_server.rs`,
`service_server_land_group_the_answers_to_a_batch.rs` and `service_unit_folders_and_the_worktree_of_an_instance.rs`.
The move adds exactly one file use,
from the last of those to `service_server.rs`,
and the chain above already runs back to it,
so the move closes one loop of 25 files.

That loop costs the untangling 14 pairs of target folders:
each is ended by a row today and by a change of code after the move.
They are:

- `cli/after_commit_work_of_the_service` with `cli/making_a_worktree_quickly`,
  with `cli/naming_the_service_of_one_worktree`,
  with `cli/pushing_what_the_commit_service_saved`,
  with `cli/removing_a_linked_worktree`,
  with `cli/repairs_the_service_runs_for_a_new_worktree`,
  with `cli/the_snapshots_a_removal_takes_before_it_goes`,
  and with `cli/work_left_for_the_service_to_finish_later`;
- `cli/landing_commits` with `cli/naming_the_service_of_one_worktree`,
  and with `cli/the_service_program`;
- `cli/naming_the_service_of_one_worktree` with `cli/the_service_program`;
- `cli/pushing_what_the_commit_service_saved` with `cli/the_service_program`;
- `cli/the_hidden_second_git_folder` with `cli/the_service_program`;
- `cli/making_a_worktree_quickly` with `cli/removing_a_linked_worktree`;
- `cli/removing_a_linked_worktree` with `cli/the_snapshots_a_removal_takes_before_it_goes`.

A file of the same target folder that may hold the constant is one that reaches none of its four readers.
That was read from the tool's own use list on `35e012912b`,
by following every use from a candidate file and asking whether a reader is reached.
`service_server.rs`,
`service_server_serve_settings.rs`,
`service_own_worktree_gone_and_the_stop_of_its_socket.rs` and `service_server_own_worktree_question.rs` do.
The files of the folder that do not are `service_address_of_a_worktree.rs`,
`service_address_takeover_claim.rs`,
`service_ended_through_a_pinned_handle.rs`,
`service_files_a_gone_instance_left.rs`,
`service_is_gone_after_a_stop.rs`,
`service_own_socket_of_a_retire_that_served_nothing.rs`,
`service_plans_of_a_gone_repository.rs`,
`service_queue_received_on_the_runtime.rs`,
`service_reply.rs`,
`service_repository_scratch_sweep.rs`,
`service_runtime_build_report.rs`,
`service_scratch_release_removal.rs`,
`service_scratch_trees_of_queued_requests.rs`,
`service_server_accept_connections_as_tasks.rs`,
`service_server_batch_and_idle_limits.rs`,
`service_server_batch_read.rs`,
`service_server_connection_handling.rs`,
`service_server_connection_handling_one_message.rs`,
`service_server_connection_handling_the_note_of_a_stuck_landing.rs`,
`service_server_connection_handling_the_wait_of_a_commit.rs`,
`service_server_connection_handling_what_every_connection_shares.rs`,
`service_server_connection_handling_whose_message_it_is.rs`,
`service_server_earlier_release_units.rs`,
`service_server_earlier_release_units_the_stop.rs`,
`service_server_land_group_answer_log.rs`,
`service_server_land_group_owed_pushes.rs`,
`service_server_land_group_the_words_a_client_waits_with.rs`,
`service_server_log_file_of_an_instance.rs`,
`service_server_pid_note_of_an_instance.rs`,
`service_server_queue_types_and_send.rs`,
`service_server_scratch_trees_of_a_group.rs`,
`service_server_shutdown_after_a_stop.rs`,
`service_server_socket_binding.rs`,
`service_server_start_by_the_wrapper.rs`,
`service_server_start_greeting.rs`,
`service_server_start_spawns_a_detached_process.rs`,
`service_server_start_through_the_manager.rs`,
`service_server_start_what_a_start_needs.rs`,
`service_server_work_loop_awaiting_storage_steps.rs`,
`service_shadow_draw.rs`,
`service_shadow_pool_fill.rs`,
`service_signal.rs`,
`service_stop_clauses_of_a_note_it_could_not_prove.rs`,
`service_sweep_of_the_markers_at_the_stop.rs`,
`service_warm_request.rs`,
`service_warm_request_control_window.rs`,
`the_earlier_releases_unit_files_and_their_markers.rs` and `the_program_link_a_service_unit_runs.rs`.

That list is a measurement and not a decision.
Which of them names a folder of the journal is the session's to choose,
and `service_plans_of_a_gone_repository.rs` is the closest fit,
because its own subject is what a gone repository's journal still holds.
A row ends the pair `cli/naming_the_service_of_one_worktree` with `cli/the_service_program` only if it moves the file the constant comes to stand in,
because the journal's reader in the naming folder names the constant,
and that pair already stands.

## Why the third move is not made as the brief names it

```text
service_server.rs
  uses service_server_accept_connections_as_tasks.rs
  uses service_server_connection_handling.rs
  uses service_server_connection_handling_one_message.rs
  uses service_protocol_decode_lines_to_messages.rs
  uses service_server.rs   (the edge this move adds, for is_a_drawn_tree)
```

`is_a_drawn_tree` has three readers:
`service_protocol_decode_lines_to_messages.rs`,
`service_server_scratch_trees_of_a_group.rs` and `service_client_shadow_hand_out.rs`.
`service_server.rs` reaches the first of them already,
so the move closes one loop of 7 files,
and it opens one pair of target folders that `main` does not hold.

`service_server_scratch_trees_of_a_group.rs` is the file of the same target folder whose own subject is the trees one group's requests name,
and the move there keeps every count of `main`.
This round does not take it,
because it breaks the order the top doc of `src/service/mod.rs` gives.
That file would have to stand above `service_protocol_decode_lines_to_messages.rs`,
while its own dependencies,
`service_scratch_release_removal.rs` and `service_server_queue_types_and_send.rs`,
stand below that reader in the list,
which is one total order.
`rust/file-order-in-folder` reports that finding on the variant,
and reordering the list is a change to a file that many rounds edit,
which this round does not make.

The item needs the name prefix of a drawn tree,
which is `DRAWN_PREFIX` in `src/shadow/shadow_drawn.rs`,
and it reads `drawn_root_for` there,
so a home outside `src/shadow/` reads a constant that is private today.
Widening it to `pub(crate)` takes no line of `source_guard/items_nameable_from_outside_release.txt`,
which lists bare `pub` items alone.

## The pair the first move leaves standing

`cli/after_commit_work_of_the_service` with `cli/naming_the_service_of_one_worktree` stands after the first move,
and the tool says why.
The two uses the move takes away,
2 to 0 in the direction naming to after-commit,
are replaced by five uses the moved reader's own body makes to the folder it left.
On `ce2a211d9d` they are:

- `WATCH_EXTENSION`,
  `decode` and `read_file`,
  of `landing/service_claim_watch_note_format.rs`;
- `notes_of`,
  of `landing/service_claim_watch_watched_repositories.rs`;
- `work_directory`,
  of `landing/service_work_acceptable_records_and_claims.rs`.

The other direction of the pair is 5 uses to `service/service_instance.rs`,
so a row that moves that file into `cli/after_commit_work_of_the_service` ends the pair whatever those five uses do.

`cli/the_hidden_second_git_folder` with `cli/the_service_program` stands as `main` has it,
3 uses one way and 16 the other,
because the third move is not made.

## What the first move changed

`WatchedRepositories` and `watched_repositories` moved word for word into `src/service/service_files_of_a_stopped_instance_journal_entries.rs`,
with the two private helpers that `watched_repositories` alone reads,
`name_of` and `holds_work_a_look_would_read`.
`notes_of` stays in `src/landing/service_claim_watch_watched_repositories.rs` and is `pub(crate)` there,
because `named_repositories` reads it and the receiving file would cross `rust/max-lines` if it came along:
the linter printed 308 code lines against a limit of 300 with it in the file,
and the helper holds 17 code lines.
`named_repositories` keeps its file,
its name and its body.
Two lines of `source_guard/items_nameable_from_outside_release.txt` changed module path and kept their kind and name,
`enum WatchedRepositories` and `fn watched_repositories`,
now under `service::service_files_of_a_stopped_instance_journal_entries`.

The branch's second commit restores the two lines of that list which the first commit moved a commit ahead of their items,
`landing::service_claim_watch const WATCH_DIRECTORY` and `shadow::shadow_drawn fn is_a_drawn_tree`.
Between the two commits the guard `source_guard/nothing_becomes_nameable_from_outside_tests` reads a name with no line,
and a line that names nothing.
The second commit closes that seam.

The first commit of the branch did not build,
and the rented machine said so:
it left two imports of `notes_of` pointing at each other,
and the code span ``error[E0603]: function import `notes_of` is private``
at that file's line 25 closed the first check.
Commit `b14599ea2e` removes the import,
and its check log is `rented-check-at-b14599ea2e.log`.

## The six runs, and what they measured

All six were made on one commit,
`2b312678d4`,
which holds `main` at `c9ea5f6d92`,
the commit that holds the sixteen moved items of that evening,
and this branch's own five commits:
every log's `sources changed since the last unpack` line names files of that merge and of this round,
and none was made on an older commit.

- check,
  every target:
  exit 0,
  `rented-check-at-2b312678d4.log`,
  `Finished` in 43.68 s and in 15.34 s (the fuzz sidecar).
- clippy,
  every target with warnings denied:
  exit 0,
  `rented-clippy-at-2b312678d4.log`,
  `Finished` in 59.62 s.
- format check,
  `mise run //package/git-policy/cli:format:rust -- --check`:
  exit 0,
  `format-check-at-2b312678d4.log`,
  which prints its task line and nothing else.
- the whole library target:
  12563 tests run,
  12563 passed (1 slow),
  61 skipped,
  exit 0,
  `rented-library-whole-at-2b312678d4.log`,
  and no `FAIL` line in it.
- the whole `source_guard` module:
  312 tests run,
  312 passed,
  exit 0,
  `rented-source-guard-again-at-2b312678d4.log`.
- the whole executable target:
  1567 tests run,
  1567 passed (5 slow),
  4 skipped,
  exit 0,
  `rented-binary-whole-at-2b312678d4.log`.

The module of the test file this round changed,
`landing::service_claim_watch::tests`,
holds 23 `PASS` lines in the library's log,
which is the file's own count of controls.
The two folders this round's files stand in read 1205 `PASS` lines under `landing::` and 544 under `service::`,
of which `service::service_files_of_a_stopped_instance::` holds 24 and `service::service_server::` 24.

A red run is kept beside these,
and it is not this round's:
the whole executable target at `ce2a211d9d`,
the commit before the last merge,
read `1566 passed, 1 failed, 4 skipped` and exit 100
(`rented-binary-whole-at-ce2a211d9d.log`).
The control is
`worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`,
at `src/binary/binary_worktree_removal_held_commit_tests.rs:1526:13`,
and its own text says the removal was kept because process 2230007 (`git`)
could not be proven not to hold a file in the worktree,
the kernel refusing this account the files it holds open.
That control passed in the whole executable run on `e6691795b7`,
the crate's only changed files between `15f9e6cc92` and `7cb5f75659` are test files,
and the same control passed alone on `ce2a211d9d`
(`rented-binary-one-control-at-ce2a211d9d.log`,
`1 test run: 1 passed`).
