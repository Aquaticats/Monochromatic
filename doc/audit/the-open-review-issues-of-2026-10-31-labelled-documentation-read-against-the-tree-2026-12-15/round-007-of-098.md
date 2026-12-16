This file records the read of 20 open repository-review issues of round 007 of 098,
labelled `documentation`,
against `origin/main` at commit `b029a30ef9abf67b598fcc4fefdfbb124b09bcd2` on 2026-12-15:
one verdict,
the evidence,
the run state and the loss class for each issue.
The evidence rests on `git show origin/main:<path>`,
`git grep --line-number` and `git ls-tree` reads,
and no tracker query was allowed beyond `gh issue view --comments`,
whose count was 0 for all 20 issues.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it since.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 2040

Verdict:
`holds`.
Evidence:
`doc/planning/tsdown-removal.md:211` still reads:
"helpers are still owed before the package counts as complete (PKG).",
with `:210` naming the `package-externals` and `shebang-executable` helpers,
with the tests at `package/config/rolldown/src/package-externals.unit.test.ts`,
and at `package/config/rolldown/src/shebang-executable.unit.test.ts`,
both present on `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record states a completion condition that is already satisfied,
so a reader following it repeats existing work or reports the package incomplete.

### Issue 2041

Verdict:
`holds`.
Evidence:
`doc/planning/wall-clock-bound-test-remedies.md:465` still reads:
"Save as `.mjs` files anywhere and run with `node <file>` from the repository root's",
with no note about rule `NMJ`,
which requires `.ts` scripts instead of `.mjs`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The appendix breaks rule `NMJ` and misleads nobody,
since the probes it shows still run with `node` as written.

### Issue 2042

Verdict:
`holds`.
Evidence:
`doc/planning/tsdown-removal.md:220` to `:222` still queues a "Follow-up audit (separate from this migration):
shrink `dts` to packages whose dist types are actually consumed;
requires auditing the 268 bare-name workspace imports.",
and no other document or handover on `origin/main` names or owns that audit;
a tracker entry on GitHub was not checked,
because only `gh issue view --comments` was allowed.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The record breaks rule `QWD` by deferring work without an owner,
and no user meets a wrong result or waits on that audit.

### Issue 2046

Verdict:
`holds`.
Evidence:
`package/array-at/core/README.md:183` to `:186` still reads:
"Diagnostic factory return annotations are the wording seam:
runtime validation calls those factories,
while type-level validation reads their return types.
The compiler therefore prevents static and runtime message templates from drifting independently.",
while `package/array-at/core/src/array-at-types.ts:39` reads `? NonSafeIntegerDiagnostic<Index>`,
and `:55` reads `? EmptyArrayDiagnostic`,
and the dependent path in `package/array-at/core/src/type-index-resolution.ts:62` reads:
`ReturnType<typeof createNonSafeIntegerDiagnostic<Index>>`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the README's drift guarantee can edit either factory's return annotation unchecked,
so the static and runtime messages can drift for those two codes.

### Issue 2047

Verdict:
`holds`.
Evidence:
At `package/array-at/core/src/array-at-types.unit.test.ts:162` stands the suppression:
`// oxlint-disable-next-line eslint/no-loss-of-precision`,
with the inline reason "Type-level test verifies Infinity literal is diagnosed before arithmetic.",
a search of `origin/main` for "no-loss-of-precision" matches only that line,
and no `.md` document citing the rule and the value exists beside it.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The suppression breaks the documentation half of rule `LN3` and misleads nobody.

### Issue 2049

Verdict:
`holds`.
Evidence:
all 17 `//region` markers in `package/array-at/core/src` give a short label only,
for example `package/array-at/core/src/array-at-types.ts:23` reads "//region Diagnostic computation",
and `package/array-at/core/src/diagnostic-factories.ts:17` reads "//region Independent diagnostics".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The markers break the explanation rule `ST2` asks for and mislead nobody.

### Issue 2054

Verdict:
`holds`.
Evidence:
the 2026-10-18 tense-candidates narrative and the 2026-10-20 XingZ6015 narrative are still restated inline,
with per-file numbering,
for example `package/translation-repair/artifact/src/consolidate-key.ts:338` reads:
"25 covers the tense candidates (review of 2026-10-18)".
`package/translation-repair/lane-contest/src/lane-contest-key.ts:198` reads:
"10 covers the tense candidates (review of 2026-10-18)".
The XingZ6015 restatement stands at `package/translation-repair/artifact/src/consolidate-key.ts:348`,
`package/translation-repair/consistency/src/consistency-cache-version.ts:95`,
`package/translation-repair/lane-contest/src/lane-contest-key.ts:208`,
`package/translation-repair/repair/src/refine-slice-key.ts:254`,
`package/translation-repair/repair/src/repair-slice-key.ts:520`,
`package/translation-repair/shared-contract/src/page-title-cache-version.ts:48`,
`package/translation-repair/translate-lane/src/translate-document-contract.ts:323`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The duplicated narration is comment history that changes no key logic,
so a duplicate misleads nobody.

### Issue 2058

Verdict:
`holds`.
Evidence:
the same four-line example is still copied in three places:
`package/async-iter/core/README.md:43`,
`package/async-iter/core/src/index.ts:13`,
`package/async-iter/core/src/map-iterable-async.ts:49`,
each reading "const sizes = await mapIterableAsync({".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The three copies agree today and each shows the same working example,
so a duplicate misleads nobody.

### Issue 2059

Verdict:
`holds`.
Evidence:
`doc/planning/ide-gpu-snapshot-harness.md:511`,
`:555` and `:858` still read "Guard run (GFP)",
with no expansion in the document;
the abbreviation is defined only as rule `GFP` at `AGENTS.md:1716`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search the repository and find rule `GFP` in `AGENTS.md` to learn what the label commits to.

### Issue 2060

Verdict:
`holds`.
Evidence:
`doc/planning/ide-vello-buffer-sizes.md:45` still reads "A window 2000 pixels tall shows 83 rows,",
while `doc/planning/ide-gpu-snapshot-harness.md:1994` reads "A window of 2000 pixels shows 82 rows,",
and `:2374` reads "83 rows of 24 pixels do not fit a 2000 pixel window (82 rows show);".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the buffer-sizes argument takes 83 visible rows for a 2000 pixel window,
which the application measurement recorded as 82.

### Issue 2061

Verdict:
`holds`.
Evidence:
`doc/planning/ide-vello-text.md:3` to `:7` still reads:
"Status:
proposal,
measured on 2026-10-19,
nothing in `package/ide/app` was changed.
The recommendation needs the owner answers in the last section before any migration stage starts.",
while the same file records stages done at `:793`,
`:822` and `:852`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The status line instructs a reader that no migration stage may start while the same file records every stage done.

### Issue 2062

Verdict:
`holds`.
Evidence:
`doc/planning/issue-486-workspace-ts-source-imports.md:253` still reads "## Open questions",
and `:266` still reads `## Measurement design (round 4, in progress)`,
while `:432` reads "None open in this record."
and `:433` reads "The decision landed (`9509d2ef1`,".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The headings present settled questions as open and a finished measurement as in progress,
so a reader can reopen a decision the file records as landed.

### Issue 2063

Verdict:
`holds`.
Evidence:
`doc/planning/issue-659-coincidental-shape-framing.md:64` still reads "all OPEN at review time:".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL-CAPS word breaks rule `WR3` and misleads nobody.

### Issue 2064

Verdict:
`holds`.
Evidence:
`doc/planning/jsonc-edit-rust-port.md:301` to `:305` still reads:
"What remains open is the **adoption decision itself**",
and "no dependency,
product crate,
decision record or publication exists yet.",
and `:571` reads "Only then implement the product crate,",
while `:10` records foundation adoption granted on 2026-09-24,
and `:82` records the publication of `monochromatic-jsonc-edit` 0.1.0 on 2026-09-26.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The sections instruct steps the status records as already done and deny a decision record that exists.

### Issue 2065

Verdict:
`holds`.
Evidence:
`doc/planning/linter-selective-anonymous-functions.md:197` still reads:
"The mechanism is not built yet (`package/linter/monochromatic-lint/src` has no directive code).",
and `:9` still reads "so Change 1 and Change 2 below were never built for `monochromatic-lint`.",
while `package/linter/monochromatic-lint/src/directive_parse.rs` and its test files exist on `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The text states the linter has no directive code when the directive module and its tests are in the tree,
so a reader gets a false account of the mechanism.

### Issue 2066

Verdict:
`holds`.
Evidence:
`doc/planning/mise-removal-coverage.md:62` still reads:
"Doing too much at once at once produces software whose behaviors are unpredictable,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The doubled phrase is a wording defect that misleads nobody.

### Issue 2068

Verdict:
`holds`.
Evidence:
`doc/planning/mise-removal-coverage.md:941` still cites "`AGENTS.md:844-879`,",
a range that now holds rule `1SF` and rule `SXD` in `AGENTS.md`,
while the mise-run rule `CM3` sits at `AGENTS.md:1073` to `:1074`,
reading "All tasks via `mise run`;".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A verifier must search `AGENTS.md` for the mise-run policy because the cited range now holds unrelated rules.

### Issue 2069

Verdict:
`holds`.
Evidence:
`doc/planning/mcp-stdio-2026-07-28-upgrade.md:222` still reads:
"All four gaps recorded when this plan was written are now closed.",
and `:266` still reads "Every gap recorded when this plan was written is now closed.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The second sentence is a duplicate with no new information and misleads nobody.

### Issue 2071

Verdict:
`holds`.
Evidence:
`doc/planning/module-i18n-compose.md:258` to `:262` still reads:
"(`PIPELINE_GLOB = 'src/{lib,components,client}/**/*.ts'`) **does not include `src/i18n/`**",
"Widen the glob (or add a separate i18n fingerprint) before declaring the migration done.",
and "`ssg-test`'s `package.json` does not yet depend on `@monochromatic-dev/i18n-compose-core`.",
while `package/ssg/aquati.cat/src/lib/pipeline-glob.ts:25` reads:
"export const PIPELINE_GLOB = 'src/{lib,component,client,i18n}/**/*.ts';",
and `package/ssg/aquati.cat/package.json:12` lists that dependency,
and the same document records the migration landed at `:5` and `:44`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The section instructs a contributor to widen a glob and add a dependency the tree already has,
so following it acts on a false premise.

### Issue 2072

Verdict:
`holds`.
Evidence:
`doc/planning/module-i18n-compose.md:75` still names "├── locales/",
`:88` and `:89` call `zh/` and `ca/` the "same five-file split",
and `:199` repeats the `locales/<lang>/...` path,
while the package ships `package/i18n-compose/core/src/locale/` (singular),
with 12 files under `en/`,
10 under `ca/`,
and 6 under `zh/`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The shipped-layout tree names a `src/locales/` path that is not there and a file set that differs from what ships.
