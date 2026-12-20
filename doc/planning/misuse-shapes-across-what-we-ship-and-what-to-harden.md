# Misuse shapes across what we ship, and what to harden

Status:
unapproved and non-final.
Recorded 2026-12-20T10:21:36-05:00 by this run,
citing no owner acceptance and changing no source.
The owner's decision is [the owner answers of 2026-12-19][owner-answers],
section "What we ship is hardened against misuse deterministically,
before and after":
"We need to make our stuff better against potential misuse.
Both before and after."
and "No do not add the misuse rules to agents .md .
I said about our stuff better against misuse deterministically."
So every change proposed here is a refusal,
a named unit,
a test or lint,
or what a program reports,
exits with or leaves behind.
No rule is added or changed in this page's work.

## What is left to rounds already started

Four areas are being mended beside this run and are named only here.

- **The launch option `--cpu=2`**:
  on 2026-12-20 eight Pi starts of another session died with a report that blamed host load,
  where the caller meant two processors and the launcher read two percent.
  The record is [the owner answers of 2026-12-19][owner-answers],
  section "What we ship is hardened against misuse deterministically,
  before and after".
  `package/pi-shared/subagent-driver/src/parse-worktree-launcher-options.ts` still names the
  option `--cpu` in its usage at line 31,
  and `package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts:242` writes `CPUQuota=<cpuPercent>%`.
  Another session mends that launcher;
  its options,
  its batch entries and its tests are left to it.
- **The daily update's Pants goals**:
  `package/monorepo-task/core-exec/src/pants-task-invocation.ts` and the daily update plan
  are being mended beside this run.
  They cover how the daily update turns a target into `pants run` or `pants export-codegen`;
  this page leaves that package's goal choice and `daily-update*.unit.test.ts` expectations to it.
- **`mvm`'s kept templates (issue 7115)**:
  on 2026-12-20 a live `mvm --backend gcloud run-commit` kept a 20 GB template disk,
  and no `mvm` command removes it.
  `mvm --backend gcloud destroy <template>` answers that no machine has that name and exits 1,
  `destroy --all` reports kept templates and keeps them,
  and `leftovers` ends with the hint `mvm destroy <name>` that does not remove a template.
  The owner chose "A kept disk (Recommended)" in the 2026-12-19 record.
  `package/mvm/cli/README.md:645` to `:664` records the kept template lines.
  The round on `mvm`'s kept templates covers the removal command and that hint;
  left to it.
- **The weval patch pair of issue 7118**:
  the owner's 2026-12-19 record,
  section "The rest of the tsrs move starts,
  stable release first",
  fixes the order whose first step finds why the daily update kept `tsrs` `7.1.0-rc.5`
  and moves the repository to `tsrs` `7.1.0`.
  The round named `tsrs-7-1-0-stable-and-why-the-daily-update-kept-the-release-candidate`
  covers the unused `@bytecodealliance/weval@0.5.1` patch pair and the move.
  The visibility gap of that failure is finding two here,
  not the patch pair.

## Ranked findings

The order is by what a real run met and what was lost,
then by the risk of silent loss.
Effort is no part of the order.

### One: a merge saved under the daily update lock never lands and tells another session

Owner package:
`package/git-policy/cli` (rule `FOT`).
Owner decision:
question one.
**Met by a real run:**
yes,
issue 7116 on 2026-12-20.
The caller meant a merge of `feat/mvm-google-cloud-round-7-local-run-commit-and-the-final-virtual-checks`
to land once the daily update released `.cache/chromapm-daily-update.lock`.
The wrapper saved merge commit `eab9f894397` on `refs/cli-git/kept/1797774268530`,
wrote nothing to the checkout and exited 0.
Another session's plain commit moved `main` at 08:59:14.
What happened next:
the first git command after that,
run by the other session,
printed the saved merge "does not apply" notice to that session,
dropped the record and kept the side ref.
The branch never became an ancestor of `main`.
Lost:
the automatic landing and the promise in the saved line;
no commit work was lost,
and the merge stays on the side ref.

The source lines:
`package/git-policy/cli/src/merging_without_touching_your_files/finishing_or_saving_a_merge_another_command_left/merge_isolation_recovery.rs:197`
calls `a_branch_that_moved_awaiting` before the daily update lock check at `:228`.
That branch calls `the_saved_merge_made_again_awaiting` at `merge_isolation_recovery_a_branch_that_moved.rs:152`.
`merge_isolation_recovery_saved_merge_made_again.rs:237` returns `no_ending` when the saved commit is signed,
and this repository signs commits with `gpg.format=ssh`.
`merge_isolation_recovery_notice.rs:234` words the `SavedBranchMoved` notice.
`package/git-policy/cli/README.md:6981` to `:6984` says no command finishes a saved merge
while the daily update lock lives,
and `:6738` to `:6748` lists a signed saved commit
as a reason the branch is not made again.

Before the misuse:
settle a saved merge only after the daily update lock is free,
and if a signed save cannot be made again,
keep the record or put the notice in the saving session's inbox,
rather than dropping it on an unrelated session's command.
After it:
a merge saved under that lock lands when the lock frees,
or the saving session is told by name and the side ref stays;
a test with a signed saved merge,
a moved `main` and a live daily update lock shows red before.

### Two: a failed daily update step exits 0 and survives only in the journal and a notification

Owner package:
`package/monorepo-task/core-exec` (rule `FOT`).
Owner decision:
question two.
**Met by a real run:**
yes,
issue 7118,
runs from 2026-12-19 and three on 2026-12-20.
The caller meant the daily update to report `pnpm`'s unused patch failure
for `@bytecodealliance/weval@0.5.1` as a failed step that someone notices.
What happened:
the soft step failed and put its files back,
later steps of the dependency group landed the Cargo half,
so `landGroup` returned outcome `landed` with `problems` at
`package/monorepo-task/core-exec/src/daily-update-run.ts:271` to `:278`.
`runUpdateWithChecks` notified the desktop once and returned exit 0 because no group was
`failed` at `package/monorepo-task/core-exec/src/daily-update-check-phase.ts:203` to `:213`.
Lost:
two days of npm dependency moves,
and the failed step was visible only in
`journalctl --user --unit toolchain-daily-update` and one transient notification.

The source lines:
`package/monorepo-task/core-exec/src/daily-update-run-steps.ts:356` to `:382`
restores a soft step's files and returns `ended: false` with the problem.
`daily-update-run.ts:230` to `:278` keeps outcome `unchanged` or `landed` when the group commits later changes,
with the problem only in `problems`.
`daily-update-check-phase.ts:203` to `:213` sends the one notification and computes exit 1
only from `report.outcome === 'failed'`.
`package/monorepo-task/core-exec/README.md:459` to `:466` states the timer's status.

Before the misuse:
mark a run with any failed step as failed for exit status and service state,
keep a persistent pending record outside the journal,
and open or update one deduplicated issue for a repeated failed step.
After it:
the run exits 1 and `toolchain-daily-update.service` reports failure,
the pending record stays on disk for the next run,
and the report names the step and its command;
a fixture with a soft step failing and a later step landing shows exit 0 before and 1 after.

### Three: Pants `export-codegen` still appears where a `run_shell_command` target is meant

Owner packages:
`package/git-policy/cli`,
`package/ide/app`,
`package/crate-release/cli`,
`package/cargo-shadow/cli`,
`package/env-local-json/core` and `package/linter/monochromatic-lint`;
the guard would be owned by the root lint tasks and their helper package,
`package/monorepo-task/core-exec`.
Owner decision:
none;
these are wrong commands,
not a feature choice.
**Met by a real run:**
yes,
on 2026-12-20 a Pants call on a `run_shell_command` target matched nothing,
warned once and exited 0;
[the owner answers of 2026-12-19][owner-answers] records the same fault in a rule.
The caller meant to run or test the target.
What happened,
run here:
`pants --no-pantsd export-codegen //:chromapm.list` exited 0 with `[WARN] No codegen files/targets matched.`,
and the same warning and exit 0 came from `pants --no-pantsd export-codegen //package/mvm/cli:run`.
`//:chromapm.list` is a `run_shell_command` target in `BUILD`,
and `package/mvm/cli/BUILD:8` declares `run` as `run_shell_command`.
A caller reading exit 0 thinks the task ran.

The same mismatch is in live files:
- `package/ide/app/README.md:3962` tells a developer to run
  `pants --no-pantsd export-codegen //package/ide/app:test.native`;
  that target is `run_shell_command` at `package/ide/app/BUILD:290`.
  Run here,
  that exact command exited 0 with the same warning and ran no test.
- `package/cargo-shadow/cli/src/command_report_printing.rs:195` gives
  `pants --no-pantsd export-codegen //:catalog.tighten` as the next step;
  `//:catalog.tighten` is `run_shell_command` at `BUILD:1981`.
- `package/cargo-shadow/cli/src/lean_service_units.rs:204`,
  `package/env-local-json/core/src/errors.ts:342` and
  `package/env-local-json/core/src/fixture.ts:586` tell a caller to install tools with
  `pants --no-pantsd export-codegen //:chromapm.install`;
  `//:chromapm.install` is `run_shell_command` at `BUILD:724`.
  `package/claude-code-plugin/stop-reminder/bundle/node/index.mjs:29` carries the same text.
- `package/linter/monochromatic-lint/src/closure/closure_cargo.rs:224` to `:413`,
  `closure_driver.rs:257`,
  `closure_step_package.rs:468`,
  `closure_step.rs:272` and their tests give the same nonworking install command.
- `package/git-policy/cli/src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/built_files_in_conflict_task.rs:253`
  always builds `pants --no-pantsd export-codegen <task>`,
  but a `builtFiles` entry may name a `run_shell_command` task;
  a task that does nothing then ends as `no configured task wrote the conflicted built file <path>`,
  blaming the task instead of the goal.
  `package/git-policy/cli/README.md:8369` describes that same wrong command.
- `package/git-policy/cli/native-test-base.Containerfile:1`,
  `:13` and `e2e/concurrent-commits.Containerfile:2`,
  and eleven comments in `package/git-policy/cli/src` and `package/starting-and-watching-programs/core-rust/src` name
  `export-codegen` on `run_shell_command` targets such as `native.test.host`.
- `package/git-policy/cli/src/the_background_commit_helper/after_commit_work_of_the_service/service_review.rs:482`
  to `:511` and `reviewing_landed_commits_against_standards/the_one_https_call_of_a_review.rs:516`
  tell a reader to run `pants --no-pantsd export-codegen //:shadow-review`;
  no `shadow-review` target stands in `BUILD` now.
- `AGENTS.md:932` to `:946` and `CLAUDE.md:1056` to `:1069` still say a package task runs with `export-codegen`,
  and `//package/mvm/cli:run` disproves that on the command line above.
  This page does not edit either rule;
  a lint catches concrete wrong commands and a later wording edit belongs to the owner.

The check that found these references was:
`python3 .../check_package_goal_refs.py` read every tracked `BUILD`,
and printed 30 lines in live tracked files outside dated docs.
A broad `rg` over `package/linter/monochromatic-lint`,
`package/cargo-shadow/cli/src`,
`package/env-local-json/core/src` and the stop-reminder bundle found 27 matches of the two wrong root commands alone,
19 of them under `package/linter/monochromatic-lint/src`.
The count is the command's output,
not a guess.

Before the misuse:
choose `run` for a `run_shell_command` target in `built_files_in_conflict_task.rs`
and in every printed command;
replace the stale printed commands with the working ones;
add a root lint that parses every `BUILD` target kind and fails when a live tracked file
names `pants --no-pantsd export-codegen <run_shell_command address>`.
After it:
a diagnostic names `pants --no-pantsd run //:chromapm.install` or the right target,
and the lint fails on the stale lines above;
a control that re-adds one fails.
The daily update's own goal choice stays with the round named at the start of this page.

### Four: worktree add refuses the main checkout while another commit holds `index.lock`

Owner package:
`package/git-policy/cli` (rule `FOT`).
Owner decision:
none;
waiting or snapshotting is the fix,
not a new refusal.
**Met by a real run:**
yes,
issue 7120 on 2026-12-20 at about 09:35 -05:00.
The caller meant to create a worktree from `main` while another session's commit landed.
What happened:
`git worktree add -b <branch> .claude/worktrees/<name> main` exited with
`the main checkout cannot be the source of a clone: index.lock exists in <checkout>/.git`,
and a Pi run chained behind it did not start.
The same command three seconds later made the worktree as a ZFS clone.
Lost:
one Pi run start and its delay.
The source is
`package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_preflight.rs:131`
to `:163`,
which returns that refusal for the source check's error.
Before the misuse:
wait a bounded time for `index.lock` to clear before refusing,
or clone from a consistent snapshot of the objects that does not need the index.
After it:
the add proceeds after the lock clears,
or names the bound and the lock holder;
a control with a held lock and a release after one second shows refusal before and success after.

### Five: a daily update diagnostic about a package declaration names no file

Owner package:
`package/monorepo-task/core-exec` (rule `FOT`).
Owner decision:
none.
**Met by a real run:**
yes,
issue 7119 on 2026-12-20.
The caller meant to find why `package/logger/core.fuzz` `lint:types` failed twice in the daily update and passed alone.
What happened:
two messages printed during the daily update read
`daily-update: a package declaration did not parse, so ...` and end with a raw `SyntaxError`,
with no file path,
so the cause could not be named.
Lost:
the cause of the failing check and a real failure cannot be told from this one.
The source lines are `package/monorepo-task/core-exec/src/daily-update-package-built-file.ts:167` to `:175` and
`package/monorepo-task/core-exec/src/daily-update-fork-test-packages.ts:103` to `:111`;
both parse text with no path argument.
`daily-update-package-sources.ts:171` already names `packageRoot` in its read failure.
Before the misuse:
pass the file path into each declaration reader and print it in the message;
add a test whose malformed declaration asserts its path appears.
After it:
the daily update's line names the `package.json` that failed to parse,
and the same test on the old code fails.

### Six: the landing tool's line mode exits 0 after a specification did not land

Owner package:
`package/pi-shared/subagent-driver` (rule `FOT`).
Owner decision:
question three.
**Met by a real run:**
no run on record;
this was run on a throwaway fixture.
The caller meant `--line <spec.json>` to tell whether the listed branches landed.
What happened,
run here:
`node package/pi-shared/subagent-driver/dist/final/node/land-a-finished-branch-onto-main-one-at-a-time.mjs --line missing-spec.json --checkout-folder=... --state-folder=... --runs-folder=... --lock-file=...`
exited 0 and printed `missing-spec.json DID NOT LAND` and `did not land: missing-spec.json`.
`--line` with no specification at all also exited 0 and printed `did not land: none`.
It wrote `missing-spec.log` beside the missing spec.
The source lines are `package/pi-shared/subagent-driver/src/landing-a-line-of-branches.ts:345` to `:374`,
and the function always returns 0 at `:423` to `:424`.
The same file's `settleIssuesOfALanding` at
`package/pi-shared/subagent-driver/src/settling-issues-of-a-landing.ts:52` to `:93`
only logs `close <n> exit <status>` and `note <n> exit <status>`,
and `landing-one-branch.ts:452` to `:465` still prints `LANDED` and returns 0
when `gh issue close` or `comment` failed.
Lost in this state:
a caller's automation reads success and no issue settlement happened.

Before the misuse:
refuse `--line` with no specifications,
and return 1 when any specification did not land,
was red,
or had checks not run;
carry a failed `gh` close or comment into the landing's failure status.
After it:
the same probe exits 1 and prints its line,
an empty line is refused before any log is written,
and a control with a failing `gh` stand-in shows exit 1 rather than `LANDED` with exit 0.

### Seven: hand-parsed driver commands accept unknown options and ignore half a clean command

Owner package:
`package/pi-shared/subagent-driver` (rule `FOT`).
Owner decision:
none;
refusing an unknown option is the fix.
**Met by a real run:**
no run on record;
the note probe was run here.
The caller meant to pass options to a driver command;
a mistyped or unsupported option should be refused,
not silently accepted.
What happened,
run here:
`node package/pi-shared/subagent-driver/dist/final/node/send-a-note-to-each-run-named.mjs --name=probe.txt --text=<note> --run-folder=<run> --bogus-option=ignored`
exited 0,
printed `PUBLISHED: ... probe.txt`,
and wrote the note into the run's inbox.
`send-a-note-to-each-run-named.ts:122` to `:131` filters only the options it knows and never checks the rest.
The same hand parsing appears in `remove-finished-worktrees.ts:75` to `:89`,
`resume-one-ended-round-with-a-note-from-the-session.ts:135`,
`start-batches-in-turn-and-say-which-rounds-did-not-start.ts:148` and others,
while `resume-every-round-a-provider-error-ended.ts:87` and
`list-unmerged-branches-of-finished-rounds.ts:97` do refuse foreign options.
`remove-finished-worktrees.ts:319` to `:335` sets `hasCleanCommand` false unless both
`--clean-folder` and `--clean-word` are given,
then removes the worktree anyway and logs `no clean command`;
one flag is accepted and has no effect.
The clean folder is joined at `:331` to `:334` without checking that it stays inside the worktree.
Lost in this state:
a typo publishes or removes with the wrong command,
and a clean request vanishes.

Before the misuse:
parse every command's words against its closed option set and refuse an unknown word;
refuse a clean command with either flag missing,
and require the clean folder to resolve inside the worktree.
After it:
the note probe exits 1 and writes no note,
the remove command refuses incomplete flags before any worktree is touched,
and each control is red before the change.

### Eight: `mvm --memory` takes a bare number whose option name does not name its unit

Owner package:
`package/mvm/cli` (rule `FOT`).
Owner decision:
question four.
**Met by a real run:**
no run on record.
The caller meant a memory size;
the option name says `--memory` and the help says `--memory GIB` with "in gibibytes" in its description.
What happened,
run here:
`mvm --backend libvirt sizes --memory 8 --image ubuntu` printed `4 vCPUs, 8192 MiB (8.00 GiB) of memory`,
so `8` was read as gibibytes.
`package/mvm/cli/src/index-parsers-cmds.ts:141` to `:152` defines `--memory GIB`.
The same class is the launcher's `--cpu` finding left to its round,
and its `--wall`,
`--memory` and `--tasks` options.
Lost in this state:
a caller meaning 8 GB or 8 MiB sizes a paid machine as 8 GiB;
no recorded run lost work here.
Before the misuse:
make the unit part of the option name,
such as `--memory-gib`,
or require a unit suffix in the value.
After it:
the parser refuses a bare number without a unit,
or the name carries the unit;
a test passes a bare `8` and expects refusal or `--memory-gib 8` and reads 8 GiB.

### Nine: a note whose rename fails leaves its dotted copy behind

Owner package:
`package/pi-shared/subagent-driver` (rule `FOT`).
Owner decision:
none;
a failed rename should clean up.
**Met by a real run:**
no run on record.
The caller meant `send-a-note-to-each-run-named` to publish a note or report that it did not.
What happens:
`package/pi-shared/subagent-driver/src/a-note-put-in-a-runs-inbox.ts:188` to `:203`
writes `<inbox>/.<name>` with `O_EXCL`,
and `:204` to `:215` renames it onto `<name>`.
When the rename fails,
the thrown error names the dotted file and leaves it in the inbox.
The message says the driver reads no note of that name until it is renamed,
but the next attempt of the same note meets the existing dotted file and is refused.
Lost in this state:
the note is not published and its name is blocked until a person removes the dotted file.
Before the misuse:
unlink the dotted file when the rename fails,
and refuse to write over a dotted file that another writer may be filling.
After it:
a failed rename leaves no entry in the inbox,
and a control with a read-only inbox or a rename failure shows an empty inbox.

## Rounds

### Round one: git wrapper

One agent in `package/git-policy/cli` takes findings one and four,
after the owner's answer to question one:
settle a saved merge only after the daily update lock is free,
keep or route the notice to the saving session when a signed save cannot be made again,
wait bounded for `index.lock` on a main-checkout clone source,
and add controls for both states.
It also corrects the `builtFiles` task goal and the stale command text found in finding three
inside `package/git-policy/cli`.

### Round two: daily update

One agent in `package/monorepo-task/core-exec` takes findings two and five,
after the round on the daily update's Pants goals has landed and after question two:
make a failed soft step fail the run's exit status and service state,
keep a persistent record and open or update one deduplicated issue,
and put the declaration's path in both parse messages.
It adds a fixture with a failed soft step and a later landing,
and a malformed declaration test that names the file.

### Round three: Pants goal references

One agent takes finding three across the owning packages:
replace the stale `export-codegen` commands in `package/cargo-shadow/cli`,
`package/env-local-json/core`,
`package/linter/monochromatic-lint`,
`package/ide/app`,
`package/crate-release/cli` and `package/git-policy/cli` (including the built-file conflict task),
and add the root lint in `package/monorepo-task/core-exec` that reads target kinds from
`BUILD` and fails on any live wrong goal.
The daily update's own goal choice stays with its round;
the root rule wording is reported,
not edited here.

### Round four: landing and driver commands

One agent in `package/pi-shared/subagent-driver` takes findings six,
seven and nine,
after the owner's answer to question three:
make `--line` refusal and failure return nonzero and refuse an empty line,
carry `gh` settlement failures into the landing status,
parse every hand-parsed command's words against its closed option set,
refuse incomplete clean flags and paths escaping the worktree,
and remove a dotted note when its rename fails.

### Round five: `mvm` memory option

One agent in `package/mvm/cli` takes finding eight after the owner's answer to question four
and after the round on `mvm`'s kept templates lands;
it changes the option name or requires the unit suffix,
with tests.

## Questions for the owner

### Question one: may the make-again sign a saved merge itself

Question:
when a saved merge was signed and `main` moves,
should the wrapper sign the second merge itself,
or leave the merge to the session that saved it?
Options:
- **Sign the made-again merge**:
  pros:
  the saved merge lands automatically as the 2026-12-04 answer promises;
  cons:
  a signing program may ask for a key or a passphrase on an unattended command.
- **Wait for the daily update lock,
  sign nothing,
  and tell the saving session**:
  pros:
  no unattended signing,
  and the session that asked receives the notice;
  cons:
  a signed saved merge still does not land by itself.
- **Drop every saved merge whose branch moved and require a fresh command**:
  pros:
  one simple rule,
  no record kept;
  cons:
  loses the promise that a saved merge lands after the lock frees.
Ranking:
A > B > C,
  because A does the job the saved merge promised;
B keeps the notice and no unattended signature but leaves the landing undone;
C gives up more of the promise than B.
The options are A,
  B and C in that order.

### Question two: how a failed daily update step becomes visible

Question:
what should a failed soft step of the daily update do besides the journal and one notification?
Options:
- **Exit 1,
  keep a pending record,
  and open or update one issue**:
  pros:
  the service status and the tracker both say failure;
  cons:
  a night that landed other steps is marked failed.
- **Open or update one issue only,
  keeping exit 0**:
  pros:
  a lasting record without changing service status;
  cons:
  failure still reads as success to the timer and status command.
- **Keep a local pending record only,
  keeping exit 0**:
  pros:
  no GitHub write;
  cons:
  a person must look at the file to notice.
Ranking:
A > B > C,
  because A makes the failure visible outside the journal in the status and tracker;
B adds a lasting issue but leaves the service status saying success;
C is the least visible outside the machine.

### Question three: what status `--line` returns when a specification does not land

Question:
should the landing tool's `--line` mode exit nonzero when any specification did not land,
was red,
or had checks not run?
Options:
- **Exit 1 on any non-green line and refuse an empty line**:
  pros:
  exit status tells the caller the truth and matches a single landing;
  cons:
  a caller that relied on exit 0 after a line with failures changes.
- **Keep exit 0 and add `--require-all-landed`**:
  pros:
  no existing caller changes;
  cons:
  the default still reports success for a failed line.
- **Exit 1 only for unreadable or unparseable specs**:
  pros:
  catches file errors only;
  cons:
  `DID NOT LAND` from a failed merge still exits 0.
Ranking:
A > B > C,
  because A makes the default status truthful;
B makes truth opt-in but keeps the risky default;
C fixes only the smallest part of the problem.

### Question four: how `mvm --memory` carries its unit

Question:
should `mvm --memory` keep its name or carry the unit in the name or value?
Options:
- **Add `--memory-gib` and keep `--memory` as a deprecated alias this release**:
  pros:
  new callers see the unit and old scripts keep working;
  cons:
  two names for one option during the alias period.
- **Require a unit suffix in the value,
  such as `8GiB`,
  and refuse a bare number**:
  pros:
  one option name and an explicit unit every time;
  cons:
  every existing script using a bare number must change.
- **Rename to `--memory-gib` only**:
  pros:
  one explicit name;
  cons:
  every existing script must change at once.
- **Keep `--memory` as it is**:
  pros:
  no change;
  cons:
  the name still omits the unit.
Ranking:
A > B > C > D,
  because A removes the ambiguity while keeping existing calls working;
B also removes ambiguity but breaks every bare number;
C breaks both the name and every caller;
D leaves the misuse shape unchanged.

## Facts, assumptions and limits

Facts measured by this run,
with the command that gave each:
- `pants --no-pantsd export-codegen //:chromapm.list` exited 0 and printed
  `[WARN] No codegen files/targets matched.` on 2026-12-20;
  the same happened for `//package/mvm/cli:run` and `//package/ide/app:test.native`.
- The stale-reference check script printed 30 package-file lines of `export-codegen` on a `run_shell_command` target;
  a broad `rg` over the three main packages and the stop-reminder bundle counted 27 lines
  of the two wrong root commands alone.
- The `send-a-note` probe with `--bogus-option=ignored` published a note with exit 0,
  and the `--line missing-spec.json` probe exited 0 with `DID NOT LAND`.
- `mvm --backend libvirt sizes --memory 8` printed 8192 MiB for 8.
- `chromapm outdated no-such-tool` exited 2 and refused the unmatched tool name,
  listed in its message;
  `file-enforcer check --bogus` exited 2 with `usage-error`;
  `file-enforcer explain no-such-path.txt` exited 0 with `explain-none`,
  which is an explicit answer,
  not a silently skipped action.
  These three checks found no ranked finding in those two packages.
- `mvm` issues 7045 and 7052 and `git-policy-cli` issue 7019 are open,
  but their source already carries the fix named in their issue text:
  `13331109d0a` for 7045,
  `863a2b5f102` for 7052,
  and `service_work_branch_questions.rs` returns the error for 7019.
  They are left out of the ranked findings as already mended;
  the open issues remain
  for a real-run verification.

Assumptions:
the findings from issues 7116,
7118,
7119 and 7120 are read from their issue bodies
and quoted source lines,
not rerun against live cloud machines or a real signed merge;
`mvm --memory` risk is stated from the option and probe,
with no real mis-sized machine on record;
the Pants goal check treats a target's current `BUILD` kind as authoritative.

Limits:
no source,
rule or issue was changed by this run;
no cloud resource,
merge,
deletion or publication was run;
the four owner questions are unanswered and stand as questions in this page.
The rounds named at the start of this page are not duplicated here.
The two round areas that are left to other sessions also leave untouched their
`package/monorepo-task/core-exec/src/pants-task-invocation.ts` goal code and `package/mvm/cli` kept-template commands.

[owner-answers]: ../decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md
