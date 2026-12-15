# Round 080 of 098 documentation issues, verdicts and loss classes

This file records the verdicts,
evidence,
real-run status,
and loss classes for twenty documentation issues of round 080 of 098,
read against `origin/main` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 5306

Verdict:
`holds`.
Evidence:
`package/test-fixture/effect-subject-toml-edit/src/cargo/apply-plan.ts:115` reads
"appended after a single trailing newline,
each separated by one blank line.",
and `package/test-fixture/effect-subject-toml-edit/src/cargo/apply-plan.ts:181` reads
``return `${text}\n${block.text}`;``,
while `package/test-fixture/effect-subject-toml-edit/src/cargo/types.ts:74` still types
`readonly text: string;` without a trailing-newline requirement.
Real run:
`met by a run`.
Lost while it stays:
`a wrong result`.
A plan whose block text lacks a trailing newline gets adjacent blocks instead of the documented blank-line separator,
so the generated manifest is wrong.

### Issue 5307

Verdict:
`holds`.
Evidence:
`package/test-fixture/effect-subject-toml-edit/README.md:13` still reads "nothing here runs and nothing builds."
and never names the workspace-source test or the load-bearing tsconfig.
`package/test-fixture/effect-subject-toml-edit/tsconfig.json:2` reads
`"extends": "@monochromatic-dev/config-typescript/dom",`,
and `package/oxlint-plugin/prefer-readonly-parameter-type/src/workspace-source-effect.unit.test.ts:41`
reads `const session = openSemanticFile({` with `apply-plan.ts` at line 22.
Commit `3a319fc1d7` records that an empty include list made the test's TypeScript process exit at EOF.
Real run:
`met by a run`.
Lost while it stays:
`a wrong result`.
The README calls the fixture inert and says nothing builds,
so a reader who removes or empties the tsconfig breaks the workspace-source test.

### Issue 5317

Verdict:
`holds`.
Evidence:
`package/test-fixture/oxlint-stylistic/src/invalid/invocation-depth-per-line.ts:2` reads
`// Expected violations: stylistic(invocation-depth-per-line) only.`,
`package/test-fixture/oxlint-stylistic/src/invalid/block-body-newline.ts:2` reads
`// Expected violation: stylistic(block-body-newline)`,
and `package/test-fixture/oxlint-stylistic/src/valid/invocation-depth-per-line.ts:3` reads
`// Some lines trip sibling rules (argument-per-line on the multi-argument call),` with no mention of `comma-dangle`.
`package/test-fixture/oxlint-stylistic/.oxlintrc.fixture.json:32` enables
`stylistic/comma-dangle` and line 30 enables `stylistic/max-statements-per-line` beside the named rules.
Real run:
`met by a run`.
Lost while it stays:
`a wrong result`.
A reader who trusts a header as the expected linter output meets dozens of sibling diagnostics
instead of the stated rule alone.

### Issue 5318

Verdict:
`holds`.
Evidence:
`package/test-fixture/oxlint-stylistic/package.json:4` still reads "Test fixture:
valid and invalid TypeScript samples for verifying oxlint-stylistic one-item-per-line rule behavior.",
while `package/test-fixture/oxlint-stylistic/README.md:3` reads
"Test fixture for validating the `@monochromatic-dev/oxlint-plugin-stylistic` rule set.",
`package/oxlint-plugin/stylistic/src/rule` holds 19 rule modules,
and `.oxlintrc.fixture.json` enables the same 19 rules.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The manifest description hides that the fixture covers the whole 19-rule set,
so a reader must check the README or rule modules to learn its scope.

### Issue 5325

Verdict:
`holds`.
Evidence:
`package/test-fixture/oxlint-tsdoc/README.md:7` through line 22 list valid and invalid coverage
and contain no mention of mutates or mutation contracts.
The four files remain at `package/test-fixture/oxlint-tsdoc/src/valid/mutates-contracts.ts:1`
(`// Fixture: valid mutation-contract documentation.`),
`src/valid/mutates-signatures.ts`,
`src/invalid/mutates-issues.ts`,
and `src/invalid/mutates-signature-issues.ts:1`
(`// Fixture: bodyless mutation-contract target violations.`).
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader looking for mutation-contract fixtures must list the source tree or open files because
the README names none of them.

### Issue 5327

Verdict:
`holds`.
Evidence:
`package/test-fixture/oxlint-tsdoc/src/invalid/tag-validation-issues.ts:2` through line 5 name only `check-tag-names`,
`check-access`,
and `no-types`,
while line 33 has `@internal` beside `@public` and line 38 has `@param {string} name - with type`;
`.oxlintrc.fixture.json` enables `require-returns`,
`tag-lines`,
`valid-types`,
`check-param-names`,
and `require-param` as well.
`package/test-fixture/oxlint-tsdoc/src/invalid/yields-issues.ts:2` through line 4 name only
`require-yields` and `require-yields-check`,
while line 9 declares `function* missingYields(): Generator<number> {`
and line 31 of `.oxlintrc.fixture.json` enables `require-returns`.
Real run:
`met by a run`.
Lost while it stays:
`a wrong result`.
The expected-violation headers under-report the rules that fire,
so a reader using them as the fixture output contract gets an incomplete result.

### Issue 5328

Verdict:
`holds`.
Evidence:
`package/test-fixture/oxlint-tsdoc/src/valid/complete-tsdoc.ts:45` reads
`@throws {@link JsoncParseError} on malformed input or a non-container top level.`,
while line 52 declares `function parseContainer(input: string,): string {`,
line 53 checks only `if (input.length === 0)`,
line 54 reads `throw new Error('malformed input',);`,
and line 55 returns `input`.
`git grep` finds `JsoncParseError` nowhere else in the package.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The documented `@throws` promises a `JsoncParseError` and a non-container rejection that the function does not produce,
so a caller relying on the contract gets the wrong error.

### Issue 5331

Verdict:
`holds`.
Evidence:
`package/test-fixture/toml-edit/.gitattributes:1` and line 2 say
"their trailing bytes are part of what the toml-edit tests read" and that `-text` stops EOL normalization,
with `src/** -text` at line 5;
`package/test-fixture/toml-edit/README.md` is ten lines and states no final-newline convention.
Of the current 108 invalid fixtures,
50 end without a newline and 58 end with one.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A contributor adding or re-saving a fixture must inspect existing files to infer the unstated final-byte convention,
and an editor can change a byte-exact input without a decision.

### Issue 5332

Verdict:
`holds`.
Evidence:
`package/test-fixture/toml-edit/README.md:3` reads
"Reusable TOML fixture data for `@monochromatic-dev/toml-edit-core` tests."
and line 10 reads "The `src/invalid/` directory contains TOML inputs expected to throw `TomlEditError` during parse.",
with no suffix or count contract.
`package/toml-edit/core/src/fixtures.unit.test.ts:41` and line 44 set
`EXPECTED_VALID_FIXTURE_COUNT = 91` and `EXPECTED_INVALID_FIXTURE_COUNT = 108`,
line 49 filters `return name.endsWith('-input.toml',);`,
and lines 60 and 61 assert both counts.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A fixture named without the undocumented suffix is silently skipped and a new fixture can fail a
count in another package,
so following the README yields a false or failing result.

### Issue 5334

Verdict:
`holds`.
Evidence:
`package/test-fixture/toml-edit/src/invalid/invalid07-table-empty-key-input.toml:1` holds only `[`
and `invalid08-table-empty-key-input.toml:1` holds only `[[`,
while `invalid05-table-empty-key-input.toml:1` holds `[ ]` and `invalid06-table-empty-key-input.toml:1` holds `[[ ]]`.
`invalid33-unicode-input.toml:1` holds `key1 = "\UF` while
`invalid34-escape-u-input.toml:1` and `invalid35-escape-u-input.toml:1` are named for the same escape family.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The empty-key and escape names lead a reader to the wrong case and promise diagnostics that the
named files cannot produce.

### Issue 5335

Verdict:
`holds`.
Evidence:
`package/test-fixture/toml-edit/src/valid/sample01-this-is-a-toml-document-input.toml:1` cites `# https://toml.io/en/`,
and line 13 still reads `ports = [8001, 8001, 8002]` where the cited page has `ports = [ 8000, 8001, 8002 ]`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The duplicate array value is valid TOML and changes no test,
so only the fixture's fidelity to its cited example is affected and no user is misled about parser behavior.

### Issue 5336

Verdict:
`holds`.
Evidence:
`package/test-fixture/toml-edit/src/invalid/keys-sample05-1.1-dotted-keys-input.toml:1` reads
`# https://toml.io/en/v1.1.0#keys`
and line 2 reads `பெண்.டிரேம் = "we are women"`.
The file name still carries the `1.1` token while TOML 1.1 keeps bare keys ASCII-only.
Real run:
`met by a run`.
Lost while it stays:
`a wrong result`.
The name promises a TOML 1.1-specific case that the reference parser rejects under both 1.0 and 1.1,
so a reader selecting it for 1.1 coverage gets the wrong case.

### Issue 5337

Verdict:
`holds`.
Evidence:
`package/test-fixture/toml-edit/src/valid/table-sample06-without-super-table-alt-input.toml:2` through
line 4 define `[x]`,
`[x.y]`,
and `[x.y.z]` first,
line 5 defines `[x.y.z.w]`,
and line 6 comments out `# [x] # defining a super-table afterward is ok`.
`table-sample05-without-super-table-input.toml:2` through line 7 is the reverse arrangement with the
super table defined afterward.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who picks the alt file by name gets the with-super-tables case,
and the arrangement the name promises is never exercised by that file.

### Issue 5339

Verdict:
`holds`.
Evidence:
`package/test-fixture/toml-edit/README.md:7` and line 8 say only
"Some files use the `toml10-invalid-toml11-valid-` prefix because they preserve
upstream fixture IDs for syntax that TOML 1.0 rejected and TOML 1.1 accepts."
The README never says five fixtures carry it or that invalid IDs 24 to 28 are expected to be absent:
five prefixed files sit in `src/valid/` for invalid24 through invalid28,
and `src/invalid/` has no invalid24 through invalid28 entries.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who sees the invalid numbering skip 24 to 28 must count files and search the repository
to learn that the prefixed valid fixtures are those IDs.

### Issue 5342

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/performance.build.md:28` reads `Versions under test:`,
line 31 reads `- pnpm 10.` and line 33 reads `- Bun 1.3.`,
and line 35 reads `- Workspace at HEAD as of 2025-06-16`.
Line 43 still reads `## Verified workaround` and line 84 reads `## Why we do not file this upstream`,
while the required headings are `## Verified workarounds` and `## Upstream filing artifact`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The missing exact versions force a reader to search for the toolchain to reproduce the recorded result,
which costs more than the renamed headings.

### Issue 5343

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/performance.logging.md:21` cites `package/logger/core/src/create-logger.ts:455-472,579-585`,
but `package/logger/core/src/create-logger.ts:434` reads
`function createMethod(level: Level,): (message: string,) => void {`
and line 568 reads `const logger: Logger = {`.
The document's line 40 cites `create-logger.ts:488-493` while the dispatch loop is at line 468,
and line 104 cites `package/logger/core/src/sink/console.ts:497-504` while the guard is at line 579.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who follows a cited line range lands on unrelated code and must search the file for the excerpt.

### Issue 5344

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/performance.md:1` reads `# Performance Troubleshooting & Optimizations`,
line 6 reads `## Performance Troubleshooting Categories`,
and line 35 reads `## Quick Reference`.
The page has none of the seven required sections and duplicates the directory index `doc/troubleshooting/README.md:1`,
which already reads `# Troubleshooting Guide`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The page breaks the troubleshooting section contract and duplicates the directory index,
while its links and takeaway list still work and mislead nobody.

### Issue 5345

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pgrep-wait-loop-matches-itself.md:56` reads `## What to do instead`,
line 78 reads `## Why it is worth a document`,
and line 87 reads `## It happened again six hours later, to the agent who wrote this`.
The file has no `## Verified workarounds`,
no `## What does not work`,
and no upstream filing section,
while the remedy list at line 56 does state its tradeoffs.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The remedy and tradeoffs remain findable under the clear alternative heading,
and the missing section names break the skill's layout without misleading a reader.

### Issue 5346

Verdict:
`holds`.
Evidence:
The required section list at `.agents/skills/troubleshooting-doc/SKILL.md:150` reads
`7. **Upstream filing artifact**:`,
while line 160 of the same skill reads
`Write an "Upstream filing decision" subsection that walks each constraint explicitly,`.
`doc/troubleshooting/performance.logging.md:324` and
`doc/troubleshooting/parley-cursor-from-point-inside-grapheme.md:360` read `## Upstream filing decision`,
while `doc/troubleshooting/pale-moon-prefers-dark-color-scheme.md:180` reads `## Upstream filing artifact`.
In today's tree 718 records use `## Upstream filing decision` and 197 use `## Upstream filing artifact`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who looks for the documented `Upstream filing artifact` heading must search a record for
the competing `Upstream filing decision` heading instead.

### Issue 5347

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pi-auto-mode-repeated-git-path-probes.md:12` and
`doc/troubleshooting/pi-advisor-provider-billing.md:221` read `## Resolution`,
`doc/troubleshooting/pi-virtual-priority-options.md:280` reads `## Verified mechanisms and proposed workaround`,
and `doc/troubleshooting/pnpm-offline-verifier-metadata-mirrors.md:90` reads `## Verification and retained workaround`.
None of those four carries `## Verified workarounds`,
and 77 headings across `doc/troubleshooting` use those alternative spellings today.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who looks for the documented `Verified workarounds` heading must search a record for its alternative heading.
