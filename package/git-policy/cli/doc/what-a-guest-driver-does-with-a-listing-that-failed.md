# What a guest driver does with a listing that failed

Unapproved and non-final:
the owner declares completion.
The round for issue 6848,
written while the work ran.
Every section names what it rests on.

Repo state this work rests on:
`main` at `65f68006a3`,
merged into the branch as a fast-forward at `2026-12-01T13:49:56-05:00`,
before the first edit.
`main` moved three times while the round ran.
It was merged again at `fcec072cb9`,
as `39cb5e03cd`,
which brought the landing's carried stat data into places this round does not touch.
And again at `6e64349b20`,
as `a79eba230a`,
which brought a troubleshooting record of another round.
And once more at `ac58655b1b`,
as `7f56a65ed8`,
which brought the merge second pass's worktree watch and the subvolume carry's lock record.
No merge moved a file this round wrote or mended.

## 1. What each driver did with a failed listing on `main`, from the source

Rest on:
`package/git-policy/cli/bin/mvm-guest-step-command.ts`,
`package/git-policy/cli.container-tests/src/guest_options_listing.rs`,
`package/git-policy/cli/bin/native-gate-run.ts`,
and the three drivers as `main` held them.

- `bin/mvm-guest-step-command.ts`'s `captureHostCommand` answers `answerOfHostCommand(...).stdout` and nothing else.
  So a listing whose command failed and one that printed nothing both answer empty text.
  Its own doc says so:
  "empty when it could not run".
- `holds_guest_name` in `package/git-policy/cli.container-tests/src/guest_options_listing.rs`
  walks the text's lines.
  It answers whether one of them,
  after leading whitespace,
  begins with the name.
  Empty text names no line,
  so it answers `false`.
- `e2e/doctor-zfs-route-guest.ts`'s `create` asked the listing with `captureHostCommand`.
  It handed the text to `holdsGuestName`,
  and threw a plain `Error` only when a line named the guest.
  Every other answer ran the ZFS recipe's `create` step.
- `e2e/shutdown-unmount-guest.ts`'s `create` asked it the same way.
  It threw a `GuestDriverError` in that same case.
- `e2e/sanoid-coverage-guest.ts`'s `create` asked it with `runGateCommand`'s `stdout`.
  That is the same text without the status.
  It threw a `GuestDriverError` in that same case.

So on `main` all three read a listing the provider refused as "no guest of that name".
Each then asked the recipe for a guest that may already have stood.
The error class each throws for a name the listing holds is part of its shipped behaviour:
a plain `Error` in the doctor driver,
and a `GuestDriverError` in the other two.
This round keeps each of them.

## 2. The controls, red on `main` and then green

Rest on:
`package/git-policy/cli.e2e/tests/check_guest_doctor_cli_tests.rs`,
`package/git-policy/cli.e2e/tests/check_guest_shutdown_unmount_support/case_comparison.rs`
and `package/git-policy/cli.e2e/tests/guest_snapshot_schedule_cases/cli_create.rs`,
run with `pants --no-pantsd run //package/git-policy/cli.e2e:test.selected -- <test filter>`,
and on the native stand-ins `check_guest_doctor_stand_in.rs`,
`check_guest_shutdown_unmount_fixture_stand_in.rs` and `check_guest_snapshot_schedule_stand_in.rs`
under `package/git-policy/cli.e2e/src/bin/`.
That stand-in answers both the `mvm` name and the recipe's `node` name.

Each driver has three cases:

- a listing the provider refused:
  status 1,
  with the provider's line on standard error;
- a listing that names this call's guest;
- a listing that was read and names another guest.

Red first,
committed as `fb92961949` with the drivers as `main` wrote them.
The run holds three `[FAIL]` lines.
There is one per driver,
and every one of them is the same assertion:

```text
[error] [doctor-zfs-route-guest.ts] [refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing] [FAIL] (655ms) AssertionError: expected +0 to equal 1  @guest-drivers-ask-whether-their-guest-is-listed.unit.test.ts:254 expect(run.status,).toBe(1,)
[error] [sanoid-coverage-guest.ts] [refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing] [FAIL] (662ms) AssertionError: expected +0 to equal 1
[error] [shutdown-unmount-guest.ts] [refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing] [FAIL] (742ms) AssertionError: expected +0 to equal 1
[error] [FAIL] (746ms) AggregateError: 3 children failed in suite "(root)"
```

Kept whole in `keep/red-run-1-the-three-drivers-against-their-main-code.log`,
in this run's scratch folder,
which expires.
Each driver ended at status zero.
Each had asked the recipe's `create`.
That is the defect:
a failed listing was read as no guest of that name.
The six cases of the two unchanged answers passed in that same run.

Green after the change,
kept whole in `keep/green-run-1-the-three-drivers-with-the-change.log`:

```text
[info] [doctor-zfs-route-guest.ts] [PASS] refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing, refuses a name the listing already holds, and creates nothing, asks the recipe for the guest when the listing was read and names another guest (738ms)
[info] [shutdown-unmount-guest.ts] [PASS] refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing, refuses a name the listing already holds, and creates nothing, asks the recipe for the guest when the listing was read and names another guest (736ms)
[info] [sanoid-coverage-guest.ts] [PASS] refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing, refuses a name the listing already holds, and creates nothing, asks the recipe for the guest when the listing was read and names another guest (738ms)
```

The file holds nine cases:
three drivers,
each with its three answers.
The red run's three failing cases and six passing ones are read from those lines.
The green run passes all nine.

### How a case reached each driver's `create` without a machine

`create` is the first step of all three drivers.
It reaches two commands:
the backend's listing,
and,
when the listing was read and names none of that name,
the ZFS recipe's own `create`.
A case starts the driver's own file as a child,
as a person starts it.
The child's words are `create`,
`--name` and `--log-dir`,
and the stand-in `mvm`'s folder comes first on that child's `PATH`.

- The stand-in `mvm` answers the listing from the fixture's answers file.
  So no provider is reached,
  no network is reached,
  and no machine is reached.
- The recipe's `create` is started as `node <the recipe's file> create ...`.
  The same fixture writes a stand-in `node` that records the words it was given and ends zero.
  So a case reads whether a driver asked for a guest,
  and no recipe of this package runs.

This is the way the round on issue 6829 drove `bin/`:
the same fixture,
and the same folder of stand-in programs first on `PATH`.

## 3. What each driver asks through now, and its error as printed

Rest on:
the three drivers as this branch holds them,
`package/git-policy/cli.container-tests/src/remote_machine_listing.rs`,
`package/git-policy/cli.container-tests/src/remote_machine_create.rs`,
and `keep/the-three-errors-as-printed.txt`.
That file is a run of each driver against the same stand-in.

All three drivers now call `machine_listing` in
`package/git-policy/cli.container-tests/src/remote_machine_listing.rs`.
They read its three answers,
which is the one question `bin/` asks:

- `listed`:
  the driver throws the sentence it threw before,
  `a guest named <name> is already listed; name another with --name`,
  in its own error class;
- `not-listed`:
  the driver runs the recipe's `create`,
  as it did before;
- `unreadable`:
  the driver throws the refusal in its own error class,
  and creates nothing.

The refusal is one sentence for all four callers.
It is `refusal_of_a_listing_that_could_not_be_read` in
`package/git-policy/cli.container-tests/src/remote_machine_listing.rs`.
`make_the_machine_when_none_is_listed` in
`package/git-policy/cli.container-tests/src/remote_machine_create.rs`
builds its own refusal with the same function.
So the words `bin/` prints did not change,
and `replays_every_committed_machine_controls_case` in
`package/git-policy/cli.container-tests/tests/remote_machine_reference_corpus.rs`
passes with that sentence still held.

Here is each error as printed,
with a guest named `zh-r1`,
and the provider's answer the record of issue 6829 captured:

```text
$ pants --no-pantsd run //package/git-policy/cli:e2e.doctor-zfs-route -- create --name zh-r1 --log-dir <logs>
Error: could not read whether 'zh-r1' stands, so this call created nothing: mvm --backend ovh list failed and said:
mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
Run the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name.
```

```text
$ pants --no-pantsd run //package/git-policy/cli:e2e.shutdown-unmount -- create --name zh-r1 --log-dir <logs>
GuestDriverError: could not read whether 'zh-r1' stands, so this call created nothing: mvm --backend ovh list failed and said:
mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
Run the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name.
```

```text
$ pants --no-pantsd run //package/git-policy/cli:e2e.sanoid-coverage -- create --name zh-r1 --log-dir <logs>
GuestDriverError: could not read whether 'zh-r1' stands, so this call created nothing: mvm --backend ovh list failed and said:
mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
Run the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name.
```

Each ended with status 1,
and asked the recipe for nothing.
The same run read no recipe call for any of the three.

## 4. The controls for the listed and the not-listed cases

Rest on:
the same file and the same runs as section 2.

Both answers do what they did,
and each is held:

- the listed case ended at status 1,
  with the sentence a person read before the change,
  which is `a guest named zh-r1 is already listed; name another with --name`,
  and with no recipe call;
- the not-listed case ended at status zero,
  with nothing on either stream,
  and with one recipe call whose words hold `create` and `zh-r1`.

Both passed in the red run and in the green run.
That is what an unchanged answer looks like.

## 5. The search for any other caller that hands a command's standard output to the name check

Rest on:
three searches of the Rust tree today.

Pattern 1 is the name check itself:

```sh
rg -n "holds_guest_name" package/git-policy --glob '*.rs'
```

It finds one production call,
inside `machine_listing` in
`package/git-policy/cli.container-tests/src/remote_machine_listing.rs`,
whose definition is in `package/git-policy/cli.container-tests/src/guest_options_listing.rs`.
It finds no other caller:
no driver and no other module asks the name check any more.

Pattern 2 is the answer-only shape that reads a command that failed as one that printed nothing:

```sh
rg -n "capture_host_command\(" package/git-policy --glob '*.rs'
```

It finds no production caller outside its definition in
`package/git-policy/cli.container-tests/src/guest_execution_step_commands.rs`.
Three readers ask a machine through the program runner instead,
and each was read whole:

- `package/git-policy/cli.container-tests/src/remote_machine_peak_memory.rs` reads the machine's own memory samples;
- `read_machine_file` in `package/git-policy/cli.container-tests/src/remote_verdict_run.rs` reads one file inside the machine;
- `package/git-policy/cli.container-tests/src/remote_machine_log_follow.rs` reads the pages of a log the machine writes.

None of them asks whether a machine is listed,
so none of them can read a failed listing as no machine.

Pattern 3 is the callers of the one question,
so that no caller was missed:

```sh
rg -n "machine_listing\(" package/git-policy --glob '*.rs'
```

It finds the three drivers that create a guest:
`run_check_guest_doctor_create_step` in `package/git-policy/cli.e2e/src/check_guest_doctor_steps.rs`,
`create` in `package/git-policy/cli.e2e/src/check_guest_shutdown_unmount_driver.rs`,
and `run_check_guest_snapshot_schedule_create_step` in
`package/git-policy/cli.e2e/src/check_guest_snapshot_schedule_create_step.rs`.
`make_the_machine_when_none_is_listed` in
`package/git-policy/cli.container-tests/src/remote_machine_create.rs`
asks the prefix listing through `machines_of_the_prefix_listed` instead,
and refuses with the same sentence when that listing could not be read.

## 6. The record's corrected lines

Rest on:
`package/git-policy/cli/doc/rented-machine-step-refusals-and-a-listing-that-failed.md` as this branch holds it.

That page is the record of the round on issue 6829,
and it keeps its history.
Two of its lines said the three drivers were left as they were.
Both now say what is true after this change.

Its section is `Every caller that asks whether a machine is listed, and what it does with "not listed"`.
Its bullet ended with "**They keep the defect**",
and with the sentence that mending them was open work.
That bullet now says the drivers asked their own way until issue 6848,
and that they kept the defect.
It says each asks `machine_listing` since,
and it names the control that holds their three answers.

Its section "The listing's three answers and what each caller does"
ended by calling the three drivers "the same question asked another way",
left open.
It now says they ask the same question,
and that a listing that could not be read makes all four callers create nothing.

Two lines of its section 1 describe `captureHostCommand`'s `e2e` callers as they were.
They are kept as history:
they describe `main` at that round,
which is what a record of a round says.

## 7. Tasks run, with the suite and test names read from their output

Rest on:
every `keep/` log named here,
and on the task names of `package/git-policy/cli/mise.toml`.
Every run was a foreground `systemd-run --user --scope`,
with `--slice=agent-work.slice`,
`--expand-environment=no`,
and its own `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight` and `RuntimeMaxSec`.

- `mise run //package/git-policy/cli:test:unit` over the three-driver control (now
  `package/git-policy/cli.e2e/tests/check_guest_doctor_cli_tests.rs`):
  red first,
  with the three failures of section 2,
  kept in `keep/red-run-1-the-three-drivers-against-their-main-code.log`.
  Green after the change,
  in `keep/green-run-1-the-three-drivers-with-the-change.log`,
  whose suites are the doctor,
  shutdown-unmount and sanoid guest drivers' controls.
  Green again on the first merged tree,
  with the two files beside it,
  in `keep/green-run-3-the-three-files-after-the-merge-of-main.log`.
- `mise run //package/git-policy/cli:test:unit` over the rented-machine and step-command controls
  (now `package/git-policy/cli.container-tests/tests/remote_machine_reference_corpus.rs`
  and `package/git-policy/cli.container-tests/tests/guest_script_cases/step_command.rs`):
  green,
  in `keep/green-run-2-the-rented-machine-and-step-command-suites.log`.
  Its sixteen `[PASS]` lines hold `[machineListing]`'s seven cases,
  `[main]`'s refusal case,
  and `[mvm-guest-step-command]`'s four,
  so the words `bin/` prints are held by their own controls.
- `mise run //package/git-policy/cli:test:unit` over the whole package:
  red on one control of another module,
  kept in `keep/whole-package-unit-after-the-merge.log`.
  The finding was this round's:
  `[the code under e2e/] [takes its backend from the one module and never spells one at a call site of its own]`
  refused the new file for spelling the backend variable in a doc comment.
  After the mend,
  `keep/green-run-4-the-backend-guard-and-the-three-drivers-after-the-mend.log` holds that control passing.
  The whole package's suite ran green on the final tree,
  with 243 `[PASS]` lines and no `[FAIL]` line,
  in `keep/whole-package-unit-final-after-the-third-merge.log`.
  The same suite ran green after the second merge,
  with the same figures,
  in `keep/whole-package-unit-final.log`.
- `mise run //package/git-policy/cli:lint:types`:
  green,
  in `keep/lint-types-1.log`,
  `keep/lint-types-final.log`,
  and `keep/lint-types-final-after-the-third-merge.log`.
  The task prints only the build info's path,
  because the type checker counts no file without `--extendedDiagnostics`.
- `mise run //package/git-policy/cli:lint:oxlint:paths` over the six TypeScript files this round changed:
  red on one warning of this round's,
  the `import-per-line` shape of a two-name import,
  kept in `keep/lint-oxlint-changed-files-1.log`.
  Green after the mend,
  `Found 0 warnings and 0 errors.` over 6 files,
  in `keep/lint-oxlint-changed-files-2.log`.
- `mise run //package/git-policy/cli:lint:oxlint` over the whole package:
  green,
  `Found 0 warnings and 0 errors.` over 417 files,
  in `keep/lint-oxlint-final.log`,
  and `keep/lint-oxlint-final-after-the-third-merge.log`.
- the repository linter from the worktree's top over all eight files this round changed:
  green and silent,
  in `keep/repository-linter-final-state-of-the-eight-files.txt`.
  Its earlier runs on the two records are kept too:
  `keep/repository-linter-docs-3.txt`,
  `-4` and `-5`,
  because the first two found the semantic line breaks this package's records must have.
- `pandoc --from=gfm --to=html5` rendered both Markdown files this round changed,
  and both were read.

## 8. What a running round would see differently

Rest on:
the three drivers' source as this branch holds them,
and `keep/the-three-errors-as-printed.txt`.

- The drivers' arguments are unchanged,
  and every line they print on the listed and the not-listed paths is unchanged.
- A listing that could not be read now ends the step at status 1 with the refusal of section 3.
  Before this change the step went on to the recipe's `create`,
  so a round that saw the recipe's own lines saw those lines instead.
- The `mvm` calls are the same ones:
  one listing per `create` as before.
- No log file appears or disappears:
  the listing is asked through the program runner,
  which writes no log.
- The listing keeps its own bound,
  which is `HOST_COMMAND_TIMEOUT_MS`,
  as before.

A round that runs these three drivers against a provider that answers is unaffected.

## 9. Which commit of `main` this work rests on

Rest on:
`git log` of this branch.

The round began at `65f68006a3`,
which the branch took as a fast-forward.
Three merges of `main` followed,
`fcec072cb9` as `39cb5e03cd`,
`6e64349b20` as `a79eba230a`,
and `ac58655b1b` as `7f56a65ed8`.
The whole package's unit suite,
the type check,
the package's oxlint and the repository linter ran green on the tree after the third of those.
No merge touched a file this round wrote.

## 10. What was not verified, and why

Rest on:
the rules this round ran under.

- No real `mvm` was reached,
nor a provider,
nor a machine.
  The round may start no guest and no machine,
  so every answer comes from the stand-in `mvm`.
  The provider's line in the fixtures is copied from the record of issue 6829,
  whose producer is `OvhApiError`'s constructor
  (`package/mvm/cli/src/backend/ovh/api.ts:568`),
  and not from a live 500.
- The three drivers' other steps were not run:
  `prepare`,
  `build`,
  `arm`,
  `run` and `destroy` each reach a guest.
- The recipe's own `create` never ran in any case.
  The stand-in `node` answers it,
  so what a driver does after that step is unchanged and unproven here.
- No review by another model vendor was taken of this branch.
- The crate's Rust was not built,
  was not checked,
  and was not tested:
  this round changed no Rust,
  and this workstation's rules send a crate build to a rented machine.

## 11. What this round chose that its brief did not decide

Rest on:
the source and the report above.

### One refusal sentence for four callers

`refusalOfAListingThatCouldNotBeRead` lives beside the question it refuses for,
and both `bin/` and the three drivers read it.
So the words `bin/` prints stayed exactly as they were,
and there is one spelling to keep true.
Way not taken:
a sentence in each driver,
which is four spellings that a later round would have to keep in step,
and which would have let the drivers' words drift from the wrapper's.

### Each driver keeps its own error class

The refusal is thrown as a plain `Error` in the doctor driver,
and as a `GuestDriverError` in the other two.
Way not taken:
`RentedMachineError` everywhere,
which would change a contract every caller of these three drivers already reads.

### `captureHostCommand` is left as it is

Three callers still read a machine's samples,
a file inside the machine,
and the pages of a log.
Its own doc already points at `answerOfHostCommand`.
Way not taken:
deleting it,
which would touch three modules this task does not need to change.

### The new control starts each driver's file as a child

Importing a driver would run its own top-level `await step(chosen)`.
Way not taken:
exporting `create` from each driver for the test,
which widens the surface of three scripts to make a control easier.

## 12. What was not run, and why

Rest on:
the round's brief and the package's guide.

- Every Rust task of this package:
  `native:check`,
  `native:clippy`,
  `native:test:host`,
  `native:test:container` and the gate.
  This round changed no Rust,
  and a crate build here belongs on a rented machine.
- `native:rented:*`:
  the round may start no machine.
- the `e2e:*` guest tasks:
  the round may start no guest.
- the repository's root `mise run lint` and `mise run test:unit`:
  they reach every package,
  and this round changed one.

## 13. Nothing of this round is left running

Rest on:
`ps` and `systemctl --user --no-ask-password list-units`.

Every command ran as a foreground `systemd-run --user --scope` with a `RuntimeMaxSec`,
and the last one ended before this report was written.
`ps` holds no process whose command names this run's folder or this worktree,
but the launcher's own driver processes.
`systemctl --user list-units --type=scope` holds no scope of this round's:
the failed scopes it lists name other rounds' folders and commands.
No container and no guest of this round was ever started.
