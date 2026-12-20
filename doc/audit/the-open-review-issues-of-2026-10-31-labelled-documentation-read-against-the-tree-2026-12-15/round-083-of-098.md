This file records the verdicts,

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.
evidence and loss classes for the twenty open documentation issues of round 083 of 098 from the 2026-10-31 repository review,
read against `origin/main` at `0f342f5639` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.

## Counts

`holds`: 16.
`no longer holds`: 4.
`cannot tell`: 0.

## Entries

### Issue 5446

Verdict:
`holds`.
Evidence:
`package/figma/kiwi/src/types.ts:191` still reads `const meta: FigmaMeta = fallbackFigmaMeta();`,
and `git grep --line-number fallbackFigmaMeta origin/main` finds that single line only,
so no function of that name exists in the tree.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the example calls a function that does not exist and gets a compile error.

### Issue 5449

Verdict:
`holds`.
Evidence:
`package/pi-plugin/advisor/lint-boundaries.md:16` still names `src/operation.ts` as the file that waits for the next provider outcome,
and `package/pi-plugin/advisor/lint-boundaries.md:33` still names `src/operation-test-fixture.ts` as the file that advances a fixture-local clock through queued events,
while neither file exists under `package/pi-plugin/advisor/src`.
`package/agent-harness-shared/advisor/src/operation.ts:1` and `package/agent-harness-shared/advisor/src/operation-test-fixture.ts:1` hold them,
and the document carries no note of the move.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited relative paths are not there,
so a reader following them finds no file and gets the wrong location for the two suppressions.

### Issue 5450

Verdict:
`holds`.
Evidence:
The `Aquicalat` spelling appears in no tracked file at `origin/main`,
`package/pi-plugin/advisor/package.json:9` and `package.json:10` now hold the `Aquaticats` URL,
and 454 manifest repository URLs use `Aquaticats`,
yet eight paused and deprecated manifests still carry the old `Aquaticat` spelling.
For example `package-paused/module/es/package.json:45` and `package-deprecated/mcp/nvim/package.json:34` carry it,
where the URL reads `https://github.com/Aquaticat/Monochromatic.git`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The old URL redirects to the same repository,
so no link fails and only the recorded canonical value is stale.

### Issue 5451

Verdict:
`holds`.
Evidence:
`package/pi-plugin/ask-user-question/src/tool.ts:140` still reads `@mutates ctx - external requester uses host cancellation and working directory capabilities`,
and line 184 still reads `@mutates theme - theme methods can update Pi host styling caches`,
while `executeAskUserQuestion` only reads `ctx.mode` at line 158 and `ctx.cwd` at line 164,
and `renderAskUserQuestionCall` only calls `theme.fg` and `theme.bold` at lines 197 to 199.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The tags claim effects the functions do not have and break rule `JCH`,
while no caller's code or run result changes.

### Issue 5452

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/diagnostics.md:22` still says auto-mode's `mise.toml` sets `MONOCHROMATIC_LOG_DIRECTORY` to `${HOME}/temp/agent/pi-auto-mode-diagnostics` for package tasks,
while `package/pi-plugin/auto-mode/mise.toml` sets no such variable,
root `mise.toml:318` to `:329` gives every test subprocess a per-run directory under `${HOME}/temp/agent/module-test-logs` unless the caller already set one,
and no file in the tree names `pi-auto-mode-diagnostics` except those two lines.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the document opens a package `mise.toml` that lacks the setting and looks for logs at a path no task writes.

### Issue 5455

Verdict:
`holds`.
Evidence:
`package/figma/to-penpot/README.md:34` still reads `const penpotDoc = convertFigmaToPenpot(figmaFile, { fileName: 'My Design', },);`,
line 37 reads `const zipBuffer = await serializePenpotZip(penpotDoc,);`,
and line 46 reads `const zipBuffer = await figmaToPenpot(figmaFile, 'output.penpot',);`,
while `package/figma/to-penpot/src/document.ts:358` to `:366` takes one destructured object with `figmaFile` and `options`,
`package/figma/to-penpot/src/zip.ts:161` is synchronous and returns `Uint8Array`,
and `package/figma/to-penpot/src/index.ts:56` to `:66` takes one destructured object with `figmaFile`,
`outputPath` and `options`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying any of the three examples passes arguments the shipped signatures do not accept,
so the call fails to type-check or converts the wrong options.

### Issue 5456

Verdict:
`no longer holds`.
Evidence:
Commit `de2f96633f` deleted the `scripts.test` stub from `package/figma/to-penpot/package.json`,
which holds no `scripts` block today,
and added `[tasks."test:unit"]` to `package/figma/to-penpot/mise.toml`,
which at lines 35 and 36 now declares the task and builds the package first.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The green run of no tests and the missing package test task are gone.
The sibling `buildAndTest` task is not mirrored,
as 195 other `mise.toml` files also lack it,
and readers are not misled.

### Issue 5459

Verdict:
`holds`.
Evidence:
`package/figma/to-penpot/src/zip.ts:158` still reads `const bytes = await serializePenpotZip(doc);`,
line 161 declares `export function serializePenpotZip(doc: PenpotDocument,): Uint8Array {`,
and `package/figma/to-penpot/src/index.unit.test.ts:794` reads `const zipBuffer = await serializePenpotZip(doc,);`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The example awaits a synchronous return while its own `@returns` names `Uint8Array`,
so a reader must open the signature to learn whether the call is asynchronous.

### Issue 5466

Verdict:
`holds`.
Evidence:
`package/ide/app/bin/inspect-language-reap-rate.ts:5` and line 6 still say the measurement runs inside one container bounded to 2 GiB,
2 CPUs and 512 processes with the parallel processes sharing the two CPUs as the contention that makes a killed process slow to end,
and `package/ide/app/mise.toml:844` still reads `arg "[parallel]" help="Test processes at a time, sharing two processors; default 16"`,
while line 41 of the script passes `...containerLimits.limitArguments` built by `package/ide/app/bin/container-bounds.ts:31`,
whose `hostShare` is `0.9` of the host and whose `limitArguments` at lines 277 to 284 are the computed share and its disk weight.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of the measurement trusts a two-CPU and two-GiB bound and a two-CPU contention premise the script does not start,
so the recorded experiment conditions are wrong.

### Issue 5469

Verdict:
`holds`.
Evidence:
`package/ide/app/bin/inspect-language-guards.ts:3` to `:6` still lists the guards from stale-result fencing through the missing-features entry,
while its case list also names `root-spelling` at line 218,
`scratch-kept-in-place` at line 427 and `sandbox-stop-named` at line 463.
`package/ide/app/bin/inspect-language-navigation-guards.ts:3` to `:5` lists its six families,
while the case list also names `pointer-under-list` at line 207,
`a11y-location-selected` at line 240,
`launch-refused-explained` at line 266 and `pointer-explains-once` at line 283.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader trusting either header must read the whole case list to learn every family the script tests.

### Issue 5477

Verdict:
`no longer holds`.
Evidence:
Commit `1d83d06e33` rewrote `package/music-player/desktop-e2e/src/compositor-path.ts`,
whose example at line 15 now reads `const path = await installedCompositorPath({ searchPath: process.env.PATH ?? '', },);`,
and `resolveCompositorPath` appears nowhere in the tracked tree at `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example names a function that exists and passes the parameter that function takes,
so no reader is misled.

### Issue 5478

Verdict:
`no longer holds`.
Evidence:
Commit `8d9812e993` replaced the refusal text.
`package/music-player/desktop-e2e/src/compositor-version.ts:192` now names `mise run chromapm:update -- cargo:monochromatic-nested-wayland-session` and then `mise run chromapm:install`,
or `E2E_COMPOSITOR`,
and no `mise upgrade` remains in the package.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The message now names the repository's own update and install commands for the locked tool,
so a reader is sent to a path that works.

### Issue 5480

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/selection.ts:4` to `:6` still lists the sessions as the wide window,
the narrow window,
the folder dialog,
the Auto-play restart,
the Text size restart,
quitting and the per-scheme screenshots,
omitting the `states` session that `SessionName` at line 22 and `SESSION_RULES` at line 95 declare,
and the example comment at line 115 still reads `sessionsFor({ only: '', },); // all six`,
while `package/music-player/desktop-e2e/src/selection.unit.test.ts:24` expects eight names including `states`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The example comment states a return count the function does not produce,
so a reader expecting six sessions gets eight and misses the `states` session in the module doc.

### Issue 5481

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/scenario-table.unit.test.ts:6` still says the ids are read from the scenario sources because the checks are declared where they run,
while `declaresCheckId` at lines 43 to 45 only sees a line starting `id: '`,
`declaredIn` at line 147 splits only on `id: '`,
and the visual ids are declared as template literals in `visual-session.ts:154`,
`ring-session.ts:391` and `ring-menu.ts:99`,
so `allDeclared` builds the twelve visual ids itself from `VISUAL_VARIANTS` at lines 163 to 177.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A change to a visual id string in a scenario source would still pass this suite,
so a maintainer trusting the documented invariant gets a false green on the twelve visual ids.

### Issue 5482

Verdict:
`no longer holds`.
Evidence:
Commit `d884885f39` replaced the em dashes in those files with semicolons.
`doc/audit/bad-glm-resharp-fuzz-2026-06-10/README.md:147` now reads `These are not fixes;`,
line 148 reads `they are restrictions that avoid the underlying engine defects.`,
and `doc/audit/bad-glm-resharp-fuzz-2026-06-10/bug-01-reentrant-union-panic-v0.6.12.md:84` now reads `The developer claimed it was fixed but it was not;`,
while neither file holds an em dash or an en dash.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Only prose punctuation was at stake and the rewrite changed no word.

### Issue 5483

Verdict:
`holds`.
Evidence:
`doc/audit/bad-glm-resharp-fuzz-2026-06-10/README.md:3` still reads `DO NOT TRUST THIS DIRECTORY.`,
`doc/audit/resharp-fuzz-2026-06-19/README.md:21` still opens with `THREE new live correctness bugs`,
line 26 still reads `NOT clean` on the accepted-superset end-anchor zone,
line 31 still announces `a find_all FALSE NEGATIVE` on intersection-with-end-anchor patterns,
line 44 still reads `MOST SEVERE):`,
`doc/audit/resharp-fuzz-2026-06-19/bug-find-all-false-negative-inter-end-anchor-alternation.md:154` still reads `FALSE NEGATIVE` and line 155 `fail-OPEN`,
and `doc/audit/resharp-fuzz-2026-06-19/tool/anchor_denot.rs:1` still reads `Independent DENOTATIONAL oracle EXTENDED WITH ANCHORS` in its comment.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The capitals stress conditions the sentences already state plainly,
so only rule `WR3` is broken and no reader is misled.

### Issue 5484

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-19/compile-cost-recheck.md:32` still reads `It rises to ~4.7s near N=24 then cliffs to ~0.4s at N>=32.`,
and line 46 still says `\b\w{N}` full sits in the same band at `0.4-0.5s at N=8..24`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The same band cannot be both the 4.7s hump and the 0.4s cliff,
so a reader of the measurement gets a wrong account of the compile cost between N=8 and N=24.

### Issue 5485

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-19/lean-differential.md:71` still says the Lean matcher had evaluated 2892 by the harvest point,
line 77 still reads `joined comparable = 2891`,
`doc/audit/resharp-fuzz-2026-06-19/coverage-and-limits.md:91` repeats 2892 were evaluated,
and no sentence in either document accounts for the one case.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The two counts are reported as measured and the missing case changes no comparison result,
so only the accounting is incomplete.

### Issue 5489

Verdict:
`holds`.
Evidence:
`package/done/variant-postcss/src/server/api/http-utils.ts:23` still carries the garbled `@mutates options` citation `Fetch commit 586cd2a4 Response.json serializes data and reads response initialization`,
and `package/done/variant-postcss/src/server/static.ts:108` still carries the garbled `@mutates event` citation `h3@2.0.1-rc.24 . serveStatic`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The garbled citations do not state the effect in readable English,
so a reader must read the implementation to learn what the tag claims.

### Issue 5490

Verdict:
`holds`.
Evidence:
`package/done/variant-postcss/src/client/lib/task-card-render.ts:56` still shows the chip `tracked: 1h30min0s`,
while `formatTrackedTime` at `package/done/variant-postcss/src/client/lib/format-tracked-time.ts:42` formats through `DIGITAL_FORMATTER` from `Intl.DurationFormat` at line 24,
whose example at line 39 reads `formatTrackedTime(5400); // '1:30:00'`,
and `buildChipTexts` at line 69 pushes `tracked: ${formatRunningTrackedTime(task,)}`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The example shows a chip string the formatter never produces,
so a reader gets a wrong picture of the rendered tracked time.
