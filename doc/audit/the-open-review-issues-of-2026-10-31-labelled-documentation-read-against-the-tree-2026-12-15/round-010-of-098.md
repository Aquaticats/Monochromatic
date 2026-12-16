# Round 010 of 098 documentation issues with verdicts and loss classes

This file classifies the twenty open `documentation` issues of round 010 of 098
against the repository tree at `origin/main` commit `b029a30ef9abf67b598fcc4fefdfbb124b09bcd2`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
nobody has checked it,
and the coordinating session decides what to do with each entry.
Every verdict and evidence quote was read from `origin/main` with `git show` and `git grep`.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 2239

Verdict:
`holds`.
Evidence:
`package/linter/monochromatic-lint-closure/README.md:318` reads "## Tests",
its inventory at lines 327,
333 and 345 names `verdict_tests.rs`,
`message_tests.rs` and `ui_tests.rs`,
line 87 reads "`src/own_source.rs` holds the decision with unit tests;",
and no line names `src/own_source_tests.rs` or `src/test_scratch.rs`,
both of which exist in `src/` on `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who wants to know what the tests cover must search the source tree to find the two omitted modules.

### Issue 2246

Verdict:
`holds`.
Evidence:
`package/hyperscript/core/src/html/index.ts:202` reads " @param tag - HTML tag name",
`package/hyperscript/core/src/dom/index.ts:115` reads " @param tag - HTML tag name",
and `package/hyperscript/core/src/xml/index.ts:127` reads " @param tag - XML element name",
while each `$` function takes one destructured options object and documents no `@param options`;
`html` and `dom` also omit `@param class`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Generated documentation presents positional parameters that do not exist,
so a reader following it calls the function with a signature that fails.

### Issue 2247

Verdict:
`holds`.
Evidence:
in `package/hyperscript/core/src/css/index.ts`,
the block documenting `$` closes at line 57 and `import {` starts at line 59;
in `package/hyperscript/core/src/html/index.ts`,
it closes at line 62 before `export const VOID_ELEMENTS` at line 67;
in `package/hyperscript/core/src/dom/index.ts`,
it closes at line 58 before `type ElementFromTag` at line 63;
and in `package/hyperscript/core/src/xml/index.ts`,
it closes at line 51 before `function escapeXml` at line 67.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Detached TSDoc blocks break rule `TD2` and document nothing,
while every `$` declaration still carries its own TSDoc block.

### Issue 2249

Verdict:
`holds`.
Evidence:
`package/hyperscript/core/src/css/disallowed-properties.ts:33` comments:
`// Shorthand properties: always use longhand`
and line 47 reads "| 'inset'",
while `.agents/skills/css/SKILL.md:137` reads "Single-axis or single-concept shorthands are fine:"
and line 142 lists "`inset`,"
among them.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
CSS written per the repository's own css skill is rejected by the type layer,
so the consumer gets a compile error.

### Issue 2253

Verdict:
`holds`.
Evidence:
`package/hyperscript/core/src/xml/index.ts:167` reads
"Flags whether the element has body content so the caller can choose between self-closing and the open/close pair.",
and line 169 declares `const hasContent` used by the `if (!hasContent)` check two lines later,
with no caller choosing anything.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The inaccuracy sits in a function-local comment and changes no caller-facing behavior or instruction.

### Issue 2254

Verdict:
`holds`.
Evidence:
`doc/planning/task-slice-comparison.md:29` reads "contract choice still open,"
and line 30 reads "no adoption performed.",
while line 1330 reads "Contract question answered 2026-10-29:"
and line 1340 reads "The adoption answer came 2026-10-29:".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the opening status is told the decision is open and must search the long document to find the recorded answer.

### Issue 2255

Verdict:
`holds`.
Evidence:
`doc/planning/task-slice-comparison.md:151` reads
"and Please each need a name-mangling compiler over 1,811 task names,",
while `doc/planning/task-slice-pants-migration.md:243` reads:
"  (1,159 of 1,836 tasks carry `{{vars.`);".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The two records give different totals for the same catalog,
so a reader must search further to decide which describes it.

### Issue 2256

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill-acceptance.md:297` links "[resolve function documentation][resolve-function]"
and line 501 defines it as the bare URL
`https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Promise/Promise`,
with no `#:~:text=` fragment.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search the long MDN page by hand to reach the cited resolve-function section.

### Issue 2257

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill-decision-outline.md:41` reads "- **Completion criterion:**",
and the same bold-label bullet shape occurs eight times in the document.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The banned bullet layout breaks rule `MD6` and misleads no reader.

### Issue 2258

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill.md:413` reads:
"Its log is `/tmp/pi-processes-uCxua0/proc_7c0a-stdout.log`.",
with no in-place note giving a current location.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the cited pointer reaches a path that is not there and the evidence cannot be recovered.

### Issue 2259

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill.md:126` reads "- "Set oven to 300degrees":",
while `doc/planning/teaching-skill-acceptance.md:113` reads:
"- "300 degrees" without a temperature scale.",
and neither marks the spelling as normalized.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The records disagree on the user's exact words,
so a reader must search both documents to learn which spelling is correct.

### Issue 2260

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill-outline-replay.md:14` reads "- **Input:**",
and the document holds sixty bold-label bullets in that banned shape.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The banned bullet layout breaks rule `MD6` and misleads no reader.

### Issue 2261

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill-outline-replay.md:185` reads "  “300degrees”,",
while `doc/planning/teaching-skill-acceptance.md:113` reads:
"- "300 degrees" without a temperature scale.",
with no normalization note in either document.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A third record repeats the conflicting spelling,
so a reader must search the documents to learn the user's exact words.

### Issue 2262

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill-research-feedback.md:46` reads:
"- **General instructional guidance,",
and the document holds eleven bold-label bullets in that banned shape.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The banned bullet layout breaks rule `MD6` and misleads no reader.

### Issue 2263

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill-transfer-probe.md:20` reads "- **Cooking observation:**",
and the document holds fifty-six bold-label bullets in that banned shape.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The banned bullet layout breaks rule `MD6` and misleads no reader.

### Issue 2264

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill-transfer-probe.md:327` uses "[The rotisserie definition][rotisserie-definition]"
and line 393 defines it as the bare URL:
`https://www.merriam-webster.com/dictionary/rotisserie`,
with no `#:~:text=` fragment.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search the dictionary page by hand to find the cited definition wording.

### Issue 2265

Verdict:
`holds`.
Evidence:
`doc/planning/teaching-skill-transfer-probe.md` spells the quote “300degrees” at lines 44,
185 and 324,
while `doc/planning/teaching-skill-acceptance.md:113` reads:
"- "300 degrees" without a temperature scale.",
with no normalization note.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Three more places repeat the conflicting spelling,
so a reader must search the records to learn the user's exact words.

### Issue 2267

Verdict:
`holds`.
Evidence:
`doc/planning/test-harness-execution-architecture.md:158` reads "- **R1 Owned execution**:",
and the document holds twenty-two bold-label bullets,
from the requirements through line 610 "- **logger deadlines**:"
and the site-remediation list.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The banned bullet layout breaks rule `MD6` and misleads no reader.

### Issue 2268

Verdict:
`holds`.
Evidence:
`package/fs-id/core/src/resolve-fs-id.ts:2` reads "Memoized filesystem identity orchestration and production effect adapters.",
while line 257 reads "Avoiding cross-call memoization prevents a volume replaced at the same path from inheriting stale identity.";
`package/fs-id/core/src/resolve-fs-id.unit.test.ts:415` reads "//region Dispatch and memoization",
and lines 454 and 512 read "Memoized resolver."
above tests that require fresh per-call resolution.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The module and test vocabulary claims caching the code removed,
so a reader must inspect the resolver code to learn the actual behavior.

### Issue 2269

Verdict:
`holds`.
Evidence:
`package/fs-id/core/src/resolve-fs-id.unit.test.ts:130` reads "Queued command result selected before increment."
and line 133 reads "Current command result index advanced before queued error can throw.",
both stacked above one `const index` at line 135;
lines 144 and 147 repeat the same pair above `const index` at line 149.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The duplicate stale comment block is a documentation defect with no effect on the test or its reader's result.
