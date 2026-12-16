# Round 088 of 098: review issues read against `origin/main` with loss classes

This file reads the open `documentation` issues of round 088 of 098 as exported on 2026-12-15
against the tree at `origin/main` commit `0f342f5639`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
Each entry gives the verdict,
the evidence read at `origin/main`,
whether the issue's own evidence records a run that met the state,
and the class of loss while the issue stays.
Nothing in the repository was changed and nothing was posted to GitHub.

## Counts

Verdicts of 19 issues are `holds`;
1 is `no longer holds`;
0 are `cannot tell`.

## Entries

### Issue 5786

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/claude-code-edit-non-atomic-fallback.md:402` reads "All 5 constraints hold:",
the walk at lines 404 to 423 folds the prototype check into item 5 and never names the contribution-welcome constraint,
and `:426` reads "worth filing."
with no risk to the poster anywhere in the file.
`.agents/skills/troubleshooting-doc/SKILL.md:156` heads "## The 6-constraint upstream-filing check",
requires all six held before filing,
and `:420` heads "## Risk to the poster before any filing".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the document's decision files upstream without the missing constraint or the poster-risk statement,
so the wrong instruction costs more than the time to read either section.

### Issue 5787

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/claude-code-edit-non-atomic-fallback.md:103` reads "998 / 5000 zero-size reads,"
and `:104` reads "1487 / 5000 zero-match reads.",
while the draft at `:446` reads "~30% of 5000 racing reads observed either a zero-size file or zero matches for".
The counters do not overlap,
so the union is 2485 of 5000,
just under half.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The draft issue misstates the measured rate a reader would quote upstream as about thirty percent instead of just under half.

### Issue 5789

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/compose-intrinsic-min-wraps-tab-labels.md:72` reads "The implementation changed the tab container to:"
and `:76` quotes `.width(IntrinsicSize.Max)`,
and `:162` reads "the consumer-side change to `IntrinsicSize.Max` is implemented and device-verified.".
`doc/troubleshooting/compose-minimum-touch-target-overlap.md:47` quotes `private val chromiumTabVisibleHeight: Dp = 48.dp` for `MainActivity.kt`.
No `.kt` file under `package/music-player` contains `IntrinsicSize` or `chromiumTab`,
and `MainActivity.kt:229` is the file's only page-tab sentence.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusts the records that the tab fix is implemented and device-verified while the source carries none of it.

### Issue 5790

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/dependencies.md:708` reads "Nothing in normal operation."
and `:709` reads "`package/pi-plugin/auto-mode` only references the Google APIs by string identifier in `src/judge-tool.ts:83`".
`package/pi-plugin/auto-mode/src` holds only `index.ts`,
no tracked file matches `judge-tool`,
and `toolChoiceForApi` is declared at `package/pi-shared/model-review/src/tool-choice.ts:46`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document sends a reader to a file and a path that are not in the package it names,
which costs more than searching for the real declaration.

### Issue 5791

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mise-rust-preview-component-reinstall.md:368` reads "Change the managed source `mise.no-env.toml` from `llvm-tools-preview` to `llvm-tools`,"
and `:376` quotes `file-enforcer.config.ts`,
while the root tree holds `mise.toml` and `file-enforcer.config.jsonc` and no `mise.no-env.toml`.
`doc/troubleshooting/mise-dependency-freshness.md:62` cites `mise.no-env.toml:225` and `:590` reads "# mise.no-env.toml (then regenerate mise.toml through file-enforcer)",
and `doc/troubleshooting/markdownlint-cli2.md:344` reads "`mise.no-env.toml` is the source file;".
Sibling records such as `mise-build-and-test-failure-masking.md:10` now carry the deletion note,
these three do not.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Three records instruct a reader to edit a file that is not there and cite its line numbers,
which is a wrong instruction and not only a search.

### Issue 5792

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/module-test-unhandled-rejection.md:176` cites `package/logger/core/src/create-logger.ts:249`
and `:179` quotes `async function removePendingWriteWhenSettled(`,
and `:187` cites `create-logger.ts:284` for the `void` call at `:190`.
Neither `removePendingWriteWhenSettled` nor `trackedWrite` occurs under `package/logger/core/src`.
`create-logger.ts:275` reads `pendingWrites.add(entry.sink`,
`:516` reads `await pendingWrites.drain();`,
and no `setEntryAvailability` declaration exists in the package.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record blames a cleanup promise its cited file does not contain and that the current design never had,
so a reader is misled about the mechanism as well as sent to the wrong lines.

### Issue 5793

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/oxlint-multi-fix-convergence.md:208` cites `package/oxlint-plugin/stylistic/src/rule/chain-per-line.ts:259-267`
and `:671` cites `:251-268` for the same file,
while `chain-per-line.ts` has 255 lines and ends with `//endregion Rule`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot read either cited range and must search the 255-line file for the merged-fix code.

### Issue 5799

Verdict:
`holds`.
Evidence:
`package/oxlint-plugin/no-restricted-syntax/src/rule/no-disable-no-non-null-assertion.ts:11` reads "Use `nonNullishOrThrow()` from `\@monochromatic-dev/or-throw-core`"
and `no-disable-require-returns.ts:8` reads "Functions that return a value must document it with `\@returns`.".
`no-sync.ts:26` and `no-sync.constants.ts:155` still carry `'\@optique/core/parser'`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stray backslash is a rendering wart in TSDoc;
the package name,
tag and import specifier still read correctly and nobody is misled.

### Issue 5801

Verdict:
`holds`.
Evidence:
`package/oxlint-plugin/no-restricted-syntax/src/rule/no-useless-spread/index.ts:139` writes the loop token with a U+2026 horizontal ellipsis between `for` and `of`.
`iterable-consumer.ts:151` has the same character in its TSDoc,
and `package/oxlint-plugin/no-restricted-syntax/src/spread-rules.unit.test.ts:68` pins the fragment with the same character.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The message's wording shows a typographic ellipsis instead of three dots but its guidance and meaning are unchanged,
so nobody is misled by it.

### Issue 5804

Verdict:
`holds`.
Evidence:
`package/test-harness/core/src/execution-node.ts:24`,
`:50`,
`:145` and `:238` each join a region name to its explanation with an em dash.
Line 24 reads `//region Shared state` followed by an em dash and "module copies use one observation protocol".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The marker comments break the prose rule on dashes and mislead nobody.

### Issue 5805

Verdict:
`holds`.
Evidence:
`doc/audit/let.md:746` opens an HTML `<table>` for the phase status table,
and `AGENTS.md` rule `MD5` bans pipe and HTML tables.
The audit file states no exemption from that rule.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The status table's layout breaks rule `MD5` and misleads no reader.

### Issue 5811

Verdict:
`holds`.
Evidence:
`package/fy/cli/README.md:34` reads `# Subpath exports -- use "default" for default export` inside the examples fence.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comment uses an ASCII double hyphen where an em dash would stand,
a style defect that misleads nobody.

### Issue 5815

Verdict:
`holds`.
Evidence:
`doc/planning/extract-refactor-guardrail.md:48` attributes a quotation to `AGENTS.md`:
78-79 and `:53` reads ">  until that hook exists,",
while today's `AGENTS.md` contains no such phrase and its rule `CM6` at `AGENTS.md:1091` is the only `lint:types` instruction.
Commit `bac269c136` removed the passage from `AGENTS.md`,
and the planning file still calls itself open and gives no superseded note.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search `AGENTS.md` for the quoted rule after finding the cited lines no longer carry it.

### Issue 5817

Verdict:
`holds`.
Evidence:
`doc/planning/extract-refactor-guardrail.md:184` reads "The detailed plan file from the planning session lives at `~/.claude/plans/in-the-previous-session-zazzy-cupcake.md`."
and `:185` reads "Still accurate for the hook-implementation details;".
The `~/.claude/plans` directory does not exist on this machine,
so the pointer dangles.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document vouches for a pointer to a path that is not there,
so a reader who follows it finds nothing.

### Issue 5819

Verdict:
`holds`.
Evidence:
Commit `0a3ddf3b41` padded the five cited files,
so `doc/planning/extract-refactor-guardrail.md:19` now reads `1.` with two spaces before "Land the replacement as an additive,".
The state still stands elsewhere in the same family:
`doc/planning/cargo-shadow-a-scope-unit-a-killed-shadow-leaves.md:702` starts its first list item with a single space after `1.`,
and 46 top-level `doc/planning` files still carry the unpadded single-digit form.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Unpadded list markers are layout drift against rule `MD2` and mislead no reader.

### Issue 5820

Verdict:
`holds`.
Evidence:
`doc/planning/forbidden-strings-cutover-differential.md:315` reads "All eight distinct gains (six on `--all`,",
while the Delta summary at `:236` says the two changed-set gains are "a subset of the `--all` gains".
There are six distinct gains and eight observations.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The acceptance record states a false count of distinct gains to anyone who reads it.

### Issue 5822

Verdict:
`holds`.
Evidence:
`doc/planning/forbidden-strings-tail-rule-format.md:26` reads "no adjacent dots or dashes at the spec level is not required,"
in the normative header grammar.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The garbled normative bullet can be implemented as either forbidding or permitting adjacent dots and dashes,
which costs more than the time to parse it.

### Issue 5823

Verdict:
`no longer holds`.
Evidence:
Commit `fef90e8d5a` rewrote both suppressions.
`package/test-harness/core-expect/src/expect.ts:379` now names "the rejects builder declares a promise it only awaits,
and awaiting a non-promise is well defined",
`:381` gives the resolves form,
and `Promise.race` appears nowhere in the file.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The suppression justification was inaccurate wording and nothing a user meets is lost now that it is gone.

### Issue 5825

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/build.rs:30` still carries `#![allow(dead_code)]` with its inline justification at lines 24 to 29.
`package/forbidden-strings/cli/README.md` and the package's docs never mention `dead_code`,
which occurs only in that build script and a benchmark binary.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The suppression is already justified inline and only the `.md` doc rule `LN3` requires is missing,
which misleads nobody.

### Issue 5826

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/src/port-betterleaks-relaxations.ts:105` joins its clauses with a spaced pair of hyphens twice.
The generated baseline at `package/forbidden-strings/cli/data/builtin-rules.txt:747` carries the same note verbatim.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ASCII dash substitute is a style defect in the note and baseline that misleads nobody.
