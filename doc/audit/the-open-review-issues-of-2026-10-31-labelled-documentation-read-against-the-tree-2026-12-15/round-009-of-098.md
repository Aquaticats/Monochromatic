# Round 009 of 098 documentation review with lost-while-it-stays classes

This file records the review of the twenty open `documentation` issues of round 009 of 098 against today's `origin/main` tree,
with a verdict,
evidence,
real-run status and lost-while-it-stays class for each issue.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
This review cites no owner acceptance,
rejection or requested edits;
the owner's choices of 2026-12-15 set only the read and close policy.

Every verdict rests on reading the named paths with `git show origin/main:<path>` and `git grep` at `origin/main`;
no repository file was changed and nothing was posted to GitHub.
Real-run status is judged by the issue's own evidence:
none of these twenty issues reports a real run meeting its state,
so each entry reads `a reader's observation`.

## Counts

- `holds`: 19.
- `no longer holds`: 1.
- `cannot tell`: 0.

## Entries

### Issue 2159

Verdict:
`holds`.
Evidence:
`package/shell-argument/core/src/character-set.ts:2` reads "Decimal digits.",
line 7 reads "Ascii letters and decimal digits."
and line 12 reads "Ascii letters and the underscore.";
the file records no validator use and no reason for the digit and underscore differences.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The docs still state only what each set holds,
so rule `TD6` and the `Ascii` spelling break while no caller or reader is misled.

### Issue 2161

Verdict:
`holds`.
Evidence:
Both appendices state the entries are "at its newest stable version on 2026-09-17",
yet `doc/audit/tech-meow-cache-key-hash-vet-2026-09-17-600031ed/screening-crates.md:8239` reads "- `fsqlite-mvcc` 0.4.4:"
while `doc/audit/tech-meow-cache-key-hash-vet-2026-09-17/screening-crates.md:3555` reads "- `fsqlite-mvcc` 0.4.0:",
and the same split remains for `kache` (0.23.1 at line 10464 against 0.23.0 at line 4551),
`nanobook` (0.18.1 at line 13797 against 0.18.0 at line 5702) and `sz-orm-crypto` (7.3.0 at line 21410 against 6.2.0 at line 8701),
with the recorded outcomes also differing,
for example category mismatch at line 8240 against `HC1` at line 3556.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader relying on either appendix for a crate's version or outcome reads a record that cannot both be right for the same date.

### Issue 2163

Verdict:
`holds`.
Evidence:
`doc/audit/bad-glm-resharp-fuzz-2026-06-10/bug-01-reentrant-union-panic-v0.6.12.md:57` reads "The `compile` target did not find it because the `compile`",
line 58 continues "target's option-sweep does not produce the exact pattern shape that triggers",
while `doc/audit/bad-glm-resharp-fuzz-2026-06-10/README.md:135` reads "counted separately because the `compile` target's option-sweep triggers" and line 136 reads "it differently (direct recursion vs `diff_regex`'s generated pattern)."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader deciding whether the compile target's option-sweep triggers BUG-1 gets one of two mutually exclusive answers.

### Issue 2164

Verdict:
`holds`.
Evidence:
`doc/audit/bad-glm-resharp-fuzz-2026-06-10/README.md:70` heads "## Root-cause bug index (10 confirmed)" and lines 72 to 148 list `BUG-1`,
`ARM64-BUG-1` through `ARM64-BUG-7`,
`BUG-1 (suppressed)` and `BUG-4 suppressed (not fixed)`,
while lines 290 to 293 close with "Total distinct root causes:
10 (4 new ARM64-specific,
1 BUG-1 regression from 06-04,
5 suppressed-not-fixed from 06-04)."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The closing accounting cannot be derived from its own index,
so a reader checking the totals gets a wrong count of ARM64-specific and suppressed entries.

### Issue 2167

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-19/README.md:148` reads "- Anchor-extended denotational oracle (`tools/anchor_denot.rs`),"
and `doc/audit/resharp-fuzz-2026-06-19/coverage-and-limits.md:37` reads the same,
while the tracked file is `doc/audit/resharp-fuzz-2026-06-19/tool/anchor_denot.rs`,
with no `tools/` directory in that tree.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader opening the oracle path the docs name finds no such file.

### Issue 2168

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-19/README.md:21` announces "THREE new live correctness bugs were found",
while eight places still say two:
`doc/audit/resharp-fuzz-2026-06-19/method-and-oracles.md:48` reads "Both findings this campaign reports are in the accepted superset,",
line 128 reads "the lane that found both bugs",
line 174 reads "converged on the two findings";
`lean-differential.md:91` reads "The two findings this campaign reports";
`self-consistency.md:22` reads "found both of the campaign's findings.";
`verification-vs-2026-06-11.md:99` reads "(the two findings here)";
`coverage-and-limits.md:14` reads "Both findings reproduce byte-identically";
`ieviev-positions.md:95` reads "the two new findings";
and `tool/anchor_denot.rs:5` reads "where both live bugs".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of those lane sections gets the wrong count of the campaign's findings.

### Issue 2169

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-19/method-and-oracles.md:71` reads "The only artifacts produced anywhere were three slow-units (one `compile` and one `match_invariants` on x86,",
line 72 reads "one `match_invariants` on M1),",
while `doc/audit/resharp-fuzz-2026-06-19/compile-cost-recheck.md:63` reads "The only artifact produced by the in-tree libFuzzer lanes across both arches was" and line 64 reads "a single `compile` slow-unit (not a crash):",
and `README.md:123` reads "the only artifact is one `compile` slow-unit".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The two artifact inventories disagree,
so a reader checking how many artifacts the campaign produced gets a wrong answer.

### Issue 2170

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-19/bug-find-all-false-negative-inter-end-anchor-alternation.md:196` reads "cargo run --release --bin anchor_denot          # the lane that found it (RESHARP-INCONSISTENT line)",
while the documented symptom at line 30 is `find_all=[]   is_match=false` and lines 172 and 173 state those "AGREE" and the contract "HOLDS";
`doc/audit/resharp-fuzz-2026-06-19/tool/anchor_denot.rs:423` computes `resharp_consistent` and line 424 selects "model-suspect (resharp find_all==is_match)" when consistent.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following the reproduce instruction,
a reader greps for a tier label the tool does not emit for the documented symptom and can miss the finding.

### Issue 2172

Verdict:
`holds`.
Evidence:
`package/throws/core/src/index.ts:6` reads "in ordinary control flow,
and prefer `module-or-throw` validators when the" while line 11 names `@monochromatic-dev/throws-core`;
`package/throws/core/README.md:42` heads "## Relationship to module-or-throw",
line 44 names `@monochromatic-dev/or-throw-core`,
and `package/watch-restart/cli/HANDOVER.implementation-state.md:14` records the rename.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The current package name stands beside the retired one in both files,
so no command or path fails and only rule `WR6` breaks.

### Issue 2173

Verdict:
`holds`.
Evidence:
`package/throws/core/README.md:12` reads "- `throws(error: Error): never`:"
while `package/throws/core/src/throws.ts:35` reads "export function throws(error:
ForeignBorrowed<Error>,):
never {",
and no line of the README names `ForeignBorrowed`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The documented contract accepts plain `Error` values and is behaviourally equivalent,
so no consumer call fails and only the written signature is less precise than the shipped type.

### Issue 2174

Verdict:
`holds`.
Evidence:
`package/throws/core/package.json:34` now reads "<https://github.com/Aquaticats/Monochromatic.git>" after commit `9bd54516b0`,
yet eight paused and deprecated manifests still carry the old spelling,
for example `package-paused/module/es/package.json:45` reads "<https://github.com/Aquaticat/Monochromatic.git>",
and `package-deprecated/mcp/nvim/package.json` and six other paused manifests match.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The old URL redirects to the same repository,
so no link fails and only the recorded canonical value is stale.

### Issue 2175

Verdict:
`no longer holds`.
Evidence:
Commit `147e1cf7da` added `package/monorepo-task/cli/README.md`,
which today at line 1 heads "# Monorepo task CLI" and at lines 3 and 4 reads "Runs the repository's existing task definitions in CI,"
and "where Mise is not installed.";
`package/monorepo-task/cli/mise.toml` is also tracked beside it.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The README and `mise.toml` exist today,
so the package-completeness gap the issue describes is gone.

### Issue 2212

Verdict:
`holds`.
Evidence:
`package/function-arity/core/README.md:41` reads "- Source-only.",
line 42 reads "No build step;"
and line 43 reads "consumers import directly from `src/index.ts`.",
while `package/function-arity/core/package.json:8` reads `"module": "dist/final/neutral/index.mjs",` and lines 10 to 12 map the `"."` export to `dist/final/neutral/index.d.mts` and `dist/final/neutral/index.mjs`,
with `mise.toml:37` defining `buildAndTest` as "Build the neutral bundle,
then run every *.unit.test.ts against the built dist".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer following the design decision expects source to be the import surface while importing the bare package name resolves to the built bundle.

### Issue 2214

Verdict:
`holds`.
Evidence:
`package/numeric-format/core/README.md:17` opens `<table>` for the Exports section and line 140 opens `<table>` for the `formatTrackedDuration` magnitude ladder,
both against rule `MD5`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Both tables render and convey the same content,
so only rule `MD5` breaks and no reader is misled.

### Issue 2217

Verdict:
`holds`.
Evidence:
`package/observable/core/src/create-observable-async.ts:40` carries "/* oxlint-disable eslint/require-await,
typescript/require-await -- async wrapper enables top-level await of construction even though construction itself is synchronous */" and line 95 re-enables the rules,
while `git grep` over Markdown files finds no document naming this suppression;
`package/observable/core/README.md` describes `createObservableAsync` but not the suppression.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The inline comment already states the reason and no reader or caller is misled;
only the documentation rule `LN3` is unmet.

### Issue 2222

Verdict:
`holds`.
Evidence:
`doc/agent/issue-tracker.md:21` reads "- **List issues**:",
line 22 carries the command,
and line 23 reads "with appropriate `--label` and `--state` filters."
flush left,
while the sibling continuation at line 13 is indented three spaces.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The sentence still reads in order and only the rendered bullet layout changes.

### Issue 2223

Verdict:
`holds`.
Evidence:
`doc/agent/issue-tracker.md:22` is a 165-character line whose inline code span is the whole `gh issue list --state open --json number,title,body,labels,comments --jq '[.[] | {number, title, body, labels: [.labels[].name], comments: [.comments[].body]}]'` command,
and `doc/agent/regression-suite.md:196` is a 144-character line whose inline code span is the `terminal-exec --hold --title='Codex targeted verification' --dir=<checkout> -- bash /tmp/run-codex-targeted-verification.sh` command.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Both commands remain readable and copyable as spans,
so only rules `MD1` and `MD8` break.

### Issue 2233

Verdict:
`holds`.
Evidence:
`package/pipe/core/src/run.ts:167`,
`package/pipe/core/src/pipe-async.ts:153` and `package/pipe/core/src/piped-async.ts:138` each read " @returns promise resolving to final pipeline output",
contrary to rule `TD7`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The text still describes the returned value accurately and only restates the Promise wrapping that `TD7` forbids.

### Issue 2234

Verdict:
`holds`.
Evidence:
`package/test-harness/core-sandbox/src/sandbox-slot.ts:27` reads "@returns active slot,
or undefined when ordinary Sinon may handle this property",
while line 40 types the result as `MethodSlot | typeof NO_METHOD_SLOT` and lines 79 to 84 return either a slot or `NO_METHOD_SLOT`,
never `undefined`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller writing the documented `undefined` check gets a check that never fires while `NO_METHOD_SLOT` is returned.

### Issue 2237

Verdict:
`holds`.
Evidence:
`package/linter/monochromatic-lint-closure/README.md:408` reads "`src/declaration.rs` carries the only suppression,",
while `package/linter/monochromatic-lint-closure/src/test_scratch_tests.rs:8` carries a second suppression,
`#[expect(clippy::disallowed_methods, reason = "compares against the banned location without writing there")]`,
on a test at line 12 calling `std::env::temp_dir()` at line 14 (the file renamed from `src/test_scratch.rs`).
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader auditing the package's suppressions from the README misses the second one and must search the source to find it.
