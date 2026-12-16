# Round 017 of 098: open `documentation` issues of the 2026-10-31 review, read against `origin/main`

This file reads the twenty open `documentation` issues of round 017 of 098
against `origin/main` at `b029a30ef9` on 2026-12-15,
and gives each issue a verdict,
its evidence,
whether a real run met the state it describes,
and what is lost while it stays.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
The run changed no repository file and posted nothing to GitHub.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 2515

Verdict:
`holds`.
Evidence:
`package/async-time/core/README.md:47` to `:49` still reads "Source-only."
and "No build step;
consumers import directly from `src/index.ts`",
while `package/async-time/core/package.json:8` maps `"module"` to `dist/final/neutral/index.mjs`,
`:11` to `:12` map the `.` export to `dist/final/neutral`,
and `package/async-time/core/mise.toml:37` defines `[tasks.buildAndTest]`,
"Build the neutral bundle,
then run every *.unit.test.ts against the built dist".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the README's delivery model skips the build that the exports need,
and imports a dist file that is not there until it is built.
The stale claim and a missed build both mislead,
so the higher class fits.

### Issue 2516

Verdict:
`holds`.
Evidence:
`package/async-time/core/src/settle-within.unit.test.ts:110` still names a test
"REPORTS THE WINNER AS A VALUE rather than as an error",
`:131` "REPORTS EXPIRY as expiry",
`:144` "LETS THE PROCESS EXIT once the work is done",
`:164` "IS NOT THE SAME AS RACING wait",
`:165` holds "does NOT let the process exit",
`package/async-time/core/src/settle-within.ts:3` still reads "WITHOUT treating the deadline as an error",
and `:95` of the test file still reads "A child killed by the timeout is the FINDING here".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The rule broken is `WR3` on capitals for emphasis in prose and test names,
and no reader is misled by it.

### Issue 2517

Verdict:
`holds`.
Evidence:
`package/async-time/core/README.md:1` still reads "## module-async-time",
and the file carries no H1 heading.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A heading level departs from `MD6` and a sibling's style,
and misleads nobody.

### Issue 2518

Verdict:
`holds`.
Evidence:
`package/async-iter/core/README.md:1` still reads "## module-async-iter",
and the file carries no H1 heading.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A heading level departs from `MD6` and a sibling's style,
and misleads nobody.

### Issue 2519

Verdict:
`holds`.
Evidence:
`package/const/core/README.md:14` to `:16` still reads "The package is source-only.",
and "The `.` entry point resolves to `./src/index.ts`",
and `:194` to `:198` repeats "Source-only package."
with "The package has no build step",
while `package/const/core/package.json:8` maps `"module"` to `dist/final/neutral/index.mjs`,
`:11` to `:12` map the `.` export to `dist/final/neutral`,
and `package/const/core/mise.toml:38` defines `[tasks.buildAndTest]`,
"Build the neutral bundle,
then run unit tests against the built dist".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader told the `.` entry point is `./src/index.ts` and that no build step exists
gets a wrong entry path and a package that needs a build it was told to skip.
The wrong path and the skipped build cost more than a search,
so the higher class fits.

### Issue 2523

Verdict:
`holds`.
Evidence:
`package/test-harness/core/README.md:218` still reads "`toBeTypeOf` (native `typeof` check)",
while `package/test-harness/core-expect/src/expect-matchers-core.ts:245` to `:252` implements it as
`a.to.be.a(expected,)`,
chai's type-detect check rather than `typeof`,
and its union at `:246` and the `MatcherSet` union at
`package/test-harness/core-expect/src/expect-matchers.ts:58` still exclude `'array'` and `'null'`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who believes the native `typeof` claim expects `[]` and `null` to satisfy `toBeTypeOf('object')`,
and the built matcher fails those assertions;
the documented contract and the runtime disagree,
which is a wrong result rather than a search.

### Issue 2529

Verdict:
`holds`.
Evidence:
`package/test-harness/core-expect/src/expect.ts:390` to `:405` documents `stringContaining`,
with no `@mutates` entry,
while its siblings that wrap `sinonMatch` the same way carry one:
`:415` on `stringMatching`,
`:434` on `objectContaining`,
`:469` on `any`,
`:490` on `arrayContaining`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The missing annotation departs from the consistency `JCH` asks for in identical shapes,
and no reader is misled about behaviour.

### Issue 2534

Verdict:
`holds`.
Evidence:
`package/monorepo-task/cli/rolldown.node.config.ts:7` still reads "Node-side rolldown build for `dev-script-task-cli`",
while `package/monorepo-task/cli/package.json:3` names `@monochromatic-dev/monorepo-task-cli`;
the sibling `package/monorepo-task/core-exec/rolldown.node.config.ts:7` reads
"Node-side rolldown build for `dev-script-task-util`"
against `package/monorepo-task/core-exec/package.json:3` name `@monochromatic-dev/monorepo-task-core-exec`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A stale package name in a build comment names nothing a reader acts on,
and the build is unaffected.

### Issue 2558

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-avif-refusal-and-the-size-cap-that-was-ours.md:67` to `:68`
still reads "gets 2965,
2329 and 1718 characters",
while its own table at `:54` reads "Zha_Ke/letter.webp 1585";
`doc/audit/reading-a-picture-at-the-user-boundary-ocr-census-store-proof-and-ocr-gate.md:245`
still reads "The deterministic reading gets 1718 characters out of it",
while its table at `:97` gives 1585,
and `:106` reads "`Zha_Ke/letter.webp` reads 1585 characters before".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record states two counts for one deterministic reading of one asset,
so a reader who cites one of them gets a wrong number;
a self-contradictory figure costs more than the search to resolve it,
so the higher class fits.

### Issue 2559

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-first-cli-run-and-refusal-containment.md:33`
still reads "One pair was compared and REFUSED at 0.087",
`:37` "THE TWO CORROBORATED ROWS WERE NOT READINGS.",
`:80` "The first reply misses by WORD ORDER.",
`:123` "ZERO English negation words and ZERO picture words",
`:160` "calls `client.chatText` DIRECTLY",
`:175` "Routing readings THROUGH `attemptStageCall`",
and `:181` "WHAT TO CHECK IF ANOTHER STAGE IS ADDED:",
still all-capitals words for emphasis in prose.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The lines break `WR3` on capitals for emphasis and mislead no reader.

### Issue 2560

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-first-cli-run-and-refusal-containment.md:139` to `:151`
still says of `attemptStageCall` that it "wraps the exchange and ends with"
a `warn` of "`${String(error,)}, voice lost`" and `return { heard: false, };`,
while `package/translation-repair/stage/src/stage-call.ts:453` to `:485` rethrows on a request fault
at `:464` and on a run-ending failure at `:469`,
logs `exchangeFailureLogText` with "seat unreachable" or "voice lost" at `:476`,
and returns `{ heard: false, answered: false, unreachable }` at `:480` to `:484`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the quoted catch as present containment behaviour believes a failing stage returns
silently where the code now rethrows;
that describes the code wrongly,
which costs more than the search to the source.

### Issue 2561

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-first-probes-and-attachment.md:65` still reads
"the OVERLAP with a Chinese reading",
`:76` "reading the SAME picture",
`:139` "STATED AS THE SMALL SAMPLE IT IS.",
`:179` "CHECKING a transcript",
`:181` "ADDING a transcript",
`:202` "a slice's NEIGHBOURS travel with it",
`:211` "everything that changes WHAT THE MODELS ARE ASKED",
`:220` "A later run that DOES gather those bytes",
`:232` "CORROBORATES a reading",
`:285` "carries NO BLOCKQUOTE ON EITHER SIDE",
and `:304` "the fallback that DOES earn its place",
still all-capitals words for emphasis in prose.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The lines break `WR3` on capitals for emphasis and mislead no reader.

### Issue 2562

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-ocr-census-store-proof-and-ocr-gate.md:167` to `:168`
still quotes "0.643 to 1.000 band" and "0.000 to 0.129 band" without naming the metric,
and its table at `:196` gives `intro.webp` 0.785 under a column headed "the two models";
`doc/audit/reading-a-picture-at-the-user-boundary-first-probes-and-attachment.md:81` to `:82`
gives the same comparison as "distinct-character overlap 245 of 246,
ratio 0.996",
with bands 0.829 to 1.000 and 0.326 to 0.667 at `:126` and `:129`;
`doc/audit/reading-a-picture-at-the-user-boundary-first-cli-run-and-refusal-containment.md:34` quotes
"the 0.000 to 0.129 band" unnamed;
neither file names the metric the code uses,
`trigramOverlap` from `package/translation-repair/slice-reading/src/most-carried-reading.ts:3`,
which the CLI-run file names only at `:64` for the 0.565 figure.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Nothing quoted is false,
but a reader comparing the bands must search the source to learn which metric each measures;
that search costs more than the value the omission itself has.

### Issue 2563

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-ocr-census-store-proof-and-ocr-gate.md:9` still reads
"was a figure about MODELS",
`:31` "A reader declining those is RIGHT",
`:56` "It also has NO CONTEXT CAP",
`:64` "SUPERSEDED",
`:110` "NO RESIZING IS INVOLVED.",
`:164` "the first CORROBORATED READING OF REAL CORPUS CONTENT",
`:176` "STATED PRECISELY:",
`:200` "against BOTH models",
`:207` "getting the GLYPHS wrong",
`:222` "is a GATE in front of the model calls",
and `:226` "NO MODEL IS ASKED",
still all-capitals words for emphasis in prose.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The lines break `WR3` on capitals for emphasis and mislead no reader.

### Issue 2564

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-settle-path-run-and-corpus-wide-census.md:240` to `:241`
still reads "`photo3.webp` cleared the gate on 19 characters,
one above `MIN_OCR_CHARS`",
while the file's own band table at `:264` to `:265` puts "1 to 15" below the gate
and "16 to 31" in the marginal band,
and `package/translation-repair/slice-reading/src/image-reading-sense.ts:57` sets `MIN_READING_CHARS = 16`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader told 19 characters is one above the gate infers a threshold of 18,
where the gate is 16 and the count is three above it;
a wrong threshold costs more than the search to the constant.

### Issue 2565

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-settle-path-run-and-corpus-wide-census.md:241`,
`:274`,
`:304` and `:364` still name `MIN_OCR_CHARS` in present tense with no note of a move,
while `git grep` over `origin/main` finds no definition of `MIN_OCR_CHARS` in code,
and the live constant is `MIN_READING_CHARS = 16` at
`package/translation-repair/slice-reading/src/image-reading-sense.ts:57`,
whose comment at `package/translation-repair/slice-reading/src/image-ocr.ts:75` records the import.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who greps for the named constant finds nothing and must search for the current name,
which costs time and produces no wrong result for the record itself.

### Issue 2566

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-settle-path-run-and-corpus-wide-census.md:18` still reads
"NOT FOR THE CEILING",
`:144` "WHY THAT COSTS MORE THAN THE RATE SUGGESTS.",
`:145` "needs BOTH readers",
`:148` "the WEAKER reader's read rate",
`:164` "SCOPED TO THE REFUSAL CLAUSE ALONE.",
`:219` "WHAT COUNTS AS THE WITNESS",
`:223` "a MODEL-PRODUCED reading",
`:256` "the GATE letting a marginal picture through",
`:259` "HOW MANY PICTURES SIT IN THAT BAND",
`:300` "THE 131 RECONCILES WITH THE 119",
`:306` "CORROBORATION OVERLAPS",
`:318` "THE ONE DISAGREEMENT IS NOT A NEAR MISS EITHER",
`:332` "readings of DIFFERENT pictures",
`:387` "SO A DECLINE IS USUALLY ABOUT THE PICTURE",
`:396` "ONLY TWO OF THE FOUR",
`:414` "WHAT THAT COSTS AND WHY THE LIMIT STAYS",
and `:423` "THE METHOD LESSON IS THE SAME ONE AS THE BYTE CAP",
still all-capitals words for emphasis in prose.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The lines break `WR3` on capitals for emphasis and mislead no reader.

### Issue 2567

Verdict:
`holds`.
Evidence:
`doc/audit/regex-necessity.md:220` still cites this path for a claim about the element tokenizer:
`package/typeface/aquaticat/src/parse-svg.ts:150`.
That path is wrong.
The disable comment at `package/typeface/aquaticat/src/parse-svg.ts:131` calls the tokenizer "Linear";
it says every char is visited at most twice across the alternation.
The regex sits at `:135`,
and line 150 of that file reads "const attrs = groups?.attrs;".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who opens the cited line sees attribute capture rather than the claim and must search the file,
which costs time and yields no wrong result about the code.

### Issue 2568

Verdict:
`holds`.
Evidence:
`doc/audit/regex-necessity.md:30` to `:31` still points at issue #680 as "the index of every site issue"
and #679 for gate coverage,
`:130` still records "298 unnecessary sites in tracked first-party code",
and `:357` to `:366` sum the invisible sites to 192 ("163",
"10",
"1" and "18"),
while `doc/audit/open-issues-outside-the-review-of-2026-10-31-read-against-the-tree-2026-12-15/part-04-of-12.md:1220`
records issue 679's title as "the no-regex gate cannot see 202 unnecessary sites and one site is red"
and its `:1244` records issue 680's title as "index of the 278 unnecessary-regex site issues".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The document's own arithmetic reconciles,
so nothing in it is false,
but a reader cross-checking the tracker meets a 20-site and a 10-site gap and must spend time resolving it.

### Issue 2569

Verdict:
`holds`.
Evidence:
`doc/audit/regex-replacement-perf.md:116` still heads "Confirmed sites (read in full)",
`:164` "Per-package targets",
`:254` "Fix approach (handed to each child)",
and `:273` "Spawn plan",
with no completion or outcome note anywhere in the file (287 lines),
while the sites it sends children to are already linear:
`package/hyperscript/core/src/html/index.ts:175` is a `for (const c of property)` pass,
`package/terminal-exec/cli/src/desktop-entry-types.ts:115` is the listed IIFE-with-`let` `while` loop,
and `package/toml-edit/core/src/keys.ts:39` is a `for (const char of key)` scan.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who takes the campaign as open must check the code to learn it has landed,
repeating a step that costs time while the document states nothing false about the code.
