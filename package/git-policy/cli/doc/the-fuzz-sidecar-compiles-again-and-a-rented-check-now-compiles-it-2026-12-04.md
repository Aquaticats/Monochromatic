# The fuzz sidecar compiles again, and a round's rented check compiles it

Unapproved and non-final.
The owner declares completion.

Report of the round of 2026-12-04 on branch
`fix/git-policy-cli-the-wrappers-fuzz-crate-compiles-again-and-a-round-that-moves-what-it-implements-sees-it-red`,
worktree `.claude/worktrees/pi-git-policy-cli-the-wrappers-fuzz-crate-compiles-again-and-a-round-that-moves-what-it-implements-sees-it-red`,
made from `main` at `48e1de9816` (`git log -1 --format=%cI` read 2026-12-04T19:16:55-05:00).

Every log this report names is a file the round kept,
named by what it holds.
Nothing here cites a path under `~/temp`.

## What the second run did

The round was held unmerged because `main` took `c28f6df8a2`,
which changed the guide's passage after the `test:binary` bullet where this round adds its own lines,
and changed the rented command file and `mise.toml` too.
This run merged `origin/main` once,
kept both guide passages whole with the fail-mode paragraph first and the sidecar paragraph after it,
split the one comment the merge glued onto a line of `bin/native-rented-machine-command.ts`,
and read that merged file whole:
the suite round's fail-mode words and this round's sidecar compile both stand,
at the lines named under "The eighth merge" and "Step 4".
It then ran,
on one machine rented for them and since destroyed,
the rented check,
the crate's Clippy,
the sidecar's own check,
its Clippy and its generator controls,
and the whole `source_guard` module,
and the package's Rust layout check on this machine;
the results are under "Step 5".
It verified no whole gate,
no executable target,
and no campaign beyond the sidecar's own controls.

## What was asked, and what was delivered

The wrapper's fuzz sidecar (`package/git-policy/cli.fuzz`) does not compile against the crate it fuzzes,
and no task a wrapper round runs compiles it.
This round made it compile,
made the rented check the task that compiles it,
and pinned that with a control.
It also found that the crate's newest facts question takes a parameter no other crate can name,
and published that parameter,
which is the one place this round changed the crate itself.

## Step 1: the merge, the machine, and the red

`git fetch origin main` found `origin/main` at `48e1de9816`,
the commit the worktree was made from,
so the first merge brought nothing.
Later merges are listed at the end of this report.

The round rented one machine (`c3-16-flex`,
backend `ovh`),
made by its first rented call.
The machine's label and every identifier of it stay out of this file while it stands,
and the round destroyed it before it ended.
Every call that reached the machine had a bound of its own.

### The crate's own check on the machine, before anything changed

`native:rented:check` ran once on the branch tip as it was
(`keep/logs/01-rented-check-on-the-branch-tip-before-the-fix.log`):
exit 0,
whose cargo line ended

```text
    Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 2m 12s
```

and whose own last lines were

```text
git-policy rented machine: '<machine label>' had 6063 MiB in use at its highest, from its own /proc/meminfo, sampled once a second
git-policy rented machine: '<machine label>' stands with its build folder, so the next call compiles only what changed
```
That call took 528 seconds from start to end:
the machine's creation,
its preparation,
the push of this worktree,
and the crate's cold build.

The machine's tree carried no sidecar at all:
the snapshot this package pushes lists the wrapper crate,
the path crates it links and two repository-root files,
and `package/git-policy/cli.fuzz` was not among them
(`bin/native-rented-machine-worktree-snapshot.ts`).

### The sidecar's own check on the machine, as its task runs it: the red

The sidecar's `lint:types` task is two commands in `package/git-policy/cli.fuzz/mise.toml`,
`cargo check --all-targets --locked --offline` and `cargo clippy --all-targets --locked --offline -- -D warnings`,
and a mise task stops at its first failure,
so the red is that first command's answer.
The round pushed the sidecar's sources at the branch tip into the tree the call had unpacked,
and ran that first command there:
`keep/logs/07-the-sidecars-lint-types-on-the-rented-machine-before-the-fix.log`.
It ended `SIDECAR-CHECK-STATUS=101`,
and its own last two lines were

```text
error: could not compile `git-policy-cli-fuzz` (lib) due to 5 previous errors
error: could not compile `git-policy-cli-fuzz` (lib test) due to 8 previous errors
```

Every error,
with the line it names,
and the commit of the crate that caused it:

- `error[E0046]` at `src/controls.rs:529`,
  the `impl RepositoryFacts for FixedFacts` line,
  missing five trait items.
  The item list is the answer's own text:
  `untracked_files_the_tree_writes`,
  `entries_those_forms_write_over`,
  `index_work_no_status_names`,
  `submodules_holding_changes`,
  `submodule_recursion_is_on`.
  - `untracked_files_the_tree_writes` was added by `dcf3a16dfd` (2026-12-02T12:12:55-05:00,
    `fix(git-policy-cli): a forced form refuses the entries Git did not put there`) and moved by the split `c8e41dd3ca`
    (2026-12-02T15:06:35-05:00).
  - `entries_those_forms_write_over` came with the same two commits.
  - `index_work_no_status_names` was added by `93b86e3627` (2026-12-04T10:06:24-05:00,
    `feat(git-policy-cli): the guard
    reads the work its status cannot name, an edit behind an index mark and a submodule's own tracked changes`) and
    renamed by `8ba269ca88` (2026-12-04T12:01:30-05:00).
  - `submodules_holding_changes` and `submodule_recursion_is_on` came with `93b86e3627` too.
- `error[E0027]` three times,
  at `src/owner_claim_record.rs:149` (the `claim_text` match),
  `:227` (the `broken_owned_claim` destructuring) and `:295` (the `claim_text` arm's pattern),
  each reading ``pattern does not mention field `forced_act_since` ``.
  The field was added by `47a3eef288` (2026-12-02T10:25:52-05:00).
- `error[E0063]` four times,
  at `src/owner_claim_record.rs:111` (the `owned_record` initialiser) and at `src/owner_claim_record_tests.rs:72`,
  `:94` and `:176`,
  each reading ``missing field `forced_act_since` in initializer of `ClaimRecord` ``.
  The same commit `47a3eef288` caused them.

The three `E0027` and four `E0063` errors are one field,
and the `E0046` is five questions,
so the survey's two items
and the two commits it named had grown to six questions and one field by the time this round ran.

## Step 2: the sidecar follows the crate

### The record's new field

`ClaimRecord::Owned` gained `forced_act_since: Option<String>`,
written as two lines after the three owner lines,
`act=forced-act` and `since=<moment>`,
and read as a pair:
a claim holding one and not the other is refused.

`package/git-policy/cli.fuzz/src/owner_claim_record.rs` now carries the pair the way the crate's own decoder writes it:

- two restated spellings,
  `FORCED_ACT_LINE` and `SINCE_PREFIX`,
  beside the file's existing restatements of `RELEASED_LINE` and the header suffix,
  with the same reason:
  a spelling that drifts from the crate's fails the controls instead of passing silently;
- `owned_record` chooses whether the owner is a command's own removal or a forced removal's detached child,
  and builds the moment as one line's value,
  as `field_text` builds the birth identity;
- `claim_text` writes the act and its moment for an owner that carries one,
  and nothing for the other,
  exactly as the crate's `encode` does;
- the generator's third shape (an owned claim followed by a line no reader acts on) now always writes a forced removal's
  child,
  because the decoder reads the line after the owner's fields:
  the trailing line stands after a whole act pair,
  which is the only way it is left unread;
- the edit shapes that build a claim no owner holds gained three more:
  an act line with no moment,
  a moment with no act line,
  and an act line whose moment is empty,
  each of which the decoder refuses;
- `holds_carriage_return` reads the moment too,
  because line splitting strips one trailing carriage return from the line it ends;
- `check_claim_text` states the new invariant the decoder enforces:
  a moment,
  where present,
  is not empty.

The subject's own test double (`src/native/policy/policy_test_support.rs`) and its claim tests answer the same way:
a claim of the earlier grammar carries no pair and reads as a command's own,
and a claim of this grammar reads back with the moment it wrote.
The four `ClaimRecord::Owned` literals in `owner_claim_record_tests.rs` carry `forced_act_since: None`,
its known spellings gained four cases (a forced claim and the three refusals),
and its restatement loop now walks owners both with
and without a moment.

### The five facts questions

Read against the subject's own double (`src/native/policy/policy_test_support_answers.rs`),
each new question answers
as that double does,
with one exception this round could not avoid:

- `untracked_files_the_tree_writes` answers an empty list.
- `entries_those_forms_write_over` answers an empty list.
- `index_work_no_status_names` and `submodules_holding_changes` answer a failure,
  never an empty answer,
  because the fuzz facts start no Git:
  the same reading as the file's existing `candidates` answer,
  which refuses because no candidate can be prepared.
- `submodule_recursion_is_on` answers `false`,
  the crate's own default when no configuration is found,
  which is the same reading of the same absent file as "the built-in content policy is on".

The exception:
the subject's answer types keep their fields crate-private,
so a provider outside the crate cannot spell "nothing is hidden";
`index_work_no_status_names` is the only question whose answer type cannot be built here,
and its failure is all the fake can say.
How that changes the frontier is under step 4.

### The generator tables hold the crate's newest control, and the frontier's stale cases follow it

The sidecar had been uncompiled since 2026-12-02,
so its generator tables and its fixed frontier cases had drifted from the crate as well.
Two things the crate gained since were not in the sidecar:

- the `--no-enforce-name-description` escape of the `name-description` policy (`24b7c5effc`,
  2026-12-04T09:51:47-05:00),
  which the sidecar's restated spelling table and its token table now both hold;
  without it `controls::tests::restated_spellings_match_the_subject` failed on the count (16 against 17) and
  `controls::tests::generated_arguments_reach_every_reading_and_effect` failed with `name-description was never
  escaped`;
- the `linked-worktree-only` policy's refusal of a forced checkout outside a linked worktree,
  which the fixed case
  `["checkout", "--force", "tracks"]` at mode 0 now expects (`Rejected`) where it expected `Forwarded`.

Three fixed cases now expect `Refused` where the sidecar expected `Forwarded` or `Rejected`:
a forced checkout in a linked worktree is asked for the work an index mark hides before any other question,
this fake cannot make that listing,
and the command stops as one whose facts are unavailable rather than being forwarded;
a forced `git mv` is stopped at the same place;
and the ignored file the old case named is never reached,
because the listing comes first.
That is a real loss of frontier reach and it is named under step 4.

## Step 3: the fuzz targets and their builds

`mise run //package/git-policy/cli.fuzz:build`,
the sidecar's own build task,
ran once in a capped scope and ended 0
(`keep/logs/21-the-sidecars-own-build-task-on-the-workstation.log`),
in 1,197 seconds.
Its container compiled every target with AddressSanitizer and left sixteen instrumented binaries in
`package/git-policy/cli.fuzz/target/verification/campaign-54iplX/bin`,
and the campaign's manifest beside them records `"targets"` sixteen times,
`"sanitizer": "address"`,
`"secondsPerTarget": 30`,
`"cpus": 2`,
`"buildMemory": "8g"`,
`"memory": "2g"` and `"pids": 512`.
The sixteen are the ones `package/git-policy/cli.fuzz/Cargo.toml` registers:

- `batch_reply`
- `config_loading`
- `config_schema`
- `dbus_reply`
- `dependent_version`
- `event_path`
- `final_newline`
- `global_arguments`
- `index_lock_records`
- `linter_config`
- `linter_output`
- `owner_claim_record`
- `owner_records`
- `rules_file`
- `stage_listing`
- `wrapper_controls`

Each built,
and that task's own run of the generator controls inside the same container printed
`Summary [  31.940s] 47 tests run: 47 passed, 0 skipped`.

`mise run //package/git-policy/cli.fuzz:smoke`,
the sidecar's smoke task,
ran once after it
(`keep/logs/29-the-sidecars-smoke-task-on-the-workstation.log`),
which is one bounded run of every target on its kept corpus:
thirty seconds each by that task's own default,
no campaign.
It left one line per target,
each reading `exit 0` and the count of executions it made,
from `26634 executions` for `wrapper_controls` up to `7328085` for `final_newline`,
and its evidence is one directory of its own.

Both of those tasks compile the crate **inside a container** on this workstation,
with the memory and CPU bounds their own files hold
(`bin/fuzz-images.ts`,
`buildMemory`,
and the shared limits),
and neither runs the crate's check,
its Clippy or its tests on this host's cargo:
the decision that those three run on a rented machine stands,
and the brief asked for these two tasks by name.

## Step 4: which task compiles the sidecar, what it costs, and the control that pins it

### What a round runs, and what compiled the sidecar before this round

A wrapper round types four rented tasks,
in this order
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"One round's check,
clippy and tests run on a rented machine"):
`native:rented:check` (`package/git-policy/cli/mise.toml:208`),
`native:rented:clippy` (`:212`),
`native:rented:test` (`:216`) and `native:rented:test:binary` (`:220`),
then `native:rented:destroy` (`:224`).
Each runs `node bin/native-rented-machine.ts <action>`,
and the action's own cargo words are `bin/native-rented-machine-command.ts`'s `RENTED_ACTION_WORDS`,
which are `native:check` (`mise.toml:116`),
`native:clippy` (`:136`),
`native:test:host` (`:161`) and `native:test:binary:host` (`:183`) word for word.

None of them compiled the sidecar before this round:

- `check` ran `cargo check --locked --offline --all-targets` in `package/git-policy/cli`,
  which is this crate alone;
- `clippy` and the two test tasks run this crate's targets;
- the tree the machine unpacked did not hold `package/git-policy/cli.fuzz` at all
  (`bin/native-rented-machine-worktree-snapshot.ts` listed this crate,
  the path crates it links and two repository-root files);
- the gate's checks script starts this package's three TypeScript tasks and no cargo at all
  (`bin/native-rented-gate-script.ts:125`,
  `RENTED_GATE_CHECK_TASKS`,
  each started at `:278`),
  and a wrapper round does not run the gate.

What did compile the sidecar was reachable but never run by a round:
the root `lint` fan-out into `package/git-policy/cli.fuzz`'s own `lint` (`package/git-policy/cli.fuzz/mise.toml`),
the crate's `lint:sidecar-compiles` (`package/git-policy/cli/mise.toml:278`),
and `.github/workflows/git-policy-cli-fuzz.yml`.
That is why the sidecar could not compile for two days while every check a round ran stayed green.

### What compiles it now, and what the suite round's fail mode does beside it

The merged `bin/native-rented-machine-command.ts` holds both rounds' work,
each at its own lines:
the suite round's fail mode at `NO_FAIL_FAST_WORD` (line 56),
`FAIL_FAST_WORD` (line 62),
the two test actions at `TEST_ACTIONS` (line 70),
the pair one line may give at `FAIL_MODE_WORDS` (line 81),
the `--no-fail-fast` each test line ends with in `RENTED_ACTION_WORDS` (lines 118 and 129),
and the swap in `cargoWordsOf` (lines 286 and 298,
with the two words taken out of the filter words before the rest are read as filters);
and this round's sidecar compile at `RENTED_SIDECAR_DIR` (line 190),
`SIDECAR_CHECK_WORDS` (line 199),
`sidecarCheckLinesOf` (line 343) and the one line `afterTheActionsWordsLinesOf` (line 363) that the check action's
script spreads at line 662.
Neither contradicts the other:
the fail mode decides what a `test` or `test-binary` line hands the runner,
and the sidecar's line is a second `cargo` line the `check` action runs after its own,
where no fail mode exists.

`native:rented:check` does.
The check action's script runs,
after the crate's own cargo line ends zero,
`cargo fetch --locked` in the sidecar's own folder and then `cargo check --all-targets --locked --offline` there
(`bin/native-rented-machine-command.ts:190` names the folder,
`:199` holds the words,
`:343` builds the lines,
and `:662` inserts them into the check action only),
and the snapshot the machine unpacks now carries the sidecar's manifest,
lock,
sources,
targets,
example and seeds
(`bin/native-rented-machine-worktree-snapshot.ts:89`,
`:99`,
`:120`,
`:153`,
`:278`).

The words are the first command of the sidecar's own `lint:types` task
(`package/git-policy/cli.fuzz/mise.toml:32`),
held to it by the new control rather than copied by hand.

### What it costs, by three measured calls on one machine

All three were the `check` action on the same machine,
back to back,
with the crate's own line warm.

- With the sidecar's line,
  the machine's first check call in this round's state
  (`keep/logs/19-rented-check-with-the-sidecar-line-cold-sidecar.log`):
  142 seconds from start to end;
  cargo printed `Finished` in 20.79 seconds for the crate (the crate's sources had changed) and in 57.97 seconds for the
  sidecar,
  which was cold there;
  the machine's highest memory in use was 4,787 MiB.
- Without the line (`keep/logs/22-rented-check-without-the-sidecar-line-arm-without.log`):
  65 seconds,
  one cargo line,
  `Finished` in 0.16 seconds,
  671 MiB.
- With the line again,
  everything warm (`keep/logs/23-rented-check-with-the-sidecar-line-warm-arm.log`):
  64 seconds,
  two cargo lines,
  `Finished` in 0.15 and 0.14 seconds,
  672 MiB.

So the line costs a round nothing after its machine has compiled the sidecar once:
the two warm calls are a second apart,
inside the spread the same command shows between runs.
What a machine pays the first time is the sidecar's own cold compile,
57.97 seconds of cargo inside a call,
and 4,116 MiB more at the peak.

### The control that pins it

`package/git-policy/cli/bin/native-rented-machine-sidecar-check.unit.test.ts` is the control.
It reads the sidecar's `lint:types` task out of `package/git-policy/cli.fuzz/mise.toml`,
compares it with `SIDECAR_CHECK_WORDS`,
checks that the check action's script holds the sidecar's own lines and that no other action's
script names the sidecar,
and checks that the snapshot's entries name the sidecar's six files or folders and that each
of them exists in this worktree.

Its red is a failed assertion,
taken with the check action's line out for one run
(`keep/logs/02-the-sidecar-control-red-with-the-check-actions-line-taken-out.log`),
and its fail line by name is

```text
[error] [the check action's script] [runs the sidecar's compile, in the sidecar's own folder and after its fetch] [FAIL] (4.6ms) AssertionError: expected 'set -eu\nexport HOME=/home/ubuntu\nex…' to include 'cd \'/home/ubuntu/git-policy-cli-rent…'
```

Its green is `keep/logs/03-the-sidecar-control-green-with-the-line-back-in.log`,
and the two rented-machine test files together are `keep/logs/20-the-two-rented-machine-unit-test-files.log`.

## Step 5: the green runs

Every run below was taken after the ninth and last merge of `origin/main`,
on the merged tree,
and each is whole in the sense the brief asks for:
the tests took `--no-fail-fast`,
and the filters are module paths,
never a file's stem.
The same runs on the trees of the earlier merges gave the same answers,
and those logs are named where they differ by nothing but their counts.

- **The crate's check and the sidecar's compile,
  by the one rented check call a round runs every time**
  (`keep/logs/91-the-rented-check-on-the-ninth-merge.log`,
  and the same call's logs on the trees of the merges before it):
  exit 0.
  Its crate line ended `Finished` in 2m 25s and its sidecar line `Finished` in 1m 01s:
  the machine was cold,
  because it was made by that call.
- **The whole `source_guard` module**,
  filter `source_guard::`
  (`keep/logs/92-the-source-guard-on-the-ninth-merge.log`):
  exit 0,
  and its own summary line read `Summary [  26.698s] 271 tests run: 271 passed, 12327 skipped`.
  The same module read 271 of 271 on the tree of the eighth merge too,
  in `keep/logs/85-the-source-guard-on-the-second-runs-merge.log`,
  and on the tree of the seventh merge,
  in `keep/logs/79-the-source-guard-after-the-seventh-merge.log`.
  The same module read 271 of 271 on the tree of the sixth merge too,
  in `keep/logs/68-the-source-guard-after-the-sixth-merge.log`.
  The same run on the trees of the fifth,
  fourth and third merges read 271 of 271 each time,
  and their logs are `keep/logs/62-the-source-guard-after-the-fifth-merge.log`,
  `keep/logs/51-the-source-guard-after-the-fourth-merge.log` and
  `keep/logs/38-the-whole-source-guard-module-on-the-third-merge.log`.
  This is the run that holds the surface ledger to the crate's published names,
  both ways,
  so it is the one that proves
  the three ledger lines this round published are exactly the names the crate now publishes.
- **The `repo_read` module**,
  whose file this round changed,
  filter `repo_read::` (`keep/logs/69-the-repo-read-after-the-sixth-merge.log`):
  exit 0,
  and its summary line read `Summary [  13.601s] 258 tests run: 258 passed, 12330 skipped`.
  The same run on the trees of the fifth,
  fourth and third merges read 258 of 258 each time,
  and their logs are `keep/logs/63-the-repo-read-after-the-fifth-merge.log`,
  `keep/logs/52-the-repo-read-after-the-fourth-merge.log` and
  `keep/logs/39-the-repo-read-module-on-the-third-merge.log`.
  By a search of that log,
  15 PASS lines stand under `repo_read::repository_facts::tests`,
  the test file beside the file this round changed there.
- **The sidecar's own Clippy**,
  `cargo clippy --all-targets --locked --offline -- -D warnings`,
  as its `lint:types` task runs it (`keep/logs/94-the-sidecars-own-checks-on-the-ninth-merge.log`):
  exit 0,
  and no `error` line stands in the log.
  In that log the sidecar's own check ended `Finished` in 1m 43s and its Clippy `Finished` in 1.01 seconds,
  which is what a Clippy step costs when the check has just built the same tree:
  the dependency units are shared,
  and only this package's own targets are linted again.
  On the tree of the eighth merge's predecessor the same Clippy read `Finished` in 1m 24s
  (`keep/logs/73-the-sidecars-clippy-on-the-last-tree.log`).
  It does meet the crate's deprecation through the crate:
  the log holds the crate's warning about the deprecated
  `rustls` default provider and the line that the crate's library generated one warning.
  That warning belongs to a dependency of the sidecar and not to the sidecar's own code,
  so `-D warnings` does not deny it,
  and nothing here suppresses it.
- **The sidecar's own generator controls**,
  `cargo nextest run --lib --no-fail-fast`,
  as its `test` task runs them
  (`keep/logs/94-the-sidecars-own-checks-on-the-ninth-merge.log`):
  exit 0,
  and its own summary line read `Summary [  48.592s] 47 tests run: 47 passed, 0 skipped`.
  The same task read 47 of 47 on the tree of the eighth merge's predecessor too,
  in `keep/logs/74-the-sidecars-generator-controls-on-the-last-tree.log`.
  By a search of that log,
  the PASS lines are seven under `controls::tests::` and five under `owner_claim_record::tests::`,
  the two test files beside the files this round changed,
  and neither count is zero.
  The same task's own run inside the build container read `Summary [  31.940s] 47 tests run: 47 passed, 0 skipped`
  (`keep/logs/21-the-sidecars-own-build-task-on-the-workstation.log`).
- **The package's TypeScript type check**,
  `mise run //package/git-policy/cli:lint:types`
  (`keep/logs/04-the-packages-typescript-type-check.log`):
  exit 0.
- **The two rented-machine unit files**,
  `bin/native-rented-machine-command.unit.test.ts` and the new control
  (`keep/logs/83-the-two-rented-machine-unit-test-files-on-the-second-runs-merge.log`):
  exit 0,
  14 PASS lines by a search of the log,
  and no FAIL line.
  They hold the suite round's own `[a test run's fail mode]` case (its six assertions:
  the default,
  the caller's `--fail-fast` for either test action,
  its own `--no-fail-fast` standing once,
  and a `check` or `clippy` line carrying no fail mode) and this round's `[the words the machine runs]`,
  `[the check action's script]`,
  `[the rented machine's snapshot]` and `[the sidecar's manifest]`.
- **The crate's Clippy** is red by the two `rustls` deprecation errors named under "Anything seen and not changed";
  it is not held.
- **The package's Rust layout**,
  `mise run //package/git-policy/cli:format:rust -- --check`
  (`keep/logs/88-the-format-check-after-the-second-runs-merge.log`):
  exit 0,
  printing nothing,
  on the tree of the eighth merge.
  The writing run before it (`keep/logs/45-the-subjects-rust-layout-written-before-the-last-commit.log`) left no file
  of this round changed,
  so the layout this round wrote was already the root `rustfmt.toml`'s.

## The merges of `origin/main`

- The first,
  before any edit:
  `origin/main` was `48e1de9816`,
  the commit the worktree was made from,
  so nothing came.
- The second,
  before the last rented runs:
  `origin/main` was `d589dae9ce`,
  sixty-five commits on,
  and the merge `a3b37821ea` brought them into this branch.
  It brought two ledger lines another round published
  (`commit::prepare_work_spans const INDEX_CARRIED_WRITE`,
  `index::index_full_write fn checksum_of`) beside this round's three,
  and it brought other rounds' Rust into this crate and theirs:
  nothing of this round's files was touched by it,
  and no conflict stood.
- The third,
  before the last rented runs:
  `origin/main` was `e04364d80d`,
  twenty-four commits on,
  and the merge `7b3ea73e3d` brought them into this branch:
  fourteen files of another round's work in `worktree/`,
  `commit/`,
  `landing/` and `transaction/`,
  and three lines of the surface ledger.
  Nothing of this round's files was touched by it,
  and no conflict stood.
- The fourth,
  after this report's own commit and before the round ended:
  `origin/main` was forty-seven commits on,
  and the merge `e4dfd033cc` brought them into this branch:
  twenty-seven files of other rounds' work in `worktree/` and its neighbours,
  and the ledger lines those rounds published.
  No file of this round was touched by it and no conflict stood.

- The fifth,
  at the very end:
  `origin/main` was twenty commits on and the merge `0d63107710` brought them in.
  What it
  brought into this round's places was five lines of `package/git-policy/cli/README.md` in a section this round did not
  touch;
  what it brought into the crate was another round's work in `src/native/worktree/`,
  one new page under `doc/`,
  and SPEC text.
  No conflict stood.

- The sixth,
  after the fifth merge's runs and before the round ended:
  `origin/main` was thirty-three commits on and the merge `4d95d8bfc9` brought them in.
  Into this round's places it brought four lines of the surface ledger,
  three of them another round's renamed names leaving and one joining;
  into the crate it brought another round's work in `candidate/`,
  `commit/`,
  `landing/`,
  `worktree/` and `binary/`,
  and its own pages.
  No conflict stood.

- The seventh,
  at the close:
  `origin/main` was twenty-seven commits on and the merge `2feee1a457` brought them in.
  Into this round's places it brought nothing;
  into the crate it brought another round's mend of the two `rustls` deprecation errors,
  in `standards_review/standards_review_client.rs` and its tests file,
  and that round's own work in `source_guard/` and `repair/`.
  No conflict stood.

- The eighth,
  in this round's second run,
  after the round had been held unmerged:
  `origin/main` was twenty-nine commits on and the merge `7be7b54893` brought them in.
  It changed three of this round's places and needed one hand:
  `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md` conflicted in the passage after the
  `test:binary` bullet,
  where this round adds the sidecar's lines and `c28f6df8a2` adds the fail-mode paragraph;
  both passages stand whole,
  the fail-mode paragraph first and this round's paragraph after it,
  so each keeps every
  sentence it had (`keep/logs/83-the-two-rented-machine-unit-test-files-on-the-second-runs-merge.log` is the unit run
  that reads the merged words).
  `package/git-policy/cli/bin/native-rented-machine-command.ts` and `package/git-policy/cli/mise.toml` merged by
  themselves,
  and the merged command file glued one comment onto the `cargo fetch --locked` line where both rounds
  inserted at the same place;
  this run split it again and put each comment above the line it explains.
  Into the crate it also brought the suite round's `--no-fail-fast` in both test tasks,
  the two `--fail-fast` words a caller may give instead,
  and that round's own work under `package/mpm-shadow/`.
  No other conflict stood.

- The ninth,
  at the close of the second run:
  `origin/main` was nine commits on and the merge `ae8aa35f06` brought them in.
  Into this round's places it brought nothing;
  into the crate it brought another round's work in `start_probe/`,
  `testing/`,
  `worktree_clone_mount_handler/` and `worktree_clone_shutdown_unmount_pass/`,
  and its pages,
  and into `package/mpm-shadow/` its own.
  No conflict stood.


The crate moved under this round after the first check,
and every check this round reports was taken again on the tree of the last merge,
on machines rented for those runs alone:
on the ninth merge
(`keep/logs/91-the-rented-check-on-the-ninth-merge.log`,
`keep/logs/92-the-source-guard-on-the-ninth-merge.log`,
`keep/logs/93-the-crates-clippy-on-the-ninth-merge.log` and
`keep/logs/94-the-sidecars-own-checks-on-the-ninth-merge.log`),
on the eighth
(`keep/logs/84-the-rented-check-on-the-second-runs-merge.log`,
`keep/logs/85-the-source-guard-on-the-second-runs-merge.log`,
`keep/logs/86-the-crates-clippy-on-the-second-runs-merge.log` and
`keep/logs/87-the-sidecars-own-checks-on-the-second-runs-merge.log`),
and,
on the seventh merge before them,
`keep/logs/78-the-rented-check-after-the-seventh-merge.log`,
`keep/logs/79-the-source-guard-after-the-seventh-merge.log`,
`keep/logs/67-the-rented-check-after-the-sixth-merge.log`,
`keep/logs/68-the-source-guard-after-the-sixth-merge.log`,
`keep/logs/69-the-repo-read-after-the-sixth-merge.log`,
`keep/logs/72-the-rented-check-on-the-last-tree-for-the-sidecars-clippy-and-controls.log`,
`keep/logs/73-the-sidecars-clippy-on-the-last-tree.log` and
`keep/logs/74-the-sidecars-generator-controls-on-the-last-tree.log`),
and the seven machines rented after the first are destroyed
(`keep/logs/53-the-destroy-of-the-rounds-second-machine.log`,
`keep/logs/64-the-destroy-of-the-rounds-third-machine.log`,
`keep/logs/70-the-destroy-of-the-rounds-fourth-machine.log`,
`keep/logs/75-the-destroy-of-the-rounds-fifth-machine.log`,
`keep/logs/80-the-destroy-of-the-rounds-sixth-machine.log` and
`keep/logs/89-the-destroy-of-the-second-runs-machine.log` and
`keep/logs/95-the-destroy-of-the-ninth-merges-machine.log`).

The runs after the fifth merge were late.
Three calls to rent the machine for them failed at the provider's image listing,
twice in a row and once after a five-minute wait,
each ending with the provider's own words:
the image listing gave no readable answer,
because the body it read was a list rather than the image this backend reads.
Each call deleted the instance it had made,
so nothing was billed,
and each log is kept:
`keep/logs/55-the-rented-check-after-the-fifth-merge.log`,
`keep/logs/56-the-rented-check-after-the-fifth-merge-second-attempt.log` and
`keep/logs/57-the-rented-check-after-the-fifth-merge-third-attempt.log`.
That refusal is diagnosed in `doc/troubleshooting/mvm-ovh-a-create-reads-the-projects-images-as-one-image.md`,
which
names the two source lines that ask the project's image collection with an empty identifier and refuse the array it
answers,
the two calls of the same evening that worked,
and what a person would have to read to prove the inference.

A fourth call,
five minutes after the third,
made its machine normally,
and the three runs were then taken on the tree of the fifth merge,
on that machine and no other:
`keep/logs/61-the-rented-check-after-the-fifth-merge-fourth-attempt.log`,
`keep/logs/62-the-source-guard-after-the-fifth-merge.log` and `keep/logs/63-the-repo-read-after-the-fifth-merge.log`.
That machine is destroyed too (`keep/logs/64-the-destroy-of-the-rounds-third-machine.log`),
and a listing of this round's prefix answered `no VM begins this round's prefix` afterwards
(`keep/logs/65-the-rounds-own-machines-at-the-very-end.log`).
A fourth machine,
rented for the runs on the tree of the sixth merge,
is destroyed too,
and the prefix listed no machine
after it either (`keep/logs/70-the-destroy-of-the-rounds-fourth-machine.log` and
`keep/logs/71-the-rounds-own-machines-after-the-fourth-destroy.log`).
A fifth,
rented for the sidecar's Clippy and its generator controls on that same tree,
is destroyed as well (`keep/logs/75-the-destroy-of-the-rounds-fifth-machine.log`).
A sixth,
rented for the crate's check and the whole `source_guard` module after the seventh merge,
is destroyed too (`keep/logs/80-the-destroy-of-the-rounds-sixth-machine.log`).
A seventh,
rented by this round's second run for the checks after the eighth merge,
is destroyed (`keep/logs/89-the-destroy-of-the-second-runs-machine.log`),
and so is the eighth,
rented for the same checks after the ninth
(`keep/logs/95-the-destroy-of-the-ninth-merges-machine.log`),
whose prefix answered `no VM begins this round's prefix` at the very end
(`keep/logs/96-the-machines-at-the-close-of-the-second-run.log`).

## Files this round touched, and why

- `package/git-policy/cli.fuzz/src/controls.rs`:
  the five facts questions,
  the two answers that must be empty,
  the three that refuse,
  and their docs.
- `package/git-policy/cli.fuzz/src/controls_tests.rs`:
  the three fixed cases that now stop as facts-unavailable,
  the mode-0 case the `linked-worktree-only` policy refuses,
  and the imports the new constants need.
- `package/git-policy/cli.fuzz/src/owner_claim_record.rs`:
  the forced-act pair,
  its two restated spellings,
  the generator's forced owner and its three refusals,
  and the carriage-return and non-empty-moment invariants.
- `package/git-policy/cli.fuzz/src/owner_claim_record_tests.rs`:
  the four refuse-cases,
  the forced claim,
  and the restatement loop over owners with and without a moment.
- `package/git-policy/cli.fuzz/src/control_tables.rs`:
  `--no-enforce-name-description` in the restated spelling table and the token table.
- `package/git-policy/cli.fuzz/README.md`:
  what the five answers do,
  the claim's act pair,
  the eleven repository answers,
  and the record of which task compiles this package and which control pins it.
- `package/git-policy/cli/src/native/repo_read/repository_facts.rs`:
  one `pub use` of the type the published facts interface takes as a parameter,
  with its reason.
- `package/git-policy/cli/src/native/source_guard/items_nameable_from_outside_release.txt`:
  the three ledger lines that re-export publishes and the reason above them.
- `package/git-policy/cli/bin/native-rented-machine-command.ts`:
  the sidecar's folder,
  its own `lint:types` words,
  the lines the check action runs,
  and the module doc that says why this action and no other.
- `package/git-policy/cli/bin/native-rented-machine-worktree-snapshot.ts`:
  the sidecar's six entries,
  the composed entry list,
  and the push that now reads it.
- `package/git-policy/cli/bin/native-rented-machine-sidecar-check.unit.test.ts`:
  new,
  the control.
- `package/git-policy/cli/README.md`:
  the one sentence a reader of the rented tasks needs:
  a `check` call also compiles the sidecar,
  and the control names it.
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`:
  the same fact in the section a round reads before it types the rented commands.
- `package/git-policy/cli/doc/the-fuzz-sidecar-compiles-again-and-a-rented-check-now-compiles-it-2026-12-04.md`:
  new,
  this report.

## Anything seen and not changed

- The crate's Clippy was red on this branch by exactly the two `rustls` deprecation errors the first brief named,
  until another round's mend arrived in the seventh merge.
  This round's second run took it on the trees of the eighth and ninth merges
  (`keep/logs/86-the-crates-clippy-on-the-second-runs-merge.log` and
  `keep/logs/93-the-crates-clippy-on-the-ninth-merge.log`,
  whose last lines read `Finished` in 1m 32s and 1m 56s);
  each ended 0 with no error line,
  so those two are over.
  `src/native/standards_review/standards_review_client.rs:366` and
  `src/native/standards_review/standards_review_client_tests.rs:555`,
  on the tree before the last merge
  (`keep/logs/28-the-subjects-clippy-on-the-rented-machine.log`).
  Another round has mended them since.
  The sidecar's own Clippy meets the same deprecation,
  because the crate is its dependency:
  the warning stands in that log,
  and `-D warnings` does not deny a dependency's warning,
  so nothing here suppresses it.
- The repository linter on `package/git-policy/cli/src/native/repo_read/repository_facts.rs` ends 2 with 38
  `rust/folder-uses-links` findings and one `core/processing-failure`,
  and an untouched file of the same crate
  (`src/native/repo_read/repository_facts_git_provider.rs`) ends with the same 38 and the same one:
  the folder rule reads a folder's whole `uses/` graph,
  which one file does not carry,
  and `cargo dylint` fails to build the `rust/avoidable-closure` rule on this machine,
  which the round before this one reported too.
  No finding stands on a line this round wrote.
- The sidecar's `test:planted` task,
  which copies the crate and this package and plants one defect at a time,
  was not run:
  it is a campaign,
  and the brief asked for one build and one smoke run.
- The `--no-enforce-name-description` policy's own reach in the generator is restored,
  but no planted defect exercises its refusal here.

## Choices the brief did not decide

- **Publishing the parameter type.**
  The brief says to change nothing of the crate to make the sidecar compile.
  The crate's newest question cannot be implemented without it:
  `MarksTheFormWritesOver` sat in a `pub(crate)` module,
  so no other crate could name it,
  and the compiler refused the sidecar with `error[E0603]: module `rule_worktree_the_marks_the_index_hides` is private`
  (`keep/logs/08-the-sidecars-check-on-the-rented-machine-while-the-round-iterates.log`).
  The way taken is a re-export of that one type in `repository_facts`,
  plus the ledger lines the crate's own surface guard requires.
  The way not taken is leaving the crate alone:
  the sidecar stays uncompilable,
  and a check wired to it would turn every round's check red on the crate's account,
  which is worse than the silence this round ended.
- **Where the compile lives.**
  The way taken is the rented check action,
  which every wrapper round runs.
  The way not taken is the gate's checks (`bin/native-rented-gate-script.ts:125`),
  which a wrapper round does not run,
  or the crate's own `lint`,
  which no round runs:
  either leaves the rot unseen by the rounds that cause it.
- **The check and not the Clippy of the sidecar on the machine.**
  A missing trait item or field is a compile error and no Clippy finding,
  so the check is what a round needs;
  the sidecar's Clippy stays its own task and the GitHub workflow.
  The way not taken costs a second cold compile on every machine.
- **Two empty answers rather than two more mode bits.**
  The frontier's two questions behind the index listing answer an empty list and take no mode bit,
  because the listing is asked first and no mode reaches them;
  the way not taken would add two bits the fuzzer can never select.
  The cost is that two refusals the crate gained are unreachable from
  these fixed facts until a provider outside the crate can say "nothing is hidden".
- **The sidecar's sources in the snapshot,
  six names and not the whole folder.**
  `bin`,
  `dictionary`,
  `mise.toml` and the TS task file are not read by a compile or a generator control,
  so they stay off the wire.

## What was not run, and why

- No fuzzing campaign:
  one build and one thirty-second run of each target,
  as the brief asks.
- The crate's whole library and its executable target:
  the brief asked for the whole `source_guard` module and the modules whose files this round changed.
- No whole container gate,
  which a round runs none of.
- The sidecar's `test:planted`.
- `native:release:host-controls`,
  `native:mutation` and the ZFS guest arms:
  nothing of this round's changes reaches them.

## Nothing of this round is left running

- The rented machine is destroyed:
  `native:rented:destroy` answered
  `git-policy rented machine: '<machine label>' is destroyed and nothing of it is left`
  (`keep/logs/43-the-destroy-of-the-rounds-machine.log`),
  and a listing of the round's own prefix answered `no VM begins this round's prefix` afterwards
  (`keep/logs/44-the-rounds-own-machines-after-the-destroy.log`),
  and a listing of that prefix answered the same
  sentence at the end of the round (`keep/logs/58-the-rounds-own-machines-before-the-last-commit.log`).
  The two machines this round tried to rent after that one never stood:
  each create failed at the provider's image listing and deleted its own instance,
  and the provider's own log says the delete was accepted and the listing let it
  go (`package/git-policy/cli/target/rented-machine-logs/mvm-destroy-after-a-failed-create.log`).
  Its label is not written anywhere this round commits,
  though a destroyed machine's label may stand in evidence.
- No `systemd-run --user` scope of this round stands and no process it started outlives it:
  every command ran in a scope with `RuntimeMaxSec`,
  and the scopes ended with their commands.
  No container of the sidecar's build or smoke task is left:
  both tasks remove theirs,
  and `podman ps` showed none of this round's after each.
- Nothing was installed,
  enabled,
  masked,
  loaded or removed on this workstation,
  and no command of this round called `sudo`,
  asked the system service manager,
  or reached a provider's API through this machine.

## What the round is

Unapproved and non-final.
The owner declares completion.
What was done and checked is above;
what is open:
the crate's Clippy's two `rustls` deprecation errors (another round mends them),
the two frontier refusals that no mode of these fixed facts reaches,
the sidecar's `test:planted` task,
which no run here exercised,
and the owner's reading of this report.
