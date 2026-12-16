# Round 013 of 098: open documentation issues read against the tree

This file reads the twenty open review issues of round 013 of 098 labelled `documentation`
against `origin/main` at `b029a30ef9`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
Nothing in the repository was changed and nothing was posted to GitHub.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 2375

Verdict:
`holds`.
Evidence:
`package/logger/core/bulletproofing.plan.md:1` still reads "# Post-release verification track:
module-logger",
and no move note appears in the file,
while `package/logger/core/package.json:3` names the package `@monochromatic-dev/logger-core`.
The plan's opening status at lines 3 to 5 is still "proposal,
not a release gate",
so it is a live plan.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader working from the live plan title looks for a package named module-logger
and must search to find the current logger-core package.

### Issue 2376

Verdict:
`holds`.
Evidence:
`package/logger/core/README.md:465` still opens "## Source files",
and its list through line 550 never names `src/pending-writes.ts`,
`src/error-format.ts`,
`src/with-host-timeout.ts`,
`src/sink/file-append.ts`,
`src/sink/file-destination.ts`,
`src/sink/file-open.ts`,
`src/sink/file-project.ts`,
`src/sink/file-state.ts`,
the `src/sink/file-retention-*` modules,
or `src/sink/index.ts`,
all of which stand in `package/logger/core/src/`.
The list still ends at line 550 with `src/sink/noop.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader looking for the completion-tracking or append-queue owner from the README alone
must search the other package docs and source files for it.

### Issue 2377

Verdict:
`holds`.
Evidence:
`package/logger/core/DECISIONS.md:507` still opens the platform-split section,
and line 514 lists `initPromise` among the root entry exports with no in-place note.
Only the later section at `DECISIONS.md:619` records "The `initPromise` root export is removed rather than made lazy.",
and `package/logger/core/src/index.ts:7` exports only `logger` and the other current bindings,
with no root `initPromise`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the platform-split export list writes an import of a root `initPromise`
that the package does not export,
so the build fails.

### Issue 2378

Verdict:
`holds`.
Evidence:
`package/logger/core/README.md:290` still shows the type block "type LogRecord = {" with `level: Level;`,
`message: string;`,
and `timestamp: number;` and no `readonly` modifiers at lines 290 to 294.
`package/logger/core/src/types.ts:9` declares `LogRecord` with `readonly level`,
`readonly message`,
and `readonly timestamp` at lines 10 to 12.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example omits type modifiers while the exported type carries them,
and a reader copying the shape for reading records still compiles with no failed command or wrong output.

### Issue 2380

Verdict:
`no longer holds`.
Evidence:
commit `25db9d3248` ("fix(zip-writer-core):
clamp DOS timestamps to the whole representable range,
not just the year") ended it.
`package/zip-writer/core/src/dos-time.ts:131` now reads "range are clamped to the nearest boundary:
an earlier date encodes as the",
followed at line 132 by "1980-01-01 epoch,
a later one as 2107-12-31 23:59:58.",
and lines 149 to 157 clamp the whole instant with `Math.max` and `Math.min` against
`DOS_FIRST_INSTANT` and `DOS_LAST_INSTANT`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The clamp now covers the whole representable instant range,
so the false year-only claim is gone.

### Issue 2382

Verdict:
`holds`.
Evidence:
`package/zip-writer/core/src/crc32.ts:43` still reads "`>>> 0` reinterprets the 32-bit result as unsigned.
`Math.trunc` would",
line 44 "leave negative values from the signed-bitwise interpretation in place",
and line 45 "and the table would store wrong values.",
which is false because assigning a negative number to a `Uint32Array` wraps modulo 2^32 to the same entry as `>>> 0`.
Commit `9530b1111a` removed both `prefer-math-trunc` disable directives,
so the missing `.md` half of the issue no longer stands,
but the false comment does.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The CRC table is computed correctly and the surviving false comment misstates language behavior
without changing any command or result.

### Issue 2384

Verdict:
`holds`.
Evidence:
`package/zip-writer/core/README.md:37` still reads
"The result is verified as a valid ZIP by the system `unzip` and `7z` tools.",
while `7z` appears nowhere else under `package/zip-writer/`
and `package/zip-writer/core/src/index.unit.test.ts` spawns only `unzip`,
at lines 112,
127,
and 155.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the README believes the output was also checked by `7z`
when only `unzip` ever validated it.

### Issue 2385

Verdict:
`holds`.
Evidence:
`package/zip-writer/core/README.md:105` still reads the phrase "extra fields beyond the basics",
in the not-supported list at lines 103 to 105,
while the writer emits no extra fields at all.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The phrase implies basic extra fields exist,
a wording defect with no command or result that misleads a user into action.

### Issue 2386

Verdict:
`holds`.
Evidence:
`package/zip-writer/core/src/index.ts:178-179` still says
"@throws When the resulting archive would exceed legacy ZIP limits
(≥ 65 535 entries or ≥ 4 GiB total) since Zip64 is not implemented",
and `package/zip-writer/core/src/serialize.ts:208-209` repeats the same `≥ 65 535` claim,
while the guard at `serialize.ts:219-220` is `if (entries.size` then `> MAX_UINT16)`,
so 65535 entries pass and 65536 throws.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller following the documented limit rejects or guards against a valid 65535-entry archive
that the code actually accepts.

### Issue 2393

Verdict:
`holds`.
Evidence:
`package/zip-writer/core/src/index.ts:102-106` still documents the constructor in prose only,
"Create a new writer.
Pass `modifiedAt` to override the default",
with no `@param modifiedAt` tag,
while `add` directly below documents its parameters with `@param` at lines 114 and 116.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The constructor signature still shows `modifiedAt?: Date` at line 107
and generated docs omit only a tag,
with nobody misled into a failed action.

### Issue 2395

Verdict:
`holds`.
Evidence:
`package/oxlint-plugin/no-restricted-syntax/src/index.ts:95` still reads "jsPlugins:
['\@monochromatic-dev/oxlint-plugin-no-restricted-syntax'],",
with the stray backslash before `@`,
while `package/oxlint-plugin/no-restricted-syntax/README.md:469` reads "jsPlugins:
['@monochromatic-dev/oxlint-plugin-no-restricted-syntax',],".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The useless escape evaluates away so the copied example still resolves the same plugin name,
and only the example text is inconsistent.

### Issue 2396

Verdict:
`holds`.
Evidence:
`package/oxlint-plugin/no-restricted-syntax/README.md:135` still reads
"`for…of` and `yield*` are reported without a fix,"
with U+2026 in the code span,
while `README.md:20` writes `for...in` with three periods.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the code span gets an invalid JavaScript token instead of `for...of`.

### Issue 2398

Verdict:
`no longer holds`.
Evidence:
commit `9bd54516b0` ("feat(*):
file-enforcer owns repository and homepage in every package.json") ended it.
`package/oxlint-plugin/no-restricted-syntax/package.json:40` now gives this URL under `"url":`
`https://github.com/Aquaticats/Monochromatic.git`,
with the `s` the issue asked for.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The named manifest now points at Aquaticats,
so the stale repository link is gone from it.

### Issue 2399

Verdict:
`holds`.
Evidence:
`package/test-harness/core/README.md:141` opens a four-backtick `ts` fence,
`README.md:155` has the unusable closer ` ```text `,
and the next valid four-backtick closer stands at `README.md:362`.
Headings at lines 176,
206,
246,
279,
292,
302,
319,
and 345,
including "## Output format" at line 292,
therefore render as literal code inside that block.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The rendered README shows the `it` options,
matcher catalog,
`caught`,
`expectTypeOf`,
and output-format sections as one code block instead of readable prose.

### Issue 2400

Verdict:
`holds`.
Evidence:
`package/test-harness/core/README.md:722` still reads
"`runFnOnce` wraps `fn` in `withTimeout` from `@monochromatic-dev/async-time-core`,"
while `runFnOnce` appears in no file under `package/test-harness/core/src/`,
and the function that wraps the body is `runItAttempt` at `package/test-harness/core/src/it-attempt.ts:36`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader grepping the source for the documented helper finds nothing
and must search to learn the real function name.

### Issue 2401

Verdict:
`holds`.
Evidence:
`package/test-harness/core/README.md:1775` still opens "## Dependencies",
and its list at lines 1777 to 1792 names chai,
chai-as-promised,
expect-type,
sinon,
sinon-chai,
and logger-core only.
`package/test-harness/core/package.json:24` and `:26` declare
`@monochromatic-dev/async-time-core` and `@monochromatic-dev/numeric-format-core`,
and `:33` declares `p-limit`,
all three absent from the README list.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must inspect `package.json` to find the three omitted runtime dependencies.

### Issue 2410

Verdict:
`holds`.
Evidence:
`package/test-harness/core/src/caught.ts:7` still reads "WHY THIS EXISTS RATHER THAN A SECOND EXPECTATION ON `toThrow`.
That matcher",
line 8 "takes ONE expectation,
a message,
a pattern,
or a class,
so a test wanting",
line 17 "REFUSES A CALL THAT RETURNS rather than handing back `undefined`.
Every use of",
and line 22 "SYNCHRONOUS ONLY,
deliberately.
A rejected promise needs no equivalent:".
`package/test-harness/core/src/caught.unit.test.ts:29` still begins "name:
'HANDS BACK THE THROWN VALUE UNCHANGED,
which is the whole point:
the class and the '",
with similar ALL-CAPS test names at lines 43,
54,
and 66.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The prose and test names break the WR3 emphasis style and mislead nobody about behavior.

### Issue 2413

Verdict:
`holds`.
Evidence:
`package/test-harness/core/src/it.ts:242` still executes `continue;` in the `fails` branch
when the test threw as expected,
before the "//region Assertion count verification" at `it.ts:274`,
so `expect.assertions` and `expect.hasAssertions` are never checked for `fails` tests.
`package/test-harness/core/README.md:977` still opens
"### Assertion counting with scoped `expect`" and documents the feature without mentioning `fails`,
and the `fails` section at `README.md:815` says nothing about assertion counting either.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A test combining `fails` with `expect.assertions` passes without the documented assertion-count check,
so a wrong count goes unreported.

### Issue 2414

Verdict:
`holds`.
Evidence:
`doc/audit/incumbent-almost-never-wins-a-contest.md` still carries ALL-CAPS emphasis:
line 4 "the SIX NATURALLY ACCUMULATED entries,",
line 22 "ELEVEN OF THE THIRTEEN INCUMBENT RETENTIONS ARE DEFAULTS rather than wins.",
line 37 "READ ON CONTESTED SLICES ONLY the rate is 37 of 39,",
line 40 "THAT IS THE NUMBER LATER COMPARISONS NEED.",
line 49 "IT IS NOT A LABELLING ARTEFACT.",
line 56 "IT IS NOT A POSITION ARTEFACT EITHER.",
line 73 "IT IS NOT EVIDENCE THAT THE JUDGES ARE WRONG.",
and line 79 "IT DOES SAY THE CONTEST IS NEARLY ONE-SIDED,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The document violates the WR3 emphasis style and misleads nobody about its figures.

### Issue 2415

Verdict:
`holds`.
Evidence:
`doc/audit/introduced-defect-probe-false-negatives.md:158` still opens "### What is still owed",
line 160 "The check is a function with tests,",
line 161 "not yet a stage.",
line 162 "Nothing calls it during a run,",
and line 164 "Wiring it into the document driver,"
is called "the remaining step" at line 166.
Today `package/translation-repair/assembly/src/assembly-damage-log.ts:64` calls
`findIntroducedRepetitions({ archiveText, shippedText, },)`,
and `repetitionLogLines` is called during both production assemblies at
`package/translation-repair/assembly/src/repair-assemble.ts:229`
and `package/translation-repair/translate-lane/src/translate-assemble.ts:261`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader acting on the audit's remaining step wires a check that is already called in both lanes,
duplicating work the audit says is undone.
