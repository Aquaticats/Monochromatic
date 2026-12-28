# Eight issues waiting for the owner's sign-off checked against `origin/main`, 2026-12-15

This file is a read-only check of eight GitHub issues whose records say their work is merged and only the owner's sign-off is missing.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
Every reading below is against the tree at `origin/main` on 2026-12-15.
No build,
test suite or mutating Git command was run.

## Counts

- `everything asked stands`:
  4 (issues 6326,
  6439,
  6474,
  6650).
- `part stands`:
  4 (issues 6376,
  6380,
  6420,
  6435).
- `could not check`: 0.

## Issue 6326

The answer is `everything asked stands`.

### What the issue asked

The issue reported that mise's bypass of its usage parser pastes forwarded `-h` or `--help` words into the inline TypeScript of root `mise.toml` tasks,
so they fail in node.
Its correction named 22 root tasks and 16 package `mise.toml` files with the same pattern,
plus the root `try` task,
and said package files followed before merge.

### What I read on origin/main

- Commits `f512a9b278` and `991faf497f` are ancestors of `origin/main`.
  `git show --stat f512a9b278` shows the root `mise.toml`,
  16 package `mise.toml` files and the shared-shape tests changed by the merge.
- The marker and recovery stand in `mise.toml`.
  The marker is at line 224,
  and `forwardedArgumentWords` and `usageArgWords` are at lines 260 to 287.
  They return the pasted words unchanged,
  refuse a body that continues past the marker,
  and refuse a word holding U+000A,
  U+000D,
  U+2028 or U+2029.
- All 25 root parser bodies end with `{{vars.forwarded_arguments_marker}}`.
  The root `try` task at `mise.toml:653` has the marker at line 664 and reads `usageArgWords()`.
- All 17 package `mise.toml` files that interpolate `vars.parse_usage_args` end their parser bodies with the marker and read either `usageArgWords()` or `forwardedArgumentWords()`.
- The fuzz `run` tasks print help instead of making a corpus or seed target for a forwarded `--help`.
  The checks are at `package/forbidden-strings/core.fuzz/mise.toml:80` to 90 and `package/forbidden-strings/cli.fuzz/mise.toml:111` to 121.
- The controls are in `package/monorepo-task/core-exec/src/root-task-shared-shapes.unit.test.ts`.
  Lines 846 to 956 assert that every root and package parser body ends with the marker,
  that the marker is declared only in the root file,
  that every parser call recovers its words,
  that text past the marker is refused,
  and that line terminators are refused through real mise.
  The arrays at lines 499,
  541 and 566 hold 33 exact,
  16 refused and 3 unparsable real-mise cases.
- The two wording lows the comment names are still in the tree.
  The test header at lines 17 and 18 names trailing space and tab cases that the arrays do not hold.
  `doc/troubleshooting/mise-usage-args-inline-node.md:164` says a word holding a line terminator is "refused and named" where some unparsable pastes die in node's parser unnamed.

### Counts and records

The merge message of `f512a9b278` records "57 real-mise cases,
none with missing or altered words" and says putting the trim back turns 13 wrong.
I found no kept run log in the repository for those counts;
they stand in that commit message.
The current real-mise arrays hold 52 cases,
as counted above.

### In plain words

The issue was about mise pasting `--help` or other forwarded words onto the end of a task's inline TypeScript so the task crashed before running.
Now the root and package task scripts end at a marker,
read those words as arguments,
and refuse line breaks or text past the marker.
The owner would be signing off that fix,
with issue 6328 holding remaining tasks and the two wording lows still named in the issue record.

## Issue 6376

The answer is `part stands`.

### What the issue asked

Its "What would count as done" says the branch is reviewed and merged,
`cargo-shadow` is released,
and a lean pass on the installed release ends at its deadline with the bound measured.
Its comment adds that the remaining base-listing,
profile-directory and process-scan deadlines and the age-first idle-tree ordering have to land too.

### What I read on origin/main

- Merges `46f7bb661c` and `38f724c8ee` are ancestors of `origin/main`.
  The older branch tips `743059e153`,
  `335462b6fd`,
  `13d65214f5` and `02ea358690` are not ancestors;
  the handover says their work was ported.
- The deadline reaches the named reads on `origin/main`.
  `package/cargo-shadow/cli/src/lean_build_trees/list_trees.rs:171` takes a deadline and answers `Option`.
  `package/cargo-shadow/cli/src/lean_build_trees/profile_directories.rs:153` answers `Err(WalkUnknown::DeadlinePassed)` at lines 171 and 207.
  `package/cargo-shadow/cli/src/lean_proc_scan.rs:469` takes a deadline and returns `None` at lines 496 and 511.
- Age-first ordering and the fast-keep hint stand at `package/cargo-shadow/cli/src/lean_idle_trees/survey_and_order.rs:117` and `package/cargo-shadow/cli/src/lean_build_trees/recent_write.rs:77`.
- The named FIFO,
  trash and deadline controls exist at:
  - `lean_build_trees_tests.rs:2495` and `:2541`;
  - `lean_proc_scan_tests.rs:763`;
  - `lean_guard_tests.rs:63`;
  - `lean_run_records_tests.rs:650`;
  - `lean_idle_trees_tests.rs:2213`,
    `:2271` and `:2349`.
- A release does carry the merge.
  Tags `monochromatic-cargo-shadow-v0.1.5-alpha.43` through `alpha.54` contain `38f724c8ee`,
  and `chromapm.lock.json:614` to 650 locks `0.1.5-alpha.54`.
- The installed-release live pass and its measured bound are not recorded.
  `doc/handover/cargo-shadow-lean-build-folders.md:642` to 643 says what the age survey costs on the real base and what a bounded pass frees are "Not measured on `main`".
  (That handover page was deleted on 2026-12-28 in `ed41e585713`;
  the lean behavior and its current limits stand in `package/cargo-shadow/cli/README.md`.)
  I found no later record of a lean pass on an installed release ending at its deadline with a measured bound.

### Counts and records

The comment's counts of `1,520/1,520` and `1,528/1,528` tests (30 skipped) have no run log I found in the repository.
The handover says the red-control reports stood in scratch folders that expire.
The merges record the branch names and subjects only.

### In plain words

The issue was about a lean pass of `cargo-shadow` not stopping at its deadline and spending its time in an order that freed little space.
The deadline now reaches the base listing,
profile walk,
process scan,
Podman cleanup,
unit reading and trash sweep,
and idle trees are judged oldest first,
in a release carried by the lock.
The owner would be signing off only after a lean pass on the installed release is measured to end at its deadline;
that measurement is missing,
so the release and code stand and the measured live pass does not.

## Issue 6380

The answer is `part stands`.

### What the issue asked

Its "What would count as done" asks for a control that commits in the default route in a state where the tree would be empty and fails if the commit lands,
with the route refusing or landing what real Git would.
A comment added a control that does not force the Git route and removes the scratch folder at each step,
then a rerun of the 1,170-cell matrix on `main` and on the fix.

### What I read on origin/main

- Commits `6c89154697`,
  `73dacede9a`,
  `919530577a` and `0d990ac8b5` are ancestors of `origin/main`.
  The unmerged branch `3822c44c2f` is not an ancestor.
- The controls are in `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_private_index_lost_tests.rs`,
  moved there from the older `src/native/binary/` path.
  The names the comments cite exist at lines 448,
  471,
  485,
  499,
  532,
  574,
  623,
  659,
  678 and 697.
  They assert exit 2,
  `transaction-failed`,
  the private index path,
  the "commit was not made" sentence,
  the unchanged branch tip and the edit still in the worktree.
- The matrix harness is `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_empty_tree_commit_matrix_tests.rs`.
  Its six measurement tests are `#[ignore]`d at lines 1015 to 1072.
- The record page `package/git-policy/cli/doc/empty-tree-commit-matrix-of-issue-6380-2026-12-11.md` says the round ran 288 cells on a rented machine,
  not 1,170.
  The page says the review's 1,170-cell harness ran only the Git-built road and never reached the default road,
  while this 288-cell matrix covers both roads.
- The same page records 67 landed cells matching real Git,
  201 refused cells with exit 2 and `transaction-failed`,
  20 cells whose phase was never reached,
  0 empty trees and 0 discrepancies,
  and a 12-test file summary.
  The raw JSONL logs stood in the round's scratch folder,
  not in the repository.
- The page also says the audit comment's other findings are outside it:
  pathless `-o`,
  the named-pipe wait held by issue 6415,
  the second named-path commit during a stopped revert,
  revert state files left after a loss,
  and the five findings of the branch review.

### Counts and records

The 288-cell and 12-test counts are recorded in the page named above,
which is on `origin/main`.
No 1,170-cell rerun record exists on `main`;
the page says that harness was not the one rerun.

### In plain words

The issue was about a commit landing an empty tree when its private index or scratch tree was lost,
which could delete the checkout while reporting success.
The default route and the Git-built route now refuse with exit 2 and land nothing,
with controls and a two-route matrix showing no empty tree.
The owner would be signing off that fix and the 288-cell two-route matrix in place of the 1,170-cell Git-built matrix the earlier comment asked to rerun;
the other findings named on the page remain outside it.

## Issue 6420

The answer is `part stands`.

### What the issue asked

Its "What would settle it" asks to put the nine rollback findings of the held branch `b785062e78` and the real-subvolume tests into one more author round,
review the delta and merge,
and meanwhile note on the package page that a checkout migrated by the released wrapper while tools wrote into it should be compared against a backup.

### What I read on origin/main

- Commits `191242ba0e`,
  `e0d785ff07`,
  `13b2770309`,
  `bdb406695c`,
  `5056818af8` and `ce58775a3e` are ancestors of `origin/main`.
  The held branch tip `b785062e78` is not an ancestor.
- The backup sentence is in `package/git-policy/cli/README.md:4417` to 4420.
  The byte proof,
  the `<root>.kept-from-the-deletion` folder,
  the named-pipe open and the pack-refs rollback text are at lines 4400 to 4414 and 4355 to 4395.
- The controls are in `package/git-policy/cli/src/converting_the_main_checkout/subvolume_no_data_is_lost_tests.rs`.
  The named source controls are at lines 880 to 961,
  the real-Btrfs arm starts at line 1133,
  and the positive control is `btrfs_the_real_root_is_btrfs_and_exchanges_real_subvolumes`.
- The `EXDEV` fallback stands in `package/git-policy/cli/src/converting_the_main_checkout/subvolume_what_a_deletion_keeps.rs:190` to 255.
  The record page `package/git-policy/cli/doc/real-btrfs-subvolume-run-of-issue-6420-2026-12-10.md:1` to 40 and 205 to 230 records a real-Btrfs run on a rented machine with 21 tests,
  and the same run without `CLI_GIT_REAL_BTRFS_ROOT` naming the real controls not run.
- The two write windows remain open and stated:
  a write into the deleted tree after the proof read its entry,
  and a write into the checkout between the rollback proof and the exchange.
  They are recorded at `package/git-policy/cli/doc/git-policy-cli-the-checkout-migration-and-the-bytes-a-deletion-proves.md:148` to 170.
- The nine rollback findings of `b785062e78` were read and left,
  not merged,
  per the merge message of `191242ba0e` and the 2026-12-04 comment.
  I found no later commit or comment showing them addressed.
  The real-Btrfs page also says a directory a cross-subvolume rename cannot carry is still refused,
  no scenario met that state,
  and no task wires the real-Btrfs variable into the gate.

### Counts and records

The real-Btrfs page records 21 of 21 tests with the variable set and 21 of 21 with it unset,
with eleven `REAL BTRFS CONTROL NOT RUN` lines.
`doc/git-policy-cli-the-checkout-migration-and-the-bytes-a-deletion-proves.md` records 383 of 384 subvolume controls passing on a rented machine,
the one failure being the ZFS control the guide says a rented machine cannot run.

### In plain words

The issue was about the released checkout migration losing files in four ways and about a held branch whose remaining rollback review had not been dealt with.
The four data losses and three further defects now have named controls,
the rollback proves bytes and fixes `EXDEV` on a real Btrfs subvolume,
and the README warns about older releases.
The owner would be signing off those remedies and the real-Btrfs run while accepting that the nine held-branch rollback findings were left unmerged and two write windows remain open;
because that part was not done,
the answer is `part stands`.

## Issue 6435

The answer is `part stands`.

### What the issue asked

Its "What would count as done" asks for a cross-vendor review and merge of the branch,
one whole gate passing or matching `main`'s known baseline,
issue 1829 closed against its workflow change,
and `doc/planning/rust-nightly-always-latest.md` no longer saying the gates do not use the lock's nightly.

### What I read on origin/main

- Commit `70cfb45dd6` is an ancestor of `origin/main`,
  as are the later gate records `f5340fb4e4`,
  `ced9ff389e` and `86b16aeb2d`.
  The original branch tip `0cc8c3ea99` is not an ancestor;
  the work landed through `70cfb45dd6`.
- `.github/actions/rust-toolchain-setup/action.yml` calls `package/monorepo-task/core-exec/src/rust-toolchain-setup.ts`,
  which reads `.tools.rust.version` from `chromapm.lock.json`,
  installs it with rustup and appends `RUSTUP_TOOLCHAIN` to `GITHUB_ENV`.
- `.github/workflows/cargo-publish.yml` uses the action in 18 jobs,
  first at line 206.
  `.github/workflows/crate-release.yml:111` and `.github/workflows/npm-release.yml:81` also use it,
  and no workflow still runs `rustup toolchain install nightly` or `rustup default nightly`.
- `package/git-policy/cli/native-test-base.Containerfile:60` to 76 installs pacman's `rustup`,
  requires `RUST_TOOLCHAIN`,
  and installs that toolchain;
  `package/git-policy/cli/bin/native-test-base.ts:501` and `:568` read the lock and pass it as `RUST_TOOLCHAIN`.
- The planning note is corrected at `doc/planning/rust-nightly-always-latest.md:116` to 124,
  saying the old finding is no longer true of the git-policy gate since 2026-12-02 and that every release workflow installs the same name.
- The named tests exist and assert the behaviour:
  `rust-toolchain-setup.unit.test.ts:180` to 343,
  `toolchain-lock-workflow-toolchains.unit.test.ts:225` to 333 and `package/git-policy/cli/bin/native-test-base.unit.test.ts:495` to 560.
- The whole-gate records on `origin/main` report `GATE-END=0`,
  13,670 tests in `the-gate-after-the-split-2026-12-10.md:149`,
  13,695 in `the-post-split-whole-rented-gate-passes-2026-12-10.md:232`,
  and 13,704 in `the-post-split-whole-rented-gate-after-all-merges-2026-12-11.md:215` to 216.
- Issue 1829 is still `OPEN` in GitHub on 2026-12-15.
  Its last comment says the workflow change is merged and it is left open for owner closure.
- I found no repository record of the cross-vendor review;
  it stands in the issue comment.

### Counts and records

The three gate pages record their counts and `GATE-END=0`;
the cross-vendor review's passing unit tests and zero defects stand only in the issue comment.
The 13,704-test record is the post-all-merges page at the path above.

### In plain words

The issue was about the git wrapper's gate image and release workflows compiling with a floating nightly instead of the dated nightly the lock records.
The gate image,
the release workflows and the planning note now use the lock's toolchain,
a cross-vendor review is recorded in the issue,
and whole rented-machine gates pass.
The owner would be signing off that work and closing issue 1829,
which is still open;
because the issue's own done names that closure and it has not happened,
the answer is `part stands`.

## Issue 6439

The answer is `everything asked stands`.

### What the issue asked

Its "What would count as done" asks that the branch be reviewed by a reviewer from another model vendor than its author,
merged,
and that a degraded test run end with status 69,
which the README explains.

### What I read on origin/main

- Merge `0c133a35f1` and later fix `d21afdd61e` are ancestors of `origin/main`.
  Tag `monochromatic-cargo-shadow-v0.1.5-alpha.34` contains the merge,
  and tag `alpha.43` contains the later fix.
- `package/cargo-shadow/cli/mise.toml:51` defines `TESTS_LEFT_OUT_STATUS = 69`.
  The task description at line 26 and the endings at lines 125 to 245 print the reason,
  keep logs with distinct role suffixes,
  and return 69 for a degraded run whose tests passed while keeping nextest's 100 for a failed test.
- `package/cargo-shadow/cli/README.md:4937` to 5088 explains the statuses and lists every ending,
  with a caller that accepts 69 shown at line 5088.
- `package/cargo-shadow/cli/src/test_task_endings_tests.rs` holds four tests:
  `a_whole_run_that_passed_ends_with_zero` at line 815,
  `a_degraded_run_whose_tests_passed_ends_with_the_status_of_its_own` at line 848,
  `a_run_that_failed_keeps_the_failure_status` at line 902 and `a_degraded_run_that_failed_keeps_both_logs_at_distinct_paths` at line 966.
- The README at lines 5130 to 5152 records a real degraded run that ended 69 with 1,288 tests run,
  1,288 passed and 200 skipped.
- The cross-vendor review's exact count of 1,324 run,
  1,324 passed and 202 skipped with 172 left out appears only in the issue comment;
  I found no repository record of that run.
- The cross-vendor review itself stands in the issue comment and names the files it inspected and the defect `d21afdd61e` fixed.

### Counts and records

The four test controls stand in the source file and the real run count stands in the README.
The review's 1,324-test count was not found in the repository,
and the review record is the issue comment.

### In plain words

The issue was that `cargo-shadow`'s test task ended a degraded run,
one where some tests could not run,
with status 0,
so scripts saw green.
Now a degraded run whose tests passed ends 69,
a failed test still ends 100,
every ending prints its status and meaning,
and the README explains them.
The owner would be signing off the merged status-69 behaviour,
the README and the cross-vendor review that also fixed the log-name collision.

## Issue 6474

The answer is `everything asked stands`.

### What the issue asked

The issue tracks the unowned test child starts left after an earlier round and says it closes when the ledger is empty and the question of why `/bin/sleep` outlives `PR_SET_PDEATHSIG` is answered.
The issue also says one site must stay,
`transaction/transaction_git_tests.rs`,
because its control needs its child to outlive the test thread.

### What I read on origin/main

- All commits named in the comments are ancestors of `origin/main`:
  `664aebd8f1`,
  `c3292df0bd`,
  `29587836e6`,
  `394ddcdff2`,
  `5eacba7013`,
  `7714803db5`,
  `26864fbc6e`,
  `79f1e6a3cc`,
  `bad2baff2c`,
  `28be88c322`,
  `b844617e1b` and `958a0cace1`.
- The ledger is `package/git-policy/cli/src/source_guard/test_children_not_yet_owned.txt`.
  Its only site line is `running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git_tests.rs`,
  the permanent exception the issue itself requires.
- The guard is `package/git-policy/cli/src/checking_the_source_tree_against_the_rules/test_children_owned_tests.rs`.
  `no_test_file_starts_a_child_it_does_not_own` at line 208 and `no_test_file_signals_the_process_the_run_shares` at line 216 assert that the ledger and the tree agree and that no test signals its own process or group;
  the planted-start and stale-ledger controls are at lines 246 and 276.
  `test_children_owned_ledger_tests.rs` adds three ledger parsing and reporting controls.
  `spawn_owned` at `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/test_process_owner.rs:422` sets `process_group(0)` and `PR_SET_PDEATHSIG`.
- The `/bin/sleep` answer is in `doc/troubleshooting/git-policy-cli-unit-test-watchdog-judges-progress.md:1875`,
  with the AppArmor rule and the measurement.
  `doc/troubleshooting/pdeathsig-is-cleared-by-a-confined-exec.md:1` to 45 carries the correction that AppArmor's `apparmor_bprm_committing_creds()` zeroes the signal on a profile transition,
  not `begin_new_exec()` under secure exec.
  The 2026-12-10 comment records the source read and the measured arms,
  and the comments say the rented-machine run and guard counts stand in the round pages under `package/git-policy/cli/doc/`.

### Counts and records

The ledger has one site line where the issue counted 181.
The guard's tests are seven in the named modules,
four in `test_children_owned_tests.rs` and three in `test_children_owned_ledger_tests.rs`;
I found no kept log for the per-round rented-machine counts outside the issue comments and the round pages named there.

### In plain words

The issue was about test fixtures that started child processes without an owner or signalled the test process itself,
and about why `/bin/sleep` survived the parent-death signal.
Now every temporary unowned start is moved to the owned helper and guard,
only the one permanently required `transaction_git_tests.rs` site remains in the ledger,
and the AppArmor cause of the `/bin/sleep` survival is documented.
The owner would be signing off that the ledger holds only that intentional exception and that the `/bin/sleep` question is answered.

## Issue 6650

The answer is `everything asked stands`.

### What the issue asked

The issue asked for the measurement of what the failing control was waiting on,
and then either a wait on the event it needs instead of the 20-second bound or a bound that cites the measurement beside its value.

### What I read on origin/main

- Commits `15e117cae0`,
  `5afdb5ebe7` and `9510d34b18` are ancestors of `origin/main`.
- `package/cargo-shadow/cli/doc/what-a-nested-scopes-clean-up-waits-on-measured-2026-12-10.md` records eight as-found runs and ten post-change runs,
  step by step,
  and the two `poll(POLLPRI)` probes on `cgroup.events`.
  The TSV beside it holds the raw rows.
  The probes record that an emptied nested group wakes a poll,
  but a group the kernel removes wakes nothing and the read answers `ENODEV` only at timeout.
- `package/cargo-shadow/cli/src/control_group_stop_report_tests.rs:739` to 769 declares `CLEAN_UP_STEP` with the measurement and probe cited directly above it,
  and states that its value is the shared `STATE_WAIT`.
  `STATE_WAIT` is `Duration::from_secs(20)` at `package/cargo-shadow/cli/src/cgroup_test_support.rs:72`.
- `clean_up_a_nested_scope` at lines 1042 to 1053 uses `CLEAN_UP_STEP` for the nested-group wait,
  removal retry and scope-gone wait.
  The failure diagnostics name `cgroup.kill`,
  `/proc`,
  `cgroup.events`,
  `cgroup.procs` and the manager's stop answer.
- The new control `a_group_the_kernel_took_away_reads_as_emptied` is at line 1951.
  It proves the `ENOENT` answer to the read returns at once instead of spending the bound.
  The `ENODEV` answer needs a real removed group and is recorded as probed in the measurement page,
  not as a control;
  the commit message of `5afdb5ebe7` says so.

### Counts and records

The merge message of `9510d34b18` records the passed test count `1495 passed, 30 skipped` and says the kept logs stood in a scratch folder that expires.
I found no repository run log for that count beyond the merge message.
The timing ranges and raw rows stand in the measurement page and TSV on `origin/main`.

### In plain words

The issue was that a nested-scope clean-up control failed at its 20-second bound on a busy host and passed on the next run.
The steps are now measured,
the kernel-event alternative is shown not to work for a removed group,
and the wait bound cites that measurement and probe with step-by-step diagnostics when it fails.
The owner would be signing off the measurement,
the cited bounded wait and diagnostics,
noting that the new control holds the `ENOENT` answer while `ENODEV` is proven by the recorded probe.
