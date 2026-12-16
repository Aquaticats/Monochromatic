# What `main`'s tip built and ran after the merges of the early afternoon of 2026-12-08

Unapproved and non-final:
the owner declares completion.
This page states what one round ran on a rented machine against `main`'s tip,
after the seventeen merges of this crate's Rust of the early afternoon of 2026-12-08,
which of them the tip holds,
what each of the six runs answered,
whose each failure is,
and what it leaves open.
No issue is closed by it,
and it writes no closing line for any.

## The commit of `main` the tip holds

The round's worktree was made at `35e012912b4be7aec23d9808c36e415b2dbc5b47`
(2026-12-08T13:56:41-05:00),
the hand edit that removed the dead `wait` of the commit service's test fixture,
and its first plain `git merge origin/main` fast-forwarded it to `15ed7db42f670061d09c92b57eff95e4fc759faf`
(2026-12-08T13:58:48-05:00).

`main` moved five times while this round ran,
and the tip the six runs below are made at is `cfdb8d5eec532197c2a82f84962c6c8dacb502b3` (2026-12-08T15:56:48-05:00),
a plain `git merge origin/main` whose tree holds `644f3ac218ba201db95f81763e40aa9228fa3459`
(2026-12-08T15:53:22-05:00),
the newest commit of `main` the tip holds.
`git merge-tree --write-tree origin/main HEAD` answered 0 before each of the round's merges.
The merges `main` took in between are

- five merges to `d66308219b`
  (2026-12-08T14:23:16-05:00),
  which the round merged as `b0f18a84f7`
  (2026-12-08T14:28:50-05:00);
- two commits to `44c763b158`
  (2026-12-08T14:52:20-05:00),
  one of them `package/git-policy/cli/src/foundation/diagnostic_log_tests.rs`
  and the rest documents and TypeScript of other packages,
  which the round merged as `3134888f45`
  (2026-12-08T14:53:32-05:00);
- the crate's first lift,
  `50f3eba596`,
  which `15f9e6cc92` (2026-12-08T15:13:29-05:00) holds:
  the dependent-version planner left this crate for a package of its own,
  28 files moved with their names kept to
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/`,
  and `crate::dependent_version::<module>::<item>` became
  `monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::<module>::<item>`;
  the round merged it as `33954aa65e`
  (2026-12-08T15:16:46-05:00);
- `644f3ac218`,
  which moved sixteen items between files and removed three of them
  (`src/commit/commit_accounting.rs`,
  `src/commit/commit_reach_trace.rs`,
  `src/landing/held_push_holder_and_verdict.rs`),
  re-pathed 64 lines of `src/source_guard/items_nameable_from_outside_release.txt`,
  and changed 131 files,
  78 of them under `package/git-policy/cli/src`,
  of which 42 are Rust outside test files (906 lines added,
  996 removed);
  the round merged it as `cfdb8d5eec`.

The tip holds `c1d16c93bf`
(2026-12-08T07:24:25-05:00),
which removed the re-exports outside index files,
and it holds the two rounds this brief names,
each read by `git log --merges --first-parent origin/main --oneline --grep` on that round's name:

- `a2b433cd14`
  (2026-12-08T08:24:44-05:00),
  the merge of the round whose two-file loop between the slot identity's publication and its one winner is gone;
- `486d75fa38`
  (2026-12-08T08:30:59-05:00),
  the merge of the round whose two-file loop between the landing location and the repository read adapter is gone.

It holds each of the seventeen merges this brief lists,
and the hand edit `35e012912b` beside them.
Each line carries the commit's own `git log --format=%cI` date,
and each commit answered 0 to `git merge-base --is-ancestor <commit> cfdb8d5eec`:

- `bb8b9b7bbd`
  (2026-12-08T11:53:43-05:00),
  the no-wait sweep reaches the binary commit service's controls;
- `d5501e9485`
  (2026-12-08T11:55:34-05:00),
  the commit folder's test waits take bounds;
- `9a122a8ab1`
  (2026-12-08T12:00:44-05:00),
  the landing folder's test waits take bounds;
- `1a7f5db918`
  (2026-12-08T12:05:28-05:00),
  the binary folders' test support files take bounds;
- `02de95fa9a`
  (2026-12-08T12:38:04-05:00),
  the worktree clone folders' test waits take bounds;
- `e981157327`
  (2026-12-08T12:45:10-05:00),
  the remaining binary controls and fixtures take bounds,
  and the merge that left `Running::wait` dead at `src/binary/binary_service_commit_tests.rs:155`;
- `63c5af3eb4`
  (2026-12-08T13:12:51-05:00),
  the worktree and copy folders' test waits take bounds;
- `7be85d86a8`
  (2026-12-08T13:16:03-05:00),
  the binary ZFS,
  add sweep and holder scan arms take bounds;
- `2bc6528566`
  (2026-12-08T12:09:34-05:00),
  the repair takes its start directory and three ceilings from the caller;
- `9c585a80fa`
  (2026-12-08T12:44:32-05:00),
  five release files of `src/worktree`,
  and a loop between three files ends;
- `8960cec24a`
  (2026-12-08T12:58:26-05:00),
  the repair's Cargo-lock copy saves its file and folder through the crate's own helper;
- `8db45e623c`
  (2026-12-08T13:13:13-05:00),
  eleven items move to the files of the folders that need them;
- `60e67499fb`
  (2026-12-08T13:18:33-05:00),
  the plain-file limit stands beside the plain-file reader,
  so a use of `GIT_FILE_LIMIT` names `crate::foundation::plain_file::GIT_FILE_LIMIT`;
- `620d0bfc19`
  (2026-12-08T13:19:29-05:00),
  the push programs leave the service program,
  and `service/service_push_programs_held_in_memory.rs` is gone into two others;
- `00d7a4b10e`
  (2026-12-08T13:14:28-05:00),
  the guard of the unbounded test waits reads the lifted packages' test sources;
- `04231482c7`
  (2026-12-08T13:16:59-05:00),
  the three `service_pruned::content_removed_` controls name a state the landing really meets;
- `1b61e2b2dd`
  (2026-12-08T13:33:10-05:00),
  the relay's code leaves its index for three files of its own,
  and two guards arrive.

## The six runs at `cfdb8d5eec`

Each run was made once on one rented machine of the round's prefix `iv-`,
except the format check,
which compiles nothing and ran in the worktree.
The machine's name is left out of this page,
as the round's rule keeps a machine's label out of every file of its branch.
Each run's kept log holds `git rev-parse HEAD` as its first line,
`cfdb8d5eec532197c2a82f84962c6c8dacb502b3`,
and the run's exit status as its last.
The log names this page gives are the kept names.

### `cargo check`, every target, at `cfdb8d5eec`

Green,
exit 0.
The crate's own line,
`cargo check --locked --offline --all-targets`,
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 44.55s``,
after `Checking monochromatic-git-policy-cli v0.6.1-alpha.67`,
and the call's own line names the sources the merge changed since the call before,
`README.md`,
`src/process/signal_relay_tests.rs` and the files beside them.
The fuzz sidecar's line beside it,
which this one task compiles and no other check of this package does,
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 16.28s``,
whose last `Checking` line is `Checking git-policy-cli-fuzz v0.0.0`.
The log holds no `error[` line:
`grep --count 'error\['` answers 0.
The machine's highest memory in use while it ran was 6,936 MiB.
Its log is `check-every-target-at-cfdb8d5eec.log`.

So `main`'s tip builds for every target with the seventeen merges,
the lift and the sixteen items' move together.
Item 3 of this brief,
a mend of a build error,
had nothing to mend.

### Clippy, every target, warnings denied, at `cfdb8d5eec`

Green,
exit 0.
`cargo clippy --locked --offline --all-targets -- -D warnings`
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 02s``,
whose last `Checking` line is `Checking monochromatic-git-policy-cli v0.6.1-alpha.67`.
The log holds no line beginning `warning` or `error`:
`grep --count '^warning\|^error'` answers 0.
The machine's highest memory in use while it ran was 7,889 MiB.
Its log is `clippy-every-target-warnings-denied-at-cfdb8d5eec.log`.

So the dead `wait` the coordinating session removed by hand in `35e012912b`
was all that clippy owed on the tree it mended:
no other item is dead,
and nothing else fails it,
on the tip this page's runs are made at.

### The format check at `cfdb8d5eec`

Green,
exit 0.
`mise run //package/git-policy/cli:format:rust -- --check` ran in the worktree,
printed no file it would rewrite,
and changed nothing.
Its log is `format-check-at-cfdb8d5eec.log`.

### The whole library target at `cfdb8d5eec`

Green,
exit 0.
Its Summary line,
copied from the log,
is

```text
     Summary [ 290.789s] 12563 tests run: 12563 passed (1 slow), 61 skipped
```

The count is 94 fewer than the 12653 of the run two tips before,
because the dependent-version planner's own controls left with it in `50f3eba596`.
The log holds no FAIL line:
`grep --count FAIL` answers 0.
The machine's highest memory in use while it ran was 9,668 MiB.
Its log is `whole-library-target-at-cfdb8d5eec.log`.

The module whose file this round changed ran there by name:
`grep --count 'PASS .*push::push_progress::tests::'` answers 21,
which is every control of that module,
and the mended control is one of them.

### The whole `source_guard` module at `cfdb8d5eec`

Green,
exit 0.
It ran by its module path,
`source_guard::`,
with the nextest words the task carries,
among them `--no-fail-fast`.
Its Summary line,
copied from the log,
is

```text
     Summary [  24.111s] 312 tests run: 312 passed, 12312 skipped
```

The log holds no FAIL line.
`source_guard::every_test_wait_is_bounded_tests` holds 20 PASS lines by name in it,
`grep --count 'PASS .*source_guard::every_test_wait_is_bounded_tests::'` on the log,
and its own `every_test_wait_is_bounded` is one of them:
so no line this round wrote is an unbounded wait.
The machine's highest memory in use while it ran was 1,089 MiB.
Its log is `source-guard-module-at-cfdb8d5eec.log`.

### The executable's test target at `cfdb8d5eec`

Green,
exit 0,
and whole:
the nextest line carries `--no-fail-fast`,
so every failure would be reported and there is none.
Its Summary line,
copied from the log,
is

```text
     Summary [ 354.261s] 1567 tests run: 1567 passed (5 slow), 4 skipped
```

The log holds no FAIL line and no `panicked` line:
`grep --count FAIL` and `grep --count panicked` both answer 0.
The machine's highest memory in use while it ran was 4,131 MiB.
Its log is `whole-executable-target-at-cfdb8d5eec.log`.

## Every FAIL, by name, and whose it is

No test failed in any of the six runs at `cfdb8d5eec`.

The reds this brief names as `main`'s own are all green there,
by name in the run's own log:

- every member of `fault_trace` passed:
  `grep --count 'PASS .*::native_binary fault_trace::'` answers 60;
- every memory-limit control of `fault_limits` passed:
  the same count over `fault_limits::` answers 16;
- every control of `budget` passed,
  `a_warm_commit_stays_within_its_budget` and
  `a_commit_with_core_fsmonitor_true_costs_what_one_without_costs` among them:
  the count over `budget::` answers 9;
- the three `service_pruned::content_removed_` controls passed,
  `content_removed_before_landing_fails_plainly_beside_a_replace_ref`,
  `content_removed_before_landing_fails_plainly_without_reading_the_worktree_again` and
  `content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`,
  which `04231482c7` mended:
  the count over `service_pruned::` answers 6,
  which is every control of that module;
- `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`,
  which `d192e70b04` mended,
  passed:
  the count over `worktree_removal_held_commit::` answers 11.

So no red of those families met this run,
which is what this brief asks this page to state,
and a red of any of them on this tip would have been a finding.

### The six tests that were red in some whole runs of the day and passed alone

Each of them passed in the whole runs at `cfdb8d5eec`,
by name in the run's own log,
and this round mended none of them:

- `foundation::diagnostic_log::tests::git_words_in_a_verbose_debug_line_reach_standard_error_without_the_userinfo`,
  one PASS line in the library run;
- `push_queued_after_a_killed_wrapper`,
  whose control and whose sibling control passed:
  `grep --count 'PASS .*::native_binary push_queued_after_a_killed_wrapper::'` answers 6,
  which is every control of that module,
  so no member of it failed;
- `process_cpu_counters_guard::a_thread_that_ended_between_two_readings_leaves_the_second_reading_no_smaller`,
  one PASS line in the executable's run;
- `worktree::worktree_remove_hand_over::tests::a_record_named_by_another_computation_still_removes_its_worktree`,
  one PASS line in the library run;
- `worktree::worktree_removal_leavings_a_command_queues_again::tests::eight_commands_at_once_with_one_attempt_left_queue_the_delete_once`,
  one PASS line in the library run;
- `package_repair::the_add_writes_the_record_it_hands_over_before_it_returns`,
  one PASS line in the executable's run,
  and red in the run at `33954aa65e` that the merge of `644f3ac218` superseded.

## The two reds the superseded run met

The whole executable target ran three times before the tip:
at `b0f18a84f7` and `3134888f45`,
green at 1,567 of 1,567 each,
and at `33954aa65e`,
red by two tests.
Both are green at `cfdb8d5eec`,
and both are named here with their panics whole,
because a reader of the day's rounds will meet them again.

### `package_repair::the_add_writes_the_record_it_hands_over_before_it_returns`

This one is on the brief's list of tests that were red in some whole runs and passed alone.
It failed once at `33954aa65e` and passed in the whole runs before it and after it.
Its panic at that commit,
quoted whole:

```text
    thread 'package_repair::the_add_writes_the_record_it_hands_over_before_it_returns' (1853744) panicked at src/binary/binary_package_repair_tests.rs:549:5:
    assertion `left == right` failed: the add answered with no record of the relink it handed over for /home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/one in /home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/repo/.git/monochromatic-git-policy-cli/work: counted [("pending", "/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/repo/.git/monochromatic-git-policy-cli/work/pending/relink-5e1b040f5995ec980265f25257cfd32b511bed21", "{\"v\":1,\"tries\":0,\"repository\":\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/one\",\"repositoryHex\":\"2f686f6d652f7562756e74752f6769742d706f6c6963792d636c692d72656e7465642f62747266732d666978747572652f70726f636573732d313835333733332f6e61746976652d62696e6172792d313835333733332d302d7265706169722d7265636f72642d61742d72657475726e2f6f6e65\",\"gitDir\":\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/repo/.git\",\"gitDirHex\":\"2f686f6d652f7562756e74752f6769742d706f6c6963792d636c692d72656e7465642f62747266732d666978747572652f70726f636573732d313835333733332f6e61746976652d62696e6172792d313835333733332d302d7265706169722d7265636f72642d61742d72657475726e2f7265706f2f2e676974\",\"kind\":\"relink\",\"id\":\"relink-5e1b040f5995ec980265f25257cfd32b511bed21\",\"ref\":\"refs/monochromatic/relink\",\"oid\":\"5e1b040f5995ec980265f25257cfd32b511bed21\",\"parent\":\"{\\\"root\\\":\\\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/one\\\",\\\"searchPath\\\":\\\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/bin:/usr/bin:/bin\\\",\\\"tools\\\":[\\\"pnpm\\\"]}\",\"created\":\"2026-12-08T20:39:06.241Z\"}\n"), ("recovering", "/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/repo/.git/monochromatic-git-policy-cli/work/recovering/relink-5e1b040f5995ec980265f25257cfd32b511bed21~<masked id>~<masked id>~5805076~1796762346~<masked id>", "{\"v\":1,\"tries\":0,\"repository\":\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/one\",\"repositoryHex\":\"2f686f6d652f7562756e74752f6769742d706f6c6963792d636c692d72656e7465642f62747266732d666978747572652f70726f636573732d313835333733332f6e61746976652d62696e6172792d313835333733332d302d7265706169722d7265636f72642d61742d72657475726e2f6f6e65\",\"gitDir\":\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/repo/.git\",\"gitDirHex\":\"2f686f6d652f7562756e74752f6769742d706f6c6963792d636c692d72656e7465642f62747266732d666978747572652f70726f636573732d313835333733332f6e61746976652d62696e6172792d313835333733332d302d7265706169722d7265636f72642d61742d72657475726e2f7265706f2f2e676974\",\"kind\":\"relink\",\"id\":\"relink-5e1b040f5995ec980265f25257cfd32b511bed21\",\"ref\":\"refs/monochromatic/relink\",\"oid\":\"5e1b040f5995ec980265f25257cfd32b511bed21\",\"parent\":\"{\\\"root\\\":\\\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/one\\\",\\\"searchPath\\\":\\\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/bin:/usr/bin:/bin\\\",\\\"tools\\\":[\\\"pnpm\\\"]}\",\"created\":\"2026-12-08T20:39:06.241Z\"}\n"), ("claimed", "/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/repo/.git/monochromatic-git-policy-cli/work/claimed/relink-5e1b040f5995ec980265f25257cfd32b511bed21~<masked id>~<masked id>~5805076~1796762346~<masked id>", "{\"v\":1,\"tries\":0,\"repository\":\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/one\",\"repositoryHex\":\"2f686f6d652f7562756e74752f6769742d706f6c6963792d636c692d72656e7465642f62747266732d666978747572652f70726f636573732d313835333733332f6e61746976652d62696e6172792d313835333733332d302d7265706169722d7265636f72642d61742d72657475726e2f6f6e65\",\"gitDir\":\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/repo/.git\",\"gitDirHex\":\"2f686f6d652f7562756e74752f6769742d706f6c6963792d636c692d72656e7465642f62747266732d666978747572652f70726f636573732d313835333733332f6e61746976652d62696e6172792d313835333733332d302d7265706169722d7265636f72642d61742d72657475726e2f7265706f2f2e676974\",\"kind\":\"relink\",\"id\":\"relink-5e1b040f5995ec980265f25257cfd32b511bed21\",\"ref\":\"refs/monochromatic/relink\",\"oid\":\"5e1b040f5995ec980265f25257cfd32b511bed21\",\"parent\":\"{\\\"root\\\":\\\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/one\\\",\\\"searchPath\\\":\\\"/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-1853733/native-binary-1853733-0-repair-record-at-return/bin:/usr/bin:/bin\\\",\\\"tools\\\":[\\\"pnpm\\\"]}\",\"created\":\"2026-12-08T20:39:06.241Z\"}\n")] moved []
      left: 3
     right: 1
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
    monochromatic-git-policy-cli-service: exiting reason=signal-15 uptime_ms=69 at_ms=1796762346246
```

The quote is the log's own six lines,
with the three masked runs written `<masked id>`.
A script of this round read every quoted line of this page against the kept logs they came from,
the masked runs answered by the pieces around them:
26 quoted lines across the page's eleven `text` fences,
none missing.
The three thirty-two digit hexadecimal runs of the claim name are written `<masked id>` here,
because the branch scan reads that shape beside an identifier field name as a provider's identifier;
they stand in the kept log as printed.
Its three entries are the same record in the three states a claim passes through.
Run alone once on the same tree,
it passed:
`one-test-alone-package-repair-add-record-at-33954aa65e.log` holds

```text
     Summary [   0.692s] 1 test run: 1 passed, 1570 skipped
```

What the two logs say together:
the control asks one `add` to hand a relink record over
and counts the records under `work/` at the moment the command returns,
expecting the one `pending` record it handed over.
Under a whole suite the commit service of the same fixture claims that record before the control's count runs,
so the count sees `pending`,
`recovering` and `claimed`.
No merge of 2026-12-08 is on its path:
`git log --merges --first-parent origin/main -- package/git-policy/cli/src/binary/binary_package_repair_tests.rs`
named no merge of that day,
and `grep --count 'PASS .*::native_binary package_repair::'` answers 21 at `b0f18a84f7`,
21 at `3134888f45`,
20 at `33954aa65e` and 21 at `cfdb8d5eec`,
the one missing PASS line at the red commit being this test's,
so its red there was the whole suite's and not the tree's.

### `service_program_link_of_a_leftover_unit::a_commit_lands_when_the_unit_an_earlier_release_left_names_a_program_link_that_leads_nowhere`

This one is not on the brief's list,
and it is an `ANY OTHER FAIL` of item 4.
It failed once,
in the same run at `33954aa65e`,
and passed in every other whole run.
Its panic,
quoted whole:

```text
    thread 'service_program_link_of_a_leftover_unit::a_commit_lands_when_the_unit_an_earlier_release_left_names_a_program_link_that_leads_nowhere' (1912617) panicked at src/binary/binary_service_program_link_of_a_leftover_unit_tests.rs:461:5:
    assertion `left == right` failed: a commit lands on its first attempt, and this one came to Some(1): monochromatic-git-policy-cli: Waiting for the commit service of this worktree... nothing has answered at /home/ubuntu/temp/agent/rn-1912612-0/monochromatic-git-policy-cli/11776789d8e04da082b5045e55465f77.sock yet (and no service manager can be asked to start it); this wait ends as soon as it answers.
    Nothing has answered at the commit service's address for this worktree (/home/ubuntu/temp/agent/rn-1912612-0/monochromatic-git-policy-cli/11776789d8e04da082b5045e55465f77.sock) for 10 seconds, so this commit was not made: the request was never sent, and nothing of it can land later by itself. Your staged changes and your working files are as they were. Nothing in the repository changed.
    What to do: the commit service is the background program that lands the commits of this worktree. 1. `git monochromatic-git-policy-cli service status` says whether that service answers, and names the address it answers at. 2. A service that is running and answers nothing has stopped inside itself: it was frozen, a debugger holds it, or it waits for a disk that never answers. This command ends such a service once and starts a fresh one of its own release, and this failure is what a fresh one that answers nothing gives too. A service on an address that is a name writes no record of its process, so neither this command nor `git monochromatic-git-policy-cli service stop` can name that one to end it: find its process with `ps` and end it, and the next command starts a fresh one. What it was doing is in its log: the file beside the address the status printed, whose name ends `.log` where that address ends `.sock`. 3. Run the same commit again, which is safe: this command's request never reached the service as one whole line, because a service reads a request only when its framing newline arrived, so the commit is made once and never twice.

    the stand-in manager recorded:
    started the program the unit's ExecStart= names

      left: Some(1)
     right: Some(0)
```

Run alone once on the same tree,
it passed:
`one-test-alone-leftover-unit-at-33954aa65e.log` holds

```text
     Summary [   0.770s] 1 test run: 1 passed, 1570 skipped
```

What the two logs say together:
the control's stand-in manager started the service from the unit the earlier release left,
the service printed `started` and `ready` one millisecond apart,
and the wrapper's wait for that service's address then ran its whole `REQUEST_WRITE_CEILING` of 10 seconds
and saw nothing answer.
The control races the service's own start against that ceiling.
The coordinating session's count of the day's whole runs of this target
reads this name as 3 whole runs red and 216 green,
over 3 rounds,
by its row `3 | 216 | 3 | executable |`,
whose test name is this test's.
No merge of 2026-12-08 changed a line of it or of the code it measures:
`git log --merges --first-parent origin/main --`
with `package/git-policy/cli/src/binary/binary_service_program_link_of_a_leftover_unit_tests.rs`
named only `c1d16c93bf` and `9741d0e94d`,
which moved it and rewrote its paths,
and the one afternoon merge on `src/service/wait_ceilings.rs`,
`51e8729a5b` (2026-12-08T14:57:27-05:00),
moved the constant `PHASE_PATIENCE` out of that file into `src/transaction/transaction_phase.rs`
and changed no wait the control uses.
It is green at `cfdb8d5eec`
(`grep --count 'PASS .*::native_binary service_program_link_of_a_leftover_unit::'` answers 1),
and it is named here for the coordinating session to size.

## The red this round mended, and how

Before `main` moved,
the round ran `cargo check`,
clippy and the whole library target once at `15ed7db42f`:

- `check-every-target-at-15ed7db42f.log`,
  exit 0,
  whose call says `every file, because this machine holds no tree from an earlier call`,
  so its build was cold;
- `clippy-every-target-warnings-denied-at-15ed7db42f.log`,
  exit 0,
  whose crate line ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 35s``;
- `whole-library-target-at-15ed7db42f.log`,
  exit 100,
  whose Summary line is

```text
     Summary [ 286.433s] 12651 tests run: 12650 passed (1 slow), 1 failed, 61 skipped
```

That one failure was `push::push_progress::tests::a_write_of_the_root_is_progress_and_an_idle_tree_is_not`,
and its panic is quoted whole here:

```text
    thread 'push::push_progress::tests::a_write_of_the_root_is_progress_and_an_idle_tree_is_not' (171209) panicked at src/push/push_progress_tests.rs:184:5:
    assertion failed: meter.moved() > idle
```

Run once more alone on the same tree,
it passed:
`one-test-alone-push-progress-root-write-at-15ed7db42f.log` holds

```text
     Summary [   0.682s] 1 test run: 1 passed, 12711 skipped
```

### What made it red, and the merge whose change is on its path

The control's expectation is stale,
and no merge of 2026-12-08 made it so.
Read off the tree:

- `Meter::sample` answers true for a look that found bytes moved or the processor time a process used
  (`Signs::busy`,
  `src/push/push_progress_meter.rs`),
  while `Meter::moved` counts bytes alone,
  and nothing in this control's tree holds a socket,
  so no byte can come from a connection.
- The sign that counts alone arrived with `5744fe0828`
  (2026-11-11T09:47:49-05:00),
  which reached `main` at `4f06a74d0a`
  (2026-11-11T18:17:43-05:00),
  and the byte count is what `e5fe61ae4a` (2026-11-03T04:03:29-05:00) wrote the assertion against.
- So a look that names the shell's wake-up before its `echo a >> log` reports work with no byte,
  and the control's loop stopped at that look and then asked for a byte count it had not reached.
  The whole-suite load of the machine widens that window,
  which is why the control passed alone.
- `git log --merges --first-parent origin/main -- package/git-policy/cli/src/push/push_progress_meter.rs`
  names one merge,
  `9741d0e94d` (2026-12-08T06:06:18-05:00),
  and that merge moved the folder and the file and changed no line of the meter:
  no merge of 2026-12-08 is on the red's path,
  and the change that is on it is `5744fe0828`'s.

### The mend, and what its control still catches

The mend is `e4e267e44b`
(2026-12-08T14:28:39-05:00),
one commit of its own:
a look that reports work and no byte above the idle reading asks for another look,
under the same `PATIENCE` bound,
and the doc line of the test says the same.

The control still catches:
a meter that never names the write,
a meter that names the write without counting its byte,
an idle tree that reports work,
a byte count that moves while the tree is idle,
and a child whose start file never appears.
No release line changed,
and the count this brief asks for is 0 lines added and 0 removed outside test files.

The red it answered is in `whole-library-target-at-15ed7db42f.log`;
after the mend,
`whole-library-target-at-b0f18a84f7.log` holds

```text
     Summary [ 286.686s] 12651 tests run: 12651 passed (1 slow), 61 skipped
```

and no FAIL line,
and the same control is a PASS line in `whole-library-target-at-cfdb8d5eec.log` at the tip.

The sibling control `a_write_of_a_process_the_root_started_is_progress`
carries the same loop and the same `meter.moved() > idle` assertion,
and this round did not touch it:
it passed in the whole run at `cfdb8d5eec`,
and the session's count of the day's whole runs holds it red once,
by the row `1 | 210 | 1 | library | push::push_progress::tests::a_write_of_a_process_the_root_started_is_progress`
of that count.
It is named here for the coordinating session to size,
with the same reading and the same remedy if it is sized as this one was.

## The runs `main`'s movement made me make again

`main` moved five times while the round ran,
so the round has one set of runs per tip,
each kept under its own name:

- at `15ed7db42f`:
  check,
  clippy and the whole library target,
  which hold the red the mend answers;
- at `b0f18a84f7`,
  the tip after the mend and the merge of `d66308219b`:
  check exit 0,
  clippy exit 0,
  the whole library target `12651 tests run: 12651 passed (1 slow), 61 skipped`,
  the whole `source_guard` module `312 tests run: 312 passed, 12400 skipped`,
  and the executable's target `1567 tests run: 1567 passed (4 slow), 4 skipped`,
  with no FAIL and no panic;
- at `3134888f45`,
  the tip after the merge of `44c763b158`:
  check exit 0,
  clippy exit 0,
  the whole library target `12653 tests run: 12653 passed (1 slow), 61 skipped`,
  the whole `source_guard` module `312 tests run: 312 passed, 12402 skipped`,
  and the executable's target `1567 tests run: 1567 passed (5 slow), 4 skipped`,
  with no FAIL and no panic;
- at `33954aa65e`,
  the tip after the lift:
  check exit 0,
  clippy exit 0,
  the whole library target `12559 tests run: 12559 passed (1 slow), 61 skipped`,
  the whole `source_guard` module `312 tests run: 312 passed, 12308 skipped`,
  and the executable's target `1567 tests run: 1565 passed (4 slow), 2 failed, 4 skipped`,
  whose two failures are the two the heading before this one quotes;
- at `cfdb8d5eec`,
  the tip this page's six runs are made at,
  which is the set a reader takes:
  check exit 0,
  clippy exit 0,
  the format check exit 0,
  the whole library target `12563 tests run: 12563 passed (1 slow), 61 skipped`,
  the whole `source_guard` module `312 tests run: 312 passed, 12312 skipped`,
  and the executable's target `1567 tests run: 1567 passed (5 slow), 4 skipped`.

The executable's target was not run at `15ed7db42f`:
the round mended first and ran that target at the tips after the mend.

## Files this round writes

Two files:

- `package/git-policy/cli/src/push/push_progress_tests.rs`,
  the mend above,
  which changes no release line;
- this page,
  `package/git-policy/cli/doc/what-mains-tip-built-and-ran-after-the-merges-of-the-early-afternoon-of-2026-12-08.md`.

The lift `50f3eba596` and the move of `644f3ac218` changed no file this round wrote,
and the round's own change stands at `package/git-policy/cli/src/push/push_progress_tests.rs` where it was.

## What this round chose that its brief did not decide

- The mend was made and committed before the whole library target ran again,
  rather than reported red and left.
  The way not taken is a page that names the red and mends nothing,
  which costs the next whole run of the library target the same failure;
  the way taken costs one commit and one whole library run.
- The six runs were made again at each tip `main` moved the round to,
  rather than once.
  The way not taken is one set at the first tip,
  which would state nothing about the tip this round ends at,
  because the lift changes the crate's dependency list and 28 of its files,
  and the move of `644f3ac218` changes 42 release files of it.
- The two reds of the run at `33954aa65e` were run once more alone each,
  as item 4 asks,
  and their mends were not attempted:
  each is a race of its own fixture,
  and both are green in the whole run at `cfdb8d5eec`.

## What was not run, and why

- Nothing of the crate was compiled on this workstation.
  The project's decision is that this crate's check,
  its clippy and its tests run on a rented machine
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Demanding work goes to rented machines,
  the firewall is opened beforehand,
  and paused rounds resume by search").
  The format check is the one exception,
  and it compiles nothing.
- The ZFS control this page's run of the library target meets,
  `subvolume::fs_kind::tests::zfs_a_real_mount_answers_with_its_kind`,
  passed there,
  and its `ZFS CONTROL NOT RUN` line is not in the log because nextest prints no passing test's output
  (`doc/troubleshooting/nextest-hides-a-passing-tests-output.md`).
- The eight ZFS controls of the executable's target ran in that target's whole run and passed there:
  `grep --count 'PASS .*::native_binary worktree_clone_zfs::'` answers 7 and
  `grep --count 'PASS .*::native_binary worktree_clone_zfs_measurement::'` answers 1.
  Each states the absence of a pool in its own `ZFS CONTROL NOT RUN` line,
  which nextest does not print for a passing test,
  and no dataset of this round's machine was changed by them.
  The four `ssh_terminal::` controls of the same target ran and passed there too.
- Windows-only code was not compiled:
  this crate does not build for Windows,
  which its `README.md` states under the heading `Requirements`.

## What this page does not state

- It states nothing about a tip of `main` newer than `cfdb8d5eec`.
- It does not declare the work complete or approved.
