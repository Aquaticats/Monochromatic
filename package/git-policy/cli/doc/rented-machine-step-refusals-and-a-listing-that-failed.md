# Rented-machine steps say why, and a listing that failed is not read as no machine

Unapproved and non-final:
the owner declares completion.
The round for issue 6829,
written while the work ran;
every section names what it rests on.

Repo state this work rests on:
`main` at `cc19601bc4`,
merged into the branch three times,
as `5a416fd8f8`,
then `fb9a10393d`,
then `09702309e2`,
on top of the worktree's own commits `3342357e92` and `a546efb7d2`,
whose first parent is the `2596e7fd4b` the run began at.

The run was ended once by a provider's server error and resumed.

## 1. Where a step's output goes, which calls share a log name, and every caller of the listing question

Rest on:
the source in this worktree,
read whole before the first edit.

### What writes a log, and to what

`package/git-policy/cli/bin/mvm-guest-step-command.ts` is the one place a step command is started,
and it offers these shapes:

- `runStepCommand`:
  the command's standard output and standard error both go to one file,
  `<logDirectory>/<log>`,
  opened with `'w'` on every call,
  so the file is exactly this call's output.
  Standard input is the null device.
  Its own doc now says the file is this call's alone.
- `runRequiredStepCommand`:
  `runStepCommand`,
  and a refusal when the status is not zero.
  Before this round that refusal named the program,
  its words and its status,
  and pointed at the log;
  it said nothing the failed command said.
- `runQuietStepCommand`:
  both streams are `/dev/null`,
  so nothing the command printed survives.
- `runVisibleStepCommand`:
  both streams are inherited,
  so the output belongs to the driver's terminal and to `<logDirectory>/<log>` (the recipe writes its own log inside that folder).
- `statusOf`:
  keeps only the exit status,
  no log.
- `captureHostCommand`:
  keeps only standard output,
  no log;
  a command that failed answers empty text.
- `answerOfHostCommand` (new this round):
  the status,
  both streams,
  whether the bound stopped it,
  and why it never ran when it never did.
- `readLog`:
  reads one log back by its path.

### Which calls share one log name, in this package

The names below are the record's.
Since `bc6ca95ab1` (2026-12-01T21:01:50-05:00),
each call names its own logs with a word of its own,
`rented-action-<action>-<token>.log` and `rented-prepare-<token>.log`
(`package/git-policy/cli.container-tests/src/remote_machine_log_names.rs`),
so a `guest-push-<log>.log` carries that word too,
and two calls of one machine share no name at all (issue 6863).

- `package/git-policy/cli.container-tests/src/remote_prepare_worktree_snapshot.rs` pushes the worktree's snapshot under `guest-push.log` (the `mvm push` step of `push_the_worktree_snapshot`).
- `bin/mvm-guest-detached-script.ts` passes `guest-push-${log}.log` **twice** in one call,
  for the step file and for the launch file (`pushIntoSharedFolder`),
  and the file's own comment says both writes share it.
  With `log` = `rented-action.log` that is the record's own name,
  `guest-push-rented-action.log.log`.
- `bin/mvm-guest-shared-folder.ts` passes `guest-shared-folder.log`,
  once per guest for the life of the process.
- `bin/mvm-guest-host-command.ts` passes whatever `host({ log })` a driver names;
  the `e2e/*-guest.ts` drivers pass `host-mvm-list.log`,
  `host-tar.log` and the like.
- Across **calls** of the same task every one of those names is the same again:
  the folder is `target/rented-machine-logs` (`default_log_dir` in
  `package/git-policy/cli.container-tests/src/remote_machine_options.rs`),
  fixed for the worktree,
  so a later call of `native:rented:*` truncates every log an earlier call wrote.
- No host log name is used by two different steps of one call except the two pushes of one detached script.

### Every caller that asks whether a machine is listed, and what it does with "not listed"

- before this round `machineIsListed` answered
  a boolean from `captureHostCommand({ command: 'mvm', args: [...backend, 'list'] })`,
  i.e. from standard output alone,
  so a listing whose command failed answered empty text and read as "not listed".
  Its one caller was `makeTheMachineWhenNoneIsListed`,
  which on "not listed" printed `git-policy rented machine: making '<name>'` and ran the guest recipe's `create`;
  `main` is the caller of that,
  and nothing else in this package called it.
  Since this round the question is `machine_listing` in
  `package/git-policy/cli.container-tests/src/remote_machine_listing.rs` (section 4).
- the doctor,
  shutdown-unmount and sanoid guest drivers' `create` steps asked the same question
  their own way until issue 6848,
  through `runGateCommand`'s `stdout` for the sanoid driver:
  each read the listing's standard output alone,
  each treated empty text as "not listed",
  and each then ran the recipe's `create`.
  **They kept the defect**:
  this round's brief kept its change to `bin/`,
  its tests and the record,
  so mending them was open work,
  and the shape `bin/` uses is what they adopted.
  Since issue 6848 each of the three asks `machine_listing` in the same module,
  and a listing that could not be read makes the step create nothing,
  refusing in the error class that driver already throws
  (`package/git-policy/cli/doc/what-a-guest-driver-does-with-a-listing-that-failed.md`).
  `package/git-policy/cli.e2e/tests/check_guest_doctor_cli_tests.rs`,
  `package/git-policy/cli.e2e/tests/check_guest_shutdown_unmount_support/case_comparison.rs`
  and `package/git-policy/cli.e2e/tests/guest_snapshot_schedule_cases/cli_create.rs`
  hold the three answers of each driver,
  against the native stand-ins under `package/git-policy/cli.e2e/src/bin/`.
- `package/git-policy/cli.container-tests/src/remote_machine_log_follow.rs`
  (`log_page_of` and `follow_guest_log`) and
  `package/git-policy/cli.container-tests/src/remote_machine_peak_memory.rs`
  (`peak_memory_of_the_machine`) also read a host command's text,
  but ask what a command printed rather than which machines are listed.

## 2. The reproduction, made before the change

Rest on:
a stand-in `mvm` of this round's own,
run under a `systemd-run --user` scope,
with no provider,
machine or network reached.
Kept whole in `keep/reproduction-before-the-change.txt`;
the script is reproduced in `keep/reproduce-6829.ts`,
and the two stand-ins are the TypeScript stand-ins of that round,
kept in that scratch folder;
the Rust controls replay the cases with a scripted runner in
`package/git-policy/cli.container-tests/tests/remote_machine_reference_cases/remote_machine_reference_support.rs`.

The stand-in's failing answers are the record's own lines,
copied out of its "Symptom" section:
the provider's line (`mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error`) on standard error,
status 1,
and `pushed ... in VM mvm-zh-r1` for the call that followed.

The two outputs,
as kept:

```text
=== reproduction 1: a push answered 500, and the log its refusal names ===
child status 0
refusal: mvm --backend ovh push zh-r1 /logs/rented-action.log.step.sh /mnt/shared/rented-action.log.step.sh exited 1; see guest-push-rented-action.log.log
the log it names: "mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error\n"
child status 0
the step was accepted
the log it names: "pushed /logs/rented-action.log.launch.sh -> /mnt/shared/rented-action.log.launch.sh in VM mvm-zh-r1\n"
the log after a later call: "pushed /logs/rented-action.log.launch.sh -> /mnt/shared/rented-action.log.launch.sh in VM mvm-zh-r1\n"
files in the log folder: ["guest-push-rented-action.log.log"]

=== reproduction 2: a listing answered 500 ===
child status 0
machineIsListed: false
git-policy rented machine: making 'zh-r1'
makeTheMachineWhenNoneIsListed: made=true
mvm calls: [ ... one push, one push, one list, one list ... ]
recipe calls: ["[...]/package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts","create","--backend","ovh","--name","zh-r1","--log-dir","[...]"]
```

The second block's `mvm calls` line is shortened here and whole in the kept file,
which names each call's words;
the recipe's path in the kept file is this worktree's own.

Restated:
the refusal said nothing the provider said,
and a later call of the same step left the log holding only that call's success line;
and a listing the provider refused was read as "no machine of that name",
after which the call ran the recipe's `create` on the machine it already had.

## 3. The shape built for the reason, and the shape not built

Rest on:
the source,
and the controls of section 5.

**Built:
the refusal repeats the last lines the failed command wrote,
and the failed call's whole output is kept beside the step's log.**
`runRequiredStepCommand` reads back the log its own call wrote,
copies it to `<logDirectory>/<log>.failed`,
and throws a `GuestDriverError` that reads

```text
mvm --backend ovh push zh-r1 ... exited 1, and the last lines it wrote are:
mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
its whole output is kept in /…/target/rented-machine-logs/guest-push-rented-action.log.log.failed, which a later call cannot write over; guest-push-rented-action.log.log holds this call's output alone, and the next call of this task opens it again
```

- The person who got the refusal reads the provider's line in the refusal itself,
  which is what the issue asks for.
- A later reader of the logs reads the same lines in a file no call that succeeds writes,
  and the refusal names that file,
  so nobody has to guess.
- A command that wrote nothing says so (`exited 1 and wrote nothing; what it wrote is kept in …`),
  which is the answer the old one-liner could not give:
  it pointed at an empty file.
- The lines repeated are `lastLines`' own ten,
  an existing helper of this package (`bin/native-release-host-control-requirements.ts`,
  used by the gate commands' refusals),
  so no new limit was invented for this.
- **What bounds those files:**
  one `.failed` file per log name,
  and the log names are the fixed set this package passes (`guest-push.log`,
  `guest-shared-folder.log`,
  `guest-push-<script log>.log`,
  and the `e2e` drivers' own names),
  so the number of them does not grow with calls.
  They live in `target/rented-machine-logs`,
  inside the git-ignored build folder (`target/` is in `.gitignore`;
  `cargo clean` removes the folder whole,
  and `git clean -X` removes what the ignore rules name),
  so nothing accumulates where nothing cleans.
  A second failure of the same step replaces the file,
  which is stated in its doc.
- Cost:
  one extra read of a host log per failed step and one small file write.
  The host logs are `mvm` and `tar` output,
  not the machine's own build log (that is streamed),
  so the read is small.

**Not built:
a log name of its own for every call** (`guest-push.<instant>.log` and the like).
What it would have given:
a complete history,
so a reader could compare two calls of one step.
What it would cost:
the refusal names a path a person cannot predict,
the number of files grows without end in a folder nothing sweeps by age (this repository has no retention rule for `target/`,
and `AGENTS.md` `SXD` only expires `~/temp`),
and a call that would have cleaned the old ones is a new deletion path in a driver whose logs are evidence.
So the shape built keeps one file per step name and answers the person in the refusal as well,
which the per-call name would not.

## 4. The listing's three answers and what each caller does

Rest on:
`package/git-policy/cli.container-tests/src/remote_machine_listing.rs`,
`package/git-policy/cli.container-tests/src/remote_machine_create.rs`,
and the controls of section 5.

`machine_listing` in `package/git-policy/cli.container-tests/src/remote_machine_listing.rs`
asks the listing through the program runner and answers one of:

- `Listed`:
  the command exited 0 and a line of its standard output begins with the machine's name.
- `NotListed`:
  the command exited 0 and no line names it.
- `Unreadable`:
  the command exited nonzero (or its bound stopped it,
  or it never ran).
  It carries the command as a person would type it (`mvm --backend ovh list`) and the last lines the command wrote,
  taken from standard error where it wrote any and from standard output otherwise;
  a silent failure is named as that (`it exited 1 and wrote nothing`,
  `it was stopped at its 120000 ms bound and wrote nothing`,
  `it never ran: …`).

`make_the_machine_when_none_is_listed` in
`package/git-policy/cli.container-tests/src/remote_machine_create.rs`
asks the machines of the round's prefix through `machines_of_the_prefix_listed`:

- when the listing could not be read it refuses with a `RentedMachineError` built by
  `refusal_of_a_listing_that_could_not_be_read`,
  which reads

  ```text
  could not read whether 'zh-r1' stands, so this call created nothing: mvm --backend ovh list failed and said:
  mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
  Run the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name.
  ```

  and **no** `create` is started;
- when its own name is listed it prints
  `git-policy rented machine: '<name>' is listed already on the <backend> backend, so this call uses it` and makes nothing;
- when another machine of the prefix stands it refuses with the sentence
  `refusal_of_a_machine_of_the_prefix_standing` in
  `package/git-policy/cli.container-tests/src/remote_machine_machines_of_a_round.rs`;
- otherwise it prints `git-policy rented machine: making '<name>' on the <backend> backend`
  and runs the recipe's `create`.

`main` waits for that call before anything else that reaches a machine,
so the whole call ends there;
the entry point prints the refusal and sets status 1.

The three `e2e` drivers of section 1 ask `machine_listing` themselves
and each throws the sentence of the `Unreadable` case above,
in the error class it already throws,
naming no `RentedMachineError` of their own.
Which sentence each throws is written in
`package/git-policy/cli/doc/what-a-guest-driver-does-with-a-listing-that-failed.md`,
its section 3.
So a listing that could not be read makes all four callers create nothing.

## 5. Controls, red and green

Rest on:
`package/git-policy/cli.container-tests/tests/guest_script_cases/step_command.rs`
and `package/git-policy/cli.container-tests/tests/remote_machine_reference_corpus.rs`,
run with `pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- <test filter>`,
and on the scripted program runner in
`package/git-policy/cli.container-tests/tests/remote_machine_reference_cases/remote_machine_reference_support.rs`
(whose stand-in answers both `mvm` and the recipe's `node`).

Each Rust case replays its subject in process through the scripted program runner in
`package/git-policy/cli.container-tests/tests/remote_machine_reference_cases/remote_machine_reference_support.rs`
or the request closure in `guest_script_cases/step_command.rs`,
so no test changes `PATH` or the environment of its own process.

Added cases:

- `runRequiredStepCommand` — "says in the refusal what the failed command wrote,
  and keeps it where a later call that succeeds cannot take it away":
  the provider's line is in the refusal,
  the log's content while that call ran is the provider's line,
  and after a later call succeeds the log holds the success line while the kept file still holds the provider's.
- `runRequiredStepCommand` — "says a command that wrote nothing wrote nothing,
  and names the file it wrote that to".
- `machineListing` — "answers listed when the listing names the machine,
  and makes nothing".
- `machineListing` — "answers not-listed when the listing was read and names another machine,
  and makes one" (the recipe's `create` is recorded,
  with the machine's name).
- `machineListing` — "refuses and names what the provider said when the listing could not be read,
  and creates nothing".
- `machineListing` — "says a listing that exited writing nothing exited writing nothing,
  and still creates nothing".
- `machineListing` — "quotes what a failed listing wrote on standard output when it wrote nothing on standard error".
- `machineListing` — "says a listing that never ran never ran,
  rather than reading it as no machine".
- `machineListing` — "ends the whole call,
  and names the provider,
  when the listing the call asks first could not be read" (this one runs `main` itself in the child).

Red runs,
each made after the green run,
by planting the old behaviour and restoring it afterwards (`AGENTS.md` `GFP`);
both outputs are kept whole:

- `keep/red-run-1-the-old-refusal-against-the-new-controls.log`:
  `runRequiredStepCommand`'s refusal put back to `… exited 1; see <log>`.
  Both `runRequiredStepCommand` cases fail:
  `expected 'mvm --backend ovh push zh-r1 /logs/re…' to include 'mvm: OVHcloud GET /v1/cloud/project/<…'` and `expected … to include 'exited 1 and wrote nothing'`.
- `keep/red-run-2-the-old-answer-only-listing-against-the-new-controls.log`:
  `machineListing`'s failed-listing branch taken out,
  so a failed listing answers `not-listed` as before.
  Five cases fail,
  among them `expected 'not-listed' to equal 'unreadable'`,
  `expected +0 to equal 1` for the call that should have refused,
  and the whole-call case,
  which with the old behaviour ran on into the preparation and ended at the case's 60 s bound (`expected -1 to equal 1`) — which is that call having reached the machine at all.
- The two "listed" and "not-listed" cases pass in both runs,
  which is right:
  they are the answers that did not change.

The green run of both files,
from the task's own output:
`[PASS] a signal that ends a driver, a step command the kernel has started and this driver has not recorded, a step that has already ended, a required step that failed` and `[PASS] answers listed … , answers not-listed …, refuses and names what the provider said …, says a listing that exited writing nothing …, quotes what a failed listing wrote …, says a listing that never ran …, ends the whole call …` .

## 6. The record's corrected lines

Rest on:
`doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md` as this branch holds it.

- Its "What does not work" line **"Reading the log the refusal names:
  a later call of the same task opens it with `'w'`,
  so it holds the later call's successful push"** is now only partly true,
  and says so:
  the refusal repeats the last lines,
  and the failed call's output is kept beside the log as `<log>.failed`,
  which a call that succeeds never writes.
  The line is kept,
  retitled "Reading the log the refusal names alone",
  because the step's own log still is what it was.
- Its workarounds are re-worded rather than removed:
  running the same call again is still what a transient 500 needs,
  and the by-hand push is still there for a person who wants to watch the push run;
  both now say what the refusal itself holds,
  so neither is the way to learn what failed.
  The line "a log a later call erases" no longer describes what a person must do,
  and no line was added to "What does not work" because nothing else became untrue.
- Its "Root cause" section keeps the cause and says what answers it today;
  its last section said the fix was not made by the round that wrote the record,
  and now names this round's page and the two changes.

## 7. Tasks run, with the suite and test names read from their output

- `mise run //package/git-policy/cli:lint:types` — green,
  no `error TS` line;
  `package/monorepo-task/core-exec`'s `tsc-filter --build` (now `tsrs-filter --build` since 2026-12-17) reports no file count (the type checker gives none without `--extendedDiagnostics`).
- `mise run //package/git-policy/cli:lint:oxlint` — `Found 0 warnings and 0 errors.` over 402 files.
- the two suites of section 5 — the suites named there pass;
  the run's failing arm is the kept red log of that section.
- `mise run //package/git-policy/cli:test:unit` over the whole package:
  the task ended 0,
  with 237 `[PASS]` lines,
  and every suite this round added a case to is among them
  (the suites are named in section 5).
  Kept whole in `keep/final-package-test-unit.log`.
- `mise run //package/git-policy/cli:lint`:
  red,
  on two tasks of the whole package,
  and both fail on code this round did not write.
  Kept whole in `keep/final-package-lint.log`.
  - `lint:sidecar-compiles` reports that the fuzz sidecar no longer compiles against the types this package publishes,
    with a pattern that does not mention a field named `forced_act_since`.
  - `lint:monochromatic-lint`,
    run with no warning allowed,
    reports findings in 3,214 files under this package
    (counted by reading the run's own JSON lines out of the kept log
    and collecting their `filename` field),
    every one of them a Rust file under `src/native/` or a page beside one,
    and none of them a file this round changed;
    most are one line-break rule in rustdoc,
    and one is a processing failure because `cargo dylint` could not build its driver.
- The repository linter over the eight files this round changed reports nothing,
  which is the check the brief asks for.
  Its whole output is `keep/repository-linter-changed-files.jsonl`,
  a file holding the scope line the run printed and no finding.

## 8. What was not verified, and why

- **No real `mvm`,
  provider or machine.**
  The brief forbids starting a guest or a machine and any `mvm` verb that creates,
  changes or destroys one,
  so every answer here comes from a stand-in,
  and the provider's line in the fixtures is copied from the record's own capture (its producer is `OvhApiError`'s constructor,
  `package/mvm/cli/src/backend/ovh/api.ts:568`,
  and the `mvm: ` prefix is `cli.ts:459`) rather than from a live 500.
- **No red run against the pre-change source tree as a whole.**
  The red runs plant the old behaviour in the new files,
  because the controls call the new names;
  the reproduction of section 2 is the one run of the code as it stood before the change.
- **The three `e2e` guest drivers** were not changed and were not run (they need a guest).
- **`origin/main` was merged three times**,
  and the type check and both control files were run green after the second merge and again after the third;
  the whole-package runs are the ones from before that merge,
  so a merge that moved a module those runs covered is not covered by them.
  A later merge could still move a file these controls name.
- **No review by another vendor** was taken of this branch.

## 9. What this round chose that its brief did not decide

- **Where the listing's three answers live:**
  its own module,
  `package/git-policy/cli.container-tests/src/remote_machine_listing.rs`,
  beside `package/git-policy/cli.container-tests/src/remote_machine_create.rs`,
  which holds the create call's own refusals.
  Way not taken:
  keeping it in the driver and splitting something else;
  that would have moved code this round has no reason to touch.
- **`machineListing` replaced `machineIsListed`** rather than sitting beside it,
  because two answers to one question is what let a failed listing read as an empty one.
  Way not taken:
  a boolean plus an out-parameter;
  the type is the answer,
  and the name says which question it answers.
- **`captureHostCommand` is left as it was** (standard output alone) for its `e2e` callers,
  with its doc saying so and pointing at `answerOfHostCommand`;
  changing it would have changed three drivers this round may not edit.
- **The kept copy of a failed step's output** is one file per log name,
  `<log>.failed`.
  Way not taken:
  one file per call,
  costed in section 3.

## 10. What was not run, and why

- `native:test:container`,
  `native:check`,
  `native:clippy` and every Rust test of this package:
  this round changed no Rust,
  and a Rust gate here would compile a crate this workstation's rules send to a rented machine.
- `native:ts-checks`:
  it starts one capped scope per check and writes run records;
  the three checks were run one by one instead,
  each in its own scope,
  which is what that task does.
- `native:rented:*`:
  no machine may be started,
  so the driver's own calls were not run against a provider.
- The repository-wide `mise run lint` and `test:unit` at the root:
  the brief asks for this package's own tasks,
  and a root run would lint and test every package,
  most of which this round did not change.

## 11. Nothing of this round is left running

No process,
`systemd-run` scope,
container or guest of this round is left:
every command ran as a foreground `systemd-run --user --scope` with a `RuntimeMaxSec`,
the last one ended before this report was written,
and `ps` holds no process whose command names this run's folder.
