# The three `source_guard` checks the locked-unit stop's merge left red are green again

Unapproved and non-final:
the owner declares completion.
This is a round's own account of what it changed,
checked and left open,
not a statement that the work is done.

The branch is `fix/git-policy-cli-the-three-source-guards-the-merge-of-the-locked-unit-stop-left-red-on-main-are-green-again`,
made from `main` at `54b3434c1c`.
Three merges of `origin/main` happened on it:

- the first was a fast-forward to `3070da05ca` (`git merge origin/main`),
  taken before the first edit,
  and it brought main's documents and other packages,
  and no file of this crate;
- the second is merge commit `1bd5dc1a0c`,
  merging `d5f5826598`,
  and it brought `README.md`,
  `SPEC.md`,
  `landing/`,
  `service/`,
  `binary/`,
  `push/`,
  `the_childs_act.rs`,
  `removal_completion*.rs` and one ledger line of the printed-command guard;
- the third is merge commit `54d35e9214`,
  merging `b3cd68a4ea`,
  and it brought 34 files of the crate,
  among them `worktree/worktree_removal_keeps_git_work*`,
  `worktree_remove_*`,
  `foundation/the_holders_a_forced_removal_hands_over.rs` and `the_holder_refusals_before_the_unmount.rs`,
  and two dependency-lock files,
  and no file outside those;
- the fourth is merge commit `e0fee2abad`,
  merging `c9bf81662c`,
  and it brought the unreadable record's sentence its own constant in
  `worktree_copying/a_bound_slots_removal_sentences.rs`,
  two control files and one record page,
  and none of this round's four files;
- the fifth is merge commit `bd0f1c51a8` (`git log --format=%cI` of it:
  `2026-12-03T01:57:17-05:00`),
  merging `origin/main` at `c9bf81662c`'s descendant,
  and it brought 32 files,
  none of them under `package/git-policy`,
  so the tree it leaves for this crate is the tree the end runs of step 5 measured
  (`git diff --name-only $(git merge-base HEAD origin/main)..origin/main | rg '^package/git-policy'` answers nothing).

None of the four files this round changed is among them:
`git log --oneline -1 origin/main -- <each of the four>` answers `c345754d4b` and `74be85bfaf`,
the commits that last wrote them,
so main has not touched them since.

## Step 1: the whole `source_guard` module on the tree before any change

Two runs were needed,
and the first one is kept because it shows what nextest's fail-fast does:

- `mise run //package/git-policy/cli:native:rented:test -- zm-r1 'source_guard'`,
  kept whole in `native-rented-source-guard-before-change.log`.
  It ran 61 of 271 tests:
  59 passed,
  2 failed and 11982 were skipped,
  and nextest printed `warning: 210/271 tests were not run due to test failure`.
- `native:rented:test -- zm-r1 'source_guard' '--no-fail-fast'`,
  kept whole in `native-rented-source-guard-before-change-no-fail-fast.log`.
  Its summary line reads:
  `Summary [  20.962s] 271 tests run: 268 passed, 3 failed, 11982 skipped`,
  and the three failing names are the three this brief names.

No other test of the module failed.
Each failure and its assertion's own words,
copied from that log:

### `every_printed_command_ends_its_options_before_the_operand_a_person_named`

```text
a value a printed command names is read by the program as an option when it begins with a dash, so every printed command builds its operand part through `crate::shell_quote::operand_after_the_end_of_options`, or through `crate::shell_quote::operand_under_a_dot_slash` where the program refuses the mark, or holds a `--` word before the value; a place that must stay goes on `KEPT_PLACES` under the class whose reason keeps it, and the list only shrinks (issue 6832):
worktree_clone_forced_removal/the_sentences_of_the_stops.rs: prints 2 placeholder(s) with no mark and no builder and is not on the list
```

### `the_release_code_keeps_blocking_work_off_the_runtime`

```text
the runtime's workers only await: a thread, a sleeping clock, a child start outside `start_retry` or a blocking call inside a task stops the tasks that would end its wait (doc/planning/git-policy-cli-full-tokio.md, step T13); fix it or name it in ALLOWED with what removes it:
worktree_clone_forced_removal/the_seams_of_a_stop.rs:109 [blocking-sleep] pauses on a clock that holds the thread it runs on; a wait the runtime can end is `tokio::time::sleep`
```

### `every_test_wait_is_bounded`

```text
give the wait a bound of its own: a query of real Git goes through `real_git_within`, a command through `output_of_within_bound`, a child through `wait_within`, and a control of this test binary through `passed`; a `Duration` this line hands the wait needs nothing:
worktree_clone_forced_removal/the_forced_act_guest_arms_the_stops_report_tests.rs:139: `.output(` in `a_session_command` is an unbounded wait the ledger does not name: the ledger names 0 of the 1 waits of that call that function holds; ...
worktree_clone_forced_removal/the_forced_act_guest_arms_the_stops_report_tests.rs:232: `.output(` in `the_journal_entries_since` is an unbounded wait the ledger does not name: ...
worktree_clone_forced_removal/the_forced_act_guest_arms_the_stops_report_tests.rs:272: `.output(` in `the_journal_fields_since` is an unbounded wait the ledger does not name: ...
```

So the state this brief argued from identity is measured on a machine,
on this worktree's tree:
the three checks are red,
and only they.

## Step 2: the two printed commands

`the_sentences_of_the_stops.rs` prints the one command that starts a stopped unit again,
in two sentences,
and both placeholders stood with no end-of-options mark.
Before:

```text
... and that copy went with the unit's namespace; start the unit again with `systemctl --user start {}`.
...
Start the unit again with `systemctl --user start {unit}`.
```

After:

```text
... and that copy went with the unit's namespace; start the unit again with `systemctl --user start -- {}`.
...
Start the unit again with `systemctl --user start -- {unit}`.
```

What decided the shape:

- the guard's own doc accepts "a value with the mark already in front of it,
  which is a `--` word the segment writes itself",
  and it accepts a builder's name;
- this folder's other printed commands write the mark in the text and take the operand from the crate's quoter,
  because `rust/folder-uses-links` closes the folder against the folder that holds `operand_after_the_end_of_options`;
  the folder reaches the quoter through `crate::stale_ref_lock_message::shell_quote`,
  as `cancel-worktree-removal -- {cancel_slot}` and `git worktree remove -- {quoted_slot}` do.
  Both sentences now do the same.
- `systemctl` honours the mark.
  Measured on this host with systemd 262,
  and with a name no unit holds,
  so nothing was started:

  ```text
  systemctl --user --no-ask-password status --foo.service    -> systemctl: unrecognized option '--foo.service'
  systemctl --user --no-ask-password status -- --foo.service -> Unit --foo.service could not be found.
  systemctl --user --no-ask-password start -- --foo.service  -> Failed to start --foo.service: Unit --foo.service not found.
  ```

  The first line is the positive control:
  without the mark,
  the word is read as an option.
- the two existing assertions still hold,
  because each checks `contains("systemctl --user start")` and the mark stands after that text (`the_forced_act_guest_arms_the_stops_report_tests.rs`'s phase assertion,
  and `the_forced_act_guest_arms_tests.rs:783`).

The file's top doc now says the `systemctl` command that starts a unit again ends its options with `--`,
and each `format!` says beside itself what the mark is for and what was measured.
No other sentence of the file changed.

## Step 3: the blocking sleep

The seam that states six answers of a locked holder's stop wrote the release's pause as an inline `std::thread::sleep(pause)` at `the_seams_of_a_stop.rs:109`.
The guard reads `thread::sleep(` on every line of every release file,
and refuses it unless the file is on its list with the reason it stays.

What the guard's doc allows,
and what the neighbouring code does:

- a wait the runtime can end is `tokio::time::sleep`,
  which needs a runtime and an `await`;
  this pause is a synchronous closure's (`Box<dyn Fn(Duration)>`),
  called from the removal's order,
  which is a synchronous step;
- the release files that do pause a thread keep the pause in the file that owns it,
  and the guard's list records that file.
  `process/a_service_unit_stopped_through_the_accounts_manager.rs` already held the stop's own pause between looks,
  with the reason "the pause between looks at a locked holder's unit after its manager was asked to stop it;
  the stop runs in the forced removal's handler,
  which is a command of its own and has no task".

What this round did:

- that file now owns the pause in one function,
  `the_pause_before_the_next_look`,
  which its own look loop calls and which the seam's `wait` calls;
- the seam writes `wait: Box::new(|pause| return the_pause_before_the_next_look(pause))`,
  so no second sleeping clock stands in the folder's file;
- the guard's `ALLOWED` list is untouched,
  and its entry for the process file still matches,
  because the pause is still in that file.

Where the wait's length comes from:

- the seam's `wait` is called with `window.termination()` (`blocker_end.rs`),
  before the look after `SIGTERM` and before the look after `SIGKILL`,
  and that window is `TimeoutWindow::of_the_constants()`,
  whose `termination` is `TERMINATION_WAIT` (`forced_arm_numbers.rs:66`,
  2,000 ms,
  sized by step 22's measured 6 to 15 ms stop);
- the stop's other wait is `STOP_WAIT` (`forced_arm_numbers.rs:163`,
  2,000 ms),
  and the module's own pause between looks is `wait / POLLS_IN_ONE_STOP_WAIT`,
  cut to the deadline;
  the new function sleeps the duration it is handed and computes nothing,
  so those numbers and that order are unchanged;
- the function is called at the two places the closure was called,
  with the same duration,
  on the same thread.

What shows nothing else moved:

- the whole `source_guard` module is green (`end-source-guard.log`),
  and the forced removal's controls all pass (`end-filter-forced-removal.log`,
  355 tests,
  355 passed),
  which holds the stop's own controls by name:
  `the_stops_the_act_makes::tests::a_locked_unit_of_the_accounts_own_manager_is_stopped_and_the_removal_goes_on`,
  `the_stops_the_act_makes::tests::a_line_that_cannot_be_read_refuses_before_any_stop`,
  and the eleven of `the_units_tasks_ended_where_the_stop_did_not::tests`;
- the guest arm ran once,
  and its line prints the sentence with the mark (see step 6).

## Step 4: the three unbounded waits in the guest arm's control file

`the_forced_act_guest_arms_the_stops_report_tests.rs` waited on three children with `.output()` and no bound:
`a_session_command` (line 139),
`the_journal_entries_since` (232) and `the_journal_fields_since` (272).
Each now builds its `std::process::Command` first and runs it through `crate::captured_child_run_to_its_end::output_of_within_bound(&mut command, A_HARNESSES_COMMAND_DEADLINE)`,
which is the helper the guard's own message names for a command,
and which ends the child at the bound and reaps it.

Where each deadline comes from:

- `A_HARNESSES_COMMAND_DEADLINE: Duration = Duration::from_secs(30)`,
  added to this file,
  which had no bound for a command:
  its one bound,
  `A_HARNESSES_STOP_WAIT` (10 s),
  is the wait the phase gives the manager's stop and is handed to the stop's seams,
  so reusing it would have said the wrong thing;
- it is the harness's own bound and not a promise of the release's:
  the guest's `systemctl`,
  `systemd-run` and `journalctl` answer at once,
  and the bound only stops a hang,
  which is what the guide asks of a control's own wait over work the release grants no ceiling to;
- the sibling file `the_forced_act_guest_arms_locked_unit_fallback_tests.rs` already waits 30 s on the manager's start (`A_MANAGERS_START_WAIT`),
  so the number is the folder's own habit rather than a new one.

What the arm does with an answer is otherwise unchanged:
a success still answers `(true, text)`,
a failure still answers `(false, ...)`,
and only its words changed,
from "could not start" to "gave no answer within the harness's deadline".
The three keep their names,
their arguments,
their environment and their output trimming.

## Step 5: after the last merge of `main`

All of these ran on the machine of prefix `zm-`,
on the tree of merge commit `e0fee2abad`,
which the fifth merge leaves unchanged for this crate,
and each printed its own `DONE=` status line with exit 0.
The logs are in `keep/`:

- check:
  `end-check.log`,
  whose cargo line ends with the words `Finished dev profile [unoptimized + partial debuginfo] target(s) in 1m 54s`,
  and whose call printed `op=check exit=0`;
- clippy:
  `end-clippy.log`,
  ending with the words `Finished dev profile [unoptimized + partial debuginfo] target(s) in 1m 31s`,
  with `op=clippy exit=0`;
- the whole `source_guard` module:
  `end-source-guard.log`,
  whose summary line is `Summary [  21.621s] 271 tests run: 271 passed, 12018 skipped`,
  and whose call printed `op=source_guard exit=0`.
  Nextest prints one `test result:` line per test it runs,
  each with the module's other tests filtered out,
  so the module's own line is that summary;
- `worktree_clone_forced_removal`:
  `end-filter-forced-removal.log`,
  `Summary [  35.543s] 355 tests run: 355 passed, 11934 skipped`;
- `worktree_clone_removal_proof_and_plan`:
  `end-filter-removal-proof-and-plan.log`,
  `Summary [   6.510s] 297 tests run: 297 passed, 11992 skipped`;
- `lock`:
  `end-filter-lock.log`,
  `Summary [  24.801s] 894 tests run: 894 passed, 11395 skipped`.

No `FAIL` line stands in any of those logs (`rg -c 'FAIL'` answers nothing for each).
The three named tests' results,
read by their own names in those logs,
because a file named `..._tests.rs` is mounted as `mod tests` and a filter of the file's name matches nothing:

- `the_detached_child_tests`:
  mounted as `worktree_clone_forced_removal::the_detached_child::tests`,
  and 17 `PASS` lines name that module and no `FAIL` line does.
  A run of just that filter before the last merge answered `Summary [   4.139s] 17 tests run: 17 passed, 12236 skipped` (`native-rented-named-the-detached-child.log`);
- `removal_completion_forced_arm_tests`:
  mounted as `worktree_clone_removal_proof_and_plan::removal_completion_forced_arm`,
  and 33 `PASS` lines name it and no `FAIL` line does.
  A run of just that filter before the last merge answered `Summary [   6.128s] 28 tests run: 28 passed, 12225 skipped` (`native-rented-named-removal-completion-forced-arm.log`),
  and the last merge added its five more;
- `lock::single_owner_claim_liveness` is a release module with no test module of its own:
  `single_owner_claim_liveness.rs` declares no `mod tests` and no `#[path]`,
  and its behaviour is proved by `lock::single_owner_claim::tests`,
  which imports `crate::single_owner_claim_liveness::*` and holds the liveness controls (`a_live_owner_stops_the_next_claimant`,
  `an_owner_that_died_is_replaced`,
  `an_owner_whose_process_id_was_reused_is_replaced`,
  `an_owner_in_another_pid_namespace_is_alive_while_its_claim_is_young`,
  and `only_one_of_many_simultaneous_claimants_holds_the_item`).
  20 `PASS` lines name `lock::single_owner_claim::tests` in `end-filter-lock.log`,
  no `FAIL` line does,
  and a run of just that filter before the last merge answered `Summary [   0.111s] 20 tests run: 20 passed, 12233 skipped` (`native-rented-named-single-owner-claim.log`).

`TWO MODULES UNDER THEIR REAL NAMES:` `service::service_instance::tests` ran 8 tests and 8 passed (`end-coordinator-service-instance.log`,
`Summary [   0.025s] 8 tests run: 8 passed, 12281 skipped`),
and the log names `one_socket_address_holds_a_name_of_the_longest_length_and_no_more`,
so the filter matched;
`worktree_clone_mount::slot_identity_store::tests` ran 26 tests and 26 passed (`end-coordinator-slot-identity-store.log`,
`Summary [   0.089s] 26 tests run: 26 passed, 12263 skipped`).
No failure is named for either.

## Step 6: the guest arm

The change touches what that arm does,
because the three bounded waits are the commands it runs against a real manager and a real journal,
so the arm was run once,
as the guide's `e2e:forced-act` driver runs it:

```sh
mise run //package/git-policy/cli:e2e:forced-act -- stops-report --name zm-r1 --log-dir <the round's scratch folder>/guest-arm-logs
```

It exited 0,
on the tree of merge commit `54d35e9214`,
and its log is kept at `keep/guest-arm-stops-report-phase.log`.
The fourth merge came after it and touches none of the files the arm compiles or the stop's own code:
its crate files are `worktree_copying/a_bound_slots_removal_sentences.rs`,
`entry_slot_refusals_read_every_spelling_tests.rs` and `worktree_removal_of_a_bound_clone_tests.rs`.
The phase's own line,
with the report's sentence and the field markers,
is what a reader checks:

```text
FORCEDACT phase=locked-unit-report-names-the-stop manager=running unit=forced-act-report.service ... report=two forces were given, so this removal of the slot ... stopped the service unit forced-act-report.service of this account's own user manager, which kept the clone at ... in mount namespace <a namespace number of a machine that no longer exists>, and that copy went with the unit's namespace; start the unit again with `systemctl --user start -- forced-act-report.service`. ... journal-entry=found journal-unit-field=found namespace-after=gone tasks-after=gone ... unmount-after=accepted destroy-after=gone checkout-after=unmounted caller-job=alive
```

The log's own `test result:` line reads `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 12252 filtered out`,
and the driver's four markers are all there:
`FORCEDACT phase=locked-unit-report-names-the-stop`,
`journal-unit-field=found`,
`unmount-after=accepted` and `destroy-after=gone`.
The number in `mount namespace` is masked here and left out of this file,
because it names a guest.

## The files this round changed

Three commits,
each with its own paths:

- `d3bac09da2` (`fix(git-policy-cli): a stopped unit's two sentences end systemctl's options before the unit`):
  `package/git-policy/cli/src/native/worktree_clone_forced_removal/the_sentences_of_the_stops.rs`,
  23 added and 2 removed;
- `a22bbd8579` (`fix(git-policy-cli): the stop of a locked unit takes its pause from the one function that owns every wait of it`):
  `package/git-policy/cli/src/native/worktree_clone_forced_removal/the_seams_of_a_stop.rs`,
  14 added and 2 removed,
  and `package/git-policy/cli/src/native/process/a_service_unit_stopped_through_the_accounts_manager.rs`,
  24 added and 1 removed;
- `4ad7161c21` (`fix(git-policy-cli): the guest arm's three commands wait under the harness's own deadline`):
  `package/git-policy/cli/src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_the_stops_report_tests.rs`,
  69 added and 24 removed.

This document is the fourth file,
`package/git-policy/cli/doc/the-three-source-guards-of-the-locked-unit-stop-are-green-2026-12-03.md`,
and the same text is kept in the round's `keep/report.md`.

No file under `package/git-policy/cli/src/native/source_guard/` was changed by this round:
`git log --oneline 3070da05ca..HEAD -- package/git-policy/cli/src/native/source_guard` names only the two merges,
and the one ledger line that moved there came from main's `43f582ee16`.

## Size

Outside test files,
measured by `git diff --numstat 3070da05ca..HEAD -- <the three release files>`:
61 lines added and 5 removed.
The control file holds the other 69 added and 24 removed.
`tokei package/git-policy/cli --types Rust --exclude '*_tests.rs' --exclude '*_test.rs' --exclude 'tests'` answers 337,729 code lines,
against the owner's ceiling of about 500,000.

Nothing was cut:
no state's code was removed,
and the only refactoring is the pause moving from an inline closure into the one function that owns it,
which removes a second spelling of the stop's wait rather than adding one.

## What this brief did not decide, and what each choice cost

- Where the pause lives.
  Taken:
  a `pub(crate)` function in the process module that already owns the stop's pause,
  which adds no name to the crate's published surface and keeps the guard's recorded reason beside the sleep.
  Not taken:
  call the existing `wait_out_the_pause` of `worktree_clone_removal_proof_and_plan/removal_head_destroy.rs`,
  which is already on the guard's list,
  and add a `uses/` link from this folder to that one;
  it would have saved the new function,
  but it gives the folder a dependency on the removal plan's module for one pause,
  and that function's own doc says it is the destroy's pause.
  Not taken:
  ask for a new `ALLOWED` line for the seam's file,
  which the brief forbids and which would leave the same call in a file that has no recorded reason of its own.
- How to write the mark.
  Taken:
  the mark in the sentence's own text and the unit from the quoter the folder already reaches.
  Not taken:
  import `crate::shell_quote::operand_after_the_end_of_options`,
  which the layout rule's tolerated loop closes against this folder and whose allow list may only lose uses.
- The command bound.
  Taken:
  one new constant in the file,
  30 s,
  documented as a hang stopper.
  Not taken:
  reuse `A_HARNESSES_STOP_WAIT`,
  which is 10 s and is the manager's stop wait,
  so the number would have said something other than what it is.
- `--no-fail-fast` as a word after the filter.
  Taken:
  it runs the whole module and gives one summary line.
  Not taken:
  run each failing test's filter on its own,
  which gives three lines and no module total,
  and costs two more calls.
- The report's place.
  Taken:
  a document beside the package's other round records,
  and the same text in `keep/report.md`.
  Not taken:
  keep it only in `keep/`,
  which expires a day after the run and leaves the branch no account of this work.
- The guest arm's log.
  Taken:
  kept in `keep/` only,
  not committed,
  because it holds a namespace number of a guest;
  the report quotes the line with that number masked.
  Not taken:
  commit the log with the number replaced,
  which buys the branch the raw log but also every other line of a machine's own output.

No question is left open that blocks the work.
One thing the coordinator may want to weigh:
the fix leaves the seam's file without a never-end excuse for a pause,
which is the shape the guard's own doc prefers,
but it also means the folder cannot pause for any other reason without the same delegation.

## What was not run, and why

- The executable's target (`native:rented:test:binary`):
  this round's lines are the library's release code and a library test file,
  and no line of them is compiled into the executable;
  `check` and `clippy` compiled `--all-targets`,
  so the executable and the binary tests were compiled and linted.
- The whole crate suite,
  and the whole executable suite:
  the brief asks for one module and three filters,
  and the guide says a round runs the modules it touched and the controls its brief asks for.
- The ZFS control and the walk's two controls,
  on this workstation:
  a rented machine has no pool,
  and this round changed neither the ZFS code nor the namespace walk.
- The repository's linter as a whole-crate run:
  it was run per changed file,
  as the brief asks.
  It reports five whole-crate findings,
  three in `worktree_clone_cancel_and_settle_commands/`,
  one in `worktree_clone_forced_removal/the_acts_shapes_and_endings.rs` (a `lock` use),
  and one in `subvolume/`,
  and none is on a line this round wrote;
  it also reports 34 findings that stood before in the four files,
  and none of those is on a line this round wrote either.
  Thirty-four is what per-file lint answers when it names only those lines:
  18 in the process file (17 markdown breaks and one `rust/max-lines`),
  7 in the sentences file,
  3 in the seam file,
  and 6 in the control file.
- The mutation campaign,
  which is paused,
  and a release,
  which this round does not publish.
- No container was started,
  and no guest other than the rented machine's own was made.

## The machine, and what is left

Two machines were made,
each began `zm-`,
and each was destroyed with `mise run //package/git-policy/cli:native:rented:destroy -- zm-r1`
and `mise run //package/git-policy/cli:native:rented:destroy -- zm-r2`.
The first carried the before and after runs up to the third merge,
and the second carried the runs of step 5.
`mise exec -- mvm --backend ovh list --prefix zm-` answers `no VM begins this round's prefix`,
written to a private file in the round's scratch folder,
and no line of it is kept here.

No process,
`systemd-run` scope,
container or guest of this round is left:
every long call ran as its own `systemd-run --user --scope --slice=agent-work.slice` and ended,
the process tool holds no running job,
and the machine listing above is the guest check.

## What a reader should know about the before and after

Every claim about behaviour here rests on one of three things,
and each is named where it is made:
a real invocation (the systemd `--` probe,
the rented machine's runs,
the guest arm),
the producer's source (the guard's own doc,
`forced_arm_numbers.rs`,
`blocker_end.rs`),
or a stand-in (none was used).
No closing line for an issue is written,
because this brief's task names none.
