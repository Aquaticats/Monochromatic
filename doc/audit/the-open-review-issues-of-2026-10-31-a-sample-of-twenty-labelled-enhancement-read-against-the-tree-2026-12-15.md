# The open review issues of 2026-10-31: twenty labelled `enhancement` read against the tree, 2026-12-15

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Note 2026-12-15T19:44:05-05:00:
`package/hall-monitor/daemon` is now `package-paused/hall-monitor/daemon`
(paused 2026-11-16).

This document reads twenty open review issues labelled `enhancement` against
`origin/main` at commit `d49a2ab2e6` on 2026-12-15,
to measure on a sample what share of the 3,964 issues a review of the whole repository filed on 2026-10-31 still holds,
so that the owner's choice of "Cut the backlog" for this session can be sized from a measured rate.
The sample is twenty issues labelled `enhancement`,
drawn at random with a fixed seed from the 3,615 of those issues whose cited paths all still stand:
1955,
2311,
2316,
2388,
2479,
2538,
2922,
2988,
3046,
3337,
3572,
4479,
4809,
4995,
5025,
5087,
5237,
5496,
5803,
5810.
This document is **unapproved and non-final**;
a Pi run on the project's writer wrote it,
nobody has checked it,
and it cites no owner acceptance,
rejection or requested edits.
No repository code or document was changed and nothing was posted to GitHub by this run.

## Counts

- Findings:
  holds 19;
  no longer holds 1 (issue 5237,
  ended by commit `dc632ff21b`);
  cannot tell 0.
- Evidence in the issues:
  met by a real run 0;
  reader's observation 20.
- What is lost while the finding stays:
  nothing a user meets today 18 (each entry below names the future hazard where there is one);
  a wrong result a user meets 1 (issue 2316);
  time 1 (issue 5025);
  work 0.
- Turns per issue:
  median 3.5;
  largest 6 (issues 4479 and 4995).
- How each issue was read:
  `gh issue view <number>` for its text and evidence,
  then its cited paths read at `origin/main` commit `d49a2ab2e6`.
- How turns were counted:
  every assistant turn from the shared `gh issue view` fetch through the last turn that checked that issue's
  cited evidence,
  counting the shared fetch and body-printing turns once for every issue in them;
  the turn that wrote this document is excluded.
- How "met by a real run" was decided:
  whether the issue's own text records a run of the code that met the state it describes.
  All twenty issues were filed from the 2026-10-31 repository review sweep and cite source text;
  none records such a run.
  Issue 5496 cites a recorded real install refusal of a different plugin (`dsh-rewind-plugin`),
  which shows the loader's gate exists but is not a run of `search-fetch-dsh-plugin`.

### 1955: regions: //region markers state a name only, no purpose or explanation

- Finding:
  holds.
  `package/agent-harness-shared/advisor/src/advisor-client.ts` still carries bare `//region Types` (line 52)
  and `//region Public API` (line 229).
  At `origin/main`,
  `package/**` holds 10,971 `//region` markers,
  402 of them with an explanation after a colon and 10,569 with a bare name,
  against the 5,843 bare and 303 explained the issue counted;
  `//endregion` markers number 10,917,
  of which 71 carry an explanation.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  a house-style and grep-hygiene defect.
- Turns: 4.

### 2311: renderers: identical helper bodies duplicated across locale modules with no shared owner

- Finding:
  holds.
  `nounPlural` is still byte-identical between `package/i18n-compose/core/src/locale/en/render-np.ts:31`
  and `package/i18n-compose/core/src/locale/ca/render-np.ts:32`;
  the other cited functions still stand at the same files and lines:
  `renderComplement` at `en/render-vp.ts:297` and `en/render-fragment.ts:103`,
  `renderOptionalObject` at `en/render-sentence-helpers.ts:51`,
  `ca/render-sentence-helpers.ts:50` and `zh/render-sentence.ts:45`,
  and `renderTimeOperand` in the three `render-adverbial.ts` modules.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  duplication without a shared owner.
- Turns: 4.

### 2316: counted nouns: count flows to output unvalidated (negative, fractional, NaN all render literally)

- Finding:
  holds.
  `package/i18n-compose/core/src/locale/zh/render-np.ts:43` and
  `package/i18n-compose/core/src/locale/en/render-np.ts:145` still interpolate `String(count,)` and
  `String(phrase.count,)` directly,
  and a search of `package/i18n-compose/core/src` finds no `Number.isInteger`,
  `Number.isFinite`,
  `isNaN` or range check on a count,
  only the countability check `assertCountableNoun`.
- Evidence:
  reader's observation;
  the issue cites source text only and records no run of a negative,
  fractional or `NaN` count.
- Loss:
  a wrong result a user meets;
  a bad count from a caller renders as literal garbage text
  such as `-1 cats` or `NaN cats` instead of throwing a vocabulary error.
- Turns: 5.

### 2388: constants.ts: region markers written as '// region', repo style is '//region'

- Finding:
  holds.
  `package/zip-writer/core/src/constants.ts` still writes `// region Header signatures` at line 10,
  `// endregion` at line 27,
  `// region Header sizes` at line 29 and `// endregion` at line 46.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  tooling and greps keyed on `//region` miss this file.
- Turns: 3.

### 2479: matrix(), the exported entry point, and the exclude-matching logic have zero test coverage

- Finding:
  holds,
  with one detail made stale by later work.
  `package/test-harness/core-matrix/src` still has no `matrix.unit.test.ts`,
  and no unit test imports `./matrix.ts` (only `src/index.ts` re-exports `matrix`).
  The task definitions no longer run five test files:
  `mise.toml` `[tasks.test]` lists 15 and `task.ts` lists 11,
  none of them testing `matrix.ts`.
- Evidence:
  reader's observation;
  the issue cites the file list and task definitions.
- Loss:
  nothing a user meets today;
  a regression in `matrix()` or the exclude predicate would silently
  skip combinations and the package would still pass,
  so a wrong result could reach a user later.
- Turns: 3.

### 2538: process spawning: prelude runTestFiles shells out to the mkdir binary twice although mkdirSync is already destructured in the same prelude

- Finding:
  holds at a moved location.
  The prelude now lives in `package/monorepo-task/cli/src/task-script-prelude.ts`:
  line 8 still destructures `mkdirSync`,
  while lines 113 and 116 still call `execFileSync('mkdir', ['-p', '-m', '700', ...])`.
  `package/monorepo-task/cli/src/run.ts` no longer holds the prelude.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  two unnecessary process spawns per task run,
  a PATH dependency on the `mkdir` binary,
  and `mkdir` chatter in task output.
- Turns: 3.

### 2922: advisor-client: extractAdvisorText hand-duplicates the context-user text-block join loop

- Finding:
  holds.
  `extractAdvisorText` stands at `package/agent-harness-shared/advisor/src/advisor-client.ts:592`
  with the same `textParts` loop at lines 598 to 604,
  and `userMessageText` keeps its copy at `package/agent-harness-shared/advisor/src/context-user.ts:81` to 87.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  duplication without a shared owner.
- Turns: 3.

### 2988: db: the migration runner cannot migrate, only create

- Finding:
  holds.
  `runMigrations` in `package/done/variant-postcss/src/lib/db/migrations.ts` still runs only
  `MIGRATION_TABLES_AND_INDEXES` (`CREATE TABLE IF NOT EXISTS` and `CREATE INDEX IF NOT EXISTS`) and `tryEnableFts`;
  a search of `package/done/variant-postcss/src/lib/db` finds no `ALTER TABLE`,
  `PRAGMA user_version` or `schema_version`.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets today;
  a future column or constraint change would silently never reach an existing `data/done.db`,
  so the loss is silent schema divergence when such a change lands.
- Turns: 3.

### 3046: lock.ts uses TSDoc-delimited /** */ blocks for mid-function local-variable comments

- Finding:
  holds.
  `findSocketOwnerPid` at `package/hall-monitor/daemon/src/infra/lock.ts:242` still documents local
  `const` and `let` bindings with TSDoc `/** */` blocks mid-function,
  including `line`,
  `fields`,
  `inode`,
  `fds` and `link`.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  a comment-style rule violation.
- Turns: 4.

### 3337: tests: only parsers and the diff are covered; every adb-touching and prompt module ships untested

- Finding:
  holds.
  `package/android-exempt-unused/cli/src` still holds only two test files,
  `changes.unit.test.ts` and `parse.unit.test.ts`,
  and no test file in the package mentions `runAdb`,
  `applyChanges`,
  `pickDevice`,
  `listDevices`,
  `isExemptedViaGet`,
  `setAutoRevoke` or `listExempted`.
- Evidence:
  reader's observation;
  the issue cites the file list and the two test names.
- Loss:
  nothing a user meets today;
  the adb error mapping and prompt cancel handling have no guard,
  so a regression there would reach a user.
- Turns: 4.

### 3572: fuzz tests: panics() helper duplicated verbatim in two modules of one crate

- Finding:
  holds.
  `panics` is still defined in both `package/jsonc-edit/core-rust.fuzz/src/invariants_tests.rs:74` and
  `package/jsonc-edit/core-rust.fuzz/src/span_invariants_tests.rs:61`.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  a test helper's hook-swap race and any fix exist twice in one crate.
- Turns: 3.

### 4479: the dialectport porter chain emits dialect regex with no test coverage anywhere in the crate

- Finding:
  holds.
  `package/forbidden-strings/core.bench` still has no test file and no `#[cfg(test)]` or `#[test]` item,
  and its `mise.toml` declares `build`,
  `run`,
  `lint`,
  `lint:clippy` and `lock:members` with no test task;
  `src/caseexpand.rs` and `src/dialectport/portpass.rs` still stand.
  The traced example rule `w4-fs-sidecars-006` named in the issue no longer appears in the tree
  (`git grep` finds no match),
  so that case cannot be re-checked under that name.
- Evidence:
  reader's observation;
  the issue cites source files and a file listing,
  and the "traced example" is the filer's claim with no run captured in the issue.
- Loss:
  nothing a user meets today;
  a silent semantic mis-port would pass the compile and count gates and ship wrong forbidden-strings rules.
- Turns: 6.

### 4809: operation-lock.ts: lockPath is rebuilt character-by-character into an identical string, a no-op dressed as a boundary defense

- Finding:
  holds.
  `claimOperationLock` in `package/wg/cli-quicker/src/operation-lock.ts` still builds `pathUnits` one UTF-16
  unit at a time from `lockPath` in a `while` loop and joins it back into `commandLockPath`,
  under the same "Primitive path snapshot passed through unresolved spawn boundary" comment.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  a no-op rebuild with misleading comments.
- Turns: 3.

### 4995: main.ts and session.ts: four detached async wrappers and two byte-identical catch-log helpers, with no owner for either shape

- Finding:
  holds in part.
  Two of the four detached wrappers have become plain `async function` declarations called through `void`:
  `createActivatedMainWindow` (`package/file-manager/variant-electron/src/main.ts:347`,
  called at line 365) and `startFileManagerAppTask` (line 425,
  called at line 447);
  the other two remain as `void (async function ...)` wrappers
  (`observeStateTask` at `main.ts:207` and `openEntryTask` at `session.ts:402`).
  The two byte-identical catch-log helpers still both exist:
  `logActivationCreateError` at `main.ts:334` and `logStartupError` at `main.ts:408`.
  The package now has unit test files,
  but none mentions either helper.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  duplication without an owner.
- Turns: 6.

### 5025: llama.ts: llama-server output is discarded, so a failed start reports only a generic health timeout

- Finding:
  holds.
  `package/hall-monitor/daemon/src/analyze/llama.ts` still spawns with
  `stdio: ['ignore', 'ignore', 'ignore']` (lines 276 to 279),
  and `waitForHealth` still throws only
  `llama-server failed to become healthy within ${MAX_HEALTH_POLLS} polls` (line 525).
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  time;
  an operator meets an unexplained timeout and must dig for the cause that llama-server wrote to a discarded stderr.
- Turns: 3.

### 5087: core/RelPath.kt: the "meaningful path segment" rule is hand-written in three files, and RelPath alone spells it four times

- Finding:
  holds.
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/RelPath.kt`
  still has `normalComponents` (lines 43 and 44),
  `isMeaningful` (line 54),
  and the hand-written segment walks in `CommonPrefix.add` (lines 112 to 135) and `relativeOf`
  (lines 176 to 188);
  `FolderIndex.kt` still repeats the rule in `splitSegments` with the comment saying `RelPath.kt` keeps its
  splitter private;
  `SearchIndexBatch.kt` still walks segments by hand around line 178.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  one rule has five implementations.
- Turns: 4.

### 5237: mise.toml: nothing tests the shim load-time copy or its exports map, and the only type-checked file is the three-line declaration

- Finding:
  no longer holds.
  Commit `dc632ff21b` (2026-11-09T21:40:24-05:00) added `index.unit.test.ts` to
  `package/pnpm-override/shim-readable-stream`,
  added the `test:unit` task to its `mise.toml`,
  and put `index.unit.test.ts` in the `tsconfig.json` `include`.
  The test asserts the ESM named surface against `node:stream`,
  a link-time child import,
  the default `Readable` through both loaders,
  the CommonJS surface,
  and that every `./lib/_stream_*.js` subpath the
  manifest exports resolves by package name to the matching `node:stream` class.
  Residual:
  the `tsconfig.json` `include` is still `["index.d.cts", "index.unit.test.ts"]` and no `checkJs` is set,
  so `index.cjs` itself is still not type-checked;
  the suggested type-checking half is unbuilt.
- Evidence:
  reader's observation of the package's files and history.
- Loss while it stayed:
  nothing a user meets today;
  a renamed lib file or dropped exports entry would have surfaced only when a consumer app loaded `winston-transport`.
- Turns: 5.

### 5496: search-fetch dsh-plugin: manifest lacks the engines.dsh compatibility gate the sibling dsh plugins declare

- Finding:
  holds.
  `package/search-fetch/dsh-plugin/package.json` still has no `engines` field.
  The sibling plugins `package/dsh-plugin/advisor`,
  `package/dsh-plugin/neuralwatt` and `package/dsh-plugin/qwen-token-plan-individual` pin `engines.dsh` to `0.2.2-rc.3`
  (moved from the `0.2.1-rc.5` the issue quoted),
  while `package/dsh-plugin/cost-dismissal` also lacks the field.
- Evidence:
  reader's observation of the manifest;
  the loader's gate behaviour rests on the recorded real
  install refusal of a different plugin in `doc/audit/tech-dsh-rewind-vet-2026-10-20.md`.
- Loss:
  nothing a user meets today;
  a future dsh release could load this bundle with no compatibility check,
  and the inserted `dsh-mcp-client` keys are host-version-sensitive.
- Turns: 5.

### 5803: descriptor: oxlint disable-next-line sits between the TSDoc block and the documented `then` declaration

- Finding:
  holds.
  `package/test-harness/core/src/descriptor.ts` still places
  `// oxlint-disable-next-line no-thenable -- ...` directly between the TSDoc block and the
  `then<R1 = T, R2 = never,>(` declaration around lines 118 to 120.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  a documented-declaration comment rule violation.
- Turns: 3.

### 5810: src/index.ts: four deprecate-Optique TODO comments with no tracking reference

- Finding:
  holds.
  `package/backup-path/cli/src/index.ts` still carries four `TODO: deprecate Optique` comments:
  one inside the module TSDoc and three above the three `@optique/*` imports.
- Evidence:
  reader's observation;
  the issue cites source text only.
- Loss:
  nothing a user meets;
  untracked TODO debt.
- Turns: 3.
