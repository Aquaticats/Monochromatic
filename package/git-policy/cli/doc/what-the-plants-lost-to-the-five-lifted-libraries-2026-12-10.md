# The planted controls the five lifted libraries took out, and the two the split left stale

Unapproved and non-final:
this page is the report of one round of `package/git-policy/cli`'s planted controls,
written by that round as it works,
and only the project's owner declares the work complete.

The round's branch is `fix/git-policy-cli-post-split-planted-controls-and-repair-tests`.
It was made from the tip of `main` that the gate page records:
`the-gate-after-the-split-2026-12-10.md`.
Both are read with these two commands:

```sh
git branch --show-current
git log --format='%cI %s' -1
```

## The state the round met

`bin/native-planted-controls.unit.test.ts` failed on the package's own unit run:

```sh
mise run //package/git-policy/cli:test:unit -- bin/native-planted-controls.unit.test.ts
```

```text
[error] [plantedControls] [every control replaces text that occurs exactly once and names a test that exists]
[FAIL] Error: ENOENT: no such file or directory, open '<the crate>/src/process/process_start.rs'
```

Three of the campaign's controls named files that had left this crate.
The case threw on the first one,
so it never read the rest of the table.

## The three guards that left the crate

The program watch library's lift took the `src/process/` folder out of this crate.
Its library stands in a package of its own now,
which this command names:

```sh
git log --oneline -- package/starting-and-watching-programs
```

Each of the three controls knows the guard's file and the test that notice it today:

```text
guard: safe-integer bound on process start ticks
 file: package/starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/when_a_process_started.rs
  from: if ticks > SAFE_INTEGER_LIMIT {
  test: which_programs_are_running_and_since_when::when_a_process_started::tests::a_start_tick_beyond_the_safe_integers_is_refused

guard: signal relay sender check
 file: package/starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_report.rs
  from: if !is_process_sender(code) {
  test: starting_programs_catching_signals_and_keeping_their_output::passing_signals_to_the_child::tests::handler_marks_a_signal_only_for_a_process_sender

guard: signal relay in the handler
 file: package/starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child.rs
  from: PENDING[slot].store(signal, std::sync::atomic::Ordering::SeqCst);
  test: starting_programs_catching_signals_and_keeping_their_output::passing_signals_to_the_child::tests::process_signal_is_relayed_and_the_child_outcome_is_reported
```

## Why no control plants them here

The campaign edits one file of the tested image,
then runs the suite in that same folder.
Its `containerSource` is `/work/package/git-policy/cli`,
which `bin/native-planted-controls.ts` names.
The image's `WORKDIR` is that same folder,
which `bin/native-test-containerfile.ts` names.
The suite it starts is this one:

```sh
cargo nextest run --offline --locked --features test-only-switches --all-targets --no-fail-fast
```

Nextest tests one package unless `--workspace` or `--package` says otherwise,
which its own help prints under "Package selection".
That help is `cargo nextest run --help`.
So the run compiles this crate's targets and no other package's test target.
A guard standing in a lifted crate could be edited and its named test could never run there.
A control is only worth planting where its removal can fail the suite.

The three entries therefore left the tables.
The note where each one stood names the guard's file and its test,
so a reader is sent to the package that owns them.
Both tables' top docs say the same.

What this costs:
no mutation campaign runs over the lifted packages yet,
so cargo-mutants scores these three guards nowhere after this round.
That is an open item below,
and no decision of this round may settle it.

## The two controls the first failure had hidden

With the three gone,
the same case named two more controls whose text no longer matches the file they name:

```text
only in actual: "dry-run commit classification: its text occurs 0 times in
src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_a_wrapped_command_does.rs"
only in actual: "manual-push probe Git children drop the invocation environment: its text occurs 0 times in
src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/wrapped_command_notices_snapshots_and_manual_push.rs"
```

Each guard moved within this crate when its file was split by role.
Each test still stands,
and each is still named:

```text
guard: dry-run commit classification
 file: src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_a_wrapped_command_does_the_preparation.rs
  from: if region.dry_run {
  test: commit::a_dry_run_commits_nothing

guard: manual-push probe Git children drop the invocation environment
 file: src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/wrapped_command_notices_snapshots_and_manual_push_the_snapshot_and_the_manual_push.rs
  from: environment: environment_with_overlay(environment, context.overlay.as_slice()),
  test: push_environment::a_manual_push_probes_and_pushes_with_the_invocation_environment
```

Both of those tests are the executable target's,
declared as `mod commit` and `mod push_environment` by
`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_tests.rs`.
`--all-targets` runs that target.
Both `file` values were corrected and both `from` texts kept.
Each text now occurs exactly once in the file it names.

## What the case now reports

A missing file threw before,
so one stale entry could hide every other one.
The case answers a missing file and a file outside `src/` as reasons of their own,
beside the two reasons it already gave.

The two new sentences are:

```text
its file <path> is not under src/, where this crate's compiled sources stand
its file <path> does not stand in this crate
```

Both were shown to fail before being trusted.
Their log is `keep/gfp-new-reasons.log`.
One control was pointed at `SPEC.md` and another at `src/process/signal_report.rs`.
The case printed exactly those two sentences.
The table was then put back,
and the case ran green again.
That log is `keep/gfp-restored-green.log`.

## The harness identity

`bin/native-planted-controls.ts` gained one field's documentation:
a control's `file` must be one this crate compiles.
That file is one of the three sources `plantedHarnessId` digests,
so the literal in `bin/native-planted-controls-harness.ts` was rewritten to the digest the harness unit test printed.
The test that requires the literal to equal the digest of the sources passes again.

## What was run, and what each run printed

Every run is `mise run //package/git-policy/cli:<task>` inside a scope of its own.
Each scope is `systemd-run --user --scope --slice=agent-work.slice`,
with `TasksMax=2048` and an `IOWeight=1`.
Each log is named as the file it was kept as under this round's scratch folder.

- `test:unit` over the whole `bin/` folder before any edit:
  six test files failed (`bin-unit-before.log`),
  three of them on this round's subject.
- `test:unit` over the whole `bin/` folder after the edits:
  exit 1,
  on the four files below and on no other,
  in `bin-unit-after.log`.
  The two files this round fixed no longer appear there.
- `test:unit` over the planted-controls family and the repair library's control:
  red on this round's file and on the repair library's,
  as `red-family-before.log` and `red-repair-library-before.log` record.
- the same family after the edits,
  with `bin/every-unit-test-file-of-bin-names-its-suite.unit.test.ts` beside it:
  **exit 0**,
  25 `[PASS]` lines,
  no `[FAIL]`,
  in `keep/green-family-after.log`.
- `lint:types`:
  **exit 0** (`keep/lint-types-after.log`).
- `lint:oxlint:paths` over the seven files this round touched:
  **exit 0**,
  `Found 0 warnings and 0 errors.` on 7 files,
  in `keep/lint-oxlint-after.log`.
- `node` on each of the nine `native-planted-controls*` files,
  on `bin/native-planted-parallel.unit.test.ts`,
  on the repair library's control,
  and on `bin/every-unit-test-file-of-bin-names-its-suite.unit.test.ts`:
  eleven `PASS` lines and no `FAIL`,
  in `keep/node-direct-after.log`.

## What is still red in `bin/`, and who must take it

`test:unit` over every `bin/*.unit.test.ts` file still fails on four files this round did not mend.
Each fails for a cause of its own,
as `bin-unit-before.log` records:

- `bin/native-move-every-source-folder.unit.test.ts`:
  `PlacementDataError: the source folder 'testing' is not in this crate`,
  because the test-folders library's lift took `src/testing/` into `package/disposable-test-folders/core-rust`.
  Naming only the folder that still stands is not enough.
  `worktree_copying` then refuses with a row of the planning data that places nothing,
  which is the next item's cause.
- `bin/the-movers-checks-refuse-nothing-in-this-repositorys-own-planning-data.unit.test.ts`:
  three refusals of that same kind,
  the rows of the planning data that place nothing in this tree.
- `bin/native-pass-one.unit.test.ts`:
  its top-level body throws before any test is named,
  with `RustModuleFileError: no file the crate's declarations read declares a module named "repo_read_query"`.
  The table names modules of a campaign measured 2026-11-02.
  The split renamed them.
  Repairing it means deciding each module's name today,
  and re-reading the killers it lists,
  which no file records yet.
- `bin/native-source-file-move.unit.test.ts`:
  `expected false to equal true` over a fixture's `src/native/third_folder/uses/testing` link.

Two more open items stand from this round's own subject:

- no mutation campaign runs over the five lifted packages,
  so the three guards above are scored by no campaign;
- `package/git-policy/cli.fuzz/bin/planted-table.ts` still names `module: 'process_start'` under the wrapper crate,
  and that file left with the program watch library.
  That package reads a plant by the module's file name (`bin/source-file-of-module.ts`),
  and this crate holds no source file of that name.
  `mise run //package/git-policy/cli.fuzz:test:planted` was not run here,
  because it compiles the crate.
  It is another package's campaign,
  and this round did not edit it.
