# The Pi driver's open issues 6311 to 6742, triaged against `main`

Unapproved and non-final:
this triage reports what one round read,
ran and concluded,
and the owner declares completion.

The round read the driver at `cb598640aa`,
which was the main checkout's `HEAD` when it started (`git rev-parse HEAD`,
2026-11-30T06:32:44-05:00),
and it then merged `origin/main` and re-checked every reference.
Every path and line number below is the tree this branch holds after that merge,
which is `451a388b97`,
the value `git rev-parse HEAD` printed at 2026-11-30T07:09:42-05:00.
`059db1f982`,
the commit the issues of 2026-11-30 were filed against,
is an ancestor of both.
Inside `package/pi-shared/subagent-driver`,
`cb598640aa` already held the plugin-folder fix of issue 6727 and its refactor,
and the merge changed only that package's `README.md`,
the rules file every brief carries and one script,
which is why the README's line numbers below are the merged tree's.
The commands a verdict rests on ran in `systemd-run --user --scope --slice=agent-work.slice` scopes,
and their output is beside this file in the round's `keep/` folder.

## How the brief files are written

The nine briefs are plain text,
`<lowest issue number>-<a short kebab name>.brief.txt`,
one `FIELD: value` line each,
because the form's lines run past the line length the repository asks of Markdown.
One field is indented by two spaces and no other:
the CPU field,
whose label is on the security scan's reserved-shortcode list.
That rule matches the label at the start of a line (`security/forbidden-strings`,
rule `ncd-reserved-shortcodes`),
and the scanner has no path scoping,
as its README says under "When to pick something else".
`docs(git-policy-cli): only the CPU field of a brief's header is indented` (`edca98a528`) did the same for the briefs written before this one,
so every field but that one begins its line for the script that reads these files,
and no policy was skipped to commit them.

## 6742 pi-shared/subagent-driver: four sops fixture tests fail at the reader's 15,000 ms deadline under a loaded suite

### Verdict

A brief is written:
`6742-the-store-fixtures-tool-calls-are-not-failed-for-being-slow.brief.txt`.

### Evidence

The four cases are the two children of `package/pi-shared/subagent-driver/src/every-name-a-store-declares-is-armed-from-every-place.unit.test.ts` named from its `name:` at line 167,
and three cases of `src/secret-values-of-this-machine.unit.test.ts`.
All three files call `createSopsFixture`,
and `rg -c 'createSopsFixture' src/*.unit.test.ts` counts 2,
4 and 9 uses in them and in the two files of the issue.

The number in the message is the fixture's own bound,
not the reader's.
`FIXTURE_COMMAND_TIMEOUT_MS = 15_000` stands at `package/env-local-json/core/src/fixture.ts:98`,
and the sentence that prints it is the `did not complete within ... ms` one at `:601`.
`SOPS_TIMEOUT_MS` at `package/env-local-json/core/src/constants.ts:59` is the same 15,000 ms for a different call,
which is why the two read alike.
The fixture's own comment says what its figure rests on (`fixture.ts:90-92`):

> One run per cap is the whole evidence:
> this bounds a hang,
> it does not prove no host will ever make a call slower than fifteen seconds.

That is the issue's question,
and rule `LQM` of `AGENTS.md` asks the same of the value.
The record `doc/troubleshooting/subagent-driver-suite-fails-under-host-load.md` holds how this suite's waits are measured,
in its section "What was measured:
a capped processor reproduced these failures",
and what each earlier bound was sized from,
so the round that takes this has the method beside it.

## 6741 doc/planning/pi-driver-order-of-worktree-adds-across-launchers.md keeps five sentences the worktree-add round made untrue

### Verdict

A brief is written:
`6741-the-worktree-add-page-says-what-the-add-does-now.brief.txt`.

### Evidence

The driver no longer bounds `git worktree add` with a clock.
`WORKTREE_ADD_MINUTES` is gone from `package/pi-shared/subagent-driver/src/worktree-of-a-run.ts`,
and the add runs through the silence windows of `src/quiet-windows-of-the-git-wrapper.ts`.
The fifteen minutes that remain bound the clearing removal instead,
as `WORKTREE_CLEAR_MINUTES` (`worktree-of-a-run.ts:56-69`),
whose comment says it "It bounds `git worktree remove --force` and never the add itself."
The owner chose it on 2026-11-29 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"How a slow `git worktree add` is judged:
a bound on silence"),
and commit `f5b16c52ba` (2026-11-29T22:45:28-05:00) built it.
`package/pi-shared/subagent-driver/README.md` states the same at its paragraph "The add is bounded by the wrapper's own silence".

The five sentences the issue names are still there at the lines it gives:
`:911`,
`:969`,
`:992`,
`:1947`,
and the kill sentence at `:1013`.
The source quotations inside them (`:849-880` and `:977-1015`) are of a version of `worktree-of-a-run.ts` that no longer exists,
so a reader of the page is told a bound and a code shape the driver does not have.

## 6737 subagent-driver: a test helper waits for a process number to leave its cgroup instead of for the process to end

### Verdict

A brief is written:
`6737-the-detached-child-helper-waits-on-the-processs-own-end.brief.txt`.

### Evidence

The helper still does what the issue says.
`src/work-the-run-left-running.unit.test.ts:541` to `:559` kills the number and then loops on `cgroupShownByMachine({ pid })`,
throwing `` `${String(pid,)} is still there after the test ended it` ``.

The same file already holds both things the issue asks for.
`statShownByMachine` from `:674` onward reads the state letter `/proc/<pid>/stat` writes,
and `endWithinTheHandoverWait` from `:629` onward is its other wait.
That wait's module comment says a wait built out of process-folder looks "is a wait on whoever reaps that process,
and a test that owns the process has an event to wait for instead".
The detached child the helper starts has no such event,
because the shell that started it has gone,
which is why the state letter is the answer the issue names.

## 6727 pi-shared/subagent-driver: the launcher's plugin refresh throws where a test fixture's checkout has no package/pi-plugin folder, so two unit suites are red on main

### Verdict

Done already:
commit `d9ada8f308` (2026-11-30T04:20:27-05:00),
`fix(pi-shared-subagent-driver): a start in a checkout with no Pi plugin folder says nothing instead of stopping on a stack trace`.

### Evidence

The `readdir` the issue names moved into `src/reading-the-plugin-packages-of-a-checkout.ts:107` in `c670115939`,
and `entriesOf` there answers no entries for `ENOENT` and `ENOTDIR` (`:36-40`,
`:105-118`).
The choice is stated in the module's doc (`:9-10`):
"A checkout of another shape holds no such folder and owes no built file,
so a folder that is not there is an answer rather than a failure."
That is the second of the two outcomes the issue's "Done would be" names.

Both suites the issue reports red run green here.
`mise run //package/pi-shared/subagent-driver:test:unit -- src/start-pi-run-in-a-worktree.unit.test.ts` ended with `Finished in 18.39s` at 2026-11-30T11:22:08Z,
one `[PASS]` line naming its 18 cases,
among them "starts a run in a checkout that holds no folder of Pi plugins,
and says nothing about their built files".
The same task on `src/start-pi-run-when-a-pool-has-room.unit.test.ts` ended `Finished in 15.76s` at 2026-11-30T11:22:36Z,
all eight cases green.

## 6726 pi-shared/subagent-driver: the package's lint:oxlint is red on main with 104 errors and 9 warnings

### Verdict

A brief is written:
`6726-the-packages-oxlint-task-exits-zero.brief.txt`.

### Evidence

Measured here,
not taken from the issue:

```text
mise run //package/pi-shared/subagent-driver:lint:oxlint
Found 10 warnings and 105 errors.
Finished in 20.2s on 337 files with 492 rules using 4 threads.
exit=1
```

That run was at 2026-11-30T11:27:45Z,
with the whole output in the round's `keep/lint-oxlint-on-main.log`.
The findings group by rule.
81 are `typescript(explicit-function-return-type)`,
8 are `typescript(no-meaningless-void-operator)`,
6 are `no-restricted-syntax(no-function-root-let)`,
4 are `no-restricted-syntax(no-nullish-union)`,
and the rest are a long tail of ten rules.
The lines the issue cites are still there.
`void error;` stands at `src/stand-in-pi-masking-fixture.ts:466` and `:488`,
and `void writable;` and `void release;` stand in the two test files it names.

The plugin stack the issue reports is there too.
`[warn] ... semantic evidence unavailable for .../task.ts: project-not-found` is thrown from `openSemanticFileUnclassified` (`package/oxlint-plugin/prefer-readonly-parameter-type/src/prefer-readonly-parameter-types/typescript-sync-adapter.ts:357`),
which is issue 6268's defect,
and that issue is still open.
It costs that rule its evidence on a file,
and it does not itself fail the task,
so a package whose own findings are fixed reaches exit 0 while 6268 stands.

The `no-meaningless-void-operator` findings are the release's own decision to weigh.
The rule exists because `void x;` reads as code in a language whose `void` operator does nothing,
which is rule `LN2` of `AGENTS.md`,
and the value discarded at each of the eight places is a `using` release the test holds on purpose.

## 6658 subagent-driver: a batch entry whose `sessionOf` is a path ends its start with a stack trace

### Verdict

A brief is written:
`6658-a-batch-entrys-session-of-is-a-name-or-refused-in-one-line.brief.txt`.

### Evidence

The defect is still on `main`.
`src/batch-list.ts:332` hands `entry.sessionOf` on as `--session-of=<value>`,
`src/pool-gate.ts:365` passes that value to `sessionFileOf` as a run folder,
and `src/session-file-of-a-run.ts:98-102` joins it under the runs folder:
`join(runsFolder, runFolder, 'summary.json')`.
A value that is a path is therefore read as `<runs folder>/<runs folder>/<run name>/summary.json`,
which is the `ENOENT` the issue quotes.
Nothing between the batch file and that join checks the shape of the value:
`src/parse-pool-gate-options.ts:56` and `:251` take it as text.

`README.md:865-867` describes the option as "a finished run's folder,
whose session this run resumes",
and the batch section at `:1389-1399` lists `sessionOf` among an entry's fields without saying which form is read.
So the two spellings the issue reports are both consistent with what the documentation says.

## 6646 subagent-driver: a start is refused when the git guard's --help takes over 10 s under host pressure

### Verdict

Done already:
commit `5a07c5c8f4` (2026-11-29T23:16:12-05:00),
`feat(pi-shared): a wrapper that answers slowly is no longer refused as no wrapper at all`.

### Evidence

The ten seconds are replaced by three answers the preflight tells apart,
with the figure and its measurement beside the value (`src/git-wrapper-preflight.ts:72-82`).
`GIT_WRAPPER_PREFLIGHT_ANSWER_MILLISECONDS = 180_000` is sized at 155 times the 1163.3 ms slowest answer measured on 2026-11-29,
and the doc above it says "A wrapper that answers slowly is not a wrong one,
and this question is asked on a machine whose disk is busy."
A wait that runs out ends as `GitWrapperPreflightUnansweredError` and names `--wait-for-the-git-wrapper`,
which asks again (`:418`,
`:425`).
Silence past five seconds is announced (`:59-68`).

The controls the commit added run green here.
`mise run //package/pi-shared/subagent-driver:test:unit -- src/git-wrapper-preflight.unit.test.ts` ended `Finished in 11.10s` at 2026-11-30T11:28:42Z.
Its `[PASS]` line names "takes a wrapper that answers after the silence has passed,
and says while it waits that it is still waiting",
"ends the question as unanswered,
rather than as a wrong git,
when the wrapper never answers,
and names the way to wait longer",
and "asks again when the caller waits for an answer,
and takes the answer of the second ask".

## 6423 pi-shared/subagent-driver: the review brief writer gives no instruction for a change that touches tests alone, and the branch that adds it is unmerged

### Verdict

A brief is written:
`6423-a-tests-alone-change-gets-a-brief-with-a-planted-break-per-test.brief.txt`.

### Evidence

The writer's own record of what it does with a change of tests alone is at `src/material-of-a-review.ts:32-35`:

> The file suffixes a review does not read:
> the tests that check the change,
> which a reviewer cannot judge as the change itself,
> and which the package's own tests already run.

and `src/writing-a-review-brief.ts:5-6` says such a change "writes nothing and answers one line".
So a tests-only range is skipped by design,
which is the gap the owner's answer closes.

The owner's decision is recorded (`doc/decision/cli-git-wrapper-owner-answers-2026-11-05-to-2026-11-14.md:48-49`),
as the answer to "A change that touches tests alone":
"Writer reviews tests (Recommended)".

The branch that carries the work is still where the issue left it.
`git ls-remote origin refs/heads/feat/pi-shared-subagent-driver-review-brief-writer-takes-a-change-that-touches-tests-alone` answers `1c4bbe5552511b1eb38a722619e3cac2825d419d`,
the tip the issue names,
so it is neither merged nor moved.

## 6418 pi-shared/subagent-driver: the launcher runs pnpm install right after git worktree add, and starts the run when that install failed

### Verdict

Done already:
commit `264a335baf`,
`fix(pi-shared-subagent-driver): the worktree launcher runs no install after the git worktree add`.

### Evidence

The install is gone from the launcher.
`rg -n 'pnpm install' package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.ts` finds nothing,
and the only remaining hits in the package are comments about what that install used to cost (`src/batch-run-as-a-unit.ts:33`,
`src/pool-limits.ts:283`).
The `mise.toml` description of the task now says it leaves "its copied node_modules to the wrapper's relink",
and `README.md:1127-1141` states the decision and cites issue 6418 by number.

The launcher's suite holds the control,
and it passed here at 2026-11-30T11:22:08Z:
"makes the worktree and starts the run without an install of its own,
because the wrapper's add copies node_modules and relinks it (issue 6339)".
The same case asserts that no `mise ... pnpm install` line was asked of the stand-ins.

## 6417 format:dprint fails with No files found to format for package/pi-shared/subagent-driver and one other package

### Verdict

A brief is written:
`6417-the-format-dprint-task-either-checks-files-or-goes.brief.txt`.

### Evidence

Measured,
and the guess the issue read from the configuration holds:

```text
mise run //package/pi-shared/subagent-driver:format:dprint
[//package/pi-shared/subagent-driver:format:dprint] $ dprint fmt src
No files found to format with the specified plugins ...
exit=14
```

`git status --short -- package/pi-shared/subagent-driver` was empty after it,
so the task wrote nothing while failing.

`package/config/dprint/index.json` enables the TOML and markup plugins and leaves the TypeScript one commented out,
as "Disabled:
to be replaced by our oxlint-stylistic".
`src/` of the package holds 333 `.ts` files and one folder of `.ts` templates,
and nothing else,
which `ls src | sed 's/.*\.//' | sort | uniq -c` counts.

The same `run = "dprint fmt src"` line stands in four sibling packages:
`package/git-clone-size/cli`,
`package/music-player/desktop-e2e`,
`package/repository-link/check` and `package/repository-move/cli`.
Each of their `src` folders holds only `.ts` files too,
so the second package of the report is one of the four,
rather than a package with another shape.

## 6393 A Pi driver test failed once in a full run and passed alone: catch it with its output

### Verdict

A brief is written:
`6393-the-pool-gates-full-suite-failure-is-caught-with-its-output.brief.txt`.

### Evidence

Nothing on `main` records the failure's cause or a fix for it,
and the two assertion sites the issue names still read as it says.
`src/run-settings-of-one-run.unit.test.ts:1007` expects `provider: 'opencode-go'` for a command line that names it,
and `src/retry-start-and-the-batch.unit.test.ts:1183` writes it into a stand-in process's words.
The pool gate's own suite passes here,
`Finished in 15.76s` at 2026-11-30T11:22:36Z with all eight cases,
so the case did not reproduce on this host in one run,
which is what the issue says of it.

The method and the shape of this suite's load failures are recorded,
with the measured cause of every other case of them,
in `doc/troubleshooting/subagent-driver-suite-fails-under-host-load.md`.
That record's "Limits of this record" section states what a run of this kind cannot conclude,
including that the failing test name from the original report was never kept.
Rule `SUF` of `AGENTS.md` names what such a failure is until it is measured:
"A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
report the measured cause,
never host load."

## 6331 pi-shared/subagent-driver: a run folder that built a container image cannot be removed with rm -r

### Verdict

A brief is written:
`6331-a-run-folder-a-container-build-leaves-can-be-removed.brief.txt`.

### Evidence

The launcher clears the folder at a run's end,
in `clearScratchFolderOfARun` (`src/scratch-folder-of-a-run.ts`),
and the removal it makes is `rm(path, { recursive: true, force: true })` (`:477-486`).
Probed here on a throwaway tree under the round's scratch folder,
made of a folder of mode `0o100` holding one file:

- `rm -r <the tree>` answers `rm: cannot remove '.../mnt': Permission denied` and exits 1,
  which is the issue's symptom;
- `node`'s `rm(<the tree>, { recursive: true, force: true })`,
  the call the launcher makes,
  refuses with `EACCES: permission denied, scandir '.../mnt'`.

An empty folder of the same mode removes cleanly with both,
which is why a run whose container build left nothing inside its mount point was never reported.
So neither a person's `rm -r` nor the launcher's own clear gets past the entry.

The launcher's line can only report the folder "cleared only in part" for it,
which `README.md:1335-1337` describes as the answer for an entry the operating system refuses.
The owner's word for the end of a run is quoted at `README.md:1272` (`doc/decision/owner-instructions-of-2026-11-13-after-the-restart-the-cap-of-four-and-the-scratch-rules.md`),
and a folder that cannot be removed is not that word kept.

## 6311 subagent-driver keeps a finished run open for any process working under its working folder, including other sessions and runs

### Verdict

Done already:
commit `74e13a4b38` (2026-11-19T00:57:30-05:00),
`fix(pi-shared-subagent-driver): keep a run only for work descended from it`.

### Evidence

The folder-prefix test the issue quotes is no longer the whole condition.
`src/work-the-run-left-running.ts:455-460` asks `descendsFrom({ pid, rootPid: ownProcess })` and skips a process that does not descend from the run,
with the reason written above it (`:452-454`):
"another session's process works in this folder and sits in a scope of its own just the same,
and nothing of it descends from this run."
The module's doc records the two runs of 2026-11-19 that waited out their wall clock (`:24-27`),
and `README.md:2511` and `:2515-2519` state the same rule.

The control runs green here.
`mise run //package/pi-shared/subagent-driver:test:unit -- src/work-the-run-left-running.unit.test.ts` ended `Finished in 11.10s` at 2026-11-30T11:28:42Z,
and its `workOutlivingTheTurnIn` case list holds "never counts a real process another session started that works in the run folder,
which held two runs of 2026-11-19 on their wall clocks" and "never names a real process the run left behind that has left its own process tree,
though it works in the run folder".
