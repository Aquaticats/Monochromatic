Path note (2026-12-17):
the closure modules this record cites as `src/closure_*.rs` or `closure_*.rs`
now stand in `src/closure/` under the same file names.

# What a failed `rustup show active-toolchain` answer means

Status:
unapproved and non-final.
Only the owner declares work complete.

What this folder holds:
the answers the driver check's `rustup` probe can meet,
what rustup 1.29.3 prints and exits with for each,
where that behaviour is in rustup's source,
what the linter does in each state,
and the controls that hold it.
The round is the one that answered the second-pass read of `0.5.2-alpha.26` on 2026-11-28,
whose Medium 1 was that every non-zero answer was called "not installed",
skipped with exit `0`,
and given an install command that fills none of the causes,
and whose Medium 2 was that the probe could install the library's toolchain on a rustup whose auto-install is on.

## The answers, measured

Each was measured with a scratch `RUSTUP_HOME` and `CARGO_HOME` under the round's scratch folder,
in `unshare --user --net` so the network was unreachable,
under a `systemd-run --user --scope --slice=agent-work.slice` scope with `MemoryMax=2G`,
`CPUQuota=100%`,
`TasksMax=64`,
`IOWeight=1`,
`RuntimeMaxSec=180`:

```sh
env RUSTUP_HOME=<scratch>/rustup CARGO_HOME=<scratch>/cargo RUSTUP_AUTO_INSTALL=0 \
  rustup show active-toolchain
```

- No toolchain file and no default toolchain:
  exit `1`,
  standard output empty,
  standard error `error: no active toolchain`.
- A toolchain file that cannot be parsed as one:
  exit `1`,
  standard error
  `error: could not parse override file: '<path>': error parsing override file: TOML parse error at line 2, column 12`
  and the three lines of the parse report after it.
- A toolchain file naming a toolchain the machine has not installed,
  with `RUSTUP_AUTO_INSTALL=0`:
  exit `1`,
  standard error
  `error: override toolchain 'nightly-2026-11-21-x86_64-unknown-linux-gnu' is not installed: the toolchain file at '<path>/rust-toolchain.toml' specifies an uninstalled toolchain`.
  This is the same text the kept capture holds at
  `../closure-check-a-run-that-checked-nothing-2026-11-28/arm-a-before/active-toolchain.txt`.
- The same toolchain file with `RUSTUP_AUTO_INSTALL` unset,
  so rustup 1.29.3 may install:
  exit `1` here only because the network was unreachable,
  standard error `info: syncing channel updates for nightly-2026-11-21-x86_64-unknown-linux-gnu`
  and then
  `error: could not download file from 'https://static.rust-lang.org/dist/2026-11-21/channel-rust-nightly.toml.sha256': ...`
  Nothing was installed:
  that `RUSTUP_HOME` held only `tmp` and `update-hashes` afterwards.
  This is the run that shows why the first standard-error line is not the cause.
- A toolchain file that cannot be read at all (mode `000`,
  measured as the account's own user):
  rustup 1.29.3 said `error: no active toolchain`,
  because a toolchain file it cannot read is treated as absent (`src/config.rs`,
  `find_override_from_dir_walk`).
- A failure with nothing on standard error:
  no rustup run produces one;
  the control that covers it writes the empty answer itself and says so.

## Where rustup's behaviour is in its source

All at tag `1.29.3`,
read with `gh api repos/rust-lang/rustup/contents/<path>?ref=1.29.3`:

- `src/cli/rustup_mode.rs:1324` is `show_active_toolchain`;
  line 1325 calls `cfg.maybe_ensure_active_toolchain(None)`,
  and line 1349 is `None => return Err(anyhow!("no active toolchain"))`.
- `src/config.rs:555` is `maybe_ensure_active_toolchain`:
  a `None` argument takes `self.should_auto_install()` (line 562),
  and when that is false it returns `self.active_toolchain()` without installing.
- `src/config.rs:435` is `should_auto_install`:
  `RUSTUP_AUTO_INSTALL` set to `0` answers false,
  otherwise the settings file's `auto_install` decides.
- `src/toolchain.rs:75` is `with_source`,
  which `show_active_toolchain` calls after the name:
  it turns `ToolchainNotInstalled` into
  `override toolchain '<name>' is not installed: the toolchain file at '<path>' specifies an uninstalled toolchain`
  (line 108,
  with the cause at line 100).
  The same file builds the other two phrases the classifier reads:
  `the directory override for '<path>' specifies an uninstalled toolchain` at line 96
  and `the default toolchain does not describe an installed toolchain` at line 104.
- `src/config.rs:722` builds the custom-toolchain refusal,
  `custom toolchain '<name>' specified in override file '<path>' is not installed`,
  which names a toolchain that is linked rather than installed.
- `src/errors.rs:121` is the `ToolchainNotInstalled` message,
  `toolchain '<name>' is not installed{}` followed by a help line that names ``rustup toolchain install``.
- `src/bin/rustup-init.rs:58` is `std::process::exit(1)` for every error,
  which is why each failure above exits `1`.
- `CHANGELOG.md` at 1.28.1:
  "Automatic install is enabled by default but can be opted out by setting `RUSTUP_AUTO_INSTALL` environment variable to `0`".
  At 1.28.0,
  `src/cli/rustup_mode.rs` `show_active_toolchain` reads the selection through `find_active_toolchain`
  and installs nothing,
  so setting the variable there is a no-op that changes no behaviour.
  On rustup's default branch,
  `should_auto_install` returns false first when the subcommand's `allow_auto_install` is false,
  and `Show` is in that list,
  so a later rustup does not install for this command at all.

## What the linter does in each state

`package/linter/monochromatic-lint/README.md`,
section "Machine requirements and skips",
says it for a user.
In code,
`closure_driver_probe::ToolchainGap` has three causes and `closure_driver::DriverState` decides:

- `NoRustup` (rustup is not installed at all):
  a skip with `mise run toolchain:install`.
- `NotInstalled` (rustup's answer names one of three kinds of uninstalled toolchain,
  in the phrasings above):
  a skip whose advice follows the kind:
  `rustup toolchain install` in the library's directory for an official toolchain its file names,
  `rustup toolchain link` for a custom toolchain,
  and `rustup toolchain install` for this machine's default toolchain.
- `Unreadable` (every other failed answer,
  including a `rustup` that exists and cannot start,
  one that exits `0` naming no toolchain,
  and a path that only holds the words of an uninstalled toolchain):
  a check that could not be made;
  the packages run,
  `--debug` notes the cause,
  and a package the run then leaves unchecked fails at its `Cargo.toml` with status `2`,
  quoting the first `error` line of rustup's answer.
  A silent answer says it printed nothing rather than quoting nothing.

The probe line is `closure_driver_probe.rs`,
`active_toolchain`:
it removes `RUSTUP_TOOLCHAIN`,
`CARGO` and `RUSTC`,
and adds `RUSTUP_AUTO_INSTALL=0`,
which is the variable rustup itself reads (`src/config.rs:435`).
The same variable is set on every other process the linter starts through `rustup`,
`cargo` or `rustc`:
the `cargo dylint --version` probe,
the `rustc --print sysroot` read,
the offline dependency probe and the `cargo dylint` run of the closure check,
`cargo ndk-env`,
and the semantic engine's `rustc --print sysroot`
(`rust_toolchain.rs`,
`discover_toolchain`).
So no process of the linter can install a toolchain a directory's file names.
The variable also stops the components and targets that a toolchain file lists,
which rustup adds when the toolchain is already installed,
and Dylint's own `rustup` calls inherit it through `cargo dylint`.
Each of those processes has a control that fails when its line is removed:
`the_version_probe_tells_rustup_not_to_install`,
`the_compiler_probe_tells_rustup_not_to_install`,
`the_dependency_probe_tells_rustup_not_to_install`,
`the_resolve_probe_tells_rustup_not_to_install`,
`the_ndk_probe_tells_rustup_not_to_install`,
`the_semantic_engine_tells_rustup_not_to_install`,
and the two the round before this one added,
`the_dylint_run_has_the_documented_arguments_and_environment` and
`a_toolchain_rustup_reports_as_not_installed_is_a_missing_prerequisite`.
Each ran once with its source line removed and failed there:
`1 test run: 0 passed, 1 failed`,
and the stand-in's refusal is the failure's reason.

## A failing cargo resolution

The resolve probe runs `cargo metadata --offline` on the throwaway crate,
and the dependency probe runs `cargo metadata --offline --locked` on the package.
A failure of either is read the way a failed rustup answer is:
cargo's first `error` line decides.
A line that names a crate or an index entry the offline cache lacks is the skip,
with the command that fills the cache;
the phrases are `no matching package named`,
`failed to select a version for the requirement`,
and `failed to download`.
Anything else is a check that could not be made,
quoting cargo's line.
The three phrases and the two failures that are not a cold cache are captured in
`../cargo-offline-failure-answers-2026-11-28/README.md`,
with the line of cargo's source that builds each.
`0.5.2-alpha.27` read every failure of both probes as a cold cache,
so a manifest cargo could not parse was skipped with `cargo fetch --locked`,
which changes nothing about it.
The controls are these:
`a_failure_that_names_no_missing_crate_is_a_check_that_could_not_be_made`,
`a_dependency_probe_that_names_no_missing_crate_exits_two` and
`a_resolve_probe_that_names_no_missing_crate_is_a_check_that_could_not_be_made`.

## The controls, and the output each gives without the fix

Each ran with `mise run //package/linter/monochromatic-lint:test -- --offline --no-fail-fast -E '<filter>'`,
in a scope with `MemoryMax=12G`,
`CPUQuota=300%`,
`TasksMax=512`,
`IOWeight=1`,
`RuntimeMaxSec=2400`.

- Medium 1:
  `a_failed_rustup_answer_that_is_not_an_uninstalled_toolchain_is_a_check_that_could_not_be_made`
  (four answers:
  no active toolchain,
  an unparseable toolchain file,
  a progress note then a download error,
  an empty answer),
  `a_rustup_answer_that_names_no_toolchain_and_a_silent_run_is_a_failure`,
  and `a_rustup_answer_that_names_no_toolchain_exits_two`.
  With `answer_reports_an_uninstalled_toolchain` made to answer `true` (the release's classification),
  all three fail:
  `3 tests run: 0 passed, 3 failed`.
- Medium 2:
  `a_toolchain_rustup_reports_as_not_installed_is_a_missing_prerequisite`,
  `a_toolchain_that_is_not_installed_skips_the_library`,
  and `a_toolchain_that_is_not_installed_skips_the_package`,
  plus `the_dylint_run_has_the_documented_arguments_and_environment` and
  `the_process_gets_the_flags_and_the_offline_posture`.
  With the `RUSTUP_AUTO_INSTALL=0` line removed from `active_toolchain`,
  the three skip controls fail (`3 tests run: 0 passed, 3 failed`),
  because the stub `rustup` refuses to answer a `show` call that could start an install.
  Amended 2026-11-28:
  the package control's failure held no guard,
  because it read the scenario's own record,
  `calls.log` beside its `cargo` link,
  for a line the `rustup` stand-in writes beside itself in `programs/`,
  so it failed in every run,
  alone or in the whole suite,
  and the `show|` line it asserts showed in none of them.
  The other two controls did hold the guard.
  `../a-closure-control-read-a-record-nobody-wrote-2026-11-28/README.md` has the measurement and the fix.
- Low 1:
  the two-outside case of `a_refusal_names_the_edit_for_each_character_by_where_it_stands`.
  With the `format!` arm back as a string literal it fails,
  and the diff shows `take out the {outside}` in the sentence.
- Low 2:
  `a_silent_run_prints_no_checked_note` in the step and in the binary tests.
  With the note pushed before the run's own record is read,
  both fail:
  `nothing was checked, so no note may say it was: ["rust/avoidable-closure checked my pkg: 0 report(s) from the compiler"]`.
- Low 4:
  `a_run_that_printed_nothing_names_the_driver_check`,
  `an_unreadable_version_and_a_silent_run_names_the_cause`,
  and `an_unreadable_cargo_dylint_version_is_a_note_and_a_recorded_cause`.
  With the `result.unknown.push` removed from the unreadable-version branch,
  the first two fail with a failure that names no cause.
- Low 3 is the README's list of states,
  which the same README now holds.
- Low 5 is a doc comment with no behaviour to control.

## What this round did not run

- A real rustup against a toolchain file it may install from:
  the probe with `RUSTUP_AUTO_INSTALL` unset and the network reachable would download a toolchain,
  and the brief forbids installing one.
  The run above is that probe with the network unreachable,
  which shows the first standard-error line is a progress note and that nothing lands in the scratch `RUSTUP_HOME`.
- A real `cargo dylint` over a built library:
  this round changed that run's environment,
  because it now carries `RUSTUP_AUTO_INSTALL=0` and its own `rustup` calls inherit it,
  and no real `cargo dylint` ran with the variable set.
  What it does with a component or target a toolchain file lists is from rustup's source,
  and the check's own evidence is recorded in the folder named here:
  `../closure-check-a-run-that-checked-nothing-2026-11-28/`.
