This file records the verdicts and loss classes for the open `documentation` issues of round 016 of 098.
It reads the repository at `origin/main` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
Every finding was read from `origin/main` with `git show` and `git grep`.
No real run of the project met any of the twenty states those issues describe.
Every entry therefore records `a reader's observation`.

## Counts

- The verdict `holds` was returned for 19 issues.
- The verdict `no longer holds` was returned for 1 issue.
- The verdict `cannot tell` was returned for 0 issues.

## Entries

### Issue 2486

Verdict:
`holds`.
Evidence:
`package/test-harness/core-matrix/README.md:38` reads `**Parameters:` and line 39 reads `**`.
The bold span still crosses the line break and renders literally under CommonMark.
The same split emphasis stands at `.agents/skills/dum-dum-non-ts/SKILL.md:80-82` and at `.agents/skills/troubleshooting-doc/SKILL.md:172-173`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The rendered README shows stray asterisks instead of bold text and misleads nobody.

### Issue 2487

Verdict:
`holds`.
Evidence:
`package/test-harness/core-matrix/src/types.ts:20` says the default is `*.unit.matrix.test.ts` in the calling package.
`package/test-harness/core-matrix/README.md:55` says the default is in the current directory.
`package/test-harness/core-matrix/src/matrix.ts:403` calls `discoverTestFiles(process.cwd(),);`.
`package/test-harness/core-matrix/src/discover.ts:20-21` says it searches recursively for files ending in `.unit.matrix.test.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer who relies on the README or TSDoc gets a default discovery scope different from the recursive walk the code performs.

### Issue 2489

Verdict:
`holds`.
Evidence:
`package/test-harness/core-matrix/src/host.ts:55-60` still returns `['run', '--allow-all', filePath]` for deno.
`package/test-harness/core-matrix/src/runtime.ts:114-115` still returns `${bin} run --allow-all ${filePath}`.
`package/test-harness/core-matrix/README.md` mentions `--allow-all` nowhere.
A `git grep` finds it only in those two sources and their tests.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A consumer must read the backend sources to learn that deno cells run with full host permissions.

### Issue 2491

Verdict:
`holds`.
Evidence:
`doc/planning/native-lfs-url-normalization-evaluation.md:1247-1267` still holds `## Handoff to the linter port`.
It still asks the reader to implement the function in `package/linter/monochromatic-lint` and to add a test that embeds the fixture.
The port landed in commit `c463961092d6c9cff98cc4634af9f94153e6f60c`.
`package/linter/monochromatic-lint/src/markdown_lfs_endpoint_tests.rs:75` reads `include_str!("../fixtures/lfs-url-parity.json")`.
Line 84 asserts 868 bases and line 123 asserts 73 configs.
The planning document never records the handoff as completed.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the handoff must search the linter package to learn that the work already landed and could otherwise repeat the step.

### Issue 2492

Verdict:
`holds`.
Evidence:
`doc/planning/naturalness-lane-reach.md:20` reads `This is a PROPOSAL` with a final period.
Line 28 reads `Eligibility runs on SLICES` with a comma.
Line 146 reads `READ THE DATE BEFORE THE FINDING` with a period.
Line 257 reads `THE LANE ITSELF IS HEALTHY NOW` with a comma.
The document still uses ALL-CAPS emphasis in many prose lines.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL-CAPS wording departs from rule `WR3` and misleads nobody.

### Issue 2493

Verdict:
`holds`.
Evidence:
`doc/planning/naturalness-lane-reach.md:40` reads `skipped, multi-line            691`.
Line 60 reads `Breaking those 702 multi-line PARAGRAPH blocks down:`.
The eleven-block difference still has no reconciliation in the document.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader re-deriving the census must search the document or the underlying data for which count is authoritative.

### Issue 2494

Verdict:
`holds`.
Evidence:
`doc/planning/nested-wayland-session.md:7` still reads `and the work is not built yet`.
The package exists at `origin/main` under `package/nested-wayland-session/cli/` with `Cargo.toml` and a full `src` tree.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the plan must check the tree to learn that the work is built and could repeat work the status calls unbuilt.

### Issue 2495

Verdict:
`holds`.
Evidence:
`doc/planning/one-sided-pairing-census.md:152` reads `The roster paired every source block and DECLINED TO PAIR the two English blocks`.
Line 283 reads `WHAT STILL HAS TO BE DECIDED` with a comma.
Line 481 reads `GFP RAN THREE TIMES` with a comma.
The document still uses ALL-CAPS emphasis in many prose lines beyond the three the scan flagged.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL-CAPS wording departs from rule `WR3` and misleads nobody.

### Issue 2497

Verdict:
`holds`.
Evidence:
`doc/planning/package-category-rebalance.md:277` still records `find packages -mindepth 3 -maxdepth 3 -name package.json` and the same for `mise.toml`.
Line 278 still records `find packages -mindepth 1 -maxdepth 1 -type d` for categories.
The repository root holds `package/` and no `packages` directory.
So the recorded command fails and cannot have produced the recorded counts.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who reruns the provenance command gets a missing-directory failure instead of the stated inventory.

### Issue 2499

Verdict:
`holds`.
Evidence:
`doc/planning/package-category-rebalance.md:678` reads `Measured line totals across the desktop and Android copies were:`.
Lines 680-687 still state `2,827` lines for `decode.rs` and `1,386` for `opus.rs` and `1,122` for `truepeak.rs` and `1,805` for `engine.rs` with no as-of note.
The two copies today sum to `3,283` lines for `decode.rs` and `1,571` for `opus.rs` and `757` for `truepeak.rs` and `2,388` for `engine.rs`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The section presents stale counts as current evidence of duplication pressure and a reader acting on the plan uses false totals.

### Issue 2500

Verdict:
`holds`.
Evidence:
`doc/planning/pi-advisor-dsh-variant.md:824` still reads `the in-flight series forked at 40eef920`.
`git rev-parse --verify 40eef920^{commit}` fails with `fatal: Needed a single revision`.
No commit on any ref starts with `40eef920`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who tries to inspect the cited fork point gets a failed lookup instead of the commit the document relies on.

### Issue 2501

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-axioms.md:5-6` reads `On 2026-10-15 the user raised the preparation-inclusive assessment budget to 15 seconds.` and `This supersedes the five-second deadline recorded in the historical decisions and measurements.`.
Line 966 still reads `The five-second preparation-inclusive deadline remains.` and line 951 reads `The five-second total user-visible budget remains unchanged.`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader or implementer cannot tell which budget is authoritative and can build against the superseded five-second deadline.

### Issue 2502

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-batched-assessment.md:443-446` still claims `The current protected file has 205 literal tagged rule headers`,
`31,421 bytes`,
and a recorded SHA-256.
`AGENTS.md` on `origin/main` today has 304 literal tagged rule headers and is `49,972` bytes with a different SHA-256.
The document still builds its 205-question sizing on the stale count at line 469.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document states false current measurements and its sizing of the rule inventory undercounts the protected file by a wide margin.

### Issue 2503

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-batched-assessment.md:547` still reads `The preparation-inclusive five-second total deadline remains unchanged.` with no superseded note beside it.
`doc/planning/pi-auto-mode-axioms.md:5-6` records that on 2026-10-15 the user raised the preparation-inclusive budget to 15 seconds and superseded the five-second deadline.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of this proposal alone plans against a stale deadline the project's own record superseded.

### Issue 2504

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-decision-model-trial-order.md:93` still reads `## Current ranking and limits` and line 96 still says `Perplexity remains first`.
Lines 5-8 of the same document record the exclusion of Perplexity and call the retained ranking historical.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The superseded section still presents an excluded model as the current first choice so a reader can follow a ranking that no longer matches the adopted direction.

### Issue 2506

Verdict:
`holds`.
Evidence:
`package/or-throw/core/README.md:360-362` still reads `Source-only. The package has no build step; consumers import directly from src/index.ts`.
`package/or-throw/core/package.json:8` maps the module to `dist/final/neutral/index.mjs`.
Lines 11-12 map the root export to the built `dist/final/neutral` files.
Lines 25-26 ship `dist/final`.
`package/or-throw/core/mise.toml:57-59` defines `buildAndTest` to build the neutral bundle before tests.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer who follows the README delivery model imports source and skips the build that the package exports and tasks require.

### Issue 2507

Verdict:
`no longer holds`.
Evidence:
Commit `fc46ccd063ab3173b741400c61061fba9c4b7a6c` ended it with the subject `fix(or-throw-core): reject non-plain objects in getSize`.
`package/or-throw/core/src/size.ts:55-63` now checks the value prototype and throws `Expected sized container` unless the prototype is `null` or `Object.prototype`.
`package/or-throw/core/src/empty-or-throw.unit.test.ts:61-62` and `nonempty-or-throw.unit.test.ts:59-60` assert that `WeakSet` and `WeakMap` throw.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The defect made `emptyOrThrow` and `nonemptyOrThrow` return a wrong result for weak collections contrary to the documented contract and the fix ended that state before this read.

### Issue 2509

Verdict:
`holds`.
Evidence:
`package/or-throw/core/src/function-or-throw.ts:33-39` still gives an `@example` with `const fn = functionOrThrow(handler,);` and `fn('boom',);`.
Line 43 types the return as `ExtractOrUnknown<T, (...args: readonly never[]) => unknown>`.
Because `readonly never[]` makes the parameter type `never` and calling `fn('boom',);` fails type checking with TS2345.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer who copies the documented example gets a compile error from the documented return type.

### Issue 2511

Verdict:
`holds`.
Evidence:
`package/or-throw/core/src/empty-or-throw.ts:39` still reads `Container length or undefined for non-container inputs; non-zero triggers the throw branch`.
`package/or-throw/core/src/nonempty-or-throw.ts:40` still carries the matching zero sentence.
`package/or-throw/core/src/size.ts:67` throws `Expected sized container, got ${typeof value}` and never returns undefined.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The internal comments invent an unreachable undefined return state and change no behaviour or consumer-facing contract.

### Issue 2512

Verdict:
`holds`.
Evidence:
`package/or-throw/core/src/satisfies-or-throw.ts:207-209` lists only `Error when predicate returns non-boolean result` and `Error when predicate throws its own error`.
Lines 260-264 and 287-292 still throw `Expected candidate to satisfy ...` on mismatch.
The async factory at lines 312-314 likewise omits that failure while lines 373-377 and 402-407 throw it.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A consumer scanning `@throws` must read the implementation to learn the primary satisfaction-failure error.
