# Which Rust tests of the git program write into the home of their runner, 2026-12-30

**Written by Claude**.
Unapproved and non-final.
No owner acceptance,
edit or rejection yet.

## What the measurement found

The crate's whole run measured 16,459 tests.
2,282 tests left at least one entry in their fresh home:
429 left a file or symlink and 1,853 left only an empty folder.
8 tests left entries in their fresh runtime folder,
and 14,169 tests left nothing in either fresh folder.

Of the 44 tests that failed with the empty home in the whole run,
39 passed with the empty home again after the two setup faults were mended,
and only one needs something of the home:

- `monochromatic-git-policy-cli::native_binary`
  `service::a_service_a_control_starts_is_never_handed_the_manager_of_its_parent`
  needs the directory `HOME/temp/agent` to exist.
  The test builds `HOME/temp/agent/no-manager-bus-<pid>` from the home at
  `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_service_tests.rs:920`
  (the join is at lines 921 to 923),
  and its child binds that path as a Unix socket at
  `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_service_tests.rs:951`.
  With the empty home the bind failed with `No such file or directory`;
  with the ordinary home the test passed.

The other four of the 44 failed with both the empty home and the ordinary home,
so they say nothing about homes:

- `the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::probe_child_prelude::tests::the_prelude_calls_answer`
  lacks a process that is not already a session leader;
  the measurement runner starts each test detached,
  so `setpgid` returns `EPERM`
  (`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_start_probe/probe_child_prelude_tests.rs:26`).
- `waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::tests::every_documented_hook_event_is_listed`
  lacks installed Git githooks documentation
  (`githooks.adoc` under `/usr/share/doc/git` or `man githooks`)
  (`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/hooks_off_tests.rs:662`).
- `waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::every_real_shell_reads_every_kind_of_word_to_the_same_bytes_tests::every_shell_reads_every_kind_of_word_to_the_same_bytes`
  lacks `pwsh` on `PATH`
  (`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/text_time_and_records_written_like_javascript/every_real_shell_reads_every_kind_of_word_to_the_same_bytes_tests.rs:503`).
- `forwarding::signals_reach_git_in_the_same_process` lacks a real Git executable at `/usr/bin/git`;
  the process never became `/usr/bin/git`
  (`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_forwarding_tests.rs:897`).

### Leftovers in the fresh home and runtime folder

- 2,282 tests left at least one entry in their fresh home:
  429 left a file or symlink and 1,853 left only an empty folder.
- 1,853 of them left `HOME/temp/agent` empty,
  and 429 left files under paths including `HOME/temp/agent/rn-#-#` (51),
  `HOME/.local/state/monochromatic-git-policy-cli` (51),
  `HOME/.cache/monochromatic-git-policy-cli/git-system-config-#` (376),
  and `HOME/.cache/monochromatic-git-policy-cli/git-system-attributes-#` (47).
- 8 tests left entries in their fresh runtime folder,
  under `XDG_RUNTIME_DIR/monochromatic-shadow-start-names-#/start-#-#/cargo`.
- 14,169 tests left nothing in either fresh folder.

The full list of the 429 tests that left a file or symlink,
each with the one written path the measurement kept,
is in the evidence file grouped by that path.
The compact counts,
the grouped list and the outcomes of the rerun are in the evidence file:
[the evidence file](which-rust-tests-of-the-git-program-write-into-the-home-of-their-runner-2026-12-30-evidence.json).

## How it was measured

- The whole run measured commit `ffaf63b2223` on one rented Beam machine through `mvm --backend beam run-commit`,
  running `cargo nextest run --locked --features test-only-switches --all-targets --no-fail-fast`.
  It ran 16,459 tests across four binaries and skipped 67,
  which nextest reported as `16415 passed (4 slow), 44 failed, 67 skipped` in 1,226.894 s.
- The rerun measured commit `684ea26dd22`,
  whose measuring script mends both setup faults of the whole run.
  The measuring script and runner stand in `684ea26dd22`
  at `doc/audit/which-rust-tests-of-the-git-program-write-into-the-home-of-their-runner-2026-12-30-evidence/`
  (the script was added in `55f035b24c9`,
  amended for the whole run in `ffaf63b2223`,
  and its two setup faults mended in `684ea26dd22`);
  they are not in this branch's final tree.
- For the rerun,
  the ordinary home's `temp` and `temp/agent` folders were given to the user the tests run as,
  so the socket folders under `HOME/temp/agent` could be made,
  and `CLI_GIT_TEST_ROOT` named a short folder outside every repository for both passes.
- The rerun selected the 44 tests that failed with the empty home in the whole run,
  by exact name in one nextest filterset,
  and ran only those 44 tests.
  39 passed with the empty home.
  The 5 that failed with the empty home each ran once more with the ordinary home and the same nextest command:
  one passed and four failed.
- The runner gave each test a fresh empty `HOME` at a short path
  and a fresh `XDG_RUNTIME_DIR` at a short path (mode 0700),
  removed `XDG_CACHE_HOME`,
  `XDG_CONFIG_HOME`,
  `XDG_DATA_HOME`,
  `XDG_STATE_HOME` and `DBUS_SESSION_BUS_ADDRESS`,
  kept the machine's real `CARGO_HOME` and `RUSTUP_HOME`,
  and killed the test's process group before scanning leaves,
  symlinks and empty folders.
- The tests ran as the machine's ordinary non-root user with the crate's gate acknowledgements
  `CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1`,
  `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1` and `CLI_GIT_REQUIRE_REAL_GIT_LFS=1`,
  and with `CLI_GIT_OPENSSH_DIRECTORY` naming the machine's OpenSSH build.
- Each rented Beam machine was destroyed after its run;
  the listing of the round's prefix names no machine,
  and the kept run-commit template was removed.
- The raw per-test lines,
  nextest logs and run logs stayed in the run's scratch folder,
  and are not committed.

## What the measurement cannot see

- Reads of the home,
  and writes a test removed before its process ended.
- Changes outside the fresh home and runtime folder,
  apart from the checkout and the fixture root,
  which were not scanned.
- Buses and containers started by tests.
- The 67 tests nextest skipped,
  which include `#[ignore]` measurements and guest arms.
- The four tests that failed with both homes are limited by the needs named under "What the measurement found",
  so they say nothing about homes.
- The measurement runner starts each test detached,
  which is why the prelude test's `setpgid` fails in both passes;
  that is a limit of the measurement runner,
  not a home need.

No test,
runner or program of the crate was changed;
what to do about homes waits for discussion with the owner on issue 7374.
