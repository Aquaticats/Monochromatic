# Report: which of the thirteen unstarted rounds of the commit service rebuild can run side by side

Unapproved and non-final.
A Pi run on DeepSeek wrote this for the coordinating session on 2026-12-03T23:30:30-05:00;
the owner declares completion.
It changed no file of the repository,
committed nothing and pushed nothing,
because the brief says the worktree is for reading `main` and the answers go to the coordinating session.
`main` was read in the worktree at `d826b09115` (`2026-12-03T23:12:57-05:00`),
which holds round A0's merge `9594600752`;
round A1 is running and has not merged.

The table and its reasons are `table.md`,
beside this file.
The measurements behind it are,
beside both:

- `citations-checked-against-main.txt`:
  every file:line a brief cites,
  printed out of `main`,
  one line each,
  with `ABSENT` for a path an earlier round creates.
- `files-of-each-brief-and-whether-main-holds-them.md`:
  every path each brief's `files` array names,
  marked `NEW` where this `main` does not hold it.
- `files-named-in-bodies-not-in-files-arrays.md`:
  the paths a brief names in its body but not in its array,
  found by a script over the briefs' JSON.
- `waits-i-read.ts` and `waits-i-read-output.txt`:
  the graph of waits,
  each edge this run adds or drops with its reason,
  the ready set at each step,
  the longest chain,
  the files two of the thirteen share,
  and the same computation on the briefs' own `waits_for` for comparison.
- `live-prompt-files.txt`:
  the prompt of every round alive on this machine when this run looked.

## What was read, and what was run

Nothing was built,
no test was run,
no `cargo`,
no `mise run`,
no container,
no guest,
no rented machine.
Every command was a read of this worktree or a read of the machine's process list,
and no command changed a repository of this account.
Read whole:
the fifteen briefs of this rebuild,
the plan's report,
the second-pass gate read of the plan,
issue 6386 with its comments,
round A0's merge commit and diff,
and these files of the worktree at the line numbers the briefs give:
`service/mod.rs` (whole),
`service/service_client_reach_service.rs`,
`service/service_client_settings_and_watches.rs`,
`service/service_server.rs` (the serve path),
`service/service_server_serve_settings.rs`,
`service/service_is_gone_after_a_stop.rs` (whole),
`service/service_units_of_removed_worktrees.rs` (imports),
`service/service_client.rs` (the `pub use` block),
`service/service_client_wake.rs` (the `start_watch` reader),
`service/service_client_reach_service_the_waits_own_steps.rs` (the `start_watch` readers),
`service/service_address_takeover_claim.rs` (its published items and controls),
`landing/mod.rs` (the declarations A1 and D2a delete),
`source_guard/items_nameable_from_outside_release.txt` (its header and the `service::` block),
`package/git-policy/cli/mise.toml` (the clippy lines),
and `package/linter/monochromatic-lint/src/layout_file_order_top_doc_list.rs` and
`layout_file_order_file_loops.rs` (the two linter rules a merge can break).
The branch at `7683cdd75f` was read with `git show` only,
never checked out,
for the imports of the files each round is told to build,
and that is what settles most of the waits:
a brief names the branch's file as its specification,
and the branch's imports say exactly which other round's module that file needs.

Three small scripts ran,
each with `node --experimental-strip-types`,
from the scratch folder:
the paths each brief names,
the existence check,
and the waits graph.
The repository's linter ran on the two files this report ships,
and `pandoc` rendered each of them once,
every one of those runs inside its own `systemd-run --user --scope --slice=agent-work.slice` with `CPUQuota`,
`MemoryMax`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.
The first linter run failed with
`monochromatic-lint: No monochromatic-lint.config.jsonc was found for any of the 1 input file(s).`,
kept in `lint-of-table.md-and-report.md-first-run.txt`;
`--config` with the worktree's own configuration file is what repaired it.
The green run is `lint-of-table.md-and-report.md-green-final.txt`,
exit 0 with no finding,
and each of those checks was written once under a name of its own.
No probe in a throwaway repository was needed and none ran.

## The table in short

Each line:
the round,
then the rounds it truly waits for as this run reads them.

- A2 `the-services-log-file-has-a-cap-and-the-journal-keeps-the-same-lines-beside-it`:
  A1.
- A3 `the-pid-note-names-the-process-and-only-that-process-is-ever-ended`:
  none.
- A4 `service-stop-asks-this-worktrees-service-to-leave-and-ends-a-wedged-one`:
  A1,
  A3.
- A5 `a-commit-whose-service-is-frozen-is-served-by-a-fresh-service-at-most-once`:
  A1,
  A3,
  A4,
  B2.
- A7 `the-real-git-the-service-runs-is-recorded-beside-its-own-socket`:
  A1.
- B1 `the-sweep-and-the-is-it-gone-question-read-the-services-own-records`:
  A1,
  A3.
- B2 `a-service-of-a-newer-release-is-kept-and-an-older-one-is-replaced`:
  none.
- C1 `the-manager-is-an-enhancement-that-never-holds-up-the-commands-own-start`:
  A1,
  A3.
- C2 `an-earlier-releases-units-are-retired-without-provisioning-anything`:
  C1.
- D1 `every-path-that-provisioned-now-asks-the-commands-own-start`:
  A1,
  A5,
  B1.
- D2a `provisioning-the-unit-templates-and-the-unit-writing-guard-are-gone`:
  A1,
  A7,
  B1,
  C1,
  C2,
  D1,
  and the round on issue 6286.
- D2b `the-dbus-client-keeps-only-what-the-forced-removal-and-the-route-read`:
  D2a.
- E1 `the-packages-words-say-what-the-build-does-after-the-rebuild`:
  the other twelve,
  and the two rounds outside this rebuild.

Every name above is a brief of this rebuild whose name starts `git-policy-cli-`;
the plan's letters are the ones its report uses,
and the briefs themselves carry no letter.

## The widest set that can start as soon as round 2 merges

**A2,
A3,
A7 and B2**:
four rounds.

A2 needs only A1.
A7 needs only A1,
and only for its control.
A3 and B2 need no round at all,
so they could have been started beside round A1 rather than after it.

Three more start the moment A3 merges,
and none of them needs A2,
A7 or B2:
A4,
B1 and C1.

The schedule,
if every round starts as soon as its waits allow and nothing bounds how many run at once
(computed in `waits-i-read-output.txt`):

1.  A2,
    A3,
    A7,
    B2.
2.  A4,
    B1,
    C1.
3.  A5,
    C2.
4.  D1.
5.  D2a.
6.  D2b.
7.  E1.

Seven steps after round 2 merges,
against eight for the briefs' own `waits_for` computed the same way.
The file's waits were already nearly as parallel as this reading;
what turned them into a queue of thirteen was the coordinating session's script refusing six rounds for
sharing `service/mod.rs` with round A0
(`queueing-of-the-commit-service-briefs-2026-12-03.log`).
That file is not an item:
it is one folder doc list and one declaration list,
six of the thirteen extend it,
and a merge owner checks the linter's order rule after each of them lands.
What this table buys over the file,
then,
is four things:
two rounds that can start today rather than after round 2,
one step off the critical path,
one missing wait that would have broken a build (D2a after B1),
and the list of merge points that the file-sharing refusal should have been about.

## Where the briefs' `waits_for` differs from this table, and why

Six entries differ.
Each is quoted from the briefs' JSON file.

- **A3**:
  the file says A1;
  this table says none.
  The note's file,
  the ending's file and the write into `service/service_server.rs` use only `process/process_identity.rs`,
  `process/member_signalled_through_its_pidfd.rs` and `service_instance.rs`,
  all on `main`,
  and `ServeSettings.instance` (`service/service_server_serve_settings.rs:50`) names the instance
  the note is filed under.
  The wait is wider than the work,
  and keeping it costs only that A1 merges first.
- **B1**:
  the file says A3;
  this table says A1 and A3.
  A3 is real and is the brief's own reason.
  A1 is missing:
  the branch's `service_units_of_removed_worktrees.rs` imports `service_server_start_by_the_wrapper::answered`,
  and the brief's step 5 says the instance folder is "the one round A1 names".
  A1 merges first in practice,
  so nothing is lost by the file's narrower entry;
  it is still narrower than the work.
- **B2**:
  the file says A3;
  this table says none.
  No file B2 names reads A3's note,
  and its two-release control is carried out of round A1's binary file into a
  test file of its own or into `service_client_listen_and_ask_to_retire_tests.rs`.
  This is the entry that frees a round to start today.
- **C1**:
  the file says A1,
  A3 and B2;
  this table says A1 and A3.
  B2 is not needed:
  no file C1 names is named by B2,
  and the only path they share is `service/mod.rs`,
  where each appends a declaration of its own module.
- **D1**:
  the file says A1,
  A5,
  A7,
  B1,
  B2 and C2;
  this table says A1,
  A5 and B1.
  A7,
  B2 and C2 are not needed:
  D1 names no file of any of the three,
  and its own step 5 leaves `invocation/real_git_record.rs` to D2a.
  A5 and B1 are needed and are in the file already:
  A5 because both rewrite `manager_watch_for` in `service/service_client_settings_and_watches.rs`,
  B1 because the third control D1's step 2 leans on is the worktree removal's,
  which B1 produces.
- **D2a**:
  the file says D1,
  A1,
  A3,
  A7,
  B2,
  C1,
  C2 and the 6286 round;
  this table adds B1 and drops A3 and B2.
  B1 is the correction that matters:
  D2a deletes `service_provision_host_and_manager.rs`,
  `service_provision_loaded_unit_texts.rs` and the two test-support files,
  and B1 is the round that removes their imports from four release files and their uses from five control files.
  A3 and B2 are named by no file of D2a's,
  and the only shared path is the `items_nameable_from_outside_release.txt` list,
  where each round edits lines of its own module's region.

Every other entry matches the file exactly:
A2,
A4,
A5,
A7,
C2 (stated as C1 alone,
which carries A1),
D2b and E1.

## What a merge owner must watch

The full list,
with the file and line for each,
is the section "What a merge owner must watch" of `table.md`.
The three that a clean dry merge will not catch:

- `service/mod.rs` is two order-significant lists.
  A clean merge that inserts a module above a module it uses fails the linter's `layout_file_order_top_doc_list` rule,
  and a loop between two files of the folder fails `layout_file_order_file_loops`;
  C1 makes such a loop with A1's start file unless it allow-lists that one use
  or passes the manager's start as a seam.
- `source_guard/items_nameable_from_outside_release.txt` fails on a line whose name is no longer published,
  so A5's `ManagerWatch::restart` line (`:7135`) and D1's `manager_watch_for` line (`:7141`) must go with the code,
  and both sit in one 31-line block.
  One live round outside this rebuild edits the same file today.
- After A5 and D1,
  `unit_state`,
  `start_unit` and `reset_failed_unit` in `service/service_client_settings_and_watches.rs` are named nowhere,
  and the package's clippy line is `-D warnings`,
  so whoever lands the second of the two must delete them,
  `service/service_client.rs`'s `pub use` of `manager_watch_for`,
  and the `start_watch` readers in
  `service/service_client_wake.rs:170` and five places of A5's `reach_service_the_waits_own_steps.rs`.
  A build shows it;
  a read only predicts it.

## What I could not judge by reading

- Whether D1's tree passes clippy with the `ManagerWatch` plumbing in the state A5 and D1 leave it.
  Reading says the three helpers lose their only naming;
  only a build on a rented machine settles whether `-D warnings` refuses it,
  and this run built nothing.
- Whether the linter refuses C1's loop,
  and whether its allow-list accepts the one use.
  I read both rules and exercised neither.
- Whether the `binary/` control hunks in the two big test files merge cleanly under a dry merge;
  that is a merge owner's measurement,
  not a read's.
- Whether B1's `remove_a_leftover_claim` belongs in A0's file,
  which B1 may not touch,
  or in a file of B1's own.
  A0's merged file has no such item (its `pub(crate)` functions are `path` `:87`,
  `claim` `:258`,
  `claim_seamed` `:287`),
  so the item has to be built somewhere the brief does not name.
- Whether A4's one bound and C1's two bounds can be measured on the rented machine,
  which their briefs require under `AGENTS.md` rule `LQM`.
- Whether any queued but not yet started round names a file these thirteen share.
  I read the prompts of the fourteen rounds alive when this run looked,
  and no queued one.
- Whether D2a lands before B1 and mends B1's files itself,
  which is the only way this table's added wait could be wrong:
  its step 5 does say "Mend every referrer the search of step 1 answers",
  so the order is a choice of who does the mending,
  and doing it in B1 is cheaper because B1 rewrites those files anyway.

## Seen on the way

- `service/service_is_gone_after_a_stop.rs:20` reads `wait_ceilings::SERVICE_GONE_AFTER_A_STOP` (used at `:50`),
  and B1's round replaces the wait it bounds without saying whether that constant stays.
- A1's brief leaves the branch's `pid_note()` accessor and its `PID_NOTE_ENDING` import in
  `service_server_start_by_the_wrapper.rs` "to round A3 and round C1",
  and only C1's `files` array holds that file,
  so the accessor is C1's to add and not A3's.
- D2b's step 1 cites `process/a_service_unit_stopped_through_the_accounts_manager.rs` at `:40`,
  `:398`,
  `:461`,
  `:808` and `:884`,
  and that file was split into a sibling file by `4b85013fea` after the briefs were written:
  it is 708 lines here,
  its `systemd_dbus` import stands at `:42`,
  its `active_state` call at `:485`,
  and `:808` and `:884` are past its end.
  It is the one file whose cited lines moved,
  and D2b re-reads it after D2a's merge in any case.

## State of the machine

No process,
`systemd-run` unit,
container or guest this run started is left running.
The linter and `pandoc` runs each stood in a
`systemd-run --user --scope --slice=agent-work.slice` scope with `CPUQuota`,
`MemoryMax`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`,
each scope ended with the command it wrapped,
and `systemctl --user --no-ask-password --no-pager list-units --all 'run-*.scope'` shows no scope naming
this run's scratch folder or its commands;
the failed scopes it does show belong to other sessions.
The only processes that name this run's scratch folder are the driver that started the run and its launchers,
which are not this run's to stop.
`systemctl` was called only to list units,
always with `--user` and `--no-ask-password`,
and no verb that changes a unit was used;
`systemd-run` was called only with `--user --scope` and `--slice=agent-work.slice`.
Nothing was installed,
enabled,
masked,
loaded or removed;
no `sudo` ran,
and no request went to the system's service manager.
No guest was started,
nothing was mounted,
no ZFS command ran and no `/dev/zfs` was opened.
The worktree is clean:
`git status --short` answers nothing,
and this run added no file to it.
Everything this run wrote is under the scratch folder,
and what must outlast the round is the folder's `keep/`.
