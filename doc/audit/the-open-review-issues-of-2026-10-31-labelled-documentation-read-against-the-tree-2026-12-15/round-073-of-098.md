# Round 073 of 098: verdicts and loss classes for the documentation issues

This file holds the verdict,
evidence,
real-run class and loss class for each of the 20 documentation issues of round 073 of 098,
read against `origin/main` at `6a0914b24b` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 4923

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-21-gemma-lift-restart.md:167` reads
"The 13 meter readings whose meter and account disagree each differ by the estimate of one call in flight",
while `doc/planning/translation-repair-openrouter-2026-09-03-2026-10-21-gemma-lift-restart-zheermao22-run.md:382`
to `:388` prints "gap 0.372 on six lines,
0.373 on two,
0.076 on two and 0.001 on three" and explains only the 0.372 and 0.076 estimates as one call in flight.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The overview states of all thirteen gaps what its own breakdown supports for ten,
so a reader relying on it carries a wrong explanation for the other three.

### Issue 4924

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-21-gemma-lift-restart-xingz6017-run.md:376`
to `:382` reads "Elsewhere none is alphabetical:
NeuralWatt 240 of 460 objects reason-first,
OpenRouter 2773 of 3288 (acceptable 505,
best 1507,
choice 761),
Synthetic 39 of 73",
while `doc/planning/translation-repair-openrouter-2026-09-03-2026-10-21-gemma-lift-restart-zheermao22-run.md:606`
to `:608` reads "against 0 of 118 on Synthetic,
0 of 81 on NeuralWatt and 0 of 88 on OpenRouter".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The claim is supported by the other read's alphabetical counts,
but the reason-first counts printed here do not settle it,
so a reader must search for the alphabetical count to check.

### Issue 4925

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-22-answers-restart-xingz6018-run.md:97`
reads "the repair lane's chunk pass finished for all 118 slices",
`:98` reads "(88 computed,"
and `:211` to `:214` lists "69 chunks `repaired`;
7 `nothing to edit, unchanged`;
6 `no validated claims, unchanged`;
4 `unchanged, the archive won`",
which sum to 86.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The four named outcomes leave two of the 88 computed slices unplaced,
so a reader reconciling the 118 slices must search the log for their outcome.

### Issue 4926

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-22-answers-restart-xingz6018-providers.md:262`
to `:263` reads "Of those 992,
990 are `voice lost` lines",
and `:275` to `:285` lists ten models summing to 990 and adds "with two lines unparsed".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The model census prints 990 named lines plus two unparsed against the 990 it introduces,
so a reader must check the log to learn whether the two are already inside the named counts.

### Issue 4927

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-22-answers-restart-xingz6020-stages.md:425`
to `:431` reads "`TALLY`:
389 issues,
254 accepted,
250 resolved;
one chunk left an accepted issue open (slice 23,
5 of 6,
line 5132)",
which places one of the four accepted issues the subtraction leaves unresolved.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The sentence places only one of the four unresolved accepted issues,
so a reader must search the run's other records to learn where the other three sat.

### Issue 4928

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-22-answers-restart-xingz6019.md:5` reads
"after 19.2 min",
`:52` reads "Launched at 18:54 UTC on 2026-10-22",
and `:55` to `:56` reads "`artifacts=0/1` at 19:14:20 UTC,
after 19.2 min".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The printed launch and stop clocks span 20 min 20 s,
so a reader computing the interval from the printed clocks gets a duration the record contradicts.

### Issue 4929

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-readiness-signal-huasheng-launches-2026-09-07.md:13` to `:16` heads the
launch at "01:44 UTC" and says "Killed under the rule at 02:56 UTC,
70 minutes in",
and `:73` to `:75` heads the third at "08:43 UTC" and ends it "at 11:14 UTC after 150 minutes".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The heading clocks span 72 and 151 minutes against printed elapsed times of 70 and 150,
so a reader taking either pair gets a duration the record contradicts.

### Issue 4930

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-proposal-transport-probes-and-build-plan.md:264`
gives "DeepSeek V4 Pro (0.47 to 1.08)",
and `:265` reads "The three models absent from the allowlist together cost 0.12 to 1.26 per entry."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A sum of non-negative lines that contains a 0.47 floor cannot start at 0.12,
so the printed low end is wrong.

### Issue 4931

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03.md:508` to `:521` prints two `Entries:` lists
under one dated entry,
with the second dropping mikaela11 and yingying4,
and the same repetition stands at `:551` to `:560`,
`:614` to `:627` and `:673` to `:685`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot tell which of the two lists holds the range's entries,
so the reader must open the dated file and search it for the true membership.

### Issue 4932

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-22-answers-restart-xingz6021-stages.md:153`
to `:159` sums rounds at "24.1 min summed",
"34 min summed" and "9.0 min",
`:161` gives the stage as "21.1 min and 383 NeuralWatt calls (69.6 Wh)",
and `:182` repeats "about 21 min and 70 Wh of consolidation on benches that could not decide".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The round sums total 67.1 minutes inside a 21.1-minute stage
and the closing sentence charges the whole stage cost to undecidable benches,
so a reader gets a wrong account of the stage.

### Issue 4933

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-openrouter-2026-09-03-2026-10-22-answers-restart-xingz6021-stages.md:3`
reads "the seven fixes that build `bcff23b8ce` carries" and `:30` reads "The seven checks of the build's fixes",
while `doc/planning/translation-repair-openrouter-2026-09-03-2026-10-22-answers-restart-xingz6020-defects.md:517`
names D6,
`:547` gives its fix `898445b025` and `:554` to `:557` mark it "fixed,
on `main`,
in the build of `XingZ6021`",
and D6 appears nowhere in the stages file.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader reconciling the build's fixes against this file counts D6 as not carried,
which the sibling defects record contradicts.

### Issue 4934

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-package-split.md:25` to `:26` reads "The whole package (3004 files,
378k production lines",
`:149` reads "1384 production modules remain" and `:190` reads "The result is 34 packages of 4,055 to 23,968 lines",
while the 34 package counts sum to 372,212 lines and to 1384 files.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader totalling the package roster gets 372,212 lines against the 378k the lint section states
for the same 1384 modules.

### Issue 4935

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-redesign-insights.md:266` reads "only 5 of 46 reviews accepted"
and `:268` to `:272` replays the floor "over the 40 blocking reviews" with "22" and "18",
so 46 less the 5 accepted leaves one review in no named class.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The unplaced review is never described,
so a reader reconciling the accepted count with the replayed 40 must search the log for it.

### Issue 4936

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-readiness-signal-hakureico-and-yuki-launches-2026-09-07-to-2026-09-09.md:3`
reads "The first to twelfth hakureico launches",
and its sections cover the first three,
then the sixth at `:49`,
the seventh and eighth at `:98`,
the ninth at `:164`,
the tenth at `:307`,
the eleventh at `:340` and the twelfth at `:379`,
while the index `doc/planning/translation-repair-openrouter-2026-09-03.md:115` and `:117` carry the
fourth and fifth launches this file skips.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the header looks in this file for the fourth and fifth launches,
which must be searched for in the index and the dated files instead.

### Issue 4937

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-readiness-signal-launches-2026-09-09.md:69` heads
"03:21 to 04:28 UTC" with `:71` "after 68 minutes",
and `:95` heads "04:39 to 06:13 UTC" with `:97` "after 93 minutes".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The heading clocks span 67 and 94 minutes against printed elapsed times of 68 and 93,
so a reader taking either pair gets a duration the record contradicts.

### Issue 4938

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-roster-calibration-2026-09-01-calibration-standings-and-reliability.md:266`
to `:267` divides "954109 in the producer run,
121962 in the editor run" at four characters per token and prints "238657 and 30491 output tokens",
where 954109 divided by four is 238527.25.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader using the printed producer token count or a rate built on it carries a figure
130 tokens above the operand printed beside it.

### Issue 4939

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-toka-ls-reading-2026-09-02.md:126` reads "All eight ballots chose it" for slice 9,
and `:191` to `:193` calls the same pronoun a thing "seven of seven judges" chose.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The two printed counts of the same ballot differ,
so a reader quoting either carries a count the file contradicts.

### Issue 4940

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-temporal-context-2026-09-10.md:68` reads "Task 19 is in progress."
and `:74` reads "The remaining conflicting-diagnosis boundary is being isolated.",
while `:126` reads "Tasks 23 and 19 are complete at the compiled repair boundary."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader stopping at the Scope block carries a task status the file's closing section overturns.

### Issue 4941

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-roster-calibration-2026-09-01-toka-ls-relaunch-and-advisor-review-2026-09-02.md:123`
to `:128` calls the writer rounds "full",
lists "translate 110/112 over 16",
and then counts "One writer cut in the whole run".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The bullet calls the gathers full while two translate slots are empty
and counts only one writer cut,
so a reader carries a wrong fullness and cut tally.

### Issue 4942

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-writer-unit-scope-2026-09-11-sealed-runtime-dependency-closure.md:18`
to `:19` names `package/config/rolldown/src/index.node.ts:145` and
`package/config/rolldown/src/package-externals.ts:185` as the deciding source;
today `index.node.ts:145` is "`minify: {`" inside `baseOutput` and `package-externals.ts:185` is the
"`*/`" closing a TSDoc block,
while `nodeExternal` is declared at `index.node.ts:90`,
`nodeConfig`'s `external` parameter at `:223` and `packageExternals` at `package-externals.ts:186`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the citations for `nodeExternal` and the `external` override lands on unrelated code.
