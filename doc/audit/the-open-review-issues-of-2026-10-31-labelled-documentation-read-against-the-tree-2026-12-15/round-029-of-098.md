This file records the verdicts,
evidence and loss classes for the twenty open documentation issues of round 029 of 098 from the 2026-10-31 repository review,
read against `origin/main` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.

## Counts

`holds`: 20.
`no longer holds`: 0.
`cannot tell`: 0.

## Entries

### Issue 3146

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-carena-reading-2026-09-02.md:70` still reads "That is the semantic-wrap stage (`src/semantic-wrap.ts`,"
with no moved note,
while the tracked file is `package/translation-repair/typography/src/semantic-wrap.ts:1`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited path is not there,
so a reader who follows it gets a missing path and must search the repository;
the wrong path costs more than the search alone.

### Issue 3147

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-corpus-overlap-measurement.md:9` still reads "Fallback remains `1` until this measurement is read."
and line 153 still reads "Proceed to remaining decision arms at built-in grace.",
while `doc/decision/translation-repair-pass-overlap.md:3` records the decision taken 2026-09-06 on four matched pairs and the planning doc lists `Zha_Ke` only as a pair to run at line 60.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document states the landed fallback is still one and the measurement unfinished,
so a reader gets the wrong default and wrong status.

### Issue 3148

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-coverage-measure.md:90` and line 96 still list `writeWidthReport` and `unitSourceChars` as open work,
while `package/translation-repair/bench/src/corpus-run/editor-width-report.unit.test.ts:197` calls `writeWidthReport` and `unitSourceChars` appears nowhere in the code at `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader auditing remaining coverage work must search for code that no longer exists and verify a function that already has a test;
nothing they run returns a wrong output.

### Issue 3149

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-coverage-measure.md:4`,
line 16,
line 99 and line 267 still cite bare `#231`,
`#208`,
`#209`,
`#80`,
`#68`,
`#107` and `#126` with no ledger or tracker namespace named.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following any of these numbers to the repository tracker lands on an unrelated issue,
so the reader gets the wrong reference.

### Issue 3150

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-coverage-measure.md:385` still reads "`censusEntry` in `corpus-run/slice-census-entry.ts` already takes `pin = RUN_CORPUS_PIN` as a defaulted parameter,"
and lines 386 to 387 still quote "passed rather than read so this is testable against a throwaway clone instead of the unlicensed one";
at `origin/main`,
`censusEntry` is exported at `package/translation-repair/slice-cache/src/corpus-run/slice-census-entry.ts:443`,
but its `pin` is a required object field and its TSDoc lacks that sentence.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited defaulted parameter and quoted sentence do not match the source,
so the justification cannot be checked as written and the description of the code is wrong.

### Issue 3151

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-coverage-measure.md:31`,
line 47,
line 65,
line 117,
line 177,
line 254,
line 365 and line 423 still carry unbackticked ALL-CAPS emphasis such as `ONE`,
`DIRECT`,
`CODE`,
`BRANCH`,
`ONE BRANCH PER FUNCTION`,
`FOUR`,
`TALLY.` and `ONE` outside code fences.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wording breaks rule `WR3` only,
the meaning stays clear and nobody is misled.

### Issue 3153

Verdict:
`holds`.
Evidence:
`package/fs-path/core/README.md:1` reads "`# module-fs-path`" and `package/fs-path/core/DECISIONS.md:1` reads "`# module-fs-path decisions`",
while the README body at line 120 imports `@monochromatic-dev/fs-path-core` and `package/fs-path/core/CHANGELOG.md:15` records the rename from `@monochromatic-dev/module-fs-path`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The titles name a deprecated package the install section no longer ships,
so a reader skimming the heading gets the wrong package name.

### Issue 3158

Verdict:
`holds`.
Evidence:
`doc/audit/em-dash.md:77` and line 87 still report 91 and 369 files in the summary,
while section A from line 187 has 87 file headings and section C from line 1069 has 365 file headings on `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The summary's file counts disagree with its own catalog,
so a reader trusting the summary gets wrong numbers.

### Issue 3159

Verdict:
`holds`.
Evidence:
`doc/audit/em-dash.md:185` still reads "The remaining `forbidden-strings` rule to prevent regressions is tracked in a separate follow-up issue."
with no issue number or link.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search the tracker to find the follow-up issue instead of following a named reference.

### Issue 3160

Verdict:
`holds`.
Evidence:
`doc/audit/every-volume-guard-is-blind-to-one-model.md:15` says "Every model was asked exactly 120 times,",
line 52 records "98 completed,"
beside line 53 "21 abandoned,",
line 63 says "across all 100 of its completed streams in this run.",
and line 268 says "104 of 106,"
beside denominators of 127 at lines 271 to 284;
the counts 98,
100 and 106 remain unreconciled.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document presents three inconsistent completed-stream counts and denominators that contradict its own premise,
so a reader relying on its central counts gets wrong numbers.

### Issue 3161

Verdict:
`holds`.
Evidence:
`doc/audit/every-volume-guard-is-blind-to-one-model.md:69`,
line 98,
line 193 and line 408 still cite bare `#211`,
`#156`,
`#215` and `#221` with no tracker namespace named.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader resolving the citations on the repository tracker lands on unrelated issues,
so the references give a wrong result.

### Issue 3162

Verdict:
`holds`.
Evidence:
`doc/audit/every-volume-guard-is-blind-to-one-model.md:74`,
line 81,
line 99,
line 166,
line 177,
line 359 and line 363 still cite bare paths such as `src/anthropic-delta-scan.ts`,
`src/stream-runaway-watch.ts`,
`src/stream-drain.ts`,
`src/stage-round.ts`,
`src/synthetic-client.ts` and `src/hyper-catalog.ts:73` with no moved note,
while the files now live under `package/translation-repair/provider-stream/src/`,
`package/translation-repair/provider/src/`,
`package/translation-repair/shared-contract/src/` and `package/translation-repair/stage/src/`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited paths are not there,
so a reader who follows them gets a missing path before searching.

### Issue 3163

Verdict:
`holds`.
Evidence:
`doc/audit/fallow-tools.md:38` and lines 285 to 286 still state that every config now uses the `tsdown.<platform>.config.ts` form,
and line 306 still globs `package/*/*/tsdown.*.config.ts`;
on `origin/main`,
`package/` holds 0 `tsdown.*.config.ts` files and 237 `rolldown.*.config.ts` files,
and the 9 remaining `tsdown.*.config.ts` files sit only under `package-deprecated/` and `package-paused/`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A re-runner following the resolution note and the glob finds no matching configs for active packages,
so the status statement and prototype instruction are wrong.

### Issue 3164

Verdict:
`holds`.
Evidence:
`doc/audit/fallow-tools.md:212` and line 213 still attribute the `tsdown.client.config.ts` and `tsdown.node.config.ts` split to `CLAUDE.md`,
and line 266 still calls the `.ts`-extension import form the preferred style per `CLAUDE.md`;
`CLAUDE.md` contains neither statement and its only `tsdown` mention is the tool name at `CLAUDE.md:1201`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document points a reader at a rule absent from `CLAUDE.md` and names a config convention the tree no longer uses,
so the attribution and instruction are wrong.

### Issue 3165

Verdict:
`holds`.
Evidence:
`doc/audit/fallow-tools.md:441` and line 442 and the cleanup sequence at lines 466 to 468 still state 4 truly dead deps,
18 unlisted dependencies and 6 misplaced devDep declarations,
while the Dead dependencies section at lines 153 to 162 names two dead packages and four misplaced ones,
and line 170 records that the original eighteen included ESLint and Vite toolchains that are no longer findings.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the cleanup sequence acts on counts that contradict the document's own enumeration,
so the plan and numbers are wrong.

### Issue 3166

Verdict:
`holds`.
Evidence:
`doc/audit/fallow-tools.md:490` to line 493 still direct capture under `/tmp/fallow-out` with `BUN_TMPDIR=/tmp`,
line 501 still sets `BUN_TMPDIR=/tmp`,
and line 504 still points to `/tmp/fallow-clone/fallow`,
against rules `ATH`,
`XTD` and `CLN`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A future agent following the present-tense instructions writes scratch and a clone to banned paths,
so the instructions are wrong.

### Issue 3167

Verdict:
`holds`.
Evidence:
`doc/audit/git-usage.2026-06-05.md:178` and line 179 still call 21 `package/claude-code-plugin/*/dist/final/...` files tracked and cite `.gitignore:322-328` as un-ignoring them;
on `origin/main`,
0 such files are tracked,
`.gitignore` has 333 lines,
and its lines 322 to 328 are CloudFront comments and negations with no `claude-code-plugin` entry.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document states a false present fact about tracked files and points at unrelated ignore lines,
so a reader gets a wrong account of the tree.

### Issue 3169

Verdict:
`holds`.
Evidence:
`doc/audit/bad-glm-resharp-fuzz-2026-06-10/README.md:3` still reads `> DO NOT TRUST THIS DIRECTORY.` as an ALL-CAPS banner rather than bold.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The warning still reads plainly,
and only rule `WR3` style is broken.

### Issue 3170

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/README.md:381` still says "The Lean leftmost-longest round left 8055 of 54000 pairs where rust returned a compile error",
and line 536 still says "Of 45928 comparable pairs (8055 rust compile rejections excluded),";
54000 minus 8055 is 45945,
so 17 pairs remain unaccounted for.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document states a comparable-pair total that its own arithmetic contradicts,
so a reader gets a wrong count.

### Issue 3171

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/README.md:572` still calls the headline BUG-15 "(the `\z\A` reversed-anchor crash and missed match)",
while the BUG-15 index entry at lines 162 to 164 records the missed empty match as a separate compile-time defect filed as BUG-26.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The same missed match is attributed to two bug numbers,
so a reader following the headline gets the wrong defect attribution.
