# Round 040 of 098, documentation issues, checked against origin/main

This file records the reading of twenty open `documentation` issues of round 040 of 098 of the
2026-10-31 repository review,
against `origin/main` commit `1f7097afb2`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
Each entry gives the verdict,
the evidence read at `origin/main`,
whether the issue's own evidence shows a real run met the state,
and what is lost while the issue stays open.
The run changed nothing in the repository and posted nothing to GitHub.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 3585

Verdict:
`holds`.
Evidence:
The detector moved from `src/index.ts` to `package/pi-plugin/cost-dismissal/src/detect.ts`,
and `detect.ts:61` still reads "@returns Sentences in order,
without their trailing separators".
The example at `detect.ts:65` reads "sentencesOf('One.
Two.');
// => ['One.',
'Two.']",
the closed-sentence slice at `detect.ts:102-105` includes the punctuation,
and the trailing sentence at `detect.ts:128` uses `prose.slice(start,)` with no punctuation.
The returned sentences therefore carry their separators when closed and lack one when trailing,
so the `@returns` claim contradicts the code and the example in both directions.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer trusting the `@returns` sentence expects separators stripped
and gets them kept on every closed sentence and missing on the trailing one.

### Issue 3586

Verdict:
`holds`.
Evidence:
`package/pi-plugin/cost-dismissal/README.md:28` still reads
"and on the tool events the tool name and call id;".
In `package/pi-plugin/cost-dismissal/src/index.ts:156-161` the `tool_call` handler passes
`toolName: event.toolName` and `toolUseId: event.toolCallId`,
while the `tool_result` handler at `index.ts:171-175` passes only `toolUseId: event.toolCallId` and no `toolName`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer keying on the README expects `toolName` on `tool_result` records and finds it undefined.

### Issue 3589

Verdict:
`holds`.
Evidence:
`package/array-at/core/package.json:9-16` still maps the root export to
`./dist/final/neutral/index.d.mts` and `./ts` and `./ts/*` to `./src/index.ts` and `./src/*`;
`package/array-at/core/src/safe-integer.ts:18` still reads "declare const safeIntegerTag:
unique symbol;".
The README at `package/array-at/core/README.md:78-93` documents the proof helpers
and never warns that a proof from one surface does not satisfy the other surface's brand.
Real run:
`met by a run`.
The issue records a verified compile failure,
`arrayAt` from the built surface with `asSafeInteger` from `src` rejecting a proven index as TS2345.
Lost while it stays:
`a wrong result`.
A program mixing the two export surfaces gets a false `non-safe-integer` type error
for a valid proof,
and the README gives no warning of that failure mode.

### Issue 3590

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/README.md:97-101` and
`package/claude-code-plugin/source/README.md:70-74` still carry the same guardrail handler trio
imported from `@monochromatic-dev/claude-code-plugin-source/handler/guardrail`.
Neither README points at the other as the canonical copy of the example,
and `source/README.md:15` only says the cluster-level README documents the shim pattern.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example reads the same in both files and misleads no reader;
only the duplicated maintenance copy departs from rule `GRW`.

### Issue 3597

Verdict:
`holds`.
Evidence:
`package/async-time/core/src/index.ts:22` still reads "import { settleWithin,
wait,
withTimeout,
} from '@monochromatic-dev/async-time-core/ts';",
while `src/wait.ts:11`,
`src/with-timeout.ts:23`,
`src/settle-within.ts:32` and `README.md:34` all import from the package root `@monochromatic-dev/async-time-core`.
The package's `package.json` exports both the root to `dist` and `./ts` to `src`,
and no example explains why the index example alone shows the workspace-source form.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Both import forms resolve,
and the examples work as written;
only the documentation's canonical form is inconsistent.

### Issue 3600

Verdict:
`holds`.
Evidence:
Every `@example` in `package/dom/core/src/duplicateElement.ts` still uses the non-null assertion:
line 12 reads "const link = document.querySelector<HTMLAnchorElement>('a.primary',)!;",
line 45 reads "const elementToReplicate = document.querySelector<HTMLElement>('.element-to-replicate',)!;",
line 111-113 reads "(document.querySelector<HTMLTemplateElement>('#row-template',)!)"
and "const list = document.querySelector<HTMLElement>('#list',)!;".
`package/dom/core/README.md:86`,
`:120`,
`:123` and `:163` repeat the same pattern.
Rule `PP5` bans `!` in this repository in favor of `notNullishOrThrow`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The examples run as written when the element exists,
and copying the `!` form breaks a repository style rule rather than yielding a wrong result.

### Issue 3606

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/README.md:216` still reads
"The `build` task builds maintained exports and the native host.",
and line 219 still ends "and native verification tasks cover the maintained package."
`package/pi-plugin/auto-mode/mise.toml:1-39` defines only build,
watch,
lint,
format,
test and dependencies tasks and no native task,
and `package/pi-plugin/auto-mode/src/index.ts:1-13` is an empty placeholder exporting nothing.
The historical disclaimer at README line 34 does not change the present-tense claims in the
"Architecture and maintenance" section,
which names no historical marker of its own.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The current-facing section says the build produces a native host and native verification tasks exist,
so a reader running those package tasks gets no such host or task.

### Issue 3607

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/architecture.md:247` still links
`[review input verification](../native/review-input-verification.md)` with no in-place note,
and the package has no `native/` directory
(`git ls-tree --name-only origin/main -- package/pi-plugin/auto-mode/` lists no `native`).
`package/pi-plugin/auto-mode/doc/decision-responsibilities.md:24-27` still names
`native/contract/integration/action-policy/decision-scopes.mjs` and calls
`native/contract/integration/action-policy/decision-scopes.ts` the "current path ... moved October 19,
2026",
and neither path exists in the tree.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both pointers name paths that are not in the tree,
so a reader following either link or current path finds no file.

### Issue 3608

Verdict:
`holds`.
Evidence:
The removed native implementation is still described in the present tense with no retirement marker in the named docs:
`doc/phase-fixture-identity.md:3` reads
"The phase fixture records its authored tool-update result objects when it emits them.",
`doc/host-integration.md:22` reads "`src/native-runtime-hooks.ts` owns slot installation,",
`doc/confirmation.md:49` reads "`src/ask-user.ts` owns the displayed Allow and Stop choice,",
`doc/error-name-contract.md:14` reads
"Run it with `mise run //package/pi-plugin/auto-mode:test:native:policy-slot-error` after building.",
and `doc/retired-extension.md:19` reads
"`src/index.ts` remains a named-export entry for maintained code and built-artifact tests."
The package has no `native/` directory,
`package/pi-plugin/auto-mode/mise.toml` defines no `test:native:*` task,
and `src/index.ts:1-13` is a placeholder exporting nothing,
while `doc/build-lifecycle.md:3` shows the marker pattern "## Retired native pipeline,
2026-10-19".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The docs give a runnable-sounding command for a nonexistent mise task and present-tense ownership
claims for deleted modules,
so a reader following them runs a failing command or looks for absent code.

### Issue 3609

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/planning/rebuild-understanding.md:75` still reads
"Installed Pi coding agent 1.3.0 exposes `ToolCallEventResult` in",
with comments at lines 79 and 92 also saying "Pi 1.3.0".
`pnpm-workspace.yaml:60` now pins the catalog entry to `>=1.10.0`,
so the version label is stale against today's installed dependency and carries no move note.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the cited interface must inspect the installed package to learn the current version
rather than trusting the label.

### Issue 3611

Verdict:
`holds`.
Evidence:
`package/pi-plugin/current-time-context/src/index.ts:37-38` still gives the settings block
`{ "packages": ["./packages/pi-plugin/current-time-context"] }`.
The repository root has no `packages/` directory
(`git ls-tree --name-only origin/main` lists `package` and no `packages`),
and the package lives at `package/pi-plugin/current-time-context`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user pasting the documented settings entry configures a package path Pi cannot resolve.

### Issue 3618

Verdict:
`holds`.
Evidence:
The reviewer framing sentence is still restated independently in three places with no shared constant:
`package/pi-plugin/goal/src/prompt.ts:24` reads
"return `Current user objective (exact JSON string): ${JSON.stringify(goal.objective,)}`;",
`package/pi-plugin/goal/src/message.ts:44` reads
"return `User objective (exact JSON string): ${JSON.stringify(goal.objective,)}`;",
and `package/pi-plugin/goal/src/review-contract.ts:245` builds the claim from
"`User objective (exact JSON string): ${JSON.stringify(objective,)}\nFinalized post-start active-branch evidence:\n`;".
The wording has already drifted between `Current user objective` and `User objective`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The three strings still frame the objective for their readers today,
and the failing consequence the issue names is a future rename risk,
not a present wrong result.

### Issue 3620

Verdict:
`holds`.
Evidence:
`package/pi-plugin/goal/src/review-evidence.unit.test.ts:39` still defines
"const INCIDENT_ANSWER = '67 is prime in these five ways:';",
and `package/pi-plugin/goal/src/review-transport.unit.test.ts:515` still restates the sentence inline
inside the transcript fixture:
"'Assistant:\n67 is prime in these five ways:\n1.
Trial division\n2.
Sieve\n3.
Wilson\n4.
Lucas\n5.
Residues',".
No shared fixture constants connect the two test files.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The duplicated literal lives in test fixtures only and changes no user-visible output or instruction,
so only the maintenance arrangement the issue names is unshared.

### Issue 3628

Verdict:
`holds`.
Evidence:
`package/figma/to-penpot/README.md:164-166` still reads "- **frameId convention**:
frames reference parent frame (not self),
matching Penpot's behavior where frameId == parentId for frame shapes".
`package/figma/to-penpot/src/node.ts:290` instead reads "const frameId = penpotType === 'frame' ?
shapeUuid :
frameUuid;",
which makes a frame reference itself.
The README presents this as part of the verified structural conformance check.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the verification record believes frames carry their parent's id,
while the emitted files carry their own id.

### Issue 3633

Verdict:
`holds`.
Evidence:
`.github/workflows/music-player-release.yml:441` still reads "# is the one music-player-windows.yml uses,
so both workflows share one entry per month;
it rotates monthly",
and line 818 still reads "# music-player-windows.yml,
which saves under the same key."
No `music-player-windows.yml` is tracked under `.github/workflows/`,
and line 1643 calls it "the former music-player-windows.yml",
so those two comments name a sibling workflow that no longer exists.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A maintainer reading the cache comments looks for a second workflow and must search the file
to learn its jobs were merged into this one.

### Issue 3637

Verdict:
`holds`.
Evidence:
`.github/COPILOT_REVIEW.md:1` still reads "# Copilot review workaround — remote stub-branch flow",
with an em-dash in the heading.
The file still sits at `.github/COPILOT_REVIEW.md`,
not under `doc/`,
and the Examples section at lines 39-46 still renders the git and gh commands as indented list text
rather than fenced code blocks:
line 42-43 is "  - git push origin main:"
followed by "    stub-copilot-review",
and line 45-46 is "  - gh pr create --base stub-copilot-review --head main --title \"AI review:"
followed by "     weekly batch\" --body \"Run Copilot review for latest commits\"".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The rendered page joins each wrapped example into one line such as `git push origin main: stub-copilot-review`,
so a reader who copies the example runs a command that fails.

### Issue 3647

Verdict:
`holds`.
Evidence:
`package/wc/app/src/type/wawoff2.d.ts:5` still reads "`src/build/subset-fonts.ts` (and only `decompress`,
since the re-encode".
`package/wc/app/src/` has no `build/` directory,
and the consumer is `package/wc/app/src/subset-fonts.ts`,
as the compress doc block at `wawoff2.d.ts:18-19` itself names.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader looking for the named path finds no directory and must search the package for the real consumer.

### Issue 3651

Verdict:
`no longer holds`.
Evidence:
Commit `e4ff4d9e652cdc164de6b0de62049524fac2a8fe`
(feat(ssg-aquati.cat):
the updated date counts content,
with a skip list) rewrote the README's derivation lines:
`package/ssg/aquati.cat/README.md:59-64` now reads "- `published`:
author date of the oldest commit that changed the file's content,
from `git log --follow --diff-filter=AM`" and "`updated`:
... from the same query".
`package/ssg/aquati.cat/src/lib/git-dates.ts:470-480` runs exactly
`git log --follow --diff-filter=AM --format=%H %aI -- <absolute path>`,
and its doc at lines 433-436 explains why `--reverse` is not combined with `-n 1`.
The README names no `--reverse` flag today.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The README now describes the query the code runs,
so nothing inaccurate remains for a reader to meet.

### Issue 3654

Verdict:
`holds`.
Evidence:
The machine moved to `package/music-player/desktop-app/src/analysis_notification_logic/machine.rs`,
where lines 224-230 still carry the doc comment:
"`is_disabled` is true after the bus failed or no service answered."
followed by "Why:
the bus layer stops connecting once the machine will never ask for anything again."
and `pub fn is_disabled(&self) -> bool`.
A search of `package/music-player/desktop-app/src/` finds no production caller;
the only call is `analysis_notification_logic_tests.rs:429` (`assert!(machine.is_disabled());`),
and `analysis_notification_worker.rs` never reads it,
with `Phase::Disabled => Vec::new()` at `machine.rs:327` being the guard that produces no effects.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader trusting the comment looks for the bus-layer check through this method and must search the
worker to learn it has no production caller and the Disabled phase is the real guard.

### Issue 3655

Verdict:
`holds`.
Evidence:
`package/ssg/aquati.cat/src/build/compress-lib.ts:290-294` still states
"Both paths are capped by {@link availableParallelism} and the file count.
The {@link availableParallelism} cap is mandatory",
yet the `ZSTD_WORKERS` override branch at `compress-lib.ts:325-330` returns
`Math.min(requested, fileCount)` with no `availableParallelism` cap.
Only the heuristic branch at lines 342-351 includes `available` in its `Math.min`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
An operator setting `ZSTD_WORKERS` while trusting the documented cap gets up to the file count
in workers on a smaller host and oversubscribes it.
