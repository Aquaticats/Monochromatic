# Round 018 of 098 documentation issues with classes

This file classifies the open documentation issues of round 018 of 098,
read against `origin/main` at `b029a30ef9`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds` 19
- `no longer holds` 1
- `cannot tell` 0

## Entries

### Issue 2570

Verdict:
`holds`.
Evidence:
`doc/audit/relocation-signature-at-flagged-slices.md:1` still reads:
``# The relocation `#107` describes, measured in one settled entry``.
`:138` still reads "`#107` is titled for per-slice JUDGING condemning the archive,".
`:240` still reads "THIS IS NOT `#71`.".
The text still frames the record on `#107` and contrasts it with `#71`,
whose tracker entries are unrelated.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following `#107` or `#71` lands on an unrelated tracker issue,
instead of the described relocation.

### Issue 2571

Verdict:
`holds`.
Evidence:
`doc/audit/relocation-signature-at-flagged-slices.md:10` still reads "NO CORPUS TEXT IS REPRODUCED HERE.".
`:58` still reads "the answer is ZERO,".
`:120` still reads "IT DOES NOT SETTLE WHETHER THE MOVE IS REPAIR OR DAMAGE,".
The file still carries ALL-CAPS mid-prose emphasis on many lines.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL-CAPS emphasis breaks rule `WR3` as a style matter,
and misleads nobody.

### Issue 2572

Verdict:
`holds`.
Evidence:
`doc/audit/relocation-signature-at-flagged-slices.md:44` gives slice 3 the translate delta `-249`,
and `:45` gives slice 4 the translate delta `+227`,
which are 22 characters apart.
`:48` still reads "Slice 3 lost about 240 characters and slice 4 gained about 240,".
`:50` still reads "within a dozen characters of each other,".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The sentence states a false bound contradicted by its own table for the translate lane.

### Issue 2573

Verdict:
`holds`.
Evidence:
`doc/audit/rendering-audit-settled-population.md:3` still reads "Task `#115`.".
`:62` still reads "`#66` is the false-negative half and is open.".
`:225` still reads "`#107` is open:".
`:790` still reads "Task `#116` proposes recording the closure alongside the tree digest,".
The cited issue numbers still resolve in this repository to unrelated tracker entries,
with different states.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following a cited issue number gets an unrelated tracker issue,
and a wrong open or closed state.

### Issue 2574

Verdict:
`holds`.
Evidence:
`doc/audit/rendering-audit-settled-population.md:435` still reads
"and Qwen is not the quietest on subjects spoken on.".
The run 1 table at `:255` to `:257` gives Qwen 11 subjects spoken on,
against Nemotron's 13 and gpt-oss's 17.
The run 2 table at `:554` to `:556` gives Qwen 6,
against Nemotron's 12 and gpt-oss's 14.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document states the opposite of both of its own per-voice tables about Qwen.

### Issue 2575

Verdict:
`holds`.
Evidence:
`doc/audit/rendering-audit-settled-population.md:12` still reads
"IT DOES NOT ANSWER the question it was opened to ask,".
`:13` still reads "and it fails for TWO INDEPENDENT REASONS,".
`:592` still reads "THE BAND OVER 40 IDENTICAL TEXTS,".
The file still carries ALL-CAPS mid-prose emphasis on many lines.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL-CAPS emphasis breaks rule `WR3` as a style matter,
and misleads nobody.

### Issue 2578

Verdict:
`holds`.
Evidence:
`package/ssg/aquati.cat/src/lib/content.ts:5` still reads:
``an inline parser backed by the `yaml` package, validates with Zod, and``.
`:21` still reads "import * as v from 'valibot';",
and `:52` builds the schema with `v.object`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the module doc reaches for Zod,
even though the module validates with Valibot.

### Issue 2579

Verdict:
`holds`.
Evidence:
`package/ssg/aquati.cat/src/lib/markdown.ts:35` to `:42` still numbers the stages without a stage 4.
`:37` still starts with `3.` and names `remark-sectionize`.
`:38` still starts with `5.` and names `remark-rehype`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stage numbering skips 4 and breaks list layout,
while every stage is still named.

### Issue 2581

Verdict:
`holds`.
Evidence:
`package/ssg/aquati.cat/src/build.ts:50` still reads:
`File justification: 120 lines: linear pipeline script; splitting the`,
while the file has 363 lines at `origin/main`.
`package/ssg/aquati.cat/src/lib/cache.ts:29` still reads:
`File justification: 164 lines; schema definitions, I/O, and lookup form a`,
while the file has 326 lines.
`package/ssg/aquati.cat/src/lib/content-group.ts:7` still reads:
`File justification: 104 lines; grouping functions share the same type`,
while the file has 215 lines.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must recount each file,
because the justification comments state stale measurements.

### Issue 2587

Verdict:
`no longer holds`.
Evidence:
commit `4da50cd2aa` rewrote the CSS section of `package/ssg/aquati.cat/src/component/callout-alert.ts`.
`:207` to `:214` now read ``...ALERT_TYPES.map(function accentRule(type,) {``.
`:209` now reads ``rule: `blockquote[data-type='${type}']`,``.
`:211` now reads ``'--callout-accent': ALERT_ACCENTS[type],``.
`:214` now reads ``border-inline-start-width: cssRem(ALERT_BORDER_REM,),``.
The present `css()` emits the per-type accent and border rules its doc describes.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The finding is gone because the documented per-type styles now ship,
so nothing is lost today.

### Issue 2611

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-18-findall-nullable-complement-quadratic.md:88` to `:90` still reads
"The trigger is the complement of a `+`-quantified (non-nullable) body whose",
"language contains the empty string and whose body matches the haystack alphabet,",
"so the complement matches empty at every position.".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stated trigger condition calls the body non-nullable,
while also giving it a language containing the empty string.

### Issue 2612

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/dotnet-adjudication.md:65` to `:66` still reads
"dotnet compiles `\w{24}` in 6ms and the bug-09 unit `.n.................  n.  n` in 21ms;",
and "rust takes ~3.3s and ~40-71s respectively (1000x+).".
The `\w{24}` pair is about 550x apart,
not 1000x.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The summary states a lower bound its own figures do not support for the `\w{24}` comparison.

### Issue 2613

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/bug-06-fullmode-word-class-repeat-compile-cost.md:45` still reads
"and the `{0,500}` repeat cap admits `\w{500}` at roughly 70s.".
`doc/audit/resharp-fuzz-2026-06-11/README.md:168` to `:169` still reads
"but the linear-with-large-constant cost still crosses the 1s \"limits-enabled\" bar and scales to a 10s+ DoS within",
and "the `{0,500}` repeat cap.".
`doc/audit/resharp-fuzz-2026-06-11/verification-0.6.13.md:162` to `:163` still reads
"so it scales toward a multi-second-to-DoS compile within the",
and "`{0,500}` repeat cap.".
The retraction at `doc/audit/resharp-fuzz-2026-06-11/bug-06-compile-cliff-analysis.md:107` to `:112`
says the linear extrapolation was wrong,
and `\w{0,500}` compiles in 130ms.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Three shipped files keep a performance claim,
that the campaign's own cliff analysis retracted.

### Issue 2614

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/bench-compile-vs-match.md:42` still reads:
`14x to 152x slower than resharp;`.
The `\w{100}` table at `:335` to `:338` gives these ratios:
`38x`,
`152x`,
`116x`,
and `125x`.
The minimum in that table is `38x`,
not `14x`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The summary states a lower bound contradicted by the ratio column of its own table.

### Issue 2615

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/bench-compile-vs-match.md:495` still reads
"in **24.5 ms** (regex-ascii) / **77.6 ms** (resharp-ascii) vs 1.96 s / 5.85 s in Unicode mode.".
The x86-64 compile table at `:565` gives the Unicode regex compile as `1.67 s`.
`:566` gives `resharp-ascii` as `77.6 ms`.
`:760` gives `5.85 s` as the M1 `resharp Full` figure.
The figure `1.96 s` appears nowhere else in the report.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The sentence mixes x86-64 and M1 figures,
and cites an untraceable 1.96 s figure.

### Issue 2639

Verdict:
`holds`.
Evidence:
`package/rss/app/src/feed.ts:18` to `:26` still carries the TSDoc:
`Logger root for rss after removing the package log shim.`
and the declaration `const parentLogger = tagged({ tag: 'rss', },);`.
The same block appears in `package/rss/app/src/handler.ts:31`,
`package/rss/app/src/html.ts:23`,
`package/rss/app/src/ignore-request.ts:23`,
`package/rss/app/src/ignore.ts:22`,
`package/rss/app/src/index.ts:32`,
`package/rss/app/src/interval.ts:16`,
`package/rss/app/src/item.ts:26`,
`package/rss/app/src/opml-text.ts:24`,
`package/rss/app/src/opmls.ts:18`,
`package/rss/app/src/outline.ts:20`,
and `package/rss/app/src/publication-date.ts:23`.
`package/rss/app/src/asset.ts:12` has the single-logger variant:
`const l = tagged({ tag: 'rss' },);`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The logger-root block is a correct duplicate,
with a historical comment that misleads nobody.

### Issue 2640

Verdict:
`holds`.
Evidence:
`package/rss/app/README.md:15` to `:16` still read:
`- **Auto-dismiss**:` and `items scrolled past are automatically marked as ignored`.
`package/rss/app/src/client.ts:105` still reads "let wasFullyVisible = false;".
`:133` to `:140` dispatch `scrolledOut` only after the ratio reached 1,
and then dropped to 0.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader expects every scrolled-past item to be ignored,
while only items that were fully visible and then left are.

### Issue 2643

Verdict:
`holds`.
Evidence:
`package/codex-plugin/bash-limit/src/main.rs:15` still reads `/// TypeScript equivalent:`.
`:16` still reads ``/// `import * as limits from './limits';` ``.
`package/codex-plugin/bash-limit/src/protocol.rs:11` to `:12` uses the same field.
`.agents/skills/dum-dum-non-ts/SKILL.md:322` to `:326` mandates this literal lead-in:
`` `In TS you'd write (pseudocode):` `` and a fenced `ts` block.
`package/codex-plugin/bash-limit/tests/support/mod.rs:14` to `:18` uses that mandated form.
The relative imports at `main.rs:16` and `tests/budget.rs:8` still omit the `.ts` extension.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The source comments break the skill's required template,
and use a stale import spelling,
without changing behavior.

### Issue 2652

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/bash-output-filter/README.md:57` to `:79` still documents only five transformations:
git file mode lines,
git transport progress,
long line truncation,
consecutive duplicates,
and trailing whitespace.
`package/claude-code-plugin/source/src/handler/bash-output-filter/filter.ts:203` calls `shouldStripLine`.
`:209` calls `collapseRepeatedChars`.
`:213` calls `collapseCwdPaths`.
`:217` calls `collapseHomePaths`.
`filter-transforms.ts:41` to `:42` include `SANDBOX_NOISE_PREDICATES` and `MISE_NOISE_PREDICATES`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the README cannot predict the path shortening,
character collapsing,
and mise noise stripping the filter performs.

### Issue 2653

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/bash-output-filter/README.md:38` to `:39` still read:
`- **Filter-by-default with denylist**:` and `all commands are filtered unless they match a denylist`.
`:83` to `:99` still omits state builtins,
`eval`,
command substitution,
process substitution,
heredocs,
and unparsed commands.
`package/claude-code-plugin/source/src/handler/bash-output-filter/validation.ts:73` to `:75`
defines the leading-character allowlist `isAllowed`.
`:126` to `:134` lists state builtins.
`:377` skips `eval`.
`:404` to `:415` skip unparsed commands,
substitutions,
heredocs,
and background commands.
The recursion-guard name is now correct at `README.md:93` to `:94`,
where it says `filter.mjs` and `filter.ts`,
but the gate and skip-category inaccuracies remain.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README misstates which commands reach the filter,
and omits active skip categories.
