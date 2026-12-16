# The waits between the thirteen rounds of the commit service rebuild that have not started

Unapproved and non-final.
Written on 2026-12-03T23:30:30-05:00 by a Pi run on DeepSeek for the coordinating session;
the owner declares completion.
The run changed no file of the repository and committed nothing.
`main` was read in this worktree at `d826b09115`
(its commit time `2026-12-03T23:12:57-05:00`),
which holds the first round's merge `9594600752`;
the second round,
`git-policy-cli-the-first-commit-of-a-worktree-starts-its-service-with-no-service-manager`,
is running and has not merged,
and every wait named "A1" in this table means that round.

## What this table answers, and the rule it applies

Two briefs wait one on the other only when one needs what the other builds,
or when both rewrite the same item:
a function,
a type,
a constant,
a line of a list.
Two briefs that touch one file in places far apart do not wait for each other,
because Git merges them and a merge owner runs a dry merge first.
A file both merely extend,
such as a `mod.rs` list of declarations,
is a merge point and not a wait,
and the merge points are listed in the section "What a merge owner must watch".

Every wait in this table was read against this worktree's `main`:
each file a brief names was opened,
its existing items were read,
and each file:line a brief cites was printed from `main`
(the whole listing is `citations-checked-against-main.txt`,
and the check that each path exists or is new is `files-of-each-brief-and-whether-main-holds-them.md`,
both beside this file).

`main` has taken 597 commits since the base the briefs were written at
(`git rev-list --count b3cd68a4ea..HEAD`),
and of the files these thirteen rounds share only two moved:
`process/a_service_unit_stopped_through_the_accounts_manager.rs` (3 commits)
and `source_guard/items_nameable_from_outside_release.txt` (8 commits)
(`git rev-list --count b3cd68a4ea..HEAD -- <path>` per file).
So every line number a brief gives still holds at this `main`,
except the five D2b's step 1 gives for `process/a_service_unit_stopped_through_the_accounts_manager.rs`:
that file was split by `4b85013fea` into a sibling file of the same folder,
it is 708 lines long here,
`:40` holds an import of `a_locked_holders_own_unit` rather than of `systemd_dbus`,
the bus is imported at `:42` and read at `:395`,
the manager's `active_state` call stands at `:485`,
and `:808` and `:884` are past its end.
D2b runs after D2a and re-reads that file by then in any case,
and no other brief's citation moved.

Where the plan's round letters and the briefs' names meet:
the brief names carry no letter,
so each entry here gives the plan's letter first,
from `doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds.md`.

## The thirteen, in short

Each line:
the plan's letter and the brief's name after `git-policy-cli-`,
then the rounds it waits for as this run reads them.

- A2 `the-services-log-file-has-a-cap-and-the-journal-keeps-the-same-lines-beside-it`:
  waits for A1.
- A3 `the-pid-note-names-the-process-and-only-that-process-is-ever-ended`:
  waits for no round.
- A4 `service-stop-asks-this-worktrees-service-to-leave-and-ends-a-wedged-one`:
  waits for A1,
  A3.
- A5 `a-commit-whose-service-is-frozen-is-served-by-a-fresh-service-at-most-once`:
  waits for A1,
  A3,
  A4,
  B2.
- A7 `the-real-git-the-service-runs-is-recorded-beside-its-own-socket`:
  waits for A1.
- B1 `the-sweep-and-the-is-it-gone-question-read-the-services-own-records`:
  waits for A1,
  A3.
- B2 `a-service-of-a-newer-release-is-kept-and-an-older-one-is-replaced`:
  waits for no round.
- C1 `the-manager-is-an-enhancement-that-never-holds-up-the-commands-own-start`:
  waits for A1,
  A3.
- C2 `an-earlier-releases-units-are-retired-without-provisioning-anything`:
  waits for C1.
- D1 `every-path-that-provisioned-now-asks-the-commands-own-start`:
  waits for A1,
  A5,
  B1.
- D2a `provisioning-the-unit-templates-and-the-unit-writing-guard-are-gone`:
  waits for A1,
  A7,
  B1,
  C1,
  C2,
  D1,
  and the round on issue 6286.
- D2b `the-dbus-client-keeps-only-what-the-forced-removal-and-the-route-read`:
  waits for D2a.
- E1 `the-packages-words-say-what-the-build-does-after-the-rebuild`:
  waits for the other twelve and the two rounds outside this rebuild.

## A2, the log file's cap and the journal's tee

- Waits for,
  and why:
  A1.
  A1 builds `service/service_server_log_file_of_an_instance.rs` and its controls,
  and this round caps that file and tees the journal's lines into it;
  the file does not exist on `main`
  (`files-of-each-brief-and-whether-main-holds-them.md` marks both as new).
- What it changes:
  `service/service_server_log_file_of_an_instance.rs` and its controls (the cap constant the branch typed as
  `LOG_BYTES_KEPT: u64 = 4 * 1024 * 1024`,
  its name function,
  and the emptiness a file past its cap meets);
  `service/journald_native_the_sink.rs` and `journald_native_where_an_entry_goes.rs`
  (the arm that also writes the plain file);
  `service/journald_native.rs`;
  `service/journald_native_tests.rs`
  (`:245` `standard_error_that_is_not_the_journal_keeps_the_plain_line` holds on `main`);
  `service/service_log_lines_off_the_calling_thread.rs` and its controls (the write stays off the commit's thread).
- Not in its `files` array but named in its step 2:
  `binary/binary_commit_timing_tests.rs` (the branch's `:1406`
  `a_service_whose_error_is_a_file_keeps_its_exit_beside_the_journal_entry`).
  No other of the thirteen names that file.
- Who shares an item with it:
  nobody.
  No other brief names a `journald_native*` file or `service_log_lines_off_the_calling_thread.rs`.
- The file's `waits_for` says A1 and so does this table.

## A3, the note that names the service's process

- Waits for,
  and why:
  no round.
  The note's file imports only `process/process_identity.rs`
  (branch `7683cdd75f:package/git-policy/cli/src/native/service/service_server_pid_note_of_an_instance.rs` line 28),
  and the ending imports only the note and `process/member_signalled_through_its_pidfd.rs`;
  `process_identity.rs` and the pidfd module are on `main`,
  and the note's path is `socket_directory.join(instance + ".pid")`,
  which `service_instance.rs` gives without A1.
  The place it is written,
  `service/service_server.rs:141` `serve`,
  takes `ServeSettings`,
  whose `instance` field stands at `service/service_server_serve_settings.rs:50` on `main`.
  So this round could have run beside A1 rather than after it.
- What it changes:
  new `service/service_server_pid_note_of_an_instance.rs`
  (`PID_NOTE_ENDING`,
  `ServerProcess { pid, identity }`,
  `path`,
  `write`,
  `read`,
  `text`,
  `is_still_the_process`,
  `remove`);
  new `service/service_ended_through_a_pinned_handle.rs` (`Ended`,
  `end_the_service`);
  `service/service_server.rs` (the write after the bind,
  its removal on the bind's failure and on every end,
  in `serve` at `:141` and `serve_in_a_landing` at `:156`);
  `service/service_server_tests.rs`;
  `service/mod.rs` (a folder-doc entry and a declaration for each new file);
  `source_guard/items_nameable_from_outside_release.txt` (step 6,
  if a binary control names one of its items,
  which its `files` array does not list).
- Who needs what it builds:
  A4 (`management_service_stop.rs` calls the ending),
  B1 (`service_is_gone_after_a_stop.rs` and `service_units_of_removed_worktrees.rs` read the note),
  A5 (ends a frozen service through it),
  C1 (ends a scope's own service through it).
- Who shares an item with it:
  nobody on `service_server.rs`.
  A1's brief keeps `service_server.rs` for this round,
  A7 keeps `service_main.rs` for itself,
  and the two files are different.
  It shares two lists with other rounds,
  `service/mod.rs` (with B2,
  C1,
  C2,
  D2a,
  D2b) and the `items_nameable_from_outside_release.txt` line region for `service::` (with A1,
  A5,
  B2,
  D1,
  D2a),
  and a list line is not an item.
- The file's `waits_for` says A1;
  this table drops it,
  for the reason in this entry.
  Nothing is lost by keeping the wait,
  because A1 merges first either way.

## A4, `service stop`

- Waits for,
  and why:
  A1 and A3.
  A1:
  the branch's `invocation/management_service_stop.rs` imports `service_host_of_a_worktree::runtime_directory` and
  `service_server_start_by_the_wrapper::{answered, accepts}` (its lines 22 and 26) and neither name exists on `main`
  (both files are new);
  its control `an_address_nothing_answers_on_is_nothing_to_stop` is the address probe A1 writes.
  A3:
  its step 5 ends a wedged service through A3's ending,
  and its control `a_service_that_is_there_and_does_not_answer_is_ended_by_the_note_that_names_it` reads that note.
- What it changes:
  `invocation/management_arguments.rs` (the fourth word in the usage line at `:77` and the meanings at `:97` to `:101`,
  and the parser's word list);
  `invocation/management_arguments_tests.rs`
  (`:373` `the_service_command_takes_only_status_and_settle_earlier_batches` becomes four words and a refused fifth,
  `:353` still refuses a fourth word that is not `stop`);
  new `invocation/management_service_stop.rs` (the ask at the worktree's address,
  the four answers,
  the ending);
  new `invocation/management_service_stop_tests.rs` (six controls,
  branch lines `:55` to `:187`);
  `invocation/mod.rs` (the declaration).
- Who shares an item with it:
  nobody.
  It reads `service/service_client_listen_and_ask_to_retire.rs`
  (`ask_to_retire`,
  `START_WAIT`) and must not touch it,
  which B2 changes only in its words;
  no other brief names `invocation/mod.rs`,
  `management_arguments.rs` or a stop module.
- The file's `waits_for` says A1 and A3,
  and so does this table.

## A5, a frozen service replaced at most once

- Waits for,
  and why:
  A1,
  A3,
  A4,
  B2.
  A1:
  the repair starts this release's server through A1's start.
  A3:
  it ends the frozen process through A3's note.
  A4:
  the words it writes send a person to `service stop`,
  and the control `binary/binary_commit_when_the_service_stops_tests.rs:517` asserts that word,
  which A4 adds.
  B2:
  both rewrite one function,
  `reach_current_untimed` in `service/service_client_reach_service.rs` (`:147`,
  loop `:157` to `:222`),
  and its controls in `service_client_reach_service_tests.rs`
  (A5 replaces `:974` `a_running_unit_that_greets_nothing_is_asked_to_restart_once_and_the_service_is_reached`,
  and B2 adds controls beside `:657`).
  B2 goes first and says so in its step 4.
- What it changes:
  `service/service_client_reach_service.rs` (the arm that ends,
  starts and asks again once,
  in `reach_current_untimed`);
  `service/service_client_reach_service_tests.rs`;
  `service/service_client_reach_service_the_waits_own_steps.rs`;
  `service/service_client_settings_and_watches.rs` (`restart_unit` at `:266` and `:273`,
  the `ManagerWatch::restart` field at `:205`,
  and the literal's `restart: restart_unit` at `:295` inside `manager_watch_for` at `:286`);
  `landing/service_messages_what_a_failure_gives_a_person.rs`
  (`RESTART_COMMAND` at `:35` to `:36` and `RESTART_ONE_UNIT_COMMAND` at `:71` to `:73`);
  `landing/service_messages_of_a_service_that_stopped.rs`;
  `binary/binary_commit_when_the_service_stops_tests.rs`
  (`:466` reversed,
  the branch's `:333`,
  `:541`,
  `:588`,
  and `:517`'s word).
- Not in its `files` array but forced by its own change:
  `source_guard/items_nameable_from_outside_release.txt`,
  whose line `service::service_client_settings_and_watches field ManagerWatch::restart` stands at `:7135`
  and which the surface guard reads
  (`source_guard/nothing_becomes_nameable_from_outside_tests.rs`,
  per the list's own header).
  Dropping the field without dropping that line leaves the guard red.
- Who shares an item with it:
  B2 (`reach_current_untimed` and its control file,
  one order stated:
  B2 then A5);
  D1 (`manager_watch_for`'s literal at `:286` to `:296`,
  which D1 deletes whole:
  the same item,
  one order stated:
  A5 then D1);
  D1 again in `binary/binary_commit_when_the_service_stops_tests.rs`,
  where D1's step 2 adds one control per path beside A5's reversed control.
- The file's `waits_for` says A1,
  A3,
  A4,
  B2,
  and so does this table.

## A7, the real Git recorded beside the socket

- Waits for,
  and why:
  A1.
  Its code reads and writes a file,
  `<instance>.git` beside the address,
  which needs no round;
  its control does,
  because the record is written by a server a command started,
  and only A1 starts one.
- What it changes:
  `invocation/real_git_record.rs` (the record's name and its read,
  beside the unit-text reader at `:79` `service_unit_file`,
  `:113` `recorded_git_path` and `:180` `read_recorded_git`,
  all of which stay until D2a);
  `invocation/real_git_record_tests.rs` (`:114` becomes the record's bound control);
  `invocation/real_git.rs`,
  `invocation/real_git_resolution.rs` (`:46` `read_recorded_git`);
  `service/service_main.rs` (the write at the server's start,
  in `run` at `:291`) and its controls.
- Who shares an item with it:
  D2a deletes the unit-text reader and its control in the same two files.
  One order is stated (A7 then D2a) and it is the right order:
  D2a's deletion is defined against the tree A7 leaves.
- The file's `waits_for` says A1,
  and so does this table.

## B1, the sweep and the "is it gone" question read the service's own records

- Waits for,
  and why:
  A1 and A3.
  A3 is the brief's own wait and it is real:
  the branch's `service/service_is_gone_after_a_stop.rs` line 35 and
  `service/service_files_of_a_stopped_instance.rs` lines 578 to 583 read A3's note,
  and the round's three meanings of "gone" are built on it.
  A1 is added by this table:
  the branch's `service/service_units_of_removed_worktrees.rs` imports `service_server_start_by_the_wrapper::answered`,
  which A1 builds,
  and the brief's own step 5 says the instance folder it writes into is "the one round A1 names".
  The file's `waits_for` names A3 alone,
  so it is narrower than what the brief builds.
- What it changes:
  `service/service_is_gone_after_a_stop.rs` (`service_is_gone`,
  whose only answer on `main` is the manager's `active_state` at `:53`) and its controls (`main`'s four at `:18`,
  `:35`,
  `:60`,
  `:79`,
  and the branch's `a_note_that_names_no_living_process_is_gone`);
  `service/service_units_of_removed_worktrees.rs` (the manager stop at `:405`'s and `:845`'s subjects,
  and the import of `service_provision_loaded_unit_texts::forget` and `service_provision_host_and_manager::Manager`);
  `service/service_files_of_a_stopped_instance.rs` and its controls;
  `service/service_files_of_a_stopped_instance_note_beside_socket.rs` (drops `runtime_unit_dir` at `:26` to `:27`);
  `service/service_instances_with_units_and_their_survey.rs` (drops it at `:30`);
  `service/service_own_socket_of_a_retire_that_served_nothing.rs` (drops `Manager` at `:33` to `:34`);
  `invocation/management_service_stop_units_of_removed_worktrees.rs` and its controls;
  `worktree/worktree_removal_stops_units.rs` and its controls.
- What it is meant to call that does not exist:
  its step 4 names `remove_a_leftover_claim` in `service/service_address_takeover_claim.rs`,
  and the merged A0 round built no such item:
  the file's `pub(crate)` functions are `path` (`:87`),
  `claim` (`:258`) and `claim_seamed` (`:287`),
  with `CLAIM_ENDING` at `:74`.
  Its must-not-touch also forbids it to change that file,
  so the item has to be built in a file of B1's own,
  or the merged round's file has to grow,
  and the coordinating session decides which.
- Who shares an item with it:
  D1 leans on `worktree/worktree_removal_stops_units_tests.rs`'s control
  ("a removed worktree's units are never asked of a manager",
  its step 2),
  so B1 comes first.
  D2a deletes the two test-support files B1's five control files import
  (`service_unit_manager_recorder_test_support.rs` and `service_units_fixture_test_support.rs`,
  which `rg --files-with-matches` finds named by `service_units_of_removed_worktrees_tests.rs`,
  `service_is_gone_after_a_stop_tests.rs`,
  `service_files_of_a_stopped_instance_tests.rs`,
  `management_service_stop_units_of_removed_worktrees_tests.rs` and `worktree_removal_stops_units_tests.rs`),
  and it deletes the two provisioning modules B1's four release files import,
  so D2a also comes after B1.
- The file's `waits_for` says A3;
  this table adds A1 (a name the round calls) and keeps A3.

## B2, a newer service kept and an older one replaced

- Waits for,
  and why:
  no round.
  Every file it names is on `main`;
  the branch's `service/service_release_order.rs` imports nothing of this tree;
  its change to `service/service_client_reach_service.rs` is the keep-or-replace decision in the loop;
  its change to `service/service_server_connection_handling_one_message.rs` is the `Retire` arm at `:176` to `:179`;
  and it carries its two-release control out of round A1's binary file into a test file of its own or into
  `service_client_listen_and_ask_to_retire_tests.rs`,
  as its step 2 says.
  So it could have run beside A1 rather than after it.
- What it changes:
  new `service/service_release_order.rs` (the order of two release texts,
  three answers,
  and the sentence for a text
  that cannot be ordered) and its controls;
  `service/mod.rs` (one folder-doc entry and one declaration);
  `service/service_client_reach_service.rs` (the loop's decision,
  the one place it touches that file);
  `service/service_client_reach_service_tests.rs` (its controls;
  `:657` stays green);
  `service/service_client_listen_and_ask_to_retire.rs` (`ask_to_retire`'s sentence only);
  `service/service_server_connection_handling_one_message.rs` (one ask per life) and a new controls file;
  `source_guard/items_nameable_from_outside_release.txt` (step 7,
  if a binary control names one of its items).
- Who shares an item with it:
  A5,
  in `reach_current_untimed` and its control file (one order stated:
  B2 then A5).
- The file's `waits_for` says A3;
  this table drops it,
  because no file B2 names reads A3's note and its two-release control is carried into its own file.

## C1, the manager as an enhancement

- Waits for,
  and why:
  A1 and A3.
  A1:
  it edits two files A1 creates
  (`service/service_server_start_by_the_wrapper.rs` and `service/service_host_of_a_worktree.rs`),
  and its new module imports `ServiceHost` and `ServerToStart` from them (branch lines 39 and 40).
  A3:
  its control `a_scope_that_made_nothing_answer_ends_its_own_service_and_no_other` and the branch's call
  `end_the_service` inside `if scope_asked` (`:301` to `:313`) end a service through A3's ending.
  The file's `waits_for` also names B2,
  and this table drops it:
  no file C1 names is named by B2,
  and the one path they share,
  `service/mod.rs`,
  carries one declaration of each,
  which is a merge point.
- What it changes:
  new `service/service_server_start_through_the_manager.rs`
  (the gate that reads only this session's own bus,
  `ManagerStart`,
  the ask for a stale scope,
  `end_and_reap_off_the_path`,
  and the two bounds);
  its controls file;
  `service/mod.rs`;
  `service/service_server_start_by_the_wrapper.rs` (the option's seam at `:217` `ask_the_manager`,
  the marker's `pid_note()` and `PID_NOTE_ENDING` import the branch has at lines 34 and 142,
  and the ending call at `:308`);
  its controls file;
  `service/service_host_of_a_worktree.rs` (the named runtime directory and the bus address);
  its controls file.
- Not in its `files` array but named in its step 2:
  the branch's two binary controls,
  `with_a_manager_of_this_session_the_service_is_started_as_its_scope`
  (`binary/binary_service_starts_tests.rs:233`) and
  `with_a_manager_that_does_not_answer_in_time_the_base_starts_the_service` (`:261`),
  which live in the file A1 creates.
- Who shares an item with it:
  A1 and then C2 in `service_server_start_by_the_wrapper.rs` and its controls,
  one chain,
  one file;
  the loop C1 makes,
  since its module imports A1's `ServerToStart` while A1's file gains C1's `ManagerStart`,
  is a use between two files of one folder,
  which the linter reports
  (`package/linter/monochromatic-lint/src/layout_file_order_file_loops.rs`),
  so this round either allow-lists that one use or passes the manager's start as a seam.
- The file's `waits_for` says A1,
  A3,
  B2;
  this table keeps A1 and A3 and drops B2.

## C2, an earlier release's units retired

- Waits for,
  and why:
  C1.
  Its new module imports
  `service_server_start_through_the_manager::{PROBE_WAIT, bus_is_ours, end_and_reap_off_the_path}`
  (branch line 31),
  which C1 builds.
  A1 comes with C1:
  C2 edits `service_server_start_by_the_wrapper.rs`,
  which A1 creates.
  The file's `waits_for` names both,
  and this table states the same chain in one name.
- What it changes:
  new `service/service_server_earlier_release_units.rs`
  (what leaves the earlier release's unit folder and notes folder,
  the one socket unit stop through the manager's own client under a bound,
  and the gate that asks only for this session's bus) and its controls;
  `service/mod.rs`;
  `service/service_server_start_by_the_wrapper.rs` and its controls (the call);
  `service/earlier_unix_sockets_that_listen.rs` (read,
  changed only if its answer is wrong);
  new `binary/binary_service_earlier_release_tests.rs`
  (`a_signed_commit_replaces_a_running_0_5_4_service_whose_program_was_deleted`,
  moved from `binary/binary_service_upgrade_tests.rs:139`);
  `binary/binary_service_upgrade_tests.rs` (keeps its other controls,
  deleted later by D2a).
- Who shares an item with it:
  C1 (the start file and its controls,
  one order stated:
  C1 then C2);
  D2a (`binary_service_upgrade_tests.rs`,
  which D2a deletes after C2 moves the one control that still has a subject,
  one order stated:
  C2 then D2a).
- The file's `waits_for` says A1 and C1,
  and this table states the same chain as C1 alone.

## D1, every path that provisioned asks the command's own start

- Waits for,
  and why:
  A1,
  A5 and B1.
  A1:
  it moves every path onto A1's start and host,
  and it removes `ProvisionHost` from `landing/service_route.rs:53`
  at the arm A1 adds to that file's `choose_route_or_reason` (`:303` to `:342`).
  A5:
  both rewrite `manager_watch_for`'s literal in `service/service_client_settings_and_watches.rs`
  (A5 takes the `restart` line at `:295`,
  D1 deletes the function at `:286`),
  and both write controls in `binary/binary_commit_when_the_service_stops_tests.rs`.
  B1:
  the third of the three controls its step 2 leans on is the worktree removal's
  ("a removed worktree's units are never asked of a manager"),
  which B1's round produces in `worktree/worktree_removal_stops_units_tests.rs`.
- The file's `waits_for` says A1,
  A5,
  A7,
  B1,
  B2 and C2.
  This table keeps A1,
  A5 and B1 and drops three:
  A7,
  because D1 names no file of A7's and its step 5 leaves `invocation/real_git_record.rs`'s import to D2a;
  B2,
  because D1 names no file of B2's and the retire ask writes no unit file;
  C2,
  because D1 names no file of C2's and the earlier release's retirement writes no unit file either.
  Keeping any of the three costs nothing but time,
  since each merges before D1's own step in the schedule.
- What it changes:
  the six hand-over and wake paths and the two repairs:
  `landing/service_commit.rs:104`,
  `landing/held_push_release_wakes_the_service.rs:40` and `:122`,
  `push/auto_push_trigger.rs:81` and `:207`,
  `worktree/worktree_snapshot_ahead_asks.rs:39` and `:249`,
  `worktree/worktree_trash_hand_over.rs:57` and `:365`,
  `worktree/worktree_remove_hand_over_queue_and_wake.rs:40` and `:250`,
  `repair/package_repair_prewarm.rs:42`,
  `repair/package_repair_relink.rs:68` and `:277`;
  the `ProvisionHost` carriers:
  `landing/service_route.rs:53`,
  `landing/service_commit_attempt_values.rs:43`,
  `landing/service_commit_input_notes_and_embedded_commit.rs:46` to `:47` and `:409`,
  `service/service_client_settings_and_watches.rs:20` and `:286`
  (the last along with `manager_watch_for`,
  which nothing then calls);
  the `platform_without_manager` sentences;
  their controls.
  `rg --files-with-matches 'service_provision|systemd_dbus' package/git-policy/cli/src/native` answers
  113 files at this `main`,
  and this round changes the ones of that list its array names.
- Not in its `files` array but forced by its own change:
  `service/service_client.rs:73` re-exports `manager_watch_for` in its `pub use` of
  `service_client_settings_and_watches`,
  and `source_guard/items_nameable_from_outside_release.txt:7141` is the line for that name.
  Deleting the function and not those two leaves the tree failing to build and the surface guard red.
  With the function gone,
  `unit_state` (`:223`),
  `start_unit` (`:239`) and `reset_failed_unit` (`:253`) in the same file are named nowhere,
  and the package's clippy line runs `-D warnings`
  (`mise.toml`,
  `native:clippy`),
  so they are D1's to delete too,
  with the `start_watch` field's two readers:
  `service/service_client_wake.rs:170` (a file no brief names) and five places in A5's
  `service/service_client_reach_service_the_waits_own_steps.rs` (`:120`,
  `:165`,
  `:249`,
  `:290`,
  `:309`).
  A dry build on a rented machine settles it;
  no build ran in this survey.
- Who shares an item with it:
  A5 (the `manager_watch_for` literal and `binary_commit_when_the_service_stops_tests.rs`,
  one order stated);
  A1 (`landing/service_route.rs`'s arm and `binary_service_starts_tests.rs`,
  one order stated);
  B1 (the worktree removal's control,
  one order stated).
- The file's `waits_for`,
  and this table's:
  see the entry's second paragraph.

## D2a, provisioning, the unit templates and the unit-writing guard are gone

- Waits for,
  and why:
  A1,
  A7,
  B1,
  C1,
  C2,
  D1,
  and the round on issue 6286.
  D1:
  it deletes what nothing calls any more,
  and D1 is the round that stops every call.
  A1:
  its guard inventory gains A1's marker,
  and it deletes the two landing messages A1's round deletes the state of.
  A7:
  it deletes the unit-text reader in `invocation/real_git_record.rs` and its control,
  which A7 keeps until then.
  C1 and C2:
  its guard excuses exactly one `systemd-run` and one `systemctl --user stop`,
  each named by the file that round builds,
  so both files must exist.
  6286:
  that round changes `mise.toml` and `bin/service-manager-proof.ts`,
  which this round rewrites.
  B1 is added by this table and is the one real correction here:
  the round deletes `service_provision_host_and_manager.rs`,
  `service_provision_loaded_unit_texts.rs`,
  `service_unit_manager_recorder_test_support.rs` and `service_units_fixture_test_support.rs`,
  and B1 is the round that removes the imports of the first two from its four release files and
  the uses of the last two from its five control files.
  Its own step 5 asks it to "Mend every referrer the search of step 1 answers";
  four of those referrers are B1's files,
  so running D2a first means D2a edits B1's files and B1 then rewrites them.
- The file's `waits_for` says D1,
  A1,
  A3,
  A7,
  B2,
  C1,
  C2 and the 6286 round.
  This table adds B1 and drops A3 and B2:
  A3 and B2 are named by no file of D2a's,
  and the only path they share with it is the `items_nameable_from_outside_release.txt` list,
  where each round edits lines of its own module's region.
- What it changes:
  nineteen release files under `service/service_provision*.rs`,
  eight test files beside them,
  two templates under `service/service_units/`,
  two test-support files,
  `service/service_provision_never_starts_at_login_tests.rs`,
  two landing messages and one controls file,
  three binary test files,
  the unit-text reader in `invocation/real_git_record.rs` and its control,
  `service/mod.rs` and `landing/mod.rs` (their folder docs and declarations),
  `process/stop_of_the_service_noticed_by_its_children.rs`,
  two new guards in `source_guard/no_start_at_login_tests.rs`,
  `source_guard/service_lock_inventory_tests.rs`,
  `items_nameable_from_outside_release.txt`,
  `test_children_not_yet_owned.txt`,
  `package/git-policy/cli/mise.toml` and `bin/service-manager-proof.ts`.
- Who shares an item with it:
  A7 (`invocation/real_git_record.rs` and its controls,
  one order stated);
  C2 (`binary/binary_service_upgrade_tests.rs`,
  one order stated);
  D2b (`source_guard/no_start_at_login_tests.rs`,
  one order stated);
  B1 (four release files and two test-support files,
  one order stated in this table and none in the file);
  the `service/mod.rs` and `items_nameable_from_outside_release.txt` lists,
  with almost everyone.
- The file's `waits_for`,
  and this table's:
  see the entry's second paragraph.

## D2b, the D-Bus client trimmed

- Waits for,
  and why:
  D2a.
  D2a writes the guard this round rewrites as an allow-list,
  and it deletes the provisioning that used the members this round trims.
  One more comes through D2a in this table:
  B1,
  because the members that still have a caller are those the sweep's
  and the removal's files read,
  and B1 is the round that decides which of those reads stay
  (`worktree/worktree_removal_stops_units.rs:54` and `:270` and
  `invocation/management_service_stop_units_of_removed_worktrees.rs:56` on `main`).
  If the coordinating session keeps the file's order and runs D2a before B1,
  this round must wait for B1 as well.
- What it changes:
  `service/systemd_dbus.rs`,
  `systemd_dbus_failures.rs`,
  `systemd_dbus_manager_calls_and_error_names.rs`,
  `systemd_dbus_session_address.rs`,
  `systemd_dbus_wire_format.rs`,
  `systemd_dbus_tests.rs` (the members with no caller and the wire arms only they used,
  with their controls);
  `service/mod.rs` (the folder-doc lines of the files that go);
  `source_guard/no_start_at_login_tests.rs` (the allow-list).
  It keeps `Cargo.toml`'s `zbus` row and `Cargo.lock`.
- Who shares an item with it:
  D2a,
  in the guard file (one order stated).
- The file's `waits_for` says D2a;
  this table adds nothing of its own.

## E1, the package's words

- Waits for,
  and why:
  every other round of this rebuild,
  and the two rounds outside it
  (issue 6286's proof and the handed-on removal's records,
  which `main` already holds at `14019ee493`).
  Every sentence it corrects is made false by one of those rounds,
  and its own step 3 keeps a sentence that describes a round not yet merged for that round.
  The file's `waits_for` names all of them,
  and so does this table.
- What it changes:
  `package/git-policy/cli/SPEC.md`,
  `package/git-policy/cli/README.md` and `doc/planning/cli-git-resident-service.md`.
  It has no code and no red-first control,
  and its controls are readings.
- Who shares an item with it:
  nobody among the thirteen.
  Three live rounds outside this rebuild name `SPEC.md` in their own prompts
  (`live-prompt-files.txt` beside this file lists the prompts alive when this run looked),
  so this round rebases first and matches each sentence by its text,
  as its brief says.
- The file's `waits_for` says everything,
  and so does this table.

## The widest set that can start as soon as round 2 merges

Four rounds:
**A2,
A3,
A7 and B2**.

- A2 needs only A1,
  and A1 is merged then.
- A3 needs nothing at all,
  and could have started beside A1.
- A7 needs only A1's start for its control.
- B2 needs nothing at all,
  and could have started beside A1.

Three more start the moment A3 merges rather than beside A1:
A4,
B1 and C1 all wait for A3,
so each of them starts the moment A3 merges,
and none of them needs A2,
A7 or B2.

The schedule if every round starts as soon as its waits allow,
with no bound on how many run at once:

1.  A2,
    A3,
    A7,
    B2.
2.  A4,
    B1,
    C1 (each after A3).
3.  A5,
    C2 (A5 after A4 and B2,
    C2 after C1).
4.  D1 (after A1,
    A5 and B1).
5.  D2a (after A1,
    A7,
    B1,
    C1,
    C2,
    D1 and the 6286 round).
6.  D2b.
7.  E1.

Seven steps after round 2 merges.
The same computation on the briefs' own `waits_for` gives eight
(`waits-i-read-output.txt`,
the section "The schedule the briefs' own waits_for allows"):
A2,
A3,
A7;
then A4,
B1,
B2;
then A5,
C1;
then C2;
then D1,
D2a,
D2b and E1 one after another.
So the file's waits are already nearly as parallel as this table's reading;
what turned them into a queue was the coordinating session's script refusing six rounds for sharing
`service/mod.rs` with round A0 (its log,
`queueing-of-the-commit-service-briefs-2026-12-03.log`).
That file is a merge point and not an item:
its list is extended by six of the thirteen,
and the linter's order rule is what a merge owner checks after one of them lands.
Two rounds are what this table frees beyond that:
A3 and B2 wait for no round at all,
so they could have been started beside round 2 rather than after it.

## What a merge owner must watch

Each place two rounds meet without one waiting for the other.
A dry merge shows the textual conflict;
these are the ones a clean dry merge does not catch,
and the ones where a clean merge can still leave the tree red.

- **`service/mod.rs`,
  one folder doc list and one declaration list,
  both order-significant.**
  Six of the thirteen add or delete lines here (A3,
  B2,
  C1,
  C2,
  D2a,
  D2b),
  and A0's own merge already showed the shape:
  a round adds seven lines,
  the folder-doc entry plus the declaration
  (`git show 9594600752 -- package/git-policy/cli/src/native/service/mod.rs`).
  Two rounds that insert after the same anchor conflict textually.
  A merge that stays clean can still fail the linter's order rule,
  which reads the folder doc entry by entry and reports a file listed before a file it uses
  (`package/linter/monochromatic-lint/src/layout_file_order_top_doc_list.rs:204`):
  after two rounds merge,
  the merged list must still place C1's module after A1's start,
  C2's after C1's,
  and A3's ending after A3's note.
  Run `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint` on `service/mod.rs` at every such merge.
- **`source_guard/items_nameable_from_outside_release.txt`,
  13,567 lines.**
  Six of the thirteen add or delete lines here (A1,
  A3,
  A5,
  B2,
  D1,
  D2a),
  and the surface guard fails both on a published name without a line and on a line whose name is no longer
  published (the list's own header,
  `:6` to `:11`).
  So A5's removal of `ManagerWatch::restart` (`:7135`) and D1's removal of `manager_watch_for` (`:7141`)
  each take a line with them,
  and those two lines are inside a 31-line block of one module (`:7114` to `:7144`),
  which is where a textual conflict is likeliest.
  One live round outside this rebuild edits the same file today
  (`git-policy-cli-the-forced-removals-three-oversized-files-split-by-role-under-the-line-limit`,
  its prompt line 144),
  in the `worktree_clone_forced_removal::` region;
  none of the thirteen waits for it.
- **`service/service_client_settings_and_watches.rs`:
  A5 then D1,
  and the tree the two leave.**
  A5 takes the `restart` field and the `restart: restart_unit` line of `manager_watch_for`;
  D1 deletes `manager_watch_for` itself.
  After both,
  nothing names `unit_state`,
  `start_unit` or `reset_failed_unit`,
  and the package's clippy line denies warnings
  (`package/git-policy/cli/mise.toml`,
  `native:clippy`,
  `-- -D warnings`),
  so the merge owner checks that whoever lands the second of the two also deletes them,
  and `service/service_client.rs:73`'s `pub use` of `manager_watch_for`.
  A dry merge will not show it;
  a build will.
- **`landing/mod.rs`:
  A1 deletes line `:969` and its controls file,
  D2a deletes `:953` and `:959`.**
  Three hunks within seventeen lines of one file,
  and both rounds also delete lines of the same folder doc.
- **`binary/binary_commit_when_the_service_stops_tests.rs`:
  A5 reverses `:466` and D1 adds one control per path.**
  A5's wait comes first,
  and D1 must not undo the reversal.
- **`binary/binary_service_starts_tests.rs`:
  A1 creates it,
  C1 and D1 add to it.**
  Neither C1 nor D1 lists it in its `files` array,
  although each brief names a control that lives there.
- **`binary/binary_service_upgrade_tests.rs`:
  C2 moves one control out,
  D2a deletes the file.**
  If D2a lands first,
  the control C2 carries has no file to come from.
- **`invocation/real_git_record.rs`:
  A7 edits it,
  D2a deletes a reader inside it.**
  D2a's deletion has to be re-derived from A7's tree,
  not from `main`'s.
- **`worktree/worktree_removal_stops_units_tests.rs`:
  B1 rewrites it,
  D1 leans on its control.**
  B1 first,
  or D1's proof rests on a control B1 changed.
- **`source_guard/no_start_at_login_tests.rs`:
  D2a writes two guards,
  D2b rewrites one as an allow-list.**
  D2b must not restate D2a's guard in a weaker form,
  and both must run the whole `source_guard` module.
- **The files two rounds share that the briefs order by `waits_for`,
  and the one place the order matters most.**
  `service/service_client_reach_service.rs` and its controls (B2 then A5):
  one function,
  `reach_current_untimed`,
  and A5's arm sits in the same loop B2's decision sits in.
  A merge that takes A5's version of the loop wholesale loses B2's order check.

## What I could not judge by reading

- Whether D1's build is green with the `ManagerWatch` plumbing left in the state the two rounds leave it.
  Reading says the three helpers lose their only naming;
  only a build says whether `-D warnings` refuses it,
  and this run ran no build.
- Whether C1's loop between its module and A1's start file is refused by the linter.
  The linter reports loops between the files of one folder
  (`package/linter/monochromatic-lint/src/layout_file_order_file_loops.rs`),
  and it has an allow-list for one use between two files of one loop,
  which I read the shape of and did not exercise.
- Whether `binary/` control hunks in the two big test files merge cleanly:
  that is a dry merge's answer,
  not a read's.
- Whether B1's `remove_a_leftover_claim` is meant to be built in A0's file (which B1 may not touch) or in B1's own.
  The item does not exist on `main` after A0's merge,
  and the coordinating session owns the answer.
- Whether A4's one bound and C1's two bounds can be measured on a rented machine,
  which their briefs require under `AGENTS.md` rule `LQM`;
  no measurement was taken here.
- Whether any queued round that has not started yet names a file these thirteen share.
  I read the prompts of the fourteen rounds alive when this run looked (`live-prompt-files.txt`) and of no queued one;
  the A1 round is the only live one that names this rebuild's files.
- Whether the plan's lettering matches the briefs one for one in every place:
  I matched each brief to the plan's round by its subject and its file list,
  and A6 and B3 have no brief (A6 is folded into A1,
  B3 is dropped).

## Seen on the way

- `service/service_is_gone_after_a_stop.rs` on `main` reads `wait_ceilings::SERVICE_GONE_AFTER_A_STOP`,
  and B1's round replaces the wait it bounds without saying whether the constant stays.
- The second round's own prompt is queued behind a pool slot in a launcher that retries every 30 seconds
  (`ps`,
  the `start-pi-run-when-a-pool-has-room.ts` line for
  `git-policy-cli-the-first-commit-of-a-worktree-starts-its-service-with-no-service-manager`),
  so nothing in this table delays it.
