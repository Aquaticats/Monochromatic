# Which Rust tests of the git program write into the home of their runner, 2026-12-30

**Written by Claude**.
Unapproved and non-final.
No owner acceptance,
edit or rejection yet.
Unfinished:
the ordinary-home comparison this page's brief asks for is invalid,
as the section "What is unfinished" says.

## What one run measured

A rented Beam machine ran the whole crate once through `mvm --backend beam run-commit` at commit `ffaf63b2223`,
with the target runner in that commit at
`doc/audit/which-rust-tests-of-the-git-program-write-into-the-home-of-their-runner-2026-12-30-evidence/`.
`cargo nextest run --locked --features test-only-switches --all-targets --no-fail-fast` ran
16,459 tests across four binaries and skipped 67,
which nextest reported as `16415 passed (4 slow), 44 failed, 67 skipped` in 1,226.894 s.
The compact counts and lists are in [the evidence file](which-rust-tests-of-the-git-program-write-into-the-home-of-their-runner-2026-12-30-evidence.json).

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
each with one written path,
is in the evidence file.

### Failures with the empty home

44 tests failed with the fresh empty home at a short path.
All 44 also failed when run once more with the machine's ordinary home.

## What is unfinished

The ordinary-home comparison is invalid for two setup reasons:

- The ordinary home's `$HOME/temp` and `$HOME/temp/agent` folders were made by the measurement
  but not given to the test account,
  so every ordinary rerun that used a socket folder failed with `Permission denied (os error 13)`
  at `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_socket_folders.rs:175`.
- `CLI_GIT_TEST_ROOT` was left unset,
  so fixture folders stood inside the Git checkout,
  and 21 tests that ask Git about a folder outside any repository found the enclosing checkout
  and failed.

Because of these two faults,
no test can be said to pass the ordinary home and fail the empty home,
so this run does not name what a test needs of the home.
The page also cites no source line for a home need,
and the empty-home failures of the 44 tests are not classified.
The measurement must be run once more with both faults fixed before this page can be final.

## How it was measured

- One rented Beam machine,
  destroyed after the run,
  with no machine of the round's prefix named by its listing after the destroy,
  and its kept run-commit template removed.
- The runner gave each test a fresh `HOME=/h/<id>` and `XDG_RUNTIME_DIR=/r/<id>` (mode 0700),
  removed `XDG_CACHE_HOME`,
  `XDG_CONFIG_HOME`,
  `XDG_DATA_HOME`,
  `XDG_STATE_HOME` and `DBUS_SESSION_BUS_ADDRESS`,
  kept the machine's real `CARGO_HOME` and `RUSTUP_HOME`,
  and killed the test's process group before scanning leaves,
  symlinks and empty folders.
- The tests ran as the machine's ordinary non-root account with the crate's gate acknowledgements
  `CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1`,
  `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1` and `CLI_GIT_REQUIRE_REAL_GIT_LFS=1`,
  and with `CLI_GIT_OPENSSH_DIRECTORY` naming the machine's OpenSSH build.
- Each failing test ran once more with the machine's ordinary home and the same nextest command.
- The raw per-test lines and the nextest log stayed in the run's scratch folder and are not committed.

## What the measurement cannot see

- Reads of the home,
  and writes a test removed before its process ended.
- Changes outside the fresh home and runtime folder,
  apart from the checkout and the fixture root,
  which were not scanned.
- Buses and containers started by tests.
- The 67 tests nextest skipped,
  which include `#[ignore]` measurements and guest arms.
- The 44 failures are affected by the two setup faults named in "What is unfinished".

No test,
runner or program of the crate was changed;
what to do about homes waits for discussion with the owner on issue 7374.
