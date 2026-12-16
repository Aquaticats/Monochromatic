# What the unmerged commit-service branch does that `main` does not (issue 6386)

Unapproved and non-final:
a read-only survey for issue 6386,
written by a Pi run on 2026-12-02.
The owner declares completion.
Nothing was built,
run from source,
or changed:
every verdict rests on reading the code,
the controls,
and the repository's records,
and each claim names which.
Nothing was probed in a throwaway repository either,
so no probe result is cited.

`main` is this worktree's copy at `c5a6301791`,
which is `origin/main` at the commit this table was last checked against
(2026-12-02T18:44:07-05:00,
after one more `git merge --ff-only origin/main`).
The work is one line of six branches,
all of them ancestors of one another,
so "the branch" below is the tip of that line:

- `origin/refactor/git-policy-cli-commit-service-is-started-by-the-wrapper-itself-and-needs-no-service-manager`,
  tip `7683cdd75f` (2026-11-16T17:36:35-05:00),
  116 commits ahead of `main`
  (`git rev-list --count origin/main..origin/refactor/git-policy-cli-commit-service-is-started-by-the-wrapper-itself-and-needs-no-service-manager`),
  which is the number the issue's own text states.
- Its four review checkpoints and the tip copy are local refs under `refs/heads/test/`,
  each an ancestor of the tip
  (`git merge-base --is-ancestor`,
  exit 0 for all six),
  and none of the six is on `origin`:
  they were never pushed,
  so their answers live only in this checkout's Git store.
  They hold nothing the tip does not
  (`git rev-list --count <checkpoint> ^<tip> ^origin/main` is 0 for each),
  so step 2 treats them as snapshots of the same line.

`main` has moved 14,652 commits since the branch's merge base `778c430235`
(`git rev-list --count 778c430235..origin/main`),
1,699 of them under the 180 paths the branch changes.
The measurements and their commands are in `keep/main-movement-under-branch-paths-after-the-last-merge-of-main.txt`,
the branch's diffstat in `keep/branch-diffstat-vs-merge-base.txt`,
and the dry merge in `keep/merge-tree-main-vs-work-branch-after-the-last-merge-of-main.txt`
with its 121 conflicted paths in `keep/conflicted-paths-after-the-last-merge-of-main.txt`.

## The count of states by verdict

Twenty-four state rows (step 3),
filed from the 132 test names the branch adds against its merge base
(`keep/added-test-names-by-file.txt`,
and the names that are not in any file of `main` in `keep/missing-test-names.txt`);
all 132 are absent from `main`'s whole `package/git-policy/cli`
(`git grep -F "fn <name>(" HEAD -- package/git-policy/cli` answers for none of them),
so each row was judged by reading the test's body on the branch,
as the brief says,
and several turned out to be renames of a `main` control (rows `S5`,
`S8`,
`S11`,
`S12`,
`S14`'s neighbours,
`S19`,
`S20`,
`S22`,
`S23`).

- `KEPT` (`main` covers it today):
  10 rows,
  holding 52 of the branch's names.
- `ROUND` (`main` loses work,
  a real run met it,
  or a recorded decision of the project requires it):
  12 rows,
  holding 70 of the names.
- `SENTENCE` (nothing is lost,
  and no record shows a real run meeting it):
  2 rows,
  holding 10 names.

The three counts are read from this file's own state headings,
which alone begin with an `S` and a number:
`rg --count '^### S[0-9]+.*\| KEPT$' keep/table.md` (10),
`rg --count '^### S[0-9]+.*\| ROUND$' keep/table.md` (12),
`rg --count '^### S[0-9]+.*\| SENTENCE$' keep/table.md` (2),
and `rg --count '^### S[0-9]+' keep/table.md` (24),
run in the folder that holds this file.
Step 1's headings begin `1a` to `1e`,
so none of these counts sees them.
The per-row name counts in `keep/state-rows.ts`
(`node keep/state-rows.ts`) print 132 assigned of 132 listed,
with `missing` and `duplicate assignments` empty
(one name,
`a_note_that_names_no_living_process_is_gone`,
stands in two files and each row is assigned by file and name),
and the totals above are that file's own sums.

## Step 1: the issue's own asks, read on `main` as it stands

The issue's three parts are read sentence by sentence:
what is wanted,
what is known,
and what would count as done.
Each is judged on `main` today,
with the code path and the control,
or `NONE`.

### 1a: A commit is made where no service manager answers | ROUND

The issue:
"The wrapper starts its commit service itself and needs no service manager."

`main` does the opposite,
and a commit is refused where real Git would make it:

- `package/git-policy/cli/src/native/landing/service_route.rs:303` `choose_route_or_reason` returns a route only where a runtime directory is named,
  a session-bus socket exists,
  and a program to name in a unit is a file;
  with no bus and nothing listening at the address,
  it returns `Err(NoRoute::NoServiceAndNoManager)` (`:342`).
- `package/git-policy/cli/src/native/service/service_provision.rs:401` `provision` writes the two unit templates
  (`service_provision_the_unit_texts.rs:65` `unit_texts`) and asks the manager to start the worktree's socket
  (`service_provision_the_calls_to_the_manager.rs:43` `ask_manager`),
  through `package/git-policy/cli/src/native/service/systemd_dbus.rs`,
  which calls `org.freedesktop.systemd1.Manager`.
- Control,
  asserting the refusal:
  `package/git-policy/cli/src/native/binary/binary_service_no_manager_tests.rs:83` `a_commit_with_no_service_manager_stops_plainly_and_changes_nothing`,
  with `:95` `assert_eq!(output.status.code(), Some(1), "{stderr}");`
  and `:96` `assert!(stderr.contains("this commit was not made"), "{stderr}");`,
  after removing `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS`
  (`:91` to `:92`).
- The branch reverses that control in place:
  at its tip the same test
  (`git show <branch>:package/git-policy/cli/src/native/binary/binary_service_no_manager_tests.rs`)
  asserts `assert_eq!(output.status.code(), Some(0), ...)` and that the commit is on the branch.

The decision it rests on is quoted in step 5:
`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:21`
"Remove systemd as a hard dependency."
No later record on `main` reverses it:
`rg -n 'hard dependency|needs no service manager|no service manager' doc/decision` finds only that file,
its own restatement,
the throwaway-clone decision that builds on it,
and an `mpm-shadow` decision with its own subject.

### 1b: A throwaway session's commit does not reach the account's manager | ROUND

The issue:
"Issue 6293 (a throwaway clone with its own home still gets a commit-service unit in the account's manager) waits for this branch."

Half of that state is fixed on `main` and half is not.

Fixed:
the boundary that keeps a private runtime directory away from the account's manager.
`package/git-policy/cli/src/native/service/systemd_dbus_session_address.rs:162` `session_bus_path` is asked with the runtime directory,
and `package/git-policy/cli/src/native/foundation/session_runtime_directory_and_bus_address.rs` is the one place the two places are read.
Control:
`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md:36` to `:39`,
and the code that reads only what a control handed in
(`session_runtime_directory_and_bus_address_tests.rs:70`,
`:130`,
`:178`).

Not fixed:
the commit itself.
With the bus of another directory,
`choose_route_or_reason` has no bus (`service_route.rs:323` to `:344`),
so the commit stops with `NoRoute::NoServiceAndNoManager` exactly as `binary_service_no_manager_tests.rs:83` asserts,
and issue 6293's own complaint then becomes "the commit is refused",
which is what `doc/troubleshooting/git-policy-cli-service-units-of-deleted-worktrees.md` already says.
The branch makes the commit instead,
through a service in the private directory
(`service/service_host_of_a_worktree_tests.rs` `a_command_with_no_runtime_directory_gets_one_under_its_home`).

Issue 6293 is still `OPEN` (`gh issue view 6293`).

### 1c: The branch has been reviewed, with a record on `main` | NONE

The issue:
"The branch is reviewed".

The review happened and is recorded only off `main`:
six local checkpoint refs under `refs/heads/test/`,
the issue's own two comments,
and the branch's planning page,
which is absent from `main`
(`doc/planning/cli-git-commit-service-without-a-service-manager.md` exists only at the branch tip).
`rg -l 'commit-service-is-started-by-the-wrapper-itself' .` over `main` finds no review record:
only the two decisions,
a line-break listing,
and two unrelated `tsv` files.
Control asserting a review on `main`:
NONE.

What `main` does hold is the *outcome* of one review question (1d).

### 1d: The owner's open question is answered and recorded | KEPT

The issue:
"the owner's open question is answered and recorded".

The question was where no address can reach a commit service,
and the answer is on `main`:

- `doc/decision/cli-git-wrapper-owner-answers-2026-11-05-to-2026-11-14.md:63` to `:66`:
  "Where no address can reach a commit service" … "Stop with the reason (Recommended)":
- Its consequence,
  that the service is the only writer and a commit stops named rather than falling back to real Git,
  is the rule `main` follows
  (`service_route.rs:342` and `service_messages_of_no_service_and_no_manager.rs`).

Nothing had to be written for this survey;
the record is already `main`'s.

### 1e: The branch is merged into `main` | NONE

The issue:
"and the branch is merged."

`git merge-base --is-ancestor origin/refactor/git-policy-cli-commit-service-is-started-by-the-wrapper-itself-and-needs-no-service-manager origin/main`
exits 1.
The dry merge conflicts:
`git merge-tree --write-tree origin/main origin/<branch>` exits 1 and names 121 conflicted paths,
all under `package/git-policy/cli`
(`keep/conflicted-paths-after-the-last-merge-of-main.txt`).
Control asserting the merge:
NONE.

## Step 2: each branch

Every branch is a snapshot of one line,
so each is listed with what it alone holds.

### The work branch, `refactor/...-needs-no-service-manager`

Tip `7683cdd75f`,
116 commits ahead of `main`,
180 files changed against its merge base `778c430235`
(`git diff --stat`:
11,595 insertions and 16,649 deletions;
34 added,
32 deleted,
114 modified),
and main moved 1,699 commits under those paths,
54,323 insertions and 17,019 deletions in 143 of the 180 files.
It alone holds everything in step 2:
the whole no-manager base,
the claim file,
the pid note,
the beat,
the `~/.run` fallback,
`service stop`,
the release order,
the manager enhancement,
and the one planning page the design rests on
(`doc/planning/cli-git-commit-service-without-a-service-manager.md`,
absent from `main`).
It merges into `main` today with **121 conflicted paths**
(`git merge-tree --write-tree origin/main <branch>`,
exit 1;
`keep/conflicted-paths-after-the-last-merge-of-main.txt`),
every one of them under `package/git-policy/cli`
(`Cargo.toml`,
`Cargo.lock`,
`README.md`,
`SPEC.md` and 117 under `src/native`).

### The four review checkpoints and the tip copy

Each is an ancestor of the work branch,
holds nothing the tip does not
(`git rev-list --count <checkpoint> ^<tip> ^origin/main` = 0),
and none is on `origin`.

- `test/review-...-is-started-by-the-wrapper-itself-and-needs-no-service-manager`,
  tip `53726ade2d`,
  30 commits ahead of `main`,
  132 files against its own merge base `dbb899d59a`,
  dry merge exit 1 with 89 conflicted paths.
- `test/review-...-answers-of-2026-11-13`,
  tip `76a08c9fac`,
  52 ahead,
  145 files against `6ecb41898d`,
  exit 1 with 99 conflicted paths.
- `test/review-...-answers-after-its-review`,
  tip `55f236a0a8`,
  59 ahead,
  147 files against `2f980ac697`,
  exit 1 with 99.
- `test/review-...-answers-after-its-second-review`,
  tip `77f5d525e3`,
  64 ahead,
  150 files against `f3e834d8c1`,
  exit 1 with 102.
- `test/review-...-answers-after-its-third-review`,
  tip `b896c60d97`,
  71 ahead,
  153 files against `2551a5dc20`,
  exit 1 with 104.
- `test/review-...-at-7683cdd75f` is the tip itself
  (`7683cdd75f`),
  so its numbers are the work branch's.

The measurements are in `keep/main-movement-under-branch-paths-after-the-last-merge-of-main.txt`.

## Step 3: every state the branches' tests name

The rows are the states.
Each lists the branch tests that assert it
(by the file the test stands in at the branch tip;
these files are at `package/git-policy/cli/src/native/` on the branch),
then whether `main` does the same today,
with the code path and a control under any name,
or `NONE` with the direction `main` errs.
A control's name is quoted where it is `main`'s,
and a `git show` path is given only where the file is the branch's alone.

### S1: A commit with no manager starts the service itself and writes no unit file | ROUND

Branch tests (4):
`a_first_commit_starts_the_service_itself_and_writes_no_unit_file`,
`a_start_that_cannot_greet_names_its_log`,
`no_release_code_writes_a_unit_or_starts_a_service_manager`,
`no_release_code_names_a_manager_member`.
A fifth,
`a_commit_with_no_service_manager_stops_plainly_and_changes_nothing`,
is a rewrite in place:
it keeps its `main` name,
so it is not in `keep/added-test-names-by-file.txt`,
and its body was read at the branch tip.

The first two are the base in one control each:
a `wrapped_commit` with `XDG_RUNTIME_DIR` set and `DBUS_SESSION_BUS_ADDRESS` removed lands,
writes `<instance>.sock`,
`<instance>.pid`,
`<instance>.log` and the real-Git record,
and asserts `!runtime.join("systemd").exists()`;
a bind that cannot happen fails the commit with a message naming the `.log`.
The two source guards assert the absence in the release's own text:
`no_release_code_writes_a_unit_or_starts_a_service_manager` refuses `.wants`,
`.requires`,
`systemd/user`,
`[Install]`,
`WantedBy=`,
and every start of `systemctl`;
`no_release_code_names_a_manager_member` refuses a `member: "..."` of the manager.

`main`:
`NONE`.
`main` writes the two unit templates (`service_provision.rs:401`,
`service_provision_the_unit_texts.rs:65`) and speaks D-Bus to the manager (`systemd_dbus.rs`),
so the branch's two guards would fail on `main` by design.
`main`'s nearest controls assert the other direction:
`binary_service_no_manager_tests.rs:83` (exit 1,
no commit) and the source guard
`source_guard/no_start_at_login_tests.rs:675` `no_release_code_makes_a_unit_start_at_startup_or_login`,
which bounds *when* a unit may start and not that no unit is written,
plus `:790` `the_manager_is_called_only_with_the_members_on_the_list`,
an allow-list of members `main` does call.

### S2: One service per worktree: the next command finds it, two starts leave one | ROUND

Branch tests (3):
`the_next_command_finds_the_service_the_first_one_started`,
`two_starts_at_once_leave_one_service`,
`a_service_already_made_is_not_made_again`.

The first reads the pid note after a second commit and asserts `after.pid == served.pid`;
the second starts two `start()` calls on threads and asserts one `Greeted`,
one note,
no marker left,
and exactly one `started release=` line in the log;
the third asserts a command told the service exists starts nothing and times nothing.

`main`:
the *state* is reached,
but only through the manager.
`main`'s unit instance is named from the worktree's Git directory
(`service_instance.rs`),
so one worktree is one unit and socket activation starts one service;
a second command connects to the same socket.
Controls:
`landing/service_route_tests.rs` `two_worktrees_are_routed_to_two_services`
(two worktrees,
two sockets),
and the same-instance argument in `binary_service_provision_tests.rs`.
`main` has no control for two simultaneous *clients* finding one service,
because the manager owns that start and no client starts one.
The state is `KEPT` as a state and not as the branch's mechanism,
which is why the row is `ROUND`:
on a machine where no manager answers,
`main` reaches neither.

### S3: The start's marker names its owner, and a killed owner's marker is taken over | ROUND

Branch tests (5):
`one_taker_of_the_marker_wins`,
`a_marker_whose_owner_is_gone_is_taken_over`,
`a_marker_is_never_readable_without_its_owner`,
`a_start_that_ends_does_not_remove_a_marker_another_command_published`,
`a_command_waits_at_an_address_that_accepts_and_greets_nothing`.

These are one exclusive file creation (`StarterMarker::take`),
its owner written as `<pid> <birth identity>` and readable whole or not at all,
a hold point that shows exactly one of two takers wins,
and the rule that a command meeting a socket that accepts and greets nothing starts nothing and keeps waiting.

`main`:
`NONE`.
`main` starts no service from a command,
so it has no marker,
no lock over a start,
and no takeover of a killed starter.
`main`'s lock inventory
(`source_guard/service_lock_inventory_tests.rs`) has no such lock to name.

### S4: The server is a detached process with its own session and its own log | ROUND

Branch tests (6):
`the_started_process_leaves_the_commands_session_and_writes_to_its_file`,
`a_program_that_is_not_there_ends_the_start_and_leaves_its_file`,
`only_a_service_that_greets_answers`,
`a_wait_with_nothing_at_the_address_ends_at_its_bound`,
`an_address_whose_queue_is_full_is_not_answered_on_within_the_bound`,
`a_start_given_a_shorter_bound_ends_within_it`.

The first asserts `/proc/<pid>/stat`'s session and group are the child's own number
and that its output is in the file;
the second that a missing program costs a start that ends and leaves the file;
the third that only a greeting counts as an answer;
the fourth and fifth that a wait and a look end at their bounds;
the sixth that a start given 400 ms ends within it,
not the commit's `START_WAIT`.
The start's own words are row `S22`.

`main`:
`NONE` for the detached process and for the start's words.
`main` starts the service as a unit,
so `setsid`,
the log file and the `--path`/`--journal` words of a wrapper-made start do not exist.
`main` has the *greeting* half:
`service_client_listen_and_ask_to_retire.rs` reads a `Welcome` and nothing else,
and `service_client_connect_within_a_bound.rs` bounds the connect
(control `service_client_connect_within_a_bound_tests.rs:254` `the_connect_bound_is_the_silence_a_working_service_keeps`).
`main`'s nearest control for "the words that start the service select its mode" is
`service/service_main_tests.rs:137` `the_unit_starts_the_program_with_the_service_mode_words`,
which reads the *unit text* rather than a start's arguments.

### S5: A stale address is taken over only from a service the kernel refuses | KEPT

Branch tests (14):
`a_socket_that_accepts_is_left_to_its_service_and_a_refused_one_is_taken_over`,
`a_bind_against_a_full_queue_ends_at_its_bound_and_takes_nothing`,
`a_takeover_of_a_stale_address_leaves_no_claim_file`,
`one_taker_of_a_stale_address_wins_and_the_other_leaves_the_winner_alone`,
`a_socket_a_service_holds_is_kept_and_one_nothing_holds_is_taken_over`,
`the_files_are_made_and_removed`,
`a_service_leaves_files_that_are_not_its_own`,
and the seven of `service_address_takeover_claim_tests.rs`
(`a_claim_on_a_file_that_did_not_go_is_held`,
`a_claim_that_is_held_is_answered_at_once`,
`one_process_holds_the_claim_and_a_second_is_told_another_process_has_it`,
`a_claim_file_whose_holder_is_gone_blocks_nothing_and_is_taken_over`,
`a_claim_file_that_became_another_claims_is_not_removed`,
`a_claim_in_a_folder_that_is_not_there_is_an_error`,
`a_claim_is_of_the_file_the_path_names_when_the_lock_is_held`),
and the middle two of those fourteen sit with it.

`main`:
yes for the state,
by a different mechanism.
`package/git-policy/cli/src/native/service/service_server_socket_binding.rs:156` `bind_path`
takes a path over only when the file is a socket and a connect is refused
(`Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused` inside the `refused` test at `:167`),
and returns `AddrInUse` otherwise,
which is the same rule as the branch's first test.
Control:
`main` has `service_server_socket_binding_tests.rs:25` `every_kind_of_address_is_named_in_words_a_person_can_act_on`
and no control for the takeover itself,
which the branch's first test supplies.
The claim file and its seven tests are the branch's lock over *two clients* taking one address over;
`main` has one service per worktree started by the manager,
so two takers cannot race,
and the claim file has no counterpart on `main` and cannot be reached there.

### S6: The service keeps its own bounded log, and the journal beside it | ROUND

Branch tests (6):
`the_file_is_named_after_the_instance`,
`a_file_past_its_cap_is_emptied_and_one_under_it_is_kept`,
`a_file_that_is_not_there_is_not_a_failure`,
`a_line_the_journal_takes_is_also_written_to_a_plain_file`,
`a_plain_file_that_takes_nothing_still_lets_the_journal_have_the_entry`,
`a_service_whose_error_is_a_file_keeps_its_exit_beside_the_journal_entry`.

The cap is `LOG_BYTES_KEPT` (4 MiB in the design page),
truncated at each start;
`sink.also_plain = true` sends each entry to the journal and to the file,
and a full file costs the journal nothing;
the last test is the review's finding that a signal's exit line was written to the datagram alone.

`main`:
`NONE`.
`main`'s service writes no log file of its own:
its standard error is captured by the manager's journal,
and `--journal <dir>` is the *batch* journal,
not a log.
`main`'s `journald_native` sends an entry natively only when standard error is the journal's stream,
which its control asserts:
`service/journald_native_tests.rs:245` `standard_error_that_is_not_the_journal_keeps_the_plain_line`.
The branch's state is the loss its own decision names
("logs need a home with a bound on their size",
`doc/planning/cli-git-commit-service-without-a-service-manager.md` on the branch,
section "What is lost without a service manager").

### S7: The socket's folder and the socket are openable by this account alone | KEPT

Branch tests (2):
`the_folder_is_enterable_by_this_account_alone`,
`the_socket_is_openable_by_this_account_alone`.

`main`:
the same two modes,
made by the manager from the template:
`package/git-policy/cli/src/native/service/service_units/monochromatic-git-policy-cli@.socket:11`
`SocketMode=0600` and `:12` `DirectoryMode=0700`.
Control asserting the modes on `main`:
`NONE`.
`main`'s template controls read the text for an `[Install]` section
(`source_guard/no_start_at_login_tests.rs` `the_unit_templates_have_no_install_section`)
and not for the two mode lines,
so the modes are `main`'s by the template and unasserted.

### S8: The real Git the service runs is recorded where the wrapper can read it | KEPT

Branch tests (5):
`the_record_sits_beside_the_sockets`,
`what_is_remembered_is_read_and_a_file_that_is_not_a_record_names_nothing`,
`the_recorded_path_is_the_first_absolute_line_and_a_path_that_is_not_text_is_one_too`,
`a_git_whose_path_is_not_text_is_remembered_as_itself`,
`two_starts_that_remember_at_once_both_succeed`.

`main`:
the same fact from a different file.
`main` reads the real Git out of the unit text's `ExecStart` line:
`package/git-policy/cli/src/native/invocation/real_git_record.rs:1` to `:24` says so,
and its controls are `invocation/real_git_record_tests.rs:62`
`the_path_after_git_on_the_exec_start_line_of_the_product_unit_is_read`,
`:95` `the_first_exec_start_line_that_names_a_git_is_the_record`,
`:102` `the_unit_file_is_the_service_template_below_the_runtime_directory`,
`:114` `a_unit_file_is_read_with_a_bound_and_an_unreadable_one_names_nothing`.
The branch moves the record out of the unit (which it deletes) into a file beside the sockets,
so its two-writers and non-text-path tests measure states `main` cannot reach:
`main`'s record has one writer,
the provisioning.

### S9: The pid note names the process, and only that process is ended | ROUND

Branch tests (8):
`the_note_names_the_process_that_wrote_it`,
`a_note_with_another_birth_names_nothing`,
`text_that_is_not_a_note_names_nothing`,
`two_writes_of_one_note_at_once_both_succeed`,
`the_service_the_note_names_is_ended_through_the_handle`,
`a_service_this_command_did_not_start_is_left_alone`,
`a_service_without_a_handle_is_not_signalled`,
`a_note_that_names_no_living_process_is_gone`.
The two commands that end a wedged service by that note are row `S10`.

The note is `<pid> <birth identity>`;
the ending goes through a pidfd the identity was read beside
(`member_signalled_through_its_pidfd`),
so a reused number is never signalled and another command's service is left alone.

`main`:
`NONE`.
`main` has no pid note and never signals a service by number:
it ends a unit through the manager (`systemd_dbus.rs`,
`StopUnit`),
and `service_is_gone_after_a_stop.rs:46` asks the manager's `ActiveState` instead.
Its nearest controls are the manager recorder's
(`service_is_gone_after_a_stop_tests.rs:18` `a_unit_the_manager_does_not_hold_is_gone`,
`:60` `a_unit_that_keeps_running_is_not_gone`).

### S10: `service stop` asks this worktree's service to leave and ends a wedged one | ROUND

Branch tests (7):
`an_account_with_nowhere_to_listen_stops_nothing`,
`an_address_nothing_answers_on_is_nothing_to_stop`,
`an_unresolvable_git_directory_stops_nothing`,
`a_service_that_answers_is_asked_to_leave_and_the_command_says_so`,
`a_service_that_is_there_and_does_not_answer_is_ended_by_the_note_that_names_it`,
`a_service_that_greets_and_does_not_leave_is_ended_by_the_note_that_names_it`,
`the_service_command_takes_only_its_four_words`.

`main`:
`NONE` for the command.
`main`'s `service` namespace is `status | settle-earlier-batches | stop-units-of-removed-worktrees`
(`package/git-policy/cli/src/native/invocation/management_arguments.rs:77`),
and its parser refuses any other word
(`management_arguments_tests.rs:353` `the_service_command_takes_stop_units_of_removed_worktrees_alone`,
`:373` `the_service_command_takes_only_status_and_settle_earlier_batches`).
In its place a person is told to run `systemctl --user restart` and the unit name,
which `main`'s own failure text prints
(`binary_commit_when_the_service_stops_tests.rs:465`,
which asserts `words.contains("restart")`).

### S11: A stopped instance is proven to serve nothing by its own records | KEPT

Branch tests (5):
`a_note_that_names_no_living_process_is_gone`,
`a_note_that_names_a_living_process_is_not_gone`,
`a_service_that_bound_its_address_and_wrote_no_note_is_not_gone`,
`an_address_this_command_cannot_read_is_not_gone`,
`a_service_whose_worktree_went_keeps_its_note_and_is_not_read_as_stopped`.

`main`:
the same question answered by the manager.
`package/git-policy/cli/src/native/service/service_is_gone_after_a_stop.rs:46` `service_is_gone`
returns true only when the unit is unheld,
`inactive` or `failed`,
and false when the manager cannot answer.
Controls:
`service_is_gone_after_a_stop_tests.rs:18`,
`:35`,
`:60`,
`:79`.
The state "a live service keeps its journal" is therefore `main`'s;
the branch's two facts (the note's birth identity and the address's state) exist because `main`'s manager is not there to ask.
The branch's own finding that its worktree-gone path unlinked the note
(quoted in `a_service_whose_worktree_went_keeps_its_note_and_is_not_read_as_stopped`)
is a hole in its mechanism and not a state `main` can reach.

### S12: The files of a removed worktree are swept, and a live service keeps its own | KEPT

Branch tests (9):
`a_gone_worktrees_instance_loses_its_claim_file_with_its_other_files`,
`a_live_address_keeps_its_claim_file`,
`a_live_address_whose_note_is_stale_is_left_alone`,
`a_service_removes_a_leftover_claim_file_and_leaves_a_held_one`,
`a_service_removes_only_the_note_that_names_it`,
`a_worktree_that_came_back_keeps_its_service`,
`forgetting_a_stopped_instance_removes_its_claim_file`,
`the_files_of_an_instance_whose_service_is_there_are_kept`,
`the_sweep_ends_a_service_that_takes_connections_and_greets_nothing`.

`main`:
yes for the state,
by the manager.
`package/git-policy/cli/src/native/service/service_units_of_removed_worktrees.rs` sweeps the instances of gone worktrees and stops their units,
and `service_files_of_a_stopped_instance.rs:1` to `:40` says which files a stopped instance leaves and which a kept journal keeps.
Controls:
`service_units_of_removed_worktrees_tests.rs:405` `the_sweep_stops_the_units_of_gone_worktrees_only`,
`:730` `a_journal_that_keeps_a_plan_of_a_repository_that_is_there_stays`,
`:845` `a_refused_stop_is_reported_and_its_note_kept_for_the_next_sweep`,
`:909` `a_note_that_is_a_named_pipe_names_nobody_at_once`.
Six of the branch's nine measure its claim file or its pid note,
which `main` has no counterpart for.

### S13: A live-but-silent service is waited for, and a frozen one is told from it | SENTENCE

Branch tests (6):
`a_fresh_beat_is_a_working_service_and_a_stale_one_is_not`,
`a_service_with_no_beat_is_judged_by_the_log_beside_it`,
`the_thread_moves_the_beat_and_an_earlier_services_end_leaves_a_newer_beat`,
`a_service_that_keeps_no_beat_is_ended_and_one_that_beats_is_waited_for`,
`a_service_that_takes_the_connection_and_greets_nothing_is_said_to_be_recovering`,
`a_service_that_greeted_and_then_says_nothing_is_the_service_that_stopped`,
and `service/wait_ceilings_tests.rs` `a_service_that_greeted_and_went_silent_ends_the_wait_under_the_silence_bound`.

The beat is a file moved every `BEAT_EVERY`,
fresh under `BEAT_PATIENCE` (2 s in the issue's own words),
and a service of an earlier release is judged by its log's mtime.

`main`:
`NONE` for the beat file.
`main` has a protocol `Heartbeat` instead
(`service_server_beats_while_recovering_tests.rs:279` "a service that is recovering still proves it lives,
once a second"),
which only a connected client sees,
and it repairs a service that greets nothing by asking the manager to restart the unit once:
`service_client_reach_service_tests.rs:974` `a_running_unit_that_greets_nothing_is_asked_to_restart_once_and_the_service_is_reached`.
Where no manager answers,
`main` fails the commit
(row `S18`).
Verdict below row `S13` in step 4.

### S14: A newer service is kept and serves, an older one is replaced | ROUND

Branch tests (7):
`the_numbers_decide_first`,
`a_pre_release_is_read_as_a_number_and_before_the_release`,
`a_text_that_is_not_a_release_is_not_ordered`,
`a_client_keeps_a_service_of_a_newer_release_and_asks_it_to_leave_not_once`,
`a_client_replaces_a_service_of_an_older_release`,
`a_service_of_another_release_is_replaced_by_a_commit`,
`a_service_of_another_release_is_asked_to_retire`.

`main`:
`NONE` for the order.
`package/git-policy/cli/src/native/service/service_client_listen_and_ask_to_retire.rs:528` `ask_to_retire`
reads the greeting's version and asks *whatever* answered to retire,
with no comparison of releases,
so a client of an older release asks a newer service to leave.
Control:
`service_client_reach_service_tests.rs` `a_service_of_another_release_that_outlasts_the_bound_is_ended_once_and_said_once`,
which asserts the ask rather than the release order,
and `a_service_of_another_release_is_asked_to_retire`.

### S15: A manager, where this session has one, is an enhancement only | ROUND

Branch tests (9):
`the_bus_is_ours_only_when_its_socket_sits_in_our_runtime_directory`,
`a_manager_is_asked_only_for_this_commands_own_session`,
`a_probe_that_does_not_answer_in_time_is_no_manager`,
`a_probe_whose_child_cannot_be_reaped_answers_within_its_bound`,
`the_start_through_the_manager_wraps_the_bases_own_words`,
`with_a_manager_of_this_session_the_service_is_started_as_its_scope`,
`with_a_manager_that_does_not_answer_in_time_the_base_starts_the_service`,
`a_scope_that_made_nothing_answer_ends_its_own_service_and_no_other`,
`a_scope_that_reports_no_process_number_does_not_hold_the_base_start_back`.

`main`:
`NONE`.
`main`'s manager is the only way a service starts;
there is no probe,
no fallback to a plain start,
and no gate on whose bus it is.
The branch's `with_a_manager...` controls are the two the decision of 2026-11-12 asks for
("using one only as an enhancement",
`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:23`),
and `main` has no control that takes the manager away and leaves the base whole.

### S16: The route is the runtime directory, the worktree and the program; no bus takes part | ROUND

Branch tests (9):
`the_program_and_the_runtime_directory_mean_a_route`,
`no_runtime_directory_is_no_route`,
`an_existing_socket_is_used_without_a_program`,
`a_worktree_with_no_route_starts_nothing`,
`a_command_with_no_runtime_directory_gets_one_under_its_home`,
`the_fallback_folder_leaves_room_for_a_socket_name`,
`the_paths_are_the_ones_the_unit_used_to_name`,
`the_state_folder_comes_from_the_environment`,
`a_reachable_git_directory_names_the_runtime_directory_setting`.
The hand-over's own bound is row `S21`.

`main`:
two of the ten are `main`'s own state under another name,
and the rest are `NONE`:

- `an_existing_socket_is_used_without_a_program` is `main`'s
  `landing/service_route_tests.rs:207` `an_existing_socket_is_used_as_it_is`
  (a route with nothing to set up).
- `no_runtime_directory_is_no_route` is inside `main`'s
  `service_route_tests.rs:286` `anything_less_has_no_route` ("no runtime directory").
- `the_program_and_the_runtime_directory_mean_a_route` is the branch's;
  `main` requires a bus as well,
  which `service_route_tests.rs:250` `the_bus_and_the_program_mean_provisioning` asserts.
- The `~/.run` fallback and the four `service_host_of_a_worktree` tests are `NONE`:
  `main`'s `RouteInputs` has no such fallback and
  `choose_route_or_reason` returns `NoRoute::NoRuntimeDirectory` without a directory
  (`service_route.rs:305`).

### S17: `service status` names another account's address and a queue that is no answer | ROUND

Branch tests (3):
`the_status_of_an_address_another_account_holds_says_so`,
`the_status_of_a_service_that_queues_but_never_greets_says_it_does_not_answer`,
`the_status_of_a_service_whose_queue_is_full_says_it_does_not_answer`.

`main`:
partly.
`package/git-policy/cli/src/native/landing/service_route_what_the_status_answers.rs:173` `service_status`
already separates `Answered::Greeted` (`:214`),
`Answered::SaidNothing` (`:219`) and `Answered::Nothing` (`:230`),
so the queue and greets-nothing states are `main`'s;
but `asking` (`:86`) maps `Reached::OtherAccount` onto `Answered::Nothing`,
so a foreign holder is reported as "does not answer here" and never as another account's process,
which is the branch's first test and is `NONE` on `main`.
Controls on `main`:
`landing/service_route_tests.rs` `the_status_of_an_unreachable_git_directory_says_the_cause`,
and no control for the two queue states
(the state is asserted only at the connect layer,
`service_client_connect_within_a_bound_tests.rs:254`).

### S18: A commit whose service is frozen before its greeting still lands | ROUND

Branch tests (3):
`a_commit_whose_service_stopped_is_served_by_a_fresh_one`,
`a_service_that_wakes_after_the_commit_lands_makes_no_second_commit`,
`a_commit_that_finds_a_dying_instance_ends_within_the_wait_a_live_service_is_given`.

`main`:
`NONE` where no manager answers.
`package/git-policy/cli/src/native/binary/binary_commit_when_the_service_stops_tests.rs:465`
`a_commit_whose_service_stopped_names_the_wait_and_leaves_the_staged_work`
stops the fixture's service with `SIGSTOP` and asserts
`assert_eq!(ran.code, Some(1), "a commit whose service stopped fails: {words}")`,
`took >= Duration::from_secs(10)`,
`words.contains("was not made")` and `words.contains("restart")`.
With a manager that answers,
`main` does better by restarting the unit
(`service_client_reach_service_tests.rs:974`),
which is the "main restarted the unit in about two seconds" the branch's own doc comment quotes.
The three assertions are the ones the branch reverses in place,
so the same file at the branch tip asserts `Some(0)` and a new commit.

### S19: A client is greeted while the journal is being restored | KEPT

Branch test (1):
`a_client_is_greeted_while_the_batches_an_earlier_release_left_are_recovered`.

`main`:
yes.
`package/git-policy/cli/src/native/service/service_server_greets_before_the_journal_is_restored_tests.rs:190`
`a_client_is_greeted_beaten_and_landed_while_the_journals_plan_gives_no_answer`
holds the journal's plan and asserts the client is greeted,
beaten and landed.
The branch's test extends the held recovery to the *shared* journal of earlier releases,
which is the branch's own file layout.

### S20: A named pipe where a record goes answers nothing at once | KEPT

Branch test (1):
`a_regular_file_reads_and_a_named_pipe_answers_nothing_at_once`.

`main`:
yes,
by another module and a source guard.
`package/git-policy/cli/src/native/foundation/plain_file.rs:133` `open_without_blocking`,
`:179` `open_plain_file`,
`:226` `read_plain_file`;
control `foundation/plain_file_tests.rs:61` `anything_that_is_not_a_plain_file_is_refused_at_once`
("reading a named pipe did not finish within five seconds"),
and the source guard `source_guard/records_read_without_blocking_tests.rs:152`
`no_release_file_reads_a_record_folder_with_a_call_that_can_wait`.
The branch's `foundation/read_a_regular_file.rs` is a second module for the same rule.

### S21: The bounds of a look, a hand-over and a stop | SENTENCE

Branch tests (3):
`the_connect_bound_leaves_room_for_several_looks_in_a_commands_whole_wait`,
`a_hand_over_gives_its_own_bound_to_the_start`,
`the_bounds_end_before_the_last_resort`.

`main`:
two of the three are `main`'s under other names,
and the first is the branch's own tuning:

- The hand-over bound:
  `main`'s `service/wait_ceilings_tests.rs:308` `a_hand_over_waits_the_greeting_bound_and_never_the_commits_start_wait`.
- The stop's bounds:
  `main`'s `process/stop_of_the_service_noticed_by_its_children_tests.rs:195`
  `the_bounds_end_before_the_units_own_stop_timeout`.
- The connect bound:
  `main`'s `CONNECT_CEILING` is 5 s
  (`package/git-policy/cli/src/native/service/wait_ceilings.rs:580`),
  and its control says what that number is for
  (`service_client_connect_within_a_bound_tests.rs:254` `the_connect_bound_is_the_silence_a_working_service_keeps`).
  The branch's 1 s and its "three looks fit in `START_WAIT`" assumption belong to its own start loop,
  which `main` does not have.

### S22: Two states renamed with no change of behaviour | KEPT

Branch tests (2):
`a_request_that_was_never_sent_keeps_the_answer_that_nothing_was_reached`,
`the_start_names_the_service_mode_words_and_the_worktrees_files`.

`main`:
both are `main`'s,
renamed:

- `service/service_client_tests.rs:390`
  `a_request_that_was_never_sent_keeps_the_answer_that_nothing_answered` (the branch's "...nothing was reached").
- `service/service_main_tests.rs:137` `the_unit_starts_the_program_with_the_service_mode_words`
  (the branch's start-arguments reading of the same fact).

### S23: An earlier release's leftover units are retired, and nothing else is | KEPT

Branch tests (7):
`the_earlier_releases_files_go_and_nothing_else_does`,
`the_notes_folder_keeps_what_this_program_did_not_write`,
`the_socket_units_are_stopped_in_the_managers_own_words`,
`the_stop_is_asked_only_for_this_sessions_own_bus`,
`a_runtime_directory_without_an_earlier_release_does_nothing`,
`a_stop_ask_whose_client_cannot_be_reaped_answers_within_its_bound`,
`a_command_served_by_its_own_release_removes_no_earlier_releases_unit_file`.

`main`:
yes for the state.
`package/git-policy/cli/src/native/service/service_provision_earlier_service_retirement.rs:1` to `:14`
retires the earlier releases' units before provisioning,
through the ownership checks in `service_provision_unit_file_ownership_and_writes.rs`
(`is_own_unit_file`,
`carries_own_marker`,
`remove_settled`),
and stops the earlier socket units through the manager.
Controls:
`binary/binary_service_upgrade_tests.rs:133` `a_signed_commit_replaces_a_running_0_5_4_service_whose_program_was_deleted`,
which writes the two 0.5.4 unit files (`:170` to `:179`) and asserts the old service retired;
`binary/binary_service_upgrade_one_executable_tests.rs:407`
`the_unit_of_the_second_program_is_rewritten_and_the_old_service_retires_without_losing_a_commit`;
and the ownership checks' own controls in `service_provision_unit_file_ownership_and_writes.rs`
(`is_own_unit_file` `:80`,
`carries_own_marker` `:96`,
`remove_settled` `:166`).
The branch's version removes the *same* files while asking no manager,
and gates the one `systemctl --user stop` it still needs on whose bus it is
(its own answer to issue 6293);
`main` has no such gate because `main` asks the manager for everything.

### S24: A command reaches a service of this account and this release, and is told what it waits | KEPT

Branch tests (6):
`a_connection_of_another_account_is_refused_and_told_nothing`,
`an_address_nothing_listens_on_ends_with_the_plain_failure`,
`a_service_that_greets_is_reached`,
`a_service_that_greets_after_the_starts_own_bound_is_still_served`,
`a_service_that_greets_slower_than_a_look_does_not_make_the_wait_run_for_ever`,
`the_notice_of_a_wait_reaches_the_person_before_the_wait_ends`.

`main`:
four of the six are `main`'s:

- A process of another account is not this worktree's service:
  `package/git-policy/cli/src/native/service/service_client_listen_and_ask_to_retire.rs:84`
  `Ok(_another_account) => Reached::OtherAccount,`,
  with the kernel's own answer read at `:145` to `:166` (`SO_PEERCRED`).
  Control:
  `service_client_listen_and_ask_to_retire_tests.rs` `a_connection_of_this_account_is_accepted_and_another_is_not`,
  which is a control of the comparison rather than of the client's silence;
  the branch's end-to-end "the program was sent nothing" is the stronger control and the only one of its kind.
- An address nothing listens on:
  `service_client_reach_service_tests.rs:1201` `an_address_nothing_listens_on_is_the_service_that_did_not_start`.
- A greeting that comes late still lands the commit:
  `service_client_reach_service_tests.rs:764` `a_greeting_four_seconds_late_lands_the_commit_and_nothing_is_restarted`.
- The notice of a wait reaches the person before the wait ends:
  `service_client_reach_service_tests.rs:1399`
  `the_notice_of_a_wait_with_no_manager_reaches_the_person_before_the_wait_ends`.

The other two are the branch's own look loop (a look's bound and a start's bound),
which `main` does not have (row `S21`).

## Step 4: each state `main` does not cover

For every `ROUND` and `SENTENCE` row:
how it is reached without a person forcing anything,
what is lost,
whether a record shows a real run meeting it,
and the verdict with the cheapest change and its one control.

`S1`,
a commit with no service manager.
Reached by any commit where no session bus exists or where the bus names another directory than the runtime one:
a container,
a cron job,
`env --unset=DBUS_SESSION_BUS_ADDRESS`,
a throwaway `HOME` and `XDG_RUNTIME_DIR` under an agent's run folder.
Lost:
the commit,
and the person's time,
not their bytes:
`main` writes the refusal (`binary_service_no_manager_tests.rs:95` to `:96`) and leaves the edit and the index as they were.
Records:
issue 6293's throwaway-clone run (`gh issue view 6293`,
"the account's real user manager still got a commit-service unit"),
issue 6620 (closed:
a TypeScript unit-test run's fixtures got services from the account's manager),
issue 6586 (closed,
same cause,
threaded run),
and the branch's Alpine container proof (a commit in 80 ms with no `systemd`,
no `dbus-daemon` and no bus,
`doc/planning/cli-git-commit-service-without-a-service-manager.md` on the branch,
part 6).
Verdict `ROUND`:
the recorded decision requires it
(`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:21` to `:23`),
and a real run met it (6293).
Cheapest safe change:
the branch's base,
the wrapper starting its own server
(`service_server_start_by_the_wrapper.rs` and `service_server_start_spawns_a_detached_process.rs` on the branch),
taken onto `main` under its own manager path.
One control:
`a_first_commit_starts_the_service_itself_and_writes_no_unit_file`
beside the reversed `a_commit_with_no_service_manager_stops_plainly_and_changes_nothing`,
which is exactly what the branch did.

`S2`,
one service per worktree on a machine with no manager.
Reached by the same states as `S1`;
the cheapest change is the same base,
and its control is `the_next_command_finds_the_service_the_first_one_started`
beside `two_starts_at_once_leave_one_service`.
Lost and reached as in `S1`.

`S3`,
the start marker.
Reached by two commands that both find no service,
or by a command killed between the marker and the greeting.
Lost:
one duplicated start and one confusing failure where two starts race (the branch's own words,
"harmless but writes two log files"),
and a stuck start for ever where a killed command's marker is not taken over.
Records:
none of a real run on `main`;
the branch's review reproduced the empty-marker window
(`a_marker_is_never_readable_without_its_owner`'s doc comment,
review of `76a08c9fac`,
finding 3,
part 1).
Verdict `ROUND` as part of `S1`'s base:
the marker is what makes the base's start safe,
and the recorded decision requires the base.
One control:
`one_taker_of_the_marker_wins` beside `a_marker_whose_owner_is_gone_is_taken_over`.

`S4`,
the detached process and its own log.
Reached by the first commit of a worktree with no manager.
Lost:
nothing of the person's,
and the terminal's own lifetime of the service where it is not detached.
Records:
none on `main`;
the branch's control reads `/proc/<pid>/stat`.
Verdict `ROUND` as part of `S1`'s base.
One control:
`the_started_process_leaves_the_commands_session_and_writes_to_its_file`.

`S6`,
the service's own bounded log.
Reached by any service start where no manager captures standard error:
a container,
a cron job,
a private runtime directory.
Lost:
the record of why a service that did not come up did not come up;
on `main` in those states the service cannot start at all,
so nothing is written and nothing is read.
Records:
the branch's review read a log that held `started` and `ready` and no exit line
(`a_service_whose_error_is_a_file_keeps_its_exit_beside_the_journal_entry`'s doc comment).
Verdict `ROUND` as part of `S1`'s base:
the decision's own list of losses names it
("logs need a home with a bound on their size").
One control:
`a_file_past_its_cap_is_emptied_and_one_under_it_is_kept`
beside `a_line_the_journal_takes_is_also_written_to_a_plain_file`.

`S9`,
the pid note and the ending of only that process.
Reached by a service that must be ended without a manager:
a frozen service a commit meets,
or `service stop` on a wedged one.
Lost:
nothing of the person's;
the risk the branch's note guards is a signal to a *wrong* process (a reused number),
which is a harm to another program rather than a loss of work.
Records:
none of a real signal to a wrong process;
the branch's review (`567ae37198`,
findings 3 and 4) reproduced the window by reading.
Verdict `ROUND` as part of `S1`'s base.
One control:
`a_service_this_command_did_not_start_is_left_alone` beside `a_service_without_a_handle_is_not_signalled`.

`S10`,
`service stop`.
Reached by a person following the failure text,
which on `main` names `systemctl --user restart <unit>`
(`binary_commit_when_the_service_stops_tests.rs:465` asserts `words.contains("restart")`).
Lost:
nothing;
the command is a convenience whose substitute on `main` is the manager's own client,
and on a machine with no manager there is nothing to substitute.
Records:
the branch's own planning page lists it as "what is left" in one revision and built in the next;
no record on `main` shows a run blocked by its absence.
Verdict `ROUND` only as part of `S1`'s base,
because with no manager there is no other way to end a wedged service;
its own body is a `SENTENCE`'s worth of change
(a subcommand and its four words).
One control:
`a_service_that_answers_is_asked_to_leave_and_the_command_says_so`
beside `an_address_nothing_answers_on_is_nothing_to_stop`.

`S13`,
the beat.
Reached by a service that is alive and silent:
stopped in a debugger,
starved of CPU,
or still building its runtime.
Lost:
on `main`,
the commit:
the greeting silence is bounded and the service is restarted through the manager once,
and where no manager answers the commit fails after `START_WAIT`
(row `S18`).
Records:
the review of `e347be3115` (part one,
finding 2) measured 122,308 ms and a failure where `main` restarted in about two seconds
(the doc comment of the branch's `a_service_that_keeps_no_beat_is_ended_and_one_that_beats_is_waited_for`);
that is a run of the branch,
not of `main`.
Verdict `SENTENCE`:
the state is real and cheap to reach,
but `main`'s own answer (restart once,
then a named failure) loses no bytes and no record shows its own run meeting the hole.
The sentence:
"`main` tells a service that stopped inside itself from one that is still starting by asking the manager to restart the unit once,
and a service it cannot restart is reported by `service status` as one that took a connection and sent nothing;
a file a service moves while it works is the branch's answer and is not needed while a manager answers."
Where it belongs:
`package/git-policy/cli/SPEC.md`,
beside the wait for the commit service.
A control would be `a_running_unit_that_greets_nothing_is_asked_to_restart_once_and_the_service_is_reached`'s
opposite arm,
which `main` already has.

`S14`,
the release order.
Reached by the hours after an upgrade,
which is every commit in that window:
a service of another release still holds the address,
or the account's manager has one loaded.
Lost:
the commit:
the branch's planning page records the audit of `alpha.14`,
where a client sent `retire` a hundred times in ten seconds to a healthy newer service and
"the commit failed after ten seconds with the edit still staged".
Records:
that audit (the branch's page,
"The retire storm,
fixed"),
which measured `main`'s model of the state;
no issue on `main` holds it.
Verdict `ROUND`:
a real run met it.
Cheapest safe change:
compare the two release texts the greeting and this build carry,
ask a *lesser* release to retire and use any other,
and have the service honour one ask per life.
One control:
`a_client_keeps_a_service_of_a_newer_release_and_asks_it_to_leave_not_once`
beside `a_client_replaces_a_service_of_an_older_release`.

`S15`,
the manager as an enhancement.
Reached by every machine that has a manager,
which is this workstation:
the state is not the manager's absence but the manager's *failure*,
a reload that holds it (139,770 ms measured on 2026-11-12),
a start it does not answer.
Lost:
the commit,
where the manager is busy,
because `main` has nothing to fall back to.
Records:
issue 6286 (a manager-wide reload during service recovery ends the desktop session),
`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`,
and the decision's own words ("Progressively enhance",
`:134`).
Verdict `ROUND`:
the recorded decision requires it,
and a real run met it (6286,
the reload).
Cheapest safe change:
keep whatever the base (`S1`) starts,
and make the manager's scope a probe-then-start with a 2 s bound and a plain fallback,
never a condition of the commit.
One control:
`with_a_manager_that_does_not_answer_in_time_the_base_starts_the_service`
beside `with_a_manager_of_this_session_the_service_is_started_as_its_scope`.

`S16`,
the route without a bus,
and the `~/.run` fallback.
Reached by any command that names no `XDG_RUNTIME_DIR`
(a container,
a service's own child,
a cron job,
`env --unset=XDG_RUNTIME_DIR`) or that names one while the inherited bus belongs elsewhere (issue 6293).
Lost:
the commit.
On `main` in the first state the commit stops with `NoRoute::NoRuntimeDirectory`,
in the second with `NoRoute::NoServiceAndNoManager`.
Records:
issue 6293,
issue 6437 (a low descriptor limit read as "no user service manager",
commit not lost),
issue 6815 (closed:
the sentence for a session with no service and no manager),
and the branch's container run with `XDG_RUNTIME_DIR` unset.
Verdict `ROUND`:
the decision of 2026-11-13 requires the private-runtime-directory boundary to end in a served commit,
and real runs met both states.
Cheapest safe change:
the branch's `service_host_of_a_worktree.rs` fallback (`~/.run`,
made private at every start),
and the route that asks nothing of a bus.
One control:
`a_command_with_no_runtime_directory_gets_one_under_its_home`
beside `the_fallback_folder_leaves_room_for_a_socket_name`.

`S17`,
`service status` naming another account's address.
Reached by an abstract-named address,
which has no mode bits,
so another account's program can hold the name this worktree's service would use;
`main`'s own code says so
(`service_address_of_a_worktree.rs:28` to `:33`).
Lost:
a person's time:
the status says "does not answer here" and sends them to nothing,
where the truth is a program that is not theirs.
Records:
none of a real run;
the branch's review (`e347be3115`,
part two-a,
finding 4,
second half) reasoned it out.
Verdict `ROUND` only as part of `S1`'s base,
because it is a sentence the base's own status needs;
on its own it is a `SENTENCE`'s change
(one arm of `asking` and one line of the report).
One control:
`the_status_of_an_address_another_account_holds_says_so`.

`S18`,
a frozen service's commit.
Reached by a service stopped at an instruction while it held the address:
a debugger,
a starved acceptor,
a kernel stall,
or a manager too busy to restart the unit.
Lost:
the commit:
`main` fails it after `START_WAIT` with "this commit was not made" and tells the person to run it again
(`binary_commit_when_the_service_stops_tests.rs:465`).
Records:
the branch's review measured the branch's failure at 122,308 ms (row `S13`);
`main`'s own record of the state is its control,
and the owner's rule of 2026-11-03 is "Commits should never fail."
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6850`),
whose named exceptions do not include a frozen service.
Verdict `ROUND`:
a recorded decision of the project requires it
(a commit fails where real Git would succeed and no named exception covers it).
Cheapest safe change:
where the address accepts and greets nothing and no manager can restart the unit,
end that process through its note and start this release's server,
then send the request again (the journal's record makes it safe).
One control:
`a_commit_whose_service_stopped_is_served_by_a_fresh_one`
beside `a_service_that_wakes_after_the_commit_lands_makes_no_second_commit`.

`S21`,
the connect bound.
Reached by a command whose wait spans a service that starts between two looks.
Lost:
a commit that could have landed waits its own bound and then fails
(the branch's doc comment:
at 5 s "a whole wait held one look and no second one").
Records:
none of a real run on `main`;
the branch's own measurement is 2,000 connects,
whose slowest was 62.6 ms,
which `main`'s 5 s already covers.
Verdict `SENTENCE`:
`main` does not run that loop,
so the state is the branch's own and nothing on `main` is lost by not having it.
The sentence:
"`main`'s connect bound is five seconds,
the silence a working service may keep,
and it is not a look in a repeated wait;
a build that waits by looking again needs a shorter bound,
and the number it needs is the branch's to measure."
Where it belongs:
`package/git-policy/cli/SPEC.md`'s section on the wait for the commit service,
if a later round takes the repeated look.

## Step 5: the recorded decisions that bear on the branch's design

Four decisions bear on it,
and the branch's shape rests on all four;
one planning page of `main`'s departs from them.

`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`

- `:21` to `:23`:
  "Remove systemd as a hard dependency."
  / "Bazel doesn't need it.""":
  / "besides needing no service manager and using one only as an enhancement,"
- `:89` to `:100`:
  the same words,
  and what follows from them:
  ":97" "as Bazel's client does with its server."
  and ":100" "no commit depends on it."
- `:134` to `:143`:
  "Progressively enhance."
  … "no enhancement writes a unit file or asks for a reload."
- `:169` to `:187`:
  "The manager question that was withdrawn",
  which settles that a manager is asked where there is one,
  as an enhancement,
  and that the question is withdrawn under "Remove systemd as a hard dependency."
  (`:186`).

The branch's shape rests on this decision whole:
`S1` to `S4` are its base,
`S15` is its enhancement (probe,
bound,
plain fallback,
no unit file),
and `S14` and `S6` are consequences the branch answers in its own page.

`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md`

- `:36` to `:39`:
  "Private runtime dir is the boundary (Recommended)".
  "When `XDG_RUNTIME_DIR` is not the directory the inherited bus belongs to,"
  / "the wrapper does not use that bus and runs its commit service inside the private directory,"
  / "in line with the decision of 2026-11-12 that the service needs no service manager."

The branch's `bus_is_ours` gate (`service_server_start_through_the_manager.rs` on the branch)
and its `~/.run` fallback (`S16`) are this decision made code.
`main` implements the first half (the gate) and not the second (the commit),
which is `S16`'s gap.

`doc/decision/cli-git-wrapper-owner-answers-2026-11-05-to-2026-11-14.md:63` to `:66`

- "Where no address can reach a commit service" … "Stop with the reason (Recommended)".

The branch keeps it:
a command that cannot reach or start a service stops named and never falls back to real Git,
and `SPEC.md`'s "the service is the only writer" stands at the branch tip as it does on `main`.
So this decision is not the branch's departure from `main`;
it is the rule both keep.

`doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md:263` to `:276`

- "The owner's answer of 2026-12-02:
  the hold is over",
  which lifted the hold this issue waited under.

It bears on whether this work may be picked up at all,
not on the design.

`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6850`

- "Commits should never fail.":
  the owner's rule of 2026-11-03,
  quoted here as the session sets one of its named exceptions beside it.

The branch's base is the one route on record that keeps a commit landing where no manager answers;
`S18` is the rule applied to a frozen service.

The departure from `main`'s own planning,
which the 2026-11-12 decision overturns:

- `doc/planning/cli-git-resident-service.md:325` to `:326`:
  "The service is never started by the wrapper."
  / "The operating system starts it on demand through socket activation,"
- `:935` to `:947`:
  the platform sentence for "Linux without a user systemd",
  "turn on user services (`loginctl enable-linger`) or use a distribution with systemd",
  which is the sentence `main` still prints
  (`SRC`:
  `binary_service_no_manager_tests.rs:97` to `:100` asserts `stderr.contains(LINGER_COMMAND)`).

The branch removes that sentence's state rather than its words;
`main`'s page is the design the branch replaces,
and no decision on `main` has been rewritten to say so.

## Step 6: my reading of the issue, and the three ways forward

What a closing of issue 6386 would have to show,
read from its own text:

1. a commit is made where no service manager answers (its "What is wanted"),
   with the control that says so;
2. the account's manager is asked nothing on a throwaway session's behalf (its "What is known",
   issue 6293),
   with 6293 closable or narrowed;
3. the review's answers are recorded where a later round can read them (its "What would count as done"),
   on `main` and not only on six unpushed refs and two issue comments;
4. the owner's question recorded (already true,
   `1d`);
5. the branch merged,
   with its 121 conflicts resolved and the result's controls green.

What this table says for each way forward:

**The branch merged as it stands once it is brought up to `main`.**
Evidence for:
it is the only place the twelve `ROUND` states exist at all,
and each has a committed control (step 3's rows).
Evidence against:
the merge is 121 conflicted paths in a package whose `src/native/service` `main` rewrote around the manager
(1,699 commits,
54,323 insertions under the branch's paths),
so "brought up to `main`" is a rebuild of the service layer,
not a merge;
and `main` has since gained two of the branch's own states under other names
(`S5`,
`S11`,
`S12`,
`S19`,
`S20`,
`S22`,
`S23`),
so a straight merge would carry duplicate modules (`read_a_regular_file`,
`service_address_takeover_claim`,
`service_beat_of_an_instance`) beside `main`'s.
What it would deliver:
`S1` to `S4`,
`S6`,
`S9`,
`S10`,
`S14`,
`S15`,
`S16`,
`S17`,
`S18` at once,
which is the whole of the issue's wanted sentence.

**Its states rebuilt on `main` by a fix round from this table.**
Evidence for:
`main` already holds the manager model,
the sweep,
the status and the record reading the states need,
and nine rows (`KEPT`) need nothing;
the twelve `ROUND` rows reduce to four changes:
the base's start (`S1` to `S4`,
`S6`,
`S9`,
`S16`),
the manager as enhancement (`S15`),
the release order (`S14`),
and two smaller ones (`S17`,
`S18`,
`S10`);
`main`'s own code already has the two facts the base needs most
(`bind_path`'s refusal rule,
`Reached::OtherAccount`,
the `plain_file` reading).
Evidence against:
the base is not a small change inside `main`'s shape:
`main`'s route,
provisioning,
unit texts and manager client are the *only* way a service starts,
so a round would either keep them and add a second start path (the branch's own warning:
"a second way is a second thing to test"),
or remove them,
which is the branch's own deletion list (32 files,
`service_provision*`,
`systemd_dbus*`,
both unit templates).
No row of this table is a bounded edit that leaves the manager model whole.

**The branch left where it is.**
Evidence for:
nothing on `main` is broken by leaving it:
`main`'s refusal is documented and controlled,
its manager path works on this machine,
and `KEPT` rows show the states people meet most are covered.
Evidence against:
the recorded decision stays unmet (twelve `ROUND` rows),
issue 6293 stays open,
and the branch's merge cost grows with every commit `main` takes under `package/git-policy/cli`;
`main` moved 1,699 commits under those paths in the sixteen days since the branch's tip.

The choice is not mine and I recommend none.

## What I could not reach by reading

- Whether the branch's tests pass at the tip.
  I built nothing and ran no test,
  as the brief says.
  Every control in step 2 is read,
  not run;
  a row marked `KEPT` says `main`'s code and control do the same thing,
  not that either suite is green.
- Whether the 121 conflicted paths resolve cleanly by hand.
  `git merge-tree` says they conflict;
  what a resolution loses needs a merge to measure,
  which this round does not do.
- What the branch's `service stop` and its claim file cost on a real start.
  The branch's own page measures the commit path (a median first commit 90 ms either side of a start),
  not the claim's three system calls.
- Whether `main`'s two service modules that share a stand-in still fail threaded;
  issue 6522 is closed and I read no re-run.
- Whether a real run of `main` met `S13` (a frozen service) or `S17` (a foreign holder).
  No record names either;
  what would settle each is one run of `main` with a stopped service and with another account's program holding an abstract name,
  and neither exists on record.

## Seen on the way

- `main`'s `binary_service_no_manager_tests.rs:97` to `:100` still prints `LINGER_COMMAND`
  (`systemctl --user enable-linger`-shaped advice) for a state issue 6815 showed it names the wrong cause for,
  and 6815 is closed with the sentence unchanged in that test.
- `main`'s `bind_path` (`service_server_socket_binding.rs:156`) probes a stale socket with a plain blocking `connect`,
  which waits on a full queue;
  the branch's own review found that shape and bounded it (`S5`).
  On `main` no client takes an address over,
  so the wait is not on a commit's path.
- The branch's six review refs are unpushed,
  so the review's written answers exist only in this checkout's Git store and in two issue comments.
