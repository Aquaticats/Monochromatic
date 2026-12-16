# Round 046 of 098 documentation issues with verdicts and loss classes

This file records the reading of the 20 open `documentation` review issues of round 046 of 098
(3852,
3854,
3855,
3856,
3857,
3859,
3860,
3861,
3869,
3870,
3871,
3878,
3881,
3882,
3885,
3890,
3894,
3896,
3903, 3905) against `origin/main` at commit `6c9b1fce7c`
(2026-12-15T15:19:51-05:00),
with a verdict,
the evidence found in the tree,
whether a real run met the state,
and the loss class for each.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

Each issue was read from the exported issue texts of 2026-12-15,
and the code or document it names was read at `origin/main`;
no GitHub comment was read,
because every issue's line names `Comments: 0`.
For the three `package/dsh-plugin/cost-dismissal` issues whose evidence sits in `index.js`
(3870,
3878,
3881),
that file is gitignored by `.gitignore` rule `*.js` and absent from `origin/main`,
so it was read from the working copy on disk,
beside the tracked `README.md`,
`index.d.ts` and `cost-dismissal.unit.test.ts` at `origin/main`.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 3852

Verdict:
`holds`.
Evidence:
`doc/planning/forbidden-strings-em-dash.md:99` and line 100 still read
`- \`AUDIT.em-dash.md\` (533) — intentional self-violations` and
`- \`TODO.claude-code-words.md\` (117) — true positives`,
with em-dashes as separators in the planning doc's own bullet prose,
which rule `WR2` bans. Real run: `a reader's observation`. Lost while it stays: `nothing a user meets`. The text breaks rule `WR2` and no reader acting on the document is misled.

### Issue 3854

Verdict:
`no longer holds`.
Evidence:
commit `d884885f39e400f3fc774cb0e3f587b9219bd535`
(`docs(audit): replace em dashes in five authored audit lines`) replaced the em-dash,
and `doc/audit/bad-glm-resharp-fuzz-2026-06-10/bug-01-reentrant-union-panic-v0.6.12.md:84`
and line 85 now read `The developer claimed it was fixed but it was not;`
and `no commit between v0.6.9 and v0.6.12 touches the \`attempt_rw_union_2\` re-entrancy guard.`,
with no em-dash left in the file. Real run: `a reader's observation`. Lost while it stays: `nothing a user meets`. The finding was a punctuation rule `WR2` breach in authored prose and misled nobody.

### Issue 3855

Verdict:
`holds`.
Evidence:
`package/done/variant-postcss/src/client/component/toast-message.ts:21` still sets
`background-color: var(--red-bg);` in the component's only style block,
the class at line 42 carries no severity attribute or option,
`toast-message.ts:126` still shows `showToast('Task created successfully');` in the
`@example` of `showToast` (line 129),
and the only call site outside that doc example is the error path at
`package/done/variant-postcss/src/client/lib/api.ts:134` (`showToast(message,);`).
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the `@example` to show a success toast gets an error-red toast,
because the component renders only the error styling it hard-codes.

### Issue 3856

Verdict:
`holds`.
Evidence:
`doc/planning/rust-linter-oxlint-parity.md:764` still reads
`` `oxlint.config.ts:7` documents that oxlint's `extends` merges rules ONLY: ``,
with ALL CAPS `ONLY` used for emphasis,
which rule `WR3` bans in favour of bold.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The text breaks rule `WR3` and no reader is misled.

### Issue 3857

Verdict:
`holds`.
Evidence:
`package/done/variant-postcss/TODO.figma-audit.md:210` and line 211 still read
`shows "Type something...or select one of the categories.` and `" as hint text,`,
so the quoted UI string is still hard-wrapped inside its quotes and the closing quote renders literally,
against rule `MD8`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The rendered line break and stray quote are formatting from rule `MD8`,
and the quoted string's meaning is still plain.

### Issue 3859

Verdict:
`holds`.
Evidence:
`package/done/variant-postcss/README.md:30` still reads
`` `done-postcss` writes them in `src/client/mixins.css` with `@define-mixin` / `@apply` syntax. ``
while `package/done/variant-postcss/src/client/mixins.css:8` reads `@mixin --flex-center {`
(and every block in the file uses `@mixin`),
and `package/done/variant-postcss/README.md:45` still reads `` `src/server.ts` calls `buildCSS()` at startup ``,
while `package/done/variant-postcss/src/server.ts:11` imports `buildCss`
and line 144 calls `await buildCss({`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the README writes a mixin with the wrong at-rule or looks for a function name that does not exist,
so the instruction is wrong.

### Issue 3860

Verdict:
`holds`.
Evidence:
The cited line was rewritten by commit `67d8f1a229a58d41d946cde185b5ca2d956ec370`
to name `Why the narrow fix is unsound` (now `doc/planning/prefer-readonly-container-value-provenance.md:177`),
but the same document still points by relative position at line 161:
`Proposed after the redesign above was costed,`,
which rule `WR5` bans and which still names no heading or symbol.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The pointer is a wording rule `WR5` breach and a reader can still find the redesign section.

### Issue 3861

Verdict:
`holds`.
Evidence:
The cited sentence at line 271 was rewritten by commit
`dd263499fc7d20df93130e776df8482cb47ba7ae` to drop `recorded above`,
but the same document still points by relative position at line 6:
`and the reading below changes what the attempt should even be measured against.`,
which rule `WR5` bans and which names neither the heading `What the reading turned up instead` nor a symbol.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The pointer is a wording rule `WR5` breach and a reader can still find the section.

### Issue 3869

Verdict:
`holds`.
Evidence:
`package/fs-id/core/src/host-evidence.ts:24` to line 31 hold the TSDoc of the Promise adapter,
line 32 is
`// oxlint-disable-next-line typescript/strict-void-return -- promisify deliberately ignores Node execFile's ChildProcess return while adapting its callback`,
and line 33 is `const execFileAsync = promisify(execFile,);`,
so `disable-next-line` still sits between the TSDoc and its declaration,
against rule `LN6`.
The justification is still recorded in `doc/troubleshooting/oxlint-promisify-void-return.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The suppression stays justified and documented,
and only its placement breaks rule `LN6`.

### Issue 3870

Verdict:
`holds`.
Evidence:
`package/dsh-plugin/cost-dismissal/README.md:29` still reads `one pass per event over its \`reasoning\` blocks.`,
and `package/dsh-plugin/cost-dismissal/index.d.ts:18` still reads `Folded projection state:
reasoning-block count and the hits found so far.`,
while the implementation folds visible text too: the on-disk `index.js` line 281 reads `const isProse = typed.type === 'reasoning' || typed.type === 'text';`
and the tracked test `package/dsh-plugin/cost-dismissal/cost-dismissal.unit.test.ts:44`
to line 47 feeds one `reasoning` block and one `text` block and line 51 verifies
`verify(folded.textBlocks,).toBe(2,);`. `index.js` is gitignored by `.gitignore` rule `*.js` and not on `origin/main`;
the unit test on `origin/main` shows the folding behaviour on its own. Real run: `a reader's observation`. Lost while it stays: `a wrong result`.
Both the README and the declaration state the projection covers reasoning blocks only,
so a reader relying on either is wrong about what is hashed and flagged.

### Issue 3871

Verdict:
`holds`.
Evidence:
`package/fs-id/core/src/resolve-fs-id.unit.test.ts:129` to line 131 stack the TSDoc
`Queued command result selected before increment.` directly above a second TSDoc at line 132
to line 134 (`Current command result index advanced before queued error can throw.`) before the statement at line 135,
and line 143 to line 145 stack the same pair for `deviceNumber`
(`Queued device result selected before increment.` above line 146 to line 148) before the statement at line 149,
so two dangling `/** */` blocks still sit above statements,
against rule `TD2`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The duplicate comment blocks break rule `TD2` and change no code or behaviour.

### Issue 3878

Verdict:
`holds`.
Evidence:
The on-disk `package/dsh-plugin/cost-dismissal/index.js:150` and line 151 still read
`Resolves the shared shadow log path; the same file the Claude Code \`cctd\``
and `hook writes,
so one log covers both agent runtimes.`, naming a hook `cctd` that does not exist,
while `package/claude-code-plugin/cost-dismissal/package.json:7` declares `"cccd":
"./bundle/node/index.mjs"` and `package/dsh-plugin/cost-dismissal/README.md:7` names the `cccd` hook correctly.
`index.js` is gitignored by `.gitignore` rule `*.js` and absent from `origin/main`;
the tracked README and package.json carry the correct name. Real run: `a reader's observation`. Lost while it stays: `time`. A reader who looks up the twin hook by the JSDoc's `cctd` name finds no such hook and must
search for the real `cccd` one.

### Issue 3881

Verdict:
`holds`.
Evidence:
`package/dsh-plugin/cost-dismissal/index.d.ts:54` to line 62 still declare `costDismissalProjection` with only `key`,
`stateVersion`,
`init` and `apply`,
with no `stateSchema` member,
while the on-disk `index.js` line 294 to line 298 still build the object with `stateSchema,` at line 295.
`index.js` is gitignored by `.gitignore` rule `*.js` and absent from `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A TypeScript consumer of the declaration file is told the runtime member `stateSchema` does not exist,
so code that uses the real export fails to type-check.

### Issue 3882

Verdict:
`holds`.
Evidence:
The `@mutates` tags describing analyzer gaps for serialization reads remain at
`package/done/app/src/lib/ai/prompts.ts:27`,
line 29 and line 104,
`package/done/app/src/server/api/tasks.ts:61`,
`package/done/app/src/server/api/timer.ts:29`,
and `package/done/app/src/server/page/layout.ts:41` and line 72;
the quoted texts are still present,
for example `@mutates data - \`JSON.stringify\` may invoke \`toJSON\`,
getters,
or proxy traps.` at `layout.ts:41`. Rule `JCH` bans an `@mutates` tag for absent effects. Real run: `a reader's observation`. Lost while it stays: `nothing a user meets`. The tags break rule `JCH` and the functions never modify their arguments,
so no caller gets a wrong result.

### Issue 3885

Verdict:
`holds`.
Evidence:
`package/done/app/src/client/lib/inject-css.ts:4` and line 5 still read
`Each client entry script imports \`dist/css/styles.css\` as a text string` `(via \`with \{ type:
"text" \}\` import attribute) and passes it here.`,
with the example at line 12 still importing `'../dist/css/styles.css' with { type:
'text' }`, and `package/done/app/src/env.d.ts:1` still declares `declare module '*.css' {`.
No file under `package/done/app/src` imports a `.css` file:
every entry (`inbox.ts:17`, `in-progress.ts:16`, `search.ts:13`, `settings.ts:9`)
imports `globalStyles` from `./styles.ts`, `package/done/app/rolldown.client.config.ts:9` says `No import-attributes plugin needed:
h-css generates styles at runtime.`,
and `package/done/app/dist/css/styles.css` is not in the tree or on disk. Real run: `a reader's observation`. Lost while it stays: `a wrong result`.
A reader who follows the TSDoc example imports a stylesheet path that is not there,
so the instruction points at a dead mechanism.

### Issue 3890

Verdict:
`holds`.
Evidence:
`package/dsh-plugin/neuralwatt/README.md:114` still links
`` [`neuralwatt-rejects-developer-role.md`](../../doc/troubleshooting/neuralwatt-rejects-developer-role.md) ``
and line 125 still links
`` [`pi-ai-unset-reasoning-effort-dispatches-off.md`](../../doc/troubleshooting/pi-ai-unset-reasoning-effort-dispatches-off.md) ``;
the README sits three levels below the repository root,
so `../../doc` resolves to `package/doc`,
which does not exist in the tree,
while the targets live at `doc/troubleshooting/` and exist there,
and line 143 uses the correct `../../../doc/troubleshooting/dsh-rc5-profile-startup.md` depth.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both links point at a path that is not there,
so a reader following them reaches nothing.

### Issue 3894

Verdict:
`holds`.
Evidence:
`package/done/app/src/lib/db-migrations.ts:4` still reads
`Executed once at startup to ensure the schema is up to date.`,
while `runMigrations` at line 126 to line 129 runs only
`MIGRATION_TABLES_AND_INDEXES` (every statement at line 26 to line 66 is `CREATE TABLE IF NOT EXISTS`
or `CREATE INDEX IF NOT EXISTS`) and `MIGRATION_FTS` (line 77,
`CREATE INDEX IF NOT EXISTS tasks_fts ON tasks USING fts (...)`),
with no `ALTER TABLE`,
no version table and no `user_version` anywhere under `package/done/app/src/lib`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc promises a schema update guarantee the create-only runner cannot deliver,
so a reader trusting it expects a divergent database to be brought up to date.

### Issue 3896

Verdict:
`holds`.
Evidence:
`package/throws/core/README.md:1` still reads `# module-throws`,
while `package/throws/core/package.json:3` declares `"name": "@monochromatic-dev/throws-core"`,
and the README body at line 18 already imports `@monochromatic-dev/throws-core`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The title is a stale pre-rename alias,
while every instruction in the body names the current package,
so nobody following the document is misled.

### Issue 3903

Verdict:
`holds`.
Evidence:
`package/done/app/PLAN.md:216` still marks `### 1.2 Database schema and migration (~3h) **done**`,
line 223 still plans `Write FTS5 virtual table + sync triggers (insert/update/delete)`,
line 300 still shows `CREATE VIRTUAL TABLE tasks_fts USING fts5(` with triggers,
and `package/done/app/SPEC.md:483` still says `FTS5 search queries JOIN on \`tasks.rowid\`,`;
the implementation at `package/done/app/src/lib/db-migrations.ts:71` says `Unlike a SQLite FTS5 virtual table,
Turso's \`USING fts\` index method attaches`,
line 77 creates `CREATE INDEX IF NOT EXISTS tasks_fts ON tasks USING fts (title,
description,
tags);`, `package/done/app/src/lib/db/tasks-sql.ts:55` to line 59 queries `tasks` with `fts_match` and `fts_score`
and joins nothing,
and neither `PLAN.md` nor `SPEC.md` carries a note about the change. Real run: `a reader's observation`. Lost while it stays: `a wrong result`.
An implementer following `PLAN.md` or `SPEC.md` builds an FTS5 virtual table with triggers and a rowid join,
which is the wrong search layer for this tree.

### Issue 3905

Verdict:
`holds`.
Evidence:
`package/open-code-review-issue/cli/src/issue-render.ts:59` closes the TSDoc with ` */`,
line 60 is blank,
and line 61 declares `function renderSourceLocation({`,
so the doc block is still detached from its declaration,
against rule `TD2`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The blank line breaks rule `TD2` and the function still works as written.
