Path note (2026-12-17):
the closure modules this record cites as `src/closure_*.rs` or `closure_*.rs`
now stand in `src/closure/` under the same file names.

# A closure control read a record nobody wrote

Status:
unapproved and non-final.
Only the owner declares work complete.

What this folder holds:
the measurement of issue 6693,
the one cause that explains every failing run of the control,
the candidates that measurement rules out,
the fix,
and what each other control of the closure check reads.
The linter's own behaviour is unchanged,
so the package's `README.md` keeps its words.

`the-run/` keeps the records of one run reproduced outside the test harness,
because the control's own scenario directory,
and with it the stand-in's record,
is deleted when the test ends.
`the-run/record-beside-cargo.txt` and `the-run/record-beside-rustup.txt` are the two records the
stand-in wrote in that run,
`the-run/linter.stdout.jsonl` is the finding it printed,
and `the-run/linter.stderr.txt` is its `--debug` notes.

## What the issue reported

Issue 6693 says the control `a_toolchain_that_is_not_installed_skips_the_package`,
in `src/closure_binary_tests.rs`,
failed in five whole-suite runs on 2026-11-28 with

```text
the probe tells rustup not to install the toolchain it names: ["dylint-version|dylint --version|"]
```

and that the round which wrote it had seen it pass under a filter.

## Both runs, measured on this branch

The branch was made from `main` at `139821872d`,
and `origin/main` at `e4e50ebf86` was merged into it before the last measurement below.
Every measurement ran in a scope of its own,
`systemd-run --user --scope --slice=agent-work.slice`,
with `MemoryMax=12G`,
`CPUQuota=300%`,
`TasksMax=2048`,
`IOWeight=1` and `RuntimeMaxSec`.

- The control alone,
  started 2026-11-28T19:48:17-05:00 under a load average of `24.38` on eight CPUs,
  with `mise run //package/linter/monochromatic-lint:test -- --no-fail-fast -E 'test(a_toolchain_that_is_not_installed_skips_the_package)'`
  (`cargo nextest run --all-targets`):
  `Summary [   0.349s] 1 test run: 0 passed, 1 failed, 1268 skipped`,
  and the panic above.
  It fails alone,
  not only in the suite.
- The package's whole suite,
  started 2026-11-28T19:50:08-05:00 under a load average of `23.43`,
  with `mise run //package/linter/monochromatic-lint:test`:
  `1247/1266 tests run: 1246 passed, 1 failed, 3 skipped`,
  the one failure being this control with the same panic,
  and the run's other 19 tests cancelled when that failure ended the run.
  That is the shape the issue reported (`1,247 passed, 1 failed, 3 skipped`).

So the "passes under a filter" half of the issue is not reproducible on this branch,
and the reason is measurable:
the filter the issue names,
`test(closure_)`,
selects 124 tests
(`cargo nextest list --all-targets -E 'test(closure_)'` printed 124 lines),
and does not select this one,
whose name holds no `closure_`;
the run it names therefore could not have passed or failed the control.

The assertion that fails is younger than the control.
`git log -S 'RUSTUP_AUTO_INSTALL=0' -- src/closure_binary_tests.rs` names `21d602b6d1`
(2026-11-28T18:30:13-05:00),
the commit of the second-pass read,
as the one that added the `show|` assertion to this control;
`git log -S 'let programs: PathBuf = stub.directory.join("programs")'` names `b8d880a686`
(2026-10-30T22:57:30-04:00),
which put the `rustup` stand-in in `programs/`.
A green filtered run of this control can only have happened before `21d602b6d1`,
where the assertion did not exist.

## The cause, measured

The stand-in finds its scenario by the path it was started through.
Its answers are read beside that path,
and its record `calls.log` is written beside it too.
A hard link keeps the path it was started through,
which a small program compiled for this round showed on this machine:
started through a link in a subdirectory it reports that subdirectory's path,
and started through the first name it reports that one.

The control starts the `rustup` stand-in as `<scenario>/programs/rustup`,
through `PATH`,
so that program reads `programs/*.stdout`,
`programs/*.stderr` and `programs/*.status`,
and appends its line to `programs/calls.log`.

The same machine as the control,
run by hand on 2026-11-28T19:50:28-05:00,
with the built `target/debug/monochromatic-lint`,
the stand-in compiled from `src/closure_stub_cargo.rs`,
`MONOCHROMATIC_LINT_CARGO=<scenario>/cargo`,
`DYLINT_DRIVER_PATH=<scenario>/drivers`,
`XDG_CACHE_HOME=<scenario>/cache`,
`PATH=<scenario>/programs:$PATH`,
and `dylint-version.stdout` = `cargo-dylint 6.3.0`,
`show.stdout` = `nightly-fixture (default)`,
`show.status` = `1`,
`show.stderr` = the answer of the capture `../closure-check-a-run-that-checked-nothing-2026-11-28/arm-a-before/active-toolchain.txt`,
wrote three records:

- `<scenario>/calls.log`,
  last written .082535700,
  holds `dylint-version|dylint --version|`:
  the call the linter makes through `MONOCHROMATIC_LINT_CARGO`.
- `<scenario>/programs/calls.log`,
  last written .088535685,
  holds `show|show active-toolchain| RUSTUP_AUTO_INSTALL=0`:
  the probe,
  six milliseconds later.
- `<scenario>/drivers/nightly-fixture/calls.log` does not exist,
  because the missing toolchain returns from `driver_state` before the driver's `-V` runs.

`Scenario::calls()` read `<scenario>/calls.log`,
which is the record beside the scenario's own `cargo` link,
so the control's assertion saw the `cargo` line and never the `show` line,
in every run:
alone,
in the suite,
loaded or idle.
The linter had done what the missing guard would prevent it from doing,
and the control could not see it.

## Candidates the measurement rules out

- Two tests sharing a record file,
  a stub folder or a toolchain folder:
  no.
  Each scenario is `monochromatic-lint scenario <pid>-<sequence>`,
  in `$HOME/.cache/monochromatic-lint-test-scratch`,
  and `cargo nextest` runs one test per process,
  so a name carries its process's number and its own sequence.
  The record the panic printed is the record of that same run:
  the two files above were written six milliseconds apart by the same linter process,
  and the failure reproduces with this one test selected and 1,268 skipped.
- A bound of the linter's probe that runs out before the stand-in answers:
  no.
  `closure_driver_probe::active_toolchain` calls `Command::output()` and waits for it with no bound,
  and the finding quotes `rustup`'s own words
  (`specifies an uninstalled toolchain`),
  which only `show.stderr` in `programs/` holds.
  A probe that had not answered could not have produced that finding.
- A variable of the task or the suite that makes the linter skip the `rustup` call:
  no.
  The record beside the `rustup` stand-in holds the call with `RUSTUP_AUTO_INSTALL=0`,
  and a driver check that never ran would have produced a record saying the check could not be made,
  at status `2`,
  not the skip this control asserts.
- An order the control assumes:
  no.
  `cargo dylint --version` ran at .082535700 and the `show` probe at .088535685.
  `driver_gaps` resolves the version before it probes the toolchain,
  and the version parsed,
  which the skip finding proves.

## The fix

`src/closure_stub_support.rs` now has `calls_beside(program)`,
which reads the record beside the program that was started,
and `Scenario::calls()` reads the record beside the scenario's own `cargo` link through it.
The control reads the record of the `rustup` stand-in it starts,
`programs/rustup`,
through the same reader,
and `run_on_machine` names that path in one place (`rustup_stub`).
`src/closure_stub_support_tests.rs` is a new control of the stand-in itself:
a link in a subdirectory answers from that subdirectory and records there,
and the scenario's own record holds no line of it.
That control would have caught the mistake in `21d602b6d1`.

The control holds its guard after the fix,
and it still fails when the guard is removed.
With the fix,
`mise run //package/linter/monochromatic-lint:test -- --no-fail-fast -E 'test(a_toolchain_that_is_not_installed_skips_the_package) or test(a_stub_started_through_a_link_in_a_subdirectory_records_beside_itself) or test(a_rustup_answer_that_names_no_toolchain_exits_two)'`
gives `Summary [   0.690s] 4 tests run: 4 passed, 1267 skipped`
(the stand-in control runs in two test binaries),
and `cargo clippy --all-targets -- -D warnings` is clean.
With the `RUSTUP_AUTO_INSTALL=0` line taken out of `active_toolchain`,
the same shape over the three skip controls,
`-E 'test(a_toolchain_that_is_not_installed_skips_the_package) or test(a_toolchain_rustup_reports_as_not_installed_is_a_missing_prerequisite) or test(a_toolchain_that_is_not_installed_skips_the_library)'`,
gives `Summary [   0.346s] 3 tests run: 0 passed, 3 failed`,
and the package control fails at its status assertion with `left: 2` and `right: 0`,
before it reaches the record.
That is the guard of `21d602b6d1` still held by this control.

The package's whole suite,
started 2026-11-28T19:58:54-05:00 under a load average of `28.28`,
after `origin/main` was merged into this branch,
gives `Summary [  94.118s] 1268 tests run: 1268 passed, 3 skipped`,
with the control at its place in the list
(`PASS [   0.111s] (1246/1268) monochromatic-lint::closure_binary a_toolchain_that_is_not_installed_skips_the_package`)
and the stand-in control in both binaries
(`PASS [   0.136s] ( 155/1268) monochromatic-lint closure_stub_support::tests::a_stub_started_through_a_link_in_a_subdirectory_records_beside_itself` and
`PASS [   0.106s] (1250/1268) monochromatic-lint::closure_binary closure_stub_support::tests::a_stub_started_through_a_link_in_a_subdirectory_records_beside_itself`).

## What the other controls of the closure check read

Every `calls()` in the crate's closure tests reads the record beside the program the test started,
so each one is right when its program is the scenario's own `cargo` link:

- `src/closure_cargo_tests.rs` (`run_dylint`),
  `src/closure_probe_platform_tests.rs` and
  `src/closure_step_tests.rs` start the scenario's `cargo` link and read `calls()`,
  which is the record beside it.
- `src/closure_driver_tests.rs` gives `rustup` a scenario of its own
  (`Machine::rustup`) and reads `machine.rustup.calls()`,
  which is the record beside that scenario's `cargo` link,
  which is also the program it passes as `site.rustup`.
  Its `machine.cargo.calls()` stays empty where the control expects no resolution,
  because the driver's `-V` is a link in `drivers/<toolchain>/` and records there.
- `src/closure_binary_tests.rs` reads `calls()` for the `cargo` calls (`dylint`,
  `metadata`,
  `dylint-version`),
  which the scenario's `cargo` link writes,
  and now reads `calls_beside` for the `rustup` probe.
  Its tests that start no machine (`run` or `run_with`) start no `rustup` at all.
- The driver's `-V` record,
  in `drivers/<toolchain>/calls.log`,
  is read by no control.
  No control asserts on it,
  so nothing hides behind it,
  and it is left as it is.

No other control in this crate reads a record a stand-in does not write.

## The checks on the files this round wrote

`cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean,
and the repository's linter,
run from the worktree's root over every file this round changed,
reports no finding on a line the round wrote.
Its seven findings on those files are older than this round and unchanged from `origin/main`:
`markdown/semantic-line-breaks-at-no-boundary` at lines 17,
24,
55,
92 and 212 of `../what-a-failed-rustup-answer-means-2026-11-28/README.md`,
and at lines 13 and 15 of `src/closure_stub_cargo.rs`.
A second merge of `origin/main` (`66ec1ac03a`,
documentation only,
no path of this package) was followed by the same check:
`Summary [   1.828s] 5 tests run: 5 passed, 1266 skipped` over the four closure controls and the
stand-in control in its second test binary,
with `cargo clippy --all-targets -- -D warnings` clean again.

## Is the released linter affected

No.
`0.5.2-alpha.27` and this branch's `0.5.2-alpha.28` both run the probe,
and both pass `RUSTUP_AUTO_INSTALL=0` to it,
which the record `the-run/record-beside-rustup.txt` shows for this branch's build.
The probe's code is the release's:
`git diff 21d602b6d1..HEAD -- src/closure_driver_probe.rs src/closure_driver.rs src/closure_cargo.rs`
changes doc-comment lines only,
and `21d602b6d1` is the fix `0.5.2-alpha.27` was released from.
The failing artifact is the crate's own control,
which `cargo nextest run --all-targets` runs from the published sources,
not the linter's behaviour.
The states in which the probe does not run are unchanged and documented:
a `cargo dylint --version` that prints no plain version keeps the driver check from running,
and a machine with no known driver directory or no known cache directory is a check that could not be made.

## What this round did not run

- The container tasks (`mise run //package/linter/monochromatic-lint:test:container`).
  The suite ran on the host,
  in the scope above,
  because the issue and the brief name the host task.
- The host-only real run of the closure check (`mise run //package/linter/monochromatic-lint:test:host`),
  which needs `cargo-dylint`,
  the `rustc-dev` nightly and network access,
  and is unchanged by this round.
- The published `0.5.2-alpha.27` crate itself:
  no dependency and no toolchain was installed in this round,
  so the claim above rests on the measured identity of the probe's code between that release and this branch,
  not on a run of the published archive.
